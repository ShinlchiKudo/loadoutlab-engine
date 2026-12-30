//! Movement: where a thing is, and how it gets somewhere else over time.
//!
//! A game gives every thing that moves a `Mover` and pushes `Move`s onto it; the mover plays
//! them one after the other. The engine only does the math: what moves where is up to the game.

use std::collections::VecDeque;
use std::f32::consts::PI;

use glam::{Mat4, Quat, Vec3};

/// Where a thing is and how it is turned.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pose {
    /// Where its middle is, in meters.
    pub position: Vec3,
    /// How it is turned.
    pub rotation: Quat,
}

impl Pose {
    /// A thing at `position`, not turned.
    pub fn at(position: Vec3) -> Pose {
        Pose {
            position,
            rotation: Quat::IDENTITY,
        }
    }

    /// The same pose, turned a bit more around its own axes. Turns added one after the other
    /// work from the last one back: `turned(a).turned(b)` first turns by `b`, then by `a`.
    pub fn turned(self, rotation: Quat) -> Pose {
        Pose {
            rotation: self.rotation * rotation,
            ..self
        }
    }

    /// The transform for an `Object` in this pose.
    pub fn matrix(&self) -> Mat4 {
        Mat4::from_rotation_translation(self.rotation, self.position)
    }

    /// The pose part `t` of the way from `a` to `b` (0 is `a`, 1 is `b`): the place on a
    /// straight line, the turn on the shortest way.
    pub fn between(a: Pose, b: Pose, t: f32) -> Pose {
        Pose {
            position: a.position.lerp(b.position, t),
            rotation: a.rotation.slerp(b.rotation, t),
        }
    }
}

/// One movement: to a pose, in a number of seconds.
#[derive(Debug, Clone, PartialEq)]
pub struct Move {
    /// Where the thing is at the end.
    pub to: Pose,
    /// The poses it passes on its way there without slowing down; without any, the way is straight.
    pub way: Vec<Pose>,
    /// How long it takes, in seconds.
    pub seconds: f32,
    /// How much higher the thing is in the middle of the way, in meters: the way becomes an
    /// arc. At both ends it adds nothing.
    pub lift: f32,
}

impl Move {
    /// A movement to `to` on a straight line.
    pub fn to(to: Pose, seconds: f32) -> Move {
        Move {
            to,
            way: Vec::new(),
            seconds,
            lift: 0.0,
        }
    }

    /// The same movement, but not on a straight line: the thing passes these poses on its way and
    /// doesn't slow down there. Many poses close together make a curve.
    pub fn through(self, way: Vec<Pose>) -> Move {
        Move { way, ..self }
    }

    /// Where a thing that started at `from` is after this part of the way: 0 is the start, 1 the end.
    fn pose(&self, from: Pose, part: f32) -> Pose {
        if self.way.is_empty() {                        // Turning over on the spot has no length, so only the straight way can do it.
            return Pose::between(from, self.to, part);
        }
        let stops = || self.way.iter().chain([&self.to]);
        let mut here = from;
        let mut length = 0.0;
        for stop in stops() {
            length += here.position.distance(stop.position);
            here = *stop;
        }
        // Now the same way again, until this much of it is done.
        let mut left = part * length;
        let mut here = from;
        for stop in stops() {
            let step = here.position.distance(stop.position);
            if left < step {
                return Pose::between(here, *stop, left / step);
            }
            left -= step;
            here = *stop;
        }
        self.to
    }

    /// The same movement, `lift` meters higher in the middle.
    pub fn lifted(self, lift: f32) -> Move {
        Move { lift, ..self }
    }
}

/// Starts slowly, is fastest in the middle and stops softly: for a part `t` of the time (0 to
/// 1), the part of the way.
pub fn ease_in_out(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// A thing that moves: its pose now and the movements still to come, one after the other.
#[derive(Debug, Clone, PartialEq)]
pub struct Mover {
    /// Where the current movement started; without one, where the thing is.
    from: Pose,
    /// The movement being played, and how many of its seconds have passed.
    current: Option<(Move, f32)>,
    /// The movements after the current one.
    waiting: VecDeque<Move>,
}

impl Mover {
    /// A thing standing still in `pose`.
    pub fn new(pose: Pose) -> Mover {
        Mover {
            from: pose,
            current: None,
            waiting: VecDeque::new(),
        }
    }

    /// Adds a movement after the ones already there; it starts where they end.
    pub fn push(&mut self, next: Move) {
        if self.current.is_none() {
            self.current = Some((next, 0.0));
        } else {
            self.waiting.push_back(next);
        }
    }

    /// Lets time pass. Seconds left over at the end of a movement go on into the next one.
    pub fn update(&mut self, mut seconds: f32) {
        while let Some((current, elapsed)) = &mut self.current {
            let left = current.seconds - *elapsed;
            if seconds < left {
                *elapsed += seconds;
                return;
            }
            seconds -= left;
            self.from = current.to;
            self.current = self.waiting.pop_front().map(|next| (next, 0.0));
        }
    }

    /// Jumps to the end of the last movement.
    pub fn finish(&mut self) {
        self.from = self.end();
        self.current = None;
        self.waiting.clear();
    }

    /// Where the thing is now.
    pub fn pose(&self) -> Pose {
        let Some((current, elapsed)) = &self.current else {
            return self.from;
        };
        let part = if current.seconds > 0.0 {
            elapsed / current.seconds
        } else {
            1.0
        };
        let eased = ease_in_out(part);
        let mut pose = current.pose(self.from, eased);
        // The arc follows the eased way, so it is highest exactly halfway.
        pose.position.y += current.lift * (PI * eased).sin();
        pose
    }

    /// The transform for an `Object` where the thing is now.
    pub fn matrix(&self) -> Mat4 {
        self.pose().matrix()
    }

    /// Where the thing will be once all its movements are done.
    pub fn end(&self) -> Pose {
        let last = self
            .waiting
            .back()
            .or(self.current.as_ref().map(|(m, _)| m));
        last.map_or(self.from, |last| last.to)
    }

    /// True while a movement is being played.
    pub fn is_moving(&self) -> bool {
        self.current.is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(x: f32) -> Pose {
        Pose::at(Vec3::new(x, 0.0, 0.0))
    }

    #[test]
    fn ends_exactly_at_the_target() {
        let mut mover = Mover::new(at(0.0));
        mover.push(Move::to(at(1.0), 1.0));
        mover.update(0.5);
        assert!(mover.is_moving());
        // Halfway in time is halfway on the way: the easing is symmetric.
        assert!((mover.pose().position.x - 0.5).abs() < 1e-6);
        mover.update(0.6);
        assert!(!mover.is_moving());
        assert_eq!(mover.pose(), at(1.0));
    }

    #[test]
    fn left_over_time_goes_into_the_next_move() {
        let mut mover = Mover::new(at(0.0));
        mover.push(Move::to(at(1.0), 1.0));
        mover.push(Move::to(at(3.0), 1.0));
        mover.update(1.5);
        assert!((mover.pose().position.x - 2.0).abs() < 1e-6);
        assert_eq!(mover.end(), at(3.0));
    }

    #[test]
    fn finish_jumps_to_the_last_move() {
        let mut mover = Mover::new(at(0.0));
        mover.push(Move::to(at(1.0), 1.0));
        mover.push(Move::to(at(2.0), 1.0));
        mover.update(0.2);
        mover.finish();
        assert!(!mover.is_moving());
        assert_eq!(mover.pose(), at(2.0));
        // A new move starts from there.
        mover.push(Move::to(at(4.0), 1.0));
        mover.update(0.5);
        assert!((mover.pose().position.x - 3.0).abs() < 1e-6);
    }

    #[test]
    fn the_arc_is_highest_in_the_middle_and_flat_at_the_ends() {
        let mut mover = Mover::new(at(0.0));
        mover.push(Move::to(at(1.0), 1.0).lifted(0.1));
        assert!(mover.pose().position.y.abs() < 1e-6);
        mover.update(0.5);
        assert!((mover.pose().position.y - 0.1).abs() < 1e-6);
        mover.update(0.5);
        assert_eq!(mover.pose().position.y, 0.0);
    }

    #[test]
    fn a_way_through_other_poses_is_followed_without_stopping() {
        // One meter to the right, then three towards the player.
        let corner = at(1.0);
        let end = Pose::at(Vec3::new(1.0, 0.0, 3.0)).turned(Quat::from_rotation_y(PI / 2.0));
        let mut mover = Mover::new(at(0.0));
        mover.push(Move::to(end, 1.0).through(vec![corner]));
        // Half the time is half of all four meters, so the corner is behind it already.
        mover.update(0.5);
        let half = mover.pose();
        assert!(half.position.distance(Vec3::new(1.0, 0.0, 1.0)) < 1e-6);
        assert!(half.rotation.angle_between(corner.rotation) < PI / 4.0);
        mover.update(0.5);
        assert_eq!(mover.pose(), end);
        // The same pose twice has no length and does no harm.
        mover.push(Move::to(end, 1.0).through(vec![end]));
        mover.update(0.5);
        assert_eq!(mover.pose(), end);
    }

    #[test]
    fn a_move_without_time_is_done_at_once() {
        let mut mover = Mover::new(at(0.0));
        mover.push(Move::to(at(1.0), 0.0));
        mover.update(0.0);
        assert!(!mover.is_moving());
        assert_eq!(mover.pose(), at(1.0));
    }

    #[test]
    fn a_half_turn_goes_the_whole_way() {
        let down = Pose::at(Vec3::ZERO).turned(Quat::from_rotation_z(PI));
        let halfway = Pose::between(down, Pose::at(Vec3::ZERO), 0.5);
        // Halfway between face down and face up the card stands on its long edge: its top side
        // points to the left or to the right (which way depends on the rounding of the turn).
        let top = halfway.rotation * Vec3::Y;
        assert!(top.y.abs() < 1e-4);
        assert!(top.x.abs() > 0.9999);
    }
}
