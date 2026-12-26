//! Hands this frame's pointer, keys and text to the admin menu before the game sees them.
use super::client::Client;
use crate::mod_menu::{FrameInput, ModMenu, TextEvent};
use crate::render::Page;
use bevy::{
    input::{
        keyboard::{Key, KeyboardInput},
        mouse::MouseWheel,
    },
    prelude::*,
    window::PrimaryWindow,
};

#[allow(clippy::too_many_arguments)]
pub(super) fn mod_menu_input(
    time: Res<Time>,
    window: Single<&Window, With<PrimaryWindow>>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut mouse: ResMut<ButtonInput<MouseButton>>,
    mut events: MessageReader<KeyboardInput>,
    mut wheel: MessageReader<MouseWheel>,
    mut client: ResMut<Client>,
    mut mods: ResMut<ModMenu>,
) {
    let client = &mut *client;
    let ctrl = keys.any_pressed([KeyCode::ControlLeft, KeyCode::ControlRight]);
    let typing = client.hud.chat_open;
    let in_world = window.focused
        && client.page == Page::World
        && client.login_screen.is_none()
        && client.message.is_none()
        && !client.hud.menu_open
        && !client.session().is_some_and(|session| session.dialog_open());
    let in_page = client.page == Page::World;
    let held = |codes: &[KeyCode]| in_world && !typing && keys.any_pressed(codes.iter().copied());
    let frame = FrameInput {
        cursor: window.cursor_position().map(|p| [p.x, p.y]),
        left_down: mouse.pressed(MouseButton::Left),
        left_pressed: mouse.just_pressed(MouseButton::Left),
        left_released: mouse.just_released(MouseButton::Left),
        right_pressed: mouse.just_pressed(MouseButton::Right),
        wheel: wheel.read().map(|event| event.y.signum()).sum(),
        ctrl,
        shift: keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]),
        alt: keys.any_pressed([KeyCode::AltLeft, KeyCode::AltRight]),
        grab: held(&[KeyCode::KeyG]),
        hop: held(&[KeyCode::KeyH]),
        keys: if window.focused { keys.get_just_pressed().copied().collect() } else { Vec::new() },
        held: [
            held(&[KeyCode::ArrowLeft, KeyCode::KeyA]),
            held(&[KeyCode::ArrowRight, KeyCode::KeyD]),
            held(&[KeyCode::ArrowUp, KeyCode::KeyW, KeyCode::Space]),
            held(&[KeyCode::ArrowDown, KeyCode::KeyS]),
        ],
        text: events.read().filter_map(|event| text_event(event, ctrl)).collect(),
        in_world,
        typing_elsewhere: typing,
        camera: in_page.then(|| client.camera([window.width(), window.height()])).flatten(),
        dt: time.delta_secs(),
        time: time.elapsed_secs(),
    };
    let was_open = mods.is_open();
    let consumed = mods.handle_input(&frame, client.connection.as_mut());
    if consumed.pointer {
        mouse.clear_just_pressed(MouseButton::Left);
        mouse.clear_just_pressed(MouseButton::Right);
        client.dialog_pointer_blocked = true;
    }
    if consumed.keyboard {
        keys.reset_all();
    }
    client.mods_wheel = consumed.wheel;
    client.dirty |= mods.is_open() || was_open;
    if was_open && !mods.is_open() {
        mods.save();
    }
}

fn text_event(event: &KeyboardInput, ctrl: bool) -> Option<TextEvent> {
    if !event.state.is_pressed() {
        return None;
    }
    match (&event.logical_key, event.key_code) {
        (_, KeyCode::Backspace) => Some(TextEvent::Backspace),
        (_, KeyCode::Enter | KeyCode::NumpadEnter) => Some(TextEvent::Enter),
        (_, KeyCode::Escape) => Some(TextEvent::Escape),
        (Key::Space, _) | (_, KeyCode::Space) => Some(TextEvent::Char(" ".into())),
        (Key::Character(text), _) if !ctrl => Some(TextEvent::Char(text.to_string())),
        _ => None,
    }
}
