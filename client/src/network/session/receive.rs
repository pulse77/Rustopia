//! What arrives from the server, and which part of the session it is for.
use super::*;

impl Session {
    pub fn receive(&mut self, bytes: &[u8], now: Duration) -> Result<(), String> {
        if self.expire_account(now) {
            return Ok(());
        }
        self.clock = now;
        self.advance_zoom();
        self.expire_notice();
        if matches!(self.state, State::Failed(_) | State::Disconnected) {
            return Ok(());
        }
        // 5.63 `ProcessPacket` (0x140429120) logs and drops a packet shorter than 4
        // bytes ("Bad packet length"), an unknown type and a bad tank packet ("Got bad
        // tank packet"); none of them ends the connection.
        let message = match wire::decode_for_profile(bytes, self.profile) {
            Ok(message) => message,
            Err(error) if self.profile.modern() => {
                self.log.event(format_args!("ignored bad packet len={} error={error}", bytes.len()));
                return Ok(());
            }
            Err(error) => return Err(error),
        };
        self.note_admission_traffic(&message);
        match message {
            Message::Hello if self.state == State::AwaitHello => self.receive_hello(now)?,
            Message::Hello => {}
            Message::Text(text) => self.receive_game_message(text, now)?,
            Message::Generic(text) => self.receive_generic_text(text),
            Message::Tracking(text) => self.receive_tracking(text),
            // The client never uploads local logs in response to a remote request.
            Message::ClientLogRequest => {}
            Message::Update(update) => {
                self.replies.answered();
                self.receive_update(&update, now)?;
            }
            Message::Unknown(kind) => {
                if !self.receive_other_packet(kind, bytes) {
                    // 5.63 0x1404295e2: "Got unknown packet type: %d", then ignored.
                    self.log.event(format_args!("ignored unknown packet type {kind}"));
                }
            }
        }
        Ok(())
    }

    fn receive_game_message(&mut self, text: &[u8], now: Duration) -> Result<(), String> {
        if self.receive_notice_action(text, false) {
            return Ok(());
        }
        let modern = self.profile.modern();
        match wire::field(text, b"action") {
            Some(b"world_validated") if self.state == State::WorldSelectReady => self.world_validated(text),
            Some(b"play_sfx") if modern => self.receive_sound_text(text),
            Some(b"play_music" | b"add_notification") if modern => self.receive_server_text_action(text, now).map(drop),
            _ => Ok(()),
        }
    }

    /// The game packets: a fixed header, and for some a body of their own.
    fn receive_update(&mut self, update: &Update, now: Duration) -> Result<(), String> {
        let modern = self.profile.modern();
        let in_world = self.state == State::WorldLoaded;
        match update.subtype {
            0 if in_world => self.receive_movement(update, now),
            1 => self.receive_call(update, now),
            4 => self.receive_map(update, now),
            9 if modern && self.items.is_some() => self.receive_backpack(update),
            3 | 5 | 6 | 8 | 9 | 12 | 13 | 14 | 15 if in_world => self.receive_world_update(update, now),
            16 => self.receive_items(update),
            35 if in_world => self.receive_adventure(update),
            _ if !modern => Ok(()),
            17 => self.receive_particle(update, now),
            18 => self.receive_icon_state(update),
            19 => self.receive_item_effect(update, now),
            20 => self.receive_character_state(update),
            22 => self.receive_ping(update, now),
            29 => self.receive_position(update),
            34 => self.npc_event(update.payload, update.extension, now),
            45 => self.receive_jump_flags(update),
            kind if server_calls::GAME_PACKETS.contains(&kind) => self.receive_game_packet(update, now),
            _ => Ok(()),
        }
    }
}
