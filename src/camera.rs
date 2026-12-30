//! The camera: the player's eyes. It stays where the game puts it.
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

/// The camera. At the start it is at the player's seat, looking across the table at the dealer.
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

    /// Where the eye is.
    pub fn eye(&self) -> Vec3 {
        self.eye
    }

    /// Follows a new window size.
    pub fn resize(&mut self, width: u32, height: u32) {
        self.aspect = width as f32 / height as f32;
    }

    /// Intersects the visible ray at normalized screen coordinates with y = height.
    pub(crate) fn point_at_height(&self, x: f32, y: f32, height: f32) -> Option<Vec3> {
        let inverse = self.view_projection().inverse();
        let near = inverse.project_point3(Vec3::new(x, y, 0.0));
        let far = inverse.project_point3(Vec3::new(x, y, 1.0));
        let direction = far - near;
        if direction.y.abs() < 1e-6 {
            return None;
        }
        let t = (height - near.y) / direction.y;
        (0.0..=1.0).contains(&t).then(|| near + direction * t)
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn screen_ray_recovers_world_point_after_resize() {
        let mut camera = Camera::new(1280, 720);
        for (width, height) in [(1280, 720), (900, 900), (2560, 1080)] {
            camera.resize(width, height);
            let world = Vec3::new(-0.1, 0.004, 0.17);
            let screen = camera.view_projection().project_point3(world);
            let hit = camera.point_at_height(screen.x, screen.y, world.y).unwrap();
            assert!(hit.distance(world) < 1e-5);
            assert!(camera.point_at_height(0.0, 0.0, 1.0).is_none());
        }
    }
}
