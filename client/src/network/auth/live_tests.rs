//! Loopback-only authentication/game integration. Start the synthetic auth
//! fixture (modern559-build-fixture.ps1 -Auth + modern559-run-fixture.ps1)
//! before running these ignored tests:
//! `cargo test --locked auth_live -- --ignored --nocapture --test-threads=1`
use super::HttpAuthProvider;
use super::provider::{AuthError, AuthProvider};
use super::state::AuthSession;
use crate::network::{Connection, ConnectionOptions, State};
use crate::protocol::ProtocolVersion;
use std::net::SocketAddr;
use std::time::{Duration as StdDuration, Instant};

const DEFAULT_GAME_PORT: u16 = 17491;
const DEFAULT_AUTH: &str = "http://127.0.0.1:17492/mock-auth";

fn game_port() -> u16 {
    std::env::var("GT_AUTH_FIXTURE_PORT")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(DEFAULT_GAME_PORT)
}
fn auth_base() -> String {
    std::env::var("GT_AUTH_SERVER").unwrap_or_else(|_| DEFAULT_AUTH.into())
}
fn provider() -> HttpAuthProvider {
    HttpAuthProvider::new(&auth_base()).expect("loopback auth provider")
}
fn endpoint() -> SocketAddr {
    SocketAddr::from(([127, 0, 0, 1], game_port()))
}
fn items_path() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .join("GrowtopiaServer/GrowtopiaGame/items.dat")
}
fn form_encode(value: &str) -> String {
    let mut out = String::new();
    for byte in value.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~') {
            out.push(char::from(byte));
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}
fn control(path: &str, form: &[(&str, &str)]) -> String {
    let client = reqwest::blocking::Client::builder()
        .timeout(StdDuration::from_secs(5))
        .build()
        .unwrap();
    let url = format!("{}/{path}", auth_base().trim_end_matches('/'));
    let body = form
        .iter()
        .map(|(key, value)| format!("{}={}", form_encode(key), form_encode(value)))
        .collect::<Vec<_>>()
        .join("&");
    client
        .post(url)
        .header("content-type", "application/x-www-form-urlencoded")
        .body(body)
        .send()
        .unwrap()
        .text()
        .unwrap()
}
fn login(user: &str, password: &str) -> AuthSession {
    let mut job = provider().begin(user, password).unwrap();
    let deadline = Instant::now() + StdDuration::from_secs(8);
    loop {
        if let Some(result) = job.poll() {
            return result.expect("authentication success");
        }
        assert!(Instant::now() < deadline, "auth timed out");
        std::thread::sleep(StdDuration::from_millis(10));
    }
}
fn wait_connection(
    connection: &mut Connection,
    label: &str,
    predicate: impl Fn(&Connection) -> bool,
) {
    let deadline = Instant::now() + StdDuration::from_secs(20);
    loop {
        connection.poll();
        if predicate(connection) {
            return;
        }
        assert!(
            !matches!(
                connection.session.state,
                State::Failed(_) | State::Disconnected
            ),
            "{label}: {:?}",
            connection.session.state
        );
        assert!(Instant::now() < deadline, "timed out: {label}");
        std::thread::sleep(StdDuration::from_millis(10));
    }
}
fn connect(session: Option<AuthSession>, name: &str) -> Connection {
    let mut connection = Connection::connect_with_options(
        endpoint(),
        name,
        Some(&items_path()),
        None,
        ConnectionOptions {
            profile: ProtocolVersion::Modern562,
            auth_session: session,
            ..Default::default()
        },
    )
    .unwrap();
    wait_connection(&mut connection, "cached items", |c| {
        matches!(c.session.state, State::ItemsValidated { .. })
    });
    let now = connection.start.elapsed();
    connection.session.begin_media(now).unwrap();
    connection.session.media_ready(now).unwrap();
    wait_connection(&mut connection, "world select", |c| {
        c.session.state == State::WorldSelectReady
    });
    connection
}
fn enter_test(connection: &mut Connection) {
    connection.session.join_world("TEST").unwrap();
    wait_connection(connection, "TEST loaded", |c| {
        c.session.state == State::WorldLoaded
    });
}

#[test]
#[ignore = "requires the synthetic auth fixture"]
fn auth_live_valid_account_confirmation_reconnect_and_logout() {
    let session = login("test1", "testpass");
    assert_eq!(session.account.name, "TestOne");
    let mut connection = connect(Some(session.clone()), "TestOne");
    assert_eq!(
        connection.session.confirmed_account.as_deref(),
        Some("TestOne"),
        "game server identity confirmation missing"
    );
    assert!(connection.session.has_grow_id);
    enter_test(&mut connection);
    drop(connection);

    // Reconnect with the same issued session; no template file is involved.
    let mut again = connect(Some(session.clone()), "TestOne");
    assert_eq!(again.session.confirmed_account.as_deref(), Some("TestOne"));
    enter_test(&mut again);
    drop(again);

    provider().logout_now(&session.token).expect("logout");
    let error = provider()
        .validate_now(&session.token)
        .expect_err("logged-out token must be rejected");
    assert!(matches!(error, AuthError::Revoked(_)));
}

#[test]
#[ignore = "requires the synthetic auth fixture"]
fn auth_live_guest_and_account_switching_are_distinct() {
    let mut guest = connect(None, "GuestProbe");
    assert!(guest.session.confirmed_account.is_none());
    enter_test(&mut guest);
    drop(guest);

    let first = login("test1", "testpass");
    let second = login("test2", "testpass");
    assert_ne!(first.token.as_str(), second.token.as_str());
    assert_eq!(first.account.name, "TestOne");
    assert_eq!(second.account.name, "TestTwo");
}

#[test]
#[ignore = "requires the synthetic auth fixture"]
fn auth_live_rejected_expired_and_revoked_sessions_do_not_enter_world() {
    let mut rejected = Connection::connect_with_options(
        endpoint(),
        "BadToken",
        Some(&items_path()),
        None,
        ConnectionOptions {
            profile: ProtocolVersion::Modern562,
            auth_session: Some(AuthSession {
                token: super::state::SessionToken::new("bogus-token"),
                account: super::state::AccountInfo::new("TestOne", "growtopia", 2),
                expires_in: StdDuration::from_secs(120),
            }),
            ..Default::default()
        },
    )
    .unwrap();
    wait_connection(&mut rejected, "bogus token rejection", |c| {
        matches!(c.session.state, State::Failed(_))
    });
    assert!(rejected.session.logon_rejected);
    assert!(
        rejected
            .session
            .server_message
            .as_deref()
            .is_some_and(|m| m.contains("not recognized"))
    );

    let expired = login("test1", "testpass");
    control("expire", &[("token", expired.token.as_str())]);
    let mut expired_connection = Connection::connect_with_options(
        endpoint(),
        "Expired",
        Some(&items_path()),
        None,
        ConnectionOptions {
            profile: ProtocolVersion::Modern562,
            auth_session: Some(expired),
            ..Default::default()
        },
    )
    .unwrap();
    wait_connection(&mut expired_connection, "expired token rejection", |c| {
        matches!(c.session.state, State::Failed(_))
    });
    assert!(expired_connection.session.logon_rejected);
    assert!(
        expired_connection
            .session
            .server_message
            .as_deref()
            .is_some_and(|m| m.to_ascii_lowercase().contains("expired"))
    );

    let revoked = login("test1", "testpass");
    control("revoke", &[("token", revoked.token.as_str())]);
    let mut revoked_connection = Connection::connect_with_options(
        endpoint(),
        "Revoked",
        Some(&items_path()),
        None,
        ConnectionOptions {
            profile: ProtocolVersion::Modern562,
            auth_session: Some(revoked),
            ..Default::default()
        },
    )
    .unwrap();
    wait_connection(&mut revoked_connection, "revoked token rejection", |c| {
        matches!(c.session.state, State::Failed(_))
    });
    assert!(revoked_connection.session.logon_rejected);
    assert!(
        revoked_connection
            .session
            .server_message
            .as_deref()
            .is_some_and(|m| m.to_ascii_lowercase().contains("revoked"))
    );
}

#[test]
#[ignore = "requires the synthetic auth fixture"]
fn auth_live_bad_password_and_unknown_account() {
    for (user, password, expected) in [
        ("test1", "wrong", "invalid_credentials"),
        ("missing", "testpass", "unknown_account"),
    ] {
        let mut job = provider().begin(user, password).unwrap();
        let deadline = Instant::now() + StdDuration::from_secs(8);
        let result = loop {
            if let Some(result) = job.poll() {
                break result;
            }
            assert!(Instant::now() < deadline);
            std::thread::sleep(StdDuration::from_millis(10));
        };
        let error = result.expect_err("credentials must be rejected");
        let matches = match expected {
            "invalid_credentials" => matches!(error, AuthError::InvalidCredentials(_)),
            "unknown_account" => matches!(error, AuthError::UnknownAccount(_)),
            _ => false,
        };
        assert!(matches, "unexpected error: {error:?}");
    }
}

#[test]
#[ignore = "requires the synthetic auth fixture"]
fn auth_live_cancel_during_authentication_and_pending_connection() {
    control("control", &[("delay_ms", "1500")]);
    let mut job = provider().begin("test1", "testpass").unwrap();
    std::thread::sleep(StdDuration::from_millis(100));
    job.cancel();
    let deadline = Instant::now() + StdDuration::from_secs(5);
    let cancelled = loop {
        if let Some(result) = job.poll() {
            break result;
        }
        assert!(Instant::now() < deadline);
        std::thread::sleep(StdDuration::from_millis(10));
    };
    control("control", &[("delay_ms", "0")]);
    assert!(matches!(cancelled, Err(AuthError::Cancelled)));

    // Pending game acceptance: delay the fixture's acceptance callback, open a
    // token connection, then drop it before confirmation. No world is entered.
    control("control", &[("accept_delay_ms", "3000")]);
    let session = login("test1", "testpass");
    let mut pending = Connection::connect_with_options(
        endpoint(),
        "TestOne",
        Some(&items_path()),
        None,
        ConnectionOptions {
            profile: ProtocolVersion::Modern562,
            auth_session: Some(session),
            ..Default::default()
        },
    )
    .unwrap();
    let deadline = Instant::now() + StdDuration::from_secs(5);
    loop {
        pending.poll();
        if pending.session.state == State::AwaitAcceptance {
            break;
        }
        assert!(!matches!(pending.session.state, State::Failed(_)));
        assert!(Instant::now() < deadline);
        std::thread::sleep(StdDuration::from_millis(10));
    }
    assert!(pending.session.confirmed_account.is_none());
    drop(pending);
    control("control", &[("accept_delay_ms", "0")]);
}

#[test]
#[ignore = "requires the synthetic auth fixture"]
fn auth_live_reconnect_requires_a_fresh_identity_confirmation() {
    let session = login("test1", "testpass");
    let mut first = connect(Some(session.clone()), "TestOne");
    assert_eq!(first.session.confirmed_account.as_deref(), Some("TestOne"));
    drop(first);

    control("control", &[("suppress_confirmation", "1")]);
    let mut second = connect(Some(session), "TestOne");
    assert!(
        second.session.confirmed_account.is_none(),
        "new connection reused the previous identity confirmation"
    );
    assert_eq!(second.session.state, State::WorldSelectReady);
    drop(second);
    control("control", &[("suppress_confirmation", "0")]);
}
