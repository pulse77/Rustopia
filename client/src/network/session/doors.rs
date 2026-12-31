// SPDX-License-Identifier: MIT
//! Modern activation and server-driven camera. See December pid1240 TX729..RX1302.
use super::*;

#[derive(Default)]
pub(super) struct DoorState {
    pub checkpoint: Option<usize>,
    contact: Option<usize>,
    /// 5.63 avatar+0x28c (`m_lastPortal`) for the walk-in tiles of `walk_in_contact`.
    walk_in: Option<usize>,
    pub(super) awaiting_transfer_spawn: bool,
    pending: Option<([i32; 2], Duration)>,
    next_use: Duration,
    /// From using a door until the server lets the player go.
    pub(super) using: crate::avatar_details::DoorUse,
    zoom: Option<Zoom>,
    wide: bool,
}

struct Zoom {
    start: Duration,
    duration: Duration,
    from: f32,
    to: f32,
}

fn checkpoint(tile: &crate::world::Tile, action: u8) -> bool {
    action == 27 || tile.foreground == 410
}

fn usable(tile: &crate::world::Tile, action: u8) -> bool {
    crate::interaction::door_or_portal(action)
        || checkpoint(tile, action)
        || matches!(tile.foreground, 6 | 12 | 1682 | 4722 | 11136)
        || matches!(tile.extra, Some(crate::world::TileExtra::Door { .. }))
}

impl Session {
    fn tile_action(&self, tile: &crate::world::Tile) -> u8 {
        self.items
            .as_ref()
            .and_then(|db| db.records.get(tile.foreground as usize))
            .map_or(0, |i| i.action)
    }

    fn standing_tile(&self) -> Option<([i32; 2], usize)> {
        let p = self.avatars.local()?;
        let tile = std::array::from_fn(|axis| {
            ((p.position[axis] + p.size[axis] * 0.5) / 32.).floor() as i32
        });
        Some((
            tile,
            crate::interaction::index(self.world.as_ref()?, tile).ok()?,
        ))
    }

    pub fn standing_door(&self) -> Option<[i32; 2]> {
        if !self.profile.modern() {
            return None;
        }
        let (pos, i) = self.standing_tile()?;
        let tile = &self.world.as_ref()?.tiles[i];
        let action = self.tile_action(tile);
        (usable(tile, action) && !checkpoint(tile, action) && tile.foreground != 4722)
            .then_some(pos)
    }

    pub fn draw_door_message(&self, c: &mut crate::render::Canvas, res: &crate::render::Resources) {
        self.doors.using.draw(c, res, self.clock);
    }

    pub(super) fn arrived_at(&mut self, pos: [f32; 2]) {
        if self.doors.pending.is_some() {
            self.log.event(format_args!(
                "activation position x={} y={}",
                pos[0], pos[1]
            ));
        }
        self.activation_reply("position");
        // A teleport onto another portal is an arrival, not a new walk-in.
        if let Some((_, i)) = self.standing_tile() {
            if self.tile_action(&self.world.as_ref().unwrap().tiles[i]) == 26 {
                self.doors.contact = Some(i);
            }
            // 5.43 OnSetPos 140b7e130 stores the tile under the new position as m_lastPortal.
            self.doors.walk_in = Some(i);
        }
    }

    pub(super) fn activation_reply(&mut self, kind: &'static str) {
        if let Some((tile, when)) = self.doors.pending.take() {
            self.log.event(format_args!(
                "activation reply={kind} tile={tile:?} elapsed_ms={}",
                self.clock.saturating_sub(when).as_millis()
            ));
            // The original waits for game packet 29 or OnSetFreezeState(0). Any answer ends it
            // here, so that a server that sends neither cannot lock the player.
            if self.doors.using.end(self.clock) {
                if let Some(p) = self.avatars.local_mut() && p.freeze_state == 1 {
                    p.set_freeze_state(0);
                }
                let (zoom, ms) = crate::avatar_details::NORMAL_ZOOM;
                let _ = self.start_zoom(zoom, &Some(Variant::UInt(ms)));
            }
        }
    }

    pub(super) fn activation_notice(&mut self, text: &[u8]) {
        if self.doors.pending.is_none() {
            return;
        }
        let msg = String::from_utf8_lossy(&text[..text.len().min(512)]).to_ascii_lowercase();
        for (key, hint) in [
            ("door is private", "This door is private."),
            (
                "destination door not found",
                "Destination door ID was not found.",
            ),
            (
                "destination world unavailable",
                "Destination world is unavailable.",
            ),
            ("set a destination", "Wrench the door to set a destination."),
            ("door is locked", "This door is locked."),
            ("door leads nowhere", "This door leads nowhere."),
        ] {
            if msg.contains(key) {
                self.activation_reply(hint);
                self.interaction_hint = hint.into();
                return;
            }
        }
        self.log
            .event(format_args!("notice during activation (contents omitted)"));
    }

    pub(super) fn check_activation_timeout(&mut self, now: Duration) {
        if self
            .doors
            .pending
            .is_some_and(|(_, t)| now.saturating_sub(t) >= Duration::from_secs(4))
        {
            self.activation_reply("no position, dialog or transfer after 4s");
            self.interaction_hint = "No door response. Check the destination and access.".into();
        }
    }
    /// E uses the nearest door in the immediate neighborhood. Right-click
    /// addresses a specific tile. Neither input predicts a destination.
    pub fn activate_nearby(&mut self) -> Result<bool, String> {
        if !self.profile.modern() {
            return Ok(false);
        }
        let Some(player) = self.avatars.local() else {
            return Ok(false);
        };
        let Some(world) = self.world.as_ref() else {
            return Ok(false);
        };
        let cx = player.position[0] + player.size[0] / 2.;
        let cy = player.position[1] + player.size[1] / 2.;
        let tx = (cx / 32.).floor() as i32;
        let ty = (cy / 32.).floor() as i32;
        let mut nearest = None;
        let mut best = f32::INFINITY;
        for y in ty - 1..=ty + 1 {
            for x in tx - 1..=tx + 1 {
                let Ok(i) = crate::interaction::index(world, [x, y]) else {
                    continue;
                };
                if !usable(&world.tiles[i], self.tile_action(&world.tiles[i])) {
                    continue;
                }
                let distance = (x as f32 * 32. + 16. - cx).hypot(y as f32 * 32. + 16. - cy);
                if distance < best {
                    nearest = Some([x, y]);
                    best = distance;
                }
            }
        }
        let Some(tile) = nearest else {
            self.log.event(format_args!(
                "activate nearby rejected: no usable tile at [{tx},{ty}]"
            ));
            return Err("Move closer to a door or checkpoint.".into());
        };
        self.activate_tile(tile)
    }

    pub fn activate_tile(&mut self, tile: [i32; 2]) -> Result<bool, String> {
        let result = self.queue_activation(tile);
        if matches!(result, Ok(true)) {
            self.record(self.clock, super::super::diagnostics::GameAction::Activate { tile });
        }
        let fg = self.world.as_ref().and_then(|w| {
            crate::interaction::index(w, tile)
                .ok()
                .map(|i| w.tiles[i].foreground)
        });
        let status = match &result {
            Ok(true) => "queued",
            Ok(false) if self.clock < self.doors.next_use => "cooldown",
            Ok(false) if self.dialog.is_some() => "dialog open",
            Ok(false) => "ineligible tile or player",
            Err(_) => "out of range or invalid",
        };
        self.log.event(format_args!(
            "activate tile={tile:?} foreground={fg:?} status={status}"
        ));
        result
    }

    fn queue_activation(&mut self, tile: [i32; 2]) -> Result<bool, String> {
        if !self.profile.modern()
            || self.state != State::WorldLoaded
        {
            return Ok(false);
        }
        let player = self.avatars.local().ok_or("No local avatar.")?;
        if player.frozen || player.dead {
            return Ok(false);
        }
        let world = self.world.as_ref().ok_or("No world loaded.")?;
        let i = crate::interaction::index(world, tile)?;
        let target = &world.tiles[i];
        let action = self.tile_action(target);
        let is_checkpoint = checkpoint(target, action);
        let busy = self.dialog.is_some() && !crate::access_zoom::uses_door(action, target.foreground);
        if !usable(target, action) || busy {
            return Ok(false);
        }
        // TX1298 activates the checkpoint, RX1302 confirms the spawn index.
        // One request per contact, independent of the portal's use timer.
        if is_checkpoint {
            if self.doors.checkpoint == Some(i) || self.doors.contact == Some(i) {
                return Ok(false);
            }
        } else if self.clock < self.doors.next_use {
            return Ok(false);
        }
        for axis in 0..2 {
            let delta =
                player.position[axis] + player.size[axis] * 0.5 - (tile[axis] as f32 * 32. + 16.);
            if delta.abs() > 48. {
                return Err("Move closer to the door or checkpoint.".into());
            }
        }
        if !crate::avatar_details::may_use_door(target.foreground, player.clothing[5]) {
            return Ok(false);
        }
        let foreground = target.foreground;
        if crate::access_zoom::tutorial_blocks(player.state[1], foreground) {
            let until = self.clock + crate::access_zoom::TUTORIAL_MESSAGE_TIME;
            self.social.notice = Some((crate::access_zoom::TUTORIAL_MESSAGE.into(), until));
            return Ok(false);
        }
        if self.dialog.as_ref().is_some_and(|d| !d.store) {
            // KillGenericDialogMenu(0, 1, 0): closed without an answer.
            self.dialog = None;
            bump(&mut self.dialog_revision);
            self.dialog_state(0);
            let _ = self.queue_sound(b"audio/dialog_close.wav", self.clock);
        }
        // Even when standing between tiles, TX729 and TX777 send zero position.
        self.outgoing
            .push_back(crate::interaction::request(7, 0, [0.; 2], tile));
        if is_checkpoint {
            if self.standing_tile() == Some((tile, i)) {
                self.doors.contact = Some(i);
            }
            self.log.event(format_args!("checkpoint requested index={i} tile={tile:?}"));
        } else {
            if crate::interaction::door_or_portal(action) || foreground == 6 {
                self.doors.pending = Some((tile, self.clock));
                // OnUseDoor (5.63 1405165d0).
                let (zoom, ms) = crate::avatar_details::DOOR_ZOOM;
                self.start_zoom(zoom, &Some(Variant::UInt(ms)))?;
                self.doors.using.start(self.clock, foreground != 6 && action != 26);
                if let Some(p) = self.avatars.local_mut() {
                    p.set_freeze_state(1);
                }
            }
            self.doors.next_use = self.clock + Duration::from_millis(200);
        }
        self.interaction_hint.clear();
        Ok(true)
    }

    pub(super) fn activation_contact(&mut self) {
        if !self.profile.modern() {
            return;
        }
        let Some((tile, i)) = self.standing_tile() else {
            return;
        };
        self.walk_in_contact(i);
        self.walking_boots(i);
        let target = &self.world.as_ref().unwrap().tiles[i];
        let action = self.tile_action(target);
        let is_checkpoint = checkpoint(target, action);
        if action == 26 && self.avatars.local().is_some_and(|p| !p.controls.contact.portals) {
            // Counts as touched, so that turning the switch off in a portal does not use it.
            self.doors.contact = Some(i);
            return;
        }
        if !is_checkpoint && action != 26 {
            self.doors.contact = None;
        } else if self.doors.contact != Some(i)
            && (!is_checkpoint || self.doors.checkpoint != Some(i))
            && (is_checkpoint || self.clock >= self.doors.next_use)
            && (self.dialog.is_none() || !is_checkpoint)
            && self.avatars.local().is_some_and(|p| !p.dead && !p.frozen)
            && self.activate_tile(tile) == Ok(true)
        {
            self.doors.contact = Some(i);
        }
    }

    /// The walk-in tiles of 5.63 NetAvatar::ProcessTileWeAreDirectlyOver 1405183b0
    /// (5.43 140b845b0, same item IDs). Each sends RequestTileActivate (packet 7) for the
    /// tile under the collision-rect centre. `walk_in` is the native last-portal index:
    /// the single-use tiles skip a repeat until the avatar stands on another kind of tile.
    /// 2994 and 8776..=8792 are absent from the native reset exclusions, so they ask on
    /// every update. Doors and checkpoints have their own paths.
    fn walk_in_contact(&mut self, i: usize) {
        let clock = self.clock;
        let Some(player) = self.avatars.local() else {
            return;
        };
        if player.dead {
            return;
        }
        // IsModOrSuperModAndGhost: OnDataConfig mod flags and state bit 0.
        let ghost = player.state[0] & 1 != 0 && (player.extra.is_mod || player.extra.is_super_mod);
        let race = player.race_start.is_some();
        let team = player.extra.battle.team;
        let velocity = player.velocity;
        let world = self.world.as_ref().unwrap();
        let target = &world.tiles[i];
        let tile = [(i % world.width as usize) as i32, (i / world.width as usize) as i32];
        let fg = target.foreground;
        let valhowla = self.tile_action(target) == 94;
        let fresh = self.doors.walk_in != Some(i);
        let quiet = target.effect_timer <= clock;
        let whole = target.damage.amount == 0;
        const ONCE: [u16; 13] = [1508, 1792, 2994, 8776, 8778, 8780, 8782, 8784, 8786, 8788, 8790, 8792, 3212];
        let tile_team = crate::battle::tile_team(target);
        // Battle flags and egg nests of another team, and the goals of the player's own.
        let (activate, remember) = if team < 5 && fresh && matches!(fg, 1622 | 5992) {
            let other = tile_team.is_some_and(|t| t != team);
            (other, other)
        } else if team < 5 && fresh && matches!(fg, 1658 | 5998) {
            (tile_team == Some(team), tile_team == Some(team))
        } else if fresh && matches!(fg, 4704 | 4708 | 4722 | 4740 | 4742) {
            // Brazier with the torch, pedestal with the idol, start, end and robber.
            let adventure = &world.adventure;
            let used = match fg {
                4704 => adventure.has_item(world, 1702) && !adventure.brazier,
                4708 => adventure.has_item(world, 1698) && !adventure.idol,
                4740 => adventure.begun,
                _ => true,
            };
            (used, used)
        } else if fg == 3808 || ONCE.contains(&fg) {
            (fresh, fresh)
        } else if !ghost && matches!(fg, 428 | 430) && fresh {
            // 5.43 OnUseRaceFlag 140b82b30: start flag only before a race, end flag only during one.
            ((fg == 428) != race, true)
        } else if !ghost && valhowla && fresh && target.flags & 0x40 == 0 {
            (true, true)
        } else if !ghost && fg == 3270 && quiet && whole && velocity[1] > 400. * 3. * 0.25 {
            // C_MAX_FALLING_SPEED 400; the bounce sets C_INTIAL_JUMP_BOOST (-450) * 0.5.
            if let Some(player) = self.avatars.local_mut() {
                player.velocity[1] = -225.;
            }
            (true, false)
        } else if !ghost && fg == 3496 && quiet && whole && fresh && velocity != [0.; 2] {
            (true, true)
        } else {
            if fg == 5244 && target.flags & 0x40 != 0 && quiet {
                let _ = self.queue_sound(b"audio/plastic_ghost.wav", clock);
                self.world.as_mut().unwrap().tiles[i].effect_timer = clock + Duration::from_millis(4000);
            }
            (false, false)
        };
        if activate {
            self.outgoing.push_back(crate::interaction::request(7, 0, [0.; 2], tile));
            self.log.event(format_args!("walk-in activate tile={tile:?} foreground={fg}"));
        }
        if remember {
            self.doors.walk_in = Some(i);
        }
        // The reset at the end of the native function, minus 2994 and 8776..=8792.
        if !(matches!(fg, 1508 | 1792 | 3212 | 3496 | 3808 | 428 | 430 | 1622 | 1624 | 1658 | 5992 | 5998 | 4704 | 4708 | 4722 | 4740 | 4742) || valhowla) {
            self.doors.walk_in = None;
        }
    }

    /// Shoe branches of 5.63 NetAvatar::ProcessTileWeAreDirectlyOver 1405183b0
    /// (5.43 140b845b0). While CanPunchOrBuildNow, moving sideways on solid ground:
    /// planting shoes 5022/5212 plant the active seed on an empty tile above a solid one,
    /// and splice it into an unripe tree of another seed; harvesting shoes 898, 10504,
    /// 1830, 1966 and 9650 punch (item 18) a ripe tree. Each sends RequestTileChange and
    /// sets the 0.2 s punch reload. Harvesting needs no movement. Planter items (with the
    /// native CurrentPlanter) are not modelled, and only tree extras count as growing.
    fn walking_boots(&mut self, i: usize) {
        let clock = self.clock;
        let Some(player) = self.avatars.local() else {
            return;
        };
        let feet = player.clothing[3];
        if player.dead || player.frozen || clock < self.next_edit {
            return;
        }
        let walking = player.velocity[0] != 0. && player.grounded && player.velocity[1] >= 0.;
        let user = player.user_id;
        let (Some(world), Some(db)) = (self.world.as_ref(), self.items.as_ref()) else {
            return;
        };
        let width = world.width as usize;
        let tile = [(i % width) as i32, (i / width) as i32];
        let target = &world.tiles[i];
        let active = self.active_item();
        let seed = db.records.get(active as usize).is_some_and(|item| item.action == 19);
        let growth = |fg: u16| match &target.extra {
            Some(crate::world::TileExtra::Tree(tree)) => db
                .records
                .get(fg as usize)
                .map(|item| item.grow_time as i64 - tree.elapsed as i64),
            _ => None,
        };
        let id = match feet {
            5022 | 5212 if walking && target.foreground == 0 && seed => {
                let below = i + width;
                let solid = world.tiles.get(below).is_some_and(|under| {
                    db.records.get(under.foreground as usize).is_some_and(|item| {
                        world.solid_for(below, item.collision_type, user).unwrap_or(false)
                    })
                });
                if !solid {
                    return;
                }
                active
            }
            // Splice: a different seed into a tree that is still growing (flag 4 clear).
            5022 | 5212
                if walking
                    && seed
                    && target.flags & 4 == 0
                    && target.foreground != active
                    && growth(target.foreground).is_some_and(|left| left > 0) =>
            {
                active
            }
            898 | 10504 | 1830 | 1966 | 9650
                if growth(target.foreground).is_some_and(|left| left < 0) =>
            {
                18
            }
            _ => return,
        };
        let player = self.avatars.local().unwrap();
        self.outgoing.push_back(outgoing::tile_request(player, id, tile));
        self.next_edit = clock + Duration::from_millis(200);
        self.log.event(format_args!("walking shoes {feet} tile={tile:?} item={id}"));
    }

    pub(super) fn receive_checkpoint(
        &mut self,
        target: i32,
        value: &Option<Variant>,
    ) -> Result<(), String> {
        if self.state != State::WorldLoaded {
            return Ok(());
        }
        let i = match value {
            Some(Variant::UInt(v)) => *v as usize,
            Some(Variant::Int(v)) if *v >= 0 => *v as usize,
            _ if Some(target) != self.avatars.local_id => return Ok(()),
            _ => return Err("SetRespawnPos requires a tile index".into()),
        };
        // Others only remember it, for the effect of their respawn.
        if let Some(player) = self.avatars.actors.get_mut(&target) {
            player.extra.respawn_index = Some(i);
        }
        if Some(target) != self.avatars.local_id {
            return Ok(());
        }
        if self.doors.checkpoint == Some(i) {
            return Ok(());
        }
        let world = self.world.as_mut().ok_or("checkpoint without a map")?;
        if i >= world.tiles.len() {
            return Err("checkpoint index outside map".into());
        }
        // Android NetAvatar::SetRespawnPos 00a8996c. Only mutate checkpoint
        // tiles. A former checkpoint may already have been replaced by a switch.
        let catalog = self.items.as_ref();
        let metadata = |tile: &crate::world::Tile| {
            catalog.and_then(|db| db.records.get(tile.foreground as usize))
        };
        let is_checkpoint = |tile: &crate::world::Tile| {
            checkpoint(tile, metadata(tile).map_or(0, |item| item.action))
        };
        if let Some(previous) = self.doors.checkpoint.and_then(|old| world.tiles.get_mut(old))
            && is_checkpoint(previous)
        {
            previous.flags &= !0x40;
        }
        let tile = &mut world.tiles[i];
        let mut sound = None;
        if is_checkpoint(tile) {
            tile.flags |= 0x40;
            sound = metadata(tile).map(|item| item.extra_file.clone());
        }
        self.doors.checkpoint = Some(i);
        self.log.event(format_args!("checkpoint confirmed index={i}"));
        self.interaction_hint = format!(
            "Checkpoint set at ({}, {}).",
            i % world.width as usize,
            i / world.width as usize
        );
        if let Some(file) = sound.filter(|file| !file.is_empty()) {
            // Optional media must not invalidate a confirmed respawn.
            let _ = self.queue_sound(&file, self.clock);
        }
        bump(&mut self.scene_revision);
        Ok(())
    }

    pub fn camera_viewport(&mut self, width: f32, manual_zoom: bool) {
        self.doors.wide = width > 1600.;
        if manual_zoom {
            self.doors.zoom = None
        }
    }

    /// What the zoom 10000 stands for on this screen.
    pub(super) fn best_zoom(&self) -> f32 {
        if self.doors.wide { 4. } else { 2. }
    }

    pub(super) fn start_zoom(
        &mut self,
        scale: f32,
        duration: &Option<Variant>,
    ) -> Result<(), String> {
        if !scale.is_finite() || scale <= 0. {
            return Err("invalid zoom scale".into());
        }
        let ms = match duration {
            Some(Variant::UInt(v)) => *v,
            Some(Variant::Int(v)) if *v >= 0 => *v as u32,
            _ => 0,
        }
        .min(60_000);
        // 5.43 GameLogicComponent::OnZoomCamera 140bc6090: 10000 asks for the best zoom for the
        // screen (here 2, or 4 on wide screens), or the remembered one.
        let best = self.best_zoom();
        let to = self.zoom_memory.target(scale, best);
        // The current scale is raised to at least half the best zoom before the ease starts.
        self.avatars.zoom = self.avatars.zoom.max(best * 0.5);
        if ms == 0 {
            self.doors.zoom = None;
            self.avatars.zoom = to;
        } else {
            self.doors.zoom = Some(Zoom {
                start: self.clock,
                duration: Duration::from_millis(ms as u64),
                from: self.avatars.zoom,
                to,
            });
        }
        Ok(())
    }

    pub(super) fn advance_zoom(&mut self) {
        let Some(z) = &self.doors.zoom else { return };
        let elapsed = self.clock.saturating_sub(z.start);
        if elapsed >= z.duration {
            self.avatars.zoom = z.to;
            self.doors.zoom = None;
        } else {
            // ScaleEntity(..., INTERPOLATE_SMOOTHSTEP): Variant::Interpolate (5.43 14129af20)
            // uses t' = (3 - 2t) t t.
            let t = elapsed.as_secs_f32() / z.duration.as_secs_f32();
            self.avatars.zoom = z.from + (z.to - z.from) * (3. - 2. * t) * t * t;
        }
    }
}
