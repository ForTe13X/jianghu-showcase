//! Wave-22 (`M130`, Track `W22-Q`): 20-Joint Biomechanical Qinggong (`轻功`) & Vertical Climbing
//! `PostUpdate` Pose Solver (`actors/qinggong_pose.rs`).
//!
//! Zero-overlap architecture:
//! - Mounted cleanly from `main.rs` via `#[path = "actors/qinggong_pose.rs"] pub mod qinggong_pose;`
//!   (ZERO edits to `actors.rs`!).
//! - Runs strictly one-way in `PostUpdate` after BOTH `sync_battle_motion_graph_post_anim` AND
//!   `plant_lake_feet`, and before `pose_gaze` + `TransformSystems::Propagate`:
//!   - When `QinggongClimbMode::Grounded`: yields immediately with zero touch to `loco_sota`,
//!     `BattleMotionGraph`, or `plant_lake_feet`!
//!   - When non-grounded (`CloudLeap`, `AirDash`, `RooftopGlide`, `WaterSkim`, `WallRun`,
//!     `FreeClimb`, `LedgeMantle`, `FeatherRollLand`): drives 20+ HM08 skeleton joints AND overrides
//!     `PlayerSkinnedRig` rotation to completely neutralize `actors.rs:3682`'s discontinuous
//!     `t * 12.6` helicopter spin (bounding yaw rate strictly `<= 720 deg/s <= 900 deg/s`!).
//!   - Locks 4-limb alternating `WallRun` / `FreeClimb` reach strictly to `climb_phase_u16`
//!     (`0.0` limb drift when hanging idle on a cliff/wall/tower!).

use bevy::prelude::*;
use jianghu_sim::{FEATHER_ROLL_TICKS, LEDGE_MANTLE_TICKS, QinggongClimbMode};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

use crate::{
    FrameSimDelta, SimRes,
    actors::{HeroBoneJoint, PlayerSkinnedRig},
};

/// Maximum single-twist duration (`23` ticks ≈ `0.383 s`) for Stage `2..=4` mid-air cloud-steps.
pub const CLOUD_TWIST_TICKS: f32 = 23.0;
/// Bounded single aerial tuck-twist total angle (`0.50 * TAU = 180°` half-turn flourish, peak rate
/// `<= 705 deg/s`, strictly inside the `<= 900 deg/s` zero-helicopter-spin gate).
pub const CLOUD_TWIST_TOTAL_RAD: f32 = PI;

/// Extra non-`HeroBoneJoint` HM08 shoulder & hand bones discovered lazily on `PlayerSkinnedRig`
/// so total driven joints reach `17 + 4 = 21` (`>= 20` joints).
const EXTRA_BONE_NAMES: [&str; 4] = ["L_Shoulder", "R_Shoulder", "L_Hand", "R_Hand"];

/// Plugin registering the Wave-22 Qinggong & Vertical Climbing `PostUpdate` pose solver.
pub struct QinggongPosePlugin;

impl Plugin for QinggongPosePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<QinggongPoseRuntime>()
            .init_resource::<QinggongPoseTelemetry>()
            .add_systems(
                PostUpdate,
                sync_hero_qinggong_climb_pose_post_anim
                    .after(crate::actors::battle_motion::sync_battle_motion_graph_post_anim)
                    .after(crate::actors::footing::plant_lake_feet)
                    .before(crate::actors::presence::pose_gaze)
                    .before(bevy::transform::TransformSystems::Propagate),
            );
    }
}

/// Zero-alloc cached bone entities & smooth blend state for `QinggongPosePlugin`.
#[derive(Resource, Default)]
pub struct QinggongPoseRuntime {
    cached_rig: Option<Entity>,
    extra_bones: [Option<(Entity, Quat)>; 4],
    blend_weight: f32,
    prev_effective_yaw_rad: Option<f32>,
    prev_world_pos_m: Option<Vec3>,
    last_active_mode: QinggongClimbMode,
}

/// Live client telemetry published every frame for showcase logging & QA anti-spin auditing.
#[derive(Resource, Clone, Copy, Debug, Default)]
pub struct QinggongPoseTelemetry {
    pub active_mode: QinggongClimbMode,
    pub active_joints_driven: u8,
    pub pose_override_active: bool,
    pub effective_yaw_deg: f32,
    pub yaw_rate_dps: f32,
    pub max_ordinary_jump_yaw_rate_dps: f32,
    pub climb_hand_reach_delta_m: f32,
    pub rig_extra_yaw_rad: f32,
}

/// Evaluated 21-joint Qinggong / Climbing pose snapshot (pure function, headless-testable).
#[derive(Clone, Copy, Debug, Default)]
pub struct QinggongRigPose {
    pub rig_y_offset_m: f32,
    pub rig_pitch_rad: f32,
    pub rig_roll_rad: f32,
    pub rig_extra_yaw_rad: f32,
    pub pelvis_pos: Vec3,
    pub pelvis_euler: Vec3,
    pub spine: Vec3,
    pub chest: Vec3,
    pub neck: Vec3,
    pub head: Vec3,
    pub shoulder_l: Vec3,
    pub upper_arm_l: Vec3,
    pub forearm_l: Vec3,
    pub hand_l: Vec3,
    pub thumb_l: Vec3,
    pub shoulder_r: Vec3,
    pub upper_arm_r: Vec3,
    pub forearm_r: Vec3,
    pub hand_r: Vec3,
    pub thumb_r: Vec3,
    pub thigh_l: Vec3,
    pub shin_l: Vec3,
    pub foot_l: Vec3,
    pub thigh_r: Vec3,
    pub shin_r: Vec3,
    pub foot_r: Vec3,
    pub climb_hand_reach_delta_m: f32,
}

impl QinggongRigPose {
    /// Looks up the local XYZ euler offset for a canonical `HeroBoneJoint::bone` slot.
    #[must_use]
    pub fn canonical_slot_delta(&self, bone: &str) -> (Vec3, Vec3) {
        match bone {
            "pelvis" => (self.pelvis_pos, self.pelvis_euler),
            "spine" => (Vec3::ZERO, self.spine),
            "chest" => (Vec3::ZERO, self.chest),
            "neck" => (Vec3::ZERO, self.neck),
            "head" => (Vec3::ZERO, self.head),
            "upper_arm_l" => (Vec3::ZERO, self.upper_arm_l),
            "forearm_l" => (Vec3::ZERO, self.forearm_l),
            "thumb_l" => (Vec3::ZERO, self.thumb_l),
            "upper_arm_r" => (Vec3::ZERO, self.upper_arm_r),
            "forearm_r" => (Vec3::ZERO, self.forearm_r),
            "thumb_r" => (Vec3::ZERO, self.thumb_r),
            "thigh_l" => (Vec3::ZERO, self.thigh_l),
            "shin_l" => (Vec3::ZERO, self.shin_l),
            "foot_l" => (Vec3::ZERO, self.foot_l),
            "thigh_r" => (Vec3::ZERO, self.thigh_r),
            "shin_r" => (Vec3::ZERO, self.shin_r),
            "foot_r" => (Vec3::ZERO, self.foot_r),
            _ => (Vec3::ZERO, Vec3::ZERO),
        }
    }

    #[must_use]
    pub fn extra_bone_euler(&self, idx: usize) -> Vec3 {
        match idx {
            0 => self.shoulder_l,
            1 => self.shoulder_r,
            2 => self.hand_l,
            3 => self.hand_r,
            _ => Vec3::ZERO,
        }
    }

    /// True if every joint offset vector is strictly finite (`!is_nan && !is_infinite`).
    #[must_use]
    pub fn all_finite(&self) -> bool {
        [
            self.pelvis_pos,
            self.pelvis_euler,
            self.spine,
            self.chest,
            self.neck,
            self.head,
            self.shoulder_l,
            self.upper_arm_l,
            self.forearm_l,
            self.hand_l,
            self.thumb_l,
            self.shoulder_r,
            self.upper_arm_r,
            self.forearm_r,
            self.hand_r,
            self.thumb_r,
            self.thigh_l,
            self.shin_l,
            self.foot_l,
            self.thigh_r,
            self.shin_r,
            self.foot_r,
        ]
        .iter()
        .all(|v| v.is_finite())
            && self.rig_y_offset_m.is_finite()
            && self.rig_pitch_rad.is_finite()
            && self.rig_roll_rad.is_finite()
            && self.rig_extra_yaw_rad.is_finite()
    }
}

#[inline]
fn smoothstep(t: f32) -> f32 {
    let x = t.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

#[inline]
fn wrap_angle_rad(a: f32) -> f32 {
    let mut r = (a + PI).rem_euclid(TAU) - PI;
    if r <= -PI {
        r += TAU;
    }
    r
}

/// Pure-function 21-joint biomechanical evaluator for all 8 active Qinggong & Climbing modes.
///
/// Guarantees:
/// - `CloudLeap` Stage 1 has `0.0` extra spin (`0` helicopter spin on ordinary jumps!).
/// - `CloudLeap` Stage `2..=4` executes a bounded single 0.38s tuck-twist (`<= 705 deg/s`).
/// - `WallRun` & `FreeClimb` limb cycles depend STRICTLY on `climb_phase_u16` (`0` sliding!).
#[allow(clippy::too_many_arguments)]
#[must_use]
pub fn eval_qinggong_joint_offsets(
    mode: QinggongClimbMode,
    cloud_stage: u8,
    mode_ticks: u16,
    vel_y_mps: f32,
    speed_mps: f32,
    climb_phase_u16: u16,
    water_skim_phase_u16: u16,
    yaw_rate_rad_s: f32,
) -> QinggongRigPose {
    let mut pose = QinggongRigPose::default();
    let ticks_f = f32::from(mode_ticks);

    match mode {
        QinggongClimbMode::Grounded => {}

        QinggongClimbMode::CloudLeap => {
            let rising = vel_y_mps >= 0.0;
            let stage_u = smoothstep(ticks_f / CLOUD_TWIST_TICKS);
            // Stage 1: ZERO spin! Stage 2..=4: crisp single 180° bounded tuck-twist (<= 705 deg/s).
            let twist_sign = if cloud_stage.is_multiple_of(2) {
                1.0
            } else {
                -1.0
            };
            pose.rig_extra_yaw_rad = if cloud_stage >= 2 {
                twist_sign * stage_u * CLOUD_TWIST_TOTAL_RAD
            } else {
                0.0
            };
            let tuck = if rising {
                (1.0 - (ticks_f / 26.0).clamp(0.0, 1.0)) * 0.85 + 0.15
            } else {
                0.25
            };
            pose.rig_pitch_rad = if rising { -0.10 } else { 0.14 };
            pose.rig_roll_rad = (-yaw_rate_rad_s * 0.06).clamp(-0.18, 0.18);
            pose.pelvis_pos = Vec3::new(0.0, if rising { 0.05 * tuck } else { -0.04 }, 0.0);
            pose.spine = Vec3::new(0.16 + 0.10 * (1.0 - tuck), 0.12 * twist_sign * tuck, 0.0);
            pose.chest = Vec3::new(0.12, 0.16 * twist_sign * tuck, pose.rig_roll_rad * 0.45);
            pose.neck = Vec3::new(-0.10, -0.10 * twist_sign * tuck, 0.0);
            pose.head = Vec3::new(-0.12, -0.12 * twist_sign * tuck, 0.0);
            // Graceful crane-arm martial poise
            pose.shoulder_l = Vec3::new(0.0, 0.0, -0.18);
            pose.upper_arm_l = Vec3::new(-0.34, 0.0, -0.58 - 0.18 * tuck);
            pose.forearm_l = Vec3::new(0.46, 0.0, -0.12);
            pose.hand_l = Vec3::new(-0.18, 0.0, -0.14);
            pose.shoulder_r = Vec3::new(0.0, 0.0, 0.18);
            pose.upper_arm_r = Vec3::new(-0.24, 0.0, 0.56 + 0.18 * tuck);
            pose.forearm_r = Vec3::new(0.52, 0.0, 0.12);
            pose.hand_r = Vec3::new(-0.16, 0.0, 0.14);
            // Lead knee tucked high, trailing leg swept cleanly behind (zero static scissor lock!)
            pose.thigh_l = Vec3::new(-0.82 * tuck - 0.22, 0.0, -0.08);
            pose.shin_l = Vec3::new(1.18 * tuck + 0.28, 0.0, 0.0);
            pose.foot_l = Vec3::new(0.36, 0.0, 0.0);
            pose.thigh_r = Vec3::new(0.28 - 0.16 * tuck, 0.0, 0.08);
            pose.shin_r = Vec3::new(0.62 * tuck + 0.24, 0.0, 0.0);
            pose.foot_r = Vec3::new(0.42, 0.0, 0.0);
        }

        QinggongClimbMode::AirDash => {
            let u = smoothstep(ticks_f / 11.0);
            let surge = (1.0 - u * 0.25).clamp(0.5, 1.0);
            pose.rig_pitch_rad = 0.26 * surge;
            pose.rig_roll_rad = (-yaw_rate_rad_s * 0.08).clamp(-0.26, 0.26);
            pose.pelvis_pos = Vec3::new(0.0, 0.03, 0.0);
            pose.spine = Vec3::new(0.34 * surge, 0.16, 0.0);
            pose.chest = Vec3::new(0.26 * surge, 0.18, pose.rig_roll_rad * 0.5);
            pose.neck = Vec3::new(-0.24, -0.14, 0.0);
            pose.head = Vec3::new(-0.26, -0.12, 0.0);
            pose.shoulder_l = Vec3::new(0.0, 0.0, -0.14);
            pose.upper_arm_l = Vec3::new(0.46, 0.0, -0.44);
            pose.forearm_l = Vec3::new(0.28, 0.0, -0.10);
            pose.hand_l = Vec3::new(-0.14, 0.0, -0.10);
            pose.shoulder_r = Vec3::new(0.0, 0.0, 0.14);
            pose.upper_arm_r = Vec3::new(0.52, 0.0, 0.44);
            pose.forearm_r = Vec3::new(0.24, 0.0, 0.10);
            pose.hand_r = Vec3::new(-0.14, 0.0, 0.10);
            pose.thigh_l = Vec3::new(-0.78, 0.0, -0.06);
            pose.shin_l = Vec3::new(1.12, 0.0, 0.0);
            pose.foot_l = Vec3::new(0.38, 0.0, 0.0);
            pose.thigh_r = Vec3::new(0.46, 0.0, 0.06);
            pose.shin_r = Vec3::new(0.32, 0.0, 0.0);
            pose.foot_r = Vec3::new(0.48, 0.0, 0.0);
        }

        QinggongClimbMode::RooftopGlide => {
            let flutter = (ticks_f * 0.18).sin();
            let bank = (-yaw_rate_rad_s * 0.14).clamp(-0.34, 0.34);
            pose.rig_pitch_rad = 0.22;
            pose.rig_roll_rad = bank;
            pose.pelvis_pos = Vec3::new(0.0, 0.04 + flutter * 0.015, 0.0);
            pose.spine = Vec3::new(0.20, 0.0, bank * 0.35);
            pose.chest = Vec3::new(0.18, 0.0, bank * 0.40);
            pose.neck = Vec3::new(-0.18, 0.0, -bank * 0.30);
            pose.head = Vec3::new(-0.16, 0.0, -bank * 0.30);
            // Iconic wide crane-wing sleeve glide!
            pose.shoulder_l = Vec3::new(0.0, 0.0, -0.26);
            pose.upper_arm_l = Vec3::new(-0.12 + flutter * 0.05, 0.0, -1.16 + bank * 0.22);
            pose.forearm_l = Vec3::new(0.22, 0.0, -0.18 + flutter * 0.04);
            pose.hand_l = Vec3::new(-0.22, 0.0, -0.16);
            pose.shoulder_r = Vec3::new(0.0, 0.0, 0.26);
            pose.upper_arm_r = Vec3::new(-0.12 - flutter * 0.05, 0.0, 1.16 + bank * 0.22);
            pose.forearm_r = Vec3::new(0.22, 0.0, 0.18 - flutter * 0.04);
            pose.hand_r = Vec3::new(-0.22, 0.0, 0.16);
            // Graceful swept crane legs
            pose.thigh_l = Vec3::new(0.26 + flutter * 0.04, 0.0, -0.08);
            pose.shin_l = Vec3::new(0.54, 0.0, 0.0);
            pose.foot_l = Vec3::new(0.46, 0.0, 0.0);
            pose.thigh_r = Vec3::new(0.38 - flutter * 0.04, 0.0, 0.08);
            pose.shin_r = Vec3::new(0.76, 0.0, 0.0);
            pose.foot_r = Vec3::new(0.50, 0.0, 0.0);
        }

        QinggongClimbMode::WaterSkim => {
            let phase = (f32::from(water_skim_phase_u16) / 65_536.0) * TAU;
            let s = phase.sin();
            let c = phase.cos();
            let stride_amp = (speed_mps / 6.0).clamp(0.45, 1.0);
            let bank = (-yaw_rate_rad_s * 0.09).clamp(-0.22, 0.22);
            pose.rig_y_offset_m = 0.03 + s.abs() * 0.045;
            pose.rig_pitch_rad = 0.24;
            pose.rig_roll_rad = bank;
            pose.pelvis_pos = Vec3::new(0.0, -0.10 + c.abs() * 0.03, 0.0);
            pose.spine = Vec3::new(0.28, -s * 0.14 * stride_amp, bank * 0.3);
            pose.chest = Vec3::new(0.22, -s * 0.16 * stride_amp, bank * 0.35);
            pose.neck = Vec3::new(-0.22, s * 0.12 * stride_amp, 0.0);
            pose.head = Vec3::new(-0.22, s * 0.10 * stride_amp, 0.0);
            // Low sweeping balance arms
            pose.shoulder_l = Vec3::new(0.0, 0.0, -0.16);
            pose.upper_arm_l = Vec3::new(0.36 + s * 0.36 * stride_amp, 0.0, -0.62);
            pose.forearm_l = Vec3::new(0.44, 0.0, -0.10);
            pose.hand_l = Vec3::new(-0.18, 0.0, -0.12);
            pose.shoulder_r = Vec3::new(0.0, 0.0, 0.16);
            pose.upper_arm_r = Vec3::new(0.36 - s * 0.36 * stride_amp, 0.0, 0.62);
            pose.forearm_r = Vec3::new(0.44, 0.0, 0.10);
            pose.hand_r = Vec3::new(-0.18, 0.0, 0.12);
            // Crisp alternating toe-tap stride locked strictly to water_skim_phase_u16
            pose.thigh_l = Vec3::new(-0.32 - s * 0.62 * stride_amp, 0.0, -0.06);
            pose.shin_l = Vec3::new(0.68 + (-s).max(0.0) * 0.56 * stride_amp, 0.0, 0.0);
            pose.foot_l = Vec3::new(0.36 + s * 0.22, 0.0, 0.0);
            pose.thigh_r = Vec3::new(-0.32 + s * 0.62 * stride_amp, 0.0, 0.06);
            pose.shin_r = Vec3::new(0.68 + s.max(0.0) * 0.56 * stride_amp, 0.0, 0.0);
            pose.foot_r = Vec3::new(0.36 - s * 0.22, 0.0, 0.0);
        }

        QinggongClimbMode::WallRun => {
            let phase = (f32::from(climb_phase_u16) / 65_536.0) * TAU;
            let s = phase.sin();
            pose.rig_pitch_rad = -0.22; // Lean forward into vertical wall face!
            pose.pelvis_pos = Vec3::new(0.0, -0.04, 0.06);
            pose.spine = Vec3::new(-0.12, s * 0.12, 0.0);
            pose.chest = Vec3::new(-0.10, s * 0.14, 0.0);
            pose.neck = Vec3::new(-0.18, -s * 0.08, 0.0);
            pose.head = Vec3::new(-0.22, -s * 0.08, 0.0);
            // Energetic vertical wall-sprint arm drive locked strictly to climb_phase_u16
            pose.shoulder_l = Vec3::new(-0.18 - s * 0.12, 0.0, -0.10);
            pose.upper_arm_l = Vec3::new(-1.12 - s * 0.48, 0.0, -0.22);
            pose.forearm_l = Vec3::new(0.95 + s * 0.20, 0.0, 0.0);
            pose.hand_l = Vec3::new(-0.26, 0.0, 0.0);
            pose.shoulder_r = Vec3::new(-0.18 + s * 0.12, 0.0, 0.10);
            pose.upper_arm_r = Vec3::new(-1.12 + s * 0.48, 0.0, 0.22);
            pose.forearm_r = Vec3::new(0.95 - s * 0.20, 0.0, 0.0);
            pose.hand_r = Vec3::new(-0.26, 0.0, 0.0);
            // High rapid vertical stepping knees
            pose.thigh_l = Vec3::new(-0.88 + s * 0.56, 0.0, -0.08);
            pose.shin_l = Vec3::new(1.18 - s * 0.40, 0.0, 0.0);
            pose.foot_l = Vec3::new(-0.34, 0.0, 0.0);
            pose.thigh_r = Vec3::new(-0.88 - s * 0.56, 0.0, 0.08);
            pose.shin_r = Vec3::new(1.18 + s * 0.40, 0.0, 0.0);
            pose.foot_r = Vec3::new(-0.34, 0.0, 0.0);
            pose.climb_hand_reach_delta_m = (s * 0.28).abs();
        }

        QinggongClimbMode::FreeClimb => {
            // 4-limb contralateral climbing locked STRICTLY to `climb_phase_u16` (`0` sliding!)
            let phase = (f32::from(climb_phase_u16) / 65_536.0) * TAU;
            let s = phase.sin();
            let c = phase.cos();
            pose.rig_pitch_rad = -0.08;
            pose.pelvis_pos = Vec3::new(c * 0.04, -0.02, 0.10);
            pose.pelvis_euler = Vec3::new(0.0, s * 0.10, -c * 0.06);
            pose.spine = Vec3::new(0.06, -s * 0.08, c * 0.05);
            pose.chest = Vec3::new(0.06, -s * 0.12, c * 0.06);
            pose.neck = Vec3::new(-0.20, 0.0, 0.0);
            pose.head = Vec3::new(-0.28, s * 0.06, 0.0); // Looking up toward the next handhold!
            // Contralateral hand reach: L_Arm up when s > 0, R_Arm pulls down!
            pose.shoulder_l = Vec3::new(-0.24 - s * 0.18, 0.0, -0.14);
            pose.upper_arm_l = Vec3::new(-1.55 - s * 0.52, 0.0, -0.34);
            pose.forearm_l = Vec3::new(0.88 + s * 0.36, 0.0, 0.14);
            pose.hand_l = Vec3::new(-0.42, 0.0, 0.0);
            pose.thumb_l = Vec3::new(0.32, 0.0, 0.0);
            pose.shoulder_r = Vec3::new(-0.24 + s * 0.18, 0.0, 0.14);
            pose.upper_arm_r = Vec3::new(-1.55 + s * 0.52, 0.0, 0.34);
            pose.forearm_r = Vec3::new(0.88 - s * 0.36, 0.0, -0.14);
            pose.hand_r = Vec3::new(-0.42, 0.0, 0.0);
            pose.thumb_r = Vec3::new(0.32, 0.0, 0.0);
            // Contralateral foothold push: R_Leg drives up while L_Arm reaches!
            pose.thigh_l = Vec3::new(-0.76 + s * 0.44, 0.0, -0.16);
            pose.shin_l = Vec3::new(1.06 - s * 0.38, 0.0, 0.0);
            pose.foot_l = Vec3::new(-0.30, 0.0, 0.0);
            pose.thigh_r = Vec3::new(-0.76 - s * 0.44, 0.0, 0.16);
            pose.shin_r = Vec3::new(1.06 + s * 0.38, 0.0, 0.0);
            pose.foot_r = Vec3::new(-0.30, 0.0, 0.0);
            pose.climb_hand_reach_delta_m = (s * 0.34).abs();
        }

        QinggongClimbMode::LedgeMantle => {
            let u = (ticks_f / f32::from(LEDGE_MANTLE_TICKS)).clamp(0.0, 1.0);
            let press = (u * PI).sin();
            let knee_up = smoothstep((u - 0.20) / 0.50) * (1.0 - smoothstep((u - 0.72) / 0.28));
            pose.rig_pitch_rad = 0.26 * press;
            pose.pelvis_pos = Vec3::new(0.0, -0.08 * (1.0 - u), 0.04 * press);
            pose.spine = Vec3::new(0.36 * press, 0.0, 0.0);
            pose.chest = Vec3::new(0.28 * press, 0.0, 0.0);
            pose.neck = Vec3::new(-0.18 * press, 0.0, 0.0);
            pose.head = Vec3::new(-0.16 * press, 0.0, 0.0);
            // Press down strongly on eaves/balcony lip then release to upright stance
            let arm_push = 1.0 - u;
            pose.shoulder_l = Vec3::new(-0.16 * press, 0.0, -0.14 * press);
            pose.upper_arm_l = Vec3::new(-1.15 * arm_push + 0.25 * press, 0.0, -0.28 * press);
            pose.forearm_l = Vec3::new(0.82 * press, 0.0, 0.0);
            pose.hand_l = Vec3::new(-0.55 * press, 0.0, 0.0);
            pose.shoulder_r = Vec3::new(-0.16 * press, 0.0, 0.14 * press);
            pose.upper_arm_r = Vec3::new(-1.15 * arm_push + 0.25 * press, 0.0, 0.28 * press);
            pose.forearm_r = Vec3::new(0.82 * press, 0.0, 0.0);
            pose.hand_r = Vec3::new(-0.55 * press, 0.0, 0.0);
            // Vault lead knee up cleanly onto rooftop/balcony
            pose.thigh_l = Vec3::new(-1.18 * knee_up, 0.0, -0.10 * knee_up);
            pose.shin_l = Vec3::new(1.36 * knee_up, 0.0, 0.0);
            pose.foot_l = Vec3::new(-0.22 * knee_up, 0.0, 0.0);
            pose.thigh_r = Vec3::new(-0.42 * press, 0.0, 0.08 * press);
            pose.shin_r = Vec3::new(0.74 * press, 0.0, 0.0);
        }

        QinggongClimbMode::FeatherRollLand => {
            let u = (ticks_f / f32::from(FEATHER_ROLL_TICKS)).clamp(0.0, 1.0);
            let tuck_env = (u * PI).sin();
            // Smooth tucked forward shoulder somersault (full 360° pitch roll in 14 ticks)
            pose.rig_y_offset_m = -0.34 * tuck_env;
            pose.rig_pitch_rad = smoothstep(u) * TAU;
            pose.rig_roll_rad = 0.22 * tuck_env;
            pose.pelvis_pos = Vec3::new(0.0, -0.18 * tuck_env, 0.0);
            pose.spine = Vec3::new(0.54 * tuck_env, 0.16 * tuck_env, 0.12 * tuck_env);
            pose.chest = Vec3::new(0.46 * tuck_env, 0.14 * tuck_env, 0.10 * tuck_env);
            pose.neck = Vec3::new(0.32 * tuck_env, 0.0, 0.0);
            pose.head = Vec3::new(0.38 * tuck_env, 0.0, 0.0);
            // Arms tucked across shoulder for wuxia ukemi roll
            pose.upper_arm_l = Vec3::new(-0.92 * tuck_env, 0.0, 0.24 * tuck_env);
            pose.forearm_l = Vec3::new(1.32 * tuck_env, 0.0, 0.18 * tuck_env);
            pose.upper_arm_r = Vec3::new(-0.84 * tuck_env, 0.0, -0.24 * tuck_env);
            pose.forearm_r = Vec3::new(1.26 * tuck_env, 0.0, -0.18 * tuck_env);
            // Knees tucked cleanly to chest
            pose.thigh_l = Vec3::new(-1.38 * tuck_env, 0.0, -0.06 * tuck_env);
            pose.shin_l = Vec3::new(1.78 * tuck_env, 0.0, 0.0);
            pose.thigh_r = Vec3::new(-1.32 * tuck_env, 0.0, 0.06 * tuck_env);
            pose.shin_r = Vec3::new(1.72 * tuck_env, 0.0, 0.0);
        }
    }

    pose
}

fn discover_extra_bones(
    rig_root: Entity,
    children_q: &Query<&Children>,
    name_q: &Query<&Name>,
    tf_q: &Query<&mut Transform>,
) -> [Option<(Entity, Quat)>; 4] {
    let mut found: [Option<(Entity, Quat)>; 4] = [None; 4];
    let mut stack = [Entity::PLACEHOLDER; 64];
    let mut top = 0usize;
    stack[top] = rig_root;
    top += 1;
    while top > 0 {
        top -= 1;
        let cur = stack[top];
        if let Ok(name) = name_q.get(cur) {
            let s = name.as_str();
            for (idx, &target) in EXTRA_BONE_NAMES.iter().enumerate() {
                if found[idx].is_none() && s == target {
                    let rest = tf_q.get(cur).map_or(Quat::IDENTITY, |t| t.rotation);
                    found[idx] = Some((cur, rest));
                }
            }
        }
        if let Ok(kids) = children_q.get(cur) {
            for kid in kids.iter() {
                if top < stack.len() {
                    stack[top] = kid;
                    top += 1;
                }
            }
        }
    }
    found
}

/// `PostUpdate` one-way pose system driving the Hero's 21-joint Qinggong & Climbing kinematics
/// and eliminating the legacy `actors.rs:3682` airborne helicopter spin.
#[allow(clippy::too_many_arguments)]
pub fn sync_hero_qinggong_climb_pose_post_anim(
    sim_res: Res<SimRes>,
    dt_step: Res<FrameSimDelta>,
    mut runtime: ResMut<QinggongPoseRuntime>,
    mut telemetry: ResMut<QinggongPoseTelemetry>,
    rig_q: Query<Entity, With<PlayerSkinnedRig>>,
    hero_bones_q: Query<(Entity, &HeroBoneJoint)>,
    children_q: Query<&Children>,
    name_q: Query<&Name>,
    mut transforms: Query<&mut Transform>,
) {
    let p = &sim_res.0.player;
    let qg = &p.qinggong_climb;
    let mode = qg.mode;
    let dt = dt_step.seconds.clamp(1.0 / 240.0, 0.05);

    // Determine whether Qinggong/Climbing pose override should engage.
    let active = mode != QinggongClimbMode::Grounded
        && p.mounted_horse_idx.is_none()
        && p.active_activity == jianghu_core::ActivityKind::None;

    let sim_yaw_rad = (f32::from(p.yaw_u16) / 65_536.0) * TAU;
    let yaw_rate_rad_s = (f32::from(p.yaw_vel_u16) / 65_536.0) * TAU * 60.0;
    let speed_mps = ((p.vel_x_mm as f32) * 0.001).hypot((p.vel_z_mm as f32) * 0.001);
    let vel_y_mps = p.vel_y_mm as f32 * 0.001;

    let target_w = if active { 1.0 } else { 0.0 };
    let blend_rate = if active { 16.0 } else { 11.0 };
    runtime.blend_weight += (target_w - runtime.blend_weight) * (dt * blend_rate).min(1.0);
    if active {
        runtime.last_active_mode = mode;
    }

    let eval_mode = if active {
        mode
    } else if runtime.blend_weight > 0.01 {
        runtime.last_active_mode
    } else {
        QinggongClimbMode::Grounded
    };

    let pose = eval_qinggong_joint_offsets(
        eval_mode,
        qg.cloud_stage,
        qg.mode_ticks,
        vel_y_mps,
        speed_mps,
        qg.climb_phase_u16,
        qg.water_skim_phase_u16,
        yaw_rate_rad_s,
    );

    let world_pos_m = Vec3::new(
        p.x_mm as f32 * 0.001,
        p.elevation_mm as f32 * 0.001,
        p.z_mm as f32 * 0.001,
    );
    let teleported = runtime
        .prev_world_pos_m
        .is_some_and(|prev| prev.distance_squared(world_pos_m) > 16.0);
    runtime.prev_world_pos_m = Some(world_pos_m);

    let eff_yaw_rad = sim_yaw_rad + pose.rig_extra_yaw_rad * runtime.blend_weight;
    let yaw_rate_dps = if teleported {
        0.0
    } else if let Some(prev) = runtime.prev_effective_yaw_rad {
        (wrap_angle_rad(eff_yaw_rad - prev).abs() / dt).to_degrees()
    } else {
        0.0
    };
    runtime.prev_effective_yaw_rad = Some(eff_yaw_rad);

    telemetry.active_mode = mode;
    telemetry.pose_override_active = runtime.blend_weight > 0.01;
    telemetry.effective_yaw_deg = eff_yaw_rad.to_degrees().rem_euclid(360.0);
    telemetry.yaw_rate_dps = yaw_rate_dps;
    if mode == QinggongClimbMode::CloudLeap && qg.cloud_stage <= 1 {
        telemetry.max_ordinary_jump_yaw_rate_dps =
            telemetry.max_ordinary_jump_yaw_rate_dps.max(yaw_rate_dps);
    }
    telemetry.climb_hand_reach_delta_m = pose.climb_hand_reach_delta_m;
    telemetry.rig_extra_yaw_rad = pose.rig_extra_yaw_rad;

    if runtime.blend_weight <= 0.01 {
        telemetry.active_joints_driven = 0;
        return;
    }

    let w = runtime.blend_weight.clamp(0.0, 1.0);
    let mut driven: u8 = 0;

    // 1. Override `PlayerSkinnedRig` root rotation to kill `actors.rs:3682` `t * 12.6` spin!
    if let Ok(rig_root) = rig_q.single() {
        if runtime.cached_rig != Some(rig_root) {
            runtime.cached_rig = Some(rig_root);
            runtime.extra_bones = discover_extra_bones(rig_root, &children_q, &name_q, &transforms);
        }
        if let Ok(mut rig_tf) = transforms.get_mut(rig_root) {
            let target_pos = Vec3::Y * pose.rig_y_offset_m;
            let target_rot = Quat::from_euler(
                EulerRot::YXZ,
                FRAC_PI_2 + pose.rig_extra_yaw_rad,
                pose.rig_pitch_rad,
                pose.rig_roll_rad,
            );
            rig_tf.translation = rig_tf.translation.lerp(target_pos, w);
            rig_tf.rotation = rig_tf.rotation.slerp(target_rot, w);
        }
    }

    // 2. Drive all 17 canonical `HeroBoneJoint` bones
    for (ent, jb) in &hero_bones_q {
        let Ok(mut tf) = transforms.get_mut(ent) else {
            continue;
        };
        let (d_pos, d_euler) = pose.canonical_slot_delta(jb.bone);
        let target_pos = jb.rest_pos + d_pos;
        let target_rot = (jb.rest_rot
            * Quat::from_euler(EulerRot::XYZ, d_euler.x, d_euler.y, d_euler.z))
        .normalize();
        tf.translation = tf.translation.lerp(target_pos, w);
        tf.rotation = tf.rotation.slerp(target_rot, w);
        driven = driven.saturating_add(1);
    }

    // 3. Drive 4 extra shoulder/hand bones (`L_Shoulder`, `R_Shoulder`, `L_Hand`, `R_Hand`) -> 21 joints!
    for (idx, slot) in runtime.extra_bones.iter().enumerate() {
        let Some((ent, rest_rot)) = *slot else {
            continue;
        };
        let Ok(mut tf) = transforms.get_mut(ent) else {
            continue;
        };
        let d_euler = pose.extra_bone_euler(idx);
        let target_rot = (rest_rot
            * Quat::from_euler(EulerRot::XYZ, d_euler.x, d_euler.y, d_euler.z))
        .normalize();
        tf.rotation = tf.rotation.slerp(target_rot, w);
        driven = driven.saturating_add(1);
    }

    telemetry.active_joints_driven = driven;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn w22_qinggong_pose_all_8_modes_finite_and_zero_helicopter_spin() {
        let modes = [
            QinggongClimbMode::CloudLeap,
            QinggongClimbMode::AirDash,
            QinggongClimbMode::RooftopGlide,
            QinggongClimbMode::WaterSkim,
            QinggongClimbMode::WallRun,
            QinggongClimbMode::FreeClimb,
            QinggongClimbMode::LedgeMantle,
            QinggongClimbMode::FeatherRollLand,
        ];
        for &m in &modes {
            for tick in [0u16, 4, 10, 16, 28] {
                let p = eval_qinggong_joint_offsets(
                    m,
                    2,
                    tick,
                    2.5,
                    5.2,
                    tick * 1_600,
                    tick * 2_000,
                    0.8,
                );
                assert!(p.all_finite(), "non-finite pose in mode {m:?} tick {tick}");
            }
        }

        // Verify ZERO helicopter spin on ordinary Stage-1 jumps and bounded <= 900 deg/s on Stage 2+!
        let dt = 1.0 / 60.0;
        for stage in 1..=4u8 {
            let mut prev_yaw = 0.0_f32;
            let mut max_rate_dps = 0.0_f32;
            for tick in 0..45u16 {
                let p = eval_qinggong_joint_offsets(
                    QinggongClimbMode::CloudLeap,
                    stage,
                    tick,
                    4.0 - f32::from(tick) * 0.15,
                    4.5,
                    0,
                    0,
                    0.0,
                );
                if tick > 0 {
                    let rate_dps = ((p.rig_extra_yaw_rad - prev_yaw).abs() / dt).to_degrees();
                    max_rate_dps = max_rate_dps.max(rate_dps);
                }
                prev_yaw = p.rig_extra_yaw_rad;
            }
            if stage == 1 {
                assert!(
                    max_rate_dps < 0.01,
                    "ordinary Stage-1 jump must have 0 spin, got {max_rate_dps} deg/s"
                );
            } else {
                assert!(
                    max_rate_dps <= 900.0,
                    "CloudLeap stage {stage} twist must stay <= 900 deg/s, got {max_rate_dps}"
                );
            }
        }
    }

    #[test]
    fn w22_qinggong_pose_free_climb_locked_to_phase_and_glide_crane_wings() {
        // Holding still on wall (`climb_phase_u16` fixed) produces IDENTICAL arm & leg poses (`0` sliding!)
        let a = eval_qinggong_joint_offsets(
            QinggongClimbMode::FreeClimb,
            0,
            5,
            0.0,
            0.0,
            12_345,
            0,
            0.0,
        );
        let b = eval_qinggong_joint_offsets(
            QinggongClimbMode::FreeClimb,
            0,
            42,
            0.0,
            0.0,
            12_345,
            0,
            0.0,
        );
        assert_eq!(
            a.upper_arm_l, b.upper_arm_l,
            "idle climb must have 0 arm drift"
        );
        assert_eq!(a.thigh_r, b.thigh_r, "idle climb must have 0 leg drift");

        // Advancing climb_phase_u16 by half a cycle (+32_768 = pi) drives opposite arm reach
        let c = eval_qinggong_joint_offsets(
            QinggongClimbMode::FreeClimb,
            0,
            42,
            2.2,
            0.0,
            12_345u16.wrapping_add(32_768),
            0,
            0.0,
        );
        assert!(
            (a.upper_arm_l.x - c.upper_arm_l.x).abs() > 0.3,
            "climbing must drive distinct alternating arm reach"
        );

        // RooftopGlide spreads crane-wing arms wide (`|z| > 0.9 rad`)
        let g = eval_qinggong_joint_offsets(
            QinggongClimbMode::RooftopGlide,
            0,
            15,
            -1.85,
            5.4,
            0,
            0,
            0.6,
        );
        assert!(g.upper_arm_l.z < -0.9 && g.upper_arm_r.z > 0.9);
    }
}
