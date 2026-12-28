//! Labels: text on the screen, on a dark plate with round corners if you like.
//!
//! Labels are placed in units of a screen with 1920 x 1080 points: (0, 0) is the top left
//! corner, (1920, 1080) the bottom right one, x points right and y down. The engine scales
//! them to the real window, so a label always sits at the same spot of the picture.

use glam::Vec2;

use crate::font::FontId;

/// Which part of a label sits at its position. Up and down it is always the middle.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Anchor {
    /// The label starts at its position and grows to the right.
    Left,
    /// The middle of the label is at its position.
    Center,
    /// The label ends at its position and grows to the left.
    Right,
}

/// One text on the screen. Only data; overlay.rs draws it.
#[derive(Debug, Clone, PartialEq)]
pub struct Label {
    /// What it says; `\n` starts a new line.
    pub text: String,
    /// Where it is, in 1920 x 1080 units.
    pub position: Vec2,
    /// Which part of it sits at `position`.
    pub anchor: Anchor,
    /// How big the letters are, in the same units.
    pub size: f32,
    /// The font of the letters; `FontId::default()` is the first one the game loaded.
    pub font: FontId,
    /// The color of the letters: red, green, blue and how solid they are (0 to 1).
    pub color: [f32; 4],
    /// The color of the plate behind the text; with a last number of 0 there is no plate.
    pub plate: [f32; 4],
}

impl Label {
    /// The space between the text and the edge of its plate, as a part of the letter size. It
    /// is there without a plate, too.
    pub const PADDING: Vec2 = Vec2::new(0.55, 0.22);
}
