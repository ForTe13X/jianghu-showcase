//! Project a world-space weapon onto the two measured arms, after animation.
//! All points below the conversion are in the HM08 chest frame, in metres.

use super::*;
use jianghu_sim::sim::DuelistCombatSnapshot;

impl Hand {
    pub(in crate::actors) fn opponent(
        actor: &DuelistCombatSnapshot,
        contact: Option<[i32; 3]>,
        stamp: (u64, u64),
        dt: f32,
    ) -> Self {
        let class = actor.weapon;
        Self {
            draw: Some(Draw {
                stamp,
                dt,
                held: Some(Held::Weapon(class)),
                guide: None,
            }),
            blade: WorldBlade::project(actor, contact.filter(|_| actor.in_bind)),
            wield: Some(Wield { class, stamp, dt }),
        }
    }
}

impl WorldBlade {
    pub(in crate::actors) fn measured(
        wield: Option<Wield>,
        hero: Option<&DuelistCombatSnapshot>,
        contact: Option<[i32; 3]>,
    ) -> Option<Self> {
        let actor = hero?;
        if !actor.active || actor.agent_idx != -1 || wield?.class != actor.weapon {
            return None;
        }
        Self::project(actor, contact.filter(|_| actor.in_bind))
    }

    fn project(actor: &DuelistCombatSnapshot, contact: Option<[i32; 3]>) -> Option<Self> {
        // Cancel millimetre offsets before conversion. At a distant settlement,
        // rounding both ends to world-space f32 first can shorten a blade.
        let root = actor.pos_mm;
        let relative = |at: [i32; 3]| {
            Vec3::from_array(std::array::from_fn(|i| {
                (i64::from(at[i]) - i64::from(root[i])) as f32 * 0.001
            }))
        };
        let hilt = relative(actor.blade_hilt_mm);
        let tip = relative(actor.blade_tip_mm);
        (tip.distance_squared(hilt) > 0.04).then_some(Self {
            root: Vec3::from_array(root.map(super::super::m)),
            offsets: Measure {
                line: Line { hilt, tip },
                contact: contact.map(relative),
                phase_bps: actor.attack_phase_bps,
            },
        })
    }

    pub(in crate::actors) fn in_facing(actor: &DuelistCombatSnapshot) -> Option<Line> {
        let Line { hilt, tip } = Self::project(actor, None)?.offsets.line;
        let inv = Quat::from_rotation_y(-(actor.facing_yaw_mrad as f32) * 0.001);
        Some(Line {
            hilt: inv * hilt,
            tip: inv * tip,
        })
    }

    pub(in crate::actors) fn in_chest(self, chest: GlobalTransform) -> Option<Measure> {
        let frame = chest.affine();
        if !frame.is_finite() || frame.matrix3.determinant().abs() < 1e-8 {
            return None;
        }
        let inverse = frame.matrix3.inverse();
        let offset = self.root - chest.translation();
        let local = |point| inverse * (offset + point);
        let hilt = local(self.offsets.line.hilt);
        let tip = local(self.offsets.line.tip);
        let contact = self.offsets.contact.map(local);
        (hilt.is_finite() && tip.is_finite() && contact.is_none_or(Vec3::is_finite)).then_some(
            Measure {
                line: Line { hilt, tip },
                contact,
                phase_bps: self.offsets.phase_bps,
            },
        )
    }
}

impl Line {
    pub(super) fn fit(
        self,
        weapon: WeaponClass,
        right: Arm,
        mut targets: [Target; 2],
    ) -> Option<[Target; 2]> {
        let spec = weapon_grip_spec(weapon);
        let length = self.tip.distance(self.hilt);
        let mut axis = (self.tip - self.hilt).try_normalize()?;
        let [shoulder, elbow, wrist, _] = right.joints.map(|j| j.translation);
        let width = shoulder.x.abs();
        if spec.two_handed {
            let saber = weapon == WeaponClass::Dadao;
            // Aim the midpoint. Moving each grip separately stretches the
            // shaft, especially during a parry or a change of direction.
            let station = (spec.secondary_along_blade_m - spec.primary_grip_back_m) * 0.5;
            let half = (spec.secondary_along_blade_m + spec.primary_grip_back_m) * 0.5;
            let origin = self.hilt + station * axis;
            let center;
            (center, axis) = if saber {
                // The ring saber curves towards its cutting edge. It ends
                // 32 mm off the spindle (+X in build_dadao). Aim the forged
                // point using the actual wrist roll. Repeat once to account
                // for the small change in roll introduced by that correction.
                let reach = spec.nominal_blade_len_m - station;
                let offset = socket(weapon, false).rotation * (SABER_TIP_X * Vec3::X);
                let mut fit = saber_grip(origin, self.tip, reach)?;
                for _ in 0..2 {
                    let (mid, dir) = fit;
                    let target = Target {
                        point: mid - half * dir,
                        axis: dir,
                        elbow: None,
                    };
                    let hand = right.wrist(target, Held::Weapon(weapon), false)?.hand;
                    fit = saber_grip(origin, self.tip - hand * offset, reach)?;
                }
                fit
            } else {
                pole_grip(origin, self.tip, length - station, half, width)?
            };
            targets[0] = Target {
                point: center + half * axis,
                axis: if saber { axis } else { -axis },
                elbow: (!saber).then_some(width + 0.112),
            };
            targets[1] = Target {
                point: center - half * axis,
                axis,
                elbow: (!saber).then_some(width + 0.112),
            };
        } else {
            let fan = weapon == WeaponClass::Tieshan;
            let twin = weapon == WeaponClass::Shuangbi;
            let mut guess = self.hilt - spec.primary_grip_back_m * axis;
            let mut point = guess;
            let high = weapon == WeaponClass::Jian && axis.z < 0.12 && guess.y > 0.208;
            // A flat fan hinges in the front of the palm. Allow its
            // hinge to pass the wrist, keeping the actual wrist limit
            // and the bend in the elbow in the shared arm solve.
            let reach = (shoulder.distance(elbow) + elbow.distance(wrist))
                * if fan { 1.065 } else { 1.009 };
            // Clearance behind the palm differs for the sword pommel, the
            // short dagger and the hinge of the fan. Keep the free hand's guide.
            let rear = if twin {
                0.124
            } else if fan {
                0.058
            } else {
                0.260
            };
            let coat = if twin {
                0.238
            } else if fan {
                0.196
            } else {
                0.229
            };
            let limit = if twin {
                0.088
            } else if fan {
                -0.110
            } else {
                0.104
            };
            for _ in 0..3 {
                point = guess.clamp(
                    Vec3::new(-0.472, -0.163, 0.211),
                    Vec3::new(limit, 0.615, 0.595),
                );
                point.z = point
                    .z
                    .max(if fan { 0.300 } else { 0.220 })
                    .max(coat + rear * axis.z.max(0.));
                if high {
                    point.x = point.x.min(-width - 0.051);
                }
                point = shoulder + (point - shoulder).clamp_length_max(reach);
                axis = (self.tip - point).try_normalize()?;
                axis.z = axis.z.max(if high {
                    -0.74
                } else if fan {
                    0.20
                } else {
                    0.025
                });
                if fan {
                    axis.y = axis.y.max(-0.18);
                }
                axis = axis.try_normalize()?;
                guess = point.lerp(self.tip - (length + spec.primary_grip_back_m) * axis, 0.82);
            }
            // The open fan spans 796 mm. Leave room below the
            // opening leaf for the balancing hand.
            if fan {
                let free = &mut targets[0].point;
                free.x = free.x.max(0.303);
                free.y = free.y.min(0.113);
                free.z = free.z.clamp(0.296, 0.374);
            }
            targets[1] = Target {
                point,
                axis,
                elbow: Some(width + 0.036),
            };
        }
        Some(targets)
    }
}

/// A rigid shaft puts its midpoint on the sphere of radius `reach` about
/// the tip. Correct the distance in the directions still free to move.
/// After a coordinate hits a limit, asking it for more travel only pulls
/// the displayed tip off course. At most three coordinates can saturate.
fn fit_midpoint(origin: Vec3, tip: Vec3, reach: f32, low: Vec3, high: Vec3) -> Vec3 {
    // A steep cut can ask for incompatible bounds. Find an aim between
    // those planes and enforce the physical hand limits on that aim below.
    let bounds = (low.min(high), low.max(high));
    let mut center = origin.clamp(bounds.0, bounds.1);
    for _ in 0..3 {
        let toward = tip - center;
        let error = toward.length() - reach;
        if error.abs() < 1e-6 {
            break;
        }
        let mut gradient = toward.normalize_or_zero();
        for i in 0..3 {
            let step = gradient[i] * error;
            if (center[i] <= low[i] + 1e-6 && step < 0.)
                || (center[i] >= high[i] - 1e-6 && step > 0.)
            {
                gradient[i] = 0.;
            }
        }
        // Limit the response where the line is nearly tangent to a limit.
        center += gradient * (error / gradient.length_squared().max(0.08));
        center = center.clamp(bounds.0, bounds.1);
    }
    center
}

fn saber_grip(origin: Vec3, tip: Vec3, reach: f32) -> Option<(Vec3, Vec3)> {
    // The ring pommel trails the grip midpoint by another 265 mm.
    const TAIL: f32 = 0.265;
    const CLEAR: f32 = 0.289;
    let ratio = TAIL / reach;
    let depth = ((CLEAR + ratio * tip.z) / (1. + ratio)).clamp(0.301, TAIL + CLEAR);
    let mut center = fit_midpoint(
        origin,
        tip,
        reach,
        Vec3::new(-0.116, -0.004, depth),
        Vec3::new(0.082, 0.410, depth.max(0.465)),
    );
    let axis = (tip - center)
        .try_normalize()?
        .clamp(Vec3::new(-1., -0.43, 0.115), Vec3::new(0.07, 0.98, 1.))
        .normalize();
    center.z = center.z.max(axis.z * TAIL + CLEAR);
    Some((center, axis))
}

fn pole_grip(
    origin: Vec3,
    tip: Vec3,
    reach: f32,
    half: f32,
    shoulder_width: f32,
) -> Option<(Vec3, Vec3)> {
    // Rear palm outside the shoulder, forward palm past the centre line.
    // Work back from their limits to the midpoint. For example, the
    // forward grip is center * (1 - t) + tip * t, where t = half / reach.
    let rear = shoulder_width + 0.012;
    const FRONT: f32 = 0.052;
    const HEIGHT: f32 = 0.565;
    const NEAR: f32 = 0.230;
    const FAR: f32 = 0.498;
    if half <= 0. || reach <= half {
        return None;
    }
    let t = half / reach;
    let low = Vec3::new(
        ((FRONT - t * tip.x) / (1. - t)).max(-0.092),
        0.022,
        ((NEAR + t * tip.z) / (1. + t)).max(0.283),
    );
    let high = Vec3::new(
        ((t * tip.x - rear) / (1. + t)).min(0.085),
        ((HEIGHT - t * tip.y) / (1. - t)).min(0.365),
        ((FAR - t * tip.z) / (1. - t)).min(0.427),
    );
    let mut center = fit_midpoint(origin, tip, reach, low, high);
    let mut axis = (tip - center)
        .try_normalize()?
        .clamp(Vec3::new(0.43, -0.67, -0.55), Vec3::new(1., 0.97, 0.57))
        .normalize();
    // Reserve just the lateral span needed by the two grips. A fixed
    // angle would push an overhead thrust hundreds of millimetres aside.
    let span = (rear + FRONT) / (2. * half);
    if span >= 1. {
        return None;
    }
    let depth = (1. - span * span).sqrt();
    axis.z = axis
        .z
        .clamp(-depth.min(0.478), depth.min((FAR - NEAR) / (2. * half)));
    let rise = (1. - span * span - axis.z * axis.z).max(0.).sqrt();
    axis.y = axis.y.clamp(-rise, rise);
    axis.x = (1. - axis.y * axis.y - axis.z * axis.z).max(0.).sqrt();
    center.x = center
        .x
        .min(half * axis.x - rear)
        .max(FRONT - half * axis.x);
    center.y = center.y.max(0.022).min(HEIGHT - half * axis.y);
    center.z = center.z.max(half * axis.z + NEAR).min(FAR - half * axis.z);
    Some((center, axis))
}

/// Closest shared shift inside both arms' reach. Each wrist admits a ball
/// of translations centred on minus its shoulder-to-wrist vector. Most
/// frames need no adjustment. Test each nearest point before intersecting
/// the two surfaces along a circle.
pub(super) fn common_shift(left: Wrist, right: Wrist) -> Option<Vec3> {
    let fits = |w: Wrist, shift: Vec3| (w.span + shift).length_squared() <= w.outer * w.outer;
    if fits(left, Vec3::ZERO) && fits(right, Vec3::ZERO) {
        return Some(Vec3::ZERO);
    }
    for (a, b) in [(left, right), (right, left)] {
        let shift = a.span.clamp_length_max(a.outer) - a.span;
        if fits(b, shift) || a.span == b.span && a.outer <= b.outer {
            return Some(shift);
        }
    }
    let delta = left.span - right.span;
    let distance = delta.length();
    if distance > left.outer + right.outer {
        return None;
    }
    let axis = delta.try_normalize()?;
    let along = (left.outer * left.outer - right.outer * right.outer + distance * distance)
        / (2. * distance);
    let center = axis * along - left.span;
    let radius = (left.outer * left.outer - along * along).max(0.).sqrt();
    let radial = center.reject_from_normalized(axis).normalize_or_zero();
    Some(center - radial * radius)
}

// The elbow can rotate on a circle orthogonal to the shoulder-wrist
// axis. Choose the closest point outside the fitted sleeve's side plane.
// Keep the wrist fixed and retain a little bend at the limit.
pub(super) fn clear_elbow(
    out: Vec3,
    axis: Vec3,
    base: Vec3,
    radius: f32,
    side: f32,
    limit: f32,
) -> Vec3 {
    let lateral = side * Vec3::X;
    let span = lateral.reject_from_normalized(axis);
    let Some(normal) = span.try_normalize() else {
        return out;
    };
    let required =
        ((limit - lateral.dot(base)) / (radius * span.length()).max(1e-6)).clamp(-1., 0.96);
    if out.dot(normal) >= required {
        return out;
    }
    let tangent = normal.cross(axis);
    normal * required + tangent * (1. - required * required).sqrt().copysign(out.dot(tangent))
}
