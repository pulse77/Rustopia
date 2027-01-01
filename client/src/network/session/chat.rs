//! Chat, the console, and the icon over a player who types or reads.
use super::*;
use crate::swear_filter::{FOUND_FLAG, is_system};

pub const CONSOLE_HISTORY_LIMIT: usize = 512;

impl Session {
    /// Windows string 140352820 supplies this envelope; commands use the same route.
    pub fn send_chat(&mut self, text: &str) -> Result<bool, String> {
        if self.state != State::WorldLoaded {
            return Err("Enter a world before sending chat.".into());
        }
        let modern = self.profile.modern();
        // Local shortcut for the observed direct join, not a server chat command.
        if modern && let Some(destination) = text.strip_prefix("/go ") {
            self.join_world(destination)?;
            return Ok(true);
        }
        if text.len() > 256 || text.chars().any(|c| c.is_control() || c == '|') {
            return Err("Chat supports up to 256 bytes without control characters or |.".into());
        }
        if modern && self.trade_command(text)? {
            return Ok(true);
        }
        if text.trim().is_empty() {
            return Ok(false);
        }
        self.record(self.clock, GameAction::Chat(text.into()));
        let mut packet = format!("action|input\n|text|{text}");
        if modern && !self.is_moderator() {
            let (text, found) = self.swear.sent(text);
            packet = format!("action|input\n|text|{text}{}", if found { FOUND_FLAG } else { "" });
        }
        self.outgoing.text(&packet);
        Ok(true)
    }

    pub(super) fn is_moderator(&self) -> bool {
        self.avatars.local().is_some_and(|player| player.extra.is_mod || player.extra.is_super_mod)
    }

    /// The swear filter over a text of the server.
    pub(super) fn filtered(&self, text: &str, system: bool) -> String {
        self.swear.received(text, !system && !self.is_moderator())
    }

    /// OnConsoleMessage.
    pub(super) fn receive_console_message(&mut self, slots: &Slots) {
        let Some(Variant::String(message)) = &slots[1] else { return };
        let mut message = message.as_slice();
        let system = is_system(message);
        if self.profile.modern() {
            if let Some(world) = &mut self.world
                && let Some(map) = &mut world.serialization
                && let Some(flags) = social::entry_flags(message, &world.name)
            {
                map.modifiers = flags;
            }
            message = social::chat_text(message);
        }
        let line = String::from_utf8_lossy(&message[..message.len().min(512)]).into_owned();
        self.login_notice(&line);
        // 5.63 ConsoleMessageCommon 14054c890: first the emoticons, then the swear filter.
        let line = self.filtered(&self.emoticons.convert(&line), system);
        self.push_console_line(line);
    }

    /// Every line shows its emoticons (5.43 `ConsoleMessageCommon` 140baf360).
    pub(super) fn push_console_line(&mut self, line: String) {
        self.console.push_back(self.emoticons.convert(&line));
        if self.console.len() > CONSOLE_HISTORY_LIMIT {
            self.console.pop_front();
        }
    }

    /// NetAvatar::SetAndBroadcastIconState (Android 4.13 `011671f0`): store the local
    /// eIconState and send game packet 18 (net ID +4, state +0x2c) only when it changes.
    pub fn set_icon_state(&mut self, state: i32) {
        if !self.profile.modern() {
            return;
        }
        let Some(player) = self.avatars.local_mut().filter(|p| p.icon_state != state) else { return };
        player.icon_state = state;
        let packet = icon_state_packet(player.net_id, state);
        self.outgoing.push_back(packet);
    }
}

/// Game packet 18 as SetAndBroadcastIconState builds it: a 0x38-byte header with type
/// 0x12, the net ID at +4 and the state at +0x2c, sent with SendPacketRaw(4, ...).
pub(super) fn icon_state_packet(net_id: i32, state: i32) -> Vec<u8> {
    let mut packet = vec![0; 61];
    packet[0] = 4;
    packet[4] = 18;
    packet[8..12].copy_from_slice(&net_id.to_le_bytes());
    packet[48..52].copy_from_slice(&state.to_le_bytes());
    packet
}

/// eIconState the local player shows. Native callers (Android 4.13): GenericDialogMenuCreate,
/// StoreMenuCreate and HelpMenuCreate set 2 and their Kill functions 0; OnChatTextChanged sets
/// 1 for text that does not start with '/' or ':', otherwise 0; KillInputChatBar sets 0.
pub fn local_icon_state(dialog_open: bool, chat_open: bool, chat_text: &str) -> i32 {
    if dialog_open {
        2
    } else if chat_open && !chat_text.is_empty() && !chat_text.starts_with(['/', ':']) {
        1
    } else {
        0
    }
}
