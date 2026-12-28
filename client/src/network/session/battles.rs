//! Battles: between pets, with cards, and in the Game Generator's arenas.
use super::effects::show_puff;
use super::*;
use crate::{battle, card_battle, pet_battle};

impl Session {
    /// Game packet 33.
    pub(super) fn pet_battle_event(
        &mut self,
        event: pet_battle::Event,
        data: &[u8],
        now: Duration,
    ) -> Result<(), String> {
        let Some(items) = self.items.clone() else { return Ok(()) };
        let reply = self.avatars.pet_battle_event(event, data, &items, now)?;
        self.pet_battle_reply(reply, now);
        Ok(())
    }

    pub(super) fn pet_battle_reply(&mut self, reply: pet_battle::Reply, now: Duration) {
        for puff in reply.puffs {
            show_puff(&mut self.avatars.effects, puff, 0);
        }
        for emit in reply.emits {
            self.avatars.v2.add(emit);
        }
        for (file, at) in reply.sounds {
            self.play_at(file, at);
        }
        if let Some(file) = reply.music {
            self.server.queue_music(file.map(str::to_owned), now);
        }
        if reply.scene {
            if let Some(world) = &mut self.world {
                world.battle_weather = self.avatars.battle_weather();
            }
            bump(&mut self.scene_revision);
        }
    }

    /// Game packet 42.
    pub(super) fn card_battle_event(
        &mut self,
        event: card_battle::Event,
        data: &[u8],
        now: Duration,
    ) -> Result<(), String> {
        let avatars = &mut self.avatars;
        let reply = avatars.card_battles.event(event, data, &avatars.actors, avatars.local_id)?;
        self.card_battle_reply(reply, now);
        Ok(())
    }

    pub(super) fn card_battle_reply(&mut self, reply: card_battle::Reply, now: Duration) {
        for emitter in &reply.emitters {
            if let Some(items) = &self.items {
                emitter.show(&mut self.avatars.v2, items);
            }
        }
        for (file, at) in reply.sounds {
            self.play_at(file, at);
        }
        if let Some(file) = reply.music {
            self.server.queue_music(file.map(str::to_owned), now);
        }
        if let Some((id, item)) = reply.battle_pet
            && let Ok(item) = u16::try_from(item)
            && let Some(player) = self.avatars.actors.get_mut(&id)
        {
            player.extra.leash_pet = item;
        }
        if reply.redraw {
            bump(&mut self.scene_revision);
        }
    }

    /// Counts a card battle turn down and presses "do nothing" when it runs out.
    pub(super) fn tick_card_countdown(&mut self, now: Duration) {
        let Some(countdown) = &mut self.card_countdown else { return };
        let Some(dialog) = &mut self.dialog else {
            self.card_countdown = None;
            return;
        };
        let tick = countdown.update(now, dialog);
        if tick.redraw {
            bump(&mut self.scene_revision);
        }
        if let Some(button) = tick.press {
            self.card_countdown = None;
            if self.click_dialog_button(button) {
                bump(&mut self.dialog_revision);
            }
        }
    }

    /// A tap on one of the four battle slots. False when it changes nothing.
    pub fn choose_battle_action(&mut self, slot: u8) -> bool {
        let Some((battle, action)) = self.avatars.choose_battle_action(slot) else { return false };
        let mut packet = interaction::request(33, 0, [0.; 2], [battle, action]);
        packet[7] = 10;
        packet[8..12].copy_from_slice(&self.avatars.local_id.unwrap_or(-1).to_le_bytes());
        self.outgoing.push_back(packet);
        true
    }

    pub(super) fn battle_reply(&mut self, reply: battle::Reply, now: Duration) {
        if let Some(line) = reply.line {
            self.push_console_line(line);
        }
        if let Some((file, at)) = reply.sound {
            self.play_at(file, at);
        }
        if let Some(file) = reply.music {
            self.server.queue_music(file.map(str::to_owned), now);
        }
        if reply.redraw {
            bump(&mut self.scene_revision);
        }
    }
}
