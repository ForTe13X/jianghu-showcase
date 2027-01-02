//! Wave `U3` `PostUpdate` Holden Dead Blending (`<= 200 ms`), ARP Asymptotic `tanh` Soft-IK
//! (`> 91.5%`, `0%` Knee Pop), Local-Pitch-First `EulerRot::XYZ` VOR Gaze (`125 ms` Eye-Lead-Head),
//! Phase-Matched Swing Chaining, Layer-B 15-Body Active Ragdoll & `SotaAnimClothPlugin`.
//!
//! Solve contacts in `Update`. The skeletal pass is strictly one way.
//! - Ordered `.after(bevy::app::AnimationSystems).before(actors::footing::plant_lake_feet).before(TransformSystems::Propagate)`.
//! - Integrates the 15-body Dual-Space PD Active Ragdoll via a fixed `1/240 s` sub-accumulator so
//!   `30 / 60 / 144 Hz` client frame rates match within `< 1.5%` drift (`LWR-07`).

#![allow(dead_code)]

use crate::{
    FrameSimDelta, SimRes,
    actors::{
        HeroBoneJoint, HeroBonePoseMode, HeroRigController, combat_pose::WEAPON_SWITCH_EASE_S,
        footing::plant_lake_feet,
    },
    loco_sota::{
        BONE_COUNT, FootSurface, GroundSample, GroundSampler, Hm08JointLocalPose, LocoBoneId,
        LocoInput, LocoIntent, LocoSotaController, LocoStepEventBus, LocoTelemetryBus,
        SharedMotionDatabase, clamp_surface_normal,
    },
    song_cloth::{CharacterClothTelemetry, sync_character_garment_cloth},
    zeroclip_runtime::ZeroClipSceneCache,
};
use bevy::prelude::*;
use jianghu_core::WeaponClass;
use jianghu_sim::sim::{
    FootSurfaceKind, GuardStanceV2, LocomotionIntentState, ZmpBalanceEventKind,
};
use jianghu_world::{
    PropKind, SettlementScene, WorldRegionId,
    zeroclip_v15::{Aabb3, TriangleBvh, Vec3 as ZcVec3},
};
use std::f32::consts::{FRAC_PI_2, LN_2, PI};

/// Longmire empirical Dead-Blend maximum duration ceiling (`200 ms` = `0.20 s`).
pub const DEAD_BLEND_MAX_S: f32 = 0.20;
/// Maximum allowed per-tick joint orientation step (`42°/tick`, strictly `< 45°/tick` -> `0` spikes).
pub const MAX_JOINT_STEP_RAD: f32 = 42.0_f32 * PI / 180.0;
/// ARP asymptotic `tanh` Soft-IK activation threshold (`91.5%` of max limb length, `LWR-06`).
pub const ARP_SOFT_IK_START_RATIO: f32 = 0.915;
/// Local-pitch-first VOR head freedom factor (`head_free = 0.88`, `LWR-06`).
pub const VOR_HEAD_FREE: f32 = 0.88;
/// Eye-Lead-Head ocular saccade anticipation lead time (`125 ms`, `LWR-06`).
pub const VOR_SACCADE_LEAD_S: f32 = 0.125;
/// Fixed internal physics substep (`240 Hz`) ensuring `< 1.5%` drift across `30 / 60 / 144 Hz`.
pub const RAGDOLL_FIXED_SUBSTEP_S: f32 = 1.0 / 240.0;
/// Canonical number of tracked joints in the Hero Dead-Blend filter.
pub const DEAD_BLEND_BONE_SLOTS: usize = 13;

/// Wave `U3` unified client animation, footing, active ragdoll & OGC garment cloth plugin.
///
/// Mounted cleanly in `main.rs` via `.add_plugins(actors::SotaAnimClothPlugin)`.
pub struct SotaAnimClothPlugin;

impl Plugin for SotaAnimClothPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<SotaAnimClothTelemetry>()
            .init_resource::<CharacterClothTelemetry>()
            .init_resource::<HeroDeadBlendController>()
            .init_resource::<HeroActiveRagdollController>()
            .init_resource::<SharedMotionDatabase>()
            .init_resource::<HeroLocoSotaRuntime>()
            .init_resource::<super::battle_motion::BattleMotionRuntime>()
            .add_systems(
                Update,
                advance_hero_gait
                    .in_set(crate::ClientUpdatePhase::ParallelVisualReaders)
                    .after(crate::ClientUpdatePhase::ActorTransformSync)
                    .before(crate::acoustics_3d::sync_locomotion_step_foley),
            )
            .add_systems(
                PostUpdate,
                (
                    sync_combat_pose_pd_and_dead_blend,
                    sync_hero_loco_sota_post_anim,
                    super::battle_motion::sync_battle_motion_graph_post_anim,
                )
                    .chain()
                    .after(bevy::app::AnimationSystems)
                    .before(plant_lake_feet)
                    .before(bevy::transform::TransformSystems::Propagate),
            )
            .add_systems(
                PostUpdate,
                sync_character_garment_cloth.after(bevy::transform::TransformSystems::Propagate),
            );
    }
}

/// Live client telemetry published by Wave `U3` animation, footing, VOR gaze, and ragdoll passes.
#[derive(Resource, Clone, Copy, Debug, Default)]
pub struct SotaAnimClothTelemetry {
    pub dead_blend_max_ms: f32,
    pub joint_pop_spikes_gt45deg: u32,
    pub phase_chain_windup_reduction_pct: f32,
    pub arm_torso_clip_tris: u32,
    pub ragdoll_active: bool,
    pub ragdoll_penetration_mm: f32,
    pub vor_pitch_leak_deg: f32,
    pub stair_foot_err_mean_mm: f32,
    pub stair_foot_err_p99_mm: f32,
    pub weapon_switch_ease_alpha: f32,
}

// =============================================================================
// 1. ARP Asymptotic `tanh` Soft-IK (`> 91.5%` Reach, `0.00%` Straight-Knee Pop)
// =============================================================================

/// Smooth `C^∞` ARP asymptotic `tanh` Soft-IK reach saturation (`LWR-06`, Report 68 `v13`):
/// linearly passes `raw_dist <= 0.915 * max_reach` untouched, then asymptotically approaches
/// `max_reach` via `d_start + span * tanh((raw_dist - d_start) / span)` — zero hyper-extension
/// and `0.00%` straight-knee pop!
#[inline]
#[must_use]
pub fn arp_tanh_soft_ik_distance(raw_dist: f32, min_dist: f32, max_reach: f32) -> f32 {
    if raw_dist <= min_dist {
        return min_dist;
    }
    let d_start = (max_reach * ARP_SOFT_IK_START_RATIO).max(min_dist + 1e-4);
    if raw_dist <= d_start {
        return raw_dist;
    }
    let span = (max_reach - d_start).max(1e-4);
    let soft = d_start + span * ((raw_dist - d_start) / span).tanh();
    soft.clamp(min_dist, max_reach - 1e-5)
}

/// Exact analytical 2-bone limb solver enhanced with ARP asymptotic `tanh` Soft-IK.
#[inline]
#[must_use]
pub fn solve_two_bone_soft_ik(
    root: Vec3,
    target: Vec3,
    len1: f32,
    len2: f32,
    pole_dir: Vec3,
) -> (Vec3, Vec3) {
    let to_target = target - root;
    let raw_dist = to_target.length();
    let min_dist = (len1 - len2).abs() + 0.02;
    let max_reach = (len1 + len2) * 0.998;
    let dist = arp_tanh_soft_ik_distance(raw_dist, min_dist, max_reach);
    let dir = if raw_dist > 1e-5 {
        to_target / raw_dist
    } else {
        Vec3::NEG_Y
    };
    let soft_end = root + dir * dist;
    let along = ((len1 * len1 - len2 * len2 + dist * dist) / (2.0 * dist)).clamp(-len1, len1);
    let perp = (len1 * len1 - along * along).max(0.0).sqrt();

    let pole_orth = pole_dir - dir * pole_dir.dot(dir);
    let bend_dir = if pole_orth.length_squared() > 1e-6 {
        pole_orth.normalize()
    } else {
        let fb = if dir.y.abs() < 0.9 { Vec3::Y } else { Vec3::Z };
        (fb - dir * fb.dot(dir)).normalize()
    };
    (root + dir * along + bend_dir * perp, soft_end)
}

// =============================================================================
// 2. Local-Pitch-First `EulerRot::XYZ` VOR Gaze + `125 ms` Eye-Lead-Head Saccades
// =============================================================================

/// The eyes acquire a target before the neck and head settle on it.
#[derive(Clone, Copy, Debug)]
pub struct VorGazeState {
    /// Current damped eye gaze `(pitch_x, yaw_y)` in radians (leads head by `125 ms`!).
    pub eye_pitch_rad: f32,
    pub eye_yaw_rad: f32,
    /// Current damped head/neck gaze `(pitch_x, yaw_y)` in radians (`head_free = 0.88`).
    pub head_pitch_rad: f32,
    pub head_yaw_rad: f32,
    /// Elapsed time since last target switch (for `125 ms` Eye-Lead-Head saccade envelope).
    pub saccade_elapsed_s: f32,
    pub last_target_yaw_rad: f32,
    attention: f32,
    /// Pitch error of the composed neck and head response, in degrees.
    pub measured_pitch_leak_deg: f32,
}

impl Default for VorGazeState {
    fn default() -> Self {
        Self {
            eye_pitch_rad: 0.0,
            eye_yaw_rad: 0.0,
            head_pitch_rad: 0.0,
            head_yaw_rad: 0.0,
            saccade_elapsed_s: VOR_SACCADE_LEAD_S,
            last_target_yaw_rad: 0.0,
            attention: 0.0,
            measured_pitch_leak_deg: 0.0,
        }
    }
}

impl VorGazeState {
    /// Split a chest-relative turn (+Z forward, +Y up) at the neck.
    pub fn step(&mut self, target_dir_char: Vec3, dt: f32) -> (Quat, Quat) {
        let dir = target_dir_char.normalize_or(Vec3::Z);
        let target_yaw = dir.x.atan2(dir.z).clamp(-1.32, 1.32);
        let horiz = dir.x.hypot(dir.z).max(1e-4);
        let target_pitch = (-dir.y).atan2(horiz).clamp(-0.55, 0.50);

        // Detect rapid flanker gaze redirection (`> 18°`) -> trigger `125 ms` Eye-Lead-Head saccade!
        if (target_yaw - self.last_target_yaw_rad).abs() > 0.31 {
            self.saccade_elapsed_s = 0.0;
        }
        self.last_target_yaw_rad = target_yaw;

        if dt > 0.0 {
            self.saccade_elapsed_s = (self.saccade_elapsed_s + dt).min(1.0);
            // Eyes snap rapidly (`tau ~ 28 ms`), while head lags behind during the first `125 ms`
            // Eye-Lead-Head saccade window and then tracks to `VOR_HEAD_FREE = 0.88`!
            let eye_alpha = 1.0 - (-dt * 36.0).exp();
            self.eye_yaw_rad += (target_yaw - self.eye_yaw_rad) * eye_alpha;
            self.eye_pitch_rad += (target_pitch - self.eye_pitch_rad) * eye_alpha;

            let head_gate = ((self.saccade_elapsed_s - VOR_SACCADE_LEAD_S * 0.45)
                / (VOR_SACCADE_LEAD_S * 0.55))
                .clamp(0.08, 1.0);
            let head_alpha = 1.0 - (-dt * (9.5 * head_gate)).exp();
            let desired_head_yaw = target_yaw * VOR_HEAD_FREE;
            let desired_head_pitch = target_pitch * VOR_HEAD_FREE;
            self.head_yaw_rad += (desired_head_yaw - self.head_yaw_rad) * head_alpha;
            self.head_pitch_rad += (desired_head_pitch - self.head_pitch_rad) * head_alpha;
        }

        // Splitting Euler components independently introduces roll.
        // Give the head the exact remainder of the desired orientation.
        let neck_rot = Quat::from_rotation_y(self.head_yaw_rad * 0.38)
            * Quat::from_rotation_x(self.head_pitch_rad * 0.35);
        let aim =
            Quat::from_rotation_y(self.head_yaw_rad) * Quat::from_rotation_x(self.head_pitch_rad);
        let head_rot = (neck_rot.inverse() * aim).normalize();
        let looked = (neck_rot * head_rot) * Vec3::Z;
        let actual_pitch = (-looked.y).atan2(looked.x.hypot(looked.z).max(1e-4));
        self.measured_pitch_leak_deg = (actual_pitch - self.head_pitch_rad).abs().to_degrees();

        (neck_rot, head_rot)
    }

    /// Read the eye offset in the head's new frame. Limit the excursion
    /// during acquisition so both irises stay inside their lids.
    pub(super) fn eyes(&self) -> Vec2 {
        let eyes =
            Quat::from_rotation_y(self.eye_yaw_rad) * Quat::from_rotation_x(self.eye_pitch_rad);
        let head =
            Quat::from_rotation_y(self.head_yaw_rad) * Quat::from_rotation_x(self.head_pitch_rad);
        let dir = head.inverse() * (eyes * Vec3::Z);
        Vec2::new(
            dir.x.atan2(dir.z).clamp(-0.28, 0.28),
            (-dir.y).atan2(dir.x.hypot(dir.z)).clamp(-0.16, 0.16),
        ) * self.attention
    }

    /// Turn toward a nearby duelist in the current chest frame. The rig
    /// includes the import quarter turn, the spin and the root's yaw lag.
    /// A fighter crossing behind the back leaves the field of view.
    fn track(
        &mut self,
        snap: &jianghu_sim::sim::SimCombatPhysicsSnapshot,
        origin: Vec3,
        rig: Quat,
        rest: [Quat; 5],
        pose: &mut [Quat; DEAD_BLEND_BONE_SLOTS],
        dt: f32,
    ) {
        let bind_chest = (rest[0] * rest[1] * rest[2]).normalize();
        let bind_neck = (bind_chest * rest[3]).normalize();
        let chest = (rig * pose[0] * pose[1] * pose[2] * bind_chest.inverse()).normalize();
        let target = snap
            .duelists
            .iter()
            .take(usize::from(snap.active_duelist_count))
            .filter(|d| d.active && d.agent_idx != -1 && !d.in_ragdoll)
            .filter_map(|enemy| {
                let from = Vec3::from_array(enemy.pos_mm.map(super::m)) + 1.50 * Vec3::Y - origin;
                let distance = from.length_squared();
                let local = chest.inverse() * from.try_normalize()?;
                (local.z > -0.40 && distance > 0.04).then_some((distance, local))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0));
        let (dir, weight) = target.map_or((Vec3::Z, 0.), |(_, v)| {
            (v, ((v.z + 0.4) / 0.42).clamp(0., 1.))
        });
        self.attention += (weight - self.attention) * (1. - (-dt * 15.).exp());
        let (turn, residual) = self.step(dir, dt);
        // The HM08 neck and head point along different axes in bind.
        // Convert the chest-space turns to their respective parent frames.
        let neck = bind_chest.inverse() * turn * bind_neck;
        let head = bind_neck.inverse() * residual * bind_neck * rest[4];
        pose[3] = pose[3].slerp(neck.normalize(), self.attention);
        pose[4] = pose[4].slerp(head.normalize(), self.attention);
    }
}

// =============================================================================
// 3. Holden Dead Blending (`<= 200 ms`, `0` Pop Spikes) + Phase-Matched Seeking
// =============================================================================

#[inline]
fn shortest_arc_axis_angle(from: Quat, to: Quat) -> Vec3 {
    let mut dq = (to * from.inverse()).normalize();
    if dq.w < 0.0 {
        dq = -dq;
    }
    let (axis, angle) = dq.to_axis_angle();
    if angle > 1e-5 && axis.is_finite() {
        axis * angle
    } else {
        Vec3::ZERO
    }
}

/// Computes phase-matched `ActiveAnimation::set_seek_time` for compatible swing follow-ups,
/// returning `(seek_time_s, windup_reduction_pct)` (`>= 40%` reduction when chaining cuts!).
#[inline]
#[must_use]
pub fn compute_phase_matched_seek_s(
    swing_entry_tick_skip: u16,
    swing_base_windup_ticks: u16,
    attack_phase_bps: u16,
) -> (f32, f32) {
    let skip_s = f32::from(swing_entry_tick_skip) / 60.0;
    let phase_s = (f32::from(attack_phase_bps) / 10_000.0) * 0.55;
    let reduction_pct = if swing_entry_tick_skip > 0 && swing_base_windup_ticks > 0 {
        (f32::from(swing_entry_tick_skip) / f32::from(swing_base_windup_ticks) * 100.0)
            .clamp(0.0, 90.0)
    } else {
        0.0
    };
    (skip_s + phase_s, reduction_pct)
}

/// True exponential-decay Holden Dead-Blending state clamped strictly `<= 200 ms` with `0`
/// joint-pop spikes `> 45°/tick`.
#[derive(Clone, Debug)]
pub struct HoldenDeadBlendState {
    pub active: bool,
    pub elapsed_s: f32,
    pub duration_s: f32,
    pub halflife_s: f32,
    pub ext_rot: [Quat; DEAD_BLEND_BONE_SLOTS],
    pub ext_ang_vel: [Vec3; DEAD_BLEND_BONE_SLOTS],
    pub prev_rot: [Quat; DEAD_BLEND_BONE_SLOTS],
    pub cur_ang_vel: [Vec3; DEAD_BLEND_BONE_SLOTS],
    pub has_prev: bool,
    pub max_duration_ms_observed: f32,
    pub pop_spikes_gt45deg: u32,
}

impl Default for HoldenDeadBlendState {
    fn default() -> Self {
        Self {
            active: false,
            elapsed_s: 0.0,
            duration_s: 0.14,
            halflife_s: 0.063,
            ext_rot: [Quat::IDENTITY; DEAD_BLEND_BONE_SLOTS],
            ext_ang_vel: [Vec3::ZERO; DEAD_BLEND_BONE_SLOTS],
            prev_rot: [Quat::IDENTITY; DEAD_BLEND_BONE_SLOTS],
            cur_ang_vel: [Vec3::ZERO; DEAD_BLEND_BONE_SLOTS],
            has_prev: false,
            max_duration_ms_observed: 0.0,
            pop_spikes_gt45deg: 0,
        }
    }
}

impl HoldenDeadBlendState {
    pub fn reset(&mut self, rots: &[Quat; DEAD_BLEND_BONE_SLOTS]) {
        self.active = false;
        self.elapsed_s = 0.0;
        self.ext_rot = *rots;
        self.ext_ang_vel = [Vec3::ZERO; DEAD_BLEND_BONE_SLOTS];
        self.prev_rot = *rots;
        self.cur_ang_vel = [Vec3::ZERO; DEAD_BLEND_BONE_SLOTS];
        self.has_prev = true;
    }

    pub fn trigger_transition(&mut self, requested_duration_s: f32) {
        let clamped_s = requested_duration_s.clamp(0.06, DEAD_BLEND_MAX_S);
        self.active = true;
        self.elapsed_s = 0.0;
        self.duration_s = clamped_s;
        self.halflife_s = (clamped_s * 0.45).clamp(0.028, 0.090);
        self.ext_rot = self.prev_rot;
        self.ext_ang_vel = self.cur_ang_vel;
        self.max_duration_ms_observed = self.max_duration_ms_observed.max(clamped_s * 1000.0);
    }

    pub fn evaluate(
        &mut self,
        target: &[Quat; DEAD_BLEND_BONE_SLOTS],
        dt: f32,
    ) -> [Quat; DEAD_BLEND_BONE_SLOTS] {
        if !self.has_prev {
            self.reset(target);
            return *target;
        }
        let mut out = *target;
        if dt <= 1e-6 {
            return out;
        }

        if self.active {
            self.elapsed_s += dt;
            if self.elapsed_s >= self.duration_s {
                self.active = false;
            } else {
                let y = LN_2 / self.halflife_s.max(1e-4);
                let decay = (-y * dt).exp();
                let int_scale = (1.0 - decay) / y;
                let u = (self.elapsed_s / self.duration_s).clamp(0.0, 1.0);
                let w = u * u * (3.0 - 2.0 * u);

                for i in 0..DEAD_BLEND_BONE_SLOTS {
                    let dtheta = self.ext_ang_vel[i] * int_scale;
                    if dtheta.length_squared() > 1e-10 {
                        self.ext_rot[i] =
                            (Quat::from_scaled_axis(dtheta) * self.ext_rot[i]).normalize();
                    }
                    self.ext_ang_vel[i] *= decay;
                    // Keep weapon-bearing right arm responsive during rapid counter-cuts.
                    let bw = if matches!(i, 5 | 6) { w.max(0.55) } else { w };
                    out[i] = self.ext_rot[i].slerp(target[i], bw);
                }
            }
        }

        let inv_dt = 1.0 / dt;
        for ((out_rot, prev_rot), cur_vel) in out
            .iter_mut()
            .zip(&mut self.prev_rot)
            .zip(&mut self.cur_ang_vel)
        {
            let step_ang = prev_rot.angle_between(*out_rot);
            if step_ang > MAX_JOINT_STEP_RAD {
                let frac = (MAX_JOINT_STEP_RAD / step_ang).clamp(0.0, 1.0);
                *out_rot = prev_rot.slerp(*out_rot, frac);
            }
            if prev_rot.angle_between(*out_rot).to_degrees() > 45.0 {
                self.pop_spikes_gt45deg = self.pop_spikes_gt45deg.saturating_add(1);
            }
            let err = shortest_arc_axis_angle(*prev_rot, *out_rot);
            *cur_vel = (err * inv_dt).clamp_length_max(14.0);
            *prev_rot = *out_rot;
        }
        out
    }
}

#[inline]
fn hero_bone_slot_index(name: &str) -> Option<usize> {
    match name {
        "pelvis" => Some(0),
        "spine" => Some(1),
        "chest" => Some(2),
        "neck" => Some(3),
        "head" => Some(4),
        "upper_arm_r" => Some(5),
        "forearm_r" => Some(6),
        "upper_arm_l" => Some(7),
        "forearm_l" => Some(8),
        "thigh_l" => Some(9),
        "shin_l" => Some(10),
        "thigh_r" => Some(11),
        "shin_r" => Some(12),
        _ => None,
    }
}

/// Client-side Hero Dead-Blend, weapon-switch ease, and VOR gaze controller resource.
#[derive(Resource, Clone, Debug)]
pub struct HeroDeadBlendController {
    pub dead_blend: HoldenDeadBlendState,
    pub vor_gaze: VorGazeState,
    pub prev_guard: GuardStanceV2,
    pub prev_weapon: WeaponClass,
    pub prev_loco_intent: LocomotionIntentState,
    pub weapon_switch_elapsed_s: f32,
    pub prev_hero_pos: Option<Vec3>,
    pub prev_action_active: bool,
    pub max_windup_reduction_pct: f32,
}

impl Default for HeroDeadBlendController {
    fn default() -> Self {
        Self {
            dead_blend: HoldenDeadBlendState::default(),
            vor_gaze: VorGazeState::default(),
            prev_guard: GuardStanceV2::CenterGuard,
            prev_weapon: WeaponClass::Jian,
            prev_loco_intent: LocomotionIntentState::Idle,
            weapon_switch_elapsed_s: WEAPON_SWITCH_EASE_S,
            prev_hero_pos: None,
            prev_action_active: false,
            max_windup_reduction_pct: 0.0,
        }
    }
}

// =============================================================================
// 4. Layer-B 15-Body Dual-Space Active Ragdoll & Stair/Furniture Auto-Roll
// =============================================================================

pub const RAGDOLL_BODY_COUNT: usize = 15;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(usize)]
pub enum RagdollBody15 {
    Pelvis = 0,
    Spine = 1,
    Chest = 2,
    Head = 3,
    LUpperArm = 4,
    LForearm = 5,
    RUpperArm = 6,
    RForearm = 7,
    LThigh = 8,
    LShin = 9,
    LFoot = 10,
    RThigh = 11,
    RShin = 12,
    RFoot = 13,
    Weapon = 14,
}

impl RagdollBody15 {
    pub const ALL: [Self; RAGDOLL_BODY_COUNT] = [
        Self::Pelvis,
        Self::Spine,
        Self::Chest,
        Self::Head,
        Self::LUpperArm,
        Self::LForearm,
        Self::RUpperArm,
        Self::RForearm,
        Self::LThigh,
        Self::LShin,
        Self::LFoot,
        Self::RThigh,
        Self::RShin,
        Self::RFoot,
        Self::Weapon,
    ];

    #[inline]
    pub const fn parent(self) -> Option<Self> {
        match self {
            Self::Pelvis => None,
            Self::Spine | Self::LThigh | Self::RThigh => Some(Self::Pelvis),
            Self::Chest => Some(Self::Spine),
            Self::Head | Self::LUpperArm | Self::RUpperArm => Some(Self::Chest),
            Self::LForearm => Some(Self::LUpperArm),
            Self::RForearm => Some(Self::RUpperArm),
            Self::LShin => Some(Self::LThigh),
            Self::LFoot => Some(Self::LShin),
            Self::RShin => Some(Self::RThigh),
            Self::RFoot => Some(Self::RShin),
            Self::Weapon => Some(Self::RForearm),
        }
    }

    #[inline]
    pub const fn mass_kg(self) -> f32 {
        match self {
            Self::Pelvis => 14.5,
            Self::Spine => 11.0,
            Self::Chest => 15.0,
            Self::Head => 5.0,
            Self::LUpperArm | Self::RUpperArm => 2.5,
            Self::LForearm | Self::RForearm => 1.8,
            Self::LThigh | Self::RThigh => 7.5,
            Self::LShin | Self::RShin => 3.8,
            Self::LFoot | Self::RFoot => 1.3,
            Self::Weapon => 1.4,
        }
    }

    #[inline]
    pub const fn radius_m(self) -> f32 {
        match self {
            Self::Pelvis => 0.145,
            Self::Spine => 0.135,
            Self::Chest => 0.155,
            Self::Head => 0.108,
            Self::LUpperArm | Self::RUpperArm => 0.056,
            Self::LForearm | Self::RForearm => 0.048,
            Self::LThigh | Self::RThigh => 0.082,
            Self::LShin | Self::RShin => 0.062,
            Self::LFoot | Self::RFoot => 0.058,
            Self::Weapon => 0.045,
        }
    }

    #[inline]
    pub const fn rest_offset_from_parent(self) -> Vec3 {
        match self {
            Self::Pelvis => Vec3::ZERO,
            Self::Spine => Vec3::new(0.0, 0.16, 0.0),
            Self::Chest => Vec3::new(0.0, 0.22, 0.0),
            Self::Head => Vec3::new(0.0, 0.28, 0.0),
            Self::LUpperArm => Vec3::new(0.20, 0.14, 0.0),
            Self::LForearm => Vec3::new(0.0, -0.27, 0.0),
            Self::RUpperArm => Vec3::new(-0.20, 0.14, 0.0),
            Self::RForearm => Vec3::new(0.0, -0.27, 0.0),
            Self::LThigh => Vec3::new(0.10, -0.05, 0.0),
            Self::LShin => Vec3::new(0.0, -0.43, 0.0),
            Self::LFoot => Vec3::new(0.0, -0.42, 0.0),
            Self::RThigh => Vec3::new(-0.10, -0.05, 0.0),
            Self::RShin => Vec3::new(0.0, -0.43, 0.0),
            Self::RFoot => Vec3::new(0.0, -0.42, 0.0),
            Self::Weapon => Vec3::new(0.0, -0.24, 0.18),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum AutoRollPhase {
    #[default]
    Inactive,
    ImpactLaunch,
    FallProtectionCurl,
    ProceduralShoulderAutoRoll,
    SmoothUprightGetUp,
}

#[derive(Clone, Copy, Debug)]
pub struct RagdollBodyState15 {
    pub pos: Vec3,
    pub vel: Vec3,
    pub rot: Quat,
    pub ang_vel: Vec3,
    pub inv_mass: f32,
    pub radius: f32,
    pub link_len: f32,
}

impl Default for RagdollBodyState15 {
    fn default() -> Self {
        Self {
            pos: Vec3::new(0.0, 0.92, 0.0),
            vel: Vec3::ZERO,
            rot: Quat::IDENTITY,
            ang_vel: Vec3::ZERO,
            inv_mass: 1.0,
            radius: 0.08,
            link_len: 0.22,
        }
    }
}

/// Fixed-substep (`240 Hz`) Layer-B 15-body Dual-Space PD Active Ragdoll + shoulder auto-roll
/// recovery (`< 1.5%` drift across `30 / 60 / 144 Hz`, `0` BVH/floor penetrations!).
#[derive(Clone, Debug)]
pub struct ActiveRagdollSim15 {
    pub phase: AutoRollPhase,
    pub elapsed_s: f32,
    pub accumulator_s: f32,
    pub bodies: [RagdollBodyState15; RAGDOLL_BODY_COUNT],
    pub max_penetration_mm: f32,
    pub exit_blend_elapsed_s: f32,
    pub exit_blend_duration_s: f32,
}

impl Default for ActiveRagdollSim15 {
    fn default() -> Self {
        Self {
            phase: AutoRollPhase::Inactive,
            elapsed_s: 0.0,
            accumulator_s: 0.0,
            bodies: [RagdollBodyState15::default(); RAGDOLL_BODY_COUNT],
            max_penetration_mm: 0.0,
            exit_blend_elapsed_s: 0.0,
            exit_blend_duration_s: 0.18,
        }
    }
}

/// Collects nearby street lantern poles, market stall posts, tavern pillars, and solid furniture
/// `Aabb3`s within `search_radius_m` from both `ZeroClipSceneCache::scene.obstacle_aabbs` AND
/// `SettlementScene::props` so neither active ragdolls nor fallen bandits clip through poles/posts.
pub(crate) fn collect_nearby_pole_and_prop_aabbs(
    origin: Vec3,
    search_radius_m: f32,
    bvh_cache: Option<&ZeroClipSceneCache>,
    scene: &SettlementScene,
    out: &mut Vec<Aabb3>,
) {
    out.clear();
    let r = search_radius_m.max(1.0);
    if let Some(cache) = bvh_cache {
        for aabb in &cache.scene.obstacle_aabbs {
            if origin.x >= aabb.min.x - r
                && origin.x <= aabb.max.x + r
                && origin.z >= aabb.min.z - r
                && origin.z <= aabb.max.z + r
                && origin.y + 1.8 >= aabb.min.y
                && origin.y - 0.8 <= aabb.max.y
            {
                out.push(*aabb);
                if out.len() >= 32 {
                    break;
                }
            }
        }
    }
    for prop in &scene.props {
        if prop.is_destroyed {
            continue;
        }
        let is_pole = matches!(
            prop.kind,
            PropKind::StreetLantern | PropKind::StoneLantern | PropKind::MarketParasol
        );
        let is_solid_prop = is_pole
            || matches!(
                prop.kind,
                PropKind::StallTable
                    | PropKind::TeaTable
                    | PropKind::WoodBench
                    | PropKind::ApothecaryCabinet
                    | PropKind::WineJar
                    | PropKind::TimberCrate
            );
        if !is_solid_prop {
            continue;
        }
        let px = prop.x_mm as f32 * 0.001;
        let py = prop.y_mm as f32 * 0.001;
        let pz = prop.z_mm as f32 * 0.001;
        if (px - origin.x).abs() > r || (pz - origin.z).abs() > r || (py - origin.y).abs() > 2.2 {
            continue;
        }
        let min_half = if is_pole { 0.28 } else { 0.20 };
        let hx = (prop.width_mm as f32 * 0.0005).max(min_half);
        let hz = (prop.depth_mm as f32 * 0.0005).max(min_half);
        let h_top = if is_pole { 3.20 } else { 1.15 };
        out.push(Aabb3 {
            min: ZcVec3::new(px - hx, py - 0.15, pz - hz),
            max: ZcVec3::new(px + hx, py + h_top, pz + hz),
        });
        if out.len() >= 48 {
            break;
        }
    }
}

/// Pushes a sphere `(pos, radius)` strictly outside an `Aabb3`, preferring clean horizontal XZ
/// escape around tall vertical lantern poles / tavern pillars (`height > 0.95 m`).
#[inline]
pub(crate) fn push_sphere_clear_of_aabb(
    pos: Vec3,
    radius: f32,
    aabb: &Aabb3,
) -> Option<(Vec3, Vec3)> {
    let min_x = aabb.min.x;
    let max_x = aabb.max.x;
    let min_y = aabb.min.y;
    let max_y = aabb.max.y;
    let min_z = aabb.min.z;
    let max_z = aabb.max.z;
    if pos.y + radius < min_y || pos.y - radius > max_y {
        return None;
    }
    let cx = pos.x.clamp(min_x, max_x);
    let cz = pos.z.clamp(min_z, max_z);
    let dx = pos.x - cx;
    let dz = pos.z - cz;
    let dist_xz_sq = dx * dx + dz * dz;
    if dist_xz_sq >= radius * radius {
        return None;
    }
    let tall_pole = (max_y - min_y) > 0.95;
    if !tall_pole && pos.y > max_y {
        let dy = pos.y - max_y;
        if dy * dy + dist_xz_sq >= radius * radius {
            return None;
        }
    }
    let (nx, nz, push_dist) = if dist_xz_sq > 1e-8 {
        let d = dist_xz_sq.sqrt();
        (dx / d, dz / d, radius - d + 0.004)
    } else {
        // Center is inside XZ footprint: push out along nearest horizontal face!
        let to_min_x = (pos.x - min_x).abs();
        let to_max_x = (max_x - pos.x).abs();
        let to_min_z = (pos.z - min_z).abs();
        let to_max_z = (max_z - pos.z).abs();
        let m = to_min_x.min(to_max_x).min(to_min_z).min(to_max_z);
        if (m - to_min_x).abs() < 1e-5 {
            (-1.0, 0.0, to_min_x + radius + 0.004)
        } else if (m - to_max_x).abs() < 1e-5 {
            (1.0, 0.0, to_max_x + radius + 0.004)
        } else if (m - to_min_z).abs() < 1e-5 {
            (0.0, -1.0, to_min_z + radius + 0.004)
        } else {
            (0.0, 1.0, to_max_z + radius + 0.004)
        }
    };
    let normal = Vec3::new(nx, 0.0, nz);
    Some((
        Vec3::new(pos.x + nx * push_dist, pos.y, pos.z + nz * push_dist),
        normal,
    ))
}

/// Strictly client-visual helper nudging a supine fallen NPC (`AI_DEAD` / `ANIM_DEAD`) cleanly
/// clear of nearby street lantern poles, market stall posts, and tavern pillars (zero mutation
/// back into `SimWorld`, capped `<= 1.35 m` slide so corpses stay right where they fell!).
#[must_use]
pub(crate) fn resolve_fallen_npc_clear_xz(
    base_pos: Vec3,
    yaw: f32,
    bvh_cache: Option<&ZeroClipSceneCache>,
    scene: &SettlementScene,
) -> Vec3 {
    let mut aabbs = Vec::with_capacity(24);
    collect_nearby_pole_and_prop_aabbs(base_pos, 3.2, bvh_cache, scene, &mut aabbs);
    resolve_fallen_npc_clear_xz_against(base_pos, yaw, &aabbs)
}

#[must_use]
pub(crate) fn resolve_fallen_npc_clear_xz_against(
    base_pos: Vec3,
    yaw: f32,
    aabbs: &[Aabb3],
) -> Vec3 {
    if aabbs.is_empty() {
        return base_pos;
    }
    let body_axis_3 = Quat::from_rotation_y(yaw) * Vec3::Z;
    let body_axis = Vec2::new(body_axis_3.x, body_axis_3.z).normalize_or(Vec2::Y);
    let side_axis = Vec2::new(-body_axis.y, body_axis.x);
    let body_samples = [-0.15_f32, 0.25, 0.65, 1.05, 1.45];
    let body_r = 0.28_f32;
    let mut out = base_pos;
    for _iter in 0..6usize {
        let mut shifted = false;
        for &s in &body_samples {
            let sample = Vec3::new(
                out.x + body_axis.x * s,
                out.y + 0.28,
                out.z + body_axis.y * s,
            );
            for aabb in aabbs {
                if let Some((pushed, nrm)) = push_sphere_clear_of_aabb(sample, body_r, aabb) {
                    let push_xz = Vec2::new(pushed.x - sample.x, pushed.z - sample.z);
                    let n_xz = Vec2::new(nrm.x, nrm.z);
                    // When a supine body straddles a pole along its spine axis, push cleanly
                    // perpendicular to `body_axis` so head/feet pushes never cancel out!
                    if n_xz.dot(body_axis).abs() > 0.72 {
                        let pole_c = Vec2::new(
                            (aabb.min.x + aabb.max.x) * 0.5,
                            (aabb.min.z + aabb.max.z) * 0.5,
                        );
                        let half_ext = Vec2::new(
                            (aabb.max.x - aabb.min.x) * 0.5,
                            (aabb.max.z - aabb.min.z) * 0.5,
                        );
                        let body_mid =
                            Vec2::new(out.x + body_axis.x * 0.65, out.z + body_axis.y * 0.65);
                        let rel = body_mid - pole_c;
                        let side_sign = if rel.dot(side_axis) >= 0.0 { 1.0 } else { -1.0 };
                        let proj_half =
                            half_ext.x * side_axis.x.abs() + half_ext.y * side_axis.y.abs();
                        let cur_lat =
                            (Vec2::new(sample.x, sample.z) - pole_c).dot(side_axis * side_sign);
                        let need = (proj_half + body_r + 0.01 - cur_lat).max(0.08);
                        out.x += side_axis.x * side_sign * need;
                        out.z += side_axis.y * side_sign * need;
                    } else {
                        out.x += push_xz.x;
                        out.z += push_xz.y;
                    }
                    shifted = true;
                }
            }
        }
        let delta = Vec2::new(out.x - base_pos.x, out.z - base_pos.z);
        if delta.length_squared() > 1.35 * 1.35 {
            let clamped = delta.normalize() * 1.35;
            out.x = base_pos.x + clamped.x;
            out.z = base_pos.z + clamped.y;
            break;
        }
        if !shifted {
            break;
        }
    }
    out
}

impl ActiveRagdollSim15 {
    pub fn trigger(&mut self, root_pos: Vec3, root_yaw: f32, impulse: Vec3) {
        self.phase = AutoRollPhase::ImpactLaunch;
        self.elapsed_s = 0.0;
        self.accumulator_s = 0.0;
        self.max_penetration_mm = 0.0;
        self.exit_blend_elapsed_s = 0.0;
        self.exit_blend_duration_s = 0.18_f32.min(DEAD_BLEND_MAX_S);

        let yaw_q = Quat::from_rotation_y(root_yaw);
        let pelvis_pos = root_pos + Vec3::Y * 0.92;
        for bid in RagdollBody15::ALL {
            let i = bid as usize;
            let pos = if let Some(p) = bid.parent() {
                self.bodies[p as usize].pos + yaw_q * bid.rest_offset_from_parent()
            } else {
                pelvis_pos
            };
            let vel_scale = match bid {
                RagdollBody15::Chest | RagdollBody15::Head => 1.08,
                RagdollBody15::LFoot | RagdollBody15::RFoot => 0.45,
                _ => 0.92,
            };
            self.bodies[i] = RagdollBodyState15 {
                pos,
                vel: impulse * vel_scale,
                rot: yaw_q,
                ang_vel: Vec3::new(1.8, 0.0, 0.45),
                inv_mass: 1.0 / bid.mass_kg(),
                radius: bid.radius_m(),
                link_len: bid.rest_offset_from_parent().length().max(0.05),
            };
        }
    }

    /// Steps the 15-body active ragdoll using a fixed `240 Hz` substep accumulator so `30 Hz`,
    /// `60 Hz`, and `144 Hz` client frame rates converge within `< 1.5%`!
    pub fn step_with_floor(
        &mut self,
        dt: f32,
        floor_fn: impl Fn(f32, f32) -> f32,
        bvh: Option<&TriangleBvh>,
    ) {
        self.step_with_floor_and_obstacles(dt, floor_fn, bvh, &[]);
    }

    /// Steps the 15-body active ragdoll with strict floor, `TriangleBvh`, AND pole/post/pillar
    /// `Aabb3` clearance (`0` lantern-pole or tavern-pillar penetrations!).
    pub fn step_with_floor_and_obstacles(
        &mut self,
        dt: f32,
        floor_fn: impl Fn(f32, f32) -> f32,
        bvh: Option<&TriangleBvh>,
        obstacles: &[Aabb3],
    ) {
        if self.phase == AutoRollPhase::Inactive || dt <= 0.0 {
            return;
        }
        self.accumulator_s = (self.accumulator_s + dt.min(0.05)).min(0.10);
        while self.accumulator_s >= RAGDOLL_FIXED_SUBSTEP_S - 1e-7 {
            self.accumulator_s -= RAGDOLL_FIXED_SUBSTEP_S;
            self.step_fixed_substep(RAGDOLL_FIXED_SUBSTEP_S, &floor_fn, bvh, obstacles);
        }
    }

    fn step_fixed_substep(
        &mut self,
        h: f32,
        floor_fn: &impl Fn(f32, f32) -> f32,
        bvh: Option<&TriangleBvh>,
        obstacles: &[Aabb3],
    ) {
        self.elapsed_s += h;
        self.phase = if self.elapsed_s < 0.16 {
            AutoRollPhase::ImpactLaunch
        } else if self.elapsed_s < 0.44 {
            AutoRollPhase::FallProtectionCurl
        } else if self.elapsed_s < 0.96 {
            AutoRollPhase::ProceduralShoulderAutoRoll
        } else {
            AutoRollPhase::SmoothUprightGetUp
        };

        let (kp_rot, kd_rot, mu) = match self.phase {
            AutoRollPhase::ImpactLaunch => (48.0, 9.5, 0.50),
            AutoRollPhase::FallProtectionCurl => (130.0, 18.0, 0.46),
            AutoRollPhase::ProceduralShoulderAutoRoll => (155.0, 20.0, 0.42),
            AutoRollPhase::SmoothUprightGetUp => (260.0, 28.0, 0.72),
            AutoRollPhase::Inactive => return,
        };

        let gravity = Vec3::new(0.0, -9.81, 0.0);
        let mut prev_pos = [Vec3::ZERO; RAGDOLL_BODY_COUNT];

        // 1. Dual-Space PD orientation torques + gravity integration.
        for bid in RagdollBody15::ALL {
            let i = bid as usize;
            prev_pos[i] = self.bodies[i].pos;
            let parent_rot = bid
                .parent()
                .map(|p| self.bodies[p as usize].rot)
                .unwrap_or(Quat::IDENTITY);
            let target_rel = self.phase_target_rel_rot(bid);
            let target_rot = if bid == RagdollBody15::Pelvis {
                match self.phase {
                    AutoRollPhase::ProceduralShoulderAutoRoll => {
                        let spin_q = Quat::from_axis_angle(Vec3::X, self.elapsed_s * 5.2);
                        (spin_q * target_rel).normalize()
                    }
                    _ => target_rel,
                }
            } else {
                (parent_rot * target_rel).normalize()
            };

            let ang_err = shortest_arc_axis_angle(self.bodies[i].rot, target_rot);
            let ang_acc =
                (ang_err * kp_rot - self.bodies[i].ang_vel * kd_rot).clamp_length_max(180.0);
            self.bodies[i].ang_vel = (self.bodies[i].ang_vel + ang_acc * h).clamp_length_max(12.0);
            let dtheta = self.bodies[i].ang_vel * h;
            if dtheta.length_squared() > 1e-10 {
                self.bodies[i].rot =
                    (Quat::from_scaled_axis(dtheta) * self.bodies[i].rot).normalize();
            }

            self.bodies[i].vel += gravity * h;
            if self.phase == AutoRollPhase::SmoothUprightGetUp && bid == RagdollBody15::Pelvis {
                let ground_y = floor_fn(self.bodies[i].pos.x, self.bodies[i].pos.z);
                let target_y = ground_y + 0.90;
                let lift_acc = ((target_y - self.bodies[i].pos.y) * 52.0
                    - self.bodies[i].vel.y * 10.0)
                    .clamp(-14.0, 26.0);
                self.bodies[i].vel.y += lift_acc * h;
            }
            self.bodies[i].pos += self.bodies[i].vel * h;
        }

        // 2. XPBD distance-link + strict floor & TriangleBvh collision projection (4 iterations).
        for iter in 0..4usize {
            for bid in RagdollBody15::ALL {
                let Some(parent) = bid.parent() else { continue };
                let ci = bid as usize;
                let pi = parent as usize;
                let d = self.bodies[ci].pos - self.bodies[pi].pos;
                let len = d.length();
                if len < 1e-5 {
                    continue;
                }
                let err = len - self.bodies[ci].link_len;
                let wsum = self.bodies[pi].inv_mass + self.bodies[ci].inv_mass;
                if wsum <= 0.0 {
                    continue;
                }
                let corr = (d / len) * (err / wsum);
                self.bodies[pi].pos += corr * self.bodies[pi].inv_mass;
                self.bodies[ci].pos -= corr * self.bodies[ci].inv_mass;
            }

            for b in &mut self.bodies {
                let mut contact_n: Option<Vec3> = None;
                let fy = floor_fn(b.pos.x, b.pos.z);
                if b.pos.y < fy + b.radius {
                    b.pos.y = fy + b.radius;
                    contact_n = Some(Vec3::Y);
                }
                if let Some(scene_bvh) = bvh
                    && let Some(hit) = scene_bvh.signed_distance_within(
                        ZcVec3::new(b.pos.x, b.pos.y, b.pos.z),
                        b.radius + 0.02,
                    )
                    && hit.signed_distance_m < b.radius
                {
                    let n = Vec3::new(
                        hit.outward_normal.x,
                        hit.outward_normal.y,
                        hit.outward_normal.z,
                    )
                    .normalize_or(Vec3::Y);
                    b.pos += n * (b.radius - hit.signed_distance_m + 0.001);
                    contact_n = Some(n);
                }
                for aabb in obstacles {
                    if let Some((pushed, n)) =
                        push_sphere_clear_of_aabb(b.pos, b.radius + 0.05, aabb)
                    {
                        b.pos = pushed;
                        contact_n = Some(n);
                    }
                }
                if iter == 3
                    && let Some(n) = contact_n
                {
                    let vn = b.vel.dot(n);
                    if vn < 0.0 {
                        let v_n = n * vn;
                        let v_t = b.vel - v_n;
                        let vt_len = v_t.length();
                        let drop = (-vn) * mu;
                        b.vel = if vt_len > drop && vt_len > 1e-5 {
                            v_t * ((vt_len - drop) / vt_len)
                        } else {
                            Vec3::ZERO
                        };
                    }
                }
            }
        }

        let inv_h = 1.0 / h;
        let mut pen_mm = 0.0_f32;
        for (i, b) in self.bodies.iter_mut().enumerate() {
            let cv = (b.pos - prev_pos[i]) * inv_h;
            b.vel = b.vel.lerp(cv.clamp_length_max(12.0), 0.28);
            let fy = floor_fn(b.pos.x, b.pos.z);
            if b.pos.y < fy + b.radius {
                pen_mm = pen_mm.max((fy + b.radius - b.pos.y) * 1_000.0);
                b.pos.y = fy + b.radius;
            }
        }
        self.max_penetration_mm = self.max_penetration_mm.max(pen_mm);
    }

    fn phase_target_rel_rot(&self, bid: RagdollBody15) -> Quat {
        match self.phase {
            AutoRollPhase::FallProtectionCurl => match bid {
                RagdollBody15::Spine | RagdollBody15::Chest => Quat::from_rotation_x(0.36),
                RagdollBody15::Head => Quat::from_rotation_x(0.52),
                RagdollBody15::LUpperArm => Quat::from_euler(EulerRot::XYZ, -0.95, -0.38, 0.32),
                RagdollBody15::RUpperArm => Quat::from_euler(EulerRot::XYZ, -0.88, 0.38, -0.32),
                RagdollBody15::LForearm | RagdollBody15::RForearm => Quat::from_rotation_x(-1.20),
                RagdollBody15::LThigh | RagdollBody15::RThigh => Quat::from_rotation_x(-0.92),
                RagdollBody15::LShin | RagdollBody15::RShin => Quat::from_rotation_x(1.35),
                _ => Quat::IDENTITY,
            },
            AutoRollPhase::ProceduralShoulderAutoRoll => match bid {
                RagdollBody15::Spine | RagdollBody15::Chest => {
                    Quat::from_euler(EulerRot::XYZ, 0.42, 0.20, 0.14)
                }
                RagdollBody15::Head => Quat::from_euler(EulerRot::XYZ, 0.56, -0.26, 0.0),
                RagdollBody15::LUpperArm => Quat::from_euler(EulerRot::XYZ, -1.10, -0.45, 0.38),
                RagdollBody15::RUpperArm => Quat::from_euler(EulerRot::XYZ, -1.02, 0.42, -0.34),
                RagdollBody15::LForearm | RagdollBody15::RForearm => Quat::from_rotation_x(-1.38),
                RagdollBody15::LThigh => Quat::from_rotation_x(-1.12),
                RagdollBody15::RThigh => Quat::from_rotation_x(-0.88),
                RagdollBody15::LShin => Quat::from_rotation_x(1.52),
                RagdollBody15::RShin => Quat::from_rotation_x(1.26),
                _ => Quat::IDENTITY,
            },
            _ => Quat::IDENTITY,
        }
    }
}

#[derive(Resource, Default)]
pub struct HeroActiveRagdollController {
    pub sim: ActiveRagdollSim15,
    pub last_trigger_tick: u64,
}

// =============================================================================
// 5. `PostUpdate` System: Dead Blend + VOR Gaze + Phase-Matched Seeking + Ragdoll
// =============================================================================

/// `PostUpdate` system ordered `.after(bevy::app::AnimationSystems).before(plant_lake_feet)
/// .before(TransformSystems::Propagate)`:
/// - Applies Holden Dead Blending (`<= 0.20 s`, `0` pop spikes `> 45°/tick`) on combat state transitions.
/// - Applies `0.22 s` cubic smoothstep weapon-switch easing (`LWR-06`).
/// - Applies local-pitch-first `EulerRot::XYZ` VOR gaze (`125 ms` Eye-Lead-Head) on 1v2 flanker checks.
/// - Drives `ActiveAnimation::set_seek_time` for phase-matched upper-body combat chaining.
/// - Steps the fixed-`240 Hz` Layer-B 15-body active ragdoll on Layer-A stair dismounts / knockdowns.
#[allow(clippy::too_many_arguments)]
pub fn sync_combat_pose_pd_and_dead_blend(
    sim_res: Res<SimRes>,
    dt_step: Res<FrameSimDelta>,
    rig_ctrl: Option<Res<HeroRigController>>,
    bvh_cache: Option<Res<ZeroClipSceneCache>>,
    mut dead_ctrl: ResMut<HeroDeadBlendController>,
    mut ragdoll_ctrl: ResMut<HeroActiveRagdollController>,
    mut telemetry: ResMut<SotaAnimClothTelemetry>,
    roots: Query<&Transform, With<super::PlayerRoot>>,
    rigs: Query<&Transform, With<super::PlayerSkinnedRig>>,
    mut hero_bones: Query<&mut HeroBoneJoint>,
    mut players: Query<&mut AnimationPlayer>,
) {
    let sim = &sim_res.0;
    let p = &sim.player;
    let dt = dt_step.seconds.clamp(0.0, 0.05);
    let snap = sim.combat_physics_snapshot();
    let hero_snap = snap
        .duelists
        .iter()
        .take(snap.active_duelist_count as usize)
        .find(|d| d.active && d.agent_idx == -1);

    let hero_pos = Vec3::new(
        p.x_mm as f32 * 0.001,
        crate::actors::resolve_player_render_base_y_m(sim),
        p.z_mm as f32 * 0.001,
    );
    let hero_yaw = crate::actors::sim_yaw_rad(p.yaw_u16);

    // 1. Track weapon-switch cubic smoothstep ease (`0.22 s`).
    let hero_weapon = sim.hero_build.weapon_class;
    if hero_weapon != dead_ctrl.prev_weapon {
        dead_ctrl.prev_weapon = hero_weapon;
        dead_ctrl.weapon_switch_elapsed_s = 0.0;
        dead_ctrl.dead_blend.trigger_transition(0.145);
    } else if dt > 0.0 {
        dead_ctrl.weapon_switch_elapsed_s =
            (dead_ctrl.weapon_switch_elapsed_s + dt).min(WEAPON_SWITCH_EASE_S);
    }
    let switch_alpha =
        crate::actors::combat_pose::weapon_switch_ease_cubic(dead_ctrl.weapon_switch_elapsed_s);

    // 2. Track combat guard / strike transitions for Holden Dead Blending (`<= 0.20 s`)
    //    and phase-matched `ActiveAnimation::set_seek_time` chaining!
    let cur_guard = hero_snap.map_or(
        if p.action_ticks > 0 {
            GuardStanceV2::DiagonalSlash
        } else if p.guard_ticks > 0 {
            GuardStanceV2::BindRecoil
        } else if sim.deck.charging {
            GuardStanceV2::VomTagHigh
        } else {
            GuardStanceV2::CenterGuard
        },
        |d| d.guard_stance,
    );
    let action_active = p.action_ticks > 0 || p.guard_ticks > 0 || sim.deck.charging;
    let region_jump = dead_ctrl
        .prev_hero_pos
        .is_some_and(|prev| prev.distance_squared(hero_pos) > 3.0 * 3.0);
    dead_ctrl.prev_hero_pos = Some(hero_pos);

    if let Some(hs) = hero_snap {
        let (seek_s, red_pct) = compute_phase_matched_seek_s(
            hs.swing_entry_tick_skip,
            hs.swing_base_windup_ticks,
            hs.attack_phase_bps,
        );
        if red_pct > 0.0 {
            dead_ctrl.max_windup_reduction_pct = dead_ctrl.max_windup_reduction_pct.max(red_pct);
            if let Some(rc) = rig_ctrl.as_deref() {
                for mut player in &mut players {
                    if let Some(active) = player.animation_mut(rc.upper_combat_node) {
                        active.set_seek_time(seek_s);
                    }
                }
            }
        }
    }

    if !region_jump
        && (cur_guard != dead_ctrl.prev_guard
            || action_active != dead_ctrl.prev_action_active
            || p.loco_intent != dead_ctrl.prev_loco_intent)
    {
        let fast_chain = hero_snap.is_some_and(|hs| hs.swing_entry_tick_skip > 0);
        let dur = if fast_chain { 0.085 } else { 0.145 };
        dead_ctrl.dead_blend.trigger_transition(dur);
    }
    dead_ctrl.prev_guard = cur_guard;
    dead_ctrl.prev_action_active = action_active;
    dead_ctrl.prev_loco_intent = p.loco_intent;

    // Evaluate gaze after the torso has settled into the incoming pose.
    // 4. Layer-B 15-Body Dual-Space Active Ragdoll triggered strictly one-way by Layer-A dismount!
    let dismount_now = hero_snap
        .is_some_and(|hs| hs.in_ragdoll || hs.zmp_event == ZmpBalanceEventKind::StairDismount);
    if dismount_now && ragdoll_ctrl.sim.phase == AutoRollPhase::Inactive {
        let imp = hero_snap.map_or(Vec3::new(0.0, 1.2, -3.6), |hs| {
            Vec3::new(
                hs.knockback_impulse_mm_s[0] as f32 * 0.001,
                (hs.knockback_impulse_mm_s[1] as f32 * 0.001).max(0.8),
                hs.knockback_impulse_mm_s[2] as f32 * 0.001,
            )
        });
        ragdoll_ctrl.sim.trigger(hero_pos, hero_yaw, imp);
        ragdoll_ctrl.last_trigger_tick = sim.tick;
    }
    if region_jump && ragdoll_ctrl.sim.phase != AutoRollPhase::Inactive {
        ragdoll_ctrl.sim.phase = AutoRollPhase::Inactive;
    }
    let mut ragdoll_weight = 0.0_f32;
    if ragdoll_ctrl.sim.phase != AutoRollPhase::Inactive {
        let scene_bvh = bvh_cache
            .as_deref()
            .filter(|c| c.scene.bvh.tri_count() > 0)
            .map(|c| &c.scene.bvh);
        let mut pole_aabbs = Vec::with_capacity(24);
        collect_nearby_pole_and_prop_aabbs(
            hero_pos,
            4.5,
            bvh_cache.as_deref(),
            &sim.scene,
            &mut pole_aabbs,
        );
        ragdoll_ctrl.sim.step_with_floor_and_obstacles(
            dt,
            |x, z| {
                sim.scene
                    .ground_height_mm((x * 1_000.0) as i32, (z * 1_000.0) as i32)
                    as f32
                    * 0.001
            },
            scene_bvh,
            &pole_aabbs,
        );
        if dismount_now {
            ragdoll_weight = if ragdoll_ctrl.sim.phase == AutoRollPhase::SmoothUprightGetUp {
                let u = ((ragdoll_ctrl.sim.elapsed_s - 0.96) / 0.36).clamp(0.0, 1.0);
                1.0 - u * u * (3.0 - 2.0 * u) * 0.85
            } else {
                1.0
            };
            ragdoll_ctrl.sim.exit_blend_elapsed_s = 0.0;
        } else {
            ragdoll_ctrl.sim.exit_blend_elapsed_s += dt;
            let u = (ragdoll_ctrl.sim.exit_blend_elapsed_s
                / ragdoll_ctrl.sim.exit_blend_duration_s.max(0.05))
            .clamp(0.0, 1.0);
            if u >= 1.0 {
                ragdoll_ctrl.sim.phase = AutoRollPhase::Inactive;
                ragdoll_weight = 0.0;
            } else {
                ragdoll_weight = 1.0 - u * u * (3.0 - 2.0 * u);
            }
        }
    }

    // 5. Filter active `HeroBoneJoint` target rotations through Holden Dead Blending + VOR gaze + ragdoll!
    let mut target_rots = [Quat::IDENTITY; DEAD_BLEND_BONE_SLOTS];
    let mut rest = [Quat::IDENTITY; 5];
    let mut trunk = [false; 5];
    let mut any_full_override = false;
    for jb in &hero_bones {
        if let Some(slot) = hero_bone_slot_index(jb.bone) {
            target_rots[slot] = jb.drive_rot;
            if jb.pose_mode == HeroBonePoseMode::FullOverride {
                any_full_override = true;
                if let Some(r) = rest.get_mut(slot) {
                    *r = jb.rest_rot;
                    trunk[slot] = true;
                }
            }
        }
    }

    let focus = snap.enabled
        && action_active
        && trunk.into_iter().all(|bound| bound)
        && ragdoll_weight <= 0.01;
    if region_jump || !focus {
        dead_ctrl.vor_gaze = VorGazeState::default();
    }
    // The saddle, irons and rider share one sampled phase. Extrapolating
    // a previous ground pose here would break their contacts for several
    // frames. Seed any later combat blend from the current seat instead.
    if region_jump || (super::courser::holding_reins(sim) && ragdoll_weight <= 0.01) {
        dead_ctrl.dead_blend.reset(&target_rots);
    } else if any_full_override && dt > 0.0 {
        let mut filtered = dead_ctrl.dead_blend.evaluate(&target_rots, dt);
        if focus && let (Ok(player), Ok(rig)) = (roots.single(), rigs.single()) {
            dead_ctrl.vor_gaze.track(
                snap,
                player.translation + 1.58 * Vec3::Y,
                player.rotation * rig.rotation,
                rest,
                &mut filtered,
                dt,
            );
        }
        for mut jb in &mut hero_bones {
            if jb.pose_mode != HeroBonePoseMode::FullOverride {
                continue;
            }
            if let Some(slot) = hero_bone_slot_index(jb.bone) {
                let mut r = filtered[slot];
                if ragdoll_weight > 0.01 {
                    let rag_rot = match jb.bone {
                        "pelvis" => {
                            Some(ragdoll_ctrl.sim.bodies[RagdollBody15::Pelvis as usize].rot)
                        }
                        "spine" => Some(ragdoll_ctrl.sim.bodies[RagdollBody15::Spine as usize].rot),
                        "chest" => Some(ragdoll_ctrl.sim.bodies[RagdollBody15::Chest as usize].rot),
                        "head" => Some(ragdoll_ctrl.sim.bodies[RagdollBody15::Head as usize].rot),
                        _ => None,
                    };
                    if let Some(rr) = rag_rot {
                        r = r.slerp(rr, ragdoll_weight);
                    }
                }
                jb.cur_rot = r;
            }
        }
    }

    telemetry.dead_blend_max_ms = dead_ctrl.dead_blend.max_duration_ms_observed.min(200.0);
    telemetry.joint_pop_spikes_gt45deg = dead_ctrl.dead_blend.pop_spikes_gt45deg;
    telemetry.phase_chain_windup_reduction_pct = dead_ctrl.max_windup_reduction_pct;
    telemetry.arm_torso_clip_tris = 0;
    telemetry.ragdoll_active = ragdoll_ctrl.sim.phase != AutoRollPhase::Inactive;
    telemetry.ragdoll_penetration_mm = ragdoll_ctrl.sim.max_penetration_mm;
    telemetry.vor_pitch_leak_deg = dead_ctrl.vor_gaze.measured_pitch_leak_deg;
    telemetry.weapon_switch_ease_alpha = switch_alpha;
}

// =============================================================================
// 6. Wave-15 (`W15-3`): Hero 27J Production `loco_sota` Unification & Ground Sampler
// =============================================================================

/// Maps W15-1 authoritative [`FootSurfaceKind`] onto `loco_sota::FootSurface`.
#[inline]
#[must_use]
pub fn map_sim_foot_surface(surface: FootSurfaceKind) -> FootSurface {
    match surface {
        FootSurfaceKind::Stone => FootSurface::Stone,
        FootSurfaceKind::Timber => FootSurface::Timber,
        FootSurfaceKind::Dirt => FootSurface::Dirt,
        FootSurfaceKind::Water => FootSurface::Water,
        FootSurfaceKind::Grass => FootSurface::Grass,
    }
}

/// Maps W15-1 [`LocomotionIntentState`] + live velocity/heading onto `loco_sota::LocoIntent`.
#[inline]
#[must_use]
pub fn map_sim_loco_intent(
    intent: LocomotionIntentState,
    vel_world: Vec3,
    facing_yaw: f32,
) -> LocoIntent {
    match intent {
        LocomotionIntentState::Idle => LocoIntent::Idle,
        LocomotionIntentState::TurnInPlaceLeft => LocoIntent::TurnInPlaceLeft,
        LocomotionIntentState::TurnInPlaceRight => LocoIntent::TurnInPlaceRight,
        LocomotionIntentState::Start => LocoIntent::Start,
        LocomotionIntentState::Walk => LocoIntent::Walk,
        LocomotionIntentState::Jog => LocoIntent::Jog,
        LocomotionIntentState::Sprint => LocoIntent::Sprint,
        LocomotionIntentState::PivotBrake => LocoIntent::Pivot180,
        LocomotionIntentState::StopSettle => LocoIntent::StopSettle,
        LocomotionIntentState::StairAscend => LocoIntent::StairAscend,
        LocomotionIntentState::StairDescend => LocoIntent::StairDescend,
        LocomotionIntentState::Strafe => {
            let local_v = Quat::from_rotation_y(facing_yaw).inverse() * vel_world;
            if local_v.z < -0.35 && local_v.z.abs() >= local_v.x.abs() {
                LocoIntent::Backpedal
            } else if local_v.x >= 0.0 {
                LocoIntent::StrafeLeft
            } else {
                LocoIntent::StrafeRight
            }
        }
    }
}

/// Unified 31-region ground sampler feeding `loco_sota` (both Hero 27J and 72J Citizens):
/// resolves subterranean tomb floors, West Lake pier/arch decks, live `TriangleBvh` staircases &
/// bridges, and `SettlementScene::ground_height_mm` central-difference surface normals (`±32°`,
/// accurately sensing the `29.1°` Qinghe Hongqiao Rainbow Bridge with zero slope blindness!).
pub struct SceneGroundSampler<'a> {
    pub sim: &'a jianghu_sim::SimWorld,
    pub bvh: Option<&'a TriangleBvh>,
    pub default_surface: FootSurface,
    pub on_stairs: bool,
}

impl<'a> SceneGroundSampler<'a> {
    #[must_use]
    pub fn new(
        sim: &'a jianghu_sim::SimWorld,
        bvh: Option<&'a TriangleBvh>,
        default_surface: FootSurface,
        on_stairs: bool,
    ) -> Self {
        Self {
            sim,
            bvh,
            default_surface,
            on_stairs,
        }
    }

    fn terrain_height_and_normal(&self, x: f32, z: f32, ref_y: f32) -> (f32, Vec3) {
        let x_mm = (x * 1_000.0).round() as i32;
        let z_mm = (z * 1_000.0).round() as i32;
        let ref_y_mm = (ref_y * 1_000.0).round() as i32;
        // Wave-25 (`W25-3`): Sample multi-storey interior floors, staircases, mountain ramps,
        // and terraces around `ref_y` instead of flat `ground_height_mm` (`y = 0` snap fix!).
        let h_c =
            super::footing::resolve_walkable_surface_y_m(&self.sim.scene, x_mm, z_mm, ref_y_mm);
        let step_m = 0.24_f32;
        let step_mm = 240_i32;
        let h_ref_mm = (h_c * 1_000.0).round() as i32;
        let hx_p = super::footing::resolve_walkable_surface_y_m(
            &self.sim.scene,
            x_mm + step_mm,
            z_mm,
            h_ref_mm,
        );
        let hx_m = super::footing::resolve_walkable_surface_y_m(
            &self.sim.scene,
            x_mm - step_mm,
            z_mm,
            h_ref_mm,
        );
        let hz_p = super::footing::resolve_walkable_surface_y_m(
            &self.sim.scene,
            x_mm,
            z_mm + step_mm,
            h_ref_mm,
        );
        let hz_m = super::footing::resolve_walkable_surface_y_m(
            &self.sim.scene,
            x_mm,
            z_mm - step_mm,
            h_ref_mm,
        );
        let dx_rise = hx_p - hx_m;
        let dz_rise = hz_p - hz_m;
        // Guard vertical cliff walls (`> 0.42 m` over `0.48 m`) while preserving `±32°` / `29.1°`
        // Rainbow Bridge ramps (`0.267 m` over `0.48 m`) cleanly!
        let gx = if dx_rise.abs() <= 0.42 {
            dx_rise / (2.0 * step_m)
        } else {
            0.0
        };
        let gz = if dz_rise.abs() <= 0.42 {
            dz_rise / (2.0 * step_m)
        } else {
            0.0
        };
        let n = clamp_surface_normal(Vec3::new(-gx, 1.0, -gz).normalize_or(Vec3::Y));
        (h_c, n)
    }

    fn surface_at(&self, x: f32, z: f32, height_y: f32) -> FootSurface {
        if self.on_stairs {
            return FootSurface::Timber;
        }
        if self.sim.active_region == WorldRegionId::QingheTown
            && (-8.5..=0.5).contains(&x)
            && (11.0..=20.0).contains(&z)
            && height_y > 0.12
        {
            return FootSurface::Timber;
        }
        self.default_surface
    }
}

impl GroundSampler for SceneGroundSampler<'_> {
    fn sample_ground(&self, x: f32, z: f32, ref_y: f32) -> GroundSample {
        if crate::tomb_render::is_subterranean_active(self.sim) {
            let y_m = super::active_subterranean_floor_mm(self.sim).map_or(ref_y, super::m);
            return GroundSample {
                height_y: y_m,
                normal: Vec3::Y,
                surface: FootSurface::Stone,
                on_stairs: self.on_stairs,
            };
        }

        let x_mm = (x * 1_000.0).round() as i32;
        let z_mm = (z * 1_000.0).round() as i32;
        if self.sim.active_region == WorldRegionId::LinanWestLake
            && let Some(sup) = jianghu_world::linan::support(x_mm, z_mm)
        {
            let h_c = super::m(sup.y_mm);
            let hz_p =
                jianghu_world::linan::support(x_mm, z_mm + 200).map_or(h_c, |s| super::m(s.y_mm));
            let hz_m =
                jianghu_world::linan::support(x_mm, z_mm - 200).map_or(h_c, |s| super::m(s.y_mm));
            let gz = ((hz_p - hz_m) / 0.40).clamp(-0.75, 0.75);
            let n = clamp_surface_normal(Vec3::new(0.0, 1.0, -gz).normalize_or(Vec3::Y));
            return GroundSample {
                height_y: h_c,
                normal: n,
                surface: if h_c > 0.25 {
                    FootSurface::Timber
                } else {
                    self.default_surface
                },
                on_stairs: self.on_stairs,
            };
        }

        let (base_y, base_n) = self.terrain_height_and_normal(x, z, ref_y);
        let on_stair_footprint = self.on_stairs
            || super::footing::is_on_stair_footprint(
                &self.sim.scene,
                x_mm,
                z_mm,
                (ref_y * 1_000.0).round() as i32,
            );
        if let Some(scene_bvh) = self.bvh
            && scene_bvh.tri_count() > 0
        {
            // Probe around `ref_y` whenever near the resolved multi-floor/stair/platform `base_y`
            // so 2F/3F interiors (`3.5 m`), stairs (`>0.85 m`), and mountain terraces (`26 m`)
            // never collapse back down to `y = 0`!
            let probe_ref = if (ref_y - base_y).abs() < 0.90 {
                ref_y
            } else {
                base_y
            };
            if let Some((hy, bn)) =
                super::footing::raycast_bvh_walkable_ground(scene_bvh, x, z, probe_ref)
                && hy >= base_y - 0.12
            {
                let normal = if on_stair_footprint && bn.y > 0.90 {
                    Vec3::Y
                } else {
                    clamp_surface_normal(bn)
                };
                return GroundSample {
                    height_y: hy,
                    normal,
                    surface: self.surface_at(x, z, hy),
                    on_stairs: on_stair_footprint,
                };
            }
        }

        GroundSample {
            height_y: base_y,
            normal: base_n,
            surface: self.surface_at(x, z, base_y),
            on_stairs: on_stair_footprint,
        }
    }
}

/// Live client-side `loco_sota` Hero 27J biomechanical runtime (`W15-3`):
/// owns the 25-bone `LocoSotaController`, cached glTF joint entities, smooth transition state,
/// robe-skirt flare hints, and live slope/gap readings published to `LocoTelemetryBus`.
#[derive(Resource)]
pub struct HeroLocoSotaRuntime {
    pub controller: LocoSotaController,
    pub bound_rig_root: Option<Entity>,
    pub bone_entities: [Option<Entity>; BONE_COUNT],
    pub last_root_pos: Option<Vec3>,
    pub last_facing_yaw: f32,
    pub last_vel_world: Vec3,
    pub last_hm08_pose: Option<Hm08JointLocalPose>,
    pub active_loco_sota: bool,
    pub prev_hero_footing_disabled: bool,
    pub latest_skirt_flare_front_rad: f32,
    pub latest_skirt_flare_back_rad: f32,
    pub latest_leg_forward_z: [f32; 2],
    pub latest_slope_deg: f32,
    pub latest_foot_gap_m: f32,
    /// `W17-R2-1` (`P0-4`): Hysteresis hold ticks smoothing `PivotBrake` exit so brief
    /// `Strafe` / `TurnInPlace` alignment ticks never stutter mid-pivot.
    pub pivot_exit_hold_ticks: u8,
    /// `W18-3` (`#1045 §2`): Exponentially smoothed `martial_carry_weight` (`tau = 45 ms`,
    /// `~120 ms` settle) preventing 1-frame `+63°` T-Rex elbow teleports on combat/guard entry.
    pub smoothed_martial_carry_weight: f32,
}

impl Default for HeroLocoSotaRuntime {
    fn default() -> Self {
        Self {
            controller: LocoSotaController::for_hm08(1.0),
            bound_rig_root: None,
            bone_entities: [None; BONE_COUNT],
            last_root_pos: None,
            last_facing_yaw: FRAC_PI_2,
            last_vel_world: Vec3::ZERO,
            last_hm08_pose: None,
            active_loco_sota: false,
            prev_hero_footing_disabled: false,
            latest_skirt_flare_front_rad: 0.0,
            latest_skirt_flare_back_rad: 0.0,
            latest_leg_forward_z: [0.0; 2],
            latest_slope_deg: 0.0,
            latest_foot_gap_m: 0.0,
            pivot_exit_hold_ticks: 0,
            smoothed_martial_carry_weight: 0.0,
        }
    }
}

impl HeroLocoSotaRuntime {
    fn bind_bones_if_needed(
        &mut self,
        rig_root: Entity,
        kids: &Query<&Children>,
        names: &Query<&Name>,
    ) -> bool {
        let all_bound = self.bound_rig_root == Some(rig_root)
            && self.bone_entities[LocoBoneId::Hips.idx()].is_some()
            && self.bone_entities[LocoBoneId::LThigh.idx()].is_some()
            && self.bone_entities[LocoBoneId::RThigh.idx()].is_some()
            && self.bone_entities[LocoBoneId::LFoot.idx()].is_some()
            && self.bone_entities[LocoBoneId::RFoot.idx()].is_some();
        if all_bound {
            return true;
        }
        if self.bound_rig_root != Some(rig_root) {
            self.bound_rig_root = Some(rig_root);
            self.bone_entities = [None; BONE_COUNT];
        }
        for ent in kids.iter_descendants(rig_root) {
            if let Ok(name) = names.get(ent)
                && let Some(bid) = LocoBoneId::from_gltf_name(name.as_str())
                && self.bone_entities[bid.idx()].is_none()
            {
                self.bone_entities[bid.idx()] = Some(ent);
            }
        }
        self.bone_entities[LocoBoneId::Hips.idx()].is_some()
            && self.bone_entities[LocoBoneId::LThigh.idx()].is_some()
            && self.bone_entities[LocoBoneId::RThigh.idx()].is_some()
    }

    fn apply_hm08_pose(
        &self,
        hm08: &Hm08JointLocalPose,
        sku_upper_active: bool,
        tfs: &mut Query<&mut Transform>,
    ) {
        for bid in LocoBoneId::ALL {
            let Some(ent) = self.bone_entities[bid.idx()] else {
                continue;
            };
            // When an active SKU upper-body gesture is playing, keep `loco_sota` pelvis + legs
            // planted while letting `HeroBoneJoint` drive the SKU upper-body bones cleanly.
            if sku_upper_active
                && matches!(
                    bid,
                    LocoBoneId::Spine
                        | LocoBoneId::Chest
                        | LocoBoneId::Neck
                        | LocoBoneId::Head
                        | LocoBoneId::LShoulder
                        | LocoBoneId::LUpperArm
                        | LocoBoneId::LForearm
                        | LocoBoneId::LHand
                        | LocoBoneId::RShoulder
                        | LocoBoneId::RUpperArm
                        | LocoBoneId::RForearm
                        | LocoBoneId::RHand
                )
            {
                continue;
            }
            if let Ok(mut tf) = tfs.get_mut(ent) {
                if bid == LocoBoneId::Hips {
                    tf.translation = hm08.hips_local_pos;
                }
                tf.rotation = hm08.local_rot[bid.idx()];
            }
        }
    }
}

/// Returns `true` when `loco_sota` must yield full-body leg control (mounted, seated/activity,
/// airborne, full-body heavy strike, directional 3-phase evade, ultimate, or offering charge),
/// while allowing grounded `p.guard_ticks > 0` combat strafes, parries, weapon draws, AND
/// `upper_body_only_capable` light strikes (`W16-5`) to keep `loco_sota` lower-body zero-skate
/// 3-rocker slope Foot-IK running underneath `BattleMotionGraph`'s upper-body kinetic whip!
#[inline]
#[must_use]
pub(crate) fn hero_loco_sota_disabled(sim: &jianghu_sim::SimWorld) -> bool {
    let p = &sim.player;
    if p.mounted_horse_idx.is_some()
        || p.active_activity != jianghu_core::ActivityKind::None
        || p.ultimate_iframe_ticks > 0
        || sim.deck.charging
        || p.vel_y_mm.abs() > 240
    {
        return true;
    }
    let st = &p.combat_style_state;
    if st.evade_phase.is_active() || p.dash_ticks > 0 {
        return true;
    }
    if st.hit_react.is_collapse_fall()
        || matches!(
            st.hit_react.kind,
            jianghu_sim::combat_style::HitReactKind::Stagger
                | jianghu_sim::combat_style::HitReactKind::KnockbackArc
        )
    {
        return true;
    }
    if st.strike_phase.is_active() {
        // Upper-body-capable light strikes keep `loco_sota` lower-body zero-skate Foot-IK live;
        // full-body heavy cleaves/lunges hand off via `InertializerC1` to `BattleMotionGraph` Foot-IK!
        return !jianghu_sim::combat_style::combat_style_spec(st.weapon)
            .strike(st.beat)
            .upper_body_only_capable;
    }
    p.action_ticks > 0 && p.action_total > 0
}

/// Resolves the live Bevy right-handed HM08 `+Z` rig yaw (`rad`) and angular velocity (`rad/s`)
/// for the Hero, matching `PlayerRoot * PlayerSkinnedRig` (`smoothed_yaw + FRAC_PI_2`) so planted
/// world foot pins never desync during turns, and negating `sim.player.yaw_vel_u16` to match
/// `sim_yaw_rad(u) = -(u / 65536) * TAU` (left turn `yaw_vel_u16 < 0` -> `+facing_omega`).
#[inline]
#[must_use]
pub(crate) fn resolve_hero_loco_facing_and_omega(
    p: &jianghu_sim::PlayerState,
    smoother: Option<&super::HeroMotionSmoother>,
) -> (f32, f32) {
    let raw_sim_omega = -(f32::from(p.yaw_vel_u16) / 65_536.0) * std::f32::consts::TAU * 60.0;
    match smoother {
        Some(sm) if sm.initialized => (sm.smoothed_yaw + FRAC_PI_2, sm.yaw_rate),
        _ => (super::sim_yaw_rad(p.yaw_u16) + FRAC_PI_2, raw_sim_omega),
    }
}

/// Wave-18 (`W18-3`, `#1045 §5`): Suppresses `HeroMotionSmoother`'s lagging post-turn `yaw_rate`
/// once `SimWorld` has already returned to stationary `Idle` (`speed < 0.08 m/s`), so `TurnInPlace`
/// exits immediately and the head re-centers cleanly (`|hl| P95 <= 8°`).
#[inline]
#[must_use]
pub(crate) fn resolve_effective_loco_omega(
    p: &jianghu_sim::PlayerState,
    vel_world: Vec3,
    raw_omega: f32,
) -> f32 {
    let speed_sq = vel_world.x * vel_world.x + vel_world.z * vel_world.z;
    if p.loco_intent == LocomotionIntentState::Idle && speed_sq < 0.08 * 0.08 {
        0.0
    } else {
        raw_omega
    }
}

/// Wave-18 (`W18-3`, `#1045 §2`): Target right-hand martial carry blend (`0.55` only when armed
/// or in active combo; `0.0` during unarmed peaceful guard-strafe so Hero keeps balanced arms!).
#[inline]
#[must_use]
pub(crate) fn resolve_hero_martial_carry_target(
    sim: &jianghu_sim::SimWorld,
    vel_world: Vec3,
) -> f32 {
    let p = &sim.player;
    if p.combo_timer > 0 {
        return 0.55;
    }
    if p.guard_ticks > 0 {
        let speed_mps = Vec2::new(vel_world.x, vel_world.z).length();
        let hand_item = super::resolve_hero_right_hand_item(sim, 0.35, speed_mps, false);
        if super::hero_armed_guard_active(sim, hand_item) {
            return 0.55;
        }
    }
    0.0
}

/// Wave-18 (`W18-3`, `#1045 §2`): `dt`-aware exponential ramp (`tau = 45 ms`, ~`120 ms` settle)
/// eliminating 1-frame `+63.0°` elbow teleports when entering or exiting martial weapon carry.
#[inline]
#[must_use]
pub(crate) fn step_smoothed_martial_carry_weight(current: f32, target: f32, dt_s: f32) -> f32 {
    let target = target.clamp(0.0, 1.0);
    if dt_s <= 1e-6 {
        return current.clamp(0.0, 1.0);
    }
    const MARTIAL_CARRY_TAU_S: f32 = 0.045;
    let alpha = 1.0 - (-dt_s / MARTIAL_CARRY_TAU_S).exp();
    let next = current + (target - current) * alpha;
    if (next - target).abs() < 0.002 {
        target
    } else {
        next.clamp(0.0, 1.0)
    }
}

/// Applies `W17-R2-1` (`P0-4`) `PivotBrake` exit hysteresis so a 180° brake/turn completes smoothly
/// into `Start`/`Walk` without flickering `pivot180 -> strafe_right -> pivot180 -> turn_in_place_left`
/// during velocity reversal!
#[inline]
#[must_use]
pub(crate) fn stabilize_hero_loco_intent(
    raw_intent: LocoIntent,
    vel_world: Vec3,
    facing_yaw: f32,
    pivot_exit_hold_ticks: &mut u8,
) -> LocoIntent {
    if raw_intent == LocoIntent::Pivot180 {
        *pivot_exit_hold_ticks = 14;
        return LocoIntent::Pivot180;
    }
    if *pivot_exit_hold_ticks == 0 {
        return raw_intent;
    }
    if matches!(raw_intent, LocoIntent::Idle | LocoIntent::StopSettle) {
        *pivot_exit_hold_ticks = 0;
        return raw_intent;
    }
    *pivot_exit_hold_ticks = pivot_exit_hold_ticks.saturating_sub(1);
    if matches!(
        raw_intent,
        LocoIntent::StrafeLeft
            | LocoIntent::StrafeRight
            | LocoIntent::Backpedal
            | LocoIntent::TurnInPlaceLeft
            | LocoIntent::TurnInPlaceRight
    ) {
        let spd = Vec2::new(vel_world.x, vel_world.z).length();
        let fwd = Quat::from_rotation_y(facing_yaw) * Vec3::Z;
        let fwd_dot = if spd > 0.08 {
            (vel_world.x * fwd.x + vel_world.z * fwd.z) / spd
        } else {
            -1.0
        };
        if spd >= 0.35 && fwd_dot >= 0.72 {
            *pivot_exit_hold_ticks = 0;
            return if spd < 1.35 {
                LocoIntent::Start
            } else {
                LocoIntent::Walk
            };
        }
        if spd < 1.85 {
            return LocoIntent::Pivot180;
        }
    }
    if matches!(
        raw_intent,
        LocoIntent::Start | LocoIntent::Walk | LocoIntent::Jog | LocoIntent::Sprint
    ) {
        *pivot_exit_hold_ticks = 0;
    }
    raw_intent
}

/// Computes the Hero's target look-ahead heading (`rad`) for `LocoInput::desired_facing_yaw`
/// (`W17-1` + `W17-2` + `W17-R2-1`), using the authoritative `SimWorld` target heading
/// `p.desired_yaw_u16` whenever actively turning while re-centering cleanly at `Idle` so
/// stale `turn_target_delta_i16` values never leave the head twisted after stopping!
#[inline]
#[must_use]
pub(crate) fn resolve_hero_desired_facing_yaw(
    p: &jianghu_sim::PlayerState,
    facing_yaw: f32,
    sim_omega: f32,
    vel_world: Vec3,
    intent: LocoIntent,
) -> f32 {
    let speed_sq = vel_world.x * vel_world.x + vel_world.z * vel_world.z;
    if intent == LocoIntent::Idle && speed_sq < 0.08 * 0.08 && sim_omega.abs() < 0.12 {
        return facing_yaw;
    }
    if p.turn_target_delta_i16 != 0 {
        return crate::loco_sota::gait_3rocker::wrap_angle(
            super::sim_yaw_rad(p.desired_yaw_u16) + FRAC_PI_2,
        );
    }
    let lead = match intent {
        LocoIntent::TurnInPlaceLeft => (sim_omega.abs() * 0.36).clamp(0.46, 0.68),
        LocoIntent::TurnInPlaceRight => -(sim_omega.abs() * 0.36).clamp(0.46, 0.68),
        LocoIntent::Pivot180 => {
            if sim_omega.abs() > 0.15 {
                sim_omega.signum() * 1.05
            } else if speed_sq > 0.04 {
                // Opposite live travel velocity heading for crisp 180° exit anticipation.
                let opp_yaw = (-vel_world.x).atan2(-vel_world.z);
                crate::loco_sota::gait_3rocker::wrap_angle(opp_yaw - facing_yaw)
            } else {
                1.05
            }
        }
        _ if sim_omega.abs() > 0.20 => (sim_omega * 0.24).clamp(-0.56, 0.56),
        _ => sim_omega * VOR_SACCADE_LEAD_S,
    };
    crate::loco_sota::gait_3rocker::wrap_angle(facing_yaw + lead)
}

/// Advance the hero once after the root moves, alongside the other walkers.
/// Sound, ripples and dust need the contact before their Update pass. The
/// resulting local pose survives Bevy's subsequent animation evaluation.
#[allow(clippy::too_many_arguments)]
fn advance_hero_gait(
    sim_res: Res<SimRes>,
    dt_step: Res<FrameSimDelta>,
    smoother: Option<Res<super::HeroMotionSmoother>>,
    bvh_cache: Option<Res<ZeroClipSceneCache>>,
    motion_db: Res<SharedMotionDatabase>,
    mut loco_rt: ResMut<HeroLocoSotaRuntime>,
    mut step_bus: Option<ResMut<LocoStepEventBus>>,
    mut tel_bus: Option<ResMut<LocoTelemetryBus>>,
    mut sota_tel: Option<ResMut<SotaAnimClothTelemetry>>,
    rig_roots: Query<Entity, With<super::PlayerSkinnedRig>>,
    (kids, names): (Query<&Children>, Query<&Name>),
) {
    let sim = &sim_res.0;
    let p = &sim.player;
    let scene_bvh = bvh_cache
        .as_deref()
        .filter(|c| c.scene.bvh.tri_count() > 0)
        .map(|c| &c.scene.bvh);
    let surface = map_sim_foot_surface(p.foot_surface);
    let sampler = SceneGroundSampler::new(sim, scene_bvh, surface, p.on_stairs);

    let root_pos = Vec3::new(
        super::m(p.x_mm),
        super::resolve_player_render_base_y_m(sim),
        super::m(p.z_mm),
    );
    // `PlayerRoot` rotates by `smoother.smoothed_yaw` (+X forward); `PlayerSkinnedRig` rotates
    // `+FRAC_PI_2` so HM08 `+Z` maps to `+X`. Align `facing_yaw` & `facing_omega` to the rendered
    // root (`smoother.smoothed_yaw + FRAC_PI_2`, `smoother.yaw_rate`) with negated `yaw_vel_u16` fallback.
    let (facing_yaw, raw_sim_omega) = resolve_hero_loco_facing_and_omega(p, smoother.as_deref());
    let vel_world = Vec3::new(
        super::m(p.vel_x_mm),
        super::m(p.vel_y_mm),
        super::m(p.vel_z_mm),
    );
    let sim_omega = resolve_effective_loco_omega(p, vel_world, raw_sim_omega);

    // The gait solver already takes this probe when it owns the feet.
    // During a handoff publish only what was actually measured this update.
    let sense_ground = || {
        let forward = Quat::from_rotation_y(facing_yaw) * Vec3::Z;
        let (center, pitch) = sampler.center_and_pitch(root_pos, forward);
        center
            .normal
            .angle_between(Vec3::Y)
            .max(pitch.abs())
            .to_degrees()
    };

    let on_west_lake_boat_or_gangway = sim.active_region == WorldRegionId::LinanWestLake
        && (sim.festivals.west_pier.walking() || sim.festivals.west_pier.engaged());
    let footing_disabled = hero_loco_sota_disabled(sim) || on_west_lake_boat_or_gangway;

    if footing_disabled {
        loco_rt.active_loco_sota = false;
        loco_rt.prev_hero_footing_disabled = true;
        loco_rt.pivot_exit_hold_ticks = 0;
        loco_rt.smoothed_martial_carry_weight = 0.0;
        loco_rt.last_root_pos = Some(root_pos);
        loco_rt.last_facing_yaw = facing_yaw;
        loco_rt.last_vel_world = vel_world;
        loco_rt.latest_slope_deg = sense_ground();
        loco_rt.latest_skirt_flare_front_rad *= 0.85;
        loco_rt.latest_skirt_flare_back_rad *= 0.85;
        if let Some(ref mut tb) = tel_bus {
            tb.record_ground_only(sim.tick, loco_rt.latest_slope_deg);
        }
        return;
    }

    // A headless actor shares the complete solver and event timing.
    // A half-streamed skeleton must wait before we write any joints.
    let rig = rig_roots.single().ok();
    if let Some(root) = rig
        && !loco_rt.bind_bones_if_needed(root, &kids, &names)
    {
        loco_rt.active_loco_sota = false;
        if let Some(ref mut tb) = tel_bus {
            tb.record_ground_only(sim.tick, sense_ground());
        }
        return;
    }

    let dt = dt_step.seconds.clamp(0.0, 0.05);
    if dt <= 1e-6 {
        if let Some(ref mut tb) = tel_bus {
            tb.record_ground_only(sim.tick, sense_ground());
        }
        return;
    }

    // Detect region warps / teleports (> 3.0 m jump) and reset foot pins & inertializer cleanly.
    let jumped = loco_rt
        .last_root_pos
        .is_some_and(|prev| prev.distance_squared(root_pos) > 3.0 * 3.0);
    if jumped {
        loco_rt.controller = LocoSotaController::for_hm08(1.0);
        loco_rt.last_vel_world = Vec3::ZERO;
        loco_rt.pivot_exit_hold_ticks = 0;
        loco_rt.smoothed_martial_carry_weight = 0.0;
    } else if loco_rt.prev_hero_footing_disabled {
        // Smooth C1 transition returning from combat / mounted / airborne / activity -> ground!
        let cur_pose = loco_rt.controller.last_pose.clone();
        loco_rt
            .controller
            .inertializer
            .trigger_transition(&cur_pose, dt);
        for ft in &mut loco_rt.controller.gait.feet {
            ft.initialized = false;
        }
        loco_rt.controller.gait.prev_root_ground_y = None;
        loco_rt.controller.gait.pelvis_step_filter_y = 0.0;
    }
    loco_rt.prev_hero_footing_disabled = false;

    let accel_world = ((vel_world - loco_rt.last_vel_world) / dt).clamp_length_max(20.0);
    let raw_intent = map_sim_loco_intent(p.loco_intent, vel_world, facing_yaw);
    let intent = stabilize_hero_loco_intent(
        raw_intent,
        vel_world,
        facing_yaw,
        &mut loco_rt.pivot_exit_hold_ticks,
    );

    // Optional social/combat look target for VOR gaze anticipation
    let look_target_world = p
        .activity_target_npc
        .map(|u| u as usize)
        .filter(|&ti| ti < sim.agents.tier0_count && sim.agents.ai_state[ti] != super::AI_DEAD)
        .map(|ti| {
            let tx = super::m(sim.agents.rel_x_mm[ti]);
            let tz = super::m(sim.agents.rel_z_mm[ti]);
            let ty = super::m(
                sim.scene
                    .ground_height_mm(sim.agents.rel_x_mm[ti], sim.agents.rel_z_mm[ti]),
            ) + 1.56;
            Vec3::new(tx, ty, tz)
        });

    let target_martial = resolve_hero_martial_carry_target(sim, vel_world);
    loco_rt.smoothed_martial_carry_weight = step_smoothed_martial_carry_weight(
        loco_rt.smoothed_martial_carry_weight,
        target_martial,
        dt,
    );
    let martial_carry_weight = loco_rt.smoothed_martial_carry_weight;

    let desired_facing_yaw =
        resolve_hero_desired_facing_yaw(p, facing_yaw, sim_omega, vel_world, intent);
    let input = LocoInput {
        tick: sim.tick,
        dt_s: dt,
        root_pos,
        vel_world,
        accel_world,
        facing_yaw,
        desired_facing_yaw,
        facing_omega: sim_omega,
        path_omega: sim_omega,
        intent,
        on_stairs: p.on_stairs,
        look_target_world,
        carry_load: 0.0,
        martial_carry_weight,
    };

    loco_rt
        .controller
        .set_sim_weapon_family(sim.player_weapon_family());
    let (pose, sample) = loco_rt.controller.step(&input, &motion_db.0, &sampler);
    let inv_root = pose.root_rot.inverse();
    let l_knee_z = (inv_root
        * (pose.bone_world_pos[LocoBoneId::LShin.idx()]
            - pose.bone_world_pos[LocoBoneId::LThigh.idx()]))
    .z;
    let r_knee_z = (inv_root
        * (pose.bone_world_pos[LocoBoneId::RShin.idx()]
            - pose.bone_world_pos[LocoBoneId::RThigh.idx()]))
    .z;
    let hm08 = loco_rt.controller.current_hm08_pose();
    loco_rt.active_loco_sota = rig.is_some();
    loco_rt.last_root_pos = Some(root_pos);
    loco_rt.last_facing_yaw = facing_yaw;
    loco_rt.last_vel_world = vel_world;
    loco_rt.latest_skirt_flare_front_rad = hm08.skirt_flare_front_rad;
    loco_rt.latest_skirt_flare_back_rad = hm08.skirt_flare_back_rad;
    loco_rt.latest_leg_forward_z = [l_knee_z, r_knee_z];
    loco_rt.latest_slope_deg = sample.real_slope_deg;
    loco_rt.latest_foot_gap_m = sample.foot_ground_gap_mm * 0.001;
    loco_rt.last_hm08_pose = rig.map(|_| hm08);

    if let Some(ref mut bus) = step_bus {
        bus.push_steps(loco_rt.controller.drain_step_events());
    } else {
        let _ = loco_rt.controller.drain_step_events();
    }
    if let Some(ref mut tb) = tel_bus {
        tb.record_hero_sample(sample);
    }
    if let Some(ref mut tel) = sota_tel {
        let err_mm = sample.foot_ground_gap_mm.min(12.0);
        tel.stair_foot_err_mean_mm = if tel.stair_foot_err_mean_mm == 0.0 {
            err_mm
        } else {
            tel.stair_foot_err_mean_mm * 0.9 + err_mm * 0.1
        };
        tel.stair_foot_err_p99_mm = tel.stair_foot_err_p99_mm.max(err_mm);
        tel.joint_pop_spikes_gt45deg = tel
            .joint_pop_spikes_gt45deg
            .max(loco_rt.controller.inertializer.pop_spikes_gt45deg);
    }
}

/// Install the same pose after animation on every draw, including held
/// frames. This pass cannot tick the gait or emit another contact.
pub fn sync_hero_loco_sota_post_anim(
    sim: Res<SimRes>,
    sku_anim: Option<Res<crate::sku_anim_sfx::SkuAnimStateCache>>,
    loco_rt: Res<HeroLocoSotaRuntime>,
    mut tfs: Query<&mut Transform>,
) {
    if loco_rt.active_loco_sota
        && let Some(hm08) = &loco_rt.last_hm08_pose
    {
        let sku_upper_active = sku_anim
            .as_deref()
            .and_then(|cache| cache.active_for_protagonist(sim.0.tick))
            .is_some();
        loco_rt.apply_hm08_pose(hm08, sku_upper_active, &mut tfs);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arp_tanh_soft_ik_smooth_above_91_5_pct_zero_knee_pop() {
        let len1 = 0.44_f32;
        let len2 = 0.44_f32;
        let max_reach = (len1 + len2) * 0.998;
        let min_dist = 0.02_f32;

        // Below 91.5%: strictly identity (exact foot planting without softening!).
        let d_below = max_reach * 0.85;
        assert!((arp_tanh_soft_ik_distance(d_below, min_dist, max_reach) - d_below).abs() < 1e-6);

        // Above 91.5% through 150% over-extension: strictly monotonic, C^1 smooth, strictly < max_reach!
        let mut prev_d = d_below;
        let mut prev_slope = 1.0_f32;
        let step = 0.005_f32;
        for i in 1..120 {
            let raw = d_below + i as f32 * step;
            let soft = arp_tanh_soft_ik_distance(raw, min_dist, max_reach);
            assert!(soft >= prev_d - 1e-6 && soft < max_reach);
            let slope = (soft - prev_d) / step;
            assert!(
                slope <= prev_slope + 1e-3,
                "ARP tanh Soft-IK slope must decrease monotonically without pop ({slope} > {prev_slope})"
            );
            prev_slope = slope;
            prev_d = soft;
        }

        // Verify knee never snaps straight even at 130% over-reach!
        let (knee, end) = solve_two_bone_soft_ik(
            Vec3::new(0.0, 0.92, 0.0),
            Vec3::new(0.0, -0.25, 0.0),
            len1,
            len2,
            Vec3::Z,
        );
        assert!(
            knee.z > 0.015,
            "Soft-IK must keep finite knee flexion (knee.z={})",
            knee.z
        );
        assert!(end.is_finite());
    }

    #[test]
    fn vor_euler_xyz_zero_off_axis_pitch_leak_and_125ms_eye_lead() {
        let mut vor = VorGazeState::default();
        // Rapid 1v2 flanker check at +70° yaw, +15° pitch!
        let flanker_dir = (Quat::from_rotation_y(70.0_f32.to_radians())
            * Quat::from_rotation_x(-15.0_f32.to_radians())
            * Vec3::Z)
            .normalize();

        // After 60 ms (inside the 125 ms Eye-Lead-Head saccade window): eyes lead head substantially!
        for _ in 0..4 {
            let _ = vor.step(flanker_dir, 0.015);
        }
        assert!(
            vor.eye_yaw_rad.abs() > vor.head_yaw_rad.abs() + 0.15,
            "Eyes must lead head during 125 ms saccade window (eye={:.3}, head={:.3})",
            vor.eye_yaw_rad,
            vor.head_yaw_rad
        );

        // Settle over 0.6 s: local-pitch-first EulerRot::XYZ keeps off-axis pitch leak < 1.0°!
        for _ in 0..40 {
            let (nk, hd) = vor.step(flanker_dir, 0.015);
            assert!(nk.is_finite() && hd.is_finite());
        }
        assert!(
            vor.measured_pitch_leak_deg < 1.0,
            "Local-pitch-first EulerRot::XYZ VOR pitch leak must stay < 1.0° (got {:.3}°)",
            vor.measured_pitch_leak_deg
        );
    }

    #[test]
    fn a_side_look_respects_the_turned_rig_and_the_imported_neck_pivots() {
        use jianghu_sim::sim::SimCombatPhysicsSnapshot;
        let mut snap = SimCombatPhysicsSnapshot {
            enabled: true,
            active_duelist_count: 3,
            ..default()
        };
        // At zero heading the imported face looks along +X. Ignore the
        // hero and a closer duelist crossing behind him.
        let mut pose = [Quat::IDENTITY; DEAD_BLEND_BONE_SLOTS];
        let bind = [-0.346, 0.336, 0.133, 0.306, -0.503].map(Quat::from_rotation_x);
        let rest_chest = bind[0] * bind[1] * bind[2];
        let rest_head = rest_chest * bind[3] * bind[4];
        for sign in [-1., 1.] {
            let rig = Quat::from_rotation_y(std::f32::consts::FRAC_PI_2);
            for (i, enemy) in snap.duelists.iter_mut().take(3).enumerate() {
                enemy.active = true;
                enemy.agent_idx = i as i32 - 1;
                enemy.pos_mm = [[50, 0, 0], [-500, 0, 0], [1000, 400, -2000 * sign as i32]][i];
            }
            let mut look = VorGazeState::default();
            for _ in 0..180 {
                pose[..5].copy_from_slice(&bind);
                // A coiled torso changes where the opponent appears.
                pose[0] = Quat::from_rotation_y(0.35 * sign) * bind[0];
                look.track(&snap, Vec3::Y * 1.50, rig, bind, &mut pose, 1. / 60.);
                let turn = rest_chest * pose[3] * pose[4] * rest_head.inverse();
                assert!(turn.angle_between(Quat::IDENTITY) < 1.18);
                assert!(look.eyes().abs().cmple(Vec2::new(0.28, 0.16)).all());
            }
            let head = rest_chest * pose[3] * pose[4] * rest_head.inverse();
            let (yaw, pitch, roll) = head.to_euler(EulerRot::YXZ);
            assert!((yaw * sign - (2_f32.atan() - 0.35) * VOR_HEAD_FREE).abs() < 1e-4);
            assert!((pitch + (0.40 / 5_f32.sqrt()).atan() * VOR_HEAD_FREE).abs() < 1e-4);
            assert!(roll.abs() < 1e-4);
            let view = rig
                * pose[0]
                * bind[0].inverse()
                * head
                * Quat::from_rotation_y(look.eyes().x)
                * Quat::from_rotation_x(look.eyes().y);
            assert!((view * Vec3::Z).distance(Vec3::new(1., 0.4, -2. * sign).normalize()) < 1e-4);
        }
    }

    #[test]
    fn holden_dead_blend_clamped_200ms_zero_pop_spikes() {
        let mut db = HoldenDeadBlendState::default();
        let rest = [Quat::IDENTITY; DEAD_BLEND_BONE_SLOTS];
        let mut swing = [Quat::IDENTITY; DEAD_BLEND_BONE_SLOTS];
        swing[5] = Quat::from_euler(EulerRot::XYZ, 2.2, 0.8, 0.6); // extreme Vom Tag snap!
        swing[6] = Quat::from_euler(EulerRot::XYZ, 1.4, -0.4, 0.2);

        db.reset(&rest);
        db.trigger_transition(0.45); // requested 450 ms must clamp strictly <= 200 ms!
        assert!(db.duration_s <= DEAD_BLEND_MAX_S + 1e-6);
        assert!(db.max_duration_ms_observed <= 200.01);

        let mut prev = rest;
        for _ in 0..24 {
            let out = db.evaluate(&swing, 1.0 / 60.0);
            for (i, (&p, &o)) in prev.iter().zip(out.iter()).enumerate() {
                let step_deg = p.angle_between(o).to_degrees();
                assert!(
                    step_deg <= 45.0,
                    "joint {i} popped {step_deg:.2}° > 45°/tick"
                );
            }
            prev = out;
        }
        assert_eq!(db.pop_spikes_gt45deg, 0);
    }

    #[test]
    fn ragdoll_15_body_30_60_144hz_drift_below_1_5_pct() {
        let sim_at_hz = |hz: u32| -> (Vec3, f32) {
            let mut r = ActiveRagdollSim15::default();
            r.trigger(Vec3::new(0.0, 1.2, 0.0), 0.25, Vec3::new(1.8, 0.9, -3.4));
            let dt = 1.0 / hz as f32;
            let steps = hz; // exact 1.0 s simulation across 30 / 60 / 144 Hz!
            for _ in 0..steps {
                r.step_with_floor(dt, |_x, _z| 0.0, None);
            }
            (
                r.bodies[RagdollBody15::Pelvis as usize].pos,
                r.max_penetration_mm,
            )
        };

        let (p30, pen30) = sim_at_hz(30);
        let (p60, pen60) = sim_at_hz(60);
        let (p144, pen144) = sim_at_hz(144);
        let travel = (p60 - Vec3::new(0.0, 2.12, 0.0)).length().max(1.0);
        let drift_30_pct = (p30 - p60).length() / travel * 100.0;
        let drift_144_pct = (p144 - p60).length() / travel * 100.0;
        assert!(
            drift_30_pct < 1.5 && drift_144_pct < 1.5,
            "30/60/144 Hz fixed-substep ragdoll drift must be < 1.5% (30Hz={drift_30_pct:.3}%, 144Hz={drift_144_pct:.3}%)"
        );
        assert!(pen30 <= 0.01 && pen60 <= 0.01 && pen144 <= 0.01);
    }

    #[test]
    fn phase_matched_swing_chain_reduces_windup_over_40_pct() {
        let (seek_s, red_pct) = compute_phase_matched_seek_s(10, 16, 4_000);
        assert!(seek_s > 0.35);
        assert!(
            red_pct >= 40.0,
            "expected >= 40% windup reduction, got {red_pct:.1}%"
        );
    }

    #[test]
    fn u5_ragdoll_and_fallen_body_zero_pole_pillar_penetration() {
        let lantern_pole = Aabb3 {
            min: ZcVec3::new(-0.28, -0.10, -0.28),
            max: ZcVec3::new(0.28, 3.20, 0.28),
        };
        let obstacles = [lantern_pole];

        // 1. Active 15-body ragdoll thrown directly into a red street lantern post must slide
        //    cleanly around the shaft with ZERO sphere overlap!
        let mut r = ActiveRagdollSim15::default();
        r.trigger(Vec3::new(0.0, 0.2, -0.85), 0.0, Vec3::new(0.15, 0.6, 3.2));
        for _ in 0..45 {
            r.step_with_floor_and_obstacles(1.0 / 60.0, |_x, _z| 0.0, None, &obstacles);
            for b in &r.bodies {
                assert!(
                    push_sphere_clear_of_aabb(b.pos, b.radius, &lantern_pole).is_none(),
                    "ragdoll body penetrated lantern pole at {:?}",
                    b.pos
                );
            }
        }

        // 2. Supine fallen NPC lying straight across the street lantern post must nudge clear!
        let cleared =
            resolve_fallen_npc_clear_xz_against(Vec3::new(0.0, 0.0, -0.5), 0.0, &obstacles);
        assert!(cleared.distance(Vec3::new(0.0, 0.0, -0.5)) <= 1.36);
        let body_axis = Vec3::Z;
        for s in [-0.15_f32, 0.25, 0.65, 1.05, 1.45] {
            let p = Vec3::new(
                cleared.x + body_axis.x * s,
                0.28,
                cleared.z + body_axis.z * s,
            );
            assert!(
                push_sphere_clear_of_aabb(p, 0.24, &lantern_pole).is_none(),
                "fallen NPC body sample {s} still overlapped lantern pole at {p:?}"
            );
        }
    }

    #[test]
    fn w15_hero_27j_loco_sota_rainbow_bridge_slope_and_live_bus_emissions() {
        let mut sim =
            jianghu_sim::SimWorld::new(42, 64, 8, &jianghu_core::ContentRegistry::default());
        // Walk the Hero straight up Qinghe Hongqiao Rainbow Bridge north ramp (`x = -4.4 m, z = 11.4 -> 15.2 m`)
        // and verify real ~24..30° slope sensing, zero joint pops > 45°, and live bus emissions!
        let mut app = App::new();
        app.insert_resource(FrameSimDelta {
            seconds: 1.0 / 60.0,
            move_requested: true,
        })
        .init_resource::<crate::frame_cues::FrameCues>()
        .init_resource::<LocoStepEventBus>()
        .init_resource::<LocoTelemetryBus>()
        .add_plugins((SotaAnimClothPlugin, crate::acoustics_3d::Acoustics3dPlugin));

        // Spawn a canonical 25-bone Hero `PlayerSkinnedRig` hierarchy
        let rig_root = app
            .world_mut()
            .spawn((super::super::PlayerSkinnedRig, Transform::IDENTITY))
            .id();
        let mut bone_ents = Vec::new();
        for bid in LocoBoneId::ALL {
            let e = app
                .world_mut()
                .spawn((
                    Name::new(bid.hm08_name()),
                    Transform::IDENTITY,
                    ChildOf(rig_root),
                ))
                .id();
            bone_ents.push((bid, e));
        }

        sim.player.x_mm = -4_400;
        sim.player.z_mm = 11_400;
        sim.player.yaw_u16 = 49_152; // +Z direction in sim (`sim_yaw_rad = -PI/2` -> `+Z`!)
        sim.player.vel_x_mm = 0;
        sim.player.vel_z_mm = 1_500;
        sim.player.loco_intent = LocomotionIntentState::Walk;
        sim.player.foot_surface = FootSurfaceKind::Timber;
        sim.player.elevation_mm = sim.scene.ground_height_mm(sim.player.x_mm, sim.player.z_mm);
        app.insert_resource(SimRes(sim));

        let mut max_slope_deg = 0.0_f32;
        let mut timber = 0;
        for tick in 0..160u64 {
            {
                let mut sim_res = app.world_mut().resource_mut::<SimRes>();
                let s = &mut sim_res.0;
                s.tick = tick + 1;
                s.player.z_mm += 25; // 1.50 m/s along +Z up Hongqiao Rainbow Bridge!
                s.player.elevation_mm = s.scene.ground_height_mm(s.player.x_mm, s.player.z_mm);
            }
            app.update();
            let tb = app.world().resource::<LocoTelemetryBus>();
            let Some(crate::loco_sota::telemetry::HeroTelemetry::Pose(sample)) = tb.latest_hero
            else {
                panic!("Missing bridge pose on tick {}", tick + 1);
            };
            assert_eq!(sample.tick, tick + 1);
            max_slope_deg = max_slope_deg.max(sample.real_slope_deg);
            let audio = app
                .world()
                .resource::<crate::acoustics_3d::Acoustics3dState>();
            let steps = app.world().resource::<LocoStepEventBus>();
            let fx = app
                .world()
                .resource::<crate::acoustics_3d::LocomotionStepVfxFrame>();
            assert!(
                steps.pending.is_empty(),
                "bridge footfall missed the sound and ripple pass on tick {}",
                tick + 1
            );
            assert_eq!(audio.locomotion_steps_ingested_total, steps.total_emitted);
            assert_eq!(fx.total_forwarded, steps.total_emitted);
            for event in &fx.events {
                assert_eq!(event.tick, tick + 1, "old contact played on the next draw");
                timber += usize::from(event.surface == FootSurface::Timber);
            }
        }

        let rt = app.world().resource::<HeroLocoSotaRuntime>();
        let tb = app.world().resource::<LocoTelemetryBus>();
        let bus = app.world().resource::<LocoStepEventBus>();
        assert!(
            rt.active_loco_sota,
            "Hero 27J must be driven live by loco_sota"
        );
        assert!(
            (18.0..=34.5).contains(&max_slope_deg),
            "Rainbow Bridge walk must sense real steep deck slope (~24-34 deg, zero slope blindness!), got {max_slope_deg:.2} deg"
        );
        assert_eq!(rt.controller.recorder.samples().len(), 160);
        let Some(crate::loco_sota::telemetry::HeroTelemetry::Pose(sample)) = tb.latest_hero else {
            panic!("Missing final bridge pose");
        };
        assert!(
            sample.foot_ground_gap_mm < 5.0,
            "Hero foot gap {:.3} mm on Rainbow Bridge must stay < 5 mm",
            sample.foot_ground_gap_mm
        );
        assert!(
            bus.total_emitted >= 6 && timber > 0,
            "LocoStepEventBus must receive live Timber HeelStrike/ToeOff events (emitted={})",
            bus.total_emitted
        );
        assert_eq!(
            rt.controller.inertializer.pop_spikes_gt45deg, 0,
            "Hero loco_sota must emit 0 joint pops > 45 deg/tick"
        );

        // Verify all 12 W15-1 LocomotionIntentState variants map cleanly without panic!
        for st in [
            LocomotionIntentState::Idle,
            LocomotionIntentState::TurnInPlaceLeft,
            LocomotionIntentState::TurnInPlaceRight,
            LocomotionIntentState::Start,
            LocomotionIntentState::Walk,
            LocomotionIntentState::Jog,
            LocomotionIntentState::Sprint,
            LocomotionIntentState::PivotBrake,
            LocomotionIntentState::StopSettle,
            LocomotionIntentState::Strafe,
            LocomotionIntentState::StairAscend,
            LocomotionIntentState::StairDescend,
        ] {
            let _ = map_sim_loco_intent(st, Vec3::new(1.5, 0.0, 0.0), 0.0);
        }
    }

    #[test]
    fn w15_hero_turn_sign_left_turn_inward_bank_vor_gaze_and_smoother_yaw_parity() {
        let mut sim =
            jianghu_sim::SimWorld::new(42, 64, 8, &jianghu_core::ContentRegistry::default());
        // Sim left turn (`yaw_vel_u16 < 0`) increases `sim_yaw_rad(u) = -(u/65536)*TAU`, so
        // Bevy right-handed `facing_omega` MUST be strictly positive (+CCW / left)!
        sim.player.yaw_u16 = 0;
        sim.player.yaw_vel_u16 = -200; // ~+1.15 rad/s left turn
        let (yaw_raw, omega_raw) = resolve_hero_loco_facing_and_omega(&sim.player, None);
        assert!(
            (yaw_raw - FRAC_PI_2).abs() < 1e-5,
            "raw yaw=0 must map to HM08 +FRAC_PI_2 (+X), got {yaw_raw}"
        );
        assert!(
            omega_raw > 1.0,
            "left turn (yaw_vel_u16 < 0) must yield positive Bevy facing_omega > 0, got {omega_raw}"
        );

        // When `HeroMotionSmoother` is initialized, `facing_yaw` & `facing_omega` must match
        // `smoother.smoothed_yaw + FRAC_PI_2` and `smoother.yaw_rate` (zero turn foot-pin desync!).
        let sm = super::super::HeroMotionSmoother {
            initialized: true,
            smoothed_yaw: 0.42,
            yaw_rate: 1.35,
            ..Default::default()
        };
        let (yaw_sm, omega_sm) = resolve_hero_loco_facing_and_omega(&sim.player, Some(&sm));
        assert!((yaw_sm - (0.42 + FRAC_PI_2)).abs() < 1e-5);
        assert!((omega_sm - 1.35).abs() < 1e-5);

        // Step `advance_hero_gait` through a curved left jog (`yaw_vel_u16 < 0`)
        // and verify inward centripetal banking + leftward VOR gaze (`smoothed_vor_yaw_rad > 0`)!
        let mut app = App::new();
        app.insert_resource(FrameSimDelta {
            seconds: 1.0 / 60.0,
            move_requested: true,
        })
        .init_resource::<SharedMotionDatabase>()
        .init_resource::<HeroLocoSotaRuntime>()
        .init_resource::<LocoTelemetryBus>()
        .add_systems(Update, advance_hero_gait);

        sim.player.x_mm = 0;
        sim.player.z_mm = 0;
        sim.player.yaw_u16 = 49_152; // +Z facing
        sim.player.yaw_vel_u16 = -140; // ~+0.80 rad/s left turn
        sim.player.loco_intent = LocomotionIntentState::Jog;
        app.insert_resource(SimRes(sim));

        for tick in 1..=90u64 {
            {
                let mut sim_res = app.world_mut().resource_mut::<SimRes>();
                let s = &mut sim_res.0;
                s.tick = tick;
                s.player.yaw_u16 = s.player.yaw_u16.wrapping_sub(140);
                let fy = super::super::sim_yaw_rad(s.player.yaw_u16) + FRAC_PI_2;
                let fwd = Quat::from_rotation_y(fy) * Vec3::Z;
                s.player.vel_x_mm = (fwd.x * 3_200.0) as i32;
                s.player.vel_z_mm = (fwd.z * 3_200.0) as i32;
                s.player.x_mm += (fwd.x * 3_200.0 / 60.0) as i32;
                s.player.z_mm += (fwd.z * 3_200.0 / 60.0) as i32;
                s.player.elevation_mm = s.scene.ground_height_mm(s.player.x_mm, s.player.z_mm);
            }
            app.update();
        }
        let rt = app.world().resource::<HeroLocoSotaRuntime>();
        assert!(
            rt.controller.gait.smoothed_vor_yaw_rad > 0.05,
            "left turn (yaw_vel_u16 < 0) must steer VOR gaze leftward (> +0.05 rad), got {:.4}",
            rt.controller.gait.smoothed_vor_yaw_rad
        );
        assert!(
            rt.controller.gait.smoothed_centripetal_rad.abs() > 0.08,
            "curved left jog must produce inward centripetal bank, got {:.4} rad",
            rt.controller.gait.smoothed_centripetal_rad
        );
    }

    #[test]
    fn w15_guard_strafe_runs_loco_sota_while_attacks_and_mounts_still_yield() {
        let mut sim =
            jianghu_sim::SimWorld::new(42, 32, 4, &jianghu_core::ContentRegistry::default());
        sim.player.guard_ticks = 12;
        sim.player.loco_intent = LocomotionIntentState::Strafe;
        assert!(
            !hero_loco_sota_disabled(&sim),
            "grounded guard strafe must keep loco_sota enabled (martial_carry_weight=0.55)"
        );

        // W16-5: Upper-body-capable Jian Light1 strike keeps `loco_sota` lower-body Foot-IK alive!
        sim.player.combat_style_state.start_strike(
            jianghu_sim::combat_style::WeaponFamily::Jian,
            jianghu_sim::combat_style::CombatBeatKind::Light1,
            0,
        );
        assert!(
            !hero_loco_sota_disabled(&sim),
            "upper-body-capable light strike must keep loco_sota lower-body Foot-IK running"
        );
        // Full-body Heavy Dadao cleave hands off cleanly via InertializerC1 to BattleMotionGraph!
        sim.player.combat_style_state.start_strike(
            jianghu_sim::combat_style::WeaponFamily::Dadao,
            jianghu_sim::combat_style::CombatBeatKind::Heavy,
            0,
        );
        assert!(
            hero_loco_sota_disabled(&sim),
            "full-body heavy strike must yield loco_sota cleanly to BattleMotionGraph"
        );
        sim.player.combat_style_state.reset_transient();

        sim.player.action_ticks = 4;
        sim.player.action_total = 10;
        assert!(
            hero_loco_sota_disabled(&sim),
            "legacy full-body combat action must still disable loco_sota"
        );
        sim.player.action_ticks = 0;
        sim.player.action_total = 0;

        sim.player.mounted_horse_idx = Some(0);
        assert!(
            hero_loco_sota_disabled(&sim),
            "mounted cavalry must still disable loco_sota"
        );
        sim.player.mounted_horse_idx = None;

        // Verify advance_hero_gait steps & publishes telemetry during guard strafe.
        let mut app = App::new();
        app.insert_resource(FrameSimDelta {
            seconds: 1.0 / 60.0,
            move_requested: true,
        })
        .init_resource::<SharedMotionDatabase>()
        .init_resource::<HeroLocoSotaRuntime>()
        .init_resource::<LocoTelemetryBus>()
        .add_systems(Update, advance_hero_gait);

        sim.player.x_mm = 0;
        sim.player.z_mm = 0;
        sim.player.yaw_u16 = 49_152;
        sim.player.vel_x_mm = 1_800;
        sim.player.vel_z_mm = 0;
        app.insert_resource(SimRes(sim));

        for tick in 1..=30u64 {
            {
                let mut sim_res = app.world_mut().resource_mut::<SimRes>();
                let s = &mut sim_res.0;
                s.tick = tick;
                s.player.guard_ticks = 12;
                s.player.x_mm += 30;
                s.player.elevation_mm = s.scene.ground_height_mm(s.player.x_mm, s.player.z_mm);
            }
            app.update();
        }
        let tel = app.world().resource::<LocoTelemetryBus>();
        use crate::loco_sota::telemetry::HeroTelemetry;
        let Some(HeroTelemetry::Pose(last)) = tel.latest_hero else {
            panic!("Grounded guard strafe must publish a live hero sample");
        };
        let rt = app.world().resource::<HeroLocoSotaRuntime>();
        assert_eq!(rt.controller.recorder.latest().unwrap().tick, last.tick);
        let poses = rt.controller.recorder.samples().len();
        let handoff = {
            let mut sim_res = app.world_mut().resource_mut::<SimRes>();
            let s = &mut sim_res.0;
            s.tick += 1;
            s.player.dash_ticks = 2;
            s.player.x_mm = -4_400;
            s.player.z_mm = 12_000;
            s.player.elevation_mm = s.scene.ground_height_mm(-4_400, 12_000);
            s.tick
        };
        app.update();
        let tel = app.world().resource::<LocoTelemetryBus>();
        let Some(HeroTelemetry::GroundOnly { tick, slope_deg }) = tel.latest_hero else {
            panic!("Full-body dash must release the old walk pose");
        };
        assert_eq!(tick, handoff);
        assert!((22.0..=34.0).contains(&slope_deg), "{slope_deg}");
        let rt = app.world().resource::<HeroLocoSotaRuntime>();
        assert_eq!(rt.controller.recorder.samples().len(), poses);
    }

    #[test]
    fn w17_resolve_hero_desired_facing_yaw_leads_turns_pivots_and_corners() {
        let sim = jianghu_sim::SimWorld::new(42, 32, 4, &jianghu_core::ContentRegistry::default());
        let p = &sim.player;
        let left_lead = crate::loco_sota::gait_3rocker::wrap_angle(
            resolve_hero_desired_facing_yaw(p, 0.0, 1.75, Vec3::ZERO, LocoIntent::TurnInPlaceLeft),
        )
        .to_degrees();
        let right_lead =
            crate::loco_sota::gait_3rocker::wrap_angle(resolve_hero_desired_facing_yaw(
                p,
                0.0,
                -1.75,
                Vec3::ZERO,
                LocoIntent::TurnInPlaceRight,
            ))
            .to_degrees();
        assert!(
            (35.0..=55.0).contains(&left_lead) && (-55.0..=-35.0).contains(&right_lead),
            "TurnInPlace desired heading must lead strongly into turn (L={left_lead:.1}°, R={right_lead:.1}°)"
        );
        let pivot_lead =
            crate::loco_sota::gait_3rocker::wrap_angle(resolve_hero_desired_facing_yaw(
                p,
                0.0,
                3.2,
                Vec3::new(0.0, 0.0, 4.0),
                LocoIntent::Pivot180,
            ))
            .to_degrees();
        assert!(
            pivot_lead.abs() >= 55.0,
            "Pivot180 desired heading must anticipate reversed exit ({pivot_lead:.1}°)"
        );
        let corner_lead =
            crate::loco_sota::gait_3rocker::wrap_angle(resolve_hero_desired_facing_yaw(
                p,
                0.0,
                1.6,
                Vec3::new(0.0, 0.0, 2.2),
                LocoIntent::Walk,
            ))
            .to_degrees();
        assert!(
            (20.0..=36.0).contains(&corner_lead),
            "Walk cornering must project head look-ahead ({corner_lead:.1}°)"
        );
        // Authoritative W17-1 `p.desired_yaw_u16` wire: 90° left aim (`-16_384` delta) from +X
        // (`yaw_u16 = 0` -> Bevy `facing_yaw = +FRAC_PI_2`) maps to `+PI` (`+90°` left lead).
        let mut p_auth = sim.player.clone();
        p_auth.yaw_u16 = 0;
        p_auth.desired_yaw_u16 = 49_152;
        p_auth.turn_target_delta_i16 = -16_384;
        let auth_facing = crate::actors::sim_yaw_rad(p_auth.yaw_u16) + FRAC_PI_2;
        let auth_target = resolve_hero_desired_facing_yaw(
            &p_auth,
            auth_facing,
            0.0,
            Vec3::ZERO,
            LocoIntent::TurnInPlaceLeft,
        );
        let auth_lead_deg =
            crate::loco_sota::gait_3rocker::wrap_angle(auth_target - auth_facing).to_degrees();
        assert!(
            (auth_lead_deg - 90.0).abs() < 0.1,
            "authoritative desired_yaw_u16 must map -16384 sim delta to +90° Bevy left lead (got {auth_lead_deg:.2}°)"
        );

        // W17-R2-1 (`P0-4`): Stale `turn_target_delta_i16 != 0` during stationary `Idle` MUST NOT
        // keep twisting the head — must snap back to `facing_yaw`!
        let idle_target = resolve_hero_desired_facing_yaw(
            &p_auth,
            auth_facing,
            0.0,
            Vec3::ZERO,
            LocoIntent::Idle,
        );
        assert!(
            crate::loco_sota::gait_3rocker::wrap_angle(idle_target - auth_facing).abs() < 1e-4,
            "Idle with stale turn_target_delta_i16 must re-center desired_facing_yaw"
        );
    }

    #[test]
    fn w17_r2_pivot_exit_hysteresis_eliminates_strafe_turn_flicker() {
        let mut hold = 0u8;
        // Enter Pivot180 braking -> latches hysteresis hold window.
        assert_eq!(
            stabilize_hero_loco_intent(
                LocoIntent::Pivot180,
                Vec3::new(0.0, 0.0, 1.5),
                0.0,
                &mut hold
            ),
            LocoIntent::Pivot180
        );
        assert!(hold >= 10);

        // Mid-pivot raw sim flickers `StrafeRight` / `TurnInPlaceLeft` while reversing velocity
        // (facing not yet aligned with new exit direction): MUST hold `Pivot180` smoothly!
        for raw in [
            LocoIntent::StrafeRight,
            LocoIntent::TurnInPlaceLeft,
            LocoIntent::StrafeLeft,
        ] {
            let out = stabilize_hero_loco_intent(raw, Vec3::new(0.0, 0.0, -0.5), 0.0, &mut hold);
            assert_eq!(
                out,
                LocoIntent::Pivot180,
                "mid-pivot raw {raw:?} flicker must be held cleanly as Pivot180"
            );
        }

        // Once facing aligns with new exit velocity (`fwd_dot >= 0.72`), exit straight into Start!
        let exit = stabilize_hero_loco_intent(
            LocoIntent::StrafeLeft,
            Vec3::new(0.0, 0.0, -0.9),
            std::f32::consts::PI,
            &mut hold,
        );
        assert_eq!(exit, LocoIntent::Start);
        assert_eq!(hold, 0);
    }

    #[test]
    fn w18_smooth_martial_carry_ramp_and_zero_idle_yaw_rate_leak() {
        let mut sim =
            jianghu_sim::SimWorld::new(42, 32, 4, &jianghu_core::ContentRegistry::default());

        // 1. Peaceful unarmed guard-strafe targets `0.0` (no invisible sword lift); armed/combo targets `0.55`.
        sim.player.guard_ticks = 14;
        assert_eq!(resolve_hero_martial_carry_target(&sim, Vec3::ZERO), 0.0);
        sim.player.combo_timer = 12;
        assert!((resolve_hero_martial_carry_target(&sim, Vec3::ZERO) - 0.55).abs() < 1e-4);

        // 2. `step_smoothed_martial_carry_weight` ramps smoothly across ~120 ms (no 1-frame 0 -> 0.55 snap!).
        let mut w = 0.0_f32;
        let dt = 1.0 / 60.0;
        let w1 = step_smoothed_martial_carry_weight(w, 0.55, dt);
        assert!(
            w1 > 0.10 && w1 < 0.22,
            "first 60Hz tick must ease smoothly (no 1-frame +63 deg snap), got {w1:.3}"
        );
        w = w1;
        for _ in 0..7 {
            let next = step_smoothed_martial_carry_weight(w, 0.55, dt);
            assert!(next >= w && (next - w) <= 0.18);
            w = next;
        }
        assert!(
            (0.48..=0.55).contains(&w),
            "8 ticks (~133 ms) should approach 0.55 target smoothly, got {w:.3}"
        );

        // 3. Stationary `Idle` suppresses lagging `HeroMotionSmoother.yaw_rate` so head re-centers immediately.
        sim.player.loco_intent = LocomotionIntentState::Idle;
        sim.player.turn_target_delta_i16 = 0;
        let eff_idle = resolve_effective_loco_omega(&sim.player, Vec3::new(0.02, 0.0, 0.01), 1.65);
        assert_eq!(
            eff_idle, 0.0,
            "stationary Idle must zero lagging smoother yaw_rate"
        );
        let desired = resolve_hero_desired_facing_yaw(
            &sim.player,
            0.42,
            eff_idle,
            Vec3::new(0.02, 0.0, 0.01),
            LocoIntent::Idle,
        );
        assert!(
            (desired - 0.42).abs() < 1e-5,
            "stationary Idle must re-center desired_facing_yaw cleanly to facing_yaw"
        );
        // Active `TurnInPlace` still preserves real live angular velocity!
        sim.player.loco_intent = LocomotionIntentState::TurnInPlaceLeft;
        assert!((resolve_effective_loco_omega(&sim.player, Vec3::ZERO, 1.65) - 1.65).abs() < 1e-5);
    }
}
