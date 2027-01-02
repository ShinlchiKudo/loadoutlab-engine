//! The light over the table: one lamp, the light of the romm, and how surfaces shine.

use glam::{Mat4, Vec2, Vec3, Vec4};

use crate::camera::Camera;

/// The lights of a game, see `Engine::set_light`. Colors are (red, green, blue): 1 shows an
/// image as it is, less makes it darker and more makes it brighter.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Light {
    pub lamp: Vec3,     // Where the lamp hangs, in merers.
    pub color: Vec3,    // The color and the strength of the lamp.
    pub room: Vec3,     // The light of the room. It comes from everywehre, so nothing gets completley black.
    pub front: f32,     // How much more of the room's light falls on surfaces that face the player.
    pub middle: Vec2,   // The middle of the bright circle under the lamp: x and z at the table.
    pub reach: f32,     // How far the bright circle reaches, in meters.
    pub edge: f32,      // How bright it is far outside the circle. 1 is as bright as in its middle.
    pub shadow: Shadow, // How things throw shadows.
}

impl Default for Light {
    /// No lamp, only even light from the room: every image looks as it is.
    fn default() -> Self {
        Self {
            lamp: Vec3::Y,
            color: Vec3::ZERO,
            room: Vec3::ONE,
            front: 0.0,
            middle: Vec2::ZERO,
            reach: 1.0,
            edge: 1.0,
            shadow: Shadow::NONE,
        }
    }
}

/// How things throw shadows, a part of `Light`. Only the table and what is on it get shadows: beside
/// the part between `corner` and `size`, and more than 20 cm below the table, there are none. So a room
/// around the table costs little time.
///
/// Things throw a shadow up to four fifths of the way to the lamp. The higher they are, the farther away it
/// lands: a surface gets shadows only if the light through it would land inside the part, too.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Shadow {
    pub strength: f32,  // How much of the lamp's light a shadow takes away: 0 is no Shadow, 1 takes everything.
    pub lamp: f32,      // How far the lamp reaches to every side, in meters. A big lamp makes soft shadows.
    pub contact: f32,   // How much darker it gets where things touch: 0 is not at all, 1 is black.
    pub corner: Vec2,   // The part of the table with shadows starts here: the far left corner, x and z.
    pub size: Vec2,     // How wide and how deep thar part is, in meters.
}

impl Shadow {
    /// No shadows. Every light starts with it.
    pub const NONE: Shadow = Shadow {
        strength: 0.0,
        lamp: 0.0,
        contact: 0.0,
        corner: Vec2::ZERO,
        size: Vec2::ONE,
    };
}

/// How the lamp morrors in a surface, see `Engine::set_shine`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Shine {
    pub strength: f32,  // How bright the hightlight is; 0 is matte.
    pub focus: f32,     // How small and sharp the highlight is. 5 is a wide, soft glow, 60 a small spot.
    pub metal: f32,     // 0 mirrors the lamp in its own colow, like plastic; 1 in the color of the surface, like metal.
}


impl Shine {
    /// No highlight at all, like cloth. Every texture starts with it.
    pub const MATTE: Shine = Shine {
        strength: 0.0,
        focus: 1.0,
        metal: 0.0,
    };

    /// The same for the shader, which reads packs of four numbers.
    pub(crate) fn pack(self) -> [f32; 4] {
        [self.strength, self.focus, self.metal, 0.0]
    }
}

/// What the shader knows about the whole picture. It lies in memory exactly like `Frame` in
/// light.wgsl, so both must always be changed together.
#[repr(C)]
#[derive(Debug, Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub(crate) struct Frame {
    view_projection: Mat4,
    steady: Mat4,   // The camera's matrix without the small shift of TAA,
    before: Mat4,   // and the same in the last frame.
    eye: Vec4,      // Where the camera is, then how much sharper images are read.
    lamp: Vec4,
    color: Vec4,
    room: Vec4,     // The light of the room, then `front`.
    circle: Vec4,   // The bright circle: its middle, `reach` and ` edge`.
    area: Vec4,     // The part of the table with shadows: its corner and its size.
    shadow: Vec4,   // `strength`, `lamp` and `contact` of the shadows.
}


impl Frame {
    /// Packs the camera and the light.
    pub(crate) fn new(camera: &Camera, light: &Light) -> Self {
        let shadow = light.shadow;
        let view_projection = camera.view_projection();
        Self {
            view_projection,
            steady: view_projection,
            before: view_projection,
            eye: camera.eye().extend(0.0),
            lamp: light.lamp.extend(0.0),
            color: light.color.extend(0.0),
            room: light.room.extend(light.front),
            circle: Vec4::new(light.middle.x, light.middle.y, light.reach, light.edge),
            area: Vec4::new(shadow.corner.x, shadow.corner.y, shadow.size.x, shadow.size.y),
            shadow: Vec4::new(shadow.strength, shadow.lamp, shadow.contact, 0.0),
        }
    }

    /// The same for a frame that is mixed: the picture shifts by `shift`, `before` is the camera's
    /// matrix in the last frame, and images are read sharper than usual by `sharper`.
    pub(crate) fn mixed(self, shift: Vec2, before: Mat4, sharper: f32) -> Self {
        Self {
            view_projection: Mat4::from_translation(shift.extend(0.0)) * self.steady,
            before,
            eye: self.eye.truncate().extend(sharper),
            ..self
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_frame_is_as_big_as_in_the_shader() {
        // Three 4 x 4 matrices and seven packs of four numbers, 4 bytes each.
        assert_eq!(std::mem::size_of::<Frame>(), (3 * 16 + 7 * 4) * 4);

    }
}


