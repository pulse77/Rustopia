//! A GUI attempt owns its discovery result. No live credential can be routed
//! through the editable fixture URL or a manually entered game address.
use super::provider::{spawn_job, validate_credentials};
use super::{
    AccountInfo, AuthError, AuthJob, AuthProvider, AuthSession, HttpAuthProvider, SessionToken,
};
use crate::network::official_login;
use std::{net::SocketAddr, time::Duration};

pub struct Admission {
    pub session: AuthSession,
    pub route: Option<(SocketAddr, String)>,
}

pub enum Attempt {
    Private(AuthJob),
    Live(AuthJob<Admission>),
}

impl Attempt {
    pub fn begin(
        live: bool,
        server: &str,
        provider: &str,
        name: &str,
        password: &str,
        id: u64,
    ) -> Result<Self, String> {
        validate_credentials(name, password)?;
        if !live {
            let endpoint = server
                .trim()
                .parse::<SocketAddr>()
                .map_err(|_| "Enter a private server IP and port.")?;
            if !crate::network::is_private_endpoint(endpoint) {
                return Err(
                    "Local test sign-in requires a private game server. Use live mode for Grow ID."
                        .into(),
                );
            }
            return HttpAuthProvider::new(provider)?
                .begin(name, password)
                .map(Self::Private);
        }
        if name.len() > 18 || !name.bytes().all(|b| b.is_ascii_alphanumeric()) {
            return Err("Grow ID must be 1 to 18 letters or digits.".into());
        }
        let name = name.to_owned();
        let password = password.to_owned();
        Ok(Self::Live(spawn_job(
            id,
            Duration::from_secs(90),
            Default::default(),
            move |cancel| {
                let login = official_login::sign_in(&name, &password, cancel).map_err(|failure| {
                    if cancel.load(std::sync::atomic::Ordering::Relaxed) {
                        return AuthError::Cancelled;
                    }
                    failure.record();
                    if failure.retryable() {
                        AuthError::Unavailable(failure.message())
                    } else {
                        AuthError::Failed(failure.message())
                    }
                })?;
                admission(login)
            },
        )))
    }

    /// Google, Apple or Grow ID on the official page. The user may take minutes,
    /// so the window enforces its own limits inside this deadline.
    #[cfg(any(windows, target_os = "linux"))]
    pub fn begin_web(id: u64) -> Self {
        Self::Live(spawn_job(
            id,
            Duration::from_secs(900),
            Default::default(),
            |cancel| {
                let (route, session) = super::web_login::sign_in(cancel)?;
                live_admission(route.endpoint, route.meta, session)
            },
        ))
    }

    /// Google or Apple through the system browser sheet.
    #[cfg(target_os = "ios")]
    pub fn begin_web(id: u64) -> Self {
        Self::Live(spawn_job(
            id,
            Duration::from_secs(900),
            Default::default(),
            |cancel| {
                let (route, session) = super::ios_login::sign_in(cancel, crate::ios::browse)?;
                live_admission(route.endpoint, route.meta, session)
            },
        ))
    }

    /// Reconnect with an existing session: server discovery only, then the same
    /// token. The route comes from the new discovery response.
    #[cfg(any(windows, target_os = "linux"))]
    pub fn reconnect(id: u64, session: AuthSession) -> Self {
        Self::Live(spawn_job(
            id,
            Duration::from_secs(90),
            Default::default(),
            move |cancel| {
                let route = official_login::route(cancel).map_err(|failure| {
                    if cancel.load(std::sync::atomic::Ordering::Relaxed) {
                        return AuthError::Cancelled;
                    }
                    failure.record();
                    if failure.retryable() {
                        AuthError::Unavailable(failure.message())
                    } else {
                        AuthError::Failed(failure.message())
                    }
                })?;
                live_admission(route.endpoint, route.meta, session)
            },
        ))
    }

    pub fn id(&self) -> u64 {
        match self {
            Self::Private(job) => job.id(),
            Self::Live(job) => job.id(),
        }
    }

    pub fn cancel(&mut self) {
        match self {
            Self::Private(job) => job.cancel(),
            Self::Live(job) => job.cancel(),
        }
    }

    pub fn poll(&mut self) -> Option<Result<Admission, AuthError>> {
        match self {
            Self::Private(job) => job.poll().map(|result| {
                result.map(|session| Admission {
                    session,
                    route: None,
                })
            }),
            Self::Live(job) => job.poll(),
        }
    }
}

fn admission(login: official_login::OfficialLogin) -> Result<Admission, AuthError> {
    live_admission(
        login.endpoint,
        login.meta,
        AuthSession {
            token: SessionToken::new(login.token),
            account: AccountInfo::new(login.account, "growtopia", 2),
            // Same local session budget as the CLI, not an issuer-provided TTL.
            expires_in: Duration::from_secs(3600),
        },
    )
}

fn live_admission(
    endpoint: SocketAddr,
    meta: String,
    session: AuthSession,
) -> Result<Admission, AuthError> {
    if crate::network::is_private_endpoint(endpoint)
        || endpoint.ip().is_unspecified()
        || endpoint.ip().is_multicast()
        || endpoint.port() == 0
    {
        return Err(AuthError::Failed(
            "Invalid live game server address.".into(),
        ));
    }
    Ok(Admission {
        route: Some((endpoint, meta)),
        session,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    fn fixture(server: &str) -> official_login::OfficialLogin {
        official_login::OfficialLogin {
            endpoint: server.parse().unwrap(),
            login_url: String::new(),
            maintenance: None,
            account: "Test".into(),
            meta: "fixture".into(),
            token: "offline".into(),
        }
    }

    #[test]
    fn live_route_comes_from_the_same_response_as_the_session() {
        let result = admission(fixture("192.0.2.1:17091")).unwrap();
        assert_eq!(
            result.route,
            Some(("192.0.2.1:17091".parse().unwrap(), "fixture".into()))
        );
        assert_eq!(result.session.account.name, "Test");
        assert!(!format!("{:?}", result.session).contains("offline"));
    }

    #[test]
    fn mixed_providers_are_rejected_before_network_io() {
        assert!(admission(fixture("127.0.0.1:17091")).is_err());
        assert!(
            Attempt::begin(
                false,
                "192.0.2.1:17091",
                "http://127.0.0.1:17092/mock-auth",
                "Test",
                "dummy",
                1
            )
            .is_err()
        );
        assert!(Attempt::begin(true, "", "", "", "", 1).is_err());
    }
}
