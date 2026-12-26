//! Own the sign-in attempt, confirmation clock and game admission transitions.
//! Presentation, page navigation and input buffers stay in the UI.
use super::{AuthState, diagnostics, interactive::Attempt};
use crate::network::{Connection, State};
use std::{net::SocketAddr, time::Instant};

pub struct Controller {
    pub state: AuthState,
    attempt: u64,
    job: Option<Attempt>,
    confirmation: Option<Instant>,
}

pub struct Ready {
    pub route: Option<(SocketAddr, String)>,
    pub message: String,
}

pub enum Progress {
    Pending,
    Confirmed,
    Ended(String),
}

impl Controller {
    pub fn new(state: AuthState) -> Self {
        Self {
            state,
            attempt: 0,
            job: None,
            confirmation: None,
        }
    }

    pub fn begin(
        &mut self,
        live: bool,
        server: &str,
        provider: &str,
        name: &str,
        password: &str,
    ) -> Result<(), String> {
        self.cancel();
        let job = Attempt::begin(
            live,
            server,
            provider,
            name.trim(),
            password,
            self.attempt.wrapping_add(1),
        )
        .inspect_err(|message| {
            self.state = AuthState::Rejected {
                message: message.clone(),
            }
        })?;
        self.start(job);
        if live {
            diagnostics::record("sign-in started");
        }
        Ok(())
    }

    /// Sign in on the official login page, with Google for example.
    #[cfg(any(windows, target_os = "linux", target_os = "ios"))]
    pub fn begin_web(&mut self) {
        self.cancel();
        self.start(Attempt::begin_web(self.attempt.wrapping_add(1)));
        diagnostics::record("web sign-in started");
    }

    /// Reconnect after a web sign-in: rerun server discovery and keep the current
    /// session token, as 5.63 keeps it for its validate-token path. The window is
    /// not reopened. Fails when no unexpired session token is left.
    #[cfg(any(windows, target_os = "linux"))]
    pub fn begin_reconnect(&mut self) -> Result<(), String> {
        let session = self
            .state
            .session()
            .ok_or("Session expired. Sign in again.")?;
        self.cancel();
        self.start(Attempt::reconnect(self.attempt.wrapping_add(1), session));
        diagnostics::record("reconnect sign-in started");
        Ok(())
    }

    fn start(&mut self, job: Attempt) {
        self.attempt = job.id();
        self.state = AuthState::Authenticating {
            attempt: self.attempt,
        };
        self.job = Some(job);
    }

    pub fn poll(&mut self) -> Option<Result<Ready, super::AuthError>> {
        let job = self.job.as_mut()?;
        let result = job.poll()?;
        let id = job.id();
        self.job = None;
        if !matches!(self.state, AuthState::Authenticating { attempt } if attempt == id) {
            return None;
        }
        Some(match result {
            Ok(admission) => {
                let session = admission.session;
                let name = match session.account.name.as_str() {
                    "" => String::new(),
                    name => format!(" as {name}"),
                };
                let message =
                    format!("Connecting{name}; waiting for game-server confirmation...");
                self.state = AuthState::AwaitingGameServer {
                    expires_at: session.expires_at(),
                    account: session.account,
                    token: session.token,
                };
                Ok(Ready {
                    route: admission.route,
                    message,
                })
            }
            Err(error) => {
                let message = error.message();
                self.state = if error.is_expired() {
                    AuthState::Expired {
                        message: message.clone(),
                    }
                } else {
                    AuthState::Rejected {
                        message: message.clone(),
                    }
                };
                Err(error)
            }
        })
    }

    pub fn cancel(&mut self) -> bool {
        self.confirmation = None;
        let job = self.job.take();
        let pending = self.state.cancel_pending();
        if let Some(mut job) = job {
            job.cancel();
            return true;
        }
        pending
    }

    pub fn expire_if_due(&mut self, now: Instant) -> Option<String> {
        if !self.state.is_expired(now) {
            return None;
        }
        self.cancel();
        let message = "Session expired. Sign in again.".to_owned();
        self.state = AuthState::Expired {
            message: message.clone(),
        };
        Some(message)
    }

    pub fn require_confirmation(&mut self) {
        self.state.require_confirmation();
        self.confirmation = None;
    }

    pub fn observe(
        &mut self,
        connection: &mut Connection,
        live: bool,
        account: bool,
        now: Instant,
    ) -> Progress {
        if !account {
            self.state = AuthState::Guest;
            return Progress::Pending;
        }
        let session = &connection.session;
        if session.logon_rejected {
            if live {
                diagnostics::record("game login rejected");
            }
            self.cancel();
            let message = session
                .server_message
                .clone()
                .unwrap_or_else(|| "Game server rejected the account session.".into());
            self.state = match session.rejection_reason() {
                crate::network::session::Rejection::Expired => AuthState::Expired {
                    message: message.clone(),
                },
                crate::network::session::Rejection::Rejected => AuthState::Rejected {
                    message: message.clone(),
                },
            };
            return Progress::Ended(message);
        }
        if matches!(session.state, State::Failed(_) | State::Disconnected) {
            self.cancel();
            self.state = AuthState::LoggedOut;
            let mut status = connection.status();
            if live && session.state == State::Disconnected {
                status.push_str(" Sign in again to reconnect.");
            }
            return Progress::Ended(status);
        }
        match self.state.observe_admission(
            confirmation_ready(&session.state, session.confirmed_account.is_some()),
            session.confirmed_account.as_deref(),
            &mut self.confirmation,
            now,
        ) {
            Ok(true) => {
                if live {
                    diagnostics::record("account confirmed");
                }
                Progress::Confirmed
            }
            Ok(false) => Progress::Pending,
            Err(reason) => {
                if live {
                    diagnostics::record("account confirmation failed");
                }
                connection.session.quit();
                connection.poll();
                Progress::Ended(reason.into())
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn invalid_attempt_and_cancel_leave_no_pending_work() {
        let mut controller = Controller::new(AuthState::LoggedOut);
        assert!(controller.begin(false, "", "", "", "").is_err());
        assert!(matches!(controller.state, AuthState::Rejected { .. }));
        assert!(controller.poll().is_none());
        controller.state = AuthState::Authenticating { attempt: 1 };
        controller.confirmation = Some(Instant::now());
        assert!(controller.cancel());
        assert!(controller.confirmation.is_none());
        assert_eq!(controller.state, AuthState::Cancelled);
        assert!(!controller.cancel());
    }
}


// The updater has its own deadlines. Validate an early identity immediately,
// including a mismatched name, but don't charge downloads to the identity timer.
fn confirmation_ready(state: &State, identity_received: bool) -> bool {
    state.admitted() && (identity_received || !matches!(state,
        State::AwaitItems { .. } | State::ItemsValidated { .. } | State::CheckingMedia))
}

#[test]
fn updates_do_not_spend_the_identity_budget() {
    for state in [State::AwaitItems { hash: 1 }, State::CheckingMedia] {
        assert!(!confirmation_ready(&state, false));
        assert!(confirmation_ready(&state, true));
    }
    assert!(!confirmation_ready(&State::AwaitAcceptance, true));
    assert!(confirmation_ready(&State::AwaitWorldSelect, false));
    assert!(confirmation_ready(&State::WorldSelectReady, false));
}

#[test]
fn updater_wait_keeps_expiry_and_identity_checks() {
    use super::state::{AccountInfo, SessionToken};
    let now=Instant::now();
    let waiting=|| AuthState::AwaitingGameServer {
        account:AccountInfo::new("Fixture","test",0),
        token:SessionToken::new("fixture"),
        expires_at:now+std::time::Duration::from_secs(120),
    };
    let mut timer=None;
    let mut auth=waiting();
    for seconds in [0,11,80] {
        assert_eq!(auth.observe_admission(confirmation_ready(&State::CheckingMedia,false),None,&mut timer,now+std::time::Duration::from_secs(seconds)),Ok(false));
        assert!(timer.is_none());
    }
    assert_eq!(auth.observe_admission(true,Some("Fixture"),&mut timer,now+std::time::Duration::from_secs(81)),Ok(true));
    assert!(waiting().observe_admission(confirmation_ready(&State::CheckingMedia,true),Some("Other"),&mut timer,now).is_err());
    assert!(waiting().observe_admission(false,None,&mut timer,now+std::time::Duration::from_secs(121)).is_err());
}
