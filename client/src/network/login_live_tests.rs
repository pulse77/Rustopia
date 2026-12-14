//! Loopback-only validation against the supplied GrowID account fixture.
//!
//! These tests are ignored by default because they require
//! `GrowtopiaServer/server/start-growid-server.ps1` (in-memory accounts). They
//! cover the complete credential login path that the static evidence documents:
//! discovery, registration, server-confirmed identity, credential
//! reauthentication and rejection. They do not exercise the official identity
//! service, HTTPS, or the 5.62 token boundary.
//!
//! Environment:
//! - `GT_GROWID_FIXTURE_PORT` game UDP port (default 17091)
//! - `GT_GROWID_DISCOVERY_PORT` HTTP discovery port (default 17092)
//!
//! Run each separately after starting the fixture:
//! `cargo test --locked growid_ -- --ignored --nocapture --test-threads=1`
use super::*;
use crate::network::Connection;
use std::time::{Duration as StdDuration, Instant};

const GAME_PORT_ENV: &str = "GT_GROWID_FIXTURE_PORT";
const DISCOVERY_PORT_ENV: &str = "GT_GROWID_DISCOVERY_PORT";

fn game_port() -> u16 {
    std::env::var(GAME_PORT_ENV)
        .ok()
        .and_then(|value| value.parse().ok())
        .unwrap_or(17091)
}

fn discovery_port() -> u16 {
    std::env::var(DISCOVERY_PORT_ENV)
        .ok()
        .and_then(|value| value.parse().ok())
        .unwrap_or(17092)
}

fn endpoint() -> std::net::SocketAddr {
    std::net::SocketAddr::from(([127, 0, 0, 1], game_port()))
}

fn fresh_name() -> String {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .subsec_nanos();
    format!("RT{:08}", nanos)
}

fn wait(
    connection: &mut Connection,
    label: &str,
    timeout: StdDuration,
    predicate: impl Fn(&Session) -> bool,
) {
    let deadline = Instant::now() + timeout;
    loop {
        connection.poll();
        if predicate(&connection.session) {
            return;
        }
        assert!(
            !matches!(
                connection.session.state,
                State::Failed(_) | State::Disconnected
            ),
            "{label}: session ended in {:?}",
            connection.session.state
        );
        assert!(Instant::now() < deadline, "timed out: {label}");
        std::thread::sleep(StdDuration::from_millis(10));
    }
}

fn connect(name: &str, options: ConnectionOptions) -> Connection {
    let mut connection =
        Connection::connect_with_options(endpoint(), name, None, None, options).unwrap();
    wait(
        &mut connection,
        "item gate",
        StdDuration::from_secs(20),
        |s| matches!(s.state, State::ItemsValidated { .. }),
    );
    // Protocol-only test substitution: the fixture's converted catalog cannot
    // satisfy the detached media gate headlessly, as in existing loopback tests.
    let now = connection.start.elapsed();
    connection.session.begin_media(now).unwrap();
    connection.session.media_ready(now).unwrap();
    wait(
        &mut connection,
        "world select",
        StdDuration::from_secs(20),
        |s| s.state == State::WorldSelectReady,
    );
    // The supplied listener ignores `validate_world`, so join directly as the
    // existing probe fallback documents.
    connection.session.join_world("TEST").unwrap();
    wait(
        &mut connection,
        "TEST loaded",
        StdDuration::from_secs(20),
        |s| s.state == State::WorldLoaded,
    );
    connection
}

#[test]
#[ignore = "requires the supplied GrowID fixture with HTTP discovery enabled"]
fn growid_discovery_returns_the_configured_game_endpoint() {
    let located = crate::network::discovery::locate("127.0.0.1", discovery_port(), "2.994")
        .expect("discovery request");
    assert_eq!(located.server, "127.0.0.1");
    assert_eq!(located.port, game_port());
    assert_eq!(located.endpoint, endpoint());
    println!(
        "growid discovery PASS endpoint={} server_type={} meta={:?}",
        located.endpoint, located.server_type, located.meta
    );
}

#[test]
#[ignore = "requires the supplied GrowID fixture"]
fn growid_registration_then_credential_login_and_rejection() {
    let name = fresh_name();
    let password = "Rt-test-0142";

    // Fresh sign-in: guest session creates the account through the generic form.
    let mut guest = connect("RTguest", ConnectionOptions::default());
    guest.session.hud_request("growid").unwrap();
    wait(
        &mut guest,
        "registration form",
        StdDuration::from_secs(10),
        |s| s.dialog.as_ref().is_some_and(|d| d.name == "growid_create"),
    );
    {
        let dialog = guest.session.dialog.as_mut().unwrap();
        assert_eq!(dialog.inputs.len(), 3, "logon/password/verify expected");
        dialog.inputs[0].value.clear();
        dialog.inputs[0].append(&name);
        dialog.inputs[1].value.clear();
        dialog.inputs[1].append(password);
        dialog.inputs[2].value.clear();
        dialog.inputs[2].append(password);
    }
    guest.session.close_dialog(true);
    wait(
        &mut guest,
        "server-confirmed account",
        StdDuration::from_secs(10),
        |s| s.account_update.is_some(),
    );
    assert_eq!(
        guest.session.account_update.take(),
        Some((name.clone(), Some(password.to_string())))
    );
    assert!(guest.session.has_grow_id);
    drop(guest);

    // Session resumption through the in-band `tankIDName`/`tankIDPass` fields.
    let options = ConnectionOptions {
        grow_id: Some((name.clone(), password.to_string())),
        ..Default::default()
    };
    let mut login = connect("RTaccount", options.clone());
    assert!(
        login.session.has_grow_id,
        "server did not confirm the GrowID during login"
    );
    assert_eq!(
        login.session.account_update.take(),
        Some((name.clone(), Some(password.to_string())))
    );
    println!("growid credential login PASS name={name}");
    drop(login);

    // Rejection: the fixture reports the failure and stays out of the world.
    let rejected = ConnectionOptions {
        grow_id: Some((name.clone(), "wrong-password".into())),
        ..Default::default()
    };
    let mut rejected =
        Connection::connect_with_options(endpoint(), "RTreject", None, None, rejected).unwrap();
    wait(
        &mut rejected,
        "rejection notice",
        StdDuration::from_secs(10),
        |s| {
            s.server_message
                .as_deref()
                .is_some_and(|message| message.contains("incorrect"))
        },
    );
    assert!(
        !matches!(rejected.session.state, State::WorldLoaded),
        "a rejected credential must not reach a world"
    );
    println!(
        "growid rejection PASS message={:?} state={:?}",
        rejected.session.server_message, rejected.session.state
    );
}
