//! Input for the world and the HUD over it.
use super::controls::Controls;
use crate::access_zoom::ZoomMemory;
use crate::inventory;
use crate::render::{Action, Hit, Page};
use crate::runtime::client::{Client, camera};
use crate::world_view::WorldRenderer;
use bevy::prelude::{KeyCode, MouseButton};

/// The width of the chat history, in the HUD's units.
const HISTORY_WIDTH: f32 = 1401.;
/// How far below the inventory panel's top its rows start.
pub const INVENTORY_HEADER: f32 = 186.;

/// Nothing covers the world and its HUD.
pub fn has_input(client: &Client, controls: &Controls) -> bool {
    controls.window.focused && client.page == Page::World && client.message.is_none() && !client.hud.menu_open
}

/// Drags a scroll bar or the rows of the HUD's lists. True while one of them is held.
pub fn scroll_hud(client: &mut Client, controls: &mut Controls) -> bool {
    if !controls.held() || client.hud.panel_drag.is_some() || !has_input(client, controls) {
        return false;
    }
    let (Some(point), Some(connection)) = (controls.hud_pointer(), &client.connection) else { return false };
    let session = &connection.session;
    let covered = session.dialog_open() && !session.picking_item();
    let rows = client.console.rows.len();
    if covered || !client.hud.scroll_pointer(&session.inventory, rows, point, controls.clicked()) {
        return false;
    }
    client.dialog_pointer_blocked = true;
    client.dirty = true;
    controls.wheel.clear();
    true
}

/// Drags the bag's rows. They answer when let go, like the original's InventoryComponent::OnTouchEnd
/// (5.43 140bd98a0), and not after a swipe. Returns the item that was tapped.
pub fn drag_bag(client: &mut Client, controls: &Controls, hit: Option<Hit>) -> Option<Hit> {
    let item = hit.filter(|hit| matches!(hit.action, Action::SelectItem(_)));
    let over = has_input(client, controls)
        && client.hud.panel_drag.is_none()
        && controls.hud_pointer().is_some_and(|point| client.hud.over_bag(point))
        && (hit.is_none() || item.is_some());
    let y = controls.pointer().map(|[_, y]| y);
    if let Some(y) = y.filter(|_| controls.clicked() && over) {
        client.hud.bag_drag.press(y);
        // A swipe may leave the panel; the world gets nothing of it.
        client.dialog_pointer_blocked = true;
    }
    if !client.hud.bag_drag.held() {
        return None;
    }
    if let Some(y) = y {
        client.hud.bag_drag.moved(y);
    }
    if controls.held() {
        return None;
    }
    let tap = client.hud.bag_drag.release();
    item.filter(|_| tap && over && controls.mouse.just_released(MouseButton::Left))
}

/// Tells the session and the HUD what they need each frame.
pub fn prepare(client: &mut Client, controls: &Controls) {
    let zoom_memory = ZoomMemory { remember: client.remembers_zoom(), saved: client.zoom_save };
    if let Some(session) = client.session_mut() {
        session.camera_viewport(controls.window.width(), false);
        session.zoom_memory = zoom_memory;
    }
    client.hud.advance_selection(controls.now());
}

/// InventoryComponent::OnInput (5.43 140bd87a0, 5.63 140b87840) on TAB_CLICKED:
/// PlayerItems::ToggleFistOrWrench (5.63 140688a30) swaps quick slot 0 between the fist
/// and the wrench (9638 in a dungeon world, which no server here opens; 9638 goes back
/// to the fist; any other item stays), then SetActiveItem picks whatever slot 0 holds.
pub fn swap_fist(client: &mut Client, controls: &Controls) {
    if controls.keys.just_pressed(KeyCode::Tab)
        && has_input(client, controls)
        && !client.hud.chat_open
        && client.session().is_some_and(|session| !session.trading())
        && let Some(id) = inventory::toggle_fist_or_wrench(&mut client.hud.quick)
    {
        client.hud.selection_source = None;
        client.action(Action::SelectItem(id), controls.now());
    }
}

/// F3 zooms in and F4 out while held, whatever window is open: `LevelTouchComponent` reads the
/// raw keys (5.63 14057ebf1) and zooms by 0.05 per 20 ms (`OnUpdate` 14057f940).
pub fn zoom_keys(client: &mut Client, controls: &Controls) {
    if client.page != Page::World {
        return;
    }
    for (key, way) in [(KeyCode::F3, 1.), (KeyCode::F4, -1.)] {
        if controls.keys.pressed(key) {
            zoom(client, controls, way * 2.5 * controls.delta());
        }
    }
}

/// Zooms by a part of the current zoom and remembers it.
fn zoom(client: &mut Client, controls: &Controls, part: f32) {
    let Some(connection) = &mut client.connection else { return };
    let session = &mut connection.session;
    session.camera_viewport(controls.window.width(), true);
    session.avatars.zoom_by(part);
    client.zoom_save = session.avatars.zoom;
    client.dirty = true;
}

/// The wheel scrolls the list under the pointer, or zooms.
pub fn wheel(client: &mut Client, controls: &mut Controls) {
    let pointer = controls.hud_pointer();
    let history = has_input(client, controls)
        && client.hud.panel_drag.is_none()
        && pointer.is_some_and(|[x, y]| x < HISTORY_WIDTH && y < client.hud.console_bottom());
    let bag = client.hud.inventory_open
        && !client.hud.menu_open
        && pointer.is_some_and(|[_, y]| y >= client.hud.inventory_y + INVENTORY_HEADER);
    let turns: Vec<f32> = controls.wheel.read().map(|event| event.y).filter(|&y| y != 0.).collect();
    for turn in turns {
        client.dirty = true;
        if history {
            client.hud.scroll_history(client.console.rows.len(), if turn > 0. { 1 } else { -1 });
        } else if bag {
            client.hud.bag_drag.wheel(turn);
        } else {
            zoom(client, controls, turn.signum() * 0.1);
        }
    }
}

/// Moves the inventory or the chat history by its handle.
pub fn drag_panel(client: &mut Client, controls: &Controls) {
    if !has_input(client, controls) {
        client.hud.panel_drag = None;
    }
    if client.hud.panel_drag.is_none() {
        return;
    }
    if let Some(point) = controls.hud_pointer() {
        client.hud.move_panel_drag(point);
    }
    if controls.mouse.just_released(MouseButton::Left) {
        client.hud.end_panel_drag(controls.now());
    } else if !controls.held() {
        client.hud.panel_drag = None;
    }
    client.dirty = true;
}

/// The left button uses the held item on the world, the right one activates a tile.
pub fn touch(client: &mut Client, controls: &Controls, hover: Option<Action>) {
    let activates = controls.mouse.just_pressed(MouseButton::Right);
    let covered = hover.is_some() || client.hud.chat_open || client.hud.panel_drag.is_some();
    if !(controls.held() || activates) || covered || client.dialog_pointer_blocked || !has_input(client, controls) {
        return;
    }
    let (Some(point), Some(connection)) = (controls.pointer(), &mut client.connection) else { return };
    let (session, hud, size) = (&mut connection.session, &client.hud, controls.size());
    let (Some(world), Some(items)) = (&session.world, &session.items) else { return };
    if WorldRenderer::target_with_hud(world, items, &session.avatars, size, point, hud).is_none() {
        return;
    }
    let Some(camera) = camera(session, hud, size) else { return };
    let position = camera.unproject(point);
    session.attempt(|session| {
        if activates {
            session.activate_tile(position.map(|v| (v / 32.).floor() as i32))
        } else {
            session.primary_pointer(position, controls.clicked())
        }
    });
}

/// 5.43 LevelTouchComponent::OnTouchEnd 140bdf230 ends a Rayman's Fist charge on any release.
pub fn release(client: &mut Client) {
    if client.page == Page::World
        && let Some(session) = client.session_mut()
    {
        session.attempt(|session| session.pointer_released());
    }
}
