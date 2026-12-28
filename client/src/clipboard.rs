//! Pasting into the game's text fields.
//!
//! A deliberate difference from the original: its 5.63 message handler (0x14039857a) drops
//! a paste unless the player is a moderator. Here anyone can paste.
use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::prelude::KeyCode;
use std::borrow::Cow;

/// The text a key press enters: its own characters, or the clipboard's for Ctrl+V. Other
/// Ctrl chords and named keys enter nothing. Each field still applies its own rules.
pub fn entered(event: &KeyboardInput, ctrl: bool) -> Option<Cow<'_, str>> {
    if ctrl {
        return pasted(event, ctrl).map(Cow::Owned);
    }
    match &event.logical_key {
        Key::Character(text) => Some(Cow::Borrowed(text.as_str())),
        _ => None,
    }
}

/// The clipboard's text without line breaks and other control characters, for Ctrl+V.
pub fn pasted(event: &KeyboardInput, ctrl: bool) -> Option<String> {
    // AltGr+V reports Ctrl too, but types another ASCII character. A layout without Latin
    // letters has no "v", so the key's position counts there.
    let v = match &event.logical_key {
        Key::Character(text) => text.eq_ignore_ascii_case("v") || !text.is_ascii() && event.key_code == KeyCode::KeyV,
        _ => false,
    };
    if !ctrl || !v {
        return None;
    }
    Some(read()?.chars().filter(|c| !c.is_control()).collect())
}

#[cfg(all(not(test), any(windows, target_os = "linux", target_os = "macos")))]
fn read() -> Option<String> {
    arboard::Clipboard::new().ok()?.get_text().ok()
}

/// No clipboard on this platform.
#[cfg(all(not(test), not(any(windows, target_os = "linux", target_os = "macos"))))]
fn read() -> Option<String> {
    None
}

/// Tests never touch the machine's clipboard.
#[cfg(test)]
pub mod fake {
    use std::cell::RefCell;

    thread_local!(static TEXT: RefCell<Option<String>> = const { RefCell::new(None) });

    pub fn copy(text: &str) {
        TEXT.set(Some(text.to_string()));
    }

    pub(super) fn read() -> Option<String> {
        TEXT.with_borrow(Clone::clone)
    }
}
#[cfg(test)]
use fake::read;

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::input::ButtonState;
    use bevy::prelude::Entity;

    fn press(key_code: KeyCode, text: &str) -> KeyboardInput {
        KeyboardInput {
            key_code,
            logical_key: Key::Character(text.into()),
            state: ButtonState::Pressed,
            text: None,
            repeat: false,
            window: Entity::PLACEHOLDER,
        }
    }

    #[test]
    fn ctrl_v_enters_the_clipboard_on_one_line() {
        fake::copy("ab\r\ncd\t!");
        assert_eq!(entered(&press(KeyCode::KeyV, "v"), true).as_deref(), Some("abcd!"));
        // Dvorak's V, and a Cyrillic layout's.
        assert!(pasted(&press(KeyCode::Period, "v"), true).is_some());
        assert!(pasted(&press(KeyCode::KeyV, "м"), true).is_some());
        // AltGr+V, another chord, and V by itself.
        assert_eq!(entered(&press(KeyCode::KeyV, "@"), true), None);
        assert_eq!(entered(&press(KeyCode::KeyC, "c"), true), None);
        assert_eq!(entered(&press(KeyCode::KeyV, "v"), false).as_deref(), Some("v"));
    }
}
