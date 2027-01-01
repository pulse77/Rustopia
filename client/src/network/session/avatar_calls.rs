//! The calls about one avatar: entering and leaving, name, clothes, and what happens to it.
use super::calls::{variant_flag, variant_u32};
use super::*;

/// How long a paintball colours the skin.
const PAINT_MS: u64 = 60_000;

impl Session {
    /// OnSpawn.
    pub(super) fn avatar_entered(&mut self, slots: &Slots) -> Result<(), String> {
        let Some(Variant::String(data)) = &slots[1] else {
            return Err("OnSpawn needs a string".into());
        };
        let modern = self.profile.modern();
        let previous_local = self.avatars.local_id;
        // All 38 remote spawns in pid1240 omit type. Only local has a marker.
        let remote;
        let data = if modern && wire::field(data, b"type").is_none() {
            remote = [data.as_slice(), b"\ntype|remote\n"].concat();
            &remote
        } else {
            data
        };
        let id = self.avatars.spawn(data)?;
        let title = wire::field(data, b"titleIcon").unwrap_or_default();
        self.avatars.titles.set(id, title, self.proto(), self.items.as_deref());
        // Replacement spawns must not inherit callbacks queued for an old actor.
        let replaced = previous_local.filter(|_| previous_local != self.avatars.local_id);
        self.pending.retain(|(_, target, _)| *target != id && Some(*target) != replaced);
        self.spawn_position = self.avatars.local().map(|p| p.position);
        if self.avatars.local_id != Some(id) {
            return Ok(());
        }
        self.touch.local_spawn(data);
        if modern {
            // Landing on a portal must not immediately send us back.
            if std::mem::take(&mut self.doors.awaiting_transfer_spawn)
                && let Some(at) = self.spawn_position
            {
                self.arrived_at(at);
            }
            if let Some(color) = self.options.skin_color.take() {
                self.set_skin(color)?;
            }
        }
        Ok(())
    }

    /// OnRemove.
    pub(super) fn avatar_left(&mut self, slots: &Slots) -> Result<(), String> {
        let Some(Variant::String(data)) = &slots[1] else {
            return Err("OnRemove needs a string".into());
        };
        let id = wire::field(data, b"netID").ok_or("remove missing netID")?;
        let id = std::str::from_utf8(id).ok().and_then(|id| id.parse().ok()).ok_or("invalid remove ID")?;
        self.avatars.remove(id);
        self.social.details.remove(&id);
        self.talk_bubbles.retain(|b| b.actor != id);
        self.parameter_blocks.remove(&id);
        self.pending.retain(|(_, target, _)| *target != id);
        self.spawn_position = self.avatars.local().map(|p| p.position);
        Ok(())
    }

    /// Calls for one avatar that nothing before has handled.
    pub(super) fn avatar_call(&mut self, net_id: i32, name: &[u8], slots: &Slots) -> Result<(), String> {
        let Some(player) = self.avatars.actors.get_mut(&net_id) else { return Ok(()) };
        match name {
            // 5.63 NetAvatar::OnDataConfig 14050d630: variant 0 = mod, 1 = supermod.
            b"OnDataConfig" => {
                player.extra.is_mod = variant_u32(&slots[1]) != 0;
                player.extra.is_super_mod = variant_u32(&slots[2]) != 0;
                if player.local {
                    self.touch.supermod = player.extra.is_super_mod;
                }
            }
            b"OnNameChanged" => return self.name_changed(net_id, slots),
            // Windows 140251398 writes avatar+0x220.
            b"OnInvis" => player.invisible = variant_flag(&slots[1]).ok_or("OnInvis needs an integer")?,
            b"OnSetPos" => return self.avatar_placed(net_id, slots),
            b"OnSetFreezeState" => {
                // 5.43 OnSetFreezeState 140b7e010 stores any value; only 0 and 2 act.
                let value = match slots[1] {
                    Some(Variant::Int(v)) => u8::try_from(v).ok(),
                    Some(Variant::UInt(v)) => u8::try_from(v).ok(),
                    _ => None,
                };
                let value = value.ok_or("invalid freeze state")?;
                player.set_freeze_state(value);
                if player.local && value == 0 {
                    self.doors.using.end(self.clock);
                }
            }
            b"OnKilled" => {
                if player.local
                    && let Some(world) = &mut self.world
                {
                    world.adventure.died();
                    self.server.item_arrow.stop();
                }
                player.killed()
            }
            // 5.43 OnRaceStart 140b7d290 stores the app time, OnRaceEnd 140b7d280 zero.
            b"OnRaceStart" => player.race_start = Some(self.avatars.visual_time),
            b"OnRaceEnd" => player.race_start = None,
            // 5.43 OnSuperSupportState 140b7ea60: state bit 0x1000000.
            b"OnSuperSupportState" => {
                if variant_u32(&slots[1]) != 0 {
                    player.state[0] |= 0x1000000;
                } else {
                    player.state[0] &= !0x1000000;
                }
            }
            b"OnSetItemTransform" => player.extra.item_transform = variant_u32(&slots[1]) as u16,
            b"OnClearItemTransforms" => player.extra.item_transform = 0,
            b"OnWepSfx" => {
                for (sound, slot) in player.extra.weapon_sfx.iter_mut().zip(&slots[1..]) {
                    *sound = match slot {
                        Some(Variant::String(s)) => String::from_utf8_lossy(s).into_owned(),
                        _ => String::new(),
                    };
                }
            }
            b"OnChangeDeathAnim" => player.extra.death_anim = variant_u32(&slots[1]),
            b"OnChangeRespawnAnim" => player.extra.respawn_anim = variant_u32(&slots[1]),
            // 5.43 UpdateOwnedDeathAnim 140b91640 / UpdateOwnedRespawnAnim 140b91800:
            // keep the owned mask; a chosen animation whose bit (id - 1, as a byte, & 31)
            // is not owned falls back to none (0).
            b"UpdateOwnedDeathAnim" | b"UpdateOwnedRespawnAnim" => {
                let mask = variant_u32(&slots[1]) as i32;
                let respawn = name == b"UpdateOwnedRespawnAnim";
                player.extra.owned_anims[respawn as usize] = mask;
                let anim = if respawn { &mut player.extra.respawn_anim } else { &mut player.extra.death_anim };
                let bit = (*anim as u8).wrapping_sub(1) as u32 & 31;
                if (mask >> bit) & 1 == 0 {
                    *anim = 0;
                }
            }
            b"OnDisguiseChanged" => {
                player.extra.disguise = variant_u32(&slots[1]);
                bump(&mut self.scene_revision);
            }
            b"OnSetSpikeCheck" => player.extra.spike_check = variant_u32(&slots[1]) as i32,
            b"OnChallengeFlags" => {
                player.extra.challenge_flags = [variant_u32(&slots[1]) as i32, variant_u32(&slots[2]) as i32];
            }
            b"OnCountdownStart" => {
                let score = match slots[2] {
                    Some(Variant::Float(v)) => v as i32,
                    _ => variant_u32(&slots[2]) as i32,
                };
                player.extra.countdown = (variant_u32(&slots[1]) as f32, score);
            }
            b"OnCountdownEnd" => {
                player.extra.countdown.0 = 0.;
                player.extra.challenge_flags = [0; 2];
            }
            b"OnChangePureBeingMode" => player.extra.pure_being = variant_u32(&slots[1]) as u8,
            b"OnHitVFX" => {
                let by = variant_u32(&slots[1]) as i32;
                let item = self.items.as_ref().and_then(|db| db.records.get(usize::try_from(by).ok()?));
                let other = item.map_or(0, |item| item.modern_fields().other_player_hit_particle);
                player.extra.hit_effect_item = by;
                player.extra.hit_mark = crate::hit_marks::HitMark::new(by, other);
            }
            b"OnPaintTile" => self.tile_painted(net_id, variant_u32(&slots[3]), None),
            b"OnTileBePaintballed" => {
                self.tile_painted(net_id, variant_u32(&slots[2]), Some(variant_u32(&slots[1])));
            }
            b"OnSetClothing" => return self.clothes_changed(net_id, slots),
            _ => {}
        }
        Ok(())
    }

    fn name_changed(&mut self, net_id: i32, slots: &Slots) -> Result<(), String> {
        let Some(Variant::String(name)) = &slots[1] else {
            return Err("OnNameChanged needs a string".into());
        };
        let proto = self.proto();
        let Some(player) = self.avatars.actors.get_mut(&net_id) else { return Ok(()) };
        // Windows 14024c878 -> 1401b59a8 copies the avatar name.
        player.name = String::from_utf8_lossy(name).into_owned();
        // 5.43 OnNameChanged 140b7ba40: the legend suffix shows "lg"; losing it
        // turns a shown "lg" back to "us" (both through SetCountry).
        if player.name.len() >= 14 && player.name.ends_with(" of Legend``") {
            player.set_country(b"lg");
        } else if player.country.as_deref() == Some("lg") {
            player.set_country(b"us");
        }
        let title = if let Some(Variant::String(text)) = &slots[2] { text.as_slice() } else { &[] };
        self.avatars.titles.set(net_id, title, proto, self.items.as_deref());
        Ok(())
    }

    fn avatar_placed(&mut self, net_id: i32, slots: &Slots) -> Result<(), String> {
        let Some(Variant::Vec2(to)) = slots[1] else {
            return Err("OnSetPos needs vec2".into());
        };
        let Some(player) = self.avatars.actors.get_mut(&net_id) else { return Ok(()) };
        if self.profile.modern() && player.dead && player.freeze_state == 2 {
            player.set_freeze_state(0);
        }
        let from = player.position;
        player.correct_for_profile(to, self.profile)?;
        if player.local {
            let tile = |at: [f32; 2]| crate::avatar::feet_tile(at, player.size);
            let (left, reached) = (tile(from), tile(to));
            self.log.event(format_args!("server moved us from={from:?} tile={left:?} to={to:?} tile={reached:?}"));
            if self.corrections.len() >= 256 {
                self.corrections.pop_front();
            }
            self.corrections.push_back(diagnostics::Correction { at: self.clock, from, to });
            self.arrived_at(to);
        }
        Ok(())
    }

    fn clothes_changed(&mut self, net_id: i32, slots: &Slots) -> Result<(), String> {
        let clothing = read_clothing(slots)?;
        let modern = self.profile.modern();
        let Some(player) = self.avatars.actors.get_mut(&net_id) else { return Ok(()) };
        match slots[4] {
            Some(Variant::UInt(color)) => player.skin = color,
            Some(Variant::Int(color)) if modern => player.skin = color as u32,
            _ => {}
        }
        // The tenth item, an aura, comes in a vector of its own.
        let mut other = 0;
        if let Some(Variant::Vec3(v)) = slots[5] {
            if crate::avatar_details::clothes_sound(v) {
                player.sound(crate::avatar_details::CLOTHES_SOUND);
            }
            if (0. ..=f32::from(u16::MAX)).contains(&v[0]) {
                other = v[0] as u16;
            }
        }
        if player.custom.other != other {
            player.custom.other = other;
            bump(&mut self.scene_revision);
        }
        player.clothing_received = true;
        if modern
            && player.local
            && let Some(items) = &self.items
        {
            self.inventory.sync_clothing(&clothing, items);
        }
        if player.clothing != clothing {
            player.clothing = clothing;
            player.styles.clothing_changed();
            player.dressed();
            bump(&mut self.scene_revision);
        }
        Ok(())
    }

    /// OnPaintTile, and with a paintball's item OnTileBePaintballed. The paint animation of items
    /// with a render file is not drawn; the sound gate is native.
    fn tile_painted(&mut self, net_id: i32, index: u32, ball: Option<u32>) {
        let index = index as usize;
        let Some(player) = self.avatars.actors.get_mut(&net_id) else { return };
        let Some(world) = self.world.as_ref().filter(|world| index < world.tiles.len()) else { return };
        let now = player.pose.clock;
        if player.can_play_audio_again(now) {
            player.sound("audio/thwoop.wav");
        }
        let width = world.width as usize;
        if let Some(item) = ball {
            crate::weapon_feedback::paint_punch(player, index, width);
            let tile = [index % width, index / width].map(|v| v as f32 * 32. + 16.);
            player.v2.emit(crate::clothing::hand_emitters::paintball(player.center_point(), tile, item));
        }
    }

    /// 5.43 NetAvatar::OnAvatarBePaintBalled 140b78e90 (5.63 14050c4c0): the shooter
    /// (slot 2) must exist. The skin takes GetPaintballColor(item) for 60 s, the thwoop
    /// shares the avatar audio gate, and a Paintball Marker shooter (punch type 115)
    /// swings at the target (PaintBallMarkerFakePunch 140a4f520).
    pub(super) fn paintballed(&mut self, net_id: i32, slots: &Slots) {
        let (item, shooter) = (variant_u32(&slots[1]), variant_u32(&slots[2]) as i32);
        let actors = &mut self.avatars.actors;
        if !actors.contains_key(&shooter) {
            return;
        }
        let Some(player) = actors.get_mut(&net_id) else { return };
        let now = player.pose.clock;
        player.extra.painted_color = crate::avatar::paintball_color(item);
        player.extra.paint_removal = now + PAINT_MS;
        if player.can_play_audio_again(now) {
            player.sound("audio/thwoop.wav");
        }
        let target = player.center_point();
        let Some(shooter) = actors.get_mut(&shooter) else { return };
        if shooter.extra.punch_type == 115 {
            shooter.pose.interact(target, false);
        }
        let ball = crate::clothing::hand_emitters::paintball(shooter.center_point(), target, item);
        self.avatars.v2.add(ball);
    }

    /// 5.43 NetAvatar::CheckBombDetonation 140b71850 (5.63 1405047d0), bound to the
    /// "BombDetonated" callback name (the binding itself is not in the analysed code; the
    /// name sits with the NetAvatar callbacks and nothing else calls the handler). Only
    /// the local avatar reacts: within one tile of the bomb (x, y in slots 1-2, as ints)
    /// OnTouchedDeadly runs for the tile underfoot, and explode.wav plays at an in-world
    /// bomb tile.
    pub(super) fn bomb_detonated(&mut self, net_id: i32, slots: &Slots) {
        let bomb = [variant_u32(&slots[1]) as i32, variant_u32(&slots[2]) as i32];
        let Some(player) = self.avatars.actors.get_mut(&net_id).filter(|p| p.local) else { return };
        let Some(world) = &self.world else { return };
        if let Some(index) = crate::hazards::center_tile(world, player.position, player.size) {
            let width = world.width as usize;
            let tile = [(index % width) as i32, (index / width) as i32];
            if (0..2).all(|axis| (bomb[axis] - tile[axis]).abs() < 2) {
                player.touched_deadly(tile);
            }
        }
        if interaction::index(world, bomb).is_ok() {
            self.play_at("audio/explode.wav", tile_center(bomb));
        }
    }
}

/// The nine worn items of OnSetClothing, three to a vector.
fn read_clothing(slots: &Slots) -> Result<[u16; 9], String> {
    let mut clothing = [0; 9];
    for (worn, slot) in clothing.chunks_exact_mut(3).zip(&slots[1..]) {
        let Some(Variant::Vec3(ids)) = slot else {
            return Err("clothing needs three vec3 slots".into());
        };
        for (worn, id) in worn.iter_mut().zip(ids) {
            if !id.is_finite() || id.fract() != 0. || *id < 0. || *id > u16::MAX as f32 {
                return Err("invalid clothing ID".into());
            }
            *worn = *id as u16;
        }
    }
    Ok(clothing)
}
