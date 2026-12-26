//! The page that chooses a world.
use super::client::{Client, field};
use crate::network::Session;
use crate::render::Page;

/// The server checks a typed name after this many seconds without a change.
const CHECK_AFTER: f32 = 2.;

impl Client {
    /// The server has not confirmed the account of this connection yet.
    pub fn awaits_account(&self) -> bool {
        self.connection_options.profile.modern() && self.auth_account_mode && !self.auth.state.is_authenticated()
    }

    pub fn enter_world(&mut self) {
        if self.awaits_account() {
            self.selector.hint = "Waiting for account identity confirmation.".into();
            return;
        }
        let Some(connection) = &mut self.connection else { return };
        match connection.session.join_world(&self.selector.name) {
            Ok(()) => {
                self.selector.waiting = true;
                self.focused = None;
            }
            Err(error) => self.selector.hint = error,
        }
    }

    /// Opens a category, or enters the world that a button names.
    pub fn press_world_button(&mut self, index: usize, now: f32) {
        let Some(button) = self.selector.buttons.get(index) else { return };
        let target = button.target.clone();
        if button.category {
            if let Some(Err(error)) = self.session_mut().map(|session| session.world_button(&target)) {
                self.selector.hint = error;
            }
            return;
        }
        self.selector.name = target;
        self.world_edit_time = now - CHECK_AFTER;
        self.focused = (!cfg!(target_os = "ios")).then_some(field::WORLD);
        self.enter_world();
    }

    pub fn world_name_edited(&mut self, now: f32) {
        self.selector.name = self.selector.name.trim_matches([' ', '\t', '\r', '\n']).to_owned();
        self.world_edit_time = now;
        self.validated_name.clear();
        self.selector.create = false;
        self.selector.hint = if self.selector.name.is_empty() {
            "Enter a unique name to create a new world!".into()
        } else if self.selector.name.eq_ignore_ascii_case("START") {
            "Enter a world name to join friends or create your own!".into()
        } else {
            "Checking.....".into()
        };
    }

    /// Keeps the open page in step with the session.
    pub fn show_world_select(&mut self, session: &mut Session, now: f32) {
        self.world_options = false;
        self.login_screen = None;
        self.hud.menu_open = false;
        if self.page != Page::WorldSelect {
            self.page = Page::WorldSelect;
            self.message = None;
            self.focused = Some(field::WORLD);
            self.selected = true;
            self.selector.waiting = false;
            self.check_name_at_once(now);
        }
        if self.menu_revision != session.menu_revision {
            if let Some(payload) = &session.world_select {
                self.selector.apply(payload);
            }
            self.menu_revision = session.menu_revision;
            self.check_name_at_once(now);
        }
        if self.selector.waiting {
            self.selector.waiting = false;
            self.dirty = true;
        }
        if let Some((name, available)) = session.validation.take()
            && name.eq_ignore_ascii_case(&self.selector.name)
        {
            self.validated_name = self.selector.name.clone();
            self.selector.create = available == 1;
            self.selector.hint = match available {
                -1 => "Invalid world name - please try again!".into(),
                1 => "Hit Enter or tap 'Create World' to make this world!".into(),
                _ => "Hit Enter or tap 'Enter World' to join this world!".into(),
            };
            self.dirty = true;
        }
        if let Some(error) = session.world_entry_error.take() {
            self.selector.hint = format!("Cannot load world: {error}");
            self.validated_name = self.selector.name.clone();
            self.dirty = true;
        }
        let name = &self.selector.name;
        if now - self.world_edit_time >= CHECK_AFTER
            && self.validated_name != *name
            && !name.is_empty()
            && !name.eq_ignore_ascii_case("START")
            && session.validate_world(name) == Ok(true)
        {
            self.validated_name = name.clone();
        }
    }

    fn check_name_at_once(&mut self, now: f32) {
        self.world_edit_time = now - CHECK_AFTER;
        self.validated_name.clear();
        self.dirty = true;
    }
}
