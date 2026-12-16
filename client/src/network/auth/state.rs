//! Authentication states are deliberately independent from connection/world
//! states. A transport acceptance alone does not authenticate an account.

use std::fmt;
use std::time::{Duration, Instant};

/// Opaque game-login token. Debug and status output must never include it.
#[derive(Clone, Default, PartialEq, Eq)]
pub struct SessionToken(String);

impl SessionToken {
    pub fn new(value: impl Into<String>) -> Self {
        Self(value.into())
    }
    pub fn as_str(&self) -> &str {
        &self.0
    }
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}
impl fmt::Debug for SessionToken {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("<redacted-token>")
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AccountInfo {
    /// Empty after a Google, Apple or other web sign-in until the game server
    /// names the account: the login page never does.
    pub name: String,
    pub account_type: String,
    pub age: i32,
}

impl AccountInfo {
    pub fn new(name: impl Into<String>, account_type: impl Into<String>, age: i32) -> Self {
        Self {
            name: name.into(),
            account_type: account_type.into(),
            age,
        }
    }
    /// Take the server-confirmed name when the provider supplied none. A known
    /// name is never replaced, so a later mismatch is still rejected.
    pub fn adopt_name(&mut self, confirmed: &str) {
        if self.name.is_empty() {
            self.name = confirmed.to_owned();
        }
    }
}

#[derive(Clone, PartialEq, Eq)]
pub struct AuthSession {
    pub token: SessionToken,
    pub account: AccountInfo,
    pub expires_in: Duration,
}
impl AuthSession {
    pub fn expires_at(&self) -> Instant {
        Instant::now() + self.expires_in
    }
}
impl fmt::Debug for AuthSession {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AuthSession")
            .field("token", &"<redacted-token>")
            .field("account", &self.account)
            .field("expires_in", &self.expires_in)
            .finish()
    }
}

#[derive(Clone, PartialEq, Eq)]
pub enum AuthState {
    /// No account session; a guest connection is still allowed.
    LoggedOut,
    /// The user explicitly chose guest mode. This is not an account.
    Guest,
    /// Credential submission is in flight.
    Authenticating {
        attempt: u64,
    },
    /// The identity provider accepted the account; the game server has not
    /// confirmed admission yet.
    AwaitingGameServer {
        account: AccountInfo,
        token: SessionToken,
        expires_at: Instant,
    },
    /// The game server accepted the authenticated token.
    Authenticated {
        account: AccountInfo,
        token: SessionToken,
        expires_at: Instant,
    },
    Rejected {
        message: String,
    },
    Expired {
        message: String,
    },
    Cancelled,
}

impl fmt::Debug for AuthState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::LoggedOut => f.write_str("LoggedOut"),
            Self::Guest => f.write_str("Guest"),
            Self::Authenticating { attempt } => f
                .debug_struct("Authenticating")
                .field("attempt", attempt)
                .finish(),
            Self::AwaitingGameServer {
                account,
                expires_at,
                ..
            } => f
                .debug_struct("AwaitingGameServer")
                .field("account", account)
                .field("token", &"<redacted-token>")
                .field("expires_at", expires_at)
                .finish(),
            Self::Authenticated {
                account,
                expires_at,
                ..
            } => f
                .debug_struct("Authenticated")
                .field("account", account)
                .field("token", &"<redacted-token>")
                .field("expires_at", expires_at)
                .finish(),
            Self::Rejected { message } => f
                .debug_struct("Rejected")
                .field("message", message)
                .finish(),
            Self::Expired { message } => {
                f.debug_struct("Expired").field("message", message).finish()
            }
            Self::Cancelled => f.write_str("Cancelled"),
        }
    }
}

impl Default for AuthState {
    fn default() -> Self {
        Self::LoggedOut
    }
}

impl AuthState {
    pub fn token(&self) -> Option<&SessionToken> {
        match self {
            Self::AwaitingGameServer { token, .. } | Self::Authenticated { token, .. } => {
                Some(token)
            }
            _ => None,
        }
    }
    pub fn account(&self) -> Option<&AccountInfo> {
        match self {
            Self::AwaitingGameServer { account, .. } | Self::Authenticated { account, .. } => {
                Some(account)
            }
            _ => None,
        }
    }
    pub fn is_authenticated(&self) -> bool {
        matches!(self, Self::Authenticated { .. }) && !self.is_expired(Instant::now())
    }
    /// The provider job is already gone while the game server is pending.
    pub fn cancel_pending(&mut self) -> bool {
        if !self.is_busy() {
            return false;
        }
        *self = Self::Cancelled;
        true
    }
    pub fn is_busy(&self) -> bool {
        matches!(
            self,
            Self::Authenticating { .. } | Self::AwaitingGameServer { .. }
        )
    }
    pub fn is_account(&self) -> bool {
        self.token().is_some()
    }
    pub fn is_expired(&self, now: Instant) -> bool {
        match self {
            Self::AwaitingGameServer { expires_at, .. }
            | Self::Authenticated { expires_at, .. } => now >= *expires_at,
            _ => false,
        }
    }
    /// Invalidate game admission without restarting the identity provider's clock.
    pub fn require_confirmation(&mut self) {
        if let Self::Authenticated {
            account,
            token,
            expires_at,
        } = self
        {
            *self = Self::AwaitingGameServer {
                account: account.clone(),
                token: token.clone(),
                expires_at: *expires_at,
            };
        }
    }
    /// Only admission starts the confirmation clock. Returns true once per
    /// confirmed connection. The transport and endpoint are deliberately opaque.
    pub fn observe_admission(
        &mut self,
        admitted: bool,
        confirmed: Option<&str>,
        deadline: &mut Option<Instant>,
        now: Instant,
    ) -> Result<bool, &'static str> {
        if self.is_expired(now) {
            let reason = "Session expired. Sign in again.";
            *self = Self::Expired {
                message: reason.into(),
            };
            *deadline = None;
            return Err(reason);
        }
        if !admitted || confirmed.is_none() {
            self.require_confirmation();
        }
        if !admitted || !self.is_account() {
            *deadline = None;
            return Ok(false);
        }
        if let (
            Some(name),
            Self::AwaitingGameServer { account, .. } | Self::Authenticated { account, .. },
        ) = (confirmed.filter(|name| !name.is_empty()), &mut *self)
        {
            account.adopt_name(name);
        }
        let reason = match confirmed.filter(|name| !name.is_empty()) {
            Some(name)
                if self
                    .account()
                    .is_some_and(|a| name.eq_ignore_ascii_case(&a.name)) =>
            {
                *deadline = None;
                if let Self::AwaitingGameServer {
                    account,
                    token,
                    expires_at,
                } = self
                {
                    *self = Self::Authenticated {
                        account: account.clone(),
                        token: token.clone(),
                        expires_at: *expires_at,
                    };
                    return Ok(true);
                }
                return Ok(false);
            }
            Some(_) => "Game server confirmed a different account identity.",
            None if now < *deadline.get_or_insert_with(|| now + Duration::from_secs(10)) => {
                return Ok(false);
            }
            None => "Game server did not confirm the account identity.",
        };
        *deadline = None;
        *self = Self::Rejected {
            message: reason.into(),
        };
        Err(reason)
    }
    /// Reconstruct the provider session for a game connection, preserving the
    /// remaining lifetime. Returns None for guest/rejected states.
    pub fn session(&self) -> Option<AuthSession> {
        match self {
            Self::AwaitingGameServer {
                account,
                token,
                expires_at,
            }
            | Self::Authenticated {
                account,
                token,
                expires_at,
            } => {
                let remaining = expires_at.checked_duration_since(Instant::now())?;
                if remaining.is_zero() {
                    return None;
                }
                Some(AuthSession {
                    token: token.clone(),
                    account: account.clone(),
                    expires_in: remaining,
                })
            }
            _ => None,
        }
    }
    pub fn status_line(&self) -> Option<String> {
        match self {
            Self::LoggedOut | Self::Guest => None,
            Self::Authenticating { .. } => Some("Signing in...".into()),
            Self::AwaitingGameServer { .. } => {
                Some("Signed in; waiting for game-server confirmation...".into())
            }
            Self::Authenticated { account, .. } => Some(format!("Signed in as {}", account.name)),
            Self::Rejected { message } | Self::Expired { message } => Some(message.clone()),
            Self::Cancelled => Some("Sign-in cancelled.".into()),
        }
    }
}
