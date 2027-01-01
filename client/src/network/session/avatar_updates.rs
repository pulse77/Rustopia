//! The game packets about one avatar: movement, state, and the ping that reports our own.
use super::*;
use crate::{
    avatar::{Movement, swimming},
    interaction::index,
    jammers,
    world::punch_jammer_on,
};
use modern559_ping::{PingAvatar, PingState};

impl Session {
    /// Game packet 0: where an avatar is and what it is doing.
    pub(super) fn receive_movement(&mut self, update: &Update, now: Duration) -> Result<(), String> {
        let Some(player) = self.avatars.actors.get_mut(&update.net_id) else { return Ok(()) };
        let movement = Movement::read(update.payload)?;
        player.receive(movement, now);
        if player.local {
            return Ok(());
        }
        self.mirror_movement(update.net_id, movement, now);
        let Some(player) = self.avatars.actors.get_mut(&update.net_id) else { return Ok(()) };
        // 5.63 SetVisualState 0x140522b17: a remote jump runs OnJump, sound included.
        // Ground contact comes from bit 0x20 (written to +0xe0 just before).
        if movement.flags & 0x80 != 0
            && let (Some(world), Some(items)) = (&self.world, &self.items)
        {
            let wet = swimming::center_tile(world, player).is_some_and(|t| t.flags & crate::tile_visuals::WATER != 0);
            let grounded = std::mem::replace(&mut player.grounded, movement.flags & 0x20 != 0);
            player.jump_sound(items, wet);
            player.grounded = grounded;
            crate::special_deaths::jumped(player, movement.flags);
        }
        if movement.flags & jammers::GOT_PUNCHED != 0 {
            jammers::got_punched(player, self.world.as_ref().is_some_and(punch_jammer_on));
        }
        let at = update.tile()?;
        let on_map = self.world.as_ref().is_some_and(|world| index(world, at).is_ok());
        if movement.flags & 0x600 != 0 && !player.dead && on_map {
            if movement.flags & 0x400 == 0 {
                player.begin_hand(at, false);
            } else if let Ok(id) = u16::try_from(update.int(20)?)
                && let Some(item) = self.items.as_ref().and_then(|db| db.records.get(id as usize))
            {
                player.begin_build_with_action(at, id, item.action, &mut self.avatars.effects);
            }
        }
        self.remote_punch(update)
    }

    /// 5.63 SetVisualState punch branch (0x14051c830, 5.43 140b8d020): a remote punch (0x200)
    /// whose tile overlaps the local avatar's rect calls OnPunched and reports the hit with
    /// packet 0x17 (puncher net id at 8, tile index at 20). Music (18) and neutron beam (69)
    /// punches never hit. The punch-power release path (0x800000) is not modelled.
    fn remote_punch(&mut self, update: &Update) -> Result<(), String> {
        let (Some(world), Some(local_id)) = (&self.world, self.avatars.local_id) else { return Ok(()) };
        if update.int(12)? & 0x200 == 0 || update.net_id == local_id {
            return Ok(());
        }
        let Some(puncher) = self.avatars.actors.get(&update.net_id) else { return Ok(()) };
        if matches!(puncher.extra.punch_type, 18 | 69) {
            return Ok(());
        }
        let (from, power, kind) = (puncher.position, puncher.extra.knockback_power, puncher.extra.punch_type);
        let tile = update.tile()?;
        let Ok(index) = index(world, tile) else { return Ok(()) };
        let jammed = punch_jammer_on(world);
        let Some(local) = self.avatars.actors.get_mut(&local_id) else { return Ok(()) };
        if local.state[0] & 1 != 0
            || local.freeze_state != 0
            || !crate::hazards::overlaps_tile(local.position, local.size, tile)
        {
            return Ok(());
        }
        local.on_punched(from, power, kind, jammed);
        let mut packet = interaction::request(0x17, index as u32, [0.; 2], [0; 2]);
        packet[12..16].copy_from_slice(&update.net_id.to_le_bytes());
        self.outgoing.push_back(packet);
        Ok(())
    }

    /// Game packet 20: how an avatar moves, looks and punches.
    pub(super) fn receive_character_state(&mut self, update: &Update) -> Result<(), String> {
        let mut values = [0.; 5];
        for (value, offset) in values.iter_mut().zip([16, 24, 28, 32, 36]) {
            *value = update.float(offset)?;
            if !value.is_finite() || value.abs() > 1_000_000. {
                return Err("invalid player parameter block".into());
            }
        }
        let id = update.net_id;
        if self.parameter_blocks.len() >= 256 && !self.parameter_blocks.contains_key(&id) {
            return Err("player parameter limit".into());
        }
        if self.avatars.local_id == Some(id) {
            // Header byte 3 is the fist modifier, byte 2 the build modifier.
            let modifier = |byte: u8| f32::from(byte) - 128.;
            self.reach_bonus = [modifier(update.payload[3]), modifier(update.payload[2])];
            // 5.63 SetCharacterState 140521904: header byte 1 is the punch type.
            self.touch.punch_type = update.payload[1];
        }
        if let Some(actor) = self.avatars.actors.get_mut(&id) {
            let [primary, secondary] = [update.int(20)? as u32, update.int(12)? as u32];
            actor.apply_character_state([primary, secondary], values);
            actor.extra.punch_type = update.payload[1];
            actor.extra.build_bonus = f32::from(update.payload[2]) - 128.;
            // 5.63 140521954: hair dye +0x2c, eye colour +0x30, pupil colour +0x08.
            actor.pose.appearance = crate::avatar_animation::Appearance {
                hair_dye: update.int(0x2c)? as u32,
                eyes: update.int(0x30)? as u32,
                pupils: update.int(8)? as u32,
            };
        }
        self.parameter_blocks.insert(id, values);
        Ok(())
    }

    /// 5.63 game packet 18 (140565fe1 -> 140511e40, Android NetAvatar::OnSetIconState): the
    /// int at +0x2c becomes avatar +0x18c.
    pub(super) fn receive_icon_state(&mut self, update: &Update) -> Result<(), String> {
        let state = update.int(0x2c)?;
        if let Some(actor) = self.avatars.actors.get_mut(&update.net_id) {
            actor.icon_state = state;
        }
        Ok(())
    }

    /// 5.63 game packet 29 (140564636; 5.43 ProcessTankUpdatePacket case 0x1d): OnSetPos
    /// to the packet position, the local avatar zooms to the best zoom (10000) over
    /// 1000 ms, OnSetFreezeState 0, then parm1 0 plays door_open.wav and 1 teleport.wav.
    pub(super) fn receive_position(&mut self, update: &Update) -> Result<(), String> {
        let id = update.net_id;
        if !self.avatars.actors.contains_key(&id) {
            return Ok(());
        }
        let at = [update.float(24)?, update.float(28)?];
        if !at.iter().all(|v| v.is_finite()) {
            return Err("invalid set-position packet".into());
        }
        let call = |name: &[u8], value| [Some(Variant::String(name.to_vec())), Some(value)];
        self.callback_for(id, call(b"OnSetPos", Variant::Vec2(at)))?;
        if self.avatars.local_id == Some(id) {
            self.start_zoom(10000., &Some(Variant::UInt(1000)))?;
        }
        self.callback_for(id, call(b"OnSetFreezeState", Variant::UInt(0)))?;
        match update.int(20)? {
            0 => self.play_at("audio/door_open.wav", at),
            1 => self.play_at("audio/teleport.wav", at),
            _ => {}
        }
        Ok(())
    }

    /// 5.63 game packet 45 (140565953): the first extra byte holds jump flags.
    pub(super) fn receive_jump_flags(&mut self, update: &Update) -> Result<(), String> {
        let actor = self.avatars.actors.get_mut(&update.net_id);
        if let (Some(&flags), Some(actor)) = (update.extension.first(), actor) {
            actor.apply_jump_flags(flags);
        }
        Ok(())
    }

    /// Game packet 22: the server wants to hear our own state.
    pub(super) fn receive_ping(&mut self, update: &Update, now: Duration) -> Result<(), String> {
        let challenge = update.int(20)?;
        // 140567613 reports the avatar's stored values, so +0x20 is clamped.
        let block = self.avatars.local_id.and_then(|id| self.parameter_blocks.get(&id));
        let physics = block.map(|p| [p[4], p[3].clamp(0.01, 1000.)]);
        // Native reports its own server-given values, not client settings.
        let state = PingState {
            punch_reach: (self.reach_bonus[0] + 2.) * 32.,
            build_reach: (self.reach_bonus[1] + 2.) * 32.,
            avatar: self.avatars.local().map(|player| PingAvatar {
                state_bits: player.state[0],
                max_air_jumps: player.air_jump_record,
                integrity_code: 0,
                physics,
            }),
        };
        self.outgoing.push_back(modern559_ping::reply(challenge, now.as_millis() as u32, state));
        Ok(())
    }
}
