//! Input: the keys a game gets from the engine.

use winit::keyboard::{Key as WinitKey, NamedKey};

/// A key the player pressed.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Key {
    /// A key that types a character, as typed: `Key::Char('1')`, `Key::Char('h')`.
    /// It follows the keyboard layout, so on a German keyboard Y is where the Y is printed.
    Char(char),
    Enter,
    Escape,
    Backspace,
}

/// Turns winit's key into the engine's `Key`; `None` for keys no game uses yet.
pub(crate) fn key_from(key: &WinitKey) -> Option<Key> {
    match key {
        WinitKey::Character(text) => text.chars().next().map(Key::Char),
        WinitKey::Named(NamedKey::Enter) => Some(Key::Enter),
        WinitKey::Named(NamedKey::Escape) => Some(Key::Escape),
        WinitKey::Named(NamedKey::Backspace) => Some(Key::Backspace),
        _ => None,
    }
}
