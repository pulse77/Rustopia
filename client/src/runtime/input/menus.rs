//! Input for the menu pages.
use super::controls::Controls;
use crate::network::auth::AuthState;
use crate::prelogin::MAX_AGE;
use crate::render::{Action, OPTIONS_SCROLL, Page};
use crate::runtime::client::Client;

/// The open menu that chooses between the live and the custom server.
pub fn server_choice(client: &mut Client, controls: &Controls, hover: Option<Action>) -> bool {
    if !client.target_open {
        return false;
    }
    if controls.escape() || controls.clicked() {
        match hover {
            Some(Action::SelectTarget(live)) if !controls.escape() => client.select_target(live),
            _ => client.target_open = false,
        }
        client.dirty = true;
    }
    true
}

/// Escape closes what is open, or goes back a page. True if it stopped a sign-in.
pub fn escape(client: &mut Client, now: f32) -> bool {
    let state = &client.auth.state;
    let signing_in = state.is_busy() || matches!(state, AuthState::AwaitingGameServer { .. });
    if client.page == Page::Online && signing_in {
        client.action(Action::AuthCancel, now);
        client.message = None;
        return true;
    }
    client.dirty = true;
    if client.world_options {
        client.return_to_world();
        return false;
    }
    match client.page {
        Page::World if client.connection.is_some() => {
            if client.hud.chat_open {
                client.hud.chat_open = false;
            } else {
                client.hud.menu_open = !client.hud.menu_open;
            }
        }
        // StartScreen quit_button has actionkey="back": Escape opens ExitPopup.
        Page::Title => {
            client.action(Action::QuitPrompt, now);
        }
        Page::Personal | Page::Privacy => client.navigate(Page::Options, now),
        Page::World | Page::WorldSelect => client.navigate(Page::Online, now),
        _ => client.navigate(Page::Title, now),
    }
    false
}

/// How far a page scrolls, if it does.
pub fn scroll_max(page: Page) -> f32 {
    match page {
        Page::Options => OPTIONS_SCROLL,
        Page::About => 2100.,
        Page::Personal => 650.,
        Page::Privacy => 400.,
        _ => 0.,
    }
}

pub fn scroll_page(client: &mut Client, controls: &mut Controls) {
    let limit = scroll_max(client.page);
    if limit == 0. {
        return controls.wheel.clear();
    }
    for event in controls.wheel.read() {
        client.scroll = (client.scroll - event.y * 40.).clamp(0., limit);
        client.dirty = true;
    }
}

/// Moves the slider that the pointer holds.
pub fn drag_slider(client: &mut Client, controls: &Controls) {
    let (Some(Action::Slider(index)), Some([x, _])) = (client.dragging, controls.pointer()) else { return };
    if !controls.held() {
        return;
    }
    let width = controls.window.width();
    let (left, length) = (width * (16. + 43. * 0.25) / 1024., width * (768. - 43. * 0.5) / 1024.);
    let value = ((x - left) / length).clamp(0., 1.);
    let settings = &mut client.settings;
    match index {
        0 => settings.sfx_volume = value,
        1 => settings.music_volume = value,
        2 => settings.graphic_detail = value,
        3 => settings.start_volume = value,
        4 => settings.bubble_opacity = value,
        5 => settings.player_age = (value * MAX_AGE as f32).round() as i32,
        _ => {}
    }
    client.dirty = true;
}
