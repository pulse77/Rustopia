//! What the world shows and plays beside its tiles: particles, flying items, hits and sounds.
use super::calls::variant_u32;
use super::*;
use crate::{
    avatar::{Player, Players},
    clothing::{self, render::Wardrobe},
    emotes,
    interaction_effects::InteractionEffects,
    items::ItemInfo,
    particle_v2, particles,
    pets::Puff,
    sound::PositionedSound,
    tile_hit_effects as tile_hits,
    weapon_feedback::{self, Struck},
    world::World,
};
use std::borrow::Cow;

impl Session {
    pub fn take_tile_sounds(&mut self) -> Vec<crate::hazards::TileSound> {
        self.tile_sounds.drain(..).collect()
    }

    pub fn take_positioned_sounds(&mut self) -> Vec<PositionedSound> {
        self.positioned_sounds.drain(..).collect()
    }

    pub(super) fn play_at(&mut self, file: impl Into<Cow<'static, str>>, at: [f32; 2]) {
        queue_at(&mut self.positioned_sounds, file, at);
    }

    /// OnParticleEffect. Windows1401af6a4. Type1 uses slot4 as scale and chooses its own
    /// random rotation; composite36 also chooses its own directions.
    pub(super) fn particle_effect(&mut self, slots: &Slots) -> Result<(), String> {
        let effect = match slots[1] {
            Some(Variant::Int(id)) => id,
            Some(Variant::UInt(id)) => id as i32,
            _ => return Err("particle effect needs an integer selector".into()),
        };
        let Some(Variant::Vec2(at)) = slots[2] else {
            return Err("particle effect needs a vec2 position".into());
        };
        let float = |slot: &Option<Variant>| match slot {
            Some(Variant::Float(value)) => Ok(*value),
            None => Ok(0.),
            _ => Err("particle effect scale needs a float"),
        };
        let (angle, scale) = (float(&slots[3])?, float(&slots[4])?);
        // The original ignores types past its last one, as `add` does.
        if effect < 0
            || at.iter().any(|v| !v.is_finite() || v.abs() > 1_000_000.)
            || !angle.is_finite()
            || !scale.is_finite()
            // Type 0xa7/0xa8 carries a packed colour, 0x61 an item ID.
            || effect == 1 && scale.abs() > 1024.
        {
            return Err("invalid particle effect parameters".into());
        }
        if self.state == State::WorldLoaded
            && !self.avatars.effects.emit_native_particle_scaled(effect, at, angle, scale)
        {
            self.interaction_hint = format!("Particle effect {effect} is not implemented yet.");
        }
        Ok(())
    }

    /// OnParticleEffectV2.
    pub(super) fn particle_effect_v2(&mut self, slots: &Slots) {
        let float = |i: usize| if let Some(Variant::Float(v)) = slots[i] { v } else { 0. };
        let kind = variant_u32(&slots[1]) as i32;
        if self.state == State::WorldLoaded
            && kind > 0
            && let Some(Variant::Vec2(at)) = slots[2]
        {
            let emit = particle_v2::Emit::new(kind as u32, at);
            self.avatars.v2.add(particle_v2::Emit { angle: float(3), sound: float(4) != 0., ..emit });
        }
    }

    /// 5.63 game packet 17 (case 140567cde -> 140569a20) carries no variant
    /// list: the client builds an OnParticleEffect call from header fields and
    /// schedules it with the header delay (+0x14). The effect ID is the net-ID
    /// field, or the float at +0x24 once server_data.php sent proto >= 44.
    pub(super) fn receive_particle(&mut self, update: &Update, now: Duration) -> Result<(), String> {
        let effect = if self.options.server_proto >= 44 {
            update.float(0x24)? as i32 // cvttss2si
        } else {
            update.net_id
        };
        let call = [
            Some(Variant::String(b"OnParticleEffect".to_vec())),
            Some(Variant::UInt(effect as u32)),
            Some(Variant::Vec2([update.float(0x18)?, update.float(0x1c)?])),
            Some(Variant::Float(update.float(0x28)?)),
            Some(Variant::Float(update.float(0x20)?)),
        ];
        if update.delay > 0 { self.queue_callback(now, update.delay, -1, 0, call) } else { self.callback_for(-1, call) }
    }

    /// Game packet 19, ScheduleItemEffect (5.63 140569590): an OnItemEffect call after the
    /// delay at +0x14. Mode 7 flies to a named screen element, which this client lacks.
    pub(super) fn receive_item_effect(&mut self, update: &Update, now: Duration) -> Result<(), String> {
        let mode = update.payload[3];
        let (from, to) = if mode == 7 {
            let from = [update.float(0x18)?, update.float(0x1c)?];
            (from, Variant::String(update.extension.to_vec()))
        } else {
            let from = [update.float(0x20)?, update.float(0x24)?];
            let first = if mode == 3 { update.net_id as f32 } else { update.float(0x18)? };
            (from, Variant::Vec2([first, update.float(0x1c)?]))
        };
        let call = [
            Some(Variant::String(b"OnItemEffect".to_vec())),
            Some(Variant::Int(mode.into())),
            Some(Variant::Int(update.int(0x2c)?)),
            Some(Variant::Int(update.int(0x30)?)),
            Some(Variant::Vec2(from)),
            Some(to),
            Some(Variant::Int(update.int(8)?)),
        ];
        self.queue_callback(now, update.delay.max(0), -1, 0, call)
    }

    /// OnItemEffect (5.43 140bbd740, 5.63 14055a930).
    pub(super) fn item_effect(&mut self, slots: &Slots) -> Result<(), String> {
        let int = |i: usize| match slots[i] {
            Some(Variant::Int(v)) => Ok(v),
            Some(Variant::UInt(v)) => Ok(v as i32),
            None => Ok(0),
            _ => Err("item effect needs an integer"),
        };
        let point = |i: usize| match slots[i] {
            Some(Variant::Vec2(v)) if v.iter().all(|v| v.is_finite() && v.abs() < 1_000_000.) => Ok(v),
            None => Ok([0.; 2]),
            _ => Err("item effect needs a position"),
        };
        let (mode, mut item, mut count, from, player) = (int(1)?, int(2)?, int(3)?, point(4)?, int(6)?);
        if mode == 7 {
            if let (Some(Variant::String(name)), Some(view), Ok(id)) = (&slots[5], self.view, u16::try_from(item)) {
                self.avatars.effects.ui.add(id, count, from, name, view);
                bump(&mut self.scene_revision);
            }
            return Ok(());
        }
        let to = point(5)?;
        let (Some(world), Some(items)) = (&mut self.world, &self.items) else { return Ok(()) };
        if mode == 2 {
            // Moves a drop and shows its growth again; the "item" is the drop's ID.
            let Some(object) = world.objects.iter_mut().find(|o| o.uid == item as u32) else { return Ok(()) };
            [object.x, object.y] = to;
            object.picked_at = None;
            object.spawned_at = Some(self.clock);
            (item, count) = (object.item.into(), object.amount.into());
        }
        let Some(info) = usize::try_from(item).ok().and_then(|id| items.records.get(id)) else { return Ok(()) };
        // Loads the item's picture.
        bump(&mut self.scene_revision);
        let center = |id: i32| self.avatars.actors.get(&id).map(|p| p.center_point());
        let id = info.id as u16;
        match mode {
            3 => {
                let target = to[0] as i32;
                if let (Some(from), Some(to)) = (center(player), center(target)) {
                    self.avatars.effects.throw_to_player(id, count, from, target, to);
                }
            }
            5 => {
                if let Some(target) = center(player) {
                    self.avatars.effects.throw_to_player(id, count, to, player, target);
                }
            }
            _ if mode == 6 || mode != 4 && player == -1 => self.avatars.effects.fly_to(info, count, from, to),
            _ => {
                if let Some(from) = center(player) {
                    self.avatars.effects.fly_to(info, count, from, to);
                }
            }
        }
        Ok(())
    }

    /// 5.63 game packet 35 -> HandleSpecialEvent 140550e30 (adventure items).
    pub(super) fn receive_adventure(&mut self, update: &Update) -> Result<(), String> {
        let Some(world) = &mut self.world else { return Ok(()) };
        match interaction::Adventure::special_event(world, update.payload) {
            Ok(show) => self.show_adventure(show),
            Err(error) => self.log.event(format_args!("special event ignored: {error}")),
        }
        Ok(())
    }

    /// The sound, particles and item flight of an adventure event.
    fn show_adventure(&mut self, show: interaction::AdventureShow) {
        bump(&mut self.scene_revision);
        let Some(player) = self.avatars.local() else { return };
        let (id, center) = (player.net_id, player.center());
        if let Some(file) = show.sound {
            self.play_at(file, center);
        }
        let native = &mut self.avatars.effects.native;
        for (kind, mut at, angle, value) in show.particles {
            if kind == 0x12 {
                let dy = native.rand().float(-32., 32.);
                at = [at[0] + native.rand().float(-32., 32.), at[1] + dy];
            }
            native.add(kind, at, particles::Add { angle, value, ..Default::default() });
        }
        if let Some((item, at)) = show.item {
            self.avatars.effects.throw_to_player(item, 1, at, id, center);
        }
    }

    /// Game update 32 for a tile, or the puffs' own movement.
    pub(super) fn steam(&mut self, event: Option<(u8, [i32; 2])>, now: Duration) {
        let (Some(world), Some(items)) = (&mut self.world, &self.items) else { return };
        let Some(info) = &mut world.serialization else { return };
        let mut steam = std::mem::take(&mut info.steam);
        let particles = &mut self.avatars.effects.native;
        let sounds = match event {
            Some((event, at)) => steam.receive(event, at, world, items, particles, now),
            None => steam.update(world, items, particles, now),
        };
        if let Some(info) = &mut world.serialization {
            info.steam = steam;
        }
        for (file, at) in sounds {
            match at {
                Some(at) => self.play_at(file, at),
                None => self.notes.push(crate::world_music::Note { file, loudness: 1. }),
            }
        }
    }

    /// The particles and sound of a block that a player hit or broke.
    pub(super) fn hit_effects(&mut self, net_id: i32, struck: &Struck, broken: bool, now: Duration) {
        let Some(items) = &self.items else { return };
        if !hit_with_clothes(&mut self.avatars, items, net_id, struck, broken, now) {
            return;
        }
        if let Some(player) = self.avatars.actors.get_mut(&net_id) {
            player.clothing_punches.ghosts.strike(struck.at);
        }
        let Some(player) = self.avatars.actors.get(&net_id) else { return };
        let (v2, effects) = (&mut self.avatars.v2, &mut self.avatars.effects);
        let own = clothing::item_hits::shown(player, items, struck, broken, &mut emotes::Rand::default());
        if let (true, Some(kind)) = (broken, own.lasting) {
            v2.end_at(kind, struck.at);
        }
        for (recipe, emit) in own.emits {
            if own.lasting != Some(emit.kind) || !v2.runs_at(emit.kind, emit.at) {
                v2.add_recipe(&recipe, emit);
            }
        }
        for older in own.older {
            effects.show_older(older);
        }
        if own.alone {
            if broken {
                // What an earlier punch left on the tile ends with it all the same.
                effects.stamps.show(v2, &tile_hits::Shown::default(), struck.at, broken);
            }
            return;
        }
        if !broken {
            for emit in clothing::hand_emitters::hit(player, struck.at) {
                v2.add(emit);
            }
            if clothing::hand_emitters::hits_alone(player) {
                return;
            }
        }
        let puncher = tile_hits::By::of(player);
        let rand = &mut effects.stamps.rand;
        let shown = if broken {
            let colour = tile_hits::colour_of(items, struck);
            let sign = self
                .todays_date
                .map_or(0, |[month, day, ..]| tile_hits::zodiac(month.max(0) as u32, day.max(0) as u32));
            tile_hits::destroyed(&puncher, struck, colour, sign, rand)
        } else {
            tile_hits::damaged(&puncher, struck, tile_hits::heals(items, struck), rand)
        };
        effects.stamps.show(v2, &shown, struck.at, broken);
        let (by, from) = (weapon_feedback::Hitter::of(player), player.position);
        if let Some(file) = effects.emit_hit(&by, struck, broken, shown.older) {
            self.play_at(file, from);
        }
    }
}

impl Session {
    /// What the puncher's clothes leave on a damaged tile, for `cracks`.
    pub(super) fn mark_tile(&mut self, index: usize, net_id: i32, at: [i32; 2], items: &ItemDatabase) {
        let Some(tile) = self.world.as_mut().and_then(|w| w.tiles.get_mut(index)) else { return };
        let centre = tile_center(at);
        let sign = self.todays_date.map(|[month, day, ..]| tile_hits::zodiac(month.max(0) as u32, day.max(0) as u32));
        crate::cracks::leave(self.avatars.actors.get(&net_id), &mut tile.damage, centre[0], sign);
        if let Some(player) = self.avatars.actors.get_mut(&net_id) {
            tile.damage.stamp = player.wardrobe.stamp.take().or(tile.damage.stamp);
        }
        if crate::cracks::flashes(tile, items) {
            self.avatars.v2.add(particle_v2::Emit::new(0x611, centre));
        }
    }
}

/// Losing an effect is preferable to unbounded growth while audio is off.
pub(super) fn queue_at(queue: &mut VecDeque<PositionedSound>, file: impl Into<Cow<'static, str>>, at: [f32; 2]) {
    if queue.len() < 64 {
        queue.push_back(PositionedSound { file: file.into(), at });
    }
}

/// Shows a particle a pet, a weapon or a pet battle made.
pub(super) fn show_puff(effects: &mut InteractionEffects, puff: Puff, hit: i32) {
    let Puff { kind, at, angle, value, value2 } = puff;
    match kind {
        1 => _ = effects.emit_native_particle_scaled(1, at, 0., value),
        5 | 6 => effects.emit_emote(kind, at, angle, value),
        _ => _ = effects.native.add(kind, at, particles::Add { angle, value, value2, hit }),
    }
}

/// The block at `tile` as the hit effects need it.
pub(super) fn struck(world: &World, items: &ItemDatabase, tile: [i32; 2]) -> Option<Struck> {
    let block = &world.tiles[interaction::index(world, tile).ok()?];
    let pinata = |item: &ItemInfo| item.action == weapon_feedback::PINATA;
    Some(Struck {
        foreground: block.foreground,
        background: block.background,
        flags: block.flags,
        pinata: items.records.get(block.foreground as usize).is_some_and(pinata),
        at: tile_center(tile),
    })
}

/// Plays what a worn item's file does when its owner damages or destroys this tile.
/// Returns whether the ordinary puff of a known avatar follows.
fn hit_with_clothes(
    avatars: &mut Players,
    items: &ItemDatabase,
    net_id: i32,
    struck: &Struck,
    destroyed: bool,
    now: Duration,
) -> bool {
    let Some(player) = avatars.actors.get_mut(&net_id) else { return false };
    let mut wardrobe = std::mem::take(&mut player.wardrobe);
    let aimed = if struck.foreground != 0 { struck.foreground } else { struck.background };
    let scene = clothing::render::Scene { ms: now.as_millis() as u64, aimed, ..Default::default() };
    let ordinary = wardrobe.hit_tile(player, items, &scene, struck.at, destroyed);
    put_on(player, wardrobe, &mut avatars.effects.native);
    ordinary
}

/// Gives a player their wardrobe back and starts the effects that it asked for.
pub(super) fn put_on(player: &mut Player, mut wardrobe: Wardrobe, particles: &mut particles::Particles) {
    for (kind, at) in wardrobe.take_particles() {
        particles.add(kind, at, Default::default());
    }
    player.v2.append(wardrobe.take_effects());
    player.wardrobe = wardrobe;
}
