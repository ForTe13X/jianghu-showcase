//! A mounted blade uses one arm history across guard, strike and recoil.
//! All positions below the world conversion are relative to the animated
//! chest in metres. Only a real two-handed grip shares a rigid shaft.

use super::*;

mod single;

#[derive(Clone, Copy)]
pub(in crate::actors) struct Wield {
    pub(in crate::actors) class: WeaponClass,
    pub(in crate::actors) stamp: (u64, u64),
    pub(in crate::actors) dt: f32,
}

#[derive(Clone, Copy)]
enum Hold {
    Together(Shaft),
    Separate(single::Independent),
}

#[derive(Clone, Copy)]
struct Shaft {
    mid: Vec3,
    rotation: Quat,
    // Signed distance from the main palm to the supporting one.
    span: f32,
}

#[derive(Clone, Copy)]
pub(super) struct Brace {
    source: Wield,
    hold: Hold,
    pose: Pair,
    raw: [Quat; 2],
    pin: [Quat; 2],
}

fn steer(old: Quat, goal: Quat, budget: f32) -> Quat {
    let angle = old.angle_between(goal);
    if angle <= budget {
        goal
    } else {
        old.slerp(goal, budget / angle).normalize()
    }
}

// Turn with the new direction before spending any of the roll allowance.
fn follow(old: Quat, goal: Quat, axis: Vec3, budget: f32) -> Quat {
    let start = (Quat::from_rotation_arc(old * axis, goal * axis) * old).normalize();
    steer(start, goal, budget)
}

// The back hand sits outside the right ribs and the forward hand
// guides the point across the body. Reserve one third of the spacing
// laterally and at most the available forearm depth along the chest Z.
// Keep the rise of the sweep, including downward follow-through.
fn pole_direction(axis: Vec3) -> Vec3 {
    let y = axis.y.clamp(-0.8, 0.92);
    let cap = (1. - 0.335_f32.powi(2) - y * y).sqrt().min(0.545);
    let z = axis.z.clamp(-cap, cap);
    Vec3::new((1. - y * y - z * z).max(0.).sqrt(), y, z)
}
impl Shaft {
    fn guide(class: WeaponClass, targets: [Target; 2], hand: Quat) -> Self {
        let [l, r] = targets;
        let spec = weapon_grip_spec(class);
        let q = (hand * socket(class, false).rotation).normalize();
        Self {
            mid: (l.point + r.point) * 0.5,
            rotation: (Quat::from_rotation_arc(q * Vec3::Y, r.axis) * q).normalize(),
            span: spec.primary_grip_back_m + spec.secondary_along_blade_m,
        }
    }

    fn performed(class: WeaponClass, arms: [Arm; 2]) -> Self {
        let item = Held::Weapon(class);
        let [left, right] =
            [0, 1].map(|i| arms[i].joints[2].transform_point(Palm::new(item, i == 0).center));
        let mut rotation = (arms[1].joints[2].rotation * socket(class, false).rotation).normalize();
        let mut axis = rotation * Vec3::Y;
        let spec = weapon_grip_spec(class);
        let span = (left - right).dot(axis).clamp(
            support_station(class) + spec.primary_grip_back_m,
            spec.secondary_along_blade_m + spec.primary_grip_back_m,
        );
        // Centre the grip between the observed midpoint and the one
        // implied by the main hand. Fit the ring or the rear shaft in
        // front of the coat before the two-arm reach projection.
        let mut mid = right + (axis * span + left - right) * 0.25;
        if class == WeaponClass::Dadao {
            mid = mid.clamp(
                Vec3::new(-0.13, -0.005, 0.341),
                Vec3::new(0.10, 0.463, 0.472),
            );
            mid.z = mid.z.max(0.213 + axis.z * 0.211);
        } else {
            // Leave room for the back of the pole and for the wrist
            // offset in the forward arm's reach.
            let forward = pole_direction(axis);
            rotation = (Quat::from_rotation_arc(axis, forward) * rotation).normalize();
            axis = forward;
            let half = axis * (0.5 * span);
            mid.x = mid.x.clamp(-0.112, 0.005).min(half.x - 0.193);
            mid.y = mid.y.max(0.115).min(0.53 - half.y.abs());
            mid.z = mid.z.max(0.261 + half.z.abs()).min(0.527 - half.z.abs());
        }
        Self {
            mid,
            rotation,
            span,
        }
    }

    // Point the blade through the sweep contact from the grip the actor
    // can actually reach this frame. Neither hand moves along the shaft.
    fn intercept(mut self, class: WeaponClass, prior: Self, point: Vec3, dt: f32) -> Self {
        let mid = prior.mid + (self.mid - prior.mid).clamp_length_max(3.3 * dt);
        let axis = prior.rotation * Vec3::Y;
        let mut delta = point - mid;
        let saber = class == WeaponClass::Dadao;
        if saber {
            let spec = weapon_grip_spec(class);
            // Forged tip offset grows from zero at the crossguard.
            let station = delta.length() + self.span * 0.5 - spec.primary_grip_back_m;
            let proportion = (station / spec.nominal_blade_len_m).clamp(0., 1.);
            delta -= prior.rotation * Vec3::X * (SABER_TIP_X * proportion);
        }
        let mut aim = delta.normalize_or(axis);
        if !saber {
            aim = pole_direction(aim);
        }
        self.rotation = (Quat::from_rotation_arc(axis, aim) * prior.rotation).normalize();
        self
    }

    fn advance(self, goal: Self, saber: bool, binding: bool, dt: f32) -> Self {
        // A round pole can roll in either hand. Spend the turn on the axis.
        // The oval pommel of the saber also carries its cutting plane.
        let rotation = if saber {
            // Reserve a quicker catch for a live bind.
            let rate = if binding { 36. } else { 31. };
            steer(self.rotation, goal.rotation, rate * dt)
        } else {
            let swing = Quat::from_rotation_arc(self.rotation * Vec3::Y, goal.rotation * Vec3::Y);
            (steer(Quat::IDENTITY, swing, 19. * dt) * self.rotation).normalize()
        };
        Self {
            mid: self.mid + (goal.mid - self.mid).clamp_length_max(3.3 * dt),
            rotation,
            span: self.span + (goal.span - self.span).clamp(-dt, dt),
        }
    }
}

impl Wield {
    fn fit(
        self,
        mut arms: [Arm; 2],
        pivots: [Transform; 2],
        prior: Option<Brace>,
        target: Option<[Target; 2]>,
        blade: Option<Measure>,
    ) -> Option<Brace> {
        let old = prior.filter(|p| {
            p.source.class == self.class
                && p.source.stamp.0 == self.stamp.0
                && p.source.stamp.1 <= self.stamp.1
        });
        let raw = pivots.map(|p| p.rotation);
        if let Some(p) = old
            && p.source.stamp == self.stamp
            && self.dt == 0.
        {
            return Some(Brace { raw, ..p });
        }
        let paired = weapon_grip_spec(self.class).two_handed;
        let shaft = paired.then(|| {
            target.map_or_else(
                || Shaft::performed(self.class, arms),
                |t| Shaft::guide(self.class, t, arms[1].joints[2].rotation),
            )
        });
        // The two clavicles may jump when the motion owner changes.
        // Re-anchor each chain without altering either bone length.
        let rate = if paired { 8. } else { 9. };
        let pin = [0, 1].map(|i| {
            let pivot = pivots[i];
            let q = old.map_or(raw[i], |p| steer(p.pin[i], raw[i], self.dt * rate));
            let from = arms[i].joints[0].translation - pivot.translation;
            let shift = q * (raw[i].inverse() * from) - from;
            for joint in &mut arms[i].joints {
                joint.translation += shift;
            }
            q
        });
        let (pose, hold) = if let Some(goal) = shaft {
            self.together(
                arms,
                old,
                goal,
                target.is_some(),
                blade.and_then(|m| m.contact),
            )?
        } else {
            self.separate(arms, pin, old, target, blade)?
        };
        Some(Brace {
            source: self,
            pose,
            hold,
            raw,
            pin,
        })
    }

    fn together(
        self,
        arms: [Arm; 2],
        old: Option<Brace>,
        mut desired: Shaft,
        guided: bool,
        contact: Option<Vec3>,
    ) -> Option<(Pair, Hold)> {
        let class = self.class;
        let dt = self.dt;
        let item = Held::Weapon(class);
        let saber = class == WeaponClass::Dadao;
        let prior = old.and_then(|p| match p.hold {
            Hold::Together(shaft) => Some(shaft),
            Hold::Separate(_) => None,
        });
        if let Some(hit) = contact {
            // A measured guard is already the separated position. Turn
            // about the current grip first. A performed cut carries
            // the grip forward even as its direction adjusts to the catch.
            let from = prior.unwrap_or(desired);
            if guided {
                desired.mid = from.mid;
            }
            desired = desired.intercept(class, from, hit, dt);
        }
        let mut shaft = prior.map_or(desired, |p| {
            p.advance(desired, saber, contact.is_some(), dt)
        });
        // Interpolation between two valid directions can approach the
        // chest more closely than either endpoint.
        if !saber {
            let direction = shaft.rotation * Vec3::Y;
            let new = pole_direction(direction);
            shaft.rotation = (Quat::from_rotation_arc(direction, new) * shaft.rotation).normalize();
        }
        let axis = shaft.rotation * Vec3::Y;
        let half = axis * (0.5 * shaft.span);
        // Close to the middle of a pole, turning alone cannot bring the
        // shaft across the incoming cut. After the angular limits, carry
        // both palms towards the remaining error with one bounded step.
        if !saber
            && guided
            && let Some(hit) = contact
        {
            let spec = weapon_grip_spec(class);
            let hilt = shaft.mid + axis * (spec.primary_grip_back_m - 0.5 * shaft.span);
            let delta = hit - hilt;
            let station = delta.dot(axis).clamp(0., spec.nominal_blade_len_m);
            let mut slide = delta - station * axis;
            // Keep the nearer hand clear of the chest.
            slide.z = slide.z.max((0.205 + half.z.abs() - shaft.mid.z).min(0.));
            shaft.mid += slide.clamp_length_max(4.80 * dt);
        }
        let points = [shaft.mid + half, shaft.mid - half];
        let wrist = |i: usize| {
            arms[i].wrist(
                Target {
                    point: points[i],
                    axis: if !saber && i == 0 { -axis } else { axis },
                    elbow: None,
                },
                item,
                i == 0,
            )
        };
        let mut goals = [wrist(0)?, wrist(1)?];
        if saber {
            let front = socket(class, false).rotation;
            let back = socket(class, true).rotation * Quat::from_rotation_y(std::f32::consts::PI);
            let natural = (goals[1].hand * front)
                .slerp(goals[0].hand * back, 0.57)
                .normalize();
            let grip = if guided {
                natural
            } else {
                steer(shaft.rotation, natural, 0.60)
            };
            shaft.rotation = prior.map_or(grip, |p| follow(p.rotation, grip, Vec3::Y, 20. * dt));
            goals[0].hand = (shaft.rotation * back.inverse()).normalize();
            goals[1].hand = (shaft.rotation * front.inverse()).normalize();
        }
        for (i, g) in goals.iter_mut().enumerate() {
            let palm = Palm::new(item, i == 0);
            if !saber && let Some(p) = old {
                g.hand = follow(p.pose[i][2], g.hand, palm.axis, 19. * dt);
            }
            g.span = points[i] - arms[i].joints[0].translation - g.hand * palm.center;
        }
        let shift = line::common_shift(goals[0], goals[1])?;
        shaft.mid += shift;
        let solve = |i: usize| {
            close_arm(
                arms[i],
                goals[i],
                shift,
                old.map(|p| p.pose[i]),
                if saber { 0.218 } else { 0.239 },
                dt,
            )
        };
        let pose = [solve(0)?, solve(1)?];
        Some((pose, Hold::Together(shaft)))
    }
}

// Favour the straight wrist, with a small outward and downward cue to
// leave room for the sleeve. The palm stays fixed as the elbow turns.
fn close_arm(
    arm: Arm,
    mut w: Wrist,
    shift: Vec3,
    prior: Option<Rotations>,
    clearance: f32,
    dt: f32,
) -> Option<Rotations> {
    let d = (w.span + shift).try_normalize()?;
    let down = Vec3::new(0.61 * w.side, -1., -0.18);
    let straight = w.hand * Vec3::NEG_Y;
    w.pole = straight
        .lerp(down, 0.22)
        .reject_from_normalized(d)
        .try_normalize()?;
    if let Some(p) = prior {
        // Carry the hinge. The projected elbow loses its
        // direction close to full extension.
        let hinge = (p[0] * Vec3::Y).cross(p[1] * Vec3::Y);
        if let Some(last) = d.cross(hinge).try_normalize() {
            let angle = last.cross(w.pole).dot(d).atan2(last.dot(w.pole));
            w.pole = Quat::from_axis_angle(d, angle.clamp(-dt * 15., dt * 15.)) * last;
        }
    }
    w.limit = Some(clearance);
    let mut pose = arm.bend(w, shift)?;
    if let Some(p) = prior {
        for k in [0, 1] {
            pose[k] = follow(p[k], pose[k], Vec3::Y, 18. * dt);
        }
    }
    Some(pose)
}

impl Reach {
    pub(in crate::actors) fn clavicles(&self) -> Option<([Quat; 2], [Quat; 2])> {
        self.brace.map(|p| (p.raw, p.pin))
    }

    pub(in crate::actors) fn mount(
        &mut self,
        input: Wield,
        arms: [Arm; 2],
        pivots: [Transform; 2],
        draw: Option<Draw>,
        measured: Option<Measure>,
    ) -> Option<(Pair, [Quat; 2])> {
        let item = Held::Weapon(input.class);
        let prior = self.brace.take();
        let guide = if let Some(d) = draw {
            if d.held != Some(item) {
                return None;
            }
            let aim = Aim::new(d.guide);
            let fallback = aim.targets(input.class);
            Some(
                measured
                    .and_then(|m| m.line.fit(input.class, arms[1], fallback))
                    .unwrap_or(fallback),
            )
        } else {
            // The battle graph owns the arc. The simulation also exposes
            // a guard line during these frames, which is a different pose.
            None
        };
        let brace = input.fit(arms, pivots, prior, guide, measured)?;
        let pose = brace.pose;
        // Release from the actual mounted pose on the next ordinary draw.
        *self = Self {
            stamp: Some(input.stamp),
            held: Some(item),
            last: Some(pose),
            wrap: item.closure(),
            brace: Some(brace),
            ..Self::default()
        };
        Some((pose, brace.pin))
    }
}
