//! Fit a wrist, then distribute the palm's turn through the two sleeves.
//!
//! The original HM08 chain runs along each parent's local +Y. In its
//! relaxed bend, local X is approximately the elbow hinge on both arms.
//! Do not transport the roll of a different animation into this bend.

use super::*;

#[derive(Clone, Copy)]
pub(super) struct Wrist {
    pub(super) span: Vec3,
    pub(super) outer: f32,
    pub(super) hand: Quat,
    fingers: Quat,
    pub(super) pole: Vec3,
    pub(super) side: f32,
    pub(super) limit: Option<f32>,
}

#[derive(Clone, Copy)]
struct Bend {
    upper: Vec3,
    lower: Vec3,
    hinge: Vec3,
}

fn frame(x: Vec3, y: Vec3) -> Quat {
    Quat::from_mat3(&Mat3::from_cols(x, y, x.cross(y))).normalize()
}

impl Bend {
    fn hand(self) -> Quat {
        // The resting thumb points up and in towards the other hand.
        frame(self.hinge, self.lower) * Quat::from_rotation_y(-0.35)
    }

    fn rotations(self, hand: Quat, fingers: Quat) -> Option<Rotations> {
        // Remove the wrist's swing before measuring pronation about the
        // forearm. Turning the wrist alone can collapse the skin to a point
        // at the cuff. Spread the axial turn across the three joints.
        let x = Quat::from_rotation_arc(hand * Vec3::Y, self.lower) * (hand * Vec3::X);
        let roll = self.hinge.cross(x).dot(self.lower).atan2(self.hinge.dot(x));
        let turn =
            |y, weight| (frame(self.hinge, y) * Quat::from_rotation_y(roll * weight)).normalize();
        let solved = [
            turn(self.upper, 0.32),
            turn(self.lower, 0.62),
            hand,
            (hand * fingers).normalize(),
        ];
        solved.iter().all(|q| q.is_finite()).then_some(solved)
    }
}

impl Arm {
    /// In the same metric saddle frame as the glTF. The two short lengths
    /// of rolled leather sit across all four fingers, just inside the thumb.
    pub(in crate::actors) fn rein(self, chest: Transform, left: bool) -> Option<Rotations> {
        let [shoulder, elbow, wrist, _] = self.joints;
        let a = elbow.translation.distance(shoulder.translation);
        let b = wrist.translation.distance(elbow.translation);
        if a < 0.01 || b < 0.01 {
            return None;
        }
        let sign = if left { 1. } else { -1. };
        let palm = Palm::rein(left);
        let center = Vec3::new(0.291, 1.718, -sign * 0.100) * super::super::courser::SCALE;
        // The thumb points up and slightly inwards. Align the handle
        // before using the component along the fingers to set the roll.
        let axis = Vec3::new(0.05, 0.77, sign * 0.64).normalize();
        let basis = |x: Vec3, y: Vec3| frame(x, y.reject_from_normalized(x).normalize());
        let toward = Vec3::new(0.866, -0.23, sign * 0.446);
        let inverse = chest.rotation.inverse();
        let hand =
            (inverse * basis(axis, toward) * basis(palm.axis, Vec3::Y).inverse()).normalize();
        let goal = Wrist {
            span: inverse * (center - chest.translation)
                - hand * palm.center
                - shoulder.translation,
            outer: 0.99 * (a + b),
            hand,
            fingers: super::super::fitted::Model::Xingzhe.turn(left, palm.flex),
            pole: inverse * Vec3::new(0.056, -0.252, -sign * 0.045),
            side: sign,
            limit: None,
        };
        self.bend(goal, Vec3::ZERO)
    }

    fn segments(self, goal: Wrist, shift: Vec3) -> Option<Bend> {
        let [shoulder, elbow, wrist, _] = self.joints;
        let a = elbow.translation.distance(shoulder.translation);
        let b = wrist.translation.distance(elbow.translation);
        let span = goal.span + shift;
        let distance = span.length().clamp((a - b).abs() + 0.004, goal.outer);
        let axis = span.try_normalize()?;
        let along = (a * a - b * b + distance * distance) / (2. * distance);
        let radius = (a * a - along * along).max(0.).sqrt();
        let out = goal.pole.reject_from_normalized(axis).try_normalize()?;
        let out = goal.limit.map_or(out, |limit| {
            line::clear_elbow(
                out,
                axis,
                shoulder.translation + axis * along,
                radius,
                goal.side,
                limit,
            )
        });
        let upper = axis * along + out * radius;
        let lower = (axis * distance - upper).try_normalize()?;
        let upper = upper.try_normalize()?;
        Some(Bend {
            upper,
            lower,
            hinge: upper.cross(lower).try_normalize()?,
        })
    }

    pub(super) fn bend(self, goal: Wrist, shift: Vec3) -> Option<Rotations> {
        self.segments(goal, shift)?
            .rotations(goal.hand, goal.fingers)
    }

    pub(super) fn wrist(self, target: Target, item: Held, left: bool) -> Option<Wrist> {
        let [shoulder, elbow, wrist, _] = self.joints;
        let a = elbow.translation.distance(shoulder.translation);
        let b = wrist.translation.distance(elbow.translation);
        let outer = 0.972 * (a + b);
        if a < 0.01 || b < 0.01 || !outer.is_finite() || (a - b).abs() + 0.004 >= outer {
            return None;
        }
        let grip = target.point - shoulder.translation;
        let palm = Palm::new(item, left);
        let side = if left { 1. } else { -1. };
        let free = left && !item.both();
        let mut goal = Wrist {
            span: grip,
            outer,
            hand: Quat::IDENTITY,
            fingers: finger_rotation(left, if free { 0.29 } else { palm.flex }),
            pole: Vec3::new(0.55 * side, -1., -0.14),
            side,
            limit: target.elbow,
        };
        if free {
            // An empty palm follows the forearm. Its guide specifies a point,
            // without imposing the orientation of a non-existent weapon.
            goal.limit = Some(shoulder.translation.x.abs() + 0.089);
            for _ in 0..4 {
                goal.hand = self.segments(goal, Vec3::ZERO)?.hand();
                goal.span = grip - goal.hand * palm.center;
            }
            return Some(goal);
        }
        let d = target.axis;
        let p = palm.center + b * Vec3::Y;
        let local = p.reject_from_normalized(palm.axis);
        let plane = grip.reject_from_normalized(d);
        let tangent = plane.try_normalize()?;
        let basis = |u: Vec3, n: Vec3| Mat3::from_cols(u, n.cross(u), n);
        let inverse = basis(local.try_normalize()?, palm.axis).transpose();
        let orient = |u| Quat::from_mat3(&(basis(u, d) * inverse)).normalize();
        if matches!(
            item,
            Held::Weapon(WeaponClass::Qiang | WeaponClass::Tiegon) | Held::Umbrella | Held::Lantern
        ) {
            // With a straight wrist the elbow behind a long shaft sweeps a
            // circle. Intersect it with the upper arm sphere, retaining the
            // overhand or underhand branch of the original pole grip.
            let numerator = 0.5 * (grip.length_squared() + p.length_squared() - a * a)
                - grip.dot(d) * p.dot(palm.axis);
            let denom = plane.length() * local.length();
            let cos = (numerator / denom.max(1e-8)).clamp(-1., 1.);
            let branch = if matches!(item, Held::Umbrella | Held::Lantern) {
                -side
            } else {
                side
            };
            let u = cos * tangent + branch * (1. - cos * cos).max(0.).sqrt() * d.cross(tangent);
            goal.hand = orient(u);
            goal.pole = Vec3::new(side * 0.025, -0.025, 0.) - goal.hand * Vec3::Y * b;
            goal.span = grip - goal.hand * palm.center;
            return Some(goal);
        }
        // A sword or fan permits a little wrist flexion. Start below the
        // shoulder, then aim along the actual elbow-to-grip vector projected
        // perpendicular to the shaft. The point and blade line stay fixed.
        let (spread, weight) = match item {
            Held::Weapon(WeaponClass::Jian) => (0.47, 0.75),
            Held::Weapon(WeaponClass::Dadao) => {
                goal.limit = Some(shoulder.translation.x.abs() - 0.021);
                (0.67, 0.62)
            }
            _ => (0.66, 0.49),
        };
        let down = Vec3::new(side * spread, -1., -0.25);
        goal.pole = down;
        let mut direction = tangent;
        for step in 0..4 {
            goal.hand = orient(direction);
            goal.span = grip - goal.hand * palm.center;
            if step < 3 {
                let bend = self.segments(goal, Vec3::ZERO)?;
                direction = (grip - a * bend.upper)
                    .reject_from_normalized(d)
                    .normalize_or(direction);
                goal.pole = (goal.hand * Vec3::NEG_Y).lerp(down, weight);
            }
        }
        Some(goal)
    }
}
