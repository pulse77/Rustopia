//! Choosing, entering and leaving worlds, and what each of them forgets.
use super::*;

impl Session {
    pub fn validate_world(&mut self, name: &str) -> Result<bool, String> {
        let name = world_name(name)?;
        if self.state != State::WorldSelectReady || self.validation_pending.is_some() {
            return Ok(false);
        }
        self.outgoing.game_message(&format!("action|validate_world\nname|{name}\n"));
        self.validation_pending = Some(name.to_owned());
        self.validation = None;
        Ok(true)
    }

    /// The answer to `validate_world`.
    pub(super) fn world_validated(&mut self, text: &[u8]) -> Result<(), String> {
        let name = wire::field(text, b"world_name").ok_or("world validation missing name")?;
        let available = wire::field(text, b"available").ok_or("world validation missing availability")?;
        let available = std::str::from_utf8(available).ok().and_then(|value| value.parse().ok());
        let available = available.ok_or("invalid world availability")?;
        let name = String::from_utf8_lossy(name);
        if self.validation_pending.as_ref().is_none_or(|pending| pending.eq_ignore_ascii_case(&name)) {
            self.validation = Some((name.into_owned(), available));
            self.validation_pending = None;
        }
        Ok(())
    }

    pub fn join_world(&mut self, name: &str) -> Result<(), String> {
        let name = world_name(name)?;
        let modern = self.profile.modern();
        // December TX2432 joins a destination directly from a loaded world.
        if self.state != State::WorldSelectReady && !(modern && self.state == State::WorldLoaded) {
            return Err("world join requires a selector or loaded modern world".into());
        }
        // Live 5.63: a join of the world the player is in only moves the avatar (OnSetPos), to
        // the door with the ID or the main door. No map follows, so the world has to stay.
        let world = name.split('|').next().unwrap_or(name);
        let here = self.world.as_ref().is_some_and(|w| w.name.eq_ignore_ascii_case(world.as_bytes()));
        let stays = self.state == State::WorldLoaded && here;
        if !stays {
            self.reset_for_world_entry();
        }
        let invited = if modern { "invitedWorld|0\n" } else { "" };
        self.outgoing.game_message(&format!("action|join_request\nname|{name}\n{invited}"));
        if stays {
            return Ok(());
        }
        self.pending_destination = Some(name.to_owned());
        self.state = State::JoiningWorld;
        self.deadline = Some(self.clock + Duration::from_secs(30));
        Ok(())
    }

    pub fn world_button(&mut self, target: &str) -> Result<(), String> {
        if self.state != State::WorldSelectReady {
            return Err("world button requires selector".into());
        }
        if target.is_empty() || target.len() > 128 || target.bytes().any(|b| b.is_ascii_control() || b == b'|') {
            return Err("invalid world button target".into());
        }
        self.outgoing.game_message(&format!("action|world_button\nname|{target}\n"));
        Ok(())
    }

    pub fn leave_world(&mut self) -> Result<(), String> {
        if self.state != State::WorldLoaded {
            return Err("no loaded world to leave".into());
        }
        self.request_selector();
        Ok(())
    }

    pub(super) fn request_selector(&mut self) {
        self.pending_destination = None;
        self.world_requested = false;
        self.selector_exit_sent = true;
        let modern = self.profile.modern();
        self.outgoing.game_message(if modern { "action|quit_to_exit" } else { "action|quit_to_exit\n" });
        self.state = State::AwaitWorldSelect;
        self.deadline = Some(self.clock + Duration::from_secs(10));
        self.clear_world();
        self.close_world_windows();
    }

    /// OnRequestWorldSelectMenu.
    pub(super) fn open_world_menu(&mut self, slots: &Slots) -> Result<(), String> {
        if !matches!(
            self.state,
            State::AwaitWorldSelect | State::JoiningWorld | State::WorldLoaded | State::WorldSelectReady
        ) {
            return Ok(());
        }
        let Some(Variant::String(payload)) = &slots[1] else {
            return Err("world-select callback needs a string in slot one".into());
        };
        // A new host may return its selector instead of the requested map.
        // Consume the explicit destination once, never during a fresh login.
        let destination = self.pending_destination.take().filter(|_| {
            self.profile.modern()
                && self.state == State::AwaitWorldSelect
                && self.world_requested
                && !self.selector_exit_sent
        });
        self.world_select = Some(payload.clone());
        self.validation = None;
        self.dialog = None;
        bump(&mut self.menu_revision);
        self.clear_world();
        self.show_selector();
        if let Some(name) = destination {
            self.log.event(format_args!("resuming explicit world join after transfer selector"));
            self.join_world(&name)?;
            self.pending_destination = None;
        }
        Ok(())
    }

    /// OnFailedToEnterWorld.
    pub(super) fn world_denied(&mut self) {
        if self.state == State::JoiningWorld || self.profile.modern() && self.state == State::AwaitWorldSelect {
            self.pending_destination = None;
            self.world_select.get_or_insert_with(|| b"add_filter|\n".to_vec());
            self.show_selector();
        }
    }

    fn show_selector(&mut self) {
        self.state = State::WorldSelectReady;
        self.deadline = None;
        self.validation_pending = None;
        self.world_requested = false;
        self.selector_exit_sent = false;
    }

    pub(super) fn reset_for_world_entry(&mut self) {
        // What the server said about its dungeons counts for the next one too.
        let dungeon = self.avatars.dungeon.carry();
        self.clear_world();
        self.avatars.dungeon = dungeon;
        self.close_world_windows();
        self.clear_sounds_and_texts();
        self.dialog = None;
        self.next_activation = Duration::ZERO;
        self.validation_pending = None;
        self.validation = None;
        self.pending_bytes_upper_bound = 0;
        self.world_entry_error = None;
        self.world_requested = true;
        self.selector_exit_sent = false;
    }

    fn close_world_windows(&mut self) {
        self.login_prompts.close();
        self.auction_page.enter_world(self.clock);
        self.storage.close();
        self.guide.close();
    }

    fn clear_world(&mut self) {
        self.world = None;
        self.auction = None;
        self.spawn_position = None;
        if !self.profile.modern() {
            self.inventory = Default::default();
        }
        self.clear_visit();
    }

    /// Forgets who was in the world, and what the player was doing there.
    pub(super) fn clear_visit(&mut self) {
        self.trade = None;
        self.doors = Default::default();
        self.social = Default::default();
        self.avatars = Default::default();
        self.parameter_blocks.clear();
        self.pickup_pending.clear();
        self.next_edit = Duration::ZERO;
        self.next_consumable = Duration::ZERO;
        self.next_create = Duration::ZERO;
        self.interaction_hint.clear();
        self.pending.clear(); // Do not apply delayed actor callbacks to a later world.
    }

    pub(super) fn clear_sounds_and_texts(&mut self) {
        self.sounds.clear();
        self.tile_sounds.clear();
        self.positioned_sounds.clear();
        self.talk_bubbles.clear();
        self.tile_texts.clear();
    }
}

/// `WORLD` or `WORLD|DOORID`: the server splits at the bar. Controls stay
/// refused, so a name cannot add a line to the packet.
pub fn world_name(name: &str) -> Result<&str, String> {
    let name = name.trim_matches([' ', '\t', '\r', '\n']);
    let printable = name.bytes().all(|b| b.is_ascii() && !b.is_ascii_control());
    if name.is_empty() || name.len() > 32 || !printable {
        return Err("World names need 1..32 printable characters.".into());
    }
    Ok(name)
}
