//! Turns what changed since the last frame into script events.
use crate::mod_menu::netdebug;
use crate::network::Connection;
use crate::network::diagnostics::{EventQueue, SessionEvent};
use crate::network::wire::Variant;
use crate::runtime::commands::{dialog_json, player_json};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

/// Every name `script.on` accepts.
pub const NAMES: &[&str] = &[
    "update", "chat", "callback", "packet_in", "packet_out", "tile_changed", "player_join",
    "player_leave", "dialog", "world_enter", "world_leave", "key",
];

#[derive(Clone, Debug)]
pub struct Event {
    pub name: &'static str,
    pub args: Vec<Value>,
}

/// The last seen state, compared each frame.
#[derive(Default)]
pub struct Watch {
    world: Option<String>,
    players: BTreeMap<i32, String>,
    /// Foreground, background and flags. Empty while nobody listens to tiles.
    tiles: Vec<[u16; 3]>,
    /// Revision of the open dialog.
    dialog: Option<u64>,
}

impl Watch {
    pub fn collect(
        &mut self,
        connection: Option<&mut Connection>,
        wanted: &BTreeSet<&'static str>,
        keys: &[String],
        dt: f32,
    ) -> Vec<Event> {
        let mut all = vec![Event { name: "update", args: vec![json!(dt)] }];
        all.extend(keys.iter().map(|key| Event { name: "key", args: vec![json!(key)] }));
        let Some(connection) = connection else {
            if let Some(name) = self.world.take() {
                all.push(Event { name: "world_leave", args: vec![json!(name)] });
            }
            *self = Self::default();
            all.retain(|e| wanted.contains(e.name));
            return all;
        };
        let profile = connection.session.profile;
        let session = &mut connection.session;

        // Queue console lines, calls and packets only while somebody listens.
        let listen = ["chat", "callback", "packet_in", "packet_out"].iter().any(|name| wanted.contains(name));
        if !listen {
            session.events = None;
        } else {
            for event in session.events.get_or_insert_with(EventQueue::default).entries.drain(..) {
                all.push(match event {
                    SessionEvent::Console(line) => Event { name: "chat", args: vec![json!(line)] },
                    SessionEvent::Callback { net_id, slots } => {
                        let mut slots = slots.iter().map(variant);
                        let name = slots.next().unwrap_or_default();
                        Event { name: "callback", args: vec![name, json!(slots.collect::<Vec<_>>()), json!(net_id)] }
                    }
                    SessionEvent::Packet { outbound, bytes } => {
                        let name = if outbound { "packet_out" } else { "packet_in" };
                        if !wanted.contains(name) {
                            continue;
                        }
                        let (text, movement) = netdebug::summary(&bytes, profile);
                        let kind = bytes.first().copied();
                        let subtype = bytes.get(4).copied().filter(|_| kind == Some(4));
                        let info = json!({
                            "text": text,
                            "movement": movement,
                            "size": bytes.len(),
                            "type": kind,
                            "subtype": subtype,
                        });
                        Event { name, args: vec![info] }
                    }
                });
            }
        }

        let world = session.world.as_ref();
        let name = world.map(|w| String::from_utf8_lossy(&w.name).into_owned());
        if name != self.world {
            if let Some(old) = self.world.take() {
                all.push(Event { name: "world_leave", args: vec![json!(old)] });
            }
            self.players.clear();
            self.tiles.clear();
            if let Some(new) = &name {
                all.push(Event { name: "world_enter", args: vec![json!(new)] });
            }
            self.world = name;
        }

        let actors = &session.avatars.actors;
        self.players.retain(|id, name| {
            let here = actors.contains_key(id);
            if !here {
                all.push(Event { name: "player_leave", args: vec![json!({ "net_id": id, "name": name })] });
            }
            here
        });
        for (id, player) in actors {
            if !self.players.contains_key(id) {
                self.players.insert(*id, player.name.clone());
                if !player.local {
                    all.push(Event { name: "player_join", args: vec![player_json(player)] });
                }
            }
        }

        match world.filter(|_| wanted.contains("tile_changed")) {
            None => self.tiles.clear(),
            Some(world) => {
                let state = |t: &crate::world::Tile| [t.foreground, t.background, t.flags];
                if self.tiles.len() != world.tiles.len() {
                    // The first look is the baseline, not a change.
                    self.tiles = world.tiles.iter().map(state).collect();
                }
                for (i, (old, tile)) in self.tiles.iter_mut().zip(&world.tiles).enumerate() {
                    let new = state(tile);
                    if *old != new {
                        let info = json!({
                            "x": i as u32 % world.width, "y": i as u32 / world.width,
                            "fg": new[0], "bg": new[1], "flags": new[2],
                            "old_fg": old[0], "old_bg": old[1], "old_flags": old[2],
                        });
                        all.push(Event { name: "tile_changed", args: vec![info] });
                        *old = new;
                    }
                }
            }
        }

        let dialog = session.dialog.as_ref().map(|_| session.dialog_revision);
        if dialog != self.dialog {
            self.dialog = dialog;
            all.push(Event { name: "dialog", args: vec![json!(session.dialog.as_ref().map(dialog_json))] });
        }
        all.retain(|e| wanted.contains(e.name));
        all
    }
}

/// Text goes through the packet viewer's credential redaction.
fn variant(value: &Variant) -> Value {
    match value {
        Variant::Float(v) => json!(v),
        Variant::String(s) => json!(netdebug::redact(&String::from_utf8_lossy(s))),
        Variant::Vec2(v) => json!(v),
        Variant::Vec3(v) => json!(v),
        Variant::Rect(v) => json!(v),
        Variant::UInt(v) => json!(v),
        Variant::Int(v) => json!(v),
        // A Lua number cannot hold every 64-bit value.
        Variant::UInt64(v) => json!(v.to_string()),
    }
}
