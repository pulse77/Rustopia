//! Key names for saved bindings.
use bevy::input::keyboard::KeyCode;

const KEYS: &[KeyCode] = &[
    KeyCode::F1, KeyCode::F2, KeyCode::F3, KeyCode::F4, KeyCode::F5, KeyCode::F6,
    KeyCode::F7, KeyCode::F8, KeyCode::F9, KeyCode::F10, KeyCode::F11, KeyCode::F12,
    KeyCode::Digit0, KeyCode::Digit1, KeyCode::Digit2, KeyCode::Digit3, KeyCode::Digit4,
    KeyCode::Digit5, KeyCode::Digit6, KeyCode::Digit7, KeyCode::Digit8, KeyCode::Digit9,
    KeyCode::KeyA, KeyCode::KeyB, KeyCode::KeyC, KeyCode::KeyD, KeyCode::KeyE, KeyCode::KeyF,
    KeyCode::KeyG, KeyCode::KeyH, KeyCode::KeyI, KeyCode::KeyJ, KeyCode::KeyK, KeyCode::KeyL,
    KeyCode::KeyM, KeyCode::KeyN, KeyCode::KeyO, KeyCode::KeyP, KeyCode::KeyQ, KeyCode::KeyR,
    KeyCode::KeyS, KeyCode::KeyT, KeyCode::KeyU, KeyCode::KeyV, KeyCode::KeyW, KeyCode::KeyX,
    KeyCode::KeyY, KeyCode::KeyZ,
    KeyCode::Numpad0, KeyCode::Numpad1, KeyCode::Numpad2, KeyCode::Numpad3, KeyCode::Numpad4,
    KeyCode::Numpad5, KeyCode::Numpad6, KeyCode::Numpad7, KeyCode::Numpad8, KeyCode::Numpad9,
    KeyCode::Insert, KeyCode::Delete, KeyCode::Home, KeyCode::End, KeyCode::PageUp,
    KeyCode::PageDown, KeyCode::Backquote, KeyCode::Minus, KeyCode::Equal,
    KeyCode::BracketLeft, KeyCode::BracketRight, KeyCode::Backslash, KeyCode::Semicolon,
    KeyCode::Quote, KeyCode::Comma, KeyCode::Period, KeyCode::Slash, KeyCode::Pause,
    KeyCode::ScrollLock,
];

pub fn name(key: KeyCode) -> String {
    let full = format!("{key:?}");
    full.strip_prefix("Key").or_else(|| full.strip_prefix("Digit")).unwrap_or(&full).to_string()
}

#[cfg(test)]
pub fn parse(text: &str) -> Option<KeyCode> {
    KEYS.iter().copied().find(|key| name(*key) == text)
}

/// Whether a key may be bound. Movement, chat and menu keys stay with the game.
pub fn bindable(key: KeyCode) -> bool {
    KEYS.contains(&key)
        && !matches!(
            key,
            KeyCode::KeyW | KeyCode::KeyA | KeyCode::KeyS | KeyCode::KeyD | KeyCode::KeyE
        )
}

#[cfg(test)]
mod tests {
    #[test]
    fn names_round_trip() {
        for key in super::KEYS {
            assert_eq!(super::parse(&super::name(*key)), Some(*key));
        }
        assert_eq!(super::name(bevy::input::keyboard::KeyCode::F2), "F2");
        assert_eq!(super::name(bevy::input::keyboard::KeyCode::KeyG), "G");
    }
}
