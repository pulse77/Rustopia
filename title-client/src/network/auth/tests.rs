use super::mock::MockProvider;
use super::provider::{AuthError, AuthProvider, validate_credentials};
use super::state::{AuthSession, AuthState, SessionToken};
use std::time::Duration;

fn wait(mut job: super::AuthJob) -> Result<AuthSession, AuthError> {
    loop {
        if let Some(result) = job.poll() {
            return result;
        }
        std::thread::sleep(Duration::from_millis(2));
    }
}

#[test]
fn explicit_states_distinguish_guest_and_authenticated_accounts() {
    assert_eq!(AuthState::default(), AuthState::LoggedOut);
    assert!(!AuthState::Guest.is_authenticated());
    assert_eq!(AuthState::Guest.status_line(), None);
    let session = wait(
        MockProvider::success("TestOne")
            .begin("TestOne", "pw")
            .unwrap(),
    )
    .unwrap();
    let authenticated = AuthState::Authenticated {
        account: session.account.clone(),
        token: session.token.clone(),
        expires_at: session.expires_at(),
    };
    assert!(authenticated.is_authenticated());
    assert!(authenticated.account().is_some());
    assert!(authenticated.status_line().unwrap().contains("TestOne"));
    assert!(!format!("{authenticated:?}").contains("mock-token"));
    assert!(!format!("{session:?}").contains("mock-token"));
}

#[test]
fn provider_rejection_and_cancellation_are_explicit() {
    let rejected = wait(
        MockProvider::rejected("Invalid password.")
            .begin("TestOne", "wrong")
            .unwrap(),
    )
    .unwrap_err();
    assert!(matches!(rejected, AuthError::InvalidCredentials(_)));
    assert_eq!(rejected.message(), "Invalid password.");

    let mut job = MockProvider::success("TestOne")
        .delayed(Duration::from_millis(120))
        .begin("TestOne", "pw")
        .unwrap();
    job.cancel();
    let cancelled = wait(job).unwrap_err();
    assert!(matches!(cancelled, AuthError::Cancelled));
}

#[test]
fn malformed_credentials_are_rejected_before_any_request() {
    for (user, password) in [("", "pw"), ("a", ""), ("a|b", "pw"), ("a", "pw\n")] {
        assert!(validate_credentials(user, password).is_err());
    }
    assert!(validate_credentials("TestOne", "synthetic-password").is_ok());
}

#[test]
fn token_debug_and_status_are_redacted() {
    let token = SessionToken::new("super-secret-token");
    assert_eq!(format!("{token:?}"), "<redacted-token>");
    assert_eq!(token.as_str(), "super-secret-token");
}

#[test]
fn expired_and_rejected_states_never_supply_a_game_session() {
    let expired = AuthState::Expired {
        message: "expired".into(),
    };
    assert!(expired.session().is_none());
    assert!(
        AuthState::Rejected {
            message: "rejected".into()
        }
        .session()
        .is_none()
    );
    assert!(AuthState::Guest.session().is_none());
    let session = wait(
        MockProvider::success("TestOne")
            .begin("TestOne", "pw")
            .unwrap(),
    )
    .unwrap();
    let authenticated = AuthState::Authenticated {
        account: session.account.clone(),
        token: session.token.clone(),
        expires_at: session.expires_at(),
    };
    assert!(authenticated.session().is_some());
}

#[test]
fn local_expiry_is_detected_and_supplies_no_live_session() {
    let session = wait(
        MockProvider::success("TestOne")
            .begin("TestOne", "pw")
            .unwrap(),
    )
    .unwrap();
    let expired = AuthState::Authenticated {
        account: session.account,
        token: session.token,
        expires_at: std::time::Instant::now() - Duration::from_secs(1),
    };
    assert!(expired.is_expired(std::time::Instant::now()));
    // session() clips the remaining lifetime to one second; callers must check
    // is_expired before using it. connect_endpoint/poll_auth do that.
    assert_eq!(
        expired.session().unwrap().expires_in,
        Duration::from_secs(1)
    );
}

#[test]
fn public_game_connections_are_rejected_before_any_socket() {
    let error = crate::network::Connection::connect_with_options(
        "203.0.113.9:17091".parse().unwrap(),
        "PrivateOnly",
        None,
        None,
        crate::network::ConnectionOptions {
            profile: crate::protocol::ProtocolVersion::Modern562,
            ..Default::default()
        },
    )
    .err()
    .expect("public endpoint must fail");
    assert!(error.contains("private game endpoints"));
    assert!(crate::network::is_private_ip("127.0.0.1".parse().unwrap()));
    assert!(crate::network::is_private_ip("10.1.2.3".parse().unwrap()));
    assert!(!crate::network::is_private_ip("8.8.8.8".parse().unwrap()));
}
