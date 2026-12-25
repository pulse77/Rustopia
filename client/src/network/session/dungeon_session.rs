//! Dungeons in the session: which calls and packets feed `dungeon.rs`, and what its frames do to
//! the avatars, the tiles and the server.
use super::*;
use crate::{
    avatar::{DungeonMove, Input, Movement, Player},
    dungeon::{Events, Local, PlayerState, Snapshot},
    dungeon_physics::{Keys, Scene, Touch},
    dungeon_shots::Target,
};
use std::collections::BTreeMap;

fn whole(value: Option<&Option<Variant>>) -> i32 {
    match value {
        Some(Some(Variant::Int(v))) => *v,
        Some(Some(Variant::UInt(v))) => *v as i32,
        _ => 0,
    }
}
fn scene<'a>(player: &Player, world: &'a crate::world::World, items: &'a ItemDatabase) -> Scene<'a> {
    Scene {
        world,
        items,
        user_id: player.user_id,
        size: player.size,
        pace: player.pace(),
        clothes: player.clothing,
        ghost: player.state[0] & 1 != 0,
        slow_fall: player.state[1] & 1 << 18 != 0,
    }
}
/// Another player in a snapshot (5.63 `SetVisualState` 140522e20). The one-time flags have the
/// bits of the ordinary movement packet and run its code, once for each snapshot.
fn show_remote(player: &mut Player, state: &PlayerState, fresh: bool, scene: &Scene, now: Duration) -> DungeonMove {
    let grounded = state.flags & 0x20 != 0;
    let position = [0, 1].map(|i| f32::from(state.at[i]) - player.size[i] * 0.5);
    let velocity = [f32::from(state.velocity[0]), if grounded { 0. } else { f32::from(state.velocity[1]) }];
    if fresh {
        let index = usize::from(state.map_index);
        let width = (scene.world.width as usize).max(1);
        let tile = scene.world.tiles.get(index);
        // Flag 4 has no meaning here, and a bounce needs its tile.
        let flags = state.flags & !4 & if tile.is_none() { !0x8000 } else { !0 };
        let item = tile.map_or(0, |t| t.foreground.into());
        let tile = [(index % width) as i32, (index / width) as i32];
        player.receive(Movement { position, velocity, flags, item, tile }, now);
        if flags & 0x80 != 0 && (index == 0 || flags & 0x8000 != 0) {
            player.grounded = grounded;
            player.jump_sound(scene.items, false);
        }
    }
    DungeonMove { position, velocity, grounded, left: state.flags & 0x10 != 0, jump: false, flags: state.flags }
}

impl Session {
    pub(super) fn dungeon_live(&self) -> bool {
        self.world.as_ref().is_some_and(|world| crate::dungeon::is_live(world, self.options.server_proto))
    }
    /// The start window's own calls. True for the one that opens it, which ends here. Like the
    /// other windows it does not open over one that is already there.
    pub(super) fn dungeon_start_call(&mut self, name: &[u8], slots: &[Option<Variant>]) -> bool {
        let opens = name == b"OnDialogRequestRML"
            && matches!(&slots[1], Some(Variant::String(route)) if route == crate::dungeon_start::ROUTE);
        if opens && self.dialog_open() {
            return true;
        }
        let (start, now) = (&mut self.avatars.dungeon.start, self.clock);
        if !opens && !start.is_open() {
            return false;
        }
        let read = if opens {
            start.open(slots[2].as_ref(), now)
        } else {
            start.receive(&String::from_utf8_lossy(name), &slots[1..], now)
        };
        if let Err(error) = read {
            self.log.event(format_args!("dungeon window: {error}"));
        }
        bump(&mut self.scene_revision);
        opens
    }
    /// Something the player did in the start window; sends what it returns.
    pub fn dungeon_start_event(
        &mut self,
        event: impl FnOnce(&mut crate::dungeon_start::DungeonStart) -> Option<String>,
    ) {
        if let Some(text) = event(&mut self.avatars.dungeon.start) {
            self.outgoing.text(&text);
        }
        bump(&mut self.scene_revision);
    }
    /// The server calls of dungeons and of the party panel.
    pub(super) fn dungeon_call(&mut self, name: &str, args: &[Option<Variant>]) {
        let dungeon = &mut self.avatars.dungeon;
        match name {
            "OnSetDungeonXMLIndexes" | "OnSetNpcXMLIndexes" => {
                let lists = if name == "OnSetNpcXMLIndexes" { 1 } else { 3 };
                for (list, text) in args.iter().take(lists).enumerate() {
                    if let Some(Variant::String(text)) = text {
                        dungeon.names.set(list, text);
                    }
                }
            }
            "OnSetDungeonWorldInfo" => dungeon.bosses = whole(args.first()),
            "OnSetDungeonSouls" => dungeon.souls = whole(args.first()),
            "OnModDungeonSouls" => dungeon.souls = dungeon.souls.saturating_add(whole(args.first())),
            "OnPartyUIUpdate" => self.avatars.party.receive(args, self.clock),
            _ => {}
        }
    }
    /// Net messages 9 and 10. The original reads them in any world; here they count only where
    /// something uses them. A malformed one is dropped.
    pub(super) fn dungeon_packet(&mut self, kind: u32, body: &[u8]) {
        if !self.dungeon_live() {
            return;
        }
        let read = match kind {
            9 => Snapshot::read(body).map(|new| self.dungeon_snapshot(new)),
            10 => Events::read(body).map(|new| self.avatars.dungeon.receive_events(new)),
            _ => Ok(()),
        };
        if let Err(error) = read {
            self.log.event(format_args!("dungeon packet {kind} dropped: {error}"));
        }
    }
    fn dungeon_snapshot(&mut self, new: Snapshot) {
        let (Some(world), Some(items)) = (&self.world, &self.items) else { return };
        let actors = &self.avatars.actors;
        let own = self.avatars.local_id.and_then(|id| Some((id, scene(actors.get(&id)?, world, items))));
        let name = |id: i32| actors.get(&id).map(|p| crate::dungeon_view::plain(&p.name));
        self.avatars.dungeon.receive_snapshot(new, self.clock, own, name);
    }
    /// One frame of a dungeon (5.63 `OnUpdateDungeon` 140562b30): where each avatar goes, or
    /// nothing in every other world.
    pub(super) fn step_dungeon(&mut self, input: Input, now: Duration) -> Option<BTreeMap<i32, DungeonMove>> {
        if !self.dungeon_live() {
            return None;
        }
        let (world, items) = (self.world.as_ref()?, self.items.as_ref()?);
        let own = self.avatars.local_id.and_then(|id| self.avatars.actors.get(&id));
        let local = own.map(|player| Local {
            net_id: player.net_id,
            position: player.position,
            keys: Keys { left: input.left, right: input.right, jump: input.jump, down: player.down_key },
            frozen: player.freeze_state == 1,
            facing_left: player.facing_left,
            scene: scene(player, world, items),
        });
        let frame = self.avatars.dungeon.update(now, local);
        for (packet, reliable) in frame.packets {
            if reliable {
                self.outgoing.push_back(packet);
            } else {
                self.outgoing.push_movement(packet, false);
            }
        }
        let players = self.avatars.actors.values().filter(|p| !p.dead);
        let mut targets: Vec<_> = players.map(|p| Target::player(p.position, p.size)).collect();
        targets.extend(self.avatars.dungeon.npcs.values().filter_map(crate::npc_renderers::Npc::target));
        let flights = &mut self.avatars.dungeon.flights;
        flights.advance(frame.seconds, world, items, &targets);
        flights.show(&mut self.avatars.v2);
        // Whoever has no news stays where they are.
        let still = |p: &Player| DungeonMove {
            position: p.position,
            velocity: [0.; 2],
            grounded: p.grounded,
            left: p.facing_left,
            jump: false,
            flags: 0,
        };
        let mut moves: BTreeMap<i32, DungeonMove> =
            self.avatars.actors.iter().map(|(id, p)| (*id, still(p))).collect();
        for (state, fresh) in frame.remotes {
            let id = i32::from(state.net_id);
            if let Some(player) = self.avatars.actors.get_mut(&id) {
                let scene = scene(player, world, items);
                moves.insert(id, show_remote(player, &state, fresh, &scene, now));
            }
        }
        for (id, at) in frame.moved {
            let id = i32::from(id);
            if let (Some(player), Some(place)) = (self.avatars.actors.get(&id), moves.get_mut(&id)) {
                place.position = [0, 1].map(|i| at[i] - player.size[i] * 0.5);
            }
        }
        let width = (world.width as usize).max(1);
        let place = |i: usize| [(i % width) as i32, (i / width) as i32];
        if let Some(player) = self.avatars.local_id.and_then(|id| self.avatars.actors.get_mut(&id))
            && let Some((position, body)) = self.avatars.dungeon.body()
        {
            // UpdateVisualStateFromECS (5.43 `140b91d20`, unverified in 5.63).
            let [x, y] = body.velocity;
            let velocity = if body.grounded { [if x.abs() < 10. { 0. } else { x }, 0.] } else { [x, y] };
            // Between two steps a punch has already turned the avatar.
            let left = if frame.stepped { body.left } else { player.facing_left };
            let (grounded, flags) = (body.grounded, body.flags);
            moves.insert(player.net_id, DungeonMove { position, velocity, grounded, left, jump: input.jump, flags });
            for touch in &frame.touched {
                match *touch {
                    Touch::Jump => player.jump_sound(items, false),
                    Touch::Hurt => player.burned(),
                    Touch::Bounce(i) if player.springs.len() < 16 => {
                        let item = world.tiles.get(i).map_or(0, |t| t.foreground.into());
                        player.springs.push((place(i), item));
                    }
                    Touch::Bounce(_) | Touch::Checkpoint(_) => {}
                }
            }
        }
        for (at, block) in frame.deaths {
            self.avatars.effects.emit_pieces(at, block);
        }
        let used = |touch: &Touch| if let Touch::Checkpoint(i) = *touch { Some(place(i)) } else { None };
        let used: Vec<_> = frame.touched.iter().filter_map(used).collect();
        self.avatars.messages.set_extra(self.avatars.dungeon.text());
        for tile in used {
            if let Err(error) = self.activate_tile(tile) {
                self.interaction_hint = error;
            }
        }
        Some(moves)
    }
    /// `IsDungeonPunchActive` (5.43 `140b78060`) and `UsedDungeonPunch` (`140b91f10`), both
    /// unverified in 5.63: with an empty hand, while monsters are left, a punch fires the
    /// player's abilities and never reaches a tile. Without a point it goes 96 pixels ahead.
    pub(super) fn dungeon_punch(&mut self, point: Option<[f32; 2]>) -> bool {
        if !self.dungeon_live() || !self.avatars.dungeon.can_punch() {
            return false;
        }
        let seed = self.avatars.effects.native.rand.int(0, 256) as u8;
        let Some(player) = self.avatars.local_mut().filter(|p| p.clothing[5] == 0) else { return false };
        let middle = player.center_point();
        let ahead = if player.facing_left { -96. } else { 96. };
        let target = point.filter(|p| p.iter().all(|v| v.is_finite())).unwrap_or([middle[0] + ahead, middle[1]]);
        let id = player.net_id;
        player.facing_left = target[0] < middle[0];
        self.avatars.dungeon.punch(id, middle, target, seed, self.clock);
        true
    }
    /// A pressed part of the dungeon panel (5.63 `140b77560`, `140b77d60`).
    pub fn dungeon_click(&mut self, click: crate::dungeon_view::Click) {
        match click {
            crate::dungeon_view::Click::Players => {
                let dungeon = &mut self.avatars.dungeon;
                dungeon.expanded = !dungeon.expanded && dungeon.members.iter().any(|m| !m.local);
            }
            crate::dungeon_view::Click::Backpack => {
                if self.dungeon_live() {
                    self.outgoing.text("action|dungeonBackpackClicked\n");
                }
            }
        }
    }
    /// A pressed party member; not while a dialog is open.
    pub fn party_click(&mut self, id: i32) {
        if self.dialog.is_none() && self.state == State::WorldLoaded {
            self.outgoing.text(&crate::party_ui::Party::profile(id));
        }
    }
}

#[cfg(test)]
#[path = "dungeon_session_tests.rs"]
mod tests;
