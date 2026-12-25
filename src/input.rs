//! Input: the keys a game gets from the engine.

use winit::keyboard::{Key as WinitKey, NamedKey};

/// A key the player pressed. Keys like Shift, Alt or the volume keys are never reported,
/// so "press any key" doesn't react to them.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Key {
    /// A key that types a character, as typed: `Key::Char('1')`, `Key::Char('h')`.
    /// It follows the keyboard layout, so on a German keyboard Y is where the Y is printed.
    /// The space bar is `Key::Char(' ')`.
    Char(char),
    Enter,
    Escape,
    Backspace,
    ArrowLeft,
    ArrowRight,
    ArrowUp,
    ArrowDown,
}

/// Turns winit's key into the engine's `Key`; `None` for keys no game uses yet.
pub(crate) fn key_from(key: &WinitKey) -> Option<Key> {
    match key {
        WinitKey::Character(text) => text.chars().next().map(Key::Char),
        // For winit the space bar is a named key; for a game it is a character like any other.
        WinitKey::Named(NamedKey::Space) => Some(Key::Char(' ')),
        WinitKey::Named(NamedKey::Enter) => Some(Key::Enter),
        WinitKey::Named(NamedKey::Escape) => Some(Key::Escape),
        WinitKey::Named(NamedKey::Backspace) => Some(Key::Backspace),
        WinitKey::Named(NamedKey::ArrowLeft) => Some(Key::ArrowLeft),
        WinitKey::Named(NamedKey::ArrowRight) => Some(Key::ArrowRight),
        WinitKey::Named(NamedKey::ArrowUp) => Some(Key::ArrowUp),
        WinitKey::Named(NamedKey::ArrowDown) => Some(Key::ArrowDown),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_arrow_key_is_reported_as_itself() {
        for (named, key) in [
            (NamedKey::ArrowLeft, Key::ArrowLeft),
            (NamedKey::ArrowRight, Key::ArrowRight),
            (NamedKey::ArrowUp, Key::ArrowUp),
            (NamedKey::ArrowDown, Key::ArrowDown),
        ] {
            assert_eq!(key_from(&WinitKey::Named(named)), Some(key));
        }
        // "Press any key" must not react to these.
        assert_eq!(key_from(&WinitKey::Named(NamedKey::Shift)), None);
    }
}
