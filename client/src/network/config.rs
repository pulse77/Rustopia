use crate::protocol::ProtocolVersion;

#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub enum TransportMode {
    #[default]
    Private,
    /// Native client datagram framing on an explicitly selected private endpoint.
    ModernPrivate,
    StandardPublic,
    ModernLive,
}

impl TransportMode {
    pub fn permits_public(self) -> bool {
        matches!(self, Self::StandardPublic | Self::ModernLive)
    }
}

#[derive(Clone, Default)]
pub struct ConnectionOptions {
    pub profile: ProtocolVersion,
    pub skin_color: Option<u32>,
    /// Explicit 2.994 credentials. Kept out of Debug and status messages.
    pub grow_id: Option<(String, String)>,
    /// Fresh text for the initial login; deliberately no Debug implementation.
    pub login: Option<String>,
    /// Full game-server login template when the initial payload is token-only.
    pub transfer_login: Option<String>,
    /// Local consent/age records forwarded by the native login builder.
    pub player_age: Option<i32>,
    pub gdpr: Option<i32>,
    /// `meta` value returned by `server_data.php` for this connection.
    pub meta: Option<String>,
    /// `proto` value from `server_data.php` (5.63 stores it at NetGame+0xdc0,
    /// default 0). Packet 17 reads its effect ID differently from 44 on.
    pub server_proto: u32,
    pub transport: TransportMode,
    /// Identity-provider session for 5.62. Only the opaque token enters the
    /// game login; the password is never stored here.
    pub auth_session: Option<crate::network::auth::AuthSession>,
}
impl ConnectionOptions {
    pub fn validate(&self) -> Result<(), String> {
        if matches!(self.transport, TransportMode::ModernLive | TransportMode::ModernPrivate) && !self.profile.modern() {
            return Err("Modern transport requires the modern profile".into());
        }
        if let Some((name, password)) = &self.grow_id {
            if self.profile.modern() {
                return Err("GrowID fields require the 2.994 profile; modern authentication uses a login template".into());
            }
            if name.is_empty()
                || password.is_empty()
                || name.len() > 18
                || password.len() > 18
                || [name, password]
                    .iter()
                    .any(|s| s.bytes().any(|b| b.is_ascii_control() || b == b'|'))
            {
                return Err(
                    "Enter a GrowID and password of at most 18 characters without protocol delimiters or control characters"
                        .into(),
                );
            }
        }
        for text in [&self.login, &self.transfer_login].into_iter().flatten() {
            if text.is_empty()
                || text.len() > 64 * 1024
                || text.contains(['\0', '\r'])
                || text.lines().any(|line| !line.contains('|'))
            {
                return Err(
                    "login template must contain bounded LF-separated key|value lines without NUL"
                        .into(),
                );
            }
            if text.lines().any(|line| line.starts_with("action|")) {
                return Err("login template cannot contain actions".into());
            }
        }
        if !self.profile.modern()
            && (self.login.is_some() || self.transfer_login.is_some() || self.skin_color.is_some())
        {
            return Err("login templates and --skin-color require --protocol 5.62".into());
        }
        if let Some(meta) = &self.meta {
            if meta.is_empty()
                || meta.len() > 256
                || meta
                    .bytes()
                    .any(|b| !b.is_ascii_graphic() || b == b'|' || b == b'\\')
            {
                return Err("server meta must be 1..=256 printable bytes without | or \\.".into());
            }
        }
        if let Some(session) = &self.auth_session {
            if !self.profile.modern() {
                return Err("account sessions require --protocol 5.62".into());
            }
            if session.token.is_empty() || session.token.as_str().len() > 4096 {
                return Err("account session has an invalid token".into());
            }
            // Empty until the game server names a web sign-in. Grow ID entry has
            // its own stricter check; this one protects the login text.
            let name = &session.account.name;
            if name.len() > 64 || name.chars().any(|c| c.is_control() || c == '|') {
                return Err("account session has an invalid name".into());
            }
            if self.login.is_some() {
                return Err("choose either --login-file or an account session, not both".into());
            }
        }
        if self.auth_session.is_some() && self.grow_id.is_some() {
            return Err("account sessions and legacy GrowID fields cannot be combined".into());
        }
        Ok(())
    }
}

// Resolve the transfer source once. An explicit fixture template overrides
// the initial sign-in source, including an authenticated fixture session.
pub(super) enum TransferSource<'a> {
    Guest,
    Account(&'a super::auth::AuthSession),
    Template(&'a str),
}

impl ConnectionOptions {
    pub(super) fn transfer_source(&self) -> Result<TransferSource<'_>, String> {
        if let Some(template) = &self.transfer_login {
            return Ok(TransferSource::Template(template));
        }
        if let Some(session) = &self.auth_session {
            return Ok(TransferSource::Account(session));
        }
        match self.login.as_deref() {
            Some(text) if text.lines().any(|l| l.starts_with("ltoken|")) => Err(
                "redirect needs a fresh full game login template (--transfer-login-file); token-only login cannot supply device/account fields".into(),
            ),
            Some(text) => Ok(TransferSource::Template(text)),
            None => Ok(TransferSource::Guest),
        }
    }
}

#[test]
fn legacy_cannot_select_modern_transport() {
    let options = ConnectionOptions {
        profile: ProtocolVersion::Legacy2994,
        transport: TransportMode::ModernLive,
        ..Default::default()
    };
    assert!(options.validate().is_err());
    assert!(!TransportMode::default().permits_public());
}
