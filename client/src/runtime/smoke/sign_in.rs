//! The `--auth-…-smoke` checks: test accounts of the private server's sign-in page.
use super::{Done, Next, Progress, Stage, Step, Wait};
use crate::network::{State, auth::AuthState};
use crate::render::{Action, CONFIRM_LOGOUT, Page};
use crate::runtime::client::field;
use bevy::input::{ButtonState, keyboard::Key};
use bevy::prelude::KeyCode;

pub const STEPS: &[Step] = &[
    fill_in,
    sign_in,
    signed_in,
    choose_world,
    in_world,
    change_account,
    other_account,
    choose_world,
    reconnect,
    reconnected,
];
pub const CANCEL: &[Step] = &[start, cancelled];
pub const UNCONFIRMED: &[Step] = &[start_with_deadline, rejected];
pub const DISMISS: &[Step] = &[start, escaped, message_closed, button_pressed];

fn fill_account(stage: &mut Stage, name: &str) {
    let client = &mut stage.client;
    client.auth_account_mode = true;
    client.auth_username = name.into();
    client.auth_password = "testpass".into();
    client.settings.name.clear();
}

fn start(stage: &mut Stage) -> Progress {
    stage.open(Page::Online);
    try_again(stage)
}

fn try_again(stage: &mut Stage) -> Progress {
    fill_account(stage, "test1");
    stage.act(Action::Connect);
    Next
}

/// The server or the sign-in page refused the account.
fn refused(stage: &Stage) -> bool {
    matches!(stage.client.auth.state, AuthState::Rejected { .. } | AuthState::Expired { .. })
}

fn fill_in(stage: &mut Stage) -> Progress {
    stage.open(Page::Online);
    fill_account(stage, "test1");
    assert_eq!(stage.client.auth.state, AuthState::LoggedOut);
    Next
}

fn sign_in(stage: &mut Stage) -> Progress {
    for field in [field::GROW_ID, field::PASSWORD, field::AUTH_SERVER] {
        assert!(stage.shows(Action::Field(field)));
    }
    stage.act(Action::Connect);
    let state = &stage.client.auth.state;
    assert!(state.is_busy() || state.is_authenticated(), "auth did not start: {state:?}");
    Next
}

fn signed_in(stage: &mut Stage) -> Progress {
    if !stage.client.auth.state.is_authenticated() {
        assert!(!refused(stage), "auth failed: {:?}", stage.client.auth.state);
        return Wait;
    }
    println!("Bevy auth smoke: test1 authenticated");
    Next
}

fn choose_world(stage: &mut Stage) -> Progress {
    if !stage.is_in(State::WorldSelectReady) {
        return Wait;
    }
    assert!(stage.client.auth.state.is_authenticated());
    stage.enter_test_world();
    Next
}

fn in_world(stage: &mut Stage) -> Progress {
    if !stage.is_in(State::WorldLoaded) {
        return Wait;
    }
    assert_eq!(stage.client.page, Page::World);
    assert!(stage.client.auth_password.is_empty());
    stage.client.hud.menu_open = true;
    stage.client.dirty = true;
    println!("Bevy auth smoke: test1 entered TEST");
    Next
}

fn change_account(stage: &mut Stage) -> Progress {
    assert!(stage.shows(Action::Logout), "authenticated pause menu has no Logout control");
    stage.act(Action::Logout);
    assert_eq!(stage.client.pending_link.as_deref(), Some(CONFIRM_LOGOUT));
    stage.act(Action::LaunchLink);
    let client = &stage.client;
    assert!(client.connection.is_none());
    assert_eq!(client.page, Page::Online);
    assert_eq!(client.auth.state, AuthState::LoggedOut);
    assert!(client.auth_username.is_empty() && client.auth_password.is_empty());
    fill_account(stage, "test2");
    stage.act(Action::Connect);
    Next
}

fn account_name<'a>(stage: &'a Stage) -> Option<&'a str> {
    stage.client.auth.state.account().map(|account| account.name.as_str())
}

fn other_account(stage: &mut Stage) -> Progress {
    if !stage.client.auth.state.is_authenticated() {
        assert!(!refused(stage), "second auth failed: {:?}", stage.client.auth.state);
        return Wait;
    }
    assert_eq!(account_name(stage), Some("TestTwo"));
    println!("Bevy auth smoke: test2 authenticated after logout");
    Next
}

/// Reconnects with the session it already has, not as a guest.
fn reconnect(stage: &mut Stage) -> Progress {
    if !stage.is_in(State::WorldLoaded) {
        return Wait;
    }
    stage.client.connection = None;
    stage.open(Page::Online);
    assert_eq!(account_name(stage), Some("TestTwo"));
    stage.act(Action::Connect);
    Next
}

fn reconnected(stage: &mut Stage) -> Progress {
    if !stage.is_in(State::WorldSelectReady) {
        return Wait;
    }
    assert!(stage.client.auth.state.is_authenticated());
    assert_eq!(stage.session().confirmed_account.as_deref(), Some("TestTwo"));
    println!("Bevy auth smoke: reconnected with fresh identity confirmation");
    Done
}

/// Cancels at whatever point the sign-in is: at the sign-in page or at the game server.
fn cancelled(stage: &mut Stage) -> Progress {
    assert!(!refused(stage), "cancel smoke authentication failed: {:?}", stage.client.auth.state);
    let client = &stage.client;
    let cancelled = if matches!(client.auth.state, AuthState::Authenticating { .. }) {
        "in-flight authentication"
    } else if client.connection.is_some() {
        "pending game connection"
    } else {
        assert!(!client.auth.state.is_authenticated(), "expected an in-flight game connection to cancel");
        return Wait;
    };
    stage.act(Action::AuthCancel);
    assert!(stage.client.connection.is_none());
    assert_eq!(stage.client.page, Page::Online);
    assert_eq!(stage.client.auth.state, AuthState::Cancelled);
    println!("Bevy auth cancel smoke: {cancelled} cancelled");
    Done
}

fn start_with_deadline(stage: &mut Stage) -> Progress {
    stage.run.deadline = stage.now() + 16.;
    start(stage)
}

/// Without a confirmed account the client must not get past the sign-in.
fn rejected(stage: &mut Stage) -> Progress {
    let client = &stage.client;
    let state = &client.auth.state;
    assert!(stage.now() < stage.run.deadline, "auth confirm smoke timed out: {state:?}");
    if refused(stage) {
        assert!(client.connection.is_none());
        assert_eq!(client.page, Page::Online);
        println!("Bevy auth confirm smoke: unconfirmed/mismatched identity rejected ({state:?})");
        return Done;
    }
    let advanced = state.is_authenticated() || matches!(client.page, Page::WorldSelect | Page::World);
    assert!(!advanced, "account advanced without valid identity confirmation: auth={state:?} page={:?}", client.page);
    Wait
}

fn escaped(stage: &mut Stage) -> Progress {
    let press = |stage: &mut Stage| stage.key(KeyCode::Escape, Key::Escape, ButtonState::Pressed);
    if dismissed(stage, "Escape", press) { try_again(stage) } else { Wait }
}

fn message_closed(stage: &mut Stage) -> Progress {
    let close = |stage: &mut Stage| stage.act(Action::CloseMessage);
    if dismissed(stage, "progress message close", close) { try_again(stage) } else { Wait }
}

fn button_pressed(stage: &mut Stage) -> Progress {
    if dismissed(stage, "Cancel action", |stage| stage.act(Action::AuthCancel)) { Done } else { Wait }
}

/// Uses `cancel` while a sign-in runs. True once that has cancelled it.
fn dismissed(stage: &mut Stage, name: &str, cancel: fn(&mut Stage)) -> bool {
    let state = &stage.client.auth.state;
    if matches!(state, AuthState::Authenticating { .. } | AuthState::AwaitingGameServer { .. }) {
        cancel(stage);
        return false;
    }
    assert!(matches!(state, AuthState::Cancelled), "{name} did not cancel authentication: {state:?}");
    assert!(stage.client.connection.is_none());
    println!("Bevy auth dismiss smoke: {name} cancelled authentication");
    true
}
