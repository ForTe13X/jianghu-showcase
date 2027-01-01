//! The mount and rider share one saddle frame. The ground and contact
//! clocks come from the simulation. All offsets here are presentation only.
use super::{
    HorseMountVisual, compute_horse_slope_pitch_rad, m, resolve_player_render_base_y_m,
    sim_yaw_quat,
};
use bevy::prelude::*;
use jianghu_sim::{
    SimWorld,
    open_road::{CoachState, SimTradeCoach},
    sim::SimHorseMount,
};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

pub(super) const SCALE: f32 = 1.02;
const TURN: f32 = 65_536.;

#[derive(Clone, Copy, Debug)]
pub struct SeatedCavalryKinematics {
    pub gallop_env: f32,
    pub thigh_pitch_rad: f32,
    pub thigh_abduction_rad: f32,
    pub knee_flexion_rad: f32,
    pub pelvis_y_offset_m: f32,
    pub spine_pitch_rad: f32,
    pub chest_pitch_rad: f32,
    pub neck_pitch_rad: f32,
    pub head_pitch_rad: f32,
    pub turn_bank_rad: f32,
}

/// Fit to the HM08 boot soles, palms and leather seat in the shipped GLBs.
/// As the pelvis rises, unfold the knee so the stirrup stays loaded.
#[must_use]
pub fn eval_seated_cavalry_kinematics(
    gallop_phase_u16: u16,
    horse_speed_mm_s: i32,
    yaw_rate_rad_s: f32,
) -> SeatedCavalryKinematics {
    let (sin, cos) = (f32::from(gallop_phase_u16) * TAU / TURN).sin_cos();
    let env = ((horse_speed_mm_s as f32 - 300.) / 4200.).clamp(0., 1.);
    let rise = (0.015 + 0.026 * sin) * env;
    SeatedCavalryKinematics {
        gallop_env: env,
        thigh_pitch_rad: 0.922 - (2.21 + 6.9 * rise) * rise,
        thigh_abduction_rad: 0.603 - (1.54 + 3. * rise) * rise,
        knee_flexion_rad: 0.828 - (3.65 + 10.1 * rise) * rise,
        pelvis_y_offset_m: rise - 0.05,
        spine_pitch_rad: 0.125 + (0.065 + 0.015 * cos) * env,
        chest_pitch_rad: 0.065 + 0.02 * env,
        neck_pitch_rad: -0.080 - 0.032 * env,
        head_pitch_rad: -0.114,
        turn_bank_rad: (-yaw_rate_rad_s * 0.042 * env.max(0.25)).clamp(-0.18, 0.18),
    }
}

impl SeatedCavalryKinematics {
    /// Local Euler offsets. Mirror leg twist exactly. The sleeve pass
    /// solves the wrists after Bevy has animated the shoulders.
    pub(super) fn bone(self, bone: &str) -> (Vec3, Vec3) {
        let rise = self.pelvis_y_offset_m + 0.05;
        let bank = self.turn_bank_rad;
        let left = bone.ends_with("_l");
        let side = if left { 1. } else { -1. };
        let angle = match bone {
            "pelvis" => return (Vec3::Y * self.pelvis_y_offset_m, Vec3::ZERO),
            "spine" => Vec3::new(self.spine_pitch_rad, 0., 0.65 * bank),
            "chest" => Vec3::new(self.chest_pitch_rad, -0.016, 0.35 * bank),
            "neck" => Vec3::new(self.neck_pitch_rad, 0., -0.30 * bank),
            "head" => Vec3::new(self.head_pitch_rad, 0.015, -0.35 * bank),
            "thigh_l" | "thigh_r" => Vec3::new(
                self.thigh_pitch_rad,
                (-0.350 - 2.09 * rise) * side,
                self.thigh_abduction_rad * side,
            ),
            "shin_l" | "shin_r" => Vec3::new(
                -self.knee_flexion_rad,
                (0.466 + (0.14 + 8. * rise) * rise) * side,
                (0.030 + 1.54 * rise) * side,
            ),
            // Neutral arm until the fitted skin streams in. The
            // post-animation solve takes over both wrists together.
            "upper_arm_l" | "upper_arm_r" => Vec3::new(0.53, 0.12 * side, -0.51 * side),
            "forearm_l" | "forearm_r" => {
                Vec3::new(0.30 + 0.15 * self.gallop_env, -0.1 * side, -0.1 * side)
            }
            _ => Vec3::ZERO,
        };
        (Vec3::ZERO, angle)
    }
}

#[derive(Component)]
pub(crate) struct MountedBody;

#[derive(Clone, Copy, Default)]
struct Back {
    heave: f32,
    rock: f32,
}

impl Back {
    fn at(cycle: f32, amplitude: f32) -> Self {
        let a = cycle * TAU;
        Self {
            heave: 0.034 * (a - 0.18).cos() * amplitude,
            rock: 0.046 * (a - 0.4).sin() * amplitude,
        }
    }

    fn from_mount(h: &SimHorseMount) -> Self {
        Self::at(f32::from(h.gallop_phase_u16) / TURN, envelope(h))
    }

    fn frame(self) -> Transform {
        Transform::from_translation(Vec3::Y * (self.heave * SCALE))
            .with_rotation(Quat::from_rotation_z(self.rock))
    }
}

fn slope(sim: &SimWorld, h: &SimHorseMount) -> Quat {
    Quat::from_rotation_z(compute_horse_slope_pitch_rad(
        &sim.scene, h.x_mm, h.z_mm, h.yaw_u16,
    ))
}

/// The seat's origin is a measured distance above the horse's rest ground.
pub(super) fn seat_local() -> Transform {
    Transform::from_xyz(-0.012, 0.762, 0.).with_rotation(Quat::from_rotation_y(FRAC_PI_2))
}

/// A nearby enemy alone does not take the rider's hand off the reins.
pub(super) fn holding_reins(sim: &SimWorld) -> bool {
    let p = &sim.player;
    p.mounted_horse_idx.is_some()
        && p.active_activity == jianghu_core::ActivityKind::None
        && p.action_ticks == 0
        && p.guard_ticks == 0
        && !sim.deck.charging
        && p.ultimate_iframe_ticks == 0
}

pub(super) fn seat(sim: &SimWorld, h: &SimHorseMount) -> Transform {
    let frame = Transform::from_rotation(slope(sim, h)).mul_transform(Back::from_mount(h).frame());
    frame.mul_transform(seat_local())
}

/// Keep the shadow on the local ground plane. Apply vertical travel and
/// stride pitch just to the horse, around the same origin as its rider.
pub(crate) fn sync_horse_mounts(
    sim_res: Res<crate::SimRes>,
    mut roots: Query<(&HorseMountVisual, &Children, &mut Transform)>,
    mut bodies: Query<&mut Transform, (With<MountedBody>, Without<HorseMountVisual>)>,
) {
    let sim = &sim_res.0;
    for (hv, children, mut tf) in &mut roots {
        let Some(h) = sim.horse_mounts.get(hv.idx) else {
            continue;
        };
        let ridden = sim.player.mounted_horse_idx == Some(hv.idx as u8);
        let y = if ridden {
            resolve_player_render_base_y_m(sim)
        } else {
            m(sim.scene.ground_height_mm(h.x_mm, h.z_mm))
        };
        tf.translation = Vec3::new(m(h.x_mm), y, m(h.z_mm));
        tf.rotation = sim_yaw_quat(h.yaw_u16) * slope(sim, h);
        for child in children.iter() {
            let Ok(mut body) = bodies.get_mut(child) else {
                continue;
            };
            *body = if ridden {
                Back::from_mount(h)
            } else {
                Back::default()
            }
            .frame()
            .with_scale(Vec3::splat(SCALE));
        }
    }
}

// Parent-local offsets for the four links on each side. These are the
// rest centres from tools.art.courser_body (in metres). X is forward.
#[derive(Clone, Copy)]
struct Leg {
    root: Vec2,
    upper: Vec2,
    middle: Vec2,
    cannon: Vec2,
    fetlock: Vec2,
    sole: Vec2,
    front: bool,
}

const FORE: Leg = Leg {
    root: Vec2::new(0.556, 1.235),
    upper: Vec2::new(-0.214, -0.323),
    middle: Vec2::new(0.225, -0.360),
    cannon: Vec2::new(-0.056, -0.362),
    fetlock: Vec2::new(0.511, 0.190),
    sole: Vec2::new(0.586, 0.),
    front: true,
};
const HIND: Leg = Leg {
    root: Vec2::new(-0.620, 1.285),
    upper: Vec2::new(0.219, -0.364),
    middle: Vec2::new(-0.303, -0.357),
    cannon: Vec2::new(0.038, -0.363),
    fetlock: Vec2::new(-0.666, 0.201),
    sole: Vec2::new(-0.587, 0.),
    front: false,
};

#[derive(Default, Clone, Copy)]
struct Footfall {
    slide: f32,
    height: f32,
    pitch: f32,
    flex: f32,
}

fn envelope(h: &SimHorseMount) -> f32 {
    let u = (h.speed_mm_s as f32 / 3700.).clamp(0., 1.);
    u * u * (3. - 2. * u)
}

fn gallop_stride(h: &SimHorseMount) -> f32 {
    // Above 240 mm/tick phase advance is capped. Extend the stride by
    // the distance still travelled during the same contact interval.
    let max_speed =
        60. * f32::from(SimHorseMount::MAX_PHASE_STEP) / SimHorseMount::PHASE_PER_MM as f32;
    TURN / (SimHorseMount::PHASE_PER_MM as f32 * 1000. * SCALE)
        * (h.speed_mm_s as f32 / max_speed).max(1.)
}

impl Leg {
    /// During stance the sole travels backwards by the distance covered
    /// by the body. At lift-off and landing match position AND velocity.
    fn place(self, t: f32, stance: f32, stride: f32, env: f32, trot: Option<f32>) -> Footfall {
        let u = ((t - stance) / (1. - stance)).clamp(0., 1.);
        let swing = (PI * u).sin().powi(2);
        // Recover quickly at both ends of the stroke. This keeps the
        // ankle in reach without stalling the legs beside each other
        // during mid-swing. Correction and slope vanish at both ends.
        let end = 1. - 2. * u;
        let recovery = if trot.is_some() {
            3.24
        } else {
            2.5 + 9.5 * end.powi(4)
        };
        let gather = u * u * (3. - 2. * u) + recovery * (u * (1. - u)).powi(2) * end;
        let (pitch, flex, lift) = if let Some(drive) = trot {
            (
                -0.28 + 0.58 * drive,
                if self.front { -0.43 } else { 0.29 },
                0.176 + 0.172 * (1. - swing),
            )
        } else if self.front {
            (
                -0.81 - 0.54 * (TAU * u).sin(),
                -0.54,
                0.18 + 0.20 * (1. - swing),
            )
        } else {
            // Push back with the hock. A high tuck here would drive the
            // lower leg up through the silhouette of the haunch.
            (
                -0.59 - 0.53 * (TAU * u).sin(),
                0.025,
                0.113 + 0.10 * (1. - swing),
            )
        };
        let pitch = pitch * swing * env;
        Footfall {
            slide: stride * (stance * 0.5 - t + gather) * env,
            height: (swing * lift + 0.104 * pitch.sin().abs()) * env,
            pitch,
            flex: flex * swing * env,
        }
    }

    /// The cannon turns with the upper link plus flexion, so their
    /// vectors can be added. Solve the remaining triangle in the
    /// sagittal plane, then undo each parent's absolute rotation.
    fn solve(self, foot: Footfall, back: Back) -> [f32; 4] {
        let target = self.sole + Vec2::new(foot.slide, foot.height - back.heave);
        let ankle = target - Vec2::from_angle(foot.pitch).rotate(self.sole - self.fetlock);
        let goal = Vec2::from_angle(-back.rock).rotate(ankle) - self.root;
        let long = self.upper + Vec2::from_angle(foot.flex).rotate(self.cannon);
        let a = long.length();
        let b = self.middle.length();
        let cos = (goal.length_squared() - a * a - b * b) / (2. * a * b);
        let bend = cos.clamp(-1., 1.).acos() * if self.front { 1. } else { -1. };
        let base = goal.to_angle() - (b * bend.sin()).atan2(a + b * bend.cos());
        let upper = base - long.to_angle();
        let middle = base + bend - self.middle.to_angle();
        let cannon = upper + foot.flex;
        [
            upper,
            middle - upper,
            cannon - middle,
            foot.pitch - back.rock - cannon,
        ]
    }
}

fn part(leg: usize, joint: usize) -> usize {
    if joint == 0 { leg } else { 5 + leg * 3 + joint }
}

pub(super) fn joint_index(name: &str) -> Option<u8> {
    match name {
        "neck_head" => Some(4),
        "tail" => Some(5),
        _ => {
            let (link, side) = name.split_once('_')?;
            let leg = match side {
                "fl" => 0,
                "fr" => 1,
                "bl" => 2,
                "br" => 3,
                _ => return None,
            };
            let joint = match link {
                "leg" => 0,
                "forearm" => 1,
                "cannon" => 2,
                "pastern" => 3,
                _ => return None,
            };
            Some(part(leg, joint) as u8)
        }
    }
}

/// The wheel wraps after one turn. A diagonal has to finish an integer
/// number of cycles there or it reverses suddenly at the seam.
fn trot_cycle(wheel: u16, leg: u8) -> f32 {
    let offset = if matches!(leg, 1 | 2) { 0.5 } else { 0. };
    (f32::from(wheel) / TURN + offset).fract()
}

pub(super) fn eval_coach_draft_horse_limb_delta(
    wheel_phase_u16: u16,
    part: u8,
    coach_id: u8,
) -> Quat {
    let phase = TAU * trot_cycle(wheel_phase_u16, part);
    match part {
        0..=3 => Quat::from_rotation_z(phase.sin() * 0.44),
        4 => Quat::from_rotation_z((phase * 2.).cos() * 0.09 - 0.06),
        _ => Quat::from_euler(
            EulerRot::XYZ,
            0.,
            (phase + f32::from(coach_id)).sin() * 0.18,
            -0.16,
        ),
    }
}

#[derive(Clone)]
struct Pose([Quat; 18]);

impl Pose {
    fn stand(time: f32, idx: usize) -> Self {
        let mut p = Self([Quat::IDENTITY; 18]);
        let seed = idx as f32;
        p.0[4] = Quat::from_euler(
            EulerRot::XYZ,
            0.,
            (time * 0.75 + seed).sin() * 0.11,
            (time * 1.35 + seed).sin() * 0.072 - 0.044,
        );
        p.0[5] = Quat::from_euler(EulerRot::XYZ, 0., (time * 2.6 + seed).sin() * 0.25, -0.045);
        p
    }

    fn leg(&mut self, leg: usize, deltas: [f32; 4]) {
        for (joint, angle) in deltas.into_iter().enumerate() {
            self.0[part(leg, joint)] = Quat::from_rotation_z(angle);
        }
    }

    fn mount(h: &SimHorseMount, time: f32, idx: usize, ridden: bool) -> Self {
        let mut out = Self::stand(time, idx);
        if !ridden || h.speed_mm_s == 0 {
            return out;
        }
        let env = envelope(h);
        let phase = TAU * f32::from(h.gallop_phase_u16) / TURN;
        let back = Back::from_mount(h);
        let stride = gallop_stride(h);
        for (i, contact) in SimHorseMount::HOOF_CONTACT.into_iter().enumerate() {
            let leg = if i < 2 { FORE } else { HIND };
            let t = f32::from(h.gallop_phase_u16.wrapping_sub(contact)) / TURN;
            let stance = f32::from(SimHorseMount::HOOF_STANCE[i]) / TURN;
            let foot = leg.place(t, stance, stride, env, None);
            out.leg(i, leg.solve(foot, back));
        }
        out.0[4] = out.0[4].slerp(Quat::from_rotation_z(0.09 * phase.sin() - 0.08), env);
        out.0[5] = out.0[5].slerp(
            Quat::from_euler(
                EulerRot::XYZ,
                0.,
                (time * 9. + idx as f32).sin() * 0.17,
                -0.46 - 0.052 * phase.cos(),
            ),
            env,
        );
        out
    }

    fn coach(c: &SimTradeCoach, time: f32) -> Self {
        let mut out = Self::stand(time, usize::from(c.id));
        if c.state != CoachState::Rolling {
            return out;
        }
        let wheel = c.wheel_phase_u16;
        let stride = (c.speed_mm_s / 60).max(16) as f32 * TURN / (1380. * 1000. * 0.92);
        for i in 0..4u8 {
            let leg = if i < 2 { FORE } else { HIND };
            let driver = eval_coach_draft_horse_limb_delta(wheel, i, c.id);
            let foot = leg.place(
                trot_cycle(wheel, i),
                0.34,
                stride,
                1.,
                Some(driver.to_scaled_axis().z),
            );
            out.leg(usize::from(i), leg.solve(foot, Back::default()));
        }
        out.0[4] = eval_coach_draft_horse_limb_delta(wheel, 4, c.id);
        out.0[5] = eval_coach_draft_horse_limb_delta(wheel, 5, c.id);
        out
    }
}

/// Reuse the local vectors after streaming. Solve once per animal even
/// when eighteen joint entities are interleaved in the ECS query.
#[derive(Default)]
pub(crate) struct Herd {
    ridden: Vec<Pose>,
    draft: Vec<Pose>,
}

impl Herd {
    pub(super) fn sample(&mut self, sim: &SimWorld, t: f32) {
        self.ridden.clear();
        self.draft.clear();
        self.ridden.extend(
            sim.horse_mounts
                .iter()
                .enumerate()
                .map(|(i, h)| Pose::mount(h, t, i, sim.player.mounted_horse_idx == Some(i as u8))),
        );
        self.draft
            .extend(sim.open_road.coaches.iter().map(|c| Pose::coach(c, t)));
    }
    pub(super) fn ridden(&self, id: usize, code: u8) -> Option<Quat> {
        self.ridden.get(id)?.0.get(usize::from(code)).copied()
    }
    pub(super) fn draft(&self, id: u8, code: u8) -> Option<Quat> {
        self.draft
            .get(usize::from(id))?
            .0
            .get(usize::from(code))
            .copied()
    }
}

// The six mount spawns share the embedded bay PBR maps. Give each coat
// one instance after KTX2 substitution. The coach team and yard horses
// retain the source, as do the mane, reins, brass and brocade.
type CoatPalette = [Option<(AssetId<StandardMaterial>, Handle<StandardMaterial>)>; 3];

#[allow(clippy::type_complexity)]
pub(crate) fn paint_mounts(
    sim: Res<crate::SimRes>,
    mut palette: Local<CoatPalette>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    parents: Query<&ChildOf>,
    owners: Query<&HorseMountVisual>,
    mut parts: Query<
        (
            &ChildOf,
            &bevy::gltf::GltfMaterialName,
            &mut MeshMaterial3d<StandardMaterial>,
        ),
        Added<MeshMaterial3d<StandardMaterial>>,
    >,
) {
    for (parent, name, mut handle) in &mut parts {
        if name.0 != "horse_coat" {
            continue;
        }
        let Some(spawn) = std::iter::once(parent.parent())
            .chain(parents.iter_ancestors(parent.parent()))
            .find_map(|e| owners.get(e).ok())
        else {
            continue;
        };
        let Some(h) = sim.0.horse_mounts.get(spawn.idx) else {
            continue;
        };
        let tint = match h.coat_style {
            1 => Vec3::new(4.32, 12.5, 31.2),
            2 => Vec3::new(0.152, 0.44, 1.12),
            3 => Vec3::new(2.45, 3.82, 3.37),
            _ => continue,
        };
        let slot = &mut palette[usize::from(h.coat_style) - 1];
        let id = handle.id();
        if let Some((source, clone)) = slot
            && *source == id
        {
            handle.0 = clone.clone();
            continue;
        }
        let Some(mut coat) = materials.get(id).cloned() else {
            continue;
        };
        let base = coat.base_color.to_linear();
        coat.base_color = Color::linear_rgba(
            base.red * tint.x,
            base.green * tint.y,
            base.blue * tint.z,
            base.alpha,
        );
        let painted = materials.add(coat);
        *slot = Some((id, painted.clone()));
        handle.0 = painted;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        SimRes,
        actors::{CreatureLimbOwner, CreatureLimbPivot, sync_articulated_npc_and_creature_limbs},
    };
    use std::path::Path;

    fn town() -> SimWorld {
        SimWorld::new(66, 32, 8, &jianghu_core::ContentRegistry::default())
    }

    // Read the rest transforms out of the delivered skin. A test based on
    // the same link lengths as the solver could pass with the wrong GLB.
    fn read_legs() -> [[Vec3; 4]; 4] {
        let path =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/models/song_warhorse.glb");
        let glb = std::fs::read(path).unwrap();
        let size = u32::from_le_bytes(glb[12..16].try_into().unwrap()) as usize;
        let g: serde_json::Value = serde_json::from_slice(&glb[20..20 + size]).unwrap();
        let nodes = g["nodes"].as_array().unwrap();
        let mut seen = [false; 18];
        let mut pos = [Vec3::ZERO; 18];
        for node in nodes {
            if let Some(idx) = joint_index(node["name"].as_str().unwrap()) {
                let k = usize::from(idx);
                assert!(!seen[k]);
                seen[k] = true;
                pos[k] =
                    Vec3::from_array(serde_json::from_value(node["translation"].clone()).unwrap());
            }
        }
        assert!(seen.into_iter().all(|x| x));
        std::array::from_fn(|i| std::array::from_fn(|j| pos[part(i, j)]))
    }

    fn footprint(leg: usize, links: &[Vec3; 4], pose: &Pose, back: Back) -> (Vec3, Quat) {
        let mut r = Quat::from_rotation_z(back.rock);
        let mut p = Vec3::Y * back.heave;
        let mut rest = Vec3::ZERO;
        for (j, tr) in links.iter().enumerate() {
            p += r * *tr;
            rest += *tr;
            r *= pose.0[part(leg, j)];
        }
        let sole = Vec3::new(if leg < 2 { 0.586 } else { -0.587 }, 0., rest.z);
        (p + r * (sole - rest) - sole, r)
    }

    #[test]
    fn flat_ground_contact_survives_stride_wrap_and_high_speed_cap() {
        let links = read_legs();
        let mut sim = town();
        let h = &mut sim.horse_mounts[0];
        for speed in [0, 3700, 11700, 14400, 16480, 16620] {
            h.speed_mm_s = speed;
            for phase in (0..=u16::MAX).step_by(125) {
                h.gallop_phase_u16 = phase;
                let pose = Pose::mount(h, 2., 0, true);
                let back = Back::from_mount(h);
                for (i, link) in links.iter().enumerate() {
                    let t = f32::from(phase.wrapping_sub(SimHorseMount::HOOF_CONTACT[i])) / TURN;
                    let stance = f32::from(SimHorseMount::HOOF_STANCE[i]) / TURN;
                    // A correct sole can still hide a folded hock or a
                    // forearm turned upward. Check the GLB links in motion.
                    let above =
                        Quat::from_rotation_z(back.rock) * pose.0[part(i, 0)] * pose.0[part(i, 1)];
                    let middle = above * link[2].normalize();
                    let cannon = above * pose.0[part(i, 2)] * link[3].normalize();
                    let bend = middle.dot(cannon);
                    assert!(
                        middle.y < -0.16 && bend > if i < 2 { -0.30 } else { 0. },
                        "folded leg {i} phase {phase} speed {speed} slope {} bend {bend}",
                        middle.y
                    );
                    let (delta, rot) = footprint(i, link, &pose, back);
                    assert!(
                        delta.y >= -0.00001 && delta.z.abs() < 0.00001,
                        "{speed} {phase} {i} {delta:?}"
                    );
                    if speed == 0 || t <= stance {
                        let travel = speed as f32 / 60_000.;
                        let duration = TURN / (speed as f32 * 0.25).clamp(1., 3600.);
                        let advance = if speed == 0 {
                            0.
                        } else {
                            duration * travel * (stance * 0.5 - t)
                        };
                        assert!(
                            (delta * SCALE - Vec3::X * advance).length() < 0.00001,
                            "plant {i} phase {phase} speed {speed} {delta:?} vs {advance}"
                        );
                        assert!((rot * Vec3::Y - Vec3::Y).length() < 0.00001);
                    }
                }
            }
        }
    }

    #[test]
    fn diagonal_trot_returns_to_the_same_pose_without_a_half_cycle_cut() {
        let links = read_legs();
        let mut sim = town();
        for c in &mut sim.open_road.coaches {
            c.state = CoachState::Rolling;
            c.wheel_phase_u16 = u16::MAX;
            let prev = Pose::coach(c, 0.);
            c.wheel_phase_u16 = 0;
            let next = Pose::coach(c, 0.);
            for (a, b) in prev.0.into_iter().zip(next.0) {
                assert!(a.angle_between(b) < 0.003);
            }
            for w in (0..=u16::MAX).step_by(383) {
                c.wheel_phase_u16 = w;
                let pose = Pose::coach(c, 2.);
                for (i, link) in links.iter().enumerate() {
                    let t = trot_cycle(w, i as u8);
                    let (p, r) = footprint(i, link, &pose, Back::default());
                    assert!(p.y >= -0.00001);
                    if t <= 0.34 {
                        let stride = TURN / 1380. * (c.speed_mm_s / 60) as f32 * 0.001;
                        assert!((p * 0.92 - Vec3::X * (stride * (0.17 - t))).length() < 0.00001);
                        assert!((r * Vec3::Y - Vec3::Y).length() < 0.00001);
                    }
                }
            }
        }
    }

    #[test]
    fn shared_frame_keeps_a_turning_rider_in_the_saddle() {
        let mut sim = town();
        sim.player.mounted_horse_idx = Some(0);
        let h = &mut sim.horse_mounts[0];
        h.yaw_u16 = 9_331;
        h.speed_mm_s = 11700;
        h.gallop_phase_u16 = 27_112;
        let mut app = App::new();
        app.insert_resource(SimRes(sim)).add_systems(
            Update,
            (sync_horse_mounts, sync_articulated_npc_and_creature_limbs).chain(),
        );
        let root = app
            .world_mut()
            .spawn((HorseMountVisual { idx: 0 }, Transform::IDENTITY))
            .id();
        let body = app
            .world_mut()
            .spawn((MountedBody, Transform::IDENTITY, ChildOf(root)))
            .id();
        let mut parent = body;
        for name in ["leg_fl", "forearm_fl", "cannon_fl", "pastern_fl"] {
            parent = app
                .world_mut()
                .spawn((Name::new(name), Transform::IDENTITY, ChildOf(parent)))
                .id();
        }
        app.update();
        app.update();
        let pivot = app.world().get::<CreatureLimbPivot>(parent).unwrap();
        assert_eq!(pivot.owner, CreatureLimbOwner::HorseMount(0));
        assert_eq!(pivot.part, 8);
        let tf = |e| *app.world().get::<Transform>(e).unwrap();
        assert!(tf(parent).rotation.angle_between(Quat::IDENTITY) > 0.01);
        let sim = &app.world().resource::<SimRes>().0;
        let h = &sim.horse_mounts[0];
        let seat = seat(sim, h);
        let hero = Transform::from_xyz(m(h.x_mm), resolve_player_render_base_y_m(sim), m(h.z_mm))
            .with_rotation(sim_yaw_quat(h.yaw_u16));
        let saddle = tf(root).mul_transform(tf(body));
        let rider = hero.mul_transform(seat);
        let origin = saddle.transform_point(Vec3::new(-0.012, 0.762, 0.) / SCALE);
        assert!((origin - rider.translation).length() < 0.00005);
        assert!((saddle.rotation * Vec3::X - rider.rotation * Vec3::Z).length() < 0.00001);
    }

    #[test]
    fn paired_dapples_share_one_material_without_recolouring_the_team() {
        use bevy::gltf::GltfMaterialName;
        let mut sim = town();
        sim.horse_mounts[0].coat_style = 1;
        sim.horse_mounts[1].coat_style = 1;
        let mut store = Assets::<StandardMaterial>::default();
        let bay = store.add(StandardMaterial::default());
        let mut app = App::new();
        app.insert_resource(SimRes(sim))
            .insert_resource(store)
            .add_systems(Update, paint_mounts);
        let [a, b, team] = [0, 1, 2].map(|idx| {
            let root = app.world_mut().spawn_empty().id();
            if idx < 2 {
                app.world_mut()
                    .entity_mut(root)
                    .insert(HorseMountVisual { idx });
            }
            let mesh = app.world_mut().spawn(ChildOf(root)).id();
            app.world_mut()
                .spawn((
                    ChildOf(mesh),
                    MeshMaterial3d(bay.clone()),
                    GltfMaterialName("horse_coat".into()),
                ))
                .id()
        });
        app.update();
        let handle = |e| {
            &app.world()
                .get::<MeshMaterial3d<StandardMaterial>>(e)
                .unwrap()
                .0
        };
        assert_eq!(handle(a), handle(b));
        assert_eq!(handle(team), &bay);
        assert_ne!(handle(a), &bay);
        let materials = app.world().resource::<Assets<StandardMaterial>>();
        assert_eq!(materials.len(), 2);
        assert_eq!(materials.get(&bay).unwrap().base_color, Color::WHITE);
        assert!(materials.get(handle(a)).unwrap().base_color.to_linear().red > 4.);
    }
}
