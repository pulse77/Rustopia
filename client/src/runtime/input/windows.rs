//! Input for the windows that cover everything else.
//!
//! Each function returns false if its window is closed. Otherwise the window takes the
//! whole frame's input, and nothing below it gets any.
use super::controls::Controls;
use crate::auction_view::Click;
use crate::render::Action;
use crate::runtime::client::Client;
use crate::{auction, dungeon_start, login_prompts::PlayerPointer};
use bevy::input::keyboard::Key;
use bevy::prelude::KeyCode;

/// The connection screen: Escape or its button cancels, the wheel scrolls its log.
pub fn login_screen(client: &mut Client, controls: &mut Controls) -> bool {
    if client.login_screen.is_none() {
        return false;
    }
    controls.typed.clear();
    if controls.away() {
        return true;
    }
    if controls.escape() || controls.clicked() && controls.hover() == Some(Action::AuthCancel) {
        client.action(Action::AuthCancel, controls.now());
        client.message = None;
    } else if let Some(screen) = &mut client.login_screen {
        for event in controls.wheel.read() {
            screen.scroll = (screen.scroll as i32 + event.y.signum() as i32 * 3).clamp(0, 64) as usize;
            client.dirty = true;
        }
    }
    true
}

/// The message box. It is drawn above a server dialog, so it also comes first here.
pub fn message(client: &mut Client, controls: &mut Controls) -> bool {
    if client.message.is_none() {
        return false;
    }
    if controls.away() {
        return true;
    }
    controls.discard();
    let now = controls.now();
    if controls.escape() {
        client.action(Action::CloseMessage, now);
    } else if controls.enter() && !client.hud.chat_open && !client.connecting() {
        // Agrees to a question, closes anything else.
        let agree = client.pending_link.is_some();
        client.action(if agree { Action::LaunchLink } else { Action::CloseMessage }, now);
    } else if let Some(action @ (Action::CloseMessage | Action::LaunchLink)) = controls.window_click(client) {
        client.action(action, now);
    }
    client.dirty = true;
    true
}

/// The server asked for an item from the inventory.
pub fn item_choice(client: &mut Client, controls: &mut Controls) -> bool {
    if !client.session().is_some_and(|session| session.picking_item()) {
        return false;
    }
    controls.typed.clear();
    if controls.away() {
        return true;
    }
    let now = controls.now();
    let hit = controls.hit();
    let tapped = super::world::drag_bag(client, controls, hit).map(|hit| hit.action);
    let clicked = hit.map(|hit| hit.action).filter(|_| controls.clicked() && !client.hud.bag_drag.held()).or(tapped);
    if controls.escape() || clicked == Some(Action::ToggleInventory) {
        if let Some(session) = client.session_mut() {
            session.close_dialog(false);
        }
    } else if let Some(Action::SelectItem(id)) = clicked {
        if let Some(session) = client.session_mut() {
            session.pick_inventory_item(id);
        }
    } else if let Some(action @ Action::InventoryPage(_)) = clicked {
        client.action(action, now);
    }
    for event in controls.wheel.read().filter(|event| event.y != 0.) {
        client.hud.bag_drag.wheel(event.y);
    }
    client.dialog_pointer_blocked |= controls.clicked();
    client.dirty = true;
    true
}

/// The server's checks at login. They see the player's own pointer, even while closed.
pub fn login_prompts(client: &mut Client, controls: &mut Controls) -> bool {
    let Some(session) = client.session_mut() else { return false };
    let open = session.login_prompts.open();
    session.login_pointer(PlayerPointer::read(&controls.window, &controls.mouse).as_ref());
    if !open {
        return false;
    }
    if controls.escape() {
        session.login_prompts.close();
    }
    controls.discard();
    client.dialog_pointer_blocked = true;
    client.dirty = true;
    true
}

pub fn auction_page(client: &mut Client, controls: &mut Controls) -> bool {
    if !client.session().is_some_and(|session| session.auction_page.open()) {
        return false;
    }
    if controls.away() {
        return true;
    }
    let click = controls.window_click(client);
    client.dirty = true;
    let Some(session) = client.session_mut() else { return true };
    if let Some(Action::AuctionPage(click)) = click {
        session.auction_page_click(click);
    }
    let (page, now, ctrl) = (&mut session.auction_page, session.clock, controls.ctrl());
    if controls.escape() {
        page.escape();
    }
    for event in controls.wheel.read() {
        page.wheel(event.y);
    }
    for event in controls.typed.read().filter(|event| event.state.is_pressed()) {
        match &event.logical_key {
            _ if event.key_code == KeyCode::Backspace => page.erase(now),
            Key::Space => page.type_text(" ", now),
            _ => {
                if let Some(text) = crate::clipboard::entered(event, ctrl) {
                    page.type_text(&text, now);
                }
            }
        }
    }
    true
}

pub fn guide(client: &mut Client, controls: &mut Controls) -> bool {
    if !client.session().is_some_and(|session| session.guide.is_open()) {
        return false;
    }
    if controls.away() {
        return true;
    }
    if let Some(action @ Action::Guide(_)) = controls.window_click(client) {
        client.action(action, controls.now());
    }
    client.dirty = true;
    let Some(session) = client.session_mut() else { return true };
    if controls.escape() {
        let todo = session.guide.escape();
        session.guide_do(todo);
    }
    for event in controls.wheel.read() {
        session.guide.wheel(event.y);
    }
    controls.typed.clear();
    true
}

/// The World Lock storage.
pub fn storage(client: &mut Client, controls: &mut Controls) -> bool {
    if !client.session().is_some_and(|session| session.storage.is_open()) {
        return false;
    }
    if controls.away() {
        return true;
    }
    let click = controls.window_click(client);
    client.dirty = true;
    let Some(session) = client.session_mut() else { return true };
    if let Some(Action::Storage(click)) = click {
        session.storage_event(|storage, owner| storage.click(click, owner));
    }
    if controls.escape() {
        session.storage_event(|storage, owner| storage.escape(owner));
    }
    for event in controls.wheel.read() {
        session.storage.wheel(event.y);
    }
    let ctrl = controls.ctrl();
    for event in controls.typed.read().filter(|event| event.state.is_pressed()) {
        let text = crate::clipboard::entered(event, ctrl);
        session.storage_event(|storage, owner| {
            match &text {
                _ if event.key_code == KeyCode::Backspace => storage.erase(owner),
                Some(text) => storage.type_text(text, owner),
                None => {}
            }
            Vec::new()
        });
    }
    true
}

/// The dungeon start window and its league table.
pub fn dungeon_start(client: &mut Client, controls: &mut Controls) -> bool {
    if !client.session().is_some_and(|session| session.avatars.dungeon.start.is_open()) {
        return false;
    }
    if controls.away() {
        return true;
    }
    let click = controls.window_click(client);
    client.dirty = true;
    let Some(session) = client.session_mut() else { return true };
    if let Some(Action::DungeonStart(click)) = click {
        session.dungeon_start_event(|window| window.click(click));
    }
    if controls.escape() {
        session.dungeon_start_event(|window| window.click(dungeon_start::Click::Close));
    }
    for event in controls.wheel.read() {
        session.dungeon_start_event(|window| window.wheel(event.y));
    }
    controls.typed.clear();
    true
}

/// The auction window. A click on its price field starts typing, any other one ends it.
pub fn auction(client: &mut Client, controls: &mut Controls) -> bool {
    let Some(session) = client.session_mut().filter(|session| session.auction.is_some()) else { return false };
    for event in controls.wheel.read() {
        session.auction_scroll.wheel(event.y, 1.);
    }
    if controls.away() {
        return true;
    }
    let click = match controls.window_click(client) {
        _ if controls.escape() => Some(Click::Close),
        Some(Action::Auction(click)) => Some(click),
        _ if controls.clicked() => Some(Click::Nothing),
        _ => None,
    };
    let typing = click.map_or(client.auction_typing, |click| click == Click::Price);
    client.auction_typing = typing;
    // The countdown, the caret and the spinner move.
    client.dirty = true;
    let Some(session) = client.session_mut() else { return true };
    if let Some(click) = click {
        session.auction_click(click);
    }
    let ctrl = controls.ctrl();
    for event in controls.typed.read().filter(|event| typing && event.state.is_pressed()) {
        let Some(auction::Window::Setup(setup)) = &mut session.auction else { break };
        if event.key_code == KeyCode::Backspace {
            setup.erase_price();
        } else if let Some(text) = crate::clipboard::entered(event, ctrl) {
            text.chars().for_each(|c| setup.type_price(c));
        }
    }
    true
}
