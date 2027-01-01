//! The sword, fan and twin blades do not share a support hand. Keep the
//! performed palm paths through a cut, then let a short weapon come back
//! to guard as the torso recovers. A contact may arrive in either phase.

use super::*;

#[derive(Clone, Copy)]
pub(super) struct Independent {
    last: [Option<Target>; 2],
    settle: f32,
}

impl Target {
    fn performed(arm: Arm, palm: Palm) -> Self {
        let hand = arm.joints[2];
        Self {
            point: hand.transform_point(palm.center),
            axis: hand.rotation * palm.axis,
            elbow: None,
        }
    }

    fn independent(
        mut self,
        class: WeaponClass,
        arm: Arm,
        left: bool,
        tracking: Option<Measure>,
    ) -> Option<Self> {
        let spec = weapon_grip_spec(class);
        let back = spec.primary_grip_back_m;
        let [shoulder, elbow, wrist, _] = arm.joints.map(|j| j.translation);
        if let Some(m) = tracking {
            self.axis = (m.line.tip - m.line.hilt).try_normalize()?;
            self.point = m.line.hilt - back * self.axis;
        }
        // Leave room for the rolled cuff. A cross-body cut can take
        // the palm beyond the sternum without bringing it into the coat.
        let side = if left { 1. } else { -1. };
        self.point.z = self.point.z.max(0.284);
        self.point.x = side * (side * self.point.x).max(-0.14);
        let reach = 1.01 * (shoulder.distance(elbow) + elbow.distance(wrist));
        self.point = shoulder + (self.point - shoulder).clamp_length_max(reach);
        self.axis = if let Some(m) = tracking {
            (m.contact.unwrap_or(m.line.tip) - self.point).try_normalize()?
        } else {
            // Permit backswing outside the silhouette. Keep the point
            // forward when the arm crosses the centre of the chest.
            let outside = (self.point.x.abs() - 0.26).max(0.);
            let depth = 0.17 - self.point.z - outside;
            self.axis.z = self.axis.z.max(depth / (spec.nominal_blade_len_m + back));
            self.axis.try_normalize()?
        };
        self.elbow = Some(0.23);
        Some(self)
    }

    fn advance(mut self, previous: Self, contact: Option<Vec3>, dt: f32) -> Self {
        self.point = previous.point + (self.point - previous.point).clamp_length_max(5.4 * dt);
        // Aim again from the moving palm. A short blade is especially
        // sensitive to aiming from next frame's grip at the end of a cut.
        let rate = if let Some(p) = contact {
            self.axis = (p - self.point).normalize_or(self.axis);
            47.
        } else {
            28.
        };
        let swing = Quat::from_rotation_arc(previous.axis, self.axis);
        self.axis = (steer(Quat::IDENTITY, swing, rate * dt) * previous.axis).normalize();
        self
    }

    fn fit_arm(
        self,
        arm: Arm,
        item: Held,
        left: bool,
        prior: Option<Rotations>,
        dt: f32,
    ) -> Option<Rotations> {
        let mut wrist = arm.wrist(self, item, left)?;
        if let Some(last) = prior {
            let palm = Palm::new(item, left);
            wrist.hand = follow(last[2], wrist.hand, palm.axis, 19. * dt);
            wrist.span = self.point - arm.joints[0].translation - wrist.hand * palm.center;
        }
        close_arm(arm, wrist, Vec3::ZERO, prior, 0.25, dt)
    }
}

// Constrain flexion without removing pronation around the forearm.
fn wrist_limit(q: Quat) -> Quat {
    let y = q * Vec3::Y;
    let excess = y.angle_between(Vec3::Y) - 1.21;
    if excess <= 0. {
        return q;
    }
    let straighten = Quat::from_rotation_arc(y, Vec3::Y);
    (steer(Quat::IDENTITY, straighten, excess) * q).normalize()
}

// Bound the turns relative to each parent. A small turn in the chest
// frame can still hide a half-turn under the sleeve when the elbow rolls.
fn approach(goal: Rotations, pin: Quat, prior: Option<(Rotations, Quat)>, dt: f32) -> Rotations {
    let mut result = goal;
    let mut parent = pin;
    for (i, rate) in [29., 34., 40.].into_iter().enumerate() {
        let mut local = (parent.inverse() * goal[i]).normalize();
        if i == 2 {
            local = wrist_limit(local);
        }
        if let Some((last, base)) = prior {
            let previous = if i == 0 { base } else { last[i - 1] };
            local = steer((previous.inverse() * last[i]).normalize(), local, dt * rate);
            if i == 2 {
                local = wrist_limit(local);
            }
        }
        parent = (parent * local).normalize();
        result[i] = parent;
    }
    result[3] = (parent * goal[2].inverse() * goal[3]).normalize();
    result
}

impl Wield {
    pub(super) fn separate(
        self,
        arms: [Arm; 2],
        pin: [Quat; 2],
        old: Option<Brace>,
        guide: Option<[Target; 2]>,
        blade: Option<Measure>,
    ) -> Option<(Pair, Hold)> {
        let prior = old.and_then(|b| match b.hold {
            Hold::Separate(state) => Some(state),
            Hold::Together(_) => None,
        });
        let class = self.class;
        let item = Held::Weapon(class);
        let dt = self.dt;
        // The fan and daggers are short enough to turn back inside the
        // follow-through. Let the long sword finish its arc. Hold the
        // measured rail for an eighth of a second after a catch.
        let short = matches!(class, WeaponClass::Tieshan | WeaponClass::Shuangbi);
        let settle = if blade.is_some_and(|m| m.contact.is_some() || (short && m.phase_bps >= 5600))
        {
            0.125
        } else {
            prior.map_or(0., |p| (p.settle - dt).max(0.))
        };
        let mut pose = arms.map(Arm::rotations);
        let mut last = [None; 2];
        for (i, arm) in arms.into_iter().enumerate() {
            let left = i == 0;
            if left && !class.dual_wield() {
                if let Some([free, _]) = guide {
                    pose[i] = arm.bend(arm.wrist(free, item, true)?, Vec3::ZERO)?;
                }
            } else {
                let tracking = blade.filter(|_| !left && settle > 0.);
                let source = guide.map_or_else(
                    || Target::performed(arm, Palm::new(item, left)),
                    |pair| pair[i],
                );
                let mut goal = source.independent(class, arm, left, tracking)?;
                if let Some(before) = prior.and_then(|p| p.last[i]) {
                    goal = goal.advance(before, tracking.and_then(|m| m.contact), dt);
                }
                last[i] = Some(goal);
                pose[i] = goal.fit_arm(arm, item, left, old.map(|p| p.pose[i]), dt)?;
            }
            pose[i] = approach(pose[i], pin[i], old.map(|p| (p.pose[i], p.pin[i])), dt);
        }
        Some((pose, Hold::Separate(Independent { last, settle })))
    }
}
