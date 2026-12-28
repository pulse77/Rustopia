//! Typing: the menus' text fields and the chat line.
use super::controls::Controls;
use super::world;
use crate::render::{Action, Page};
use crate::runtime::client::{Client, field};
use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::prelude::KeyCode;

/// The longest chat line, in bytes.
const CHAT_LIMIT: usize = 256;

/// Tab goes through the fields of the Online page.
pub fn next_field(client: &mut Client, controls: &Controls) {
    let state = &client.auth.state;
    let signing_in = state.is_busy() || state.is_authenticated();
    if !controls.keys.just_pressed(KeyCode::Tab) || client.page != Page::Online || client.live && signing_in {
        return;
    }
    let modern = client.connection_options.profile.modern();
    let fields: &[usize] = if client.live {
        &[field::GROW_ID, field::PASSWORD]
    } else if modern && client.auth_account_mode && !signing_in {
        &[field::SERVER, field::GROW_ID, field::PASSWORD, field::AUTH_SERVER]
    } else if !modern && client.settings.use_grow_id {
        &[field::NAME, field::SERVER, field::GROW_ID, field::PASSWORD]
    } else {
        &[field::NAME, field::SERVER]
    };
    let current = client.focused.and_then(|focused| fields.iter().position(|&field| field == focused));
    client.focused = Some(fields[current.map_or(0, |index| (index + 1) % fields.len())]);
    client.selected = true;
    client.dirty = true;
}

/// Types in the world's chat line. Enter opens it and sends it, a slash starts a command.
pub fn chat(client: &mut Client, controls: &mut Controls) {
    if !world::has_input(client, controls) {
        return;
    }
    let (now, ctrl) = (controls.now(), controls.ctrl());
    // Consume logical events in order, so a draft preceding Enter is sent intact.
    for event in controls.typed.read() {
        if !event.state.is_pressed() || event.key_code == KeyCode::Escape {
            continue;
        }
        if event.key_code == KeyCode::Enter {
            if event.repeat {
                continue;
            }
            let action = if client.hud.chat_open { Action::SendChat } else { Action::WorldChat };
            client.action(action, now);
        } else if client.hud.chat_open {
            edit_chat_text(&mut client.hud.chat_text, event, ctrl);
        } else if matches!(&event.logical_key, Key::Character(text) if text == "/") {
            client.action(Action::WorldChat, now);
            client.hud.chat_text.push('/');
        }
        client.dirty = true;
    }
}

fn edit_chat_text(draft: &mut String, event: &KeyboardInput, ctrl: bool) {
    if !event.state.is_pressed() {
        return;
    }
    let pasted = crate::clipboard::pasted(event, ctrl);
    if ctrl && pasted.is_none() {
        return;
    }
    if event.key_code == KeyCode::Backspace {
        draft.pop();
        return;
    }
    // Handle named/physical Space once, even if the event also supplies text.
    let text = if let Some(text) = &pasted {
        text.as_str()
    } else if event.key_code == KeyCode::Space || event.logical_key == Key::Space {
        " "
    } else if let Some(text) = &event.text {
        text.as_str()
    } else if let Key::Character(text) = &event.logical_key {
        text.as_str()
    } else {
        return;
    };
    for ch in text.chars() {
        if !ch.is_control() && ch != '|' && draft.len() + ch.len_utf8() <= CHAT_LIMIT {
            draft.push(ch);
        }
    }
}

/// Types in the focused field of a menu.
pub fn focused_field(client: &mut Client, controls: &mut Controls) {
    let Some(field) = client.focused.filter(|_| client.message.is_none()) else {
        return controls.typed.clear();
    };
    let (now, ctrl) = (controls.now(), controls.ctrl());
    if ctrl && controls.keys.just_pressed(KeyCode::KeyA) {
        client.selected = true;
        client.dirty = true;
    }
    for event in controls.typed.read().filter(|event| event.state.is_pressed()) {
        client.edit_field(field, event, ctrl);
        if field == field::WORLD {
            client.world_name_edited(now);
        }
    }
}

impl Client {
    /// The fields hold a test account rather than the names and password of the save.
    fn types_account(&self) -> bool {
        self.connection_options.profile.modern() && self.auth_account_mode
    }

    fn field_text(&mut self, field: usize) -> &mut String {
        let account = self.types_account();
        match field {
            field::NAME => &mut self.settings.name,
            field::GROW_ID if account => &mut self.auth_username,
            field::PASSWORD if account => &mut self.auth_password,
            field::AUTH_SERVER if account => &mut self.auth_server,
            field::GROW_ID => &mut self.settings.grow_id,
            field::PASSWORD => &mut self.settings.password,
            field::PERSONAL_PASSWORD => &mut self.secondary.personal_password,
            field::WORLD => &mut self.selector.name,
            field::SERVER => &mut self.server_address,
            _ => &mut self.secondary.confirmation,
        }
    }

    fn edit_field(&mut self, field: usize, event: &KeyboardInput, ctrl: bool) {
        let (account, selected) = (self.types_account(), self.selected);
        let value = self.field_text(field);
        match &event.logical_key {
            Key::Backspace | Key::Delete if selected => value.clear(),
            Key::Backspace | Key::Delete => {
                value.pop();
            }
            _ => {
                let Some(text) = crate::clipboard::entered(event, ctrl) else { return };
                if selected {
                    value.clear();
                }
                let (limit, accepts) = field_rules(field, account);
                let room = limit.saturating_sub(value.chars().count());
                value.extend(text.chars().filter(|&c| accepts(c)).take(room));
            }
        }
        if let Some(edited) = self.edited_fields.get_mut(field).filter(|_| !account) {
            *edited = true;
        }
        self.selected = false;
        self.dirty = true;
    }
}

/// How many characters a field holds, and which.
fn field_rules(field: usize, account: bool) -> (usize, fn(char) -> bool) {
    let printable: fn(char) -> bool = |c| c.is_ascii() && !c.is_ascii_control();
    // The login text separates names from values with this bar.
    let no_bar: fn(char) -> bool = |c| c.is_ascii() && !c.is_ascii_control() && c != '|';
    let alphanumeric: fn(char) -> bool = |c| c.is_ascii_alphanumeric();
    match field {
        field::NAME => (10, alphanumeric),
        field::GROW_ID if account => (64, |c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.')),
        field::PASSWORD if account => (128, no_bar),
        field::GROW_ID => (18, alphanumeric),
        // 5.43 WorldSelectScreen: loose filtering, 24 characters; WORLD|DOORID.
        field::WORLD => (24, printable),
        field::SERVER => (64, printable),
        field::AUTH_SERVER => (160, |c| c.is_ascii_alphanumeric() || ":/[]-._~%?&=".contains(c)),
        _ => (18, printable),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::input::{ButtonState, keyboard::NativeKey};
    use bevy::prelude::Entity;

    #[test]
    fn space_variants_insert_once_and_keep_word_separators() {
        let mut event = KeyboardInput {
            key_code: KeyCode::Space,
            logical_key: Key::Space,
            state: ButtonState::Pressed,
            text: Some(" ".into()),
            repeat: false,
            window: Entity::PLACEHOLDER,
        };
        for logical in [Key::Space, Key::Character(" ".into()), Key::Unidentified(NativeKey::Unidentified)] {
            event.logical_key = logical;
            let mut draft = "hello".to_string();
            edit_chat_text(&mut draft, &event, false);
            assert_eq!(draft, "hello ");
            event.key_code = KeyCode::KeyW;
            event.logical_key = Key::Character("world".into());
            event.text = Some("world".into());
            edit_chat_text(&mut draft, &event, false);
            assert_eq!(draft, "hello world");
            event.state = ButtonState::Released;
            edit_chat_text(&mut draft, &event, false);
            assert_eq!(draft, "hello world");
            event.state = ButtonState::Pressed;
            event.key_code = KeyCode::Space;
            event.text = Some(" ".into());
            edit_chat_text(&mut draft, &event, true);
            assert_eq!(draft, "hello world");
        }
        let mut full = "a".repeat(CHAT_LIMIT);
        edit_chat_text(&mut full, &event, false);
        assert_eq!(full.len(), CHAT_LIMIT);
    }

    #[test]
    fn ctrl_v_pastes_into_the_chat_line() {
        let event = KeyboardInput {
            key_code: KeyCode::KeyV,
            logical_key: Key::Character("v".into()),
            state: ButtonState::Pressed,
            text: None,
            repeat: false,
            window: Entity::PLACEHOLDER,
        };
        crate::clipboard::fake::copy("to|you\r\n!");
        let mut draft = "hi ".to_string();
        edit_chat_text(&mut draft, &event, true);
        assert_eq!(draft, "hi toyou!");
        crate::clipboard::fake::copy(&"b".repeat(CHAT_LIMIT));
        edit_chat_text(&mut draft, &event, true);
        assert_eq!(draft.len(), CHAT_LIMIT);
    }

    #[test]
    fn fields_accept_only_their_own_characters() {
        let typed = |field, account, text: &str| -> String {
            let (limit, accepts) = field_rules(field, account);
            text.chars().filter(|&c| accepts(c)).take(limit).collect()
        };
        assert_eq!(typed(field::NAME, false, "Mr. Player_12345"), "MrPlayer12");
        assert_eq!(typed(field::GROW_ID, false, "a_b-c.d"), "abcd");
        assert_eq!(typed(field::GROW_ID, true, "a_b-c.d|"), "a_b-c.d");
        assert_eq!(typed(field::PASSWORD, false, "p w|é\n"), "p w|");
        assert_eq!(typed(field::PASSWORD, true, "p w|é\n"), "p w");
        assert_eq!(typed(field::WORLD, false, "WORLD|1"), "WORLD|1");
        assert_eq!(typed(field::SERVER, false, "[::1]:17091"), "[::1]:17091");
        assert_eq!(typed(field::AUTH_SERVER, true, "http://a.b/c?d=e f#"), "http://a.b/c?d=ef");
    }
}
