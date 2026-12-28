//! Signing in: the typed Grow ID, the official login page, and what follows each.
use super::{
    client::{Client, field},
    login_screen::{RETRIES, WEB_RETRIES},
};
use crate::network::{
    ConnectionOptions,
    auth::{AuthError, AuthProvider, AuthState, HttpAuthProvider, controller::Ready},
};
use crate::prelogin::{Prelogin, Step};
use crate::protocol::ProtocolVersion;
use crate::render::Page;
use std::time::Instant;

impl Client {
    pub fn restore_live_login(&mut self) {
        if !self.live || self.smoke {
            return;
        }
        #[cfg(any(windows, target_os = "linux"))]
        match crate::live_credentials::LIVE.load() {
            Ok(Some(login)) => (self.auth_username, self.auth_password) = login,
            Ok(None) => {}
            Err(_) => self.message = Some("Could not read the saved Grow ID.".into()),
        }
    }

    /// Adds a line to the connection screen, which opens if needed.
    pub fn log_sign_in(&mut self, line: &str) {
        self.login_screen.get_or_insert_default().log(line);
    }

    pub fn begin_auth(&mut self) {
        self.pending_live_login = None;
        if self.live {
            self.forget_endpoint();
        }
        self.dirty = true;
        #[cfg(any(windows, target_os = "linux"))]
        if self.auth_web {
            return self.begin_web_auth();
        }
        let (server, provider) = (&self.server_address, &self.auth_server);
        let started = self.auth.begin(self.live, server, provider, &self.auth_username, &self.auth_password);
        if let Err(error) = started {
            self.login_screen = None;
            self.message = Some(error);
            return;
        }
        if self.live {
            self.focused = None;
            self.log_sign_in("Getting `wserver address``...");
            self.pending_live_login = Some((self.auth_username.trim().to_owned(), self.auth_password.clone()));
        }
        self.message = Some("Signing in...".into());
    }

    #[cfg(any(windows, target_os = "linux"))]
    fn begin_web_auth(&mut self) {
        self.focused = None;
        if !self.reconnecting {
            self.auth.begin_web();
            self.message = None;
            self.log_sign_in("Opening the sign-in window...");
            return;
        }
        // 5.63 reconnects keep the session token: rerun server discovery and
        // reuse it rather than reopening the sign-in window unasked.
        match self.auth.begin_reconnect() {
            Ok(()) => {
                self.message = None;
                self.log_sign_in("Getting `wserver address``...");
            }
            Err(error) => {
                self.reconnecting = false;
                self.login_screen = None;
                self.message = Some(error);
            }
        }
    }

    pub fn poll_auth(&mut self, now: f32) {
        if self.login_screen.as_mut().is_some_and(|screen| screen.due(now)) {
            self.begin_auth();
        }
        if let Some(result) = self.auth.poll() {
            match result {
                Ok(ready) => self.signed_in(ready),
                Err(error) => self.sign_in_failed(error, now),
            }
            self.dirty = true;
        }
        if let Some(message) = self.auth.expire_if_due(Instant::now()) {
            self.login_screen = None;
            self.pending_live_login = None;
            self.message = Some(message);
            if self.connection.take().is_some() {
                self.navigate(Page::Online, now);
            }
            self.dirty = true;
        }
    }

    fn signed_in(&mut self, ready: Ready) {
        if let Some((endpoint, meta)) = ready.route {
            self.endpoint = Some(endpoint);
            self.discovered_meta = (!meta.is_empty()).then_some(meta);
            self.discovered_proto = 0; // Live discovery does not forward proto yet.
        }
        if let Some(screen) = &mut self.login_screen {
            screen.log("Located server, connecting...");
            if self.auth_web {
                screen.log("Logging on...");
            } else {
                screen.log(&format!("Logging on `w{}``...", self.auth_username.trim()));
            }
        }
        self.message = Some(ready.message);
        self.begin_connect();
        if self.connection.is_none() {
            self.login_screen = None;
        }
    }

    /// A network problem is retried on the connection screen; anything else ends the attempt.
    fn sign_in_failed(&mut self, error: AuthError, now: f32) {
        self.pending_live_login = None;
        let reason = error.message();
        let limit = if self.auth_web { WEB_RETRIES } else { RETRIES };
        let retrying = matches!(error, AuthError::Timeout | AuthError::Unavailable(_))
            && self.login_screen.as_mut().is_some_and(|screen| screen.retry(now, &reason, limit));
        if retrying {
            self.message = None;
        } else {
            self.login_screen = None;
            self.message = Some(reason);
        }
    }

    pub fn cancel_auth(&mut self) {
        self.login_screen = None;
        self.pending_live_login = None;
        if self.auth.cancel() {
            self.dirty = true;
        }
    }

    pub fn logout(&mut self, now: f32) {
        let token = self.auth.state.token().cloned();
        if !self.live
            && let Some(token) = token
            && let Ok(provider) = HttpAuthProvider::new(&self.auth_server)
        {
            provider.logout(&token);
        }
        self.cancel_auth();
        self.quit_server();
        self.connection = None;
        self.auth.state = AuthState::LoggedOut;
        self.hud.menu_open = false;
        self.auth_username.clear();
        self.auth_password.clear();
        // App::ClearUserLoginData (5.63 1403930xx), applied to our own save only.
        self.source.clear_user_login_data();
        self.settings.grow_id.clear();
        self.settings.password.clear();
        self.settings.player_age = 0;
        self.edited_fields[field::GROW_ID] = false;
        self.edited_fields[field::PASSWORD] = false;
        self.message = Some("Logged out.".into());
        #[cfg(any(windows, target_os = "linux"))]
        if self.live && crate::live_credentials::LIVE.forget().is_err() {
            self.message = Some("Logged out. Remove growtopia-rs/live/GrowID from the system password store.".into());
        }
        // Otherwise the next person could pick the same Google account.
        #[cfg(any(windows, target_os = "linux"))]
        if self.live && !crate::network::auth::web_login::forget_profile() {
            self.message =
                Some("Logged out. The sign-in browser data is still in use; log out again to remove it.".into());
        }
        self.dirty = true;
        self.navigate(Page::Online, now);
    }

    /// The Connect button: sign in first if this server needs an account.
    pub fn press_connect(&mut self) {
        self.focused = None;
        if let Some(connection) = &self.connection {
            self.message = Some(connection.status());
            return;
        }
        if self.discovery_job.is_some() {
            self.message = Some("Still locating the server...".into());
            return;
        }
        if self.connection_options.profile.modern() && self.auth_account_mode {
            let _ = self.auth.expire_if_due(Instant::now());
            match self.auth.state {
                AuthState::Authenticated { .. } | AuthState::AwaitingGameServer { .. } => self.begin_connect(),
                AuthState::Authenticating { .. } => self.message = Some("Signing in...".into()),
                _ => {
                    self.auth_web = false;
                    self.begin_auth();
                }
            }
            return;
        }
        if self.connection_options.profile.modern() {
            self.auth.state = AuthState::Guest;
        }
        self.begin_connect();
    }

    pub fn press_web_sign_in(&mut self) {
        if self.live && !self.auth.state.is_busy() && !self.auth.state.is_authenticated() {
            self.auth_web = true;
            self.begin_auth();
        }
    }

    pub fn cancel_sign_in(&mut self, now: f32) {
        let waiting = self.login_screen.is_some()
            || matches!(self.auth.state, AuthState::AwaitingGameServer { .. } | AuthState::Authenticating { .. });
        self.cancel_auth();
        self.quit_server();
        self.connection = None;
        if waiting {
            self.auth.state = AuthState::Cancelled;
            self.navigate(Page::Online, now);
        }
        self.message = Some("Sign-in cancelled.".into());
    }

    /// The Grow ID checkbox: a guest name or an account.
    pub fn toggle_account(&mut self) {
        if self.live {
            return;
        }
        if !self.connection_options.profile.modern() {
            self.settings.use_grow_id = !self.settings.use_grow_id;
            if !self.settings.use_grow_id && matches!(self.focused, Some(field::GROW_ID | field::PASSWORD)) {
                self.focused = None;
            }
            return;
        }
        if self.auth.state.is_busy() || self.auth.state.is_authenticated() {
            self.message = Some("Cancel sign-in or log out before changing account mode.".into());
            return;
        }
        self.auth_account_mode = !self.auth_account_mode;
        self.auth.state = if self.auth_account_mode { AuthState::LoggedOut } else { AuthState::Guest };
        let account_field =
            matches!(self.focused, Some(field::NAME | field::GROW_ID | field::PASSWORD | field::AUTH_SERVER));
        if !self.auth_account_mode && account_field {
            self.focused = None;
        }
    }

    /// Switches between the live server and the custom one.
    pub fn select_target(&mut self, live: bool) {
        self.target_open = false;
        if self.live == live || self.auth.state.is_busy() || self.auth.state.is_authenticated() {
            return;
        }
        self.cancel_auth();
        self.discovery_job = None;
        self.connection = None;
        self.forget_endpoint();
        self.auth_username.clear();
        self.auth_password.clear();
        self.settings.use_grow_id = false;
        self.settings.password.clear();
        self.focused = None;
        self.selected = false;
        self.message = None;
        self.live = live;
        self.restore_live_login();
        self.auth_account_mode = live;
        if live {
            let options = ConnectionOptions { profile: ProtocolVersion::Modern562, ..Default::default() };
            self.custom_options = Some(std::mem::replace(&mut self.connection_options, options));
            self.auth.state = AuthState::LoggedOut;
        } else {
            if let Some(options) = self.custom_options.take() {
                self.connection_options = options;
            }
            self.auth.state = AuthState::Guest;
        }
    }

    pub fn press_play(&mut self, now: f32) {
        let mut flow = Prelogin::start(&mut self.source);
        self.prelogin_step(&mut flow, now);
    }

    pub fn confirm_age(&mut self, now: f32) {
        let mut flow = Prelogin { state: 3 };
        if flow.accept_age(&mut self.source, self.settings.player_age) {
            self.prelogin_step(&mut flow, now);
        }
    }

    /// Runs PreloginController (5.63 140b334c0) until a screen is needed.
    fn prelogin_step(&mut self, flow: &mut Prelogin, now: f32) {
        self.settings.player_age = self.source.signed("player_age").unwrap_or(0);
        self.dirty = true;
        match flow.advance(&self.source) {
            Step::AgeSelect => self.navigate(Page::AgeSelect, now),
            Step::Login => self.navigate(Page::Online, now),
        }
    }
}
