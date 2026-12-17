// SPDX-License-Identifier: MIT
//! Modern activation and server-driven camera. See December pid1240 TX729..RX1302.
use super::*;

#[derive(Default)]
pub(super) struct DoorState {
    pub checkpoint: Option<usize>,
    contact: Option<usize>,
    pub(super) awaiting_transfer_spawn: bool,
    pending: Option<([i32; 2], Duration)>,
    next_use: Duration,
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
    pub(super) fn awaiting_activation_map(&self, now: Duration) -> bool {
        self.profile.modern()
            && self.state == State::WorldLoaded
            && self.doors.pending.is_some_and(|(_, sent)| {
                now.saturating_sub(sent) < Duration::from_secs(4)
            })
    }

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

    pub(super) fn arrived_at(&mut self, pos: [f32; 2]) {
        if self.doors.pending.is_some() {
            self.log.event(format_args!(
                "activation position x={} y={}",
                pos[0], pos[1]
            ));
        }
        self.activation_reply("position");
        // A teleport onto another portal is an arrival, not a new walk-in.
        if let Some((_, i)) = self.standing_tile()
            && self.tile_action(&self.world.as_ref().unwrap().tiles[i]) == 26
        {
            self.doors.contact = Some(i);
        }
    }

    pub(super) fn activation_reply(&mut self, kind: &'static str) {
        if let Some((tile, when)) = self.doors.pending.take() {
            self.log.event(format_args!(
                "activation reply={kind} tile={tile:?} elapsed_ms={}",
                self.clock.saturating_sub(when).as_millis()
            ));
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
            || self.dialog.is_some()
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
        if !usable(target, action) {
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
        // Even when standing between tiles, TX729 and TX777 send zero position.
        self.outgoing
            .push_back(crate::interaction::request(7, 0, [0.; 2], tile));
        if is_checkpoint {
            if self.standing_tile() == Some((tile, i)) {
                self.doors.contact = Some(i);
            }
            self.log.event(format_args!("checkpoint requested index={i} tile={tile:?}"));
        } else {
            if crate::interaction::door_or_portal(action) || target.foreground == 6 {
                self.doors.pending = Some((tile, self.clock));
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
        let target = &self.world.as_ref().unwrap().tiles[i];
        let action = self.tile_action(target);
        let is_checkpoint = checkpoint(target, action);
        if !is_checkpoint && action != 26 {
            self.doors.contact = None;
        } else if self.doors.contact != Some(i)
            && (!is_checkpoint || self.doors.checkpoint != Some(i))
            && (is_checkpoint || self.clock >= self.doors.next_use)
            && self.dialog.is_none()
            && self.avatars.local().is_some_and(|p| !p.dead && !p.frozen)
            && self.activate_tile(tile) == Ok(true)
        {
            self.doors.contact = Some(i);
        }
    }

    pub(super) fn receive_checkpoint(
        &mut self,
        target: i32,
        value: &Option<Variant>,
    ) -> Result<(), String> {
        if self.state != State::WorldLoaded || Some(target) != self.avatars.local_id {
            return Ok(());
        }
        let i = match value {
            Some(Variant::UInt(v)) => *v as usize,
            Some(Variant::Int(v)) if *v >= 0 => *v as usize,
            _ => return Err("SetRespawnPos requires a tile index".into()),
        };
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
        self.scene_revision = self.scene_revision.wrapping_add(1);
        Ok(())
    }

    pub fn camera_viewport(&mut self, width: f32, manual_zoom: bool) {
        self.doors.wide = width > 1600.;
        if manual_zoom {
            self.doors.zoom = None
        }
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
        let to = if scale == 10000. {
            if self.doors.wide { 4. } else { 2. }
        } else {
            scale.clamp(0.01, 64.)
        };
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
            // Capture specifies duration only. Linear interpolation is provisional.
            self.avatars.zoom =
                z.from + (z.to - z.from) * elapsed.as_secs_f32() / z.duration.as_secs_f32();
        }
    }
}
