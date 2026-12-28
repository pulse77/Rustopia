//! Input for the server's dialogs and its store.
use super::controls::Controls;
use crate::dialog_view;
use crate::render::Action;
use crate::runtime::client::Client;
use bevy::input::keyboard::Key;
use bevy::prelude::KeyCode;

/// False if no dialog is open. Otherwise it takes the whole frame's input.
pub fn dialog(client: &mut Client, controls: &mut Controls) -> bool {
    if client.session().is_none_or(|session| session.dialog.is_none()) {
        return false;
    }
    if controls.away() {
        return true;
    }
    client.dirty = true;
    if controls.clicked() {
        client.dialog_pointer_blocked = true;
        if let Some(index) = client.dialog_view.picking {
            pick_player(client, controls, index);
            return true;
        }
        press(client, controls);
    }
    drag_store(client, controls);
    if client.dialog_view.picking.is_some() {
        if controls.escape() {
            client.dialog_view.picking = None;
        }
        controls.discard();
        return true;
    }
    if controls.escape() {
        client.action(Action::DialogCancel, controls.now());
    }
    scroll(client, controls);
    type_text(client, controls);
    true
}

/// Puts the clicked player's ID into the field that asked for one.
fn pick_player(client: &mut Client, controls: &Controls, index: usize) {
    if controls.hover() == Some(Action::DialogCancel) {
        client.dialog_view.picking = None;
        return;
    }
    let (Some(point), Some(camera)) = (controls.pointer(), client.camera(controls.size())) else { return };
    let Some(session) = client.session_mut() else { return };
    let Some(id) = session.remote_at(camera.unproject(point)) else { return };
    if let Some(input) = session.dialog.as_mut().and_then(|dialog| dialog.inputs.get_mut(index)) {
        input.value = id.to_string();
        client.dialog_view.picking = None;
    }
}

fn press(client: &mut Client, controls: &Controls) {
    // A press on the page may become a scroll, so its buttons wait for the release.
    let page = client.shop().is_some_and(|shop| !shop.popup_open());
    if let Some([_, y]) = controls.pointer().filter(|_| page) {
        client.shop_drag.press(y);
    }
    match controls.hover() {
        Some(
            action @ (Action::DialogInput(_)
            | Action::DialogCheckbox(_)
            | Action::DialogButton(_)
            | Action::StoreTab(_)
            | Action::StoreBuy
            | Action::StoreClosePopup
            | Action::DialogSubmit
            | Action::DialogCancel),
        ) => {
            client.action(action, controls.now());
        }
        _ => client.dialog_view.focus = None,
    }
}

/// Scrolls the store's page with the pointer. A release without a scroll is a click.
fn drag_store(client: &mut Client, controls: &Controls) {
    if !client.shop_drag.held() {
        return;
    }
    if let Some([_, y]) = controls.pointer() {
        client.shop_drag.moved(y);
    }
    if !controls.held()
        && client.shop_drag.release()
        && let Some(action @ (Action::StoreItem(_) | Action::StoreExtra(_))) = controls.hover()
    {
        client.action(action, controls.now());
    }
}

fn scroll(client: &mut Client, controls: &mut Controls) {
    for event in controls.wheel.read() {
        if client.shop().is_some() {
            client.shop_drag.wheel(event.y);
            continue;
        }
        let dialog = client.session().and_then(|session| session.dialog.as_ref());
        let limit = dialog.map_or(0., |dialog| dialog_view::scroll_limit(dialog, &client.resources));
        client.dialog_view.scroll = (client.dialog_view.scroll - event.y * 40.).clamp(0., limit);
    }
}

/// Presses the dialog's confirm button.
fn enter(client: &mut Client, now: f32) {
    let focus = client.dialog_view.focus.take();
    // A dialog can open while the player types in the chat. That Enter was meant for the chat.
    if focus.is_none() && client.hud.chat_open {
        return;
    }
    let dialog = client.session().and_then(|session| session.dialog.as_ref());
    match dialog.and_then(|dialog| dialog.enter_submits()) {
        Some(true) => client.action(Action::DialogSubmit, now),
        Some(false) => client.action(Action::DialogCancel, now),
        None => {}
    }
}

fn type_text(client: &mut Client, controls: &mut Controls) {
    let (now, mut ctrl) = (controls.now(), controls.ctrl());
    for event in controls.typed.read() {
        // A complete injected/native chord can arrive within one frame.
        // Follow modifier events in order; ButtonInput may already show the
        // released state by the time Character('a') is handled.
        if matches!(event.key_code, KeyCode::ControlLeft | KeyCode::ControlRight) {
            ctrl = event.state.is_pressed();
            continue;
        }
        if !event.state.is_pressed() {
            continue;
        }
        if matches!(event.key_code, KeyCode::Enter | KeyCode::NumpadEnter) {
            if !event.repeat {
                enter(client, now);
            }
            continue;
        }
        let Some(index) = client.dialog_view.focus else { continue };
        if ctrl && event.key_code == KeyCode::KeyA {
            client.dialog_view.selected = true;
            continue;
        }
        let selected = client.dialog_view.selected;
        let dialog = client.session_mut().and_then(|session| session.dialog.as_mut());
        let Some(input) = dialog.and_then(|dialog| dialog.inputs.get_mut(index)) else { continue };
        match &event.logical_key {
            Key::Backspace | Key::Delete if selected => input.value.clear(),
            Key::Backspace | Key::Delete => {
                input.value.pop();
            }
            _ => {
                let Some(text) = crate::clipboard::entered(event, ctrl) else { continue };
                if selected {
                    input.value.clear();
                }
                input.append(&text);
            }
        }
        client.dialog_view.selected = false;
    }
}
