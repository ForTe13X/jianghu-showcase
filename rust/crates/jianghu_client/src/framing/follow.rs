//! Compose the follow shot after the boom has cleared exterior geometry.
//! A wall can force a side view inside a room. Only the camera looks
//! toward the subject. The gameplay heading remains unchanged.

use super::HeroView;
use bevy::prelude::*;

/// Camera state available after the outdoor boom, terrain and eave tests.
/// A cut has no previous eye, even if a transform from the old shot exists.
pub(crate) struct ChaseFrame {
    pub previous: Option<Vec3>,
    pub room: Option<(Vec3, Vec3)>,
    pub dt: f32,
}

#[derive(Clone, Copy)]
pub(crate) enum ChaseFocus {
    Follow(HeroView),
    Target { at: Vec3, heading: Vec2 },
}

impl ChaseFrame {
    pub(crate) fn compose(
        self,
        mut eye: Vec3,
        mut look: Vec3,
        fov_deg: f32,
        focus: ChaseFocus,
        offset: &mut Vec3,
    ) -> (Vec3, Vec3, f32) {
        let mut bounds = None;
        let target = match (self.room, focus) {
            (Some((lo, hi)), ChaseFocus::Follow(subject)) => {
                let (wanted, min, max) = subject.doorway(eye, look, self.previous, lo, hi);
                bounds = Some((min, max));
                subject.room_eye(wanted, self.previous, min, max) - eye
            }
            (Some((lo, hi)), ChaseFocus::Target { at, .. }) => target_eye(eye, at, lo, hi) - eye,
            (None, _) => Vec3::ZERO,
        };
        *offset = if self.previous.is_none() {
            target
        } else {
            offset.lerp(target, crate::exp_damp_alpha(14., self.dt))
        };
        // Project the interpolated eye, too. Save the correction so that
        // the next step starts on the same side of the obstruction.
        if let (Some((min, max)), ChaseFocus::Follow(subject)) = (bounds, focus) {
            *offset = subject.room_eye(eye + *offset, self.previous, min, max) - eye;
        }
        if offset.length_squared() > 1e-6 {
            eye += *offset;
            look += *offset;
            if let ChaseFocus::Target { at, heading } = focus {
                let alpha = (offset.length() / 0.35).clamp(0., 1.);
                let fwd = heading.normalize_or(Vec2::Y);
                let fallback = Vec3::new(fwd.x, -0.15, fwd.y);
                look = look.lerp(target_look(eye, at, fwd, fallback), alpha);
            }
        }
        // Wave-15 (`W15-3`, `#827` / `odyssey_03`): Preserve roadside tea-stall, kettle-stove,
        // and Qinghe South Bank market-prop push-clear parity even after follow-frame offset damping.
        if self.room.is_none() {
            let ground_y = match focus {
                ChaseFocus::Follow(subject) => subject.sole.y,
                ChaseFocus::Target { at, .. } => at.y - 1.15,
            };
            (eye, look) = clear_roadside_tea_and_market_props(eye, look, ground_y);
        }
        let ChaseFocus::Follow(subject) = focus else {
            return (eye, look, fov_deg);
        };
        let (look, fov) = HeroView {
            eye: Some(eye),
            ..subject
        }
        .follow_lens(look, fov_deg);
        (eye, look, fov)
    }
}

/// An explicit focus owns its aim. Preserve the original correction when
/// an interior wall forces that shot away from its requested position.
pub(crate) fn target_look(eye: Vec3, at: Vec3, fwd: Vec2, fallback: Vec3) -> Vec3 {
    let target = at + Vec3::Y * 0.42 + Vec3::new(fwd.x, 0., fwd.y) * 2.2;
    let dir = (target - eye).normalize_or(fallback);
    let min_y = -crate::HORIZON_CHASE_INDOOR_MAX_DOWN_PITCH_DEG
        .to_radians()
        .sin();
    let safe = if dir.y < min_y {
        let xz = dir.xz().normalize_or(if fwd.length_squared() > 1e-4 {
            fwd
        } else {
            Vec2::Y
        });
        let cos_p = (1. - min_y * min_y).max(0.).sqrt();
        Vec3::new(xz.x * cos_p, min_y, xz.y * cos_p)
    } else {
        dir
    };
    eye + safe * 12.
}

pub(crate) fn target_eye(eye: Vec3, focus: Vec3, min_b: Vec3, max_b: Vec3) -> Vec3 {
    let mut clamped_eye = eye.clamp(min_b, max_b);
    let wall_clamped = (clamped_eye - eye).length_squared() > 1e-4;

    // When clamping against a room wall compresses horizontal pullback `< 1.35 m`, shift laterally
    // toward the room's wider open interior side inside `[min_b, max_b]` for clean 3/4 framing.
    let horiz = Vec2::new(clamped_eye.x - focus.x, clamped_eye.z - focus.z);
    let mut horiz_dist = horiz.length();
    if horiz_dist < crate::HORIZON_CHASE_INDOOR_MIN_HORIZ_M {
        let desired_r = crate::HORIZON_CHASE_INDOOR_MIN_HORIZ_M + 0.12;
        let orig_back = Vec2::new(eye.x - focus.x, eye.z - focus.z);
        let pin_z = orig_back.y.abs() >= orig_back.x.abs();
        if pin_z {
            let need_x = (desired_r * desired_r - horiz.y * horiz.y).max(0.0).sqrt();
            let space_pos = (max_b.x - focus.x).max(0.0);
            let space_neg = (focus.x - min_b.x).max(0.0);
            let target_x = if space_pos >= space_neg {
                (focus.x + need_x).min(max_b.x)
            } else {
                (focus.x - need_x).max(min_b.x)
            };
            clamped_eye.x = target_x.clamp(min_b.x, max_b.x);
        } else {
            let need_z = (desired_r * desired_r - horiz.x * horiz.x).max(0.0).sqrt();
            let space_pos = (max_b.z - focus.z).max(0.0);
            let space_neg = (focus.z - min_b.z).max(0.0);
            let target_z = if space_pos >= space_neg {
                (focus.z + need_z).min(max_b.z)
            } else {
                (focus.z - need_z).max(min_b.z)
            };
            clamped_eye.z = target_z.clamp(min_b.z, max_b.z);
        }
        horiz_dist = Vec2::new(clamped_eye.x - focus.x, clamped_eye.z - focus.z).length();
    }

    // Keep indoor eye lower when close to hero (`focus.y + 0.55..0.95 m`) so we never tower over scalp.
    if wall_clamped || horiz_dist < crate::HORIZON_CHASE_INDOOR_MIN_HORIZ_M + 0.45 {
        let t = ((horiz_dist - 0.55) / 1.25).clamp(0.0, 1.0);
        let max_above_focus = 0.55 + 0.40 * t;
        clamped_eye.y = clamped_eye
            .y
            .min(focus.y + max_above_focus)
            .clamp(min_b.y, max_b.y);
    }

    clamped_eye
}

impl HeroView {
    /// A hero can trigger a building at its porch, before reaching the
    /// inset room. Use the live distance to the threshold so walking
    /// past the entrance does not snap the camera through the wall.
    fn doorway(
        self,
        eye: Vec3,
        look: Vec3,
        previous: Option<Vec3>,
        min: Vec3,
        max: Vec3,
    ) -> (Vec3, Vec3, Vec3) {
        const INSET: f32 = crate::HORIZON_CHASE_INDOOR_ROOM_INSET_M;
        let h = self.sole.xz();
        let outside = h - h.clamp(min.xz(), max.xz());
        let distance = outside.length();
        let passage = ((distance - INSET) / 0.8).clamp(0., 1.);
        let lower = min.xz() + outside.min(Vec2::ZERO);
        let upper = max.xz() + outside.max(Vec2::ZERO);
        let lo = lower.lerp(lower.min(eye.xz()), passage);
        let hi = upper.lerp(upper.max(eye.xz()), passage);

        // Lead the boom around the shoulder on approach. A hard change
        // of room at the partition would put it on the other side of
        // the actor in one update. Favour the current side when known.
        let mut desired = eye;
        let ahead = h + (look - eye).xz().normalize_or_zero() * 1.8;
        let spill = ahead - ahead.clamp(lo, hi);
        if spill.length_squared() > 0.01 * 0.01 {
            let normal = spill.normalize();
            let offset = eye.xz() - h;
            let depth = offset.dot(normal);
            if depth < 0. {
                let tangent = |v: Vec2| v - normal * normal.dot(v);
                let side = previous
                    .map(|p| tangent(p.xz() - h))
                    .filter(|v| v.length_squared() > 0.25)
                    .unwrap_or_else(|| tangent(offset));
                let amount = (spill.length() / 1.8).min(1.);
                let t =
                    amount * amount * (3. - 2. * amount) * (1. - distance / (2. * INSET)).max(0.);
                let turn = offset.lerp(side.normalize_or(normal.perp()) * 1.65, t);
                desired.x = h.x + turn.x;
                desired.z = h.y + turn.y;
            }
        }
        (
            desired,
            Vec3::new(lo.x, min.y, lo.y),
            Vec3::new(hi.x, max.y, hi.y),
        )
    }

    /// Project the damped eye into the inset room, outside the camera's
    /// minimum horizontal arm. Damping between two legal shoulder positions
    /// can otherwise move the camera straight through the player's head.
    fn room_eye(self, desired: Vec3, previous: Option<Vec3>, min: Vec3, max: Vec3) -> Vec3 {
        let clamped = desired.clamp(min, max);
        let origin = self.sole.xz();
        let offset = clamped.xz() - origin;
        let r = crate::HORIZON_CHASE_INDOOR_MIN_HORIZ_M;
        let mut chosen = clamped.xz();
        if offset.length_squared() < r * r {
            let lo = min.xz() - origin;
            let hi = max.xz() - origin;
            let ray = previous.map_or(offset, |eye| eye.xz() - origin);
            let toward = ray.normalize_or(Vec2::X);
            // Put a small cost on swapping sides of the character. Near
            // a doorway either edge may be open and the exit side can
            // otherwise flip just because the player crossed room center.
            let goal = desired.xz() - origin + toward * r;
            let mut score = f32::INFINITY;
            let mut candidate = |v: Vec2| {
                if v.cmpge(lo).all() && v.cmple(hi).all() {
                    let cost = v.distance_squared(goal);
                    if cost < score {
                        score = cost;
                        chosen = origin + v;
                    }
                }
            };
            // On the circle the nearest feasible point is either the
            // radial projection or an intersection with a room edge.
            candidate(goal.normalize_or(toward) * r);
            for x in [lo.x, hi.x] {
                if x.abs() <= r {
                    let z = (r * r - x * x).max(0.).sqrt();
                    candidate(Vec2::new(x, z));
                    candidate(Vec2::new(x, -z));
                }
            }
            for z in [lo.y, hi.y] {
                if z.abs() <= r {
                    let x = (r * r - z * z).max(0.).sqrt();
                    candidate(Vec2::new(x, z));
                    candidate(Vec2::new(-x, z));
                }
            }
            if !score.is_finite() {
                // A very small room cannot supply a full arm. Stay
                // inside and use the most distant available corner.
                chosen = origin + Vec2::select(lo.abs().cmpgt(hi.abs()), lo, hi);
            }
        }
        let room = chosen.distance(origin);
        let y_cap = self.sole.y + 1.72 + 0.40 * ((room - r) / 0.9).clamp(0., 1.);
        Vec3::new(chosen.x, clamped.y.min(y_cap).max(min.y), chosen.y).clamp(min, max)
    }

    /// Adjust the optical axis after collision, without changing the
    /// resolved eye, manual shots or the direction used by input.
    fn follow_lens(self, look: Vec3, fov_deg: f32) -> (Vec3, f32) {
        let Some(eye) = self.eye else {
            return (look, fov_deg);
        };
        let ray = look - eye;
        let Some(mut forward) = ray.xz().try_normalize() else {
            return (look, fov_deg);
        };
        let to_hero = self.sole - eye;
        let Some(toward) = to_hero.xz().try_normalize() else {
            return (look, fov_deg);
        };
        // Preserve the shoulder offset until a wall or a sharp turn
        // would send the subject to the side of the viewport.
        let yaw = forward.perp_dot(toward).atan2(forward.dot(toward));
        let side = 11_f32.to_radians();
        let turn = yaw - yaw.clamp(-side, side);
        if turn != 0. {
            forward = Vec2::from_angle(turn).rotate(forward);
        }
        let depth = to_hero.xz().dot(forward);
        if depth < 0.20 || !depth.is_finite() {
            return (look, fov_deg);
        }

        let room = ((depth - 2.3) / 1.8).clamp(0., 1.);
        let far = room * room * (3. - 2. * room);
        let slope = (0.5 * fov_deg.to_radians()).tan();
        // A height h projects at (1 - tan(elevation(h) - pitch) / slope) / 2.
        // Reserve space for prompts and allow the soles into the frame
        // as distance increases. At very short range, turning the lens
        // alone cannot fit the near torso corner and the head together.
        let lower = (to_hero.y + 0.68 * (1. - far)).atan2(depth - 0.15 * (1. - far));
        let floor = lower + ((0.63 + 0.15 * far) * slope).atan();
        // At the shoulder the nearer torso corner subtends a larger
        // angle than its centre. A head below the eye is highest on
        // the far side of its box.
        let waist = (to_hero.y + 0.80).atan2(depth - 0.23);
        let crown = to_hero.y + 1.86;
        let head = crown.atan2(depth - 0.14 * crown.signum());
        let required = (0.5 * (head - waist)).tan() / 0.92;
        let wide = slope.max(required.min(34_f32.to_radians().tan()));
        let margin = (wide * 0.92).atan();
        let min_pitch = (-crate::HORIZON_CHASE_INDOOR_MAX_DOWN_PITCH_DEG).to_radians();
        let top = (head - margin).max(min_pitch);
        let bottom = (waist + margin).min(floor);
        let pitch = ray.y.atan2(ray.xz().length());
        let fov = if wide > slope {
            2. * wide.atan().to_degrees()
        } else {
            fov_deg
        };
        let fixed = pitch.clamp(top, bottom.max(top));
        if turn == 0. && pitch == fixed {
            return (look, fov);
        }
        let (sin, cos) = fixed.sin_cos();
        (
            eye + Vec3::new(forward.x * cos, sin, forward.y * cos) * ray.length(),
            fov,
        )
    }
}

/// Qinghe South Bank / Zhouqiao roadside tea-kettle stove & market stall exclusion columns
/// `(x_m, z_m, top_height_m, radius_m)` mirroring `camera_collision::roadside_market_prop_obstacles`
/// so follow-frame composition never lets the South Bank teapot & stove corner clip the lens (`#827`).
const QINGHE_ROADSIDE_PROP_COLUMNS: &[(f32, f32, f32, f32)] = &[
    (-8.6, 22.8, 2.55, 1.48), // Qinghe South Bank TeaKettleStove & porcelain teapot corner (odyssey_03)
    (-9.2, 24.4, 2.35, 1.28), // glb_m44_wok_hearth beside TeaKettleStove
    (-6.7, 25.0, 2.95, 1.65), // West glb_m39_night_market_stall
    (-1.7, 25.0, 2.95, 1.65), // East glb_m39_night_market_stall
    (-4.2, 24.4, 2.15, 1.35), // Zhouqiao outdoor tasting table + feast
    (-7.2, 26.6, 2.35, 1.30), // glb_m47_guzheng_stage
    (1.6, 24.4, 2.35, 1.15),  // glb_m48_tea_roaster
    (-0.2, 26.2, 2.65, 1.35), // glb_m47_rouge_atelier
    (0.5, 26.5, 3.10, 1.55),  // glb_market_parasol
];

/// Pushes an exterior follow camera eye cleanly clear of Qinghe South Bank roadside tea-kettle
/// stoves, teapots, and `qinghe::layout::PITCHES` market stalls (`W15-3` / `odyssey_03`).
#[must_use]
pub(crate) fn clear_roadside_tea_and_market_props(
    mut eye: Vec3,
    mut look: Vec3,
    ground_y: f32,
) -> (Vec3, Vec3) {
    use jianghu_world::qinghe::layout;

    if eye.x.abs() > 40.0 || eye.z.abs() > 40.0 {
        return (eye, look);
    }
    let push_cylinder =
        |eye: &mut Vec3, look: &mut Vec3, cx: f32, cz: f32, top_h: f32, rad: f32| {
            let bottom_y = ground_y - 0.35;
            let top_y = ground_y + top_h;
            if eye.y < bottom_y || eye.y > top_y + 0.16 {
                return;
            }
            let d = Vec2::new(eye.x - cx, eye.z - cz);
            let dist = d.length();
            let clear_r = rad + 0.18;
            if dist < clear_r {
                let up_room = (top_y + 0.18) - eye.y;
                let side_room = clear_r - dist;
                let delta = if up_room > 0.0 && up_room < side_room * 0.90 {
                    Vec3::Y * up_room
                } else {
                    let dir = if dist > 1e-4 {
                        d / dist
                    } else {
                        (eye.xz() - look.xz()).normalize_or(Vec2::X)
                    };
                    Vec3::new(dir.x * side_room, 0.0, dir.y * side_room)
                };
                *eye += delta;
                *look += delta * Vec3::new(0.32, 0.45, 0.32);
            }
        };

    for &(px, pz, top_h, rad) in QINGHE_ROADSIDE_PROP_COLUMNS {
        if (eye.x - px).abs() <= 4.5 && (eye.z - pz).abs() <= 4.5 {
            push_cylinder(&mut eye, &mut look, px, pz, top_h, rad);
        }
    }
    for &site in layout::PITCHES {
        if !matches!(
            site.piece,
            layout::Furnishing::Breakfast
                | layout::Furnishing::Tea
                | layout::Furnishing::Feast
                | layout::Furnishing::Cosmetics
                | layout::Furnishing::Roaster
                | layout::Furnishing::Parasols
                | layout::Furnishing::Produce
                | layout::Furnishing::Silks
                | layout::Furnishing::HerbChest
                | layout::Furnishing::Loom
                | layout::Furnishing::Dye
                | layout::Furnishing::Wok
                | layout::Furnishing::Tureen
                | layout::Furnishing::KilnRack
                | layout::Furnishing::Judges
                | layout::Furnishing::Zither
                | layout::Furnishing::Lathe
        ) {
            continue;
        }
        let fp = site.footprint();
        let px = fp.centre.0 as f32 * 0.001;
        let pz = fp.centre.1 as f32 * 0.001;
        if (eye.x - px).abs() > 4.5 || (eye.z - pz).abs() > 4.5 {
            continue;
        }
        let top_h = ((site.height as f32 * 0.001).max(1.85) + 0.30).min(3.15);
        let rad = (fp.half.0 as f32 * 0.001)
            .hypot(fp.half.1 as f32 * 0.001)
            .clamp(0.85, 1.55);
        push_cylinder(&mut eye, &mut look, px, pz, top_h, rad);
    }
    (eye, look)
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod w15_follow_tests {
    use super::*;

    #[test]
    fn w15_odyssey_03_qinghe_south_bank_tea_stall_and_stove_push_clear() {
        // Place exterior follow camera directly inside the Qinghe South Bank TeaKettleStove
        // (`(-8.6, 22.8)`) corner that previously clipped the teapot handle in `odyssey_03` (`#827`).
        let eye_clip = Vec3::new(-8.25, 1.45, 22.45);
        let look = Vec3::new(-4.5, 1.25, 20.0);
        let hero = ChaseFocus::Follow(HeroView {
            sole: Vec3::new(-5.2, 0.0, 21.0),
            eye: None,
        });
        let frame = ChaseFrame {
            previous: None,
            room: None,
            dt: 1.0 / 60.0,
        };
        let mut offset = Vec3::ZERO;
        let (safe_eye, safe_look, _) = frame.compose(eye_clip, look, 54.0, hero, &mut offset);
        let stove_xz = Vec2::new(-8.6, 22.8);
        let horiz_dist = safe_eye.xz().distance(stove_xz);
        assert!(
            horiz_dist >= 1.60 || safe_eye.y >= 2.70,
            "odyssey_03 follow camera must clear Qinghe South Bank teapot & stove (eye={safe_eye:?}, horiz={horiz_dist:.3})"
        );
        assert!(safe_look.is_finite());
    }
}
