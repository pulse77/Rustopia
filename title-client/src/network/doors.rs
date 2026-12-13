// SPDX-License-Identifier: MIT
//! Modern activation and server-driven camera. See December pid1240 TX729..RX1302.
use super::*;

#[derive(Default)]
pub(super) struct DoorState {
    pub checkpoint: Option<usize>,
    contact: Option<usize>,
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

fn usable(tile: &crate::world::Tile) -> bool {
    matches!(tile.foreground, 6 | 12 | 410 | 1682 | 4722 | 11136)
        || matches!(tile.extra, Some(crate::world::TileExtra::Door { .. }))
}

impl Session {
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
                if !usable(&world.tiles[i]) {
                    continue;
                }
                let distance = (x as f32 * 32. + 16. - cx).hypot(y as f32 * 32. + 16. - cy);
                if distance < best {
                    nearest = Some([x, y]);
                    best = distance;
                }
            }
        }
        self.activate_tile(nearest.ok_or("Move closer to a door or checkpoint.")?)
    }

    pub fn activate_tile(&mut self, tile: [i32; 2]) -> Result<bool, String> {
        if !self.profile.modern()
            || self.state != State::WorldLoaded
            || self.clock < self.doors.next_use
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
        if !usable(&world.tiles[i]) {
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
        self.doors.next_use = self.clock + Duration::from_millis(200);
        self.interaction_hint.clear();
        Ok(true)
    }

    pub(super) fn checkpoint_contact(&mut self) {
        if !self.profile.modern() {
            return;
        }
        let (Some(world), Some(player)) = (&self.world, self.avatars.local()) else {
            return;
        };
        let tile = std::array::from_fn(|axis| {
            ((player.position[axis] + player.size[axis] * 0.5) / 32.).floor() as i32
        });
        let index = crate::interaction::index(world, tile)
            .ok()
            .filter(|i| world.tiles[*i].foreground == 410);
        if index.is_none() {
            self.doors.contact = None;
        } else if index != self.doors.contact
            && index != self.doors.checkpoint
            && self.activate_tile(tile) == Ok(true)
        {
            self.doors.contact = index;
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
        let world = self.world.as_ref().ok_or("checkpoint without a map")?;
        if i >= world.tiles.len() {
            return Err("checkpoint index outside map".into());
        }
        self.doors.checkpoint = Some(i);
        self.interaction_hint = format!(
            "Checkpoint set at ({}, {}).",
            i % world.width as usize,
            i / world.width as usize
        );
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
