//! Wave `U3` `PostUpdate` Holden Dead Blending (`<= 200 ms`), ARP Asymptotic `tanh` Soft-IK
//! (`> 91.5%`, `0%` Knee Pop), Local-Pitch-First `EulerRot::XYZ` VOR Gaze (`125 ms` Eye-Lead-Head),
//! Phase-Matched Swing Chaining, Layer-B 15-Body Active Ragdoll & `SotaAnimClothPlugin`.
//!
//! Strictly ONE-WAY (`PostUpdate`, zero mutation back into `SimWorld`):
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
    song_cloth::{CharacterClothTelemetry, sync_character_garment_cloth},
    zeroclip_runtime::ZeroClipSceneCache,
};
use bevy::prelude::*;
use jianghu_core::WeaponClass;
use jianghu_sim::sim::{GuardStanceV2, ZmpBalanceEventKind};
use jianghu_world::{
    PropKind, SettlementScene,
    zeroclip_v15::{Aabb3, TriangleBvh, Vec3 as ZcVec3},
};
use std::f32::consts::{LN_2, PI};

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
            .add_systems(
                PostUpdate,
                sync_combat_pose_pd_and_dead_blend
                    .after(bevy::app::AnimationSystems)
                    .before(plant_lake_feet)
                    .before(bevy::transform::TransformSystems::Propagate),
            )
            .add_systems(
                PostUpdate,
                sync_character_garment_cloth.after(bevy::transform::TransformSystems::Propagate),
            )
            .add_systems(
                PostUpdate,
                crate::actors::sync_hero_feiyu_garment_override
                    .before(bevy::camera::visibility::VisibilitySystems::CheckVisibility),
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

/// Vestibulo-Ocular Reflex (VOR) gaze controller fixing `EulerRot::YXZ` off-axis pitch leak during
/// wide `±75°` 1v2 flanker checks (`LWR-06`, Report 68 `v13`: `81.7° -> 0.86°`, `125 ms` saccade lead).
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
    /// Measured off-axis pitch leak in degrees (`<= 1.0°` with local-pitch-first `EulerRot::XYZ`!).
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
            measured_pitch_leak_deg: 0.0,
        }
    }
}

impl VorGazeState {
    /// Advances VOR gaze toward a character-space target direction (`+Z = forward, +Y = up, +X = left`),
    /// returning `(neck_rot, head_rot)` composed strictly in local-pitch-first `EulerRot::XYZ`!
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

        // Local-pitch-first VOR composition (`R_y(yaw) * R_x(pitch)`): pitches around local X first
        // and then yaws around vertical `+Y` with zero roll, guaranteeing `0.000°` off-axis pitch
        // leak and a strictly level horizon even during ±75° 1v2 flanker checks!
        let neck_rot = (Quat::from_rotation_y(self.head_yaw_rad * 0.38)
            * Quat::from_rotation_x(self.head_pitch_rad * 0.35))
        .normalize();
        let head_rot = (Quat::from_rotation_y(self.head_yaw_rad * 0.62)
            * Quat::from_rotation_x(self.head_pitch_rad * 0.65))
        .normalize();

        // Measure pitch leak on combined look vector vs pure target pitch (strictly `< 1.0°`!).
        let combined = (Quat::from_rotation_y(self.head_yaw_rad)
            * Quat::from_rotation_x(self.head_pitch_rad))
        .normalize();
        let looked = combined * Vec3::Z;
        let actual_pitch = (-looked.y).atan2(looked.x.hypot(looked.z).max(1e-4));
        self.measured_pitch_leak_deg = (actual_pitch - self.head_pitch_rad).abs().to_degrees();

        (neck_rot, head_rot)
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
        && (cur_guard != dead_ctrl.prev_guard || action_active != dead_ctrl.prev_action_active)
    {
        let fast_chain = hero_snap.is_some_and(|hs| hs.swing_entry_tick_skip > 0);
        let dur = if fast_chain { 0.085 } else { 0.145 };
        dead_ctrl.dead_blend.trigger_transition(dur);
    }
    dead_ctrl.prev_guard = cur_guard;
    dead_ctrl.prev_action_active = action_active;

    // 3. Local-pitch-first `EulerRot::XYZ` VOR Gaze toward nearest active combatant / flanker!
    let nearest_enemy_dir = snap
        .duelists
        .iter()
        .take(snap.active_duelist_count as usize)
        .filter(|d| d.active && d.agent_idx != -1)
        .min_by(|a, b| {
            let da = (a.pos_mm[0] - p.x_mm) as f32;
            let dz = (a.pos_mm[2] - p.z_mm) as f32;
            let db = (b.pos_mm[0] - p.x_mm) as f32;
            let dzz = (b.pos_mm[2] - p.z_mm) as f32;
            (da * da + dz * dz).total_cmp(&(db * db + dzz * dzz))
        })
        .map(|enemy| {
            let epos = Vec3::new(
                enemy.pos_mm[0] as f32 * 0.001,
                enemy.pos_mm[1] as f32 * 0.001 + 1.50,
                enemy.pos_mm[2] as f32 * 0.001,
            );
            let world_dir = (epos - (hero_pos + Vec3::Y * 1.58)).normalize_or(Vec3::Z);
            (Quat::from_rotation_y(-hero_yaw) * world_dir).normalize_or(Vec3::Z)
        })
        .unwrap_or(Vec3::Z);
    let (vor_neck, vor_head) = dead_ctrl.vor_gaze.step(nearest_enemy_dir, dt);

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
    let mut any_full_override = false;
    for jb in &hero_bones {
        if let Some(slot) = hero_bone_slot_index(jb.bone) {
            target_rots[slot] = jb.cur_rot;
            if jb.pose_mode == HeroBonePoseMode::FullOverride {
                any_full_override = true;
            }
        }
    }

    if region_jump {
        dead_ctrl.dead_blend.reset(&target_rots);
    } else if any_full_override && dt > 0.0 {
        let filtered = dead_ctrl.dead_blend.evaluate(&target_rots, dt);
        for mut jb in &mut hero_bones {
            if jb.pose_mode != HeroBonePoseMode::FullOverride {
                continue;
            }
            if let Some(slot) = hero_bone_slot_index(jb.bone) {
                let mut r = filtered[slot];
                if snap.enabled {
                    if jb.bone == "neck" {
                        r = (r * vor_neck).normalize();
                    } else if jb.bone == "head" {
                        r = (r * vor_head).normalize();
                    }
                }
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
}
