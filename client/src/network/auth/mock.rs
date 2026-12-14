//! Test-only provider. No service is contacted and no production token is used.
use super::provider::{AuthError, AuthJob, AuthProvider, spawn_job, validate_credentials};
use super::state::{AccountInfo, AuthSession, SessionToken};
use std::sync::{
    Arc,
    atomic::{AtomicBool, AtomicU64, Ordering},
};
use std::time::Duration;

static NEXT_JOB: AtomicU64 = AtomicU64::new(1);

#[derive(Clone)]
pub struct MockProvider {
    result: Result<AuthSession, AuthError>,
    delay: Duration,
}

impl MockProvider {
    pub fn success(account: &str) -> Self {
        Self {
            result: Ok(AuthSession {
                token: SessionToken::new(format!("mock-token-{account}")),
                account: AccountInfo::new(account, "growtopia", 2),
                expires_in: Duration::from_secs(120),
            }),
            delay: Duration::ZERO,
        }
    }
    pub fn rejected(message: &str) -> Self {
        Self {
            result: Err(AuthError::InvalidCredentials(message.into())),
            delay: Duration::ZERO,
        }
    }
    pub fn with_error(error: AuthError) -> Self {
        Self {
            result: Err(error),
            delay: Duration::ZERO,
        }
    }
    pub fn delayed(mut self, delay: Duration) -> Self {
        self.delay = delay;
        self
    }
}

impl AuthProvider for MockProvider {
    fn begin(&self, username: &str, password: &str) -> Result<AuthJob, String> {
        validate_credentials(username, password)?;
        let result = self.result.clone();
        let delay = self.delay;
        let cancel = Arc::new(AtomicBool::new(false));
        let id = NEXT_JOB.fetch_add(1, Ordering::Relaxed);
        Ok(spawn_job(
            id,
            Duration::from_secs(30),
            cancel,
            move |cancel| {
                if !delay.is_zero() {
                    std::thread::sleep(delay);
                }
                if cancel.load(Ordering::Relaxed) {
                    Err(AuthError::Cancelled)
                } else {
                    result
                }
            },
        ))
    }
    fn logout(&self, _token: &SessionToken) {}
}
