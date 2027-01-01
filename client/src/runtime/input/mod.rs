//! Keyboard, mouse and wheel, each frame.
//!
//! The topmost open window takes everything, and what it covers gets nothing. With none
//! open, the page gets the input: a menu, or the world with its HUD.
mod controls;
mod dialog;
mod menus;
#[cfg(test)]
mod tests;
mod text;
mod windows;
mod world;

use super::{client::Client, sounds::Sounds};
use crate::render::{Action, Hit, Page};
use crate::trade_motion;
use bevy::prelude::*;
use controls::Controls;

pub(super) fn input(mut client: ResMut<Client>, mut controls: Controls, mut sounds: Sounds) {
    let (client, controls) = (&mut *client, &mut controls);
    let now = controls.now();
    if !controls.window.focused || !controls.held() || client.hud.menu_open {
        client.hud.stop_scroll();
    }
    if !controls.window.focused || client.hud.menu_open {
        client.hud.bag_drag.release();
    }
    if !controls.held() {
        client.dialog_pointer_blocked = false;
    }
    world::zoom_keys(client, controls);
    let taken = windows::login_screen(client, controls)
        || windows::message(client, controls)
        || world::scroll_hud(client, controls)
        || windows::item_choice(client, controls)
        || windows::login_prompts(client, controls)
        || windows::auction_page(client, controls)
        || windows::guide(client, controls)
        || windows::storage(client, controls)
        || windows::dungeon_start(client, controls)
        || windows::auction(client, controls)
        || dialog::dialog(client, controls);
    if taken {
        return;
    }
    world::prepare(client, controls);
    world::swap_fist(client, controls);
    if client.mods_wheel {
        controls.wheel.clear();
    }
    if client.page == Page::World {
        world::wheel(client, controls);
    }
    let hit = controls.hit();
    let hover = hit.map(|hit| hit.action);
    if client.hover != hover {
        client.hover = hover;
        client.dirty = true;
    }
    if menus::server_choice(client, controls, hover) || controls.escape() && menus::escape(client, now) {
        return;
    }
    menus::scroll_page(client, controls);
    let tapped = world::drag_bag(client, controls, hit);
    if tapped.is_some() || controls.clicked() && !client.hud.bag_drag.held() {
        press(client, controls, tapped.or(hit), &mut sounds);
    }
    world::drag_panel(client, controls);
    world::touch(client, controls, hover);
    menus::drag_slider(client, controls);
    if controls.mouse.just_released(MouseButton::Left) {
        client.dragging = None;
        world::release(client);
    }
    text::next_field(client, controls);
    if controls.keys.just_pressed(KeyCode::Enter) && client.page == Page::WorldSelect && client.message.is_none() {
        client.action(Action::EnterWorld, now);
    }
    text::chat(client, controls);
    text::focused_field(client, controls);
    // After the typing, so that nothing typed just before Enter is lost.
    if controls.enter() && client.page == Page::Online && client.message.is_none() {
        client.action(Action::Connect, now);
    }
}

/// The left button went down on `hit`.
fn press(client: &mut Client, controls: &Controls, hit: Option<Hit>, sounds: &mut Sounds) {
    client.hud.selection_source = hit.and_then(|hit| icon_anchor(client, controls, hit));
    client.dragging = hit.map(|hit| hit.action).filter(|action| matches!(action, Action::Slider(_)));
    let Some(hit) = hit else {
        client.focused = None;
        client.dirty = true;
        return;
    };
    let audible = press_trade_box(client, controls, hit);
    // The world gets nothing of a press on a wrench icon, even if the pointer leaves the
    // icon before the release or the dialog arrives late.
    client.dialog_pointer_blocked |= matches!(hit.action, Action::WrenchPlayer(_));
    let panel = matches!(hit.action, Action::ToggleInventory | Action::ToggleConsole);
    if panel && world::has_input(client, controls) {
        if let Some(point) = controls.hud_pointer() {
            client.hud.begin_panel_drag(hit.action, point, controls.now());
        }
    } else {
        client.action(hit.action, controls.now());
    }
    if audible {
        sounds.play(client, "audio/click.wav", 1.);
    }
}

/// Where the name of a pressed item pops up, and whether it sits in a quick slot.
fn icon_anchor(client: &Client, controls: &Controls, hit: Hit) -> Option<([f32; 2], bool)> {
    if !matches!(hit.action, Action::SelectItem(_) | Action::TradePartnerBox(_)) {
        return None;
    }
    let rect = hit.rect;
    // Native GUIItem stores the icon's top, inset 4 px in its 40 px frame.
    let anchor = controls.to_hud([rect.x + rect.w * 0.5, rect.y + rect.h * 0.1]);
    let [_, top] = controls.to_hud([rect.x, rect.y]);
    Some((anchor, top < client.hud.inventory_top() + world::INVENTORY_HEADER))
}

/// Lets a pressed trade box bounce. False if the press must not click.
fn press_trade_box(client: &mut Client, controls: &Controls, hit: Hit) -> bool {
    let (Action::RemoveOffer(item) | Action::TradePartnerBox(item)) = hit.action else { return true };
    let Some((mine, slot)) = trade_motion::box_of(hit.rect, controls.size()) else { return true };
    let Some(session) = client.session_mut() else { return true };
    let clock = session.clock;
    session.trade_bobs.press(mine, slot, clock);
    trade_motion::box_clicks(mine, item)
}
