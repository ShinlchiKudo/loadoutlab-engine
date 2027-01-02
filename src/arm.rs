//! Arms: a game says where a hand is, and the engine works out where the elbow has to be.
//!
//! Shoulder, elbow and wrist are a triangle, and all three sides are known: both bones, and the way from the
//! shoulder to the wrist. Only one thing is left open: the elbow can still go around that way like the
//! handle of a bucket. So the game also says to which side it points.

use glam::{Mat3, Quat, Vec3};

use crate::motion::Pose;

/// Where the two bones of an arm lie when it reaches from `shoulder` to `wrist`: first the upper arm, then the
/// forearm. `lengths` are the lengths of both bones, and `elbow` is the direction the elbow points to.
///
/// Every bone starts at its joint and lies along its z axis; its y axis points to the outside of the bend.
/// An arm that is too short stretches as far as it can, so its end doesn't get to the wrist.
pub fn bend_arm(shoulder: Vec3, wrist: Vec3, lengths: [f32; 2], elbow: Vec3) -> [Pose; 2] {
    let [upper, fore] = lengths;
    let way = (wrist - shoulder).normalize_or(Vec3::Z);
    // Farther than both bones together is out of reach, and closer than their difference, too.
    let far = shoulder
        .distance(wrist)
        .clamp((upper - fore).abs().max(1e-6), upper + fore);
    // So far along the way the elbow is, and so far beside it (Pythagoras, in both halves of the triangle).
    let along = (upper * upper - fore * fore + far * far) / (2.0 * far);
    let beside = (upper * upper - along * along).max(0.0).sqrt();
    let out = elbow
        .reject_from_normalized(way)
        .try_normalize()
        .unwrap_or_else(|| way.any_orthonormal_vector());

    let middle = shoulder + way * along + out * beside;
    let end = shoulder + way * far;
    // Both bones bend around the same axis, like a hinge.
    let hinge = out.cross(way);
    let bone = |from: Vec3, to: Vec3| {
        let along = (to - from).normalize();
        let turn = Mat3::from_cols(hinge, along.cross(hinge), along);
        Pose {
            position: from,
            rotation: Quat::from_mat3(&turn),
        }
    };
    [bone(shoulder, middle), bone(middle, end)]
}

#[cfg(test)]
mod tests {
    use super::*;

    const SHOULDER: Vec3 = Vec3::new(0.1, 0.3, -0.5);
    const LENGTHS: [f32; 2] = [0.27, 0.24];

    /// The end of a bone.
    fn end(bone: Pose, length: f32) -> Vec3 {
        bone.position + bone.rotation * Vec3::Z * length
    }

    #[test]
    fn both_bones_keep_their_length_and_end_at_the_wrist() {
        for wrist in [
            Vec3::new(0.2, 0.05, -0.2),
            Vec3::new(-0.2, 0.1, -0.3),
            Vec3::new(0.1, 0.3, -0.45),
        ] {
            let [upper, fore] = bend_arm(SHOULDER, wrist, LENGTHS, Vec3::new(1.0, -0.5, -0.5));
            assert_eq!(upper.position, SHOULDER);
            assert!(end(upper, LENGTHS[0]).distance(fore.position) < 1e-5);
            assert!(end(fore, LENGTHS[1]).distance(wrist) < 1e-5);
        }
    }

    #[test]
    fn the_elbow_points_to_its_side() {
        let wrist = SHOULDER + Vec3::new(0.0, 0.0, 0.4);
        for side in [Vec3::X, Vec3::NEG_X, Vec3::NEG_Y] {
            let arm = bend_arm(SHOULDER, wrist, LENGTHS, side);
            let middle = (SHOULDER + wrist) / 2.0;
            assert!((arm[1].position - middle).dot(side) > 0.1);
            // Outside of the bend is the y axis of both bones.
            for bone in arm {
                assert!((bone.rotation * Vec3::Y).dot(side) > 0.5);
            }
        }
    }

    #[test]
    fn an_arm_that_is_too_short_stretches() {
        let far = SHOULDER + Vec3::new(0.0, -0.6, 0.8) * 2.0;
        let [upper, fore] = bend_arm(SHOULDER, far, LENGTHS, Vec3::X);
        assert!(upper.rotation.angle_between(fore.rotation) < 0.01);
        let reach = end(fore, LENGTHS[1]).distance(SHOULDER);
        assert!((reach - 0.51).abs() < 1e-5);
    }

    #[test]
    fn odd_places_still_give_an_arm() {
        // The wrist in the shoulder, and an elbow that points along the way.
        for (wrist, elbow) in [(SHOULDER, Vec3::X), (SHOULDER + Vec3::X * 0.3, Vec3::X)] {
            for bone in bend_arm(SHOULDER, wrist, LENGTHS, elbow) {
                assert!(bone.position.is_finite() && bone.rotation.is_normalized());
            }
        }
    }
}
