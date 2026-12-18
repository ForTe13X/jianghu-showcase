//! Footprints separate the soles. During a change of heading two
//! different soles can still put the wrapped parts of the shins
//! through one another. Swivel each knee about its own hip–ankle
//! line. Keep each hip position and the full solved boot transform.
use super::*;

// Fitted wraps stay within 70 mm of the actual shin axis, including
// their raised edges. Aim for 10 mm between them at the closest turn.
const SPAN: f32 = 0.150;
const MAX_TURN: f32 = 0.415;

#[derive(Clone, Copy)]
struct Chain {
    hip: Vec3,
    knee: Vec3,
    ankle: Vec3,
}

impl Chain {
    fn axis(self) -> Vec3 {
        (self.ankle - self.hip).normalize_or_zero()
    }

    fn turn(self, rotation: Quat) -> Self {
        Self {
            knee: self.hip + rotation * (self.knee - self.hip),
            ..self
        }
    }
}

// The closest point on the second segment may be at
// a cap. In that case project back onto the first one after clamping.
// Return the fractions from the knees down to the closest two points.
fn closest([a, b]: [Chain; 2]) -> (Vec2, Vec3) {
    let u = a.ankle - a.knee;
    let v = b.ankle - b.knee;
    let w = a.knee - b.knee;
    let (uu, vv) = (u.length_squared(), v.length_squared());
    let (uv, uw, vw) = (u.dot(v), u.dot(w), v.dot(w));
    let det = uu * vv - uv * uv;
    let start = if det > 1e-6 * uu * vv {
        ((uv * vw - vv * uw) / det).clamp(0., 1.)
    } else {
        0.
    };
    let t = ((vw + start * uv) / vv).clamp(0., 1.);
    let s = ((t * uv - uw) / uu).clamp(0., 1.);
    (Vec2::new(s, t), w + s * u - t * v)
}

fn turns(legs: [Chain; 2]) -> Option<[Quat; 2]> {
    let (mut t, mut gap) = closest(legs);
    if gap.length_squared() >= SPAN * SPAN {
        return None;
    }
    let axis = legs.map(Chain::axis);
    if axis.contains(&Vec3::ZERO) {
        return None;
    }
    let mut current = legs;
    let mut angles = Vec2::ZERO;
    let mut best = None;
    for _ in 0..3 {
        // Signed change in separation per radian. A straight leg has
        // almost no leverage. Ask the other leg for most of the turn.
        let missing = SPAN - gap.length();
        if missing <= 0.0001 {
            break;
        }
        let normal = gap.normalize_or((legs[0].hip - legs[1].hip).normalize_or_zero());
        let speed = |i: usize| axis[i].cross(current[i].knee - current[i].hip).dot(normal);
        let gradient = (Vec2::ONE - t) * Vec2::new(speed(0), -speed(1));
        let step = gradient * (missing / gradient.length_squared().max(0.045_f32.powi(2)));
        angles = (angles + step).clamp(Vec2::splat(-MAX_TURN), Vec2::splat(MAX_TURN));
        let rot = [0, 1].map(|i| Quat::from_axis_angle(axis[i], angles[i]));
        let next = [0, 1].map(|i| legs[i].turn(rot[i]));
        let (fraction, delta) = closest(next);
        if delta.length_squared() <= gap.length_squared() {
            break;
        }
        current = next;
        best = Some(rot);
        t = fraction;
        gap = delta;
    }
    best
}

// Apply a single world-space swivel to the whole leg and undo it
// at the ankle. The knee hinge and the orientation of the boot are
// unchanged. Work near the first hip to preserve millimetre precision.
fn apply(hips: Quat, pose: &mut [Quat; 3], turn: Quat) {
    let ankle = hips * pose[0] * pose[1] * pose[2];
    pose[0] = (hips.inverse() * turn * hips * pose[0]).normalize();
    pose[2] = (pose[2] * ankle.inverse() * turn.inverse() * ankle).normalize();
}

pub(super) fn separate(legs: [Leg; 2], hips: Quat, pose: &mut [[Quat; 3]; 2]) {
    let solved = [0, 1].map(|i| {
        let leg = legs[i];
        let hip = leg.hip - legs[0].hip;
        let thigh = hips * pose[i][0];
        let shin = thigh * pose[i][1];
        let knee = hip + (thigh * leg.rotations[0].inverse()) * (leg.knee - leg.hip);
        let ankle = knee + (shin * leg.rotations[1].inverse()) * (leg.ankle - leg.knee);
        Chain { hip, knee, ankle }
    });
    if let Some(rotations) = turns(solved) {
        for (leg, turn) in pose.iter_mut().zip(rotations) {
            apply(hips, leg, turn);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn opening_turn() -> [Chain; 2] {
        // A running start in the passenger review. The two ankles are
        // 248 mm apart, but the nearest points lie halfway up the shins.
        [
            Chain {
                hip: Vec3::new(0.100, -0.006, -0.051),
                knee: Vec3::new(0.223, -0.337, 0.210),
                ankle: Vec3::new(0.111, -0.728, 0.059),
            },
            Chain {
                hip: Vec3::new(-0.109, -0.003, 0.030),
                knee: Vec3::new(0.039, -0.387, 0.184),
                ankle: Vec3::new(0.175, -0.782, 0.299),
            },
        ]
    }

    #[test]
    fn linan_crossing_wraps_clear_without_displacing_a_planted_boot() {
        let legs = opening_turn();
        assert!(legs[0].ankle.distance(legs[1].ankle) > 0.24);
        let (fractions, gap) = closest(legs);
        assert!(fractions.min_element() > 0.25 && fractions.max_element() < 0.55);
        assert!(gap.length() < 0.121);
        for yaw in [0., 1.1, -2.9] {
            let hips = Quat::from_rotation_y(yaw);
            let legs = legs.map(|l| Chain {
                hip: hips * l.hip,
                knee: hips * l.knee,
                ankle: hips * l.ankle,
            });
            let rotations = turns(legs).unwrap();
            let mut corrected = legs;
            for i in 0..2 {
                let Chain { hip, knee, ankle } = legs[i];
                let mut pose = [
                    Quat::from_rotation_z(-0.32),
                    Quat::from_rotation_x(0.76),
                    Quat::from_rotation_y(-0.71),
                ];
                let thigh = hips * pose[0];
                let shin = thigh * pose[1];
                let foot = shin * pose[2];
                let a = thigh.inverse() * (knee - hip);
                let b = shin.inverse() * (ankle - knee);
                let hinge = pose[1];
                apply(hips, &mut pose, rotations[i]);
                assert_eq!(pose[1], hinge);
                let thigh = hips * pose[0];
                let shin = thigh * pose[1];
                let new_knee = hip + thigh * a;
                let new_ankle = new_knee + shin * b;
                assert!(ankle.distance(new_ankle) < 1e-6);
                assert!((foot.dot(shin * pose[2])).abs() > 0.999999);
                assert!(new_knee.distance(legs[i].turn(rotations[i]).knee) < 1e-6);
                corrected[i].knee = new_knee;
            }
            assert!(closest(corrected).1.length() > SPAN - 0.0002);
        }
    }

    #[test]
    fn linan_parallel_shins_and_extended_knees_keep_their_original_bend() {
        let leg = |x: f32| Chain {
            hip: Vec3::new(x, 0.85, 0.),
            knee: Vec3::new(x, 0.42, 0.),
            ankle: Vec3::new(x, 0., 0.),
        };
        for width in [0., 0.065, 0.18, 0.3] {
            let pair = [leg(0.), leg(width)];
            assert!((closest(pair).1.length() - width).abs() < 1e-6);
            assert!(turns(pair).is_none());
        }
        let mut legs = opening_turn();
        legs[0].hip.x += 0.3;
        legs[0].knee.x += 0.3;
        legs[0].ankle.x += 0.3;
        assert!(turns(legs).is_none());
    }
}
