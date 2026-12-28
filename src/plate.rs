//! Plates: colored rectangles with round corners, flat on the screen under the labels.
//! A game builds sliders or the rows of a list with them.

use glam::Vec2;

/// How round the corners of a big plate are, in units. A small plate gets half its height.
pub(crate) const CORNER: f32 = 16.0;

/// One plate on the screen, in the 1920 x 1080 units of the labels (see label.rs).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Plate {
    /// Its middle.
    pub center: Vec2,
    /// Its width and height.
    pub size: Vec2,
    /// Red, green, blue and how solid it is (0 to 1).
    pub color: [f32; 4],
    /// Four colors from top to bottom instead of `color`, for a plate that looks round or
    /// shines: at the upper edge, right above the middle, right below it, at the lower edge.
    /// In between they change softly.
    pub shades: Option<[[f32; 4]; 4]>,
}

impl Plate {
    /// True when this point lies on the plate.
    pub fn contains(&self, point: Vec2) -> bool {
        (point - self.center).abs().cmple(self.size / 2.0).all()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_plate_reaches_half_its_size_to_every_side() {
        let plate = Plate {
            center: Vec2::new(100.0, 50.0),
            size: Vec2::new(40.0, 10.0),
            color: [1.0; 4],
            shades: None,
        };
        for inside in [(100.0, 50.0), (80.0, 45.0), (120.0, 55.0)] {
            assert!(plate.contains(inside.into()));
        }
        for outside in [(79.0, 50.0), (100.0, 56.0), (121.0, 56.0)] {
            assert!(!plate.contains(outside.into()));
        }
    }
}
