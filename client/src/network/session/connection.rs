//! The life of a connection: opening, its deadlines, losing it, and coming back.
use super::*;

/// 5.63 `Update` DISCONNECT while logged on (0x140429946) and `Disconnect()`
/// (0x140428b62): `DoReconnect` posts `OnReconnect` after 2000 ms. Native waits
/// 15000 ms (0x14042994e) while the store menu or an ad is showing.
pub(super) const RECONNECT_DELAY: Duration = Duration::from_millis(2000);
const STORE_RECONNECT_DELAY: Duration = Duration::from_millis(15000);
/// 5.63 connect deadline expiry (0x140429809): `OnReconnect` after 30000 ms.
const CONNECT_TIMEOUT_RECONNECT_DELAY: Duration = Duration::from_millis(30000);
const ADMISSION_TIMEOUT: &str = "Waiting for login acceptance timed out";

impl Session {
    pub fn connected(&mut self, now: Duration) {
        self.clock = now;
        self.advance_zoom();
        self.expire_notice();
        if self.state == State::Connecting {
            self.state = State::AwaitHello;
            // Application deadline is a rewrite policy; native only proves connect timeout.
            self.deadline = Some(now + Duration::from_secs(10));
        }
    }

    pub fn disconnected(&mut self) {
        self.replies = Default::default();
        // A disconnect queued after a rejection must not erase its cause.
        if matches!(self.state, State::Failed(_)) {
            return;
        }
        if self.state == State::AwaitAcceptance
            && let Some(reason) = self.server_message.as_deref().and_then(login_notices::known_login_notice)
        {
            self.fail(reason);
            return;
        }
        // 5.63 `Update` DISCONNECT (0x1404298e0): reconnect only when logged on and
        // not quitting. Before logon acceptance a disconnect stays final. A `logoff`
        // received before acceptance keeps `logon_rejected` for the UI.
        let reconnect = self.profile.modern() && self.logged_on && !self.quitting;
        self.logged_on = false;
        self.logon_mode = 0;
        if reconnect {
            self.request_reconnect(if self.in_store() { STORE_RECONNECT_DELAY } else { RECONNECT_DELAY });
        }
        self.end(State::Disconnected);
    }

    fn in_store(&self) -> bool {
        self.dialog.as_ref().is_some_and(|d| d.store)
    }

    pub fn fail(&mut self, error: impl Into<String>) {
        self.replies = Default::default();
        self.end(State::Failed(error.into()));
    }

    /// Forgets what belonged to the connection. The world itself stays for the last picture.
    fn end(&mut self, state: State) {
        self.state = state;
        self.deadline = None;
        self.outgoing.clear();
        self.redirect = None;
        self.transfer = None;
        self.options.auth_session = None;
        self.account_update = None;
        self.confirmed_account = None;
        self.has_grow_id = false;
        self.grow_id_deadline = None;
        self.login_prompts.close();
        self.dialog = None;
        self.screen_mode = Default::default();
        self.clear_sounds_and_texts();
        self.clear_visit();
        self.inventory = Default::default();
    }

    /// `DoReconnect` (5.63 0x140428ba0): the runtime reruns the whole login (server
    /// discovery, web token where applicable, then the token login) after this delay.
    /// A user quit suppresses it. Native has no retry cap or backoff: every drop after
    /// logon and every connect timeout schedules another attempt with the same delay.
    /// `reconnect|1` is deliberately not sent: the 5.63 check leaves unresolved
    /// whether it ever reaches a server (`OnSendToServer` clears the flag first).
    pub(super) fn request_reconnect(&mut self, delay: Duration) {
        if !self.quitting && self.reconnect.is_none() {
            self.log.event(format_args!("reconnect scheduled delay_ms={}", delay.as_millis()));
            self.reconnect = Some(delay);
        }
    }

    /// The `DoReconnect` delay once this session ended and must be followed by a
    /// fresh login, or None when the end is final.
    pub fn reconnect_delay(&self) -> Option<Duration> {
        self.reconnect.filter(|_| matches!(self.state, State::Disconnected | State::Failed(_)))
    }

    /// 5.63 `Disconnect()` (0x140428b20): disconnect the peer, logonMode 0, loggedOn 0,
    /// then `DoReconnect` after 2000 ms.
    pub(super) fn disconnect_and_reconnect(&mut self) {
        self.disconnect_requested = true;
        self.logged_on = false;
        self.logon_mode = 0;
        self.request_reconnect(RECONNECT_DELAY);
        self.disconnected();
    }

    // Connection-relative time is shared by all transports, including
    // while waiting for ENet and the application hello.
    pub(super) fn expire_account(&mut self, now: Duration) -> bool {
        let expired = self.options.auth_session.as_ref().is_some_and(|s| now >= s.expires_in);
        if expired {
            self.fail("Account session expired. Sign in again.");
        }
        expired
    }

    /// Once a frame, after the received packets.
    pub fn tick(&mut self, now: Duration) -> Result<(), String> {
        if self.expire_account(now) {
            return Ok(());
        }
        self.clock = now;
        // The original waits as long as a store is open.
        let store = self.in_store();
        let link = self.replies.update(now, self.state == State::WorldLoaded, store);
        if link == crate::net_health::Link::Lost {
            self.log.event(format_args!("DISCONNECTED: Timeout exceeded"));
            self.disconnect_and_reconnect();
            return Ok(());
        }
        self.tick_windows(now);
        self.check_activation_timeout(now);
        self.advance_zoom();
        self.expire_notice();
        self.expire_grow_id_request(now);
        self.avatars.visual_time = now;
        self.tick_card_countdown(now);
        self.talk_bubbles.retain(|b| now < b.expires);
        self.tile_texts.retain(|t| now < t.expires);
        self.tick_tiles(now);
        self.run_pending_calls(now)?;
        if self.deadline.is_some_and(|deadline| now >= deadline) {
            self.miss_deadline();
        }
        Ok(())
    }

    fn miss_deadline(&mut self) {
        if self.state == State::AwaitAcceptance {
            self.admission_timeout_detail = Some(if self.call_pending(ACCEPT) {
                "Login acceptance was queued but delayed."
            } else if !self.admission.is_empty() {
                "Messages arrived without login confirmation."
            } else {
                "No application message arrived after the greeting."
            });
        }
        // 5.63 `Update` (0x14042975c): the 10 s connect deadline from InitConnection
        // expired before the ENet CONNECT event; logonMode 0, retry after 30 s.
        // The later deadlines are rewrite policy and stay final.
        if self.profile.modern() && self.state == State::Connecting {
            self.logged_on = false;
            self.logon_mode = 0;
            self.request_reconnect(CONNECT_TIMEOUT_RECONNECT_DELAY);
        }
        self.fail(match self.state {
            State::Connecting => "ENet connection timed out before the connect event",
            State::AwaitHello => "Connected, but waiting for the server hello timed out",
            State::AwaitAcceptance => ADMISSION_TIMEOUT,
            State::AwaitItems { .. } => "Item transfer timed out",
            State::CheckingMedia | State::ItemsValidated { .. } => "Media validation timed out",
            State::AwaitWorldSelect => "Waiting for world selection timed out",
            State::JoiningWorld => "World entry timed out",
            _ => "Session timed out",
        });
    }

    pub fn status(&self) -> String {
        match &self.state {
            State::Connecting => "Connecting to game server...".into(),
            State::AwaitHello => "Connected; waiting for application hello...".into(),
            State::AwaitAcceptance => {
                self.server_message.clone().unwrap_or("Login sent; waiting for acceptance...".into())
            }
            State::AwaitItems { .. } => "Login accepted; downloading item database...".into(),
            State::ItemsValidated { count, version, source, .. } => format!(
                "Item database validated: {count} items, version {version} ({source:?}). Media validation and world entry are next."
            ),
            State::CheckingMedia => "Checking and updating required game files...".into(),
            State::AwaitWorldSelect => "Required files verified; requesting world selection...".into(),
            State::WorldSelectReady => "World selection received.".into(),
            State::JoiningWorld => "Requesting world...".into(),
            State::WorldLoaded => "World loaded.".into(),
            State::Disconnected => "Disconnected from game server.".into(),
            State::Failed(error) if self.logon_rejected => self.server_message.as_ref().unwrap_or(error).clone(),
            State::Failed(error) if error == ADMISSION_TIMEOUT => match self.server_message.as_deref() {
                Some(message) => format!("{error}. Last server message: {message}"),
                None => {
                    let phase = if self.redirect_count > 0 { " after transfer" } else { "" };
                    format!("{error}{phase}. {}", self.admission_timeout_detail.unwrap_or(""))
                }
            },
            State::Failed(error) => error.clone(),
        }
    }
}
