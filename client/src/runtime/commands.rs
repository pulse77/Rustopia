//! The one place that turns a named command into a game action or a snapshot.
//!
//! `--control`/MCP (control.rs) and the Lua executor (mod_menu/lua) both send
//! `{"cmd": "...", ...}` here and get JSON back. Commands go through the same calls as
//! the menus and keys. Everything runs on the game thread.
use super::client::Client;
use crate::control::{Channel, Held, Pending};
use crate::items::ItemInfo;
use crate::network::wire;
use crate::render::{Action, Page};
use bevy::prelude::*;
use serde_json::{Value, json};

#[cfg(feature = "mod-menu")]
type Mods = crate::mod_menu::ModMenu;
#[cfg(not(feature = "mod-menu"))]
type Mods = ();

/// Answers `--control` requests on the game thread. See control.rs and mcp.rs.
pub(super) fn control(
    channel: Option<Res<Channel>>,
    mut held: ResMut<Held>,
    mut client: ResMut<Client>,
    #[cfg(feature = "mod-menu")] mut mods: ResMut<Mods>,
    time: Res<Time>,
    mut commands: Commands,
) {
    let Some(channel) = channel else { return };
    #[cfg(not(feature = "mod-menu"))]
    let mut mods = ();
    let now = time.elapsed_secs();
    let pending: Vec<_> = channel.requests.lock().unwrap().try_iter().collect();
    for Pending { request, reply } in pending {
        let answer = control_command(&mut client, &mut mods, &mut held, &request, now, &mut commands);
        let _ = reply.send(answer.unwrap_or_else(|error| json!({ "ok": false, "error": error })));
    }
}

/// Runs Lua scripts between the network poll and movement. See mod_menu/lua.
#[cfg(feature = "lua")]
pub(super) fn run_scripts(
    time: Res<Time>,
    mut client: ResMut<Client>,
    mut mods: ResMut<Mods>,
    mut held: ResMut<Held>,
    mut scripts: NonSendMut<crate::mod_menu::lua::Scripts>,
) {
    let input = mods.take_lua_input();
    let mut host = ClientHost { client: &mut client, mods: &mut mods, held: &mut held, now: time.elapsed_secs() };
    let events = scripts.events(host.client.connection.as_mut(), &input.keys, time.delta_secs());
    scripts.frame(&mut host, input, &events, time.elapsed_secs_f64());
    client.dirty |= scripts.show(&mut mods.lua);
}

/// Handles the commands only `--control` offers, then the shared ones.
fn control_command(
    client: &mut Client,
    mods: &mut Mods,
    held: &mut Held,
    request: &Value,
    now: f32,
    commands: &mut Commands,
) -> Result<Value, String> {
    let cmd = request["cmd"].as_str().ok_or("cmd is required")?;
    client.dirty = true;
    if cmd == "quit" {
        client.action(Action::Quit, now);
        return Ok(json!({ "ok": true, "quitting": true }));
    }
    if cmd == "screenshot" {
        let path = std::path::PathBuf::from(request["path"].as_str().ok_or("path is required")?);
        if path.extension().and_then(|e| e.to_str()) != Some("png") {
            return Err("screenshot path must end in .png".into());
        }
        if path.exists() {
            return Err("screenshot output must be a new file".into());
        }
        commands
            .spawn(bevy::render::view::screenshot::Screenshot::primary_window())
            .observe(bevy::render::view::screenshot::save_to_disk(path.clone()));
        return Ok(json!({ "ok": true, "path": path }));
    }
    if cmd == "connect" {
        if client.connection.is_some() {
            return Err("already connected".into());
        }
        if client.page != Page::Online {
            client.action(Action::Page(Page::Online), now);
        }
        // A private server needs a guest name, and a fresh save has none. This one is not saved.
        let name = client.settings.name.trim();
        let usable = (1..=18).contains(&name.len()) && name.bytes().all(|b| b.is_ascii_alphanumeric());
        if client.connection_options.profile.modern() && !client.auth_account_mode && !usable {
            client.settings.name = "Player".into();
        }
        client.action(Action::Connect, now);
        return Ok(json!({ "ok": true, "note": "signing in with the saved login; poll status" }));
    }
    if cmd == "clear_view" {
        // Folds the inventory and the chat away, as dragging both handles does.
        let hud = &mut client.hud;
        (hud.inventory_open, hud.console_open, hud.chat_open) = (false, false, false);
        (hud.inventory_y, hud.console_y) = (1120., 0.);
        return Ok(json!({ "ok": true }));
    }
    if cmd == "script" {
        let scene = client.script_scene().ok_or("a script needs a loaded world")?;
        let updates = client.parity.start(request, scene)?;
        return Ok(json!({ "ok": true, "updates": updates }));
    }
    if cmd == "script_result" {
        return Ok(client.parity.result());
    }
    run(client, mods, held, request, now)
}

/// Runs one shared command.
fn run(
    client: &mut Client,
    mods: &mut Mods,
    held: &mut Held,
    request: &Value,
    now: f32,
) -> Result<Value, String> {
    let int = |key: &str| request[key].as_i64().ok_or(format!("{key} is required"));
    let text = |key: &str| request[key].as_str().ok_or(format!("{key} is required"));
    let tile = || -> Result<[i32; 2], String> { Ok([int("x")? as i32, int("y")? as i32]) };
    let item_id = |key: &str| u16::try_from(int(key)?).map_err(|_| format!("{key} is not an item ID"));
    let seconds = request["seconds"].as_f64().unwrap_or(0.5).clamp(0.05, 10.) as f32;
    let cmd = text("cmd")?;
    // Commands that work without a connection, or that go through the menu actions.
    match cmd {
        "status" => return Ok(status(client)),
        "net_status" => {
            return Ok(json!({
                "ok": true,
                "connected": client.connection.is_some(),
                "state": client.connection.as_ref().map(|c| format!("{:?}", c.session.state)),
            }));
        }
        "console" => {
            let n = request["lines"].as_u64().unwrap_or(20).min(200) as usize;
            let log = &client.selector.log;
            return Ok(json!({ "ok": true, "lines": log[log.len().saturating_sub(n)..] }));
        }
        "move" => {
            let (left, right) = match request["direction"].as_str() {
                Some("left") => (true, false),
                Some("right") => (false, true),
                _ => return Err("direction must be left or right".into()),
            };
            let jump = request["jump"].as_bool().unwrap_or(false);
            *held = Held {
                input: crate::avatar::Input { left, right, jump, jump_pressed: jump },
                until: now + seconds,
            };
            return Ok(json!({ "ok": true, "seconds": seconds }));
        }
        "jump" => {
            *held = Held {
                input: crate::avatar::Input { jump: true, jump_pressed: true, ..Default::default() },
                until: now + seconds,
            };
            return Ok(json!({ "ok": true, "seconds": seconds }));
        }
        "stop" => {
            *held = Default::default();
            return Ok(json!({ "ok": true }));
        }
        "join" => {
            let name = request["world"].as_str().ok_or("world is required")?;
            crate::network::session_world_name(name)?;
            if client.page != Page::WorldSelect {
                return Err(format!("join needs the world selector, page is {:?}", client.page));
            }
            client.selector.name = name.to_string();
            client.action(Action::EnterWorld, now);
            return Ok(json!({ "ok": true, "note": "joining; poll status" }));
        }
        "leave" => {
            client.action(Action::LeaveWorld, now);
            return Ok(json!({ "ok": true }));
        }
        "select" => {
            let id = int("item")? as u16;
            client.action(Action::SelectItem(id), now);
            let selected = client.connection.as_ref().map(|c| c.session.inventory.selected);
            return Ok(json!({ "ok": selected == Some(id), "selected_item": selected }));
        }
        "dialog_click" => {
            use crate::dialog::Record;
            let wanted = text("name")?;
            let record = open_dialog(client)?
                .records
                .iter()
                .position(|r| match r {
                    Record::Button { name, .. } | Record::Link { name, .. } => name == wanted,
                    _ => false,
                })
                .ok_or(format!("the dialog has no button {wanted}"))?;
            client.action(Action::DialogButton(record), now);
            return Ok(json!({ "ok": true }));
        }
        "dialog_submit" | "dialog_close" => {
            open_dialog(client)?;
            let action = if cmd == "dialog_submit" { Action::DialogSubmit } else { Action::DialogCancel };
            client.action(action, now);
            return Ok(json!({ "ok": true }));
        }
        "dialog_set" => {
            let (name, value) = (text("name")?, text("value")?);
            let input = open_dialog(client)?
                .inputs
                .iter_mut()
                .find(|i| i.name == name)
                .ok_or(format!("the dialog has no field {name}"))?;
            if input.password {
                return Err("password fields can only be typed by hand".into());
            }
            input.value.clear();
            input.append(value);
            return Ok(json!({ "ok": true, "value": input.value }));
        }
        "dialog_check" => {
            let name = text("name")?;
            let checked = request["checked"].as_bool().unwrap_or(true);
            let checkbox = open_dialog(client)?
                .checkboxes
                .iter_mut()
                .find(|c| c.name == name)
                .ok_or(format!("the dialog has no checkbox {name}"))?;
            checkbox.checked = checked;
            return Ok(json!({ "ok": true, "checked": checked }));
        }
        _ => {}
    }
    // Routes, teleport, toggles, farming, waypoints and the recorder belong to the menu.
    #[cfg(feature = "mod-menu")]
    if let Some(result) = mods.command(client.connection.as_mut(), cmd, request) {
        return result;
    }
    #[cfg(not(feature = "mod-menu"))]
    let _ = mods;
    let connection = client.connection.as_mut().ok_or("not connected")?;
    // Packets go through the connection so they are logged and flushed at once.
    match cmd {
        "net_text" => {
            let kind = int("kind")?;
            if !matches!(kind, 2 | 3) {
                return Err("text packets are type 2 or 3".into());
            }
            connection.send_raw(wire::text_packet(kind as u32, text("text")?), true);
            return Ok(json!({ "ok": true }));
        }
        "net_raw" => {
            let bytes = from_hex(text("hex")?)?;
            if bytes.is_empty() || bytes.len() > 64 * 1024 {
                return Err("a packet needs 1 to 65536 bytes".into());
            }
            connection.send_raw(bytes, request["reliable"].as_bool().unwrap_or(true));
            return Ok(json!({ "ok": true }));
        }
        "net_packet" => {
            let subtype = u8::try_from(int("type")?).map_err(|_| "type must be 0 to 255")?;
            let value = int("value").unwrap_or(0) as u32;
            let at = |key: &str| request[key].as_f64().unwrap_or(0.) as f32;
            let tile = [int("tile_x").unwrap_or(0) as i32, int("tile_y").unwrap_or(0) as i32];
            let bytes = crate::interaction::request(subtype, value, [at("x"), at("y")], tile);
            connection.send_raw(bytes, request["reliable"].as_bool().unwrap_or(true));
            return Ok(json!({ "ok": true }));
        }
        _ => {}
    }
    let session = &mut connection.session;
    match cmd {
        "use_tile" => {
            if let Some(id) = request["item"].as_u64() {
                session.inventory.selected = id as u16;
            }
            let at = tile()?;
            let sent = session.edit_tile(at)?;
            Ok(json!({ "ok": true, "sent": sent, "item": session.inventory.selected, "hint": session.interaction_hint }))
        }
        "activate" => {
            let sent = session.activate_tile(tile()?)?;
            Ok(json!({ "ok": true, "sent": sent }))
        }
        "chat" => {
            let sent = session.send_chat(text("text")?)?;
            Ok(json!({ "ok": true, "sent": sent }))
        }
        "hud" => {
            let action = text("action")?;
            if !matches!(action, "respawn" | "drop" | "trash" | "info" | "favourite" | "friends") {
                return Err(format!("unknown action {action}"));
            }
            if !request["item"].is_null() {
                let id = item_id("item")?;
                if session.inventory.quantity(id) == 0 {
                    return Err(format!("item {id} is not in the inventory"));
                }
                session.inventory.selected = id;
            }
            session.hud_request(action)?;
            Ok(json!({ "ok": true }))
        }
        "set_skin" => {
            let color = u32::try_from(int("color")?).map_err(|_| "color must fit in 32 bits")?;
            session.set_skin(color)?;
            Ok(json!({ "ok": true }))
        }
        "wrench_player" => {
            // The session wrenches only with the wrench in hand.
            let id = int("net_id")? as i32;
            let previous = std::mem::replace(&mut session.inventory.selected, 32);
            let sent = session.wrench_player(id);
            session.inventory.selected = previous;
            Ok(json!({ "ok": true, "sent": sent? }))
        }
        "collect" => {
            let uid = u32::try_from(int("uid")?).map_err(|_| "uid is not an object ID")?;
            let sent = session.collect_object(uid)?;
            Ok(json!({ "ok": true, "sent": sent }))
        }
        "inventory" => {
            let items = session.items.clone();
            let name = |id: u16| {
                items.as_ref().and_then(|db| db.records.get(id as usize))
                    .map(|r| String::from_utf8_lossy(&r.name).into_owned())
            };
            let stacks: Vec<_> = session.inventory.stacks.iter()
                .map(|(id, s)| json!({ "item": id, "name": name(*id), "amount": s.amount }))
                .collect();
            Ok(json!({ "ok": true, "selected_item": session.inventory.selected, "items": stacks }))
        }
        "tile" => {
            let world = session.world.as_ref().ok_or("no loaded world")?;
            let index = crate::interaction::index(world, tile()?)?;
            let t = &world.tiles[index];
            let name = |id: u16| {
                session.items.as_ref().and_then(|db| db.records.get(id as usize))
                    .map(|r| String::from_utf8_lossy(&r.name).into_owned())
            };
            let extra: String =
                t.extra.as_ref().map(|e| format!("{e:?}")).unwrap_or_default().chars().take(400).collect();
            Ok(json!({
                "ok": true,
                "index": index,
                "foreground": t.foreground, "foreground_name": name(t.foreground),
                "background": t.background, "background_name": name(t.background),
                "parent": t.parent,
                "flags": format!("0x{:04x}", t.flags),
                "extra": extra,
            }))
        }
        "tiles" => {
            let world = session.world.as_ref().ok_or("no loaded world")?;
            let (w, h) = (world.width as i64, world.height as i64);
            let bound = |key: &str, default: i64| request[key].as_i64().unwrap_or(default);
            let (ax, bx) = (bound("x1", 0), bound("x2", w - 1));
            let (ay, by) = (bound("y1", 0), bound("y2", h - 1));
            let mut tiles = Vec::new();
            for y in ay.min(by).max(0)..=ay.max(by).min(h - 1) {
                for x in ax.min(bx).max(0)..=ax.max(bx).min(w - 1) {
                    let t = &world.tiles[(y * w + x) as usize];
                    tiles.push(json!({
                        "x": x, "y": y, "fg": t.foreground, "bg": t.background, "flags": t.flags, "parent": t.parent,
                    }));
                }
            }
            Ok(json!({ "ok": true, "tiles": tiles }))
        }
        "can_edit" => {
            let world = session.world.as_ref().ok_or("no loaded world")?;
            let index = crate::interaction::index(world, tile()?)?;
            let user = session.avatars.local().and_then(|p| p.user_id);
            Ok(json!({ "ok": true, "can_edit": world.can_edit(index, user)? }))
        }
        "objects" => {
            let world = session.world.as_ref().ok_or("no loaded world")?;
            let objects: Vec<_> = world
                .objects
                .iter()
                .map(|o| {
                    let name = session.items.as_ref().and_then(|db| db.records.get(o.item as usize)).map(item_name);
                    json!({
                        "uid": o.uid, "item": o.item, "name": name, "amount": o.amount, "x": o.x, "y": o.y,
                        "tile_x": ((o.x + 8.) / 32.).floor() as i32, "tile_y": ((o.y + 8.) / 32.).floor() as i32,
                    })
                })
                .collect();
            Ok(json!({ "ok": true, "objects": objects }))
        }
        "player" => {
            let mut out = player_json(session.avatars.local().ok_or("no local avatar")?);
            out["ok"] = json!(true);
            out["gems"] = json!(session.gems);
            out["level"] = json!(session.stats.level);
            Ok(out)
        }
        "players" => {
            let players: Vec<_> = session.avatars.actors.values().map(player_json).collect();
            Ok(json!({ "ok": true, "players": players }))
        }
        "item" => {
            let id = item_id("item")?;
            let item = session.items.as_ref().and_then(|db| db.records.get(id as usize)).ok_or("unknown item")?;
            Ok(json!({ "ok": true, "item": item_json(item) }))
        }
        "find_items" => {
            let items = session.items.as_ref().ok_or("no item database yet")?;
            let query = text("name")?.trim().to_lowercase();
            if query.is_empty() {
                return Err("name is required".into());
            }
            let limit = request["limit"].as_u64().unwrap_or(50).clamp(1, 1000) as usize;
            let mut found: Vec<(bool, &ItemInfo)> = items
                .records
                .iter()
                .filter_map(|r| {
                    let name = item_name(r).to_lowercase();
                    name.contains(&query).then_some((name != query, r))
                })
                .collect();
            // An exact name comes first, then item ID order.
            found.sort_by_key(|(partial, r)| (*partial, r.id));
            let found: Vec<_> = found.into_iter().take(limit).map(|(_, r)| item_json(r)).collect();
            Ok(json!({ "ok": true, "items": found }))
        }
        "dialog" => Ok(json!({ "ok": true, "dialog": session.dialog.as_ref().map(dialog_json) })),
        "trade" => Ok(json!({ "ok": true, "trade": session.trade_json() })),
        other => Err(format!("unknown command {other}")),
    }
}

fn status(client: &Client) -> Value {
    let mut out = json!({
        "ok": true,
        "page": format!("{:?}", client.page),
        "message": client.message,
        "authenticated": client.auth.state.is_authenticated(),
        "guest": matches!(client.auth.state, crate::network::auth::AuthState::Guest),
        "signing_in": client.auth.state.is_busy() || client.login_screen.is_some(),
        "connected": client.connection.is_some(),
    });
    if let Some(c) = &client.connection {
        let s = &c.session;
        out["state"] = json!(format!("{:?}", s.state));
        out["hint"] = json!(s.interaction_hint);
        if let Some(w) = &s.world {
            out["world"] = json!({
                "name": String::from_utf8_lossy(&w.name),
                "width": w.width,
                "height": w.height,
            });
        }
        if let Some(p) = s.avatars.local() {
            out["player"] = json!({
                "name": p.name,
                "position": p.position,
                "tile": [((p.position[0] + p.size[0] / 2.) / 32.).floor(), ((p.position[1] + p.size[1] / 2.) / 32.).floor()],
                "dead": p.dead,
            });
        }
        out["selected_item"] = json!(s.inventory.selected);
    }
    out
}

fn open_dialog(client: &mut Client) -> Result<&mut crate::dialog::Dialog, String> {
    client
        .connection
        .as_mut()
        .and_then(|c| c.session.dialog.as_mut())
        .ok_or_else(|| "no dialog is open".to_string())
}

fn item_name(item: &ItemInfo) -> String {
    String::from_utf8_lossy(&item.name).into_owned()
}

fn item_json(item: &ItemInfo) -> Value {
    json!({
        "id": item.id,
        "name": item_name(item),
        "rarity": item.rarity,
        "action": item.action,
        "collision": item.collision_type,
        "break_hits": item.break_hits,
        "grow_time": item.grow_time,
        "max_amount": item.max_amount,
        "clothing_type": item.clothing_type,
        "ingredients": item.ingredients,
    })
}

pub(crate) fn player_json(p: &crate::avatar::Player) -> Value {
    json!({
        "net_id": p.net_id,
        "user_id": p.user_id,
        "name": p.name,
        "country": p.country,
        "local": p.local,
        "x": p.position[0],
        "y": p.position[1],
        "width": p.size[0],
        "height": p.size[1],
        "tile_x": ((p.position[0] + p.size[0] / 2.) / 32.).floor() as i32,
        "tile_y": ((p.position[1] + p.size[1] / 2.) / 32.).floor() as i32,
        "velocity_x": p.velocity[0],
        "velocity_y": p.velocity[1],
        "grounded": p.grounded,
        "facing_left": p.facing_left,
        "dead": p.dead,
        "frozen": p.frozen,
        "invisible": p.invisible,
        "clothing": p.clothing,
    })
}

/// Password values are masked by `Input::display_value`.
pub(crate) fn dialog_json(dialog: &crate::dialog::Dialog) -> Value {
    use crate::dialog::Record;
    let mut texts = Vec::new();
    let mut buttons = Vec::new();
    for record in &dialog.records {
        match record {
            Record::Label { text, .. } | Record::Textbox { text, .. } | Record::SmallText { text, .. } => {
                texts.push(text.clone());
            }
            Record::Button { name, text } | Record::Link { name, text, .. } => {
                buttons.push(json!({ "name": name, "text": text }));
            }
            _ => {}
        }
    }
    let inputs: Vec<_> = dialog
        .inputs
        .iter()
        .map(|i| json!({ "name": i.name, "label": i.label, "value": i.display_value(), "password": i.password }))
        .collect();
    let checkboxes: Vec<_> = dialog
        .checkboxes
        .iter()
        .map(|c| json!({ "name": c.name, "label": c.label, "checked": c.checked }))
        .collect();
    json!({
        "name": dialog.name,
        "texts": texts,
        "buttons": buttons,
        "inputs": inputs,
        "checkboxes": checkboxes,
        "ok_text": dialog.ok,
        "cancel_text": dialog.cancel,
    })
}

fn from_hex(text: &str) -> Result<Vec<u8>, String> {
    if text.len() % 2 != 0 || !text.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err("invalid hex".into());
    }
    (0..text.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&text[i..i + 2], 16).map_err(|e| e.to_string()))
        .collect()
}

/// The game as the Lua executor sees it.
#[cfg(feature = "lua")]
struct ClientHost<'a> {
    client: &'a mut Client,
    mods: &'a mut Mods,
    held: &'a mut Held,
    now: f32,
}

#[cfg(feature = "lua")]
impl crate::mod_menu::lua::Host for ClientHost<'_> {
    fn call(&mut self, request: &Value) -> Result<Value, String> {
        // Scripts poll with reads every frame; only actions need a redraw.
        self.client.dirty |= !crate::mod_menu::lua::is_read(request["cmd"].as_str().unwrap_or_default());
        run(self.client, self.mods, self.held, request, self.now)
    }
    fn release(&mut self, undo: &crate::mod_menu::lua::Undo) {
        if undo.moved {
            *self.held = Held::default();
        }
        self.mods.undo(undo);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hex_is_checked() {
        assert_eq!(from_hex("04000aFF").unwrap(), [4, 0, 10, 255]);
        assert!(from_hex("abc").is_err());
        assert!(from_hex("zz").is_err());
        assert!(from_hex("é").is_err());
    }
}
