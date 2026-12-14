use super::state::{AuthSession, SessionToken};
use std::fmt;
use std::sync::{
    Arc, Mutex,
    atomic::{AtomicBool, Ordering},
    mpsc::{self, Receiver, TryRecvError},
};
use std::time::Duration;

#[derive(Clone, PartialEq, Eq)]
pub enum AuthError {
    InvalidCredentials(String),
    UnknownAccount(String),
    Expired(String),
    Revoked(String),
    Maintenance(String),
    Timeout,
    Unavailable(String),
    Cancelled,
    Failed(String),
}
impl AuthError {
    pub fn message(&self) -> String {
        match self {
            Self::InvalidCredentials(message)
            | Self::UnknownAccount(message)
            | Self::Expired(message)
            | Self::Revoked(message)
            | Self::Maintenance(message)
            | Self::Unavailable(message)
            | Self::Failed(message) => message.clone(),
            Self::Timeout => "Authentication service did not respond in time.".into(),
            Self::Cancelled => "Sign-in cancelled.".into(),
        }
    }
    pub fn is_rejection(&self) -> bool {
        matches!(
            self,
            Self::InvalidCredentials(_)
                | Self::UnknownAccount(_)
                | Self::Expired(_)
                | Self::Revoked(_)
                | Self::Maintenance(_)
                | Self::Failed(_)
        )
    }
    pub fn is_expired(&self) -> bool {
        matches!(self, Self::Expired(_))
    }
}
impl fmt::Debug for AuthError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidCredentials(message) => {
                f.debug_tuple("InvalidCredentials").field(message).finish()
            }
            Self::UnknownAccount(message) => {
                f.debug_tuple("UnknownAccount").field(message).finish()
            }
            Self::Expired(message) => f.debug_tuple("Expired").field(message).finish(),
            Self::Revoked(message) => f.debug_tuple("Revoked").field(message).finish(),
            Self::Maintenance(message) => f.debug_tuple("Maintenance").field(message).finish(),
            Self::Timeout => f.write_str("Timeout"),
            Self::Unavailable(message) => f.debug_tuple("Unavailable").field(message).finish(),
            Self::Cancelled => f.write_str("Cancelled"),
            Self::Failed(message) => f.debug_tuple("Failed").field(message).finish(),
        }
    }
}

/// A provider is responsible for credential verification and token issuance.
/// It must not be given the game endpoint or world state.
pub trait AuthProvider: Send + Sync {
    fn begin(&self, username: &str, password: &str) -> Result<AuthJob, String>;
    fn logout(&self, token: &SessionToken);
}

/// One in-flight authentication attempt. Polling is non-blocking so the Bevy
/// loop can keep rendering and handling cancellation.
pub struct AuthJob<T = AuthSession> {
    id: u64,
    cancel: Arc<AtomicBool>,
    deadline: std::time::Instant,
    result: Mutex<Receiver<Result<T, AuthError>>>,
}
impl<T> AuthJob<T> {
    pub fn id(&self) -> u64 {
        self.id
    }
    pub fn poll(&mut self) -> Option<Result<T, AuthError>> {
        if self.cancel.load(Ordering::Relaxed) {
            return Some(Err(AuthError::Cancelled));
        }
        if std::time::Instant::now() >= self.deadline {
            self.cancel();
            return Some(Err(AuthError::Timeout));
        }
        let result = self
            .result
            .get_mut()
            .unwrap_or_else(|error| error.into_inner());
        match result.try_recv() {
            Ok(result) => Some(result),
            Err(TryRecvError::Empty) => None,
            Err(TryRecvError::Disconnected) => Some(Err(AuthError::Unavailable(
                "Authentication worker stopped.".into(),
            ))),
        }
    }
    pub fn cancel(&mut self) {
        self.cancel.store(true, Ordering::Relaxed);
    }
}
impl<T> Drop for AuthJob<T> {
    fn drop(&mut self) {
        self.cancel.store(true, Ordering::Relaxed);
    }
}

pub(super) fn validate_credentials(username: &str, password: &str) -> Result<(), String> {
    let username = username.trim();
    if username.is_empty() || username.len() > 64 {
        return Err("Enter the account name (1..64 characters).".into());
    }
    if password.is_empty() || password.len() > 128 {
        return Err("Enter the account password (1..128 characters).".into());
    }
    if [username, password].iter().any(|value| {
        value
            .bytes()
            .any(|byte| byte.is_ascii_control() || byte == b'|')
    }) {
        return Err("Account fields cannot contain control characters or |.".into());
    }
    Ok(())
}

/// Start a worker that is cancellable before it sends its result. The service
/// call itself must observe `cancel` where practical.
pub(super) fn spawn_job<T: Send + 'static, F>(
    id: u64,
    timeout: Duration,
    cancel: Arc<AtomicBool>,
    work: F,
) -> AuthJob<T>
where
    F: FnOnce(&AtomicBool) -> Result<T, AuthError> + Send + 'static,
{
    let (sender, receiver) = mpsc::channel();
    let deadline = std::time::Instant::now() + timeout;
    let worker_cancel = cancel.clone();
    std::thread::spawn(move || {
        if !worker_cancel.load(Ordering::Relaxed) {
            let result = work(&worker_cancel);
            if !worker_cancel.load(Ordering::Relaxed) {
                let _ = sender.send(result);
            }
        }
    });
    AuthJob {
        id,
        cancel,
        deadline,
        result: Mutex::new(receiver),
    }
}

#[test]
fn poll_expires_even_if_worker_is_still_blocked() {
    let (tx, rx) = mpsc::channel::<()>();
    let mut job = spawn_job(1, Duration::ZERO, Default::default(), move |_| {
        let _ = rx.recv();
        Ok(())
    });
    assert!(matches!(job.poll(), Some(Err(AuthError::Timeout))));
    assert!(job.cancel.load(Ordering::Relaxed));
    drop(tx);
}
