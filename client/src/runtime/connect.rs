//! Finding the server, connecting to it and reconnecting after a drop.
use super::client::Client;
use crate::network::{
    Connection, ConnectionOptions, State, TransportMode,
    auth::{AuthState, diagnostics},
    discovery::{self, Target},
    is_private_endpoint,
};
use crate::render::Page;
use std::{
    net::SocketAddr,
    time::{Duration, Instant},
};

impl Client {
    /// A sign-in or a connection is under way. Closing its message would cancel it.
    pub fn connecting(&self) -> bool {
        let settled = |state: &State| {
            matches!(state, State::WorldSelectReady | State::WorldLoaded | State::Disconnected | State::Failed(_))
        };
        self.discovery_job.is_some()
            || self.auth.state.is_busy()
            || self.session().is_some_and(|session| !settled(&session.state))
    }

    /// Resolves the clarified Connect policy: a literal IP:port connects
    /// directly, while a hostname (or --discover) runs the recovered endpoint
    /// discovery request on a worker thread first.
    pub fn begin_connect(&mut self) {
        self.reconnect_at = None;
        if self.live {
            match self.endpoint {
                Some(endpoint) => self.connect_endpoint(endpoint),
                None => self.message = Some("Sign in to locate the live server.".into()),
            }
            return;
        }
        let fallback = self.discover.as_ref().map(|(host, port)| (host.as_str(), *port));
        match discovery::target(&self.server_address, fallback) {
            Ok(Target::Direct(endpoint)) => {
                self.discovered_meta = None;
                self.discovered_proto = 0;
                self.connect_endpoint(endpoint);
            }
            Ok(Target::Discover { host, port }) => {
                let version = self.connection_options.profile.version().to_string();
                self.discovery_job = Some(discovery::Job::start(host.clone(), port, version));
                self.message = Some(format!("Locating server at {host}:{port}..."));
                self.dirty = true;
            }
            // Smoke check expects the IP:port guidance for short typos.
            Err(error) => self.message = Some(error),
        }
    }

    pub fn poll_discovery(&mut self) {
        let Some(result) = self.discovery_job.as_mut().and_then(|job| job.poll()) else { return };
        self.discovery_job = None;
        match result {
            Ok(located) => {
                self.endpoint = Some(located.endpoint);
                self.discovered_proto = located.proto;
                self.discovered_meta = located.meta;
                self.selector.log =
                    vec![format!("Located server {}:{}", located.server, located.port), "Connecting...".into()];
                self.connect_endpoint(located.endpoint);
            }
            Err(error) => {
                self.message = Some(error);
                self.dirty = true;
            }
        }
    }

    fn connect_endpoint(&mut self, endpoint: SocketAddr) {
        if let Err(error) = self.try_connect(endpoint) {
            self.message = Some(error);
        }
    }

    fn try_connect(&mut self, endpoint: SocketAddr) -> Result<(), String> {
        let options = self.login_options(endpoint)?;
        options.validate()?;
        let name = self.login_name()?;
        let (items, media) = (self.items_path.as_deref(), Some(self.media_config.clone()));
        let connection = Connection::connect_with_options(endpoint, &name, items, media, options);
        if self.live {
            let step = if connection.is_ok() { "identity accepted, connecting" } else { "connection setup failed" };
            diagnostics::record(step);
        }
        let connection = connection.inspect_err(|_| {
            self.pending_live_login = None;
            self.auth.state.cancel_pending();
        })?;
        self.world_renderer = Default::default();
        self.hud = Default::default();
        self.world_options = false;
        self.menu_revision = 0;
        if self.selector.log.is_empty() {
            self.selector.log.push("Located server, connecting...".into());
        }
        self.selector.log.push(format!("Logging on [{}]...", self.settings.name));
        self.message = Some(connection.status());
        self.connection = Some(connection);
        Ok(())
    }

    /// What this attempt sends at logon.
    fn login_options(&mut self, endpoint: SocketAddr) -> Result<ConnectionOptions, String> {
        let mut options = self.connection_options.clone();
        if !options.profile.modern() {
            options.grow_id =
                self.settings.use_grow_id.then(|| (self.settings.grow_id.clone(), self.settings.password.clone()));
            // Native login forwards these local consent records and the
            // discovery meta value. Machine/executable hashes stay unported.
            options.player_age = self.source.signed("player_age");
            options.gdpr = self.source.signed("GDPR");
        } else if self.auth_account_mode {
            self.use_account(&mut options, endpoint)?;
        } else {
            options.auth_session = None;
            self.auth.state = AuthState::Guest;
        }
        options.meta = self.discovered_meta.clone();
        options.server_proto = self.discovered_proto;
        Ok(options)
    }

    fn use_account(&mut self, options: &mut ConnectionOptions, endpoint: SocketAddr) -> Result<(), String> {
        if let Some(message) = self.auth.expire_if_due(Instant::now()) {
            return Err(message);
        }
        let session = self.auth.state.session().ok_or("Sign in with a Grow ID before connecting as an account.")?;
        self.auth.require_confirmation();
        if self.live {
            if self.endpoint != Some(endpoint) {
                return Err("Live server changed. Sign in again.".into());
            }
            options.transport = TransportMode::ModernLive;
        } else if !is_private_endpoint(endpoint) {
            return Err("Test accounts require a private server.".into());
        }
        options.auth_session = Some(session);
        Ok(())
    }

    fn login_name(&self) -> Result<String, String> {
        if self.connection_options.profile.modern() && self.auth_account_mode {
            let account = self.auth.state.account().ok_or("Sign in before connecting as an account.")?;
            // Only guest login text carries this name; a web sign-in has none yet.
            let usable =
                (1..=18).contains(&account.name.len()) && account.name.bytes().all(|b| b.is_ascii_alphanumeric());
            return Ok(if usable { account.name.clone() } else { "Player".into() });
        }
        let name = self.settings.name.trim();
        if name.is_empty() {
            return Err("Enter a guest name, or enable Grow ID sign-in to use an account name.".into());
        }
        Ok(name.into())
    }

    /// Tells the server that the player leaves. The connection itself stays.
    pub fn quit_server(&mut self) {
        if let Some(connection) = &mut self.connection {
            connection.session.quit();
            connection.poll();
        }
    }

    /// Forgets which server the last discovery found.
    pub fn forget_endpoint(&mut self) {
        self.endpoint = None;
        self.discovered_meta = None;
        self.discovered_proto = 0;
    }

    /// 5.63 `DoReconnect`: the connection ended after logon (or its connect timed
    /// out). Shows the connection screen and runs the login again later.
    pub fn schedule_reconnect(&mut self, delay: Duration, now: f32) {
        self.connection = None;
        self.world_options = false;
        self.navigate(Page::Online, now);
        self.selector.waiting = false;
        let line = format!("Disconnected. Reconnecting in {}s...", delay.as_secs());
        if self.live {
            self.log_sign_in(&line);
        }
        self.message = Some(line);
        self.reconnect_at = Some(now + delay.as_secs_f32());
        self.dirty = true;
    }

    /// 5.63 `OnReconnect` → ConnectionScreenController "Reconnect requested.":
    /// the normal login sequence again (server discovery, then the account sign-in
    /// or guest connect). Never a direct re-login to the last sub-server.
    pub fn poll_reconnect(&mut self, now: f32) {
        if self.reconnect_at.is_none_or(|at| now < at) {
            return;
        }
        self.reconnect_at = None;
        self.reconnecting = true;
        if let Some(screen) = &mut self.login_screen {
            screen.log("Reconnect requested.");
        }
        if self.connection_options.profile.modern() && self.auth_account_mode {
            self.begin_auth();
        } else {
            self.begin_connect();
        }
        self.dirty = true;
    }
}
