//! The camera: the player's eyes at the table. It never moves.
//!
//! Units are meters: x points right, y up, z towards the player.
//! The middle of the table top is at (0, 0, 0).

// rh: right-handed coordinates, as in this engine (x right, y up, z towards the player).
use glam::camera::rh;
use glam::{Mat4, Vec3};

/// The nearest distance the camera sees, in meters; anything closer is cut off.
const NEAR: f32 = 0.05;

/// The farthest distance the camera sees, in meters; the whole room fits inside.
const FAR: f32 = 20.0;

/// The fixed camera at the player's seat, looking across the table at the dealer.
pub struct Camera {
    /// Where the player's eyes are.
    eye: Vec3,
    /// The point the player looks at.
    target: Vec3,
    /// How far the view opens from top to bottom, in radians.
    fov_y: f32,
    /// Window width divided by height; keeps the picture from being stretched.
    aspect: f32,
}

impl Camera {
    /// A camera at the player's place, for a window of the given size.
    /// A game sets its own view with `Engine::set_camera`.
    pub fn new(width: u32, height: u32) -> Self {
        Self {
            // 60 cm from the middle of the table towards the player, 45 cm above it.
            eye: Vec3::new(0.0, 0.45, 0.6),
            target: Vec3::ZERO,
            fov_y: 45.0_f32.to_radians(),
            aspect: width as f32 / height as f32,
        }
    }

    /// Moves the eye to `eye`, looking at `target`.
    pub fn look(&mut self, eye: Vec3, target: Vec3) {
        self.eye = eye;
        self.target = target;
    }

    /// Follows a new window size.
    pub fn resize(&mut self, width: u32, height: u32) {
        self.aspect = width as f32 / height as f32;
    }

    /// The matrix that turns a point at the table into a point on the screen.
    pub fn view_projection(&self) -> Mat4 {
        // View: moves the world so that the eye sits in the middle, looking ahead.
        let view = rh::view::look_at_mat4(self.eye, self.target, Vec3::Y);
        // Projection: things farther away get smaller (perspective).
        // wgpu uses the same screen space as DirectX (depth 0 to 1, y up).
        let projection = rh::proj::directx::perspective(self.fov_y, self.aspect, NEAR, FAR);
        // Read from right to left: first the view, then the projection.
        projection * view
    }
}
