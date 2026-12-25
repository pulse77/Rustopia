//! What the server says while the player signs in: notices, refusals, and counts of what arrived
//! for the case that no answer does.
use super::*;

const VERIFICATION_NOTICE: &str = "Account verification required. Check your registered email for the device verification request. After verifying, sign in again.";

pub(in crate::network) enum Rejection {
    Expired,
    Rejected,
}

// Admission diagnostics contain no packet bytes, callback names or user data.
#[derive(Default)]
pub(crate) struct AdmissionTraffic {
    counts: BTreeMap<&'static str, u32>,
}

impl AdmissionTraffic {
    pub(super) fn note(&mut self, kind: &'static str) {
        let count = self.counts.entry(kind).or_default();
        *count = count.saturating_add(1);
    }

    pub(super) fn is_empty(&self) -> bool {
        self.counts.is_empty()
    }

    pub(crate) fn summary(&self) -> String {
        self.counts.iter().map(|(label, count)| format!("{label}={count}")).collect::<Vec<_>>().join(", ")
    }
}

// Fixed UI labels only. Never echo arbitrary generic text or follow links.
pub(super) fn known_login_notice(message: &str) -> Option<&'static str> {
    let lower = message.to_ascii_lowercase();
    [
        ("advanced account protection", VERIFICATION_NOTICE),
        ("account verification required", VERIFICATION_NOTICE),
        ("server overloaded", "Server overloaded. Try again later."),
        ("too many people logging in", "Too many people logging in. Try again later."),
        ("undergoing maintenance", "The server is undergoing maintenance. Try again later."),
        ("update required", "Update required. Check that the client version is supported."),
        ("server requesting that you re-logon", "The server asked you to sign in again."),
        ("the server asked you to sign in again", "The server asked you to sign in again."),
    ]
    .into_iter()
    .find_map(|(key, label)| lower.contains(key).then_some(label))
}

/// The start of a server text, for a notice.
fn excerpt(text: &[u8]) -> std::borrow::Cow<'_, str> {
    String::from_utf8_lossy(&text[..text.len().min(512)])
}

impl Session {
    /// Counts what arrives while the login waits for its acceptance.
    pub(super) fn note_admission_traffic(&mut self, message: &Message) {
        if self.state != State::AwaitAcceptance {
            return;
        }
        self.admission.note(match message {
            Message::Hello => "greeting",
            Message::Generic(_) => "generic text",
            Message::Text(_) => "game text",
            Message::Tracking(_) => "tracking",
            Message::ClientLogRequest => "log request",
            // `note_admission_call` counts these by their name.
            Message::Update(update) if update.subtype == 1 => return,
            Message::Update(update) if update.subtype == 22 => "keepalive",
            Message::Update(_) => "update",
            Message::Unknown(_) => "unknown",
        });
    }

    pub(super) fn note_admission_call(&mut self, name: &Option<Variant>) {
        if self.state != State::AwaitAcceptance {
            return;
        }
        let kind = match name {
            Some(Variant::String(name)) => match name.as_slice() {
                b"OnDialogRequest" | b"OnDialogRequestRML" => "dialog",
                b"SetHasGrowID" | b"GrowIDChanged" => "account",
                b"OnConsoleMessage" | b"OnTextOverlay" | b"OnAddNotification" => "notice",
                b"OnRequestWorldSelectMenu" => "world menu",
                b"OnSendToServer" => "transfer",
                b"OnSetNpcXMLIndexes" => "npc settings",
                b"OnOverrideGDPRFromServer" => "privacy settings",
                b"OnSetRoleSkinsAndTitles" => "role settings",
                ACCEPT => "acceptance",
                _ => "other callback",
            },
            _ => "unknown",
        };
        self.admission.note(kind);
        // Preserve callback arrival order even if a redirect clears the summary.
        if self.admission_events.len() < 64 {
            self.admission_events.push_back(kind);
        }
    }

    /// Account telemetry: the player's level, or that the sign-in went wrong.
    pub(super) fn receive_tracking(&mut self, text: &[u8]) {
        let previous = self.stats.level;
        if self.stats.update(text) && self.state == State::AwaitAcceptance {
            self.admission.note("authentication warning");
            self.server_message.get_or_insert_with(|| "Server reported an authentication error.".into());
        }
        if let Some(level) = self.stats.level
            && previous.is_some_and(|old| level > old)
        {
            self.push_console_line(format!("Level up! Level {level}"));
        }
    }

    pub(super) fn receive_generic_text(&mut self, text: &[u8]) {
        if !self.receive_notice_action(text, true) && self.state == State::AwaitAcceptance {
            self.receive_known_notice(text);
        }
    }

    /// Notices that come as an overlay instead. Never display arbitrary callback data.
    pub(super) fn receive_overlay_notice(&mut self, values: &[Option<Variant>]) {
        for value in values {
            if let Some(Variant::String(text)) = value
                && self.receive_known_notice(text)
            {
                break;
            }
        }
    }

    /// Shows the fixed label of a notice, if it has one.
    fn receive_known_notice(&mut self, text: &[u8]) -> bool {
        let line = excerpt(text);
        let known = known_login_notice(&line).is_some();
        if known {
            self.login_notice(&line);
        }
        known
    }

    /// `action|log`, `logon_fail` and `logoff`. False for any other text.
    pub(super) fn receive_notice_action(&mut self, text: &[u8], generic: bool) -> bool {
        let action = wire::field(text, b"action").map(|v| v.trim_ascii());
        let rejected = matches!(action, Some(b"logon_fail" | b"logoff"));
        if !rejected && action != Some(b"log") {
            return false;
        }
        if let Some(bytes) = wire::field(text, b"msg") {
            if !generic && !rejected && self.state == State::WorldLoaded {
                self.activation_notice(bytes);
            }
            let line = excerpt(bytes);
            self.note_required_version(&line);
            // Generic text may contain private fields. Only use fixed labels there.
            let safe = if generic { known_login_notice(&line) } else { Some(line.as_ref()) };
            if let Some(message) = safe {
                if self.state == State::AwaitAcceptance {
                    self.login_notice(message);
                } else if !generic {
                    self.server_message = Some(message.to_owned());
                }
                if !rejected {
                    self.push_console_line(message.to_owned());
                }
            }
        }
        if rejected && self.profile.modern() {
            self.receive_logoff(action == Some(b"logon_fail"));
        } else if rejected {
            self.reject("server rejected login or logged off");
        }
        true
    }

    /// 5.63 `OnTextGameMessage` (0x140561ba5..0x140561bf5).
    /// `logon_fail`: logonMode 0 runs `Kill` (type 3 `action|quit`, final); any other
    /// logonMode runs `Disconnect(false)`, which reconnects after 2000 ms.
    /// `logoff`: only `enet_peer_disconnect`; the DISCONNECT event that follows
    /// reconnects when logged on and is final otherwise.
    fn receive_logoff(&mut self, logon_fail: bool) {
        if logon_fail && self.logon_mode != 0 {
            self.log.event(format_args!("logon_fail after transfer lmode={}: reconnecting", self.logon_mode));
            self.disconnect_and_reconnect();
        } else if logon_fail {
            self.reject("server rejected login");
            self.quitting = true;
            self.outgoing.game_message("action|quit");
        } else {
            self.disconnect_requested = true;
            if !self.logged_on {
                self.logon_rejected = true;
            }
        }
    }

    fn reject(&mut self, error: &str) {
        self.logon_rejected = true;
        if !matches!(self.state, State::Failed(_)) {
            self.fail(error);
        }
    }

    fn note_required_version(&mut self, message: &str) {
        if self.state == State::AwaitAcceptance
            && let Some(version) = crate::protocol::required_version(message)
        {
            self.required_version = Some(version);
        }
    }

    pub(super) fn login_notice(&mut self, message: &str) {
        if self.state != State::AwaitAcceptance || message.trim().is_empty() {
            return;
        }
        self.note_required_version(message);
        if let Some(notice) = known_login_notice(message) {
            self.server_message = Some(notice.into());
            if notice == VERIFICATION_NOTICE {
                self.logon_rejected = true;
                self.fail(notice);
            }
        } else if self.server_message.as_deref().and_then(known_login_notice).is_none() {
            // Keep a specific reason if an unrelated progress line follows it.
            self.server_message = Some(message.to_owned());
        }
    }

    // The server supplies free text for some rejections. Keep this legacy
    // fallback isolated from UI state transitions.
    pub(in crate::network) fn rejection_reason(&self) -> Rejection {
        let message = self.server_message.as_deref().unwrap_or_default();
        if message.to_ascii_lowercase().contains("expired") { Rejection::Expired } else { Rejection::Rejected }
    }
}
