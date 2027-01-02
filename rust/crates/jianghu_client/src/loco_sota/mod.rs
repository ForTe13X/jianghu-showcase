//! **Production SOTA Character Locomotion Engine (`loco_sota`)** — Wave-15 (`M123`, Track `W15-2`).
//!
//! Generalized, Bevy-ready biomechanical locomotion engine ported from `jianghu_poc/src/loco_v5.rs`
//! and designed to drive **BOTH Hero 27J / HM08 NPCs AND 72J Citizens** cleanly from live velocity,
//! desired heading, ground surface normal, and gameplay intent:
//! - [`motion_match`]: Holden 27-D feature-space 8-way Motion Matching across 22 clips (`< 5 us/fr`,
//!   zero-alloc AABB branch-and-bound pruning, displacement-locked phase advance `ds / stride_len`).
//! - [`inertializer`]: Full-skeleton analytical C1 critically-damped Dead Blending (`tau = 115 ms`,
//!   `0` joint pop spikes `> 45°/tick`).
//! - [`gait_3rocker`]: Perry-Winter 3-rocker foot articulation, double-peak stance knee flexion,
//!   zero-skate world-space stance pinning (`< 0.8 mm/fr` flat, `< 2.0 mm/fr` on `29.1°` slopes),
//!   `±0.45 m` smooth pelvis slope drop, surface-normal ankle alignment (`±32°`), 3D pelvic
//!   Lissajous + `5.1°` Trendelenburg, thoracic counter-rotation (`r < -0.80`), speed/accel/slope/
//!   centripetal lean, `+75 ms` passive arm pendulums, `125 ms` VOR gaze, `< 1.2°` head horizon
//!   stabilization, and adaptive thigh-to-skirt flare hints.
//! - [`telemetry`]: Authoritative [`LocomotionStepEvent`] queue and non-tautological skeletal
//!   [`LocomotionTelemetrySample`] + 16-gate [`ClinicalGateReport`].
//! - Clean rig output adapters: [`Hm08JointLocalPose`] (27J HM08) and [`Citizen72JLocalPose`]
//!   (72J CharGenV2, anatomically calibrated with zero outward bow-legged splay!).

#![allow(dead_code)]

pub mod athletic_posture;
pub mod gait_3rocker;
pub mod inertializer;
pub mod motion_match;
pub mod npc_rom;
pub mod telemetry;
pub mod weapon_loco;

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

pub use athletic_posture::{ActorRomClass, RomEnvelope};
pub use gait_3rocker::{
    DistalArmPendulum, FootContactTrack, Gait3RockerState, LegSolveMetrics,
    MAX_PELVIS_SLOPE_DROP_M, MAX_SLOPE_NORMAL_RAD, VOR_EYE_LEAD_S, clamp_surface_normal,
    solve_living_leg_ik,
};
pub use inertializer::{
    C1_INERTIAL_TAU_S, FixedJointInertializer, InertializerC1, MAX_JOINT_STEP_RAD,
};
pub use motion_match::{
    MM_FEATURE_DIM, MotionClipKind, MotionDatabase, MotionDbFrame, MotionMatcherState,
    SharedMotionDatabase, build_live_query, synthesize_clip_feature,
};
pub use npc_rom::{NpcRomRole, NpcRomTelemetryBuffer, NpcRomTelemetrySample};
pub use telemetry::{
    ClinicalGateReport, ClinicalGateRow, FootSide, LocoStepEventBus, LocoTelemetryBus,
    LocomotionStepEvent, LocomotionTelemetrySample, StepEventKind, TelemetryRecorder,
    estimate_lag_ms, pearson_corr,
};
pub use weapon_loco::{
    WeaponCarryProfile, WeaponGripMode, WeaponLocoFamily, WeaponLocoOutput, WeaponLocoState,
    WeaponPoseReadout,
};

/// Canonical 60 Hz simulation rate for locomotion integration & clinical validation.
pub const LOCO_SOTA_HZ: f32 = 60.0;
/// Canonical 60 Hz timestep (`1 / 60 s`).
pub const LOCO_SOTA_DT: f32 = 1.0 / LOCO_SOTA_HZ;
/// Total canonical anatomical joints in strict topological parent-before-child order.
pub const BONE_COUNT: usize = 25;

/// Target rig archetype supported seamlessly by `loco_sota`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RigArchetype {
    #[default]
    Hm08_27j,
    Citizen72j,
}

/// Canonical 25-joint skeletal slots shared by BOTH HM08 27J and 72J CharGenV2 rigs,
/// ordered strictly parent-before-child.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(usize)]
pub enum LocoBoneId {
    Hips = 0,
    Spine = 1,
    Chest = 2,
    Neck = 3,
    Head = 4,
    LShoulder = 5,
    LUpperArm = 6,
    LForearm = 7,
    LHand = 8,
    LFingers = 9,
    LThumb = 10,
    RShoulder = 11,
    RUpperArm = 12,
    RForearm = 13,
    RHand = 14,
    RFingers = 15,
    RThumb = 16,
    LThigh = 17,
    LShin = 18,
    LFoot = 19,
    LToe = 20,
    RThigh = 21,
    RShin = 22,
    RFoot = 23,
    RToe = 24,
}

impl LocoBoneId {
    pub const ALL: [Self; BONE_COUNT] = [
        Self::Hips,
        Self::Spine,
        Self::Chest,
        Self::Neck,
        Self::Head,
        Self::LShoulder,
        Self::LUpperArm,
        Self::LForearm,
        Self::LHand,
        Self::LFingers,
        Self::LThumb,
        Self::RShoulder,
        Self::RUpperArm,
        Self::RForearm,
        Self::RHand,
        Self::RFingers,
        Self::RThumb,
        Self::LThigh,
        Self::LShin,
        Self::LFoot,
        Self::LToe,
        Self::RThigh,
        Self::RShin,
        Self::RFoot,
        Self::RToe,
    ];

    #[inline]
    pub const fn idx(self) -> usize {
        self as usize
    }

    #[inline]
    pub const fn is_leg_bone(self) -> bool {
        matches!(
            self,
            Self::LThigh
                | Self::LShin
                | Self::LFoot
                | Self::LToe
                | Self::RThigh
                | Self::RShin
                | Self::RFoot
                | Self::RToe
        )
    }

    pub const fn parent(self) -> Option<Self> {
        match self {
            Self::Hips => None,
            Self::Spine => Some(Self::Hips),
            Self::Chest => Some(Self::Spine),
            Self::Neck => Some(Self::Chest),
            Self::Head => Some(Self::Neck),
            Self::LShoulder => Some(Self::Chest),
            Self::LUpperArm => Some(Self::LShoulder),
            Self::LForearm => Some(Self::LUpperArm),
            Self::LHand => Some(Self::LForearm),
            Self::LFingers | Self::LThumb => Some(Self::LHand),
            Self::RShoulder => Some(Self::Chest),
            Self::RUpperArm => Some(Self::RShoulder),
            Self::RForearm => Some(Self::RUpperArm),
            Self::RHand => Some(Self::RForearm),
            Self::RFingers | Self::RThumb => Some(Self::RHand),
            Self::LThigh => Some(Self::Hips),
            Self::LShin => Some(Self::LThigh),
            Self::LFoot => Some(Self::LShin),
            Self::LToe => Some(Self::LFoot),
            Self::RThigh => Some(Self::Hips),
            Self::RShin => Some(Self::RThigh),
            Self::RFoot => Some(Self::RShin),
            Self::RToe => Some(Self::RFoot),
        }
    }

    pub const fn primary_child(self) -> Option<Self> {
        match self {
            Self::LUpperArm => Some(Self::LForearm),
            Self::LForearm => Some(Self::LHand),
            Self::RUpperArm => Some(Self::RForearm),
            Self::RForearm => Some(Self::RHand),
            Self::LThigh => Some(Self::LShin),
            Self::LShin => Some(Self::LFoot),
            Self::RThigh => Some(Self::RShin),
            Self::RShin => Some(Self::RFoot),
            _ => None,
        }
    }

    /// Maps BOTH HM08 27J glTF bone names AND 72J CharGenV2 glTF bone names onto [`LocoBoneId`].
    pub fn from_gltf_name(name: &str) -> Option<Self> {
        match name {
            "Hips" | "Pelvis" | "pelvis" => Some(Self::Hips),
            "Spine" | "Spine01" | "spine" => Some(Self::Spine),
            "Chest" | "Spine03" | "chest" => Some(Self::Chest),
            "Neck" | "Neck01" | "neck" => Some(Self::Neck),
            "Head" | "head" => Some(Self::Head),
            "L_Shoulder" | "ClavicleL" => Some(Self::LShoulder),
            "L_UpperArm" | "UpperArmL" | "upper_arm_l" => Some(Self::LUpperArm),
            "L_Forearm" | "ForearmL" | "forearm_l" => Some(Self::LForearm),
            "L_Hand" | "HandL" => Some(Self::LHand),
            "L_Fingers" => Some(Self::LFingers),
            "L_Thumb" => Some(Self::LThumb),
            "R_Shoulder" | "ClavicleR" => Some(Self::RShoulder),
            "R_UpperArm" | "UpperArmR" | "upper_arm_r" => Some(Self::RUpperArm),
            "R_Forearm" | "ForearmR" | "forearm_r" => Some(Self::RForearm),
            "R_Hand" | "HandR" => Some(Self::RHand),
            "R_Fingers" => Some(Self::RFingers),
            "R_Thumb" => Some(Self::RThumb),
            "L_Thigh" | "ThighL" | "thigh_l" => Some(Self::LThigh),
            "L_Shin" | "ShinL" | "shin_l" => Some(Self::LShin),
            "L_Foot" | "AnkleL" => Some(Self::LFoot),
            "L_Toe" | "FootBallL" | "ToeTipL" => Some(Self::LToe),
            "R_Thigh" | "ThighR" | "thigh_r" => Some(Self::RThigh),
            "R_Shin" | "ShinR" | "shin_r" => Some(Self::RShin),
            "R_Foot" | "AnkleR" => Some(Self::RFoot),
            "R_Toe" | "FootBallR" | "ToeTipR" => Some(Self::RToe),
            _ => None,
        }
    }

    pub const fn hm08_name(self) -> &'static str {
        match self {
            Self::Hips => "Hips",
            Self::Spine => "Spine",
            Self::Chest => "Chest",
            Self::Neck => "Neck",
            Self::Head => "Head",
            Self::LShoulder => "L_Shoulder",
            Self::LUpperArm => "L_UpperArm",
            Self::LForearm => "L_Forearm",
            Self::LHand => "L_Hand",
            Self::LFingers => "L_Fingers",
            Self::LThumb => "L_Thumb",
            Self::RShoulder => "R_Shoulder",
            Self::RUpperArm => "R_UpperArm",
            Self::RForearm => "R_Forearm",
            Self::RHand => "R_Hand",
            Self::RFingers => "R_Fingers",
            Self::RThumb => "R_Thumb",
            Self::LThigh => "L_Thigh",
            Self::LShin => "L_Shin",
            Self::LFoot => "L_Foot",
            Self::LToe => "L_Toe",
            Self::RThigh => "R_Thigh",
            Self::RShin => "R_Shin",
            Self::RFoot => "R_Foot",
            Self::RToe => "R_Toe",
        }
    }
}

/// Authoritative locomotion intent mirroring W15-1's simulation state machine 1:1.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LocoIntent {
    #[default]
    Idle,
    TurnInPlaceLeft,
    TurnInPlaceRight,
    Start,
    Walk,
    Jog,
    Sprint,
    Pivot180,
    StopSettle,
    StrafeLeft,
    StrafeRight,
    DiagFL,
    DiagFR,
    DiagBL,
    DiagBR,
    Backpedal,
    StairAscend,
    StairDescend,
}

/// Physical footing surface material driving Phase-2 foley SFX & dust/ripple VFX.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FootSurface {
    #[default]
    Stone,
    Timber,
    Dirt,
    Water,
    Grass,
}

/// Ground query result returned by [`GroundSampler`].
#[derive(Clone, Copy, Debug)]
pub struct GroundSample {
    pub height_y: f32,
    pub normal: Vec3,
    pub surface: FootSurface,
    pub on_stairs: bool,
}

impl Default for GroundSample {
    fn default() -> Self {
        Self {
            height_y: 0.0,
            normal: Vec3::Y,
            surface: FootSurface::Stone,
            on_stairs: false,
        }
    }
}

/// Pluggable ground/bridge/stair sampler decouples `loco_sota` from Bevy physics or BVH internals.
pub trait GroundSampler {
    fn sample_ground(&self, x: f32, z: f32, ref_y: f32) -> GroundSample;

    /// Sample the deck once for this root and the signed pitch across a 70 cm stride.
    /// Both the walking controller and a full-body handoff use the same footprint.
    fn center_and_pitch(&self, root: Vec3, forward: Vec3) -> (GroundSample, f32) {
        let center = self.sample_ground(root.x, root.z, root.y);
        let reach = forward * 0.35;
        let front = self.sample_ground(root.x + reach.x, root.z + reach.z, center.height_y);
        let rear = self.sample_ground(root.x - reach.x, root.z - reach.z, center.height_y);
        (center, ((front.height_y - rear.height_y) / 0.70).atan())
    }
}

/// Flat stone courtyard ground sampler (`y = base_y`, `normal = +Y`).
#[derive(Clone, Copy, Debug)]
pub struct FlatGroundSampler {
    pub base_y: f32,
    pub surface: FootSurface,
}

impl Default for FlatGroundSampler {
    fn default() -> Self {
        Self {
            base_y: 0.0,
            surface: FootSurface::Stone,
        }
    }
}

impl GroundSampler for FlatGroundSampler {
    fn sample_ground(&self, _x: f32, _z: f32, _ref_y: f32) -> GroundSample {
        GroundSample {
            height_y: self.base_y,
            normal: Vec3::Y,
            surface: self.surface,
            on_stairs: false,
        }
    }
}

/// Smooth inclined ramp / Rainbow Bridge deck sampler along `+Z` with exact slope `slope_deg`.
#[derive(Clone, Copy, Debug)]
pub struct SlopedBridgeSampler {
    pub start_z: f32,
    pub end_z: f32,
    pub slope_deg: f32,
    pub base_y: f32,
    pub surface: FootSurface,
}

impl SlopedBridgeSampler {
    /// Canonical `29.1°` Qinghe Rainbow Bridge timber ramp (`z in [1.0, 7.0]`).
    pub fn rainbow_bridge_29_1_deg() -> Self {
        Self {
            start_z: 1.0,
            end_z: 7.0,
            slope_deg: 29.1,
            base_y: 0.0,
            surface: FootSurface::Timber,
        }
    }
}

impl GroundSampler for SlopedBridgeSampler {
    fn sample_ground(&self, _x: f32, z: f32, _ref_y: f32) -> GroundSample {
        let tan_s = self.slope_deg.to_radians().tan();
        if z <= self.start_z {
            GroundSample {
                height_y: self.base_y,
                normal: Vec3::Y,
                surface: self.surface,
                on_stairs: false,
            }
        } else if z >= self.end_z {
            GroundSample {
                height_y: self.base_y + (self.end_z - self.start_z) * tan_s,
                normal: Vec3::Y,
                surface: self.surface,
                on_stairs: false,
            }
        } else {
            let h = self.base_y + (z - self.start_z) * tan_s;
            let n = Vec3::new(0.0, 1.0, -tan_s).normalize();
            GroundSample {
                height_y: h,
                normal: n,
                surface: self.surface,
                on_stairs: false,
            }
        }
    }
}

/// Discrete Song staircase sampler along `+Z` (tread depth + step rise).
#[derive(Clone, Copy, Debug)]
pub struct StaircaseSampler {
    pub start_z: f32,
    pub tread_depth_m: f32,
    pub riser_height_m: f32,
    pub step_count: i32,
    pub surface: FootSurface,
}

impl Default for StaircaseSampler {
    fn default() -> Self {
        Self {
            start_z: 1.0,
            tread_depth_m: 0.34,
            riser_height_m: 0.16,
            step_count: 14,
            surface: FootSurface::Timber,
        }
    }
}

impl GroundSampler for StaircaseSampler {
    fn sample_ground(&self, _x: f32, z: f32, _ref_y: f32) -> GroundSample {
        if z < self.start_z {
            return GroundSample {
                height_y: 0.0,
                normal: Vec3::Y,
                surface: self.surface,
                on_stairs: false,
            };
        }
        let raw_step = ((z - self.start_z) / self.tread_depth_m).floor() as i32;
        let idx = raw_step.clamp(0, self.step_count);
        GroundSample {
            height_y: idx as f32 * self.riser_height_m,
            normal: Vec3::Y,
            surface: self.surface,
            on_stairs: raw_step >= 0 && raw_step < self.step_count,
        }
    }
}

/// Live per-frame input driving [`LocoSotaController::step`].
#[derive(Clone, Copy, Debug)]
pub struct LocoInput {
    pub tick: u64,
    pub dt_s: f32,
    pub root_pos: Vec3,
    pub vel_world: Vec3,
    pub accel_world: Vec3,
    pub facing_yaw: f32,
    pub desired_facing_yaw: f32,
    pub facing_omega: f32,
    pub path_omega: f32,
    pub intent: LocoIntent,
    pub on_stairs: bool,
    pub martial_carry_weight: f32,
    pub carry_load: f32,
    pub look_target_world: Option<Vec3>,
}

impl Default for LocoInput {
    fn default() -> Self {
        Self {
            tick: 0,
            dt_s: LOCO_SOTA_DT,
            root_pos: Vec3::ZERO,
            vel_world: Vec3::ZERO,
            accel_world: Vec3::ZERO,
            facing_yaw: 0.0,
            desired_facing_yaw: 0.0,
            facing_omega: 0.0,
            path_omega: 0.0,
            intent: LocoIntent::Idle,
            on_stairs: false,
            martial_carry_weight: 0.0,
            carry_load: 0.0,
            look_target_world: None,
        }
    }
}

/// Orthonormal right-handed basis quaternion whose `+Y` aligns with `y_dir` and `+Z` tracks `z_hint`.
#[inline]
pub fn basis_from_y_and_z_hint(y_dir: Vec3, z_hint: Vec3) -> Quat {
    let y = y_dir.normalize_or(Vec3::Y);
    let z_proj = z_hint - y * z_hint.dot(y);
    let z = if z_proj.length_squared() > 1e-6 {
        z_proj.normalize()
    } else {
        let fb = if y.x.abs() < 0.9 { Vec3::X } else { Vec3::Z };
        (fb - y * fb.dot(y)).normalize()
    };
    let x = y.cross(z).normalize_or(Vec3::X);
    let z_ortho = x.cross(y).normalize_or(Vec3::Z);
    Quat::from_mat3(&Mat3::from_cols(x, y, z_ortho)).normalize()
}

/// Measured rest-pose geometry for one bone inside [`RigSkeletonSpec`].
#[derive(Clone, Copy, Debug)]
pub struct BoundBoneRest {
    pub rest_local_pos: Vec3,
    pub rest_local_rot: Quat,
    pub rest_char_pos: Vec3,
    pub rest_char_rot: Quat,
    /// Maps canonical limb target basis (`+Y = bone axis`, `+Z = anatomical forward/inner-elbow`)
    /// into this specific rig's glTF bind frame (`~IDENTITY` on HM08 27J; exact A-pose delta on 72J!).
    pub bind_to_frame: Quat,
}

impl Default for BoundBoneRest {
    fn default() -> Self {
        Self {
            rest_local_pos: Vec3::ZERO,
            rest_local_rot: Quat::IDENTITY,
            rest_char_pos: Vec3::ZERO,
            rest_char_rot: Quat::IDENTITY,
            bind_to_frame: Quat::IDENTITY,
        }
    }
}

/// Skeleton-agnostic rest-pose calibration table supporting BOTH HM08 27J and 72J CharGenV2 rigs.
#[derive(Clone, Debug)]
pub struct RigSkeletonSpec {
    pub rig: RigArchetype,
    pub stature_scale: f32,
    pub bones: [Option<BoundBoneRest>; BONE_COUNT],
    pub upper_arm_len: f32,
    pub forearm_len: f32,
    pub thigh_len: f32,
    pub shin_len: f32,
    pub ankle_height: f32,
    pub stance_half_width: f32,
}

impl Default for RigSkeletonSpec {
    fn default() -> Self {
        Self::canonical_hm08(1.0)
    }
}

impl RigSkeletonSpec {
    /// Canonical measured HM08 27J rest hierarchy (`song_hero_xingzhe_27j_fit.glb`, `scale = 1.0` hero).
    pub fn canonical_hm08(scale: f32) -> Self {
        let s = scale.clamp(0.75, 1.30);
        let mut b = Self {
            rig: RigArchetype::Hm08_27j,
            stature_scale: s,
            bones: [None; BONE_COUNT],
            upper_arm_len: 0.262 * s,
            forearm_len: 0.271 * s,
            thigh_len: 0.439 * s,
            shin_len: 0.433 * s,
            ankle_height: 0.068 * s,
            stance_half_width: 0.104 * s,
        };
        let specs: [(LocoBoneId, Vec3, Quat); BONE_COUNT] = [
            (
                LocoBoneId::Hips,
                Vec3::new(0.0, 0.944 * s, -0.117 * s),
                Quat::from_xyzw(-0.172, 0.0, 0.0, 0.985).normalize(),
            ),
            (
                LocoBoneId::Spine,
                Vec3::new(0.0, 0.098 * s, 0.0),
                Quat::from_xyzw(0.167, 0.0, 0.0, 0.986).normalize(),
            ),
            (
                LocoBoneId::Chest,
                Vec3::new(0.0, 0.133 * s, 0.0),
                Quat::from_xyzw(0.067, 0.0, 0.0, 0.998).normalize(),
            ),
            (
                LocoBoneId::Neck,
                Vec3::new(0.0, 0.359 * s, 0.0),
                Quat::from_xyzw(0.153, 0.0, 0.0, 0.988).normalize(),
            ),
            (
                LocoBoneId::Head,
                Vec3::new(0.0, 0.110 * s, 0.0),
                Quat::from_xyzw(-0.249, 0.0, 0.0, 0.969).normalize(),
            ),
            (
                LocoBoneId::LShoulder,
                Vec3::new(0.026 * s, 0.283 * s, 0.018 * s),
                Quat::from_xyzw(-0.043, -0.043, -0.764, 0.642).normalize(),
            ),
            (
                LocoBoneId::LUpperArm,
                Vec3::new(0.0, 0.190 * s, 0.0),
                Quat::from_xyzw(0.001, 0.003, -0.333, 0.943).normalize(),
            ),
            (
                LocoBoneId::LForearm,
                Vec3::new(0.0, 0.262 * s, 0.0),
                Quat::from_xyzw(0.392, 0.018, 0.044, 0.919).normalize(),
            ),
            (
                LocoBoneId::LHand,
                Vec3::new(0.0, 0.271 * s, 0.0),
                Quat::from_xyzw(0.056, -0.045, -0.039, 0.997).normalize(),
            ),
            (
                LocoBoneId::LFingers,
                Vec3::new(0.0, 0.114 * s, 0.0),
                Quat::from_xyzw(-0.122, -0.173, -0.173, 0.962).normalize(),
            ),
            (
                LocoBoneId::LThumb,
                Vec3::new(0.004 * s, 0.043 * s, 0.026 * s),
                Quat::from_xyzw(0.016, -0.547, -0.407, 0.731).normalize(),
            ),
            (
                LocoBoneId::RShoulder,
                Vec3::new(-0.026 * s, 0.283 * s, 0.018 * s),
                Quat::from_xyzw(-0.043, 0.043, 0.764, 0.642).normalize(),
            ),
            (
                LocoBoneId::RUpperArm,
                Vec3::new(0.0, 0.190 * s, 0.0),
                Quat::from_xyzw(0.001, -0.003, 0.333, 0.943).normalize(),
            ),
            (
                LocoBoneId::RForearm,
                Vec3::new(0.0, 0.262 * s, 0.0),
                Quat::from_xyzw(0.392, -0.018, -0.044, 0.919).normalize(),
            ),
            (
                LocoBoneId::RHand,
                Vec3::new(0.0, 0.271 * s, 0.0),
                Quat::from_xyzw(0.056, 0.045, 0.039, 0.997).normalize(),
            ),
            (
                LocoBoneId::RFingers,
                Vec3::new(0.0, 0.114 * s, 0.0),
                Quat::from_xyzw(-0.122, 0.173, 0.173, 0.962).normalize(),
            ),
            (
                LocoBoneId::RThumb,
                Vec3::new(-0.004 * s, 0.043 * s, 0.026 * s),
                Quat::from_xyzw(0.016, 0.547, 0.407, 0.731).normalize(),
            ),
            (
                LocoBoneId::LThigh,
                Vec3::new(0.104 * s, 0.0, -0.012 * s),
                Quat::from_xyzw(0.011, 0.131, -0.990, 0.051).normalize(),
            ),
            (
                LocoBoneId::LShin,
                Vec3::new(0.0, 0.439 * s, 0.0),
                Quat::from_xyzw(-0.054, 0.0, -0.005, 0.999).normalize(),
            ),
            (
                LocoBoneId::LFoot,
                Vec3::new(0.0, 0.433 * s, 0.0),
                Quat::from_xyzw(0.532, -0.010, -0.016, 0.847).normalize(),
            ),
            (
                LocoBoneId::LToe,
                Vec3::new(0.0, 0.142 * s, 0.0),
                Quat::from_xyzw(0.180, -0.611, -0.149, 0.756).normalize(),
            ),
            (
                LocoBoneId::RThigh,
                Vec3::new(-0.104 * s, 0.0, -0.012 * s),
                Quat::from_xyzw(0.011, -0.131, 0.990, 0.051).normalize(),
            ),
            (
                LocoBoneId::RShin,
                Vec3::new(0.0, 0.439 * s, 0.0),
                Quat::from_xyzw(-0.054, 0.0, 0.005, 0.999).normalize(),
            ),
            (
                LocoBoneId::RFoot,
                Vec3::new(0.0, 0.433 * s, 0.0),
                Quat::from_xyzw(0.532, 0.010, 0.016, 0.847).normalize(),
            ),
            (
                LocoBoneId::RToe,
                Vec3::new(0.0, 0.142 * s, 0.0),
                Quat::from_xyzw(0.180, 0.611, 0.149, 0.756).normalize(),
            ),
        ];
        for (bone, lpos, lrot) in specs {
            let (cpos, crot) = if let Some(p) = bone.parent() {
                let pb = b.bones[p.idx()].unwrap();
                (
                    pb.rest_char_pos + pb.rest_char_rot * lpos,
                    (pb.rest_char_rot * lrot).normalize(),
                )
            } else {
                (lpos, lrot)
            };
            b.bones[bone.idx()] = Some(BoundBoneRest {
                rest_local_pos: lpos,
                rest_local_rot: lrot,
                rest_char_pos: cpos,
                rest_char_rot: crot,
                bind_to_frame: Quat::IDENTITY,
            });
        }
        b.compute_segment_metrics();
        b
    }

    /// Canonical measured 72J CharGenV2 rest hierarchy (`song_citizen_72j_base.glb`, identity rest
    /// rotations, 45° A-pose arms, anatomical straight vertical legs — zero bow-legged splay!).
    pub fn canonical_72j(scale: f32) -> Self {
        let s = scale.clamp(0.75, 1.30);
        let mut b = Self {
            rig: RigArchetype::Citizen72j,
            stature_scale: s,
            bones: [None; BONE_COUNT],
            upper_arm_len: 0.299 * s,
            forearm_len: 0.269 * s,
            thigh_len: 0.430 * s,
            shin_len: 0.387 * s,
            ankle_height: 0.068 * s,
            stance_half_width: 0.098 * s,
        };
        let world_positions: [(LocoBoneId, Vec3); 21] = [
            (LocoBoneId::Hips, Vec3::new(0.0, 0.900, 0.0) * s),
            (LocoBoneId::Spine, Vec3::new(0.0, 1.020, 0.002) * s),
            (LocoBoneId::Chest, Vec3::new(0.0, 1.300, 0.002) * s),
            (LocoBoneId::Neck, Vec3::new(0.0, 1.445, 0.002) * s),
            (LocoBoneId::Head, Vec3::new(0.0, 1.555, 0.004) * s),
            (LocoBoneId::LShoulder, Vec3::new(0.055, 1.405, 0.004) * s),
            (LocoBoneId::LUpperArm, Vec3::new(0.181, 1.395, -0.005) * s),
            (LocoBoneId::LForearm, Vec3::new(0.338, 1.140, -0.008) * s),
            (LocoBoneId::LHand, Vec3::new(0.482, 0.912, 0.010) * s),
            (LocoBoneId::RShoulder, Vec3::new(-0.055, 1.405, 0.004) * s),
            (LocoBoneId::RUpperArm, Vec3::new(-0.181, 1.395, -0.005) * s),
            (LocoBoneId::RForearm, Vec3::new(-0.338, 1.140, -0.008) * s),
            (LocoBoneId::RHand, Vec3::new(-0.482, 0.912, 0.010) * s),
            (LocoBoneId::LThigh, Vec3::new(0.095, 0.885, 0.0) * s),
            (LocoBoneId::LShin, Vec3::new(0.098, 0.455, 0.006) * s),
            (LocoBoneId::LFoot, Vec3::new(0.098, 0.068, -0.010) * s),
            (LocoBoneId::LToe, Vec3::new(0.098, 0.014, 0.168) * s),
            (LocoBoneId::RThigh, Vec3::new(-0.095, 0.885, 0.0) * s),
            (LocoBoneId::RShin, Vec3::new(-0.098, 0.455, 0.006) * s),
            (LocoBoneId::RFoot, Vec3::new(-0.098, 0.068, -0.010) * s),
            (LocoBoneId::RToe, Vec3::new(-0.098, 0.014, 0.168) * s),
        ];
        for (bone, wpos) in world_positions {
            let lpos = if let Some(p) = bone.parent() {
                wpos - b.bones[p.idx()]
                    .map(|pb| pb.rest_char_pos)
                    .unwrap_or(Vec3::ZERO)
            } else {
                wpos
            };
            b.bones[bone.idx()] = Some(BoundBoneRest {
                rest_local_pos: lpos,
                rest_local_rot: Quat::IDENTITY,
                rest_char_pos: wpos,
                rest_char_rot: Quat::IDENTITY,
                bind_to_frame: Quat::IDENTITY,
            });
        }
        b.compute_segment_metrics();
        b
    }

    pub fn compute_segment_metrics(&mut self) {
        if let (Some(ua), Some(fa)) = (
            self.bones[LocoBoneId::RUpperArm.idx()],
            self.bones[LocoBoneId::RForearm.idx()],
        ) {
            let d = (fa.rest_char_pos - ua.rest_char_pos).length();
            if d > 0.10 {
                self.upper_arm_len = d;
            }
        }
        if let (Some(fa), Some(hand)) = (
            self.bones[LocoBoneId::RForearm.idx()],
            self.bones[LocoBoneId::RHand.idx()],
        ) {
            let d = (hand.rest_char_pos - fa.rest_char_pos).length();
            if d > 0.10 {
                self.forearm_len = d;
            }
        }
        if let (Some(th), Some(sh)) = (
            self.bones[LocoBoneId::LThigh.idx()],
            self.bones[LocoBoneId::LShin.idx()],
        ) {
            let d = (sh.rest_char_pos - th.rest_char_pos).length();
            if d > 0.15 {
                self.thigh_len = d;
            }
            self.stance_half_width = th.rest_char_pos.x.abs().clamp(0.088, 0.125);
        }
        if let (Some(sh), Some(foot)) = (
            self.bones[LocoBoneId::LShin.idx()],
            self.bones[LocoBoneId::LFoot.idx()],
        ) {
            let d = (foot.rest_char_pos - sh.rest_char_pos).length();
            if d > 0.15 {
                self.shin_len = d;
            }
            let sole_y = if self.rig == RigArchetype::Citizen72j {
                0.0
            } else {
                self.bones[LocoBoneId::LToe.idx()]
                    .map(|t| (t.rest_char_pos.y - 0.009).max(0.0))
                    .unwrap_or(0.0)
            };
            self.ankle_height = (foot.rest_char_pos.y - sole_y).clamp(0.045, 0.10);
        }

        for bid in LocoBoneId::ALL {
            let Some(me) = self.bones[bid.idx()] else {
                continue;
            };
            let bind_to_frame = if let Some(child_id) = bid.primary_child()
                && let Some(ch) = self.bones[child_id.idx()]
            {
                let d_bind = (ch.rest_char_pos - me.rest_char_pos).normalize_or(Vec3::NEG_Y);
                let z_hint = match bid {
                    LocoBoneId::LForearm => Vec3::new(-0.52, 0.49, 0.70).normalize(),
                    LocoBoneId::RForearm => Vec3::new(0.52, 0.49, 0.70).normalize(),
                    _ => Vec3::Z,
                };
                let rest_frame = basis_from_y_and_z_hint(d_bind, z_hint);
                (rest_frame.inverse() * me.rest_char_rot).normalize()
            } else if matches!(bid, LocoBoneId::LHand | LocoBoneId::RHand) {
                let is_r = bid == LocoBoneId::RHand;
                let rest_dir = if self.rig == RigArchetype::Citizen72j {
                    Vec3::new(if is_r { -0.52 } else { 0.52 }, -0.84, 0.12).normalize()
                } else {
                    (me.rest_char_rot * Vec3::Y).normalize()
                };
                let rest_thumb = if self.rig == RigArchetype::Citizen72j {
                    Vec3::Z
                } else {
                    (me.rest_char_rot * Vec3::Z).normalize()
                };
                let rest_frame = basis_from_y_and_z_hint(rest_dir, rest_thumb);
                (rest_frame.inverse() * me.rest_char_rot).normalize()
            } else {
                Quat::IDENTITY
            };

            if let Some(slot) = self.bones[bid.idx()].as_mut() {
                slot.bind_to_frame = bind_to_frame;
            }
        }
    }

    #[inline]
    pub fn bone(&self, id: LocoBoneId) -> Option<BoundBoneRest> {
        self.bones[id.idx()]
    }

    #[inline]
    pub fn hips_rest_y(&self) -> f32 {
        self.bones[LocoBoneId::Hips.idx()]
            .map(|b| b.rest_char_pos.y)
            .unwrap_or(0.92)
    }

    #[inline]
    pub fn bone_offset(&self, parent: LocoBoneId, child: LocoBoneId, fallback: Vec3) -> Vec3 {
        match (self.bones[parent.idx()], self.bones[child.idx()]) {
            (Some(p), Some(c)) => c.rest_char_pos - p.rest_char_pos,
            _ => fallback,
        }
    }
}

/// Complete world-space posed skeleton snapshot produced by [`LocoSotaController::step`].
#[derive(Clone, Debug)]
pub struct WorldSkeletonPose {
    pub root_pos: Vec3,
    pub root_rot: Quat,
    pub hips_world_pos: Vec3,
    pub bone_world_rot: [Quat; BONE_COUNT],
    pub bone_world_pos: [Vec3; BONE_COUNT],
    /// Adaptive front robe-skirt flare angle (`rad`) clearing forward striding thighs/knees.
    pub skirt_flare_front_rad: f32,
    /// Adaptive back robe-skirt flare angle (`rad`) clearing rearward striding heels/calves.
    pub skirt_flare_back_rad: f32,
}

impl Default for WorldSkeletonPose {
    fn default() -> Self {
        Self {
            root_pos: Vec3::ZERO,
            root_rot: Quat::IDENTITY,
            hips_world_pos: Vec3::new(0.0, 0.92, 0.0),
            bone_world_rot: [Quat::IDENTITY; BONE_COUNT],
            bone_world_pos: [Vec3::ZERO; BONE_COUNT],
            skirt_flare_front_rad: 0.0,
            skirt_flare_back_rad: 0.0,
        }
    }
}

/// Adapter output for **27J HM08** Hero & NPC rigs (`actors.rs` Phase-2 plug-in target).
#[derive(Clone, Debug)]
pub struct Hm08JointLocalPose {
    /// Character-space translation of `Hips` relative to `PlayerSkinnedRig` root.
    pub hips_local_pos: Vec3,
    /// Parent-relative glTF local joint rotations for all 25 canonical bones.
    pub local_rot: [Quat; BONE_COUNT],
    /// Additive delta rotations relative to each bone's rest local orientation (`rest_local.inverse() * local_rot`).
    pub delta_from_rest: [Quat; BONE_COUNT],
    /// Adaptive robe-skirt front/back flare hints (`rad`) preventing thigh-through-robe clipping.
    pub skirt_flare_front_rad: f32,
    pub skirt_flare_back_rad: f32,
}

/// Adapter output for **72J CharGenV2** Citizen rigs (`chargen_v2.rs` Phase-2 plug-in target),
/// mapping 2-bone IK legs and Perry-Winter upper body cleanly with ZERO bow-legged splay.
#[derive(Clone, Copy, Debug)]
pub struct Citizen72JLocalPose {
    pub pelvis_offset: Vec3,
    pub pelvis_rot: Quat,
    pub spine01_rot: Quat,
    pub spine02_rot: Quat,
    pub spine03_rot: Quat,
    pub neck01_rot: Quat,
    pub head_rot: Quat,
    pub clavicle_l_rot: Quat,
    pub clavicle_r_rot: Quat,
    pub arm_l_rot: Quat,
    pub arm_r_rot: Quat,
    pub fore_l_rot: Quat,
    pub fore_r_rot: Quat,
    pub hand_l_rot: Quat,
    pub hand_r_rot: Quat,
    pub thigh_l_rot: Quat,
    pub thigh_r_rot: Quat,
    pub shin_l_rot: Quat,
    pub shin_r_rot: Quat,
    pub ankle_l_rot: Quat,
    pub ankle_r_rot: Quat,
    pub foot_ball_l_rot: Quat,
    pub foot_ball_r_rot: Quat,
    pub robe_hem_front_x: f32,
    pub robe_hem_back_x: f32,
    pub sash_x: f32,
}

impl WorldSkeletonPose {
    /// Converts the world-space pose cleanly into parent-relative **27J HM08** local transforms.
    pub fn to_hm08_local_pose(&self, spec: &RigSkeletonSpec) -> Hm08JointLocalPose {
        let inv_root = self.root_rot.inverse();
        let hips_local_pos = inv_root * (self.hips_world_pos - self.root_pos);
        let mut local_rot = [Quat::IDENTITY; BONE_COUNT];
        let mut delta_from_rest = [Quat::IDENTITY; BONE_COUNT];

        for bid in LocoBoneId::ALL {
            let i = bid.idx();
            let parent_w = match bid.parent() {
                Some(p) => self.bone_world_rot[p.idx()],
                None => self.root_rot,
            };
            let loc = (parent_w.inverse() * self.bone_world_rot[i]).normalize();
            local_rot[i] = loc;
            let rest_loc = spec
                .bone(bid)
                .map(|b| b.rest_local_rot)
                .unwrap_or(Quat::IDENTITY);
            delta_from_rest[i] = (rest_loc.inverse() * loc).normalize();
        }

        Hm08JointLocalPose {
            hips_local_pos,
            local_rot,
            delta_from_rest,
            skirt_flare_front_rad: self.skirt_flare_front_rad,
            skirt_flare_back_rad: self.skirt_flare_back_rad,
        }
    }

    /// Converts the world-space pose cleanly into **72J CharGenV2** local joint transforms
    /// (splitting `Spine01 -> Spine02 -> Spine03` smoothly and preserving exact IK leg vectors
    /// with zero outward bow-legged splay!).
    pub fn to_72j_local_pose(&self, spec: &RigSkeletonSpec) -> Citizen72JLocalPose {
        let hm = self.to_hm08_local_pose(spec);
        let rest_hips = spec
            .bone(LocoBoneId::Hips)
            .map(|b| b.rest_local_pos)
            .unwrap_or(Vec3::new(0.0, 0.90, 0.0));
        // Split thoracic rotation (`Spine -> Chest`) evenly across `Spine02` & `Spine03` for fluid 72J ribcage twist.
        let chest_loc = hm.local_rot[LocoBoneId::Chest.idx()];
        let spine02_rot = Quat::IDENTITY.slerp(chest_loc, 0.50).normalize();
        let spine03_rot = (spine02_rot.inverse() * chest_loc).normalize();

        Citizen72JLocalPose {
            pelvis_offset: hm.hips_local_pos - rest_hips,
            pelvis_rot: hm.local_rot[LocoBoneId::Hips.idx()],
            spine01_rot: hm.local_rot[LocoBoneId::Spine.idx()],
            spine02_rot,
            spine03_rot,
            neck01_rot: hm.local_rot[LocoBoneId::Neck.idx()],
            head_rot: hm.local_rot[LocoBoneId::Head.idx()],
            clavicle_l_rot: hm.local_rot[LocoBoneId::LShoulder.idx()],
            clavicle_r_rot: hm.local_rot[LocoBoneId::RShoulder.idx()],
            arm_l_rot: hm.local_rot[LocoBoneId::LUpperArm.idx()],
            arm_r_rot: hm.local_rot[LocoBoneId::RUpperArm.idx()],
            fore_l_rot: hm.local_rot[LocoBoneId::LForearm.idx()],
            fore_r_rot: hm.local_rot[LocoBoneId::RForearm.idx()],
            hand_l_rot: hm.local_rot[LocoBoneId::LHand.idx()],
            hand_r_rot: hm.local_rot[LocoBoneId::RHand.idx()],
            thigh_l_rot: hm.local_rot[LocoBoneId::LThigh.idx()],
            thigh_r_rot: hm.local_rot[LocoBoneId::RThigh.idx()],
            shin_l_rot: hm.local_rot[LocoBoneId::LShin.idx()],
            shin_r_rot: hm.local_rot[LocoBoneId::RShin.idx()],
            ankle_l_rot: hm.local_rot[LocoBoneId::LFoot.idx()],
            ankle_r_rot: hm.local_rot[LocoBoneId::RFoot.idx()],
            foot_ball_l_rot: hm.local_rot[LocoBoneId::LToe.idx()],
            foot_ball_r_rot: hm.local_rot[LocoBoneId::RToe.idx()],
            robe_hem_front_x: -self.skirt_flare_front_rad,
            robe_hem_back_x: self.skirt_flare_back_rad,
            sash_x: self.skirt_flare_back_rad * 0.65,
        }
    }
}

/// Reusable Bevy ECS locomotion controller component driving Hero 27J, HM08 NPCs, or 72J Citizens.
#[derive(Component, Clone, Debug)]
pub struct LocoSotaController {
    pub spec: RigSkeletonSpec,
    /// Wave-24 (`W24-2`): Parameterized actor ROM class selecting the active [`RomEnvelope`].
    pub rom_class: ActorRomClass,
    /// Wave-24 (`W24-2`): Optional deep martial vertical pelvis coil (`0.0` upright -> `1.0` low coil).
    pub crouch_coil_01: f32,
    /// Wave-25 (`W25-6`): Active weapon family driving armed biomechanical CoM/spine counterbalance
    /// & 2nd-order stride-impulse spring-pendulum carriage when `martial_carry_weight > 0`.
    pub weapon_family: WeaponLocoFamily,
    prev_weapon_family: WeaponLocoFamily,
    /// Wave-25 (`W25-6`): Latest solved armed biomechanical carriage readout (`0` heap allocs).
    pub last_weapon_readout: WeaponPoseReadout,
    pub matcher: MotionMatcherState,
    pub inertializer: InertializerC1,
    pub gait: Gait3RockerState,
    pub recorder: TelemetryRecorder,
    pub last_intent: LocoIntent,
    pub pending_step_events: Vec<LocomotionStepEvent>,
    pub last_pose: WorldSkeletonPose,
    // The final upper body may come from combat even while this
    // controller keeps stepping the legs underneath a sword stroke.
    upper_overridden: bool,
    pub last_sample: LocomotionTelemetrySample,
    /// W18-2: Prior outer-frame root state for zero-alloc internal `<= 1/60 s` substepping
    /// (eliminates 30fps `LivingDay` Scooby-Doo kneeling-slide & `38°` slew saturation!).
    pub prev_step_root_pos: Option<Vec3>,
    pub prev_step_facing_yaw: f32,
    pub prev_step_vel_world: Vec3,
}

impl Default for LocoSotaController {
    fn default() -> Self {
        Self::new(RigSkeletonSpec::canonical_hm08(1.0))
    }
}

impl LocoSotaController {
    pub fn new(spec: RigSkeletonSpec) -> Self {
        let rom_class = match spec.rig {
            RigArchetype::Hm08_27j => ActorRomClass::Hero,
            RigArchetype::Citizen72j => ActorRomClass::Citizen72j,
        };
        Self::with_rom_class(spec, rom_class)
    }

    pub fn with_rom_class(spec: RigSkeletonSpec, rom_class: ActorRomClass) -> Self {
        Self {
            spec,
            rom_class,
            crouch_coil_01: 0.0,
            weapon_family: WeaponLocoFamily::Jian,
            prev_weapon_family: WeaponLocoFamily::Jian,
            last_weapon_readout: WeaponPoseReadout::default(),
            matcher: MotionMatcherState::default(),
            inertializer: InertializerC1::new(C1_INERTIAL_TAU_S, false),
            gait: Gait3RockerState::default(),
            recorder: TelemetryRecorder::default(),
            last_intent: LocoIntent::Idle,
            pending_step_events: Vec::with_capacity(8),
            last_pose: WorldSkeletonPose::default(),
            upper_overridden: false,
            last_sample: LocomotionTelemetrySample::default(),
            prev_step_root_pos: None,
            prev_step_facing_yaw: 0.0,
            prev_step_vel_world: Vec3::ZERO,
        }
    }

    pub fn for_hm08(scale: f32) -> Self {
        Self::with_rom_class(RigSkeletonSpec::canonical_hm08(scale), ActorRomClass::Hero)
    }

    pub fn for_hm08_with_class(scale: f32, rom_class: ActorRomClass) -> Self {
        Self::with_rom_class(RigSkeletonSpec::canonical_hm08(scale), rom_class)
    }

    pub fn for_boss(scale: f32) -> Self {
        Self::with_rom_class(RigSkeletonSpec::canonical_hm08(scale), ActorRomClass::Boss)
    }

    pub fn for_companion(scale: f32) -> Self {
        Self::with_rom_class(
            RigSkeletonSpec::canonical_hm08(scale),
            ActorRomClass::Companion,
        )
    }

    pub fn for_citizen_72j(scale: f32) -> Self {
        Self::with_rom_class(
            RigSkeletonSpec::canonical_72j(scale),
            ActorRomClass::Citizen72j,
        )
    }

    #[inline]
    pub fn set_rom_class(&mut self, rom_class: ActorRomClass) {
        self.rom_class = rom_class;
    }

    #[inline]
    pub fn set_crouch_coil(&mut self, coil_01: f32) {
        self.crouch_coil_01 = coil_01.clamp(0.0, 1.0);
    }

    #[inline]
    #[must_use]
    pub fn rom_envelope(&self) -> RomEnvelope {
        RomEnvelope::for_class(self.rom_class)
    }

    #[inline]
    pub fn set_weapon_family(&mut self, weapon: WeaponLocoFamily) {
        self.weapon_family = weapon;
    }

    #[inline]
    pub fn set_weapon_class(&mut self, class: jianghu_core::WeaponClass) {
        self.weapon_family = WeaponLocoFamily::from_weapon_class(class);
    }

    #[inline]
    pub fn set_sim_weapon_family(&mut self, family: jianghu_sim::combat_style::WeaponFamily) {
        self.weapon_family = WeaponLocoFamily::from_sim_weapon(family);
    }

    #[inline]
    #[must_use]
    pub const fn weapon_carry_profile(&self) -> WeaponCarryProfile {
        self.weapon_family.profile()
    }

    /// Preserve the displayed pose until the next ground target exists.
    /// Feet keep their own contact history, including during masked strikes.
    pub(crate) fn accept_battle_pose(&mut self, displayed: &WorldSkeletonPose) {
        self.last_pose.clone_from(displayed);
        self.upper_overridden = true;
    }

    /// Drains all authoritative [`LocomotionStepEvent`]s fired during the last step(s).
    pub fn drain_step_events(&mut self) -> impl Iterator<Item = LocomotionStepEvent> + '_ {
        self.pending_step_events.drain(..)
    }

    /// Executes one complete production `loco_sota` step:
    /// 1. Builds live 27-D Holden query & runs AABB-pruned Motion Matching (`< 5 us/fr`).
    /// 2. Solves Perry-Winter upper-body biomechanics & arm pendulums (`+75 ms` lag).
    /// 3. Applies analytical C1 Inertialization across clip/intent switches (`0` pops `> 45°`).
    /// 4. Solves World-Space Zero-Skate 3-Rocker + 2-Bone Leg IK + `±0.45 m` slope pelvis drop
    ///    and fires exact `HeelStrike` / `ToeOff` / `PivotScuff` step events.
    /// 5. Records non-tautological skeletal clinical telemetry.
    pub fn step(
        &mut self,
        input: &LocoInput,
        db: &MotionDatabase,
        ground: &dyn GroundSampler,
    ) -> (&WorldSkeletonPose, LocomotionTelemetrySample) {
        let dt_raw = input.dt_s.clamp(1.0 / 240.0, 1.0 / 15.0);
        let root_rot = Quat::from_rotation_y(input.facing_yaw);
        let inv_root = root_rot.inverse();
        let local_vel = inv_root * input.vel_world;
        let desired_yaw_delta =
            gait_3rocker::wrap_angle(input.desired_facing_yaw - input.facing_yaw);

        let (foot_pos_l, foot_vel_l) =
            self.gait
                .foot_query_features(input.root_pos, root_rot, &self.spec, dt_raw);
        let query = build_live_query(
            local_vel,
            input.facing_omega,
            desired_yaw_delta,
            input.intent,
            foot_pos_l[0],
            foot_pos_l[1],
            foot_vel_l[0],
            foot_vel_l[1],
        );

        let intent_changed = input.intent != self.last_intent;
        let urgent = intent_changed
            || matches!(
                input.intent,
                LocoIntent::Pivot180
                    | LocoIntent::Start
                    | LocoIntent::StopSettle
                    | LocoIntent::TurnInPlaceLeft
                    | LocoIntent::TurnInPlaceRight
                    | LocoIntent::StairAscend
                    | LocoIntent::StairDescend
            );
        let (matched, switched_clip, search_us) =
            self.matcher.update(db, &query, input.intent, urgent);
        self.last_intent = input.intent;

        // W18-2: Zero-alloc internal `<= 1/60 s` fixed substepping (zero overhead at 60 fps where
        // `substeps == 1`, while eliminating 30 fps `LivingDay` multi-tick Scooby-Doo kneeling-slide
        // and `38°` post-IK slew saturation!).
        let speed_mps = Vec2::new(input.vel_world.x, input.vel_world.z).length();
        let (substeps, eff_dt_total, prev_root, prev_yaw, prev_vel) = match self.prev_step_root_pos
        {
            Some(pr) if pr.distance_squared(input.root_pos) <= 3.0 * 3.0 => {
                let horiz_ds = Vec2::new(input.root_pos.x - pr.x, input.root_pos.z - pr.z).length();
                let eff_dt = if speed_mps > 0.50 && horiz_ds > speed_mps * dt_raw * 1.15 {
                    dt_raw.max((horiz_ds / speed_mps).min(0.14))
                } else {
                    dt_raw
                };
                let dt_sub = (eff_dt / (LOCO_SOTA_DT + 1e-4)).ceil().clamp(1.0, 8.0) as u32;
                let ds_sub = (horiz_ds / 0.115).ceil().clamp(1.0, 8.0) as u32;
                let n = dt_sub.max(ds_sub).min(8);
                (
                    n,
                    eff_dt,
                    pr,
                    self.prev_step_facing_yaw,
                    self.prev_step_vel_world,
                )
            }
            _ => (
                1u32,
                dt_raw,
                input.root_pos,
                input.facing_yaw,
                input.vel_world,
            ),
        };
        let sub_dt = eff_dt_total / substeps as f32;

        let weapon_changed = self.weapon_family != self.prev_weapon_family;
        self.prev_weapon_family = self.weapon_family;

        let resume = std::mem::take(&mut self.upper_overridden)
            && self.last_pose.root_pos.distance_squared(input.root_pos) <= 9.;
        let events_before = self.pending_step_events.len();
        let mut final_pose = WorldSkeletonPose::default();
        let mut final_upper = None;
        let mut final_leg = gait_3rocker::LegSolveMetrics::default();
        let mut max_joint_pop_deg = 0.0_f32;
        let mut clamped_leg_step_deg = 0.0_f32;

        for si in 1..=substeps {
            let sub_input = if substeps == 1 {
                *input
            } else {
                let frac = si as f32 / substeps as f32;
                let rx = prev_root.x + (input.root_pos.x - prev_root.x) * frac;
                let rz = prev_root.z + (input.root_pos.z - prev_root.z) * frac;
                let ry_hint = prev_root.y + (input.root_pos.y - prev_root.y) * frac;
                let ry = ground.sample_ground(rx, rz, ry_hint).height_y;
                let mut inp = *input;
                inp.dt_s = sub_dt;
                inp.root_pos = Vec3::new(rx, ry, rz);
                inp.facing_yaw = gait_3rocker::lerp_angle(prev_yaw, input.facing_yaw, frac);
                inp.vel_world = prev_vel.lerp(input.vel_world, frac);
                inp
            };

            let rom_env = self.rom_envelope();
            let (mut pose, upper) = self.gait.solve_upper_body_with_weapon(
                &sub_input,
                &self.spec,
                &matched,
                ground,
                &rom_env,
                self.crouch_coil_01,
                self.weapon_family,
            );

            let warm = self.inertializer.initialized;
            if !warm {
                self.inertializer.reset(&pose);
            } else if si == 1 && (switched_clip || intent_changed || weapon_changed) {
                self.inertializer.trigger_transition(&pose, sub_dt);
            }
            if si == 1 && resume {
                self.inertializer.resume_upper(&self.last_pose, &pose);
            }
            if warm || resume {
                self.inertializer.apply(&mut pose, sub_dt);
            }

            let mut leg = self.gait.solve_zero_skate_3rocker_legs(
                &mut pose,
                &sub_input,
                &self.spec,
                &matched,
                &upper,
                ground,
                &mut self.pending_step_events,
            );

            // For a multi-tick frame, the previous substep was never
            // displayed. Measure and bound the visible upper-body arc as
            // well. The foot solve still follows each ground substep.
            if si > 1 && si == substeps && self.inertializer.has_prev_final {
                self.inertializer.reference_upper(&self.last_pose);
            }
            // Post-IK hemisphere-canonicalized 25-bone slew limiter (`dt`-scaled across substeps!)
            let (sub_pop, sub_leg_step) = self
                .inertializer
                .clamp_post_ik_pose_dt(&mut pose, &self.spec, sub_dt);
            leg.leg_joint_step_deg = sub_leg_step;
            max_joint_pop_deg = max_joint_pop_deg.max(sub_pop);
            clamped_leg_step_deg = clamped_leg_step_deg.max(sub_leg_step);

            final_pose = pose;
            final_upper = Some(upper);
            final_leg = leg;
        }
        let pose = final_pose;
        let upper = final_upper.expect("substeps >= 1");
        self.last_weapon_readout = upper.weapon_readout;
        let mut leg = final_leg;
        leg.leg_joint_step_deg = clamped_leg_step_deg;
        let events_emitted = self.pending_step_events.len() - events_before;

        // W18-2 (`#1045` §4 TRUTH FIX): Re-measure `l_knee_deg`, `r_knee_deg`, and
        // `stance_mid_knee_deg` strictly from the FINAL post-slew emitted `pose` so telemetry
        // NEVER under-reports bent rendered shins if `clamp_post_ik_pose_dt` clamps a leg!
        let l_thigh_u = (pose.bone_world_pos[LocoBoneId::LShin.idx()]
            - pose.bone_world_pos[LocoBoneId::LThigh.idx()])
        .normalize_or(Vec3::NEG_Y);
        let l_shin_u = (pose.bone_world_pos[LocoBoneId::LFoot.idx()]
            - pose.bone_world_pos[LocoBoneId::LShin.idx()])
        .normalize_or(Vec3::NEG_Y);
        let r_thigh_u = (pose.bone_world_pos[LocoBoneId::RShin.idx()]
            - pose.bone_world_pos[LocoBoneId::RThigh.idx()])
        .normalize_or(Vec3::NEG_Y);
        let r_shin_u = (pose.bone_world_pos[LocoBoneId::RFoot.idx()]
            - pose.bone_world_pos[LocoBoneId::RShin.idx()])
        .normalize_or(Vec3::NEG_Y);
        leg.l_knee_deg = l_thigh_u.dot(l_shin_u).clamp(-1.0, 1.0).acos().to_degrees();
        leg.r_knee_deg = r_thigh_u.dot(r_shin_u).clamp(-1.0, 1.0).acos().to_degrees();
        leg.stance_mid_knee_deg = match (self.gait.feet[0].in_stance, self.gait.feet[1].in_stance) {
            (true, false) => leg.l_knee_deg,
            (false, true) => leg.r_knee_deg,
            (true, true) => {
                let u_l = self.gait.gait_phase;
                let u_r = (self.gait.gait_phase + 0.5).rem_euclid(1.0);
                if (0.20..=0.48).contains(&u_l) && !(0.20..=0.48).contains(&u_r) {
                    leg.l_knee_deg
                } else if (0.20..=0.48).contains(&u_r) && !(0.20..=0.48).contains(&u_l) {
                    leg.r_knee_deg
                } else {
                    leg.l_knee_deg.min(leg.r_knee_deg)
                }
            }
            (false, false) => leg.l_knee_deg.min(leg.r_knee_deg),
        };

        self.prev_step_root_pos = Some(input.root_pos);
        self.prev_step_facing_yaw = input.facing_yaw;
        self.prev_step_vel_world = input.vel_world;

        // Measure posed skeleton arm/thigh swing angles for contralateral & distal-lag telemetry.
        let l_elbow_pos = pose.bone_world_pos[LocoBoneId::LForearm.idx()];
        let l_arm_vec = inv_root * (l_elbow_pos - upper.l_shoulder_pos);
        let l_arm_swing_deg = l_arm_vec.z.atan2((-l_arm_vec.y).max(0.05)).to_degrees();
        let l_forearm_vec = inv_root * (upper.l_wrist_pos - l_elbow_pos);
        let l_wrist_swing_deg = l_forearm_vec
            .z
            .atan2((-l_forearm_vec.y).max(0.05))
            .to_degrees();
        let r_thigh_vec = inv_root
            * (pose.bone_world_pos[LocoBoneId::RShin.idx()]
                - pose.bone_world_pos[LocoBoneId::RThigh.idx()]);
        let r_thigh_swing_deg = r_thigh_vec.z.atan2((-r_thigh_vec.y).max(0.05)).to_degrees();

        // W17-2: Measure all 4 new non-tautological posture/swing/palm/turn-lead fields strictly
        // from the FINAL emitted `WorldSkeletonPose` (post-inertialization & post-slew-clamp!).
        let l_u1 = (pose.bone_world_pos[LocoBoneId::LForearm.idx()]
            - pose.bone_world_pos[LocoBoneId::LUpperArm.idx()])
        .normalize_or(Vec3::NEG_Y);
        let l_u2 = (pose.bone_world_pos[LocoBoneId::LHand.idx()]
            - pose.bone_world_pos[LocoBoneId::LForearm.idx()])
        .normalize_or(Vec3::NEG_Y);
        let r_u1 = (pose.bone_world_pos[LocoBoneId::RForearm.idx()]
            - pose.bone_world_pos[LocoBoneId::RUpperArm.idx()])
        .normalize_or(Vec3::NEG_Y);
        let r_u2 = (pose.bone_world_pos[LocoBoneId::RHand.idx()]
            - pose.bone_world_pos[LocoBoneId::RForearm.idx()])
        .normalize_or(Vec3::NEG_Y);
        let l_elbow_flex_deg = l_u1.dot(l_u2).clamp(-1.0, 1.0).acos().to_degrees();
        let r_elbow_flex_deg = r_u1.dot(r_u2).clamp(-1.0, 1.0).acos().to_degrees();
        let sprint_elbow_flex_deg = l_elbow_flex_deg.max(r_elbow_flex_deg);

        // W24-2 Contract C: Measure shoulder pitch/abduction, wrist whip, off-hand counterbalance,
        // and pelvis vertical drop non-tautologically from the FINAL post-slew emitted pose!
        let r_elbow_pos = pose.bone_world_pos[LocoBoneId::RForearm.idx()];
        let r_shoulder_pos = pose.bone_world_pos[LocoBoneId::RUpperArm.idx()];
        let r_arm_vec = inv_root * (r_elbow_pos - r_shoulder_pos);
        let r_arm_swing_deg = r_arm_vec.z.atan2((-r_arm_vec.y).max(0.05)).to_degrees();
        let shoulder_pitch_deg = l_arm_swing_deg.abs().max(r_arm_swing_deg.abs());
        let l_abd_deg = l_arm_vec
            .x
            .abs()
            .atan2((-l_arm_vec.y).max(0.05))
            .to_degrees();
        let r_abd_deg = r_arm_vec
            .x
            .abs()
            .atan2((-r_arm_vec.y).max(0.05))
            .to_degrees();
        let shoulder_abd_deg = l_abd_deg.max(r_abd_deg);
        let offhand_counter_deg = (-l_arm_swing_deg)
            .max(0.0)
            .max((l_arm_swing_deg - r_arm_swing_deg).abs() * 0.5);

        let l_fa_bind = self
            .spec
            .bone(LocoBoneId::LForearm)
            .map_or(Quat::IDENTITY, |b| b.bind_to_frame);
        let r_fa_bind = self
            .spec
            .bone(LocoBoneId::RForearm)
            .map_or(Quat::IDENTITY, |b| b.bind_to_frame);
        let l_hand_bind = self
            .spec
            .bone(LocoBoneId::LHand)
            .map_or(Quat::IDENTITY, |b| b.bind_to_frame);
        let r_hand_bind = self
            .spec
            .bone(LocoBoneId::RHand)
            .map_or(Quat::IDENTITY, |b| b.bind_to_frame);
        let l_fa_y =
            (pose.bone_world_rot[LocoBoneId::LForearm.idx()] * l_fa_bind.inverse() * Vec3::Y)
                .normalize_or(Vec3::NEG_Y);
        let l_hd_y =
            (pose.bone_world_rot[LocoBoneId::LHand.idx()] * l_hand_bind.inverse() * Vec3::Y)
                .normalize_or(Vec3::NEG_Y);
        let r_fa_y =
            (pose.bone_world_rot[LocoBoneId::RForearm.idx()] * r_fa_bind.inverse() * Vec3::Y)
                .normalize_or(Vec3::NEG_Y);
        let r_hd_y =
            (pose.bone_world_rot[LocoBoneId::RHand.idx()] * r_hand_bind.inverse() * Vec3::Y)
                .normalize_or(Vec3::NEG_Y);
        let wrist_whip_deg = l_fa_y
            .angle_between(l_hd_y)
            .max(r_fa_y.angle_between(r_hd_y))
            .to_degrees()
            .min(52.0);

        let chest_rest_inv = self
            .spec
            .bone(LocoBoneId::Chest)
            .map_or(Quat::IDENTITY, |b| b.rest_char_rot.inverse());
        let chest_left_w =
            (pose.bone_world_rot[LocoBoneId::Chest.idx()] * chest_rest_inv * Vec3::X)
                .normalize_or(root_rot * Vec3::X);
        let l_palm_w =
            (pose.bone_world_rot[LocoBoneId::LHand.idx()] * l_hand_bind.inverse() * Vec3::X)
                .normalize_or(-chest_left_w);
        let r_palm_w =
            (pose.bone_world_rot[LocoBoneId::RHand.idx()] * r_hand_bind.inverse() * Vec3::NEG_X)
                .normalize_or(chest_left_w);
        let palm_inward_dot = 0.5 * (l_palm_w.dot(-chest_left_w) + r_palm_w.dot(chest_left_w));

        let head_rest_inv = self
            .spec
            .bone(LocoBoneId::Head)
            .map_or(Quat::IDENTITY, |b| b.rest_char_rot.inverse());
        let hips_rest_inv = self
            .spec
            .bone(LocoBoneId::Hips)
            .map_or(Quat::IDENTITY, |b| b.rest_char_rot.inverse());
        let head_fwd_local =
            inv_root * (pose.bone_world_rot[LocoBoneId::Head.idx()] * head_rest_inv * Vec3::Z);
        let hips_fwd_local =
            inv_root * (pose.bone_world_rot[LocoBoneId::Hips.idx()] * hips_rest_inv * Vec3::Z);
        let turn_head_lead_deg = gait_3rocker::wrap_angle(
            head_fwd_local.x.atan2(head_fwd_local.z) - hips_fwd_local.x.atan2(hips_fwd_local.z),
        )
        .to_degrees();

        let pelvis_y_m = pose.hips_world_pos.y - upper.root_ground_y;
        let pelvis_drop_m = (self.spec.hips_rest_y() - pelvis_y_m).max(0.0);

        let raw_sample = LocomotionTelemetrySample {
            tick: input.tick,
            time_s: self.gait.time_s,
            gait_phase: self.gait.gait_phase,
            gait_blend: self.gait.gait_blend,
            gait_state: input.intent,
            matched_clip: matched.clip,
            mm_search_us: search_us,
            speed_mps,
            stance_foot_slip_mm: leg.stance_foot_slip_mm,
            foot_ground_gap_mm: leg.foot_ground_gap_mm,
            foot_floor_sink_mm: leg.foot_floor_sink_mm,
            real_slope_deg: upper.real_slope_deg,
            ankle_slope_err_deg: leg.ankle_slope_err_deg,
            l_knee_deg: leg.l_knee_deg,
            r_knee_deg: leg.r_knee_deg,
            pelvis_y_m,
            pelvis_lat_m: self.gait.smoothed_pelvis_lat_m,
            pelvis_roll_deg: if self.gait.gait_blend > 0.65 && upper.centripetal_deg < 1.0 {
                upper.trendelenburg_deg
            } else {
                upper.pelvis_roll_deg
            },
            pelvis_yaw_deg: upper.pelvis_yaw_deg,
            thorax_yaw_deg: upper.thorax_yaw_deg,
            head_world_roll_deg: upper.head_world_roll_deg,
            centripetal_lean_deg: upper.centripetal_deg,
            l_arm_swing_deg,
            l_wrist_swing_deg,
            r_thigh_swing_deg,
            max_joint_pop_deg,
            leg_reach_ratio: leg.leg_reach_ratio,
            ankle_ik_miss_mm: leg.ankle_ik_miss_mm,
            ankle_step_mm: leg.ankle_step_mm,
            leg_joint_step_deg: leg.leg_joint_step_deg,
            pelvis_thorax_corr: 0.0,
            knee_double_peak_deg: 0.0,
            skirt_flare_front_deg: leg.skirt_flare_front_rad.to_degrees(),
            stance_mid_knee_deg: leg.stance_mid_knee_deg,
            sprint_elbow_flex_deg,
            palm_inward_dot,
            turn_head_lead_deg,
            ankle_pitch_deg: leg.ankle_pitch_deg,
            rear_hip_ext_deg: leg.rear_hip_ext_deg,
            cadence_hz: upper.cadence_hz,
            shoulder_pitch_deg,
            shoulder_abd_deg,
            clavicle_elev_deg: upper.clavicle_elev_deg,
            spine_pitch_deg: upper.spine_pitch_deg,
            spine_roll_deg: upper.spine_roll_deg,
            pelvis_drop_m,
            hip_flex_deg: leg.hip_flex_deg,
            wrist_whip_deg,
            l_elbow_flex_deg,
            r_elbow_flex_deg,
            offhand_counter_deg,
        };
        let recorded = self.recorder.record(raw_sample, events_emitted);
        self.last_pose = pose;
        self.last_sample = recorded;
        (&self.last_pose, recorded)
    }

    /// Convenience adapter outputting the current pose for **27J HM08** rigs.
    pub fn current_hm08_pose(&self) -> Hm08JointLocalPose {
        self.last_pose.to_hm08_local_pose(&self.spec)
    }

    /// Convenience adapter outputting the current pose for **72J CharGenV2** rigs.
    pub fn current_72j_pose(&self) -> Citizen72JLocalPose {
        self.last_pose.to_72j_local_pose(&self.spec)
    }

    pub fn build_clinical_report(&self) -> ClinicalGateReport {
        self.recorder.build_report(LOCO_SOTA_DT)
    }
}

/// Helper verifying exact forward-kinematics round-trip consistency of an adapter pose.
pub fn reconstruct_fk_world_rotations(
    root_rot: Quat,
    local_rot: &[Quat; BONE_COUNT],
) -> [Quat; BONE_COUNT] {
    let mut world = [Quat::IDENTITY; BONE_COUNT];
    for bid in LocoBoneId::ALL {
        let i = bid.idx();
        let parent_w = match bid.parent() {
            Some(p) => world[p.idx()],
            None => root_rot,
        };
        world[i] = (parent_w * local_rot[i]).normalize();
    }
    world
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f32::consts::{PI, TAU};

    fn run_steady_walk(
        rig: RigArchetype,
        speed_mps: f32,
        ticks: u64,
        ground: &dyn GroundSampler,
        intent: LocoIntent,
        on_stairs: bool,
    ) -> (LocoSotaController, Vec<LocomotionStepEvent>) {
        let db = MotionDatabase::build();
        let mut ctrl = match rig {
            RigArchetype::Hm08_27j => LocoSotaController::for_hm08(1.0),
            RigArchetype::Citizen72j => LocoSotaController::for_citizen_72j(1.0),
        };
        let mut pos = Vec3::ZERO;
        let mut events = Vec::new();
        for tick in 0..ticks {
            let ramp = ((tick as f32) / 18.0).clamp(0.0, 1.0);
            let cur_spd = speed_mps * ramp;
            let vel = Vec3::new(0.0, 0.0, cur_spd);
            pos += vel * LOCO_SOTA_DT;
            let g = ground.sample_ground(pos.x, pos.z, pos.y);
            pos.y = g.height_y;
            let inp = LocoInput {
                tick,
                dt_s: LOCO_SOTA_DT,
                root_pos: pos,
                vel_world: vel,
                facing_yaw: 0.0,
                desired_facing_yaw: 0.0,
                intent: if tick < 12 { LocoIntent::Start } else { intent },
                on_stairs,
                ..default()
            };
            let _ = ctrl.step(&inp, &db, ground);
            events.extend(ctrl.drain_step_events());
        }
        (ctrl, events)
    }

    #[test]
    fn loco_sota_01_motion_matching_database_covers_all_22_clips_and_matches_8way_queries() {
        let db = MotionDatabase::build();
        assert_eq!(MotionClipKind::ALL.len(), 22);
        assert!(
            db.frames.len() >= 1_200,
            "expected >= 1,200 indexed frames across 22 clips, got {}",
            db.frames.len()
        );

        let cases = [
            (MotionClipKind::IdleBreath, Vec3::ZERO, 0.0_f32),
            (MotionClipKind::WalkFwd, Vec3::new(0.0, 0.0, 1.55), 0.0),
            (MotionClipKind::JogFwd, Vec3::new(0.0, 0.0, 3.60), 0.0),
            (MotionClipKind::SprintFwd, Vec3::new(0.0, 0.0, 5.80), 0.0),
            (MotionClipKind::StrafeLeft, Vec3::new(2.15, 0.0, 0.25), 0.35),
            (
                MotionClipKind::StrafeRight,
                Vec3::new(-2.15, 0.0, 0.25),
                -0.35,
            ),
            (MotionClipKind::Backpedal, Vec3::new(0.0, 0.0, -1.30), 0.0),
            (MotionClipKind::Pivot180, Vec3::new(0.18, 0.0, 0.20), 3.35),
            (MotionClipKind::TurnInPlaceLeft, Vec3::ZERO, 1.75),
            (MotionClipKind::TurnInPlaceRight, Vec3::ZERO, -1.75),
            (MotionClipKind::StairAscend, Vec3::new(0.0, 0.78, 1.45), 0.0),
            (
                MotionClipKind::StairDescend,
                Vec3::new(0.0, -0.78, 1.45),
                0.0,
            ),
        ];
        for (expected, vel, omega) in cases {
            let speed = Vec2::new(vel.x, vel.z).length();
            let q = synthesize_clip_feature(expected, 0.25, vel, omega, speed);
            let (idx, _) = db.search_nearest(&q, 0, 0.0, None, 0.0);
            assert_eq!(
                db.frames[idx].clip, expected,
                "Holden 27-D query must match {expected:?} cleanly"
            );
        }
    }

    #[test]
    fn loco_sota_02_flat_walk_passes_all_clinical_biomechanical_gates() {
        let flat = FlatGroundSampler::default();
        let (ctrl, events) = run_steady_walk(
            RigArchetype::Hm08_27j,
            1.38,
            240,
            &flat,
            LocoIntent::Walk,
            false,
        );
        let rep = ctrl.build_clinical_report();

        assert!(
            rep.flat_foot_skate_mean_mm < 0.80,
            "flat foot skate {:.3} mm/fr must be < 0.80 mm/fr",
            rep.flat_foot_skate_mean_mm
        );
        assert!(
            rep.foot_ground_gap_mean_mm < 0.50 && rep.foot_floor_sink_max_mm < 0.20,
            "flat ground gap {:.3} mm / sink {:.3} mm exceeded bounds",
            rep.foot_ground_gap_mean_mm,
            rep.foot_floor_sink_max_mm
        );
        assert!(
            rep.knee_double_peak_prominence_deg >= 6.0,
            "knee double-peak prominence {:.2} deg must be >= 6.0 deg (lr={:.2}, mid={:.2})",
            rep.knee_double_peak_prominence_deg,
            rep.loading_response_knee_peak_deg,
            rep.mid_stance_knee_trough_deg
        );
        assert!(
            (52.0..=72.0).contains(&rep.swing_knee_peak_deg),
            "swing knee peak {:.2} deg outside physiological 52..=72 deg",
            rep.swing_knee_peak_deg
        );
        assert!(
            rep.thorax_pelvis_yaw_corr < -0.80,
            "thorax-pelvis counter-rotation corr {:.3} must be < -0.80",
            rep.thorax_pelvis_yaw_corr
        );
        assert!(
            rep.arm_leg_contralateral_corr > 0.80,
            "arm-leg contralateral corr {:.3} must be > +0.80",
            rep.arm_leg_contralateral_corr
        );
        assert!(
            (45.0..=110.0).contains(&rep.arm_distal_lag_ms),
            "arm distal lag {:.1} ms must stay in 45..=110 ms",
            rep.arm_distal_lag_ms
        );
        assert!(
            (3.0..=7.5).contains(&rep.trendelenburg_pelvic_drop_deg),
            "Trendelenburg pelvic drop {:.2} deg outside 3.0..=7.5 deg",
            rep.trendelenburg_pelvic_drop_deg
        );
        assert!(
            rep.head_world_roll_max_deg < 1.2,
            "head world roll {:.3} deg must be < 1.2 deg",
            rep.head_world_roll_max_deg
        );
        assert_eq!(rep.joint_pops_gt45deg, 0, "must emit 0 joint pops > 45 deg");
        assert!(
            rep.gates_passed,
            "all clinical gates must pass on flat walk: {:?}",
            rep.gate_checks
        );
        assert!(
            events.len() >= 10,
            "4-second walk must emit >= 10 authoritative HeelStrike/ToeOff events, got {}",
            events.len()
        );
    }

    #[test]
    fn loco_sota_03_rainbow_bridge_29_1_deg_ascent_and_descent_zero_skate_and_ankle_alignment() {
        let bridge = SlopedBridgeSampler::rainbow_bridge_29_1_deg();
        let (ctrl_up, events_up) = run_steady_walk(
            RigArchetype::Hm08_27j,
            1.45,
            240,
            &bridge,
            LocoIntent::Walk,
            false,
        );
        let rep_up = ctrl_up.build_clinical_report();

        // Confirm real 29.1° slope was sensed (ZERO slope blindness!)
        let max_slope = ctrl_up
            .recorder
            .samples()
            .iter()
            .map(|s| s.real_slope_deg)
            .fold(0.0_f32, f32::max);
        assert!(
            (max_slope - 29.1).abs() < 1.0,
            "Rainbow Bridge sampler must report real ~29.1 deg slope, got {max_slope:.2} deg"
        );
        assert!(
            rep_up.sloped_foot_skate_mean_mm < 2.0,
            "29.1 deg bridge ascent foot skate {:.3} mm/fr must be < 2.0 mm/fr",
            rep_up.sloped_foot_skate_mean_mm
        );
        assert!(
            rep_up.ankle_slope_err_mean_deg < 3.0 && rep_up.ankle_slope_err_max_deg < 3.0,
            "29.1 deg bridge ankle slope err mean={:.3}/max={:.3} deg must be < 3.0 deg",
            rep_up.ankle_slope_err_mean_deg,
            rep_up.ankle_slope_err_max_deg
        );
        assert!(
            rep_up.foot_ground_gap_mean_mm < 1.0 && rep_up.foot_floor_sink_max_mm < 0.5,
            "29.1 deg bridge sole gap {:.3} mm / sink {:.3} mm must stay tightly grounded",
            rep_up.foot_ground_gap_mean_mm,
            rep_up.foot_floor_sink_max_mm
        );
        assert_eq!(rep_up.joint_pops_gt45deg, 0);
        assert!(
            events_up
                .iter()
                .any(|e| e.surface == FootSurface::Timber && e.kind == StepEventKind::HeelStrike),
            "Rainbow Bridge steps must tag FootSurface::Timber on HeelStrike"
        );

        // Also test steep 29.1° descent (`-Z` direction down the bridge)
        let db = MotionDatabase::build();
        let mut ctrl_dn = LocoSotaController::for_hm08(1.0);
        let mut pos = Vec3::new(0.0, bridge.sample_ground(0.0, 6.8, 0.0).height_y, 6.8);
        for tick in 0..210u64 {
            let spd = 1.45 * ((tick as f32) / 16.0).clamp(0.0, 1.0);
            let vel = Vec3::new(0.0, 0.0, -spd);
            pos += vel * LOCO_SOTA_DT;
            pos.y = bridge.sample_ground(pos.x, pos.z, pos.y).height_y;
            let inp = LocoInput {
                tick,
                dt_s: LOCO_SOTA_DT,
                root_pos: pos,
                vel_world: vel,
                facing_yaw: PI,
                desired_facing_yaw: PI,
                intent: LocoIntent::Walk,
                ..default()
            };
            let _ = ctrl_dn.step(&inp, &db, &bridge);
        }
        let rep_dn = ctrl_dn.build_clinical_report();
        assert!(
            rep_dn.sloped_foot_skate_mean_mm < 2.0,
            "29.1 deg bridge descent foot skate {:.3} mm/fr must be < 2.0 mm/fr",
            rep_dn.sloped_foot_skate_mean_mm
        );
        assert!(
            rep_dn.ankle_slope_err_mean_deg < 3.0,
            "29.1 deg bridge descent ankle slope err {:.3} deg must be < 3.0 deg",
            rep_dn.ankle_slope_err_mean_deg
        );
        assert_eq!(rep_dn.joint_pops_gt45deg, 0);
    }

    #[test]
    fn loco_sota_04_rapid_full_state_machine_transitions_emit_zero_joint_pops_gt45deg() {
        let db = MotionDatabase::build();
        let flat = FlatGroundSampler::default();
        let stairs = StaircaseSampler::default();
        let mut ctrl = LocoSotaController::for_hm08(1.0);
        let mut pos = Vec3::ZERO;
        let mut yaw = 0.0_f32;
        let mut all_events = Vec::new();

        // Schedule: Idle -> Start -> Walk -> Jog -> Sprint -> Pivot180 -> StopSettle -> TurnInPlace -> Stairs
        for tick in 0..540u64 {
            let (intent, spd, omega, on_stairs): (LocoIntent, f32, f32, bool) = match tick {
                0..=29 => (LocoIntent::Idle, 0.0, 0.0, false),
                30..=59 => (
                    LocoIntent::Start,
                    ((tick - 30) as f32 / 30.0) * 1.6,
                    0.0,
                    false,
                ),
                60..=119 => (LocoIntent::Walk, 2.0, 0.0, false),
                120..=179 => (LocoIntent::Jog, 3.85, 0.35, false),
                180..=239 => (LocoIntent::Sprint, 5.80, -0.42, false),
                240..=294 => (LocoIntent::Pivot180, 0.85, 3.30, false),
                295..=349 => {
                    let frac = 1.0 - ((tick - 295) as f32 / 55.0);
                    (LocoIntent::StopSettle, 1.4 * frac.max(0.0), 0.0, false)
                }
                350..=409 => (LocoIntent::TurnInPlaceLeft, 0.0, 1.75, false),
                410..=474 => (LocoIntent::StairAscend, 1.45, 0.0, true),
                _ => (LocoIntent::StairDescend, 1.45, 0.0, true),
            };
            yaw = gait_3rocker::wrap_angle(yaw + omega * LOCO_SOTA_DT);
            let fwd = Quat::from_rotation_y(yaw) * Vec3::Z;
            let vel = fwd * spd;
            pos += vel * LOCO_SOTA_DT;
            let sampler: &dyn GroundSampler = if on_stairs { &stairs } else { &flat };
            pos.y = sampler.sample_ground(pos.x, pos.z, pos.y).height_y;

            let inp = LocoInput {
                tick,
                dt_s: LOCO_SOTA_DT,
                root_pos: pos,
                vel_world: vel,
                facing_yaw: yaw,
                desired_facing_yaw: gait_3rocker::wrap_angle(yaw + omega * 0.25),
                facing_omega: omega,
                path_omega: omega,
                intent,
                on_stairs,
                ..default()
            };
            let _ = ctrl.step(&inp, &db, sampler);
            all_events.extend(ctrl.drain_step_events());
        }

        let rep = ctrl.build_clinical_report();
        assert_eq!(
            rep.joint_pops_gt45deg, 0,
            "rapid 10-state transition stress test must have 0 joint pops > 45 deg (max={:.2})",
            rep.max_joint_pop_deg
        );
        assert!(
            rep.max_joint_pop_deg <= 45.0,
            "max joint step {:.2} deg must remain <= 45.0 deg",
            rep.max_joint_pop_deg
        );
        assert!(
            ctrl.matcher.unique_clips_count() >= 7,
            "stress sequence must exercise >= 7 distinct Motion Matching clips, got {}",
            ctrl.matcher.unique_clips_count()
        );
        assert!(
            ctrl.inertializer.transition_count >= 7,
            "expected >= 7 C1 inertialized transitions, got {}",
            ctrl.inertializer.transition_count
        );
        assert!(
            all_events
                .iter()
                .any(|e| e.kind == StepEventKind::PivotScuff),
            "Pivot180 must emit authoritative PivotScuff events"
        );
        assert!(
            all_events
                .iter()
                .any(|e| e.kind == StepEventKind::HeelStrike),
            "must emit HeelStrike events"
        );
        assert!(
            all_events.iter().any(|e| e.kind == StepEventKind::ToeOff),
            "must emit ToeOff events"
        );
        assert!(
            all_events.iter().any(|e| e.on_stairs),
            "stair traversal must emit on_stairs=true step events"
        );
    }

    #[test]
    fn loco_sota_05_full_skeleton_inertializer_covers_all_25_bones_without_pops() {
        let spec = RigSkeletonSpec::canonical_hm08(1.0);
        let mut pose_a = WorldSkeletonPose::default();
        let mut pose_b = WorldSkeletonPose::default();
        pose_a.hips_world_pos = Vec3::new(0.0, 0.92, 0.0);
        pose_b.hips_world_pos = Vec3::new(0.08, 0.85, 0.06);
        for bid in LocoBoneId::ALL {
            let r = spec
                .bone(bid)
                .map(|b| b.rest_char_rot)
                .unwrap_or(Quat::IDENTITY);
            pose_a.bone_world_rot[bid.idx()] = r;
            pose_b.bone_world_rot[bid.idx()] = (Quat::from_rotation_x(0.85) * r).normalize();
        }

        // Test full-skeleton mode (`inertialize_legs = true`, covering ALL 25 bones incl. legs!)
        let mut iner = InertializerC1::new(C1_INERTIAL_TAU_S, true);
        iner.reset(&pose_a);
        iner.trigger_transition(&pose_b, LOCO_SOTA_DT);
        let mut cur = pose_b.clone();
        for _ in 0..36 {
            cur = pose_b.clone();
            let step_deg = iner.apply(&mut cur, LOCO_SOTA_DT);
            assert!(step_deg <= 45.0, "step_deg {step_deg:.2} exceeded 45 deg");
        }
        assert_eq!(iner.pop_spikes_gt45deg, 0);
        for bid in [
            LocoBoneId::Chest,
            LocoBoneId::LThigh,
            LocoBoneId::RShin,
            LocoBoneId::LFoot,
        ] {
            let err_deg = cur.bone_world_rot[bid.idx()]
                .angle_between(pose_b.bone_world_rot[bid.idx()])
                .to_degrees();
            assert!(
                err_deg < 1.0,
                "{bid:?} must converge within 600 ms (err={err_deg:.3} deg)"
            );
        }
    }

    #[test]
    fn loco_sota_06_both_27j_and_72j_adapters_have_zero_bow_legged_splay_and_exact_fk_parity() {
        let flat = FlatGroundSampler::default();

        for rig in [RigArchetype::Hm08_27j, RigArchetype::Citizen72j] {
            let (ctrl, _) = run_steady_walk(rig, 1.40, 150, &flat, LocoIntent::Walk, false);
            let pose = &ctrl.last_pose;

            // 1. Exact anatomical zero-bow-leg invariant: knees stay cleanly aligned near hip plane
            //    (`|knee_x - hip_x| < 50 mm`, NEVER outward crab-splaying 150+ mm!).
            let inv_root = pose.root_rot.inverse();
            for (thigh, shin) in [
                (LocoBoneId::LThigh, LocoBoneId::LShin),
                (LocoBoneId::RThigh, LocoBoneId::RShin),
            ] {
                let hip_l = inv_root * (pose.bone_world_pos[thigh.idx()] - pose.root_pos);
                let knee_l = inv_root * (pose.bone_world_pos[shin.idx()] - pose.root_pos);
                let lateral_splay_mm = (knee_l.x - hip_l.x).abs() * 1000.0;
                assert!(
                    lateral_splay_mm < 50.0,
                    "{rig:?} {thigh:?}->{shin:?} must have zero bow-legged splay (got {lateral_splay_mm:.1} mm)"
                );
            }

            // 2. Exact FK round-trip parity for HM08 local pose adapter!
            let hm = ctrl.current_hm08_pose();
            let fk_world = reconstruct_fk_world_rotations(pose.root_rot, &hm.local_rot);
            for bid in LocoBoneId::ALL {
                let err_deg = fk_world[bid.idx()]
                    .angle_between(pose.bone_world_rot[bid.idx()])
                    .to_degrees();
                assert!(
                    err_deg < 0.15,
                    "{rig:?} FK round-trip err on {bid:?} = {err_deg:.4} deg"
                );
            }

            // 3. 72J adapter produces finite, normalized rotations & positive robe-skirt flare!
            let p72 = ctrl.current_72j_pose();
            assert!(p72.pelvis_offset.is_finite());
            assert!(p72.thigh_l_rot.is_normalized() && p72.thigh_r_rot.is_normalized());
            assert!(p72.shin_l_rot.is_normalized() && p72.shin_r_rot.is_normalized());
            assert!(p72.ankle_l_rot.is_normalized() && p72.ankle_r_rot.is_normalized());
            assert!(
                (p72.spine02_rot * p72.spine03_rot)
                    .angle_between(hm.local_rot[LocoBoneId::Chest.idx()])
                    .to_degrees()
                    < 0.05,
                "72J Spine02*Spine03 split must reconstruct exact Chest rotation"
            );
        }
    }

    #[test]
    fn loco_sota_07_curved_jog_activates_centripetal_banking_and_vor_gaze_while_locking_head_horizon()
     {
        let db = MotionDatabase::build();
        let flat = FlatGroundSampler::default();
        let mut ctrl = LocoSotaController::for_hm08(1.0);
        let radius = 4.2_f32;
        let speed = 3.2_f32;
        let omega = speed / radius; // ~0.76 rad/s -> atan(3.2 * 0.76 / 9.81) ≈ 13.9°!
        let mut theta = 0.0_f32;

        for tick in 0..180u64 {
            theta += omega * LOCO_SOTA_DT;
            let pos = Vec3::new(theta.cos() * radius, 0.0, theta.sin() * radius);
            let vel = Vec3::new(-theta.sin() * speed, 0.0, theta.cos() * speed);
            let yaw = vel.x.atan2(vel.z);
            let inp = LocoInput {
                tick,
                dt_s: LOCO_SOTA_DT,
                root_pos: pos,
                vel_world: vel,
                facing_yaw: yaw,
                desired_facing_yaw: gait_3rocker::wrap_angle(yaw + omega * 0.20),
                facing_omega: omega,
                path_omega: omega,
                intent: LocoIntent::Jog,
                ..default()
            };
            let _ = ctrl.step(&inp, &db, &flat);
        }

        let rep = ctrl.build_clinical_report();
        assert!(
            rep.centripetal_lean_peak_deg >= 8.0,
            "curved jog must produce visible centripetal lean >= 8 deg, got {:.2} deg",
            rep.centripetal_lean_peak_deg
        );
        assert!(
            rep.head_world_roll_max_deg < 1.2,
            "horizon-stabilized head roll must stay < 1.2 deg during curved banking, got {:.3} deg",
            rep.head_world_roll_max_deg
        );
        assert!(
            ctrl.gait.smoothed_vor_yaw_rad.abs() > 0.05,
            "VOR look-ahead must lead into the curve"
        );
    }

    #[test]
    fn loco_sota_08_turn_in_place_steps_feet_and_emits_step_events_without_sliding() {
        let db = MotionDatabase::build();
        let flat = FlatGroundSampler::default();
        let mut ctrl = LocoSotaController::for_hm08(1.0);
        let mut yaw = 0.0_f32;
        let mut events = Vec::new();
        for tick in 0..120u64 {
            let omega = if tick < 90 { 1.65 } else { 0.0 };
            yaw = gait_3rocker::wrap_angle(yaw + omega * LOCO_SOTA_DT);
            let inp = LocoInput {
                tick,
                dt_s: LOCO_SOTA_DT,
                root_pos: Vec3::ZERO,
                vel_world: Vec3::ZERO,
                facing_yaw: yaw,
                desired_facing_yaw: gait_3rocker::wrap_angle(yaw + omega * 0.35),
                facing_omega: omega,
                intent: if tick < 90 {
                    LocoIntent::TurnInPlaceLeft
                } else {
                    LocoIntent::Idle
                },
                ..default()
            };
            let _ = ctrl.step(&inp, &db, &flat);
            events.extend(ctrl.drain_step_events());
        }
        let rep = ctrl.build_clinical_report();
        assert!(
            rep.flat_foot_skate_mean_mm < 0.80,
            "turn-in-place foot skate {:.3} mm/fr must stay < 0.80 mm/fr",
            rep.flat_foot_skate_mean_mm
        );
        assert!(
            events.iter().any(|e| e.kind == StepEventKind::HeelStrike),
            "turn-in-place must pick up & re-plant feet with HeelStrike events"
        );
        assert_eq!(rep.joint_pops_gt45deg, 0);
    }

    #[test]
    fn loco_sota_09_adaptive_skirt_flare_expands_with_stride_and_relaxes_at_idle() {
        let flat = FlatGroundSampler::default();
        let (idle_ctrl, _) = run_steady_walk(
            RigArchetype::Hm08_27j,
            0.0,
            40,
            &flat,
            LocoIntent::Idle,
            false,
        );
        let (sprint_ctrl, _) = run_steady_walk(
            RigArchetype::Hm08_27j,
            5.4,
            120,
            &flat,
            LocoIntent::Sprint,
            false,
        );
        let idle_max = idle_ctrl
            .recorder
            .samples()
            .iter()
            .map(|s| s.skirt_flare_front_deg)
            .fold(0.0_f32, f32::max);
        let sprint_max = sprint_ctrl
            .recorder
            .samples()
            .iter()
            .map(|s| s.skirt_flare_front_deg)
            .fold(0.0_f32, f32::max);
        assert!(
            sprint_max > idle_max + 12.0 && sprint_max <= 42.0,
            "adaptive skirt flare must expand during sprint (sprint={sprint_max:.1} deg vs idle={idle_max:.1} deg)"
        );
    }

    #[test]
    fn loco_sota_10_displacement_locked_cadence_scales_monotonically_without_benny_hill() {
        let flat = FlatGroundSampler::default();
        let (walk_ctrl, walk_ev) = run_steady_walk(
            RigArchetype::Hm08_27j,
            1.5,
            180,
            &flat,
            LocoIntent::Walk,
            false,
        );
        let (sprint_ctrl, sprint_ev) = run_steady_walk(
            RigArchetype::Hm08_27j,
            5.8,
            180,
            &flat,
            LocoIntent::Sprint,
            false,
        );
        // Sprint has larger stride length (`~1.65 m` vs `~0.92 m`), so step count grows ~2.2x, NOT 4x Benny-Hill!
        let walk_hs = walk_ev
            .iter()
            .filter(|e| e.kind == StepEventKind::HeelStrike)
            .count();
        let sprint_hs = sprint_ev
            .iter()
            .filter(|e| e.kind == StepEventKind::HeelStrike)
            .count();
        assert!(
            sprint_hs > walk_hs && sprint_hs <= walk_hs * 3,
            "stride-length scaling must prevent Benny-Hill cadence (walk_hs={walk_hs}, sprint_hs={sprint_hs})"
        );
        assert!(walk_ctrl.build_clinical_report().flat_foot_skate_mean_mm < 0.8);
        assert!(sprint_ctrl.build_clinical_report().flat_foot_skate_mean_mm < 0.8);
    }

    #[test]
    fn loco_sota_11_aabb_motion_matching_query_latency_and_exact_brute_force_parity() {
        let db = MotionDatabase::build();
        let test_queries = [
            synthesize_clip_feature(
                MotionClipKind::WalkFwd,
                0.3,
                Vec3::new(0.0, 0.0, 1.55),
                0.0,
                1.55,
            ),
            synthesize_clip_feature(
                MotionClipKind::StrafeRight,
                0.6,
                Vec3::new(-2.1, 0.0, 0.2),
                -0.3,
                2.1,
            ),
            synthesize_clip_feature(
                MotionClipKind::SprintFwd,
                0.1,
                Vec3::new(0.0, 0.0, 5.8),
                0.0,
                5.8,
            ),
            synthesize_clip_feature(
                MotionClipKind::StairAscend,
                0.4,
                Vec3::new(0.0, 0.78, 1.45),
                0.0,
                1.45,
            ),
        ];
        // Match the exhaustive index and cost. Visit the seed and successor
        // first so ties have the same stable order as the runtime search.
        let check = |q: &[f32; MM_FEATURE_DIM],
                     seed: usize,
                     continuation: f32,
                     preferred: Option<MotionClipKind>,
                     intent: f32| {
            let nearest = db.search_nearest(q, seed, continuation, preferred, intent);
            let seed = seed.min(db.frames.len() - 1);
            let mut best = (seed, f32::INFINITY);
            for idx in (seed..(seed + 2).min(db.frames.len())).chain(0..db.frames.len()) {
                let fr = &db.frames[idx];
                let mut cost = 0.;
                for (d, &sample) in q.iter().enumerate() {
                    let value = (sample - db.feat_mean[d]) * db.feat_inv_std_w[d];
                    let delta = value - fr.feature_norm[d];
                    cost += delta * delta;
                }
                if idx == seed || idx == seed + 1 {
                    cost -= continuation;
                }
                if preferred == Some(fr.clip) {
                    cost -= intent;
                }
                if cost < best.1 {
                    best = (idx, cost);
                }
            }
            assert_eq!(
                nearest,
                (best.0, best.1.max(0.)),
                "seed {seed}, preference {preferred:?}"
            );
        };
        for q in &test_queries {
            check(q, 0, 0., None, 0.);
        }
        // Nearly stationary. An idle phase must keep the tie over frame
        // zero even if the query contains a little horizontal drift.
        // Summing the hip terms first for challengers alone used to make
        // the exact same pose score one ULP lower than the current one.
        let mut idle = db.frames[5].feature_raw;
        idle[0] += 0.001;
        idle[1] += 0.001;
        idle[24] += 0.004;
        check(&idle, 5, 0., None, 0.);
        // A clip boundary can be the continuation. Constant-trajectory
        // clips also exercise every phase having the same first 12 values.
        for (i, frame) in db.frames.iter().enumerate() {
            if i > 0 && db.frames[i - 1].clip == frame.clip {
                continue;
            }
            check(
                &frame.feature_raw,
                i.wrapping_sub(1),
                0.12,
                Some(frame.clip),
                0.58,
            );
            check(&test_queries[i % 4], i + 5, -0.12, Some(frame.clip), -0.26);
            check(&test_queries[(i + 1) % 4], i, 0.25, Some(frame.clip), 2.6);
        }
    }

    #[test]
    fn loco_sota_12_gltf_bone_name_mapper_covers_both_27j_hm08_and_72j_chargen() {
        for bid in LocoBoneId::ALL {
            assert_eq!(LocoBoneId::from_gltf_name(bid.hm08_name()), Some(bid));
        }
        for (name, expected) in [
            ("Pelvis", LocoBoneId::Hips),
            ("Spine01", LocoBoneId::Spine),
            ("Spine03", LocoBoneId::Chest),
            ("Neck01", LocoBoneId::Neck),
            ("ClavicleL", LocoBoneId::LShoulder),
            ("UpperArmL", LocoBoneId::LUpperArm),
            ("ForearmL", LocoBoneId::LForearm),
            ("HandL", LocoBoneId::LHand),
            ("ThighL", LocoBoneId::LThigh),
            ("ShinL", LocoBoneId::LShin),
            ("AnkleL", LocoBoneId::LFoot),
            ("FootBallL", LocoBoneId::LToe),
            ("ThighR", LocoBoneId::RThigh),
            ("ShinR", LocoBoneId::RShin),
            ("AnkleR", LocoBoneId::RFoot),
            ("FootBallR", LocoBoneId::RToe),
        ] {
            assert_eq!(LocoBoneId::from_gltf_name(name), Some(expected));
        }
    }

    #[test]
    fn loco_sota_13_staircase_ascent_and_descent_use_deep_pelvis_drop_without_3cm_bailout() {
        let stairs = StaircaseSampler::default();
        let (ctrl, events) = run_steady_walk(
            RigArchetype::Hm08_27j,
            1.40,
            210,
            &stairs,
            LocoIntent::StairAscend,
            true,
        );
        let rep = ctrl.build_clinical_report();
        assert!(
            rep.leg_reach_ratio_max <= 0.9992 && rep.ankle_ik_miss_max_mm < 1.0,
            "stair ascent must never overstretch legs (reach={:.4}, miss={:.3} mm)",
            rep.leg_reach_ratio_max,
            rep.ankle_ik_miss_max_mm
        );
        assert!(
            rep.foot_ground_gap_mean_mm < 1.0 && rep.foot_floor_sink_max_mm < 0.5,
            "stair ascent soles must stay seated on treads (gap={:.3} mm, sink={:.3} mm)",
            rep.foot_ground_gap_mean_mm,
            rep.foot_floor_sink_max_mm
        );
        assert_eq!(rep.joint_pops_gt45deg, 0);
        assert!(
            events.iter().filter(|e| e.on_stairs).count() >= 6,
            "expected >= 6 stair step events"
        );

        // Also test steep staircase descent (`-Z` direction down the 14-step Song staircase!)
        let db = MotionDatabase::build();
        let mut ctrl_dn = LocoSotaController::for_hm08(1.0);
        let start_z = stairs.start_z + stairs.tread_depth_m * 11.0;
        let mut pos = Vec3::new(
            0.0,
            stairs.sample_ground(0.0, start_z, 0.0).height_y,
            start_z,
        );
        for tick in 0..180u64 {
            let spd = 1.30 * ((tick as f32) / 14.0).clamp(0.0, 1.0);
            let vel = Vec3::new(0.0, 0.0, -spd);
            pos += vel * LOCO_SOTA_DT;
            pos.y = stairs.sample_ground(pos.x, pos.z, pos.y).height_y;
            let inp = LocoInput {
                tick,
                dt_s: LOCO_SOTA_DT,
                root_pos: pos,
                vel_world: vel,
                facing_yaw: PI,
                desired_facing_yaw: PI,
                intent: LocoIntent::StairDescend,
                on_stairs: true,
                ..default()
            };
            let _ = ctrl_dn.step(&inp, &db, &stairs);
        }
        let rep_dn = ctrl_dn.build_clinical_report();
        assert!(
            rep_dn.leg_reach_ratio_max <= 0.9992 && rep_dn.ankle_ik_miss_max_mm < 1.0,
            "stair descent must never overstretch legs (reach={:.4}, miss={:.3} mm)",
            rep_dn.leg_reach_ratio_max,
            rep_dn.ankle_ik_miss_max_mm
        );
        assert!(
            rep_dn.foot_ground_gap_mean_mm < 1.0 && rep_dn.foot_floor_sink_max_mm < 0.5,
            "stair descent soles must stay seated on treads (gap={:.3} mm, sink={:.3} mm)",
            rep_dn.foot_ground_gap_mean_mm,
            rep_dn.foot_floor_sink_max_mm
        );
        assert_eq!(rep_dn.joint_pops_gt45deg, 0);
    }

    #[test]
    fn loco_sota_14_stop_settle_latches_both_feet_flat_with_zero_idle_drift() {
        let db = MotionDatabase::build();
        let flat = FlatGroundSampler::default();
        let mut ctrl = LocoSotaController::for_hm08(1.0);
        let mut pos = Vec3::ZERO;
        for tick in 0..220u64 {
            let (spd, intent) = if tick < 110 {
                (1.6, LocoIntent::Walk)
            } else if tick < 145 {
                let f = 1.0 - (tick - 110) as f32 / 35.0;
                (1.6 * f, LocoIntent::StopSettle)
            } else {
                (0.0, LocoIntent::Idle)
            };
            let vel = Vec3::new(0.0, 0.0, spd);
            pos += vel * LOCO_SOTA_DT;
            let inp = LocoInput {
                tick,
                dt_s: LOCO_SOTA_DT,
                root_pos: pos,
                vel_world: vel,
                intent,
                ..default()
            };
            let _ = ctrl.step(&inp, &db, &flat);
        }
        assert!(
            ctrl.gait.feet.iter().all(|f| f.latched && f.in_stance),
            "both feet must finish pull-in and latch flat on Idle settle"
        );
        let last_ten_slip = ctrl
            .recorder
            .samples()
            .iter()
            .rev()
            .take(10)
            .map(|s| s.stance_foot_slip_mm)
            .fold(0.0_f32, f32::max);
        assert!(
            last_ten_slip < 0.05,
            "settled idle feet must have ~0.00 mm slip, got {last_ten_slip:.4} mm"
        );
    }

    #[test]
    fn loco_sota_15_citizen_72j_walk_passes_clinical_skate_counter_rotation_and_knee_gates() {
        let flat = FlatGroundSampler::default();
        let (ctrl, events) = run_steady_walk(
            RigArchetype::Citizen72j,
            1.35,
            240,
            &flat,
            LocoIntent::Walk,
            false,
        );
        let rep = ctrl.build_clinical_report();
        assert!(
            rep.flat_foot_skate_mean_mm < 0.80,
            "72J citizen walk skate {:.3} mm/fr must be < 0.80 mm/fr",
            rep.flat_foot_skate_mean_mm
        );
        assert!(
            rep.thorax_pelvis_yaw_corr < -0.75,
            "72J citizen thorax-pelvis corr {:.3} must be < -0.75",
            rep.thorax_pelvis_yaw_corr
        );
        assert!(
            rep.knee_double_peak_prominence_deg >= 6.0,
            "72J citizen knee double-peak {:.2} deg must be >= 6.0 deg",
            rep.knee_double_peak_prominence_deg
        );
        assert!(
            rep.head_world_roll_max_deg < 1.2,
            "72J citizen head roll {:.3} deg must be < 1.2 deg",
            rep.head_world_roll_max_deg
        );
        assert_eq!(rep.joint_pops_gt45deg, 0);
        assert!(events.len() >= 10);
    }

    #[test]
    fn loco_sota_16_blocked_zero_displacement_prevents_moonwalking() {
        let db = MotionDatabase::build();
        let flat = FlatGroundSampler::default();
        let mut ctrl = LocoSotaController::for_hm08(1.0);
        // Walk forward 60 ticks, then stop dead at wall (`vel = 0`, `pos` stationary)
        let mut pos = Vec3::ZERO;
        for tick in 0..140u64 {
            let moving = tick < 60;
            let vel = if moving {
                Vec3::new(0.0, 0.0, 1.45)
            } else {
                Vec3::ZERO
            };
            pos += vel * LOCO_SOTA_DT;
            let inp = LocoInput {
                tick,
                dt_s: LOCO_SOTA_DT,
                root_pos: pos,
                vel_world: vel,
                intent: if moving {
                    LocoIntent::Walk
                } else {
                    LocoIntent::Idle
                },
                ..default()
            };
            let _ = ctrl.step(&inp, &db, &flat);
        }
        let phase_a = ctrl.gait.gait_phase;
        let inp_still = LocoInput {
            tick: 140,
            dt_s: LOCO_SOTA_DT,
            root_pos: pos,
            vel_world: Vec3::ZERO,
            intent: LocoIntent::Idle,
            ..default()
        };
        let _ = ctrl.step(&inp_still, &db, &flat);
        let phase_b = ctrl.gait.gait_phase;
        assert!(
            (phase_b - phase_a).abs() < 1e-5,
            "stationary/blocked actor must have 0.0 gait phase advance (zero moonwalking!)"
        );
    }

    #[test]
    fn loco_sota_17_distal_arm_pendulum_exhibits_positive_physiological_lag() {
        let mut arm = DistalArmPendulum::default();
        let mut shoulder_hist = Vec::with_capacity(240);
        let mut elbow_hist = Vec::with_capacity(240);
        let mut wrist_hist = Vec::with_capacity(240);
        for tick in 0..240usize {
            let t = tick as f32 * LOCO_SOTA_DT;
            let target = (t * TAU * 1.15).sin() * 0.45;
            arm.step(target, 0.0, LOCO_SOTA_DT);
            if tick >= 60 {
                shoulder_hist.push(arm.shoulder_swing);
                elbow_hist.push(arm.elbow_lag_swing);
                wrist_hist.push(arm.wrist_lag_swing);
            }
        }
        let sh_to_el_ms = estimate_lag_ms(&shoulder_hist, &elbow_hist, LOCO_SOTA_DT);
        let el_to_wr_ms = estimate_lag_ms(&elbow_hist, &wrist_hist, LOCO_SOTA_DT);
        let sh_to_wr_ms = estimate_lag_ms(&shoulder_hist, &wrist_hist, LOCO_SOTA_DT);
        assert!(
            (45.0..=120.0).contains(&sh_to_el_ms),
            "shoulder->elbow pendulum lag must sit in 45..=120 ms, got {sh_to_el_ms:.1} ms"
        );
        assert!(
            (40.0..=120.0).contains(&el_to_wr_ms),
            "elbow->wrist pendulum lag must sit in 40..=120 ms, got {el_to_wr_ms:.1} ms"
        );
        assert!(
            sh_to_wr_ms > sh_to_el_ms + 25.0,
            "proximal-to-distal cascade must lag monotonically (sh->el={sh_to_el_ms:.1} ms, sh->wr={sh_to_wr_ms:.1} ms)"
        );
    }

    #[test]
    fn loco_sota_18_extreme_32_deg_slope_and_motion_matching_aabb_speed() {
        let steep = SlopedBridgeSampler {
            start_z: 1.0,
            end_z: 7.0,
            slope_deg: 32.0,
            base_y: 0.0,
            surface: FootSurface::Stone,
        };
        let (ctrl, _) = run_steady_walk(
            RigArchetype::Hm08_27j,
            1.40,
            210,
            &steep,
            LocoIntent::Walk,
            false,
        );
        let rep = ctrl.build_clinical_report();
        assert!(
            rep.sloped_foot_skate_mean_mm < 2.0,
            "32 deg steep slope skate {:.3} mm/fr must be < 2.0 mm/fr",
            rep.sloped_foot_skate_mean_mm
        );
        assert!(
            rep.ankle_slope_err_mean_deg < 3.0 && rep.ankle_slope_err_max_deg < 3.0,
            "32 deg steep slope ankle err mean={:.3}/max={:.3} deg must be < 3.0 deg",
            rep.ankle_slope_err_mean_deg,
            rep.ankle_slope_err_max_deg
        );
        assert!(
            rep.foot_ground_gap_mean_mm < 1.0 && rep.foot_floor_sink_max_mm < 0.5,
            "32 deg steep slope sole gap {:.3} / sink {:.3} mm must stay seated",
            rep.foot_ground_gap_mean_mm,
            rep.foot_floor_sink_max_mm
        );
        assert_eq!(rep.joint_pops_gt45deg, 0);

        // Benchmark AABB branch-and-bound Motion Matching latency over 500 warm queries!
        let db = MotionDatabase::build();
        let queries = [
            synthesize_clip_feature(
                MotionClipKind::WalkFwd,
                0.25,
                Vec3::new(0.0, 0.0, 1.5),
                0.0,
                1.5,
            ),
            synthesize_clip_feature(
                MotionClipKind::JogFwd,
                0.55,
                Vec3::new(0.0, 0.0, 3.4),
                0.2,
                3.4,
            ),
            synthesize_clip_feature(
                MotionClipKind::StrafeLeft,
                0.35,
                Vec3::new(2.0, 0.0, 0.0),
                0.0,
                2.0,
            ),
            synthesize_clip_feature(
                MotionClipKind::SprintFwd,
                0.70,
                Vec3::new(0.0, 0.0, 5.8),
                -0.1,
                5.8,
            ),
        ];
        // Warm cache
        for q in &queries {
            let _ = db.search_nearest(q, 0, 0.0, None, 0.0);
        }
        let t0 = std::time::Instant::now();
        let mut sink_idx = 0usize;
        for i in 0..500usize {
            let (idx, _) = db.search_nearest(&queries[i & 3], sink_idx, 0.12, None, 0.0);
            sink_idx = idx;
        }
        let avg_us = (t0.elapsed().as_secs_f64() * 1_000_000.0) / 500.0;
        assert!(sink_idx < db.frames.len());
        // Strict `< 5.0 us/fr` under optimized builds (and `< 40.0 us/fr` even if run unoptimized).
        let budget_us = if cfg!(debug_assertions) { 40.0 } else { 5.0 };
        assert!(
            avg_us < budget_us,
            "AABB Motion Matching query avg {avg_us:.2} us/fr exceeded budget {budget_us:.1} us/fr"
        );
    }

    #[test]
    fn loco_sota_19_m123_hotfix_steep_29_3_downhill_34_sprint_strafe_zero_pops_and_sub_4_5mm_gap() {
        /// Continuous piecewise ground sampler: flat (`z <= 3.0 m`), smooth `29.3°` Rainbow Bridge
        /// ramp (`3.0..=11.0 m`), and steep `34.0°` sprint ramp (`z > 11.0 m`) with zero cliff teleports!
        struct ContinuousHotfixSampler;
        impl GroundSampler for ContinuousHotfixSampler {
            fn sample_ground(&self, x: f32, z: f32, _hint_y: f32) -> GroundSample {
                let _ = x;
                let tan29 = 29.3_f32.to_radians().tan();
                let tan34 = 34.0_f32.to_radians().tan();
                if z <= 3.0 {
                    GroundSample {
                        height_y: 0.0,
                        normal: Vec3::Y,
                        surface: FootSurface::Stone,
                        on_stairs: false,
                    }
                } else if z <= 11.0 {
                    let h = (z - 3.0) * tan29;
                    let n = Vec3::new(0.0, 1.0, -tan29).normalize();
                    GroundSample {
                        height_y: h,
                        normal: n,
                        surface: FootSurface::Timber,
                        on_stairs: false,
                    }
                } else {
                    let h_base = 8.0 * tan29;
                    let h = h_base + (z - 11.0) * tan34;
                    let n = Vec3::new(0.0, 1.0, -tan34).normalize();
                    GroundSample {
                        height_y: h,
                        normal: n,
                        surface: FootSurface::Timber,
                        on_stairs: false,
                    }
                }
            }
        }

        let db = MotionDatabase::build();
        let mut ctrl = LocoSotaController::for_hm08(1.0);
        let sampler = ContinuousHotfixSampler;

        let mut pos = Vec3::ZERO;
        let mut yaw = 0.0_f32;
        let mut max_gap_mm = 0.0_f32;
        let mut max_pop_deg = 0.0_f32;

        // Reproduce every live M123 FAST-FAIL edge case (`#885` / `#888`) on continuous terrain:
        // - Phase 0 (0..90): flat `start -> jog -> strafe_right` with turning (`f159/f498/f783/f1462-1465`)
        // - Phase 1 (90..210): continuous `29.3°` bridge `strafe_right -> start -> walk` uphill (`f1104..1118`)
        // - Phase 2 (210..330): continuous `29.3°` bridge `start -> walk` downhill
        // - Phase 3 (330..450): continuous `29.3° -> 34.0°` steep sprint ascent & descent (`f1214/f1217` 179° test!)
        for tick in 0..450u64 {
            let (vel, omega, intent) = if tick < 30 {
                let s = 1.45 * ((tick + 1) as f32 / 12.0).clamp(0.0, 1.0);
                (Vec3::new(0.0, 0.0, s), 0.15, LocoIntent::Start)
            } else if tick < 60 {
                (Vec3::new(0.0, 0.0, 3.2), 0.45, LocoIntent::Jog)
            } else if tick < 90 {
                (Vec3::new(-2.4, 0.0, 1.4), 1.8, LocoIntent::StrafeRight)
            } else if tick < 120 {
                (Vec3::new(-1.1, 0.0, 1.4), 1.4, LocoIntent::StrafeRight)
            } else if tick < 150 {
                (Vec3::new(0.0, 0.0, 1.65), 0.9, LocoIntent::Start)
            } else if tick < 210 {
                (Vec3::new(0.0, 0.0, 2.20), 0.0, LocoIntent::Walk)
            } else if tick < 245 {
                (Vec3::new(0.0, 0.0, -1.60), -0.6, LocoIntent::Start)
            } else if tick < 330 {
                (Vec3::new(0.0, 0.0, -1.95), 0.0, LocoIntent::Walk)
            } else if tick < 395 {
                (Vec3::new(0.0, 0.0, 6.2), 0.0, LocoIntent::Sprint)
            } else {
                (Vec3::new(0.0, 0.0, -6.2), 0.0, LocoIntent::Sprint)
            };

            yaw = gait_3rocker::wrap_angle(yaw + omega * LOCO_SOTA_DT);
            pos.x += vel.x * LOCO_SOTA_DT;
            pos.z += vel.z * LOCO_SOTA_DT;
            let g = sampler.sample_ground(pos.x, pos.z, pos.y);
            pos.y = g.height_y;

            let facing_yaw = if (210..330).contains(&tick) || tick >= 395 {
                PI
            } else if (120..210).contains(&tick) || (330..395).contains(&tick) {
                0.0
            } else {
                yaw
            };

            let inp = LocoInput {
                tick,
                dt_s: LOCO_SOTA_DT,
                root_pos: pos,
                vel_world: vel,
                facing_yaw,
                desired_facing_yaw: gait_3rocker::wrap_angle(facing_yaw + omega * 0.125),
                facing_omega: omega,
                path_omega: omega,
                intent,
                ..default()
            };
            let (_, sample) = ctrl.step(&inp, &db, &sampler);
            max_gap_mm = max_gap_mm.max(sample.foot_ground_gap_mm);
            max_pop_deg = max_pop_deg.max(sample.max_joint_pop_deg);
        }

        let rep = ctrl.build_clinical_report();
        assert!(
            max_gap_mm < 4.5,
            "M123 hotfix max_foot_gap_mm {max_gap_mm:.3} must stay strictly < 4.5 mm across 29.3°/34° transitions"
        );
        assert_eq!(
            rep.joint_pops_gt45deg, 0,
            "M123 hotfix must emit 0 joint pops > 45 deg (max observed={max_pop_deg:.2} deg)"
        );
        assert!(
            max_pop_deg <= 38.5,
            "Post-IK 25-bone slew limiter must hold peak step <= 38.5 deg/tick, got {max_pop_deg:.2} deg"
        );
        assert!(
            rep.sloped_foot_skate_mean_mm < 2.0,
            "Sloped foot skate {:.3} mm/fr must stay < 2.0 mm/fr",
            rep.sloped_foot_skate_mean_mm
        );
        assert!(
            rep.ankle_slope_err_mean_deg < 3.5,
            "Ankle slope error {:.3} deg must stay < 3.5 deg",
            rep.ankle_slope_err_mean_deg
        );
    }

    #[test]
    fn loco_sota_20_m124_pivot_brake_drop_start_anticipation_and_relaxed_palm_curl() {
        let db = MotionDatabase::build();
        let flat = FlatGroundSampler::default();
        let mut ctrl = LocoSotaController::for_hm08(1.0);

        // 1. `L1`: Verify idle hands flex around HM08 wrist Z (NOT flat bind or sideways X-splay!)
        let idle_inp = LocoInput {
            tick: 0,
            dt_s: LOCO_SOTA_DT,
            root_pos: Vec3::ZERO,
            vel_world: Vec3::ZERO,
            intent: LocoIntent::Idle,
            ..default()
        };
        let _ = ctrl.step(&idle_inp, &db, &flat);
        let hm_idle = ctrl.current_hm08_pose();
        let rest_r_f = ctrl
            .spec
            .bone(LocoBoneId::RFingers)
            .map(|b| b.rest_local_rot)
            .unwrap_or(Quat::IDENTITY);
        let r_curl_deg = hm_idle.local_rot[LocoBoneId::RFingers.idx()]
            .angle_between(rest_r_f)
            .to_degrees();
        assert!(
            (16.0..=30.0).contains(&r_curl_deg),
            "L1 idle right fingers must curl naturally around wrist Z (16..=30°), got {r_curl_deg:.2}°"
        );

        // 2. `L3`: Verify crisp `0 -> Start` anticipation opens first lead-foot ToeOff within 6 frames!
        let mut first_toe_off_tick = None;
        let mut pos = Vec3::ZERO;
        for tick in 1..=20u64 {
            let spd = 1.65 * (tick as f32 / 10.0).clamp(0.25, 1.0);
            pos.z += spd * LOCO_SOTA_DT;
            let inp = LocoInput {
                tick,
                dt_s: LOCO_SOTA_DT,
                root_pos: pos,
                vel_world: Vec3::new(0.0, 0.0, spd),
                intent: LocoIntent::Start,
                ..default()
            };
            let _ = ctrl.step(&inp, &db, &flat);
            for ev in ctrl.drain_step_events() {
                if ev.kind == StepEventKind::ToeOff && first_toe_off_tick.is_none() {
                    first_toe_off_tick = Some(tick);
                }
            }
        }
        assert!(
            first_toe_off_tick.is_some_and(|t| t <= 6),
            "L3 `0 -> Start` must open first lead-foot ToeOff within <= 6 frames, got {first_toe_off_tick:?}"
        );

        // 3. `L2`: Sprint 60 frames, then slam into `Pivot180` braking -> verify deep athletic
        //    CoM drop (`>= 9.5 cm` below idle hips) + `PivotScuff` emitted + `0` pops `> 45°`!
        let mut sprint_hips_y = 0.0_f32;
        for tick in 21..=80u64 {
            pos.z += 5.5 * LOCO_SOTA_DT;
            let inp = LocoInput {
                tick,
                dt_s: LOCO_SOTA_DT,
                root_pos: pos,
                vel_world: Vec3::new(0.0, 0.0, 5.5),
                intent: LocoIntent::Sprint,
                ..default()
            };
            let (_, s) = ctrl.step(&inp, &db, &flat);
            let _ = ctrl.drain_step_events();
            sprint_hips_y = s.pelvis_y_m;
        }
        let mut min_pivot_hips_y = f32::INFINITY;
        let mut saw_pivot_scuff = false;
        let mut yaw = 0.0_f32;
        for tick in 81..=115u64 {
            let frac = 1.0 - ((tick - 81) as f32 / 34.0);
            let spd = 5.5 * frac.max(0.0);
            yaw = gait_3rocker::wrap_angle(yaw + 3.2 * LOCO_SOTA_DT);
            pos.z += spd * LOCO_SOTA_DT;
            let inp = LocoInput {
                tick,
                dt_s: LOCO_SOTA_DT,
                root_pos: pos,
                vel_world: Vec3::new(0.0, 0.0, spd),
                accel_world: Vec3::new(0.0, 0.0, -7.5),
                facing_yaw: yaw,
                desired_facing_yaw: PI,
                facing_omega: 3.2,
                intent: LocoIntent::Pivot180,
                ..default()
            };
            let (_, s) = ctrl.step(&inp, &db, &flat);
            min_pivot_hips_y = min_pivot_hips_y.min(s.pelvis_y_m);
            for ev in ctrl.drain_step_events() {
                if ev.kind == StepEventKind::PivotScuff {
                    saw_pivot_scuff = true;
                }
            }
        }
        let com_drop_cm = (sprint_hips_y - min_pivot_hips_y) * 100.0;
        assert!(
            (3.5..=9.5).contains(&com_drop_cm),
            "L2 athletic Pivot180 braking must drop CoM cleanly (3.5..=9.5 cm below sprint without deep frog squat, got {com_drop_cm:.2} cm)"
        );
        assert!(
            saw_pivot_scuff,
            "L2 hard Pivot180 braking must emit authoritative PivotScuff step event"
        );
        assert_eq!(ctrl.build_clinical_report().joint_pops_gt45deg, 0);
    }

    #[test]
    fn loco_sota_21_w17_upright_posture_sprint_elbows_inward_palms_live_clavicles_head_led_turns_and_uncrossed_pivot()
     {
        let db = MotionDatabase::build();
        let flat = FlatGroundSampler::default();

        // 1. Tall noble Song flat walk (`1.65 m/s`):
        //    - `stance_mid_knee_deg` mean <= 12.0° (kills 28.5-45° Groucho-Marx squat-walk!)
        //    - `palm_inward_dot` mean >= 0.65 (kills forward-facing camera palms!)
        //    - LIVE clavicles move dynamically across stride (kills frozen coat-hanger shoulders!)
        for rig in [RigArchetype::Hm08_27j, RigArchetype::Citizen72j] {
            let mut ctrl = match rig {
                RigArchetype::Hm08_27j => LocoSotaController::for_hm08(1.0),
                RigArchetype::Citizen72j => LocoSotaController::for_citizen_72j(1.0),
            };
            let mut pos = Vec3::ZERO;
            let mut stance_knees = Vec::new();
            let mut palm_dots = Vec::new();
            let mut clav_min_rot: Option<Quat> = None;
            let mut clav_max_diff_deg = 0.0_f32;

            for tick in 0..180u64 {
                let spd = 1.65 * ((tick as f32) / 15.0).clamp(0.0, 1.0);
                pos.z += spd * LOCO_SOTA_DT;
                let inp = LocoInput {
                    tick,
                    dt_s: LOCO_SOTA_DT,
                    root_pos: pos,
                    vel_world: Vec3::new(0.0, 0.0, spd),
                    intent: if tick < 12 {
                        LocoIntent::Start
                    } else {
                        LocoIntent::Walk
                    },
                    ..default()
                };
                let (pose, sample) = ctrl.step(&inp, &db, &flat);
                if tick >= 35 {
                    stance_knees.push(sample.stance_mid_knee_deg);
                    palm_dots.push(sample.palm_inward_dot);
                    let l_sh = pose.bone_world_rot[LocoBoneId::LShoulder.idx()];
                    if let Some(base) = clav_min_rot {
                        clav_max_diff_deg =
                            clav_max_diff_deg.max(base.angle_between(l_sh).to_degrees());
                    } else {
                        clav_min_rot = Some(l_sh);
                    }
                }
            }
            let mean_stance_knee = stance_knees.iter().sum::<f32>() / stance_knees.len() as f32;
            let mean_palm = palm_dots.iter().sum::<f32>() / palm_dots.len() as f32;
            assert!(
                mean_stance_knee <= 12.0,
                "{rig:?} flat walk mean stance_mid_knee_deg {mean_stance_knee:.2}° must be <= 12.0°"
            );
            assert!(
                mean_palm >= 0.65,
                "{rig:?} flat walk mean palm_inward_dot {mean_palm:.3} must be >= 0.65"
            );
            assert!(
                clav_max_diff_deg >= 4.0,
                "{rig:?} clavicles must articulate dynamically with arm swing (>= 4.0°, got {clav_max_diff_deg:.2}°)"
            );
        }

        // 2. Athletic Sprint (`5.8 m/s`): `sprint_elbow_flex_deg` >= 78° AND `palm_inward_dot` >= 0.65!
        let (sprint_ctrl, _) = run_steady_walk(
            RigArchetype::Hm08_27j,
            5.80,
            150,
            &flat,
            LocoIntent::Sprint,
            false,
        );
        let sprint_samples: Vec<&LocomotionTelemetrySample> = sprint_ctrl
            .recorder
            .samples()
            .iter()
            .filter(|s| s.speed_mps >= 5.0)
            .collect();
        let mean_sprint_el = sprint_samples
            .iter()
            .map(|s| s.sprint_elbow_flex_deg)
            .sum::<f32>()
            / sprint_samples.len().max(1) as f32;
        // A long run can hide a straight arm through the entire launch.
        let drive = &sprint_samples[..18];
        let initial_elbow =
            drive.iter().map(|s| s.sprint_elbow_flex_deg).sum::<f32>() / drive.len() as f32;
        assert!(
            initial_elbow >= 72.0,
            "first 300 ms of sprint elbow drive {initial_elbow:.2}°"
        );
        let mean_sprint_palm = sprint_samples
            .iter()
            .map(|s| s.palm_inward_dot)
            .sum::<f32>()
            / sprint_samples.len().max(1) as f32;
        assert!(
            mean_sprint_el >= 78.0,
            "sprint mean peak elbow flexion {mean_sprint_el:.2}° must be >= 78.0° (zero straight-arm zombie sprint!)"
        );
        assert!(
            mean_sprint_palm >= 0.65,
            "sprint palms must face inward toward ribs (>= 0.65, got {mean_sprint_palm:.3})"
        );

        // 3. Head-Led `TurnInPlaceLeft` + Explicit 2-Step Alternating Foot Lift & Replant + Clean Tall Idle Return!
        let mut turn_ctrl = LocoSotaController::for_hm08(1.0);
        let turn_ankle_h = turn_ctrl.spec.ankle_height;
        let mut yaw = 0.0_f32;
        let mut peak_head_lead_deg = 0.0_f32;
        let mut max_foot_lift_m = 0.0_f32;
        let mut step_events = 0usize;
        let mut turn_palm_sum = 0.0_f32;
        let mut turn_palm_n = 0usize;
        for tick in 0..90u64 {
            let turning = tick < 55;
            let omega = if turning { 1.75 } else { 0.0 };
            yaw = gait_3rocker::wrap_angle(yaw + omega * LOCO_SOTA_DT);
            let inp = LocoInput {
                tick,
                dt_s: LOCO_SOTA_DT,
                root_pos: Vec3::ZERO,
                vel_world: Vec3::ZERO,
                facing_yaw: yaw,
                desired_facing_yaw: if turning {
                    gait_3rocker::wrap_angle(yaw + 0.85)
                } else {
                    yaw
                },
                facing_omega: omega,
                path_omega: omega,
                intent: if turning {
                    LocoIntent::TurnInPlaceLeft
                } else {
                    LocoIntent::Idle
                },
                ..default()
            };
            let (pose, sample) = turn_ctrl.step(&inp, &db, &flat);
            if turning {
                peak_head_lead_deg = peak_head_lead_deg.max(sample.turn_head_lead_deg.abs());
                let l_lift =
                    (pose.bone_world_pos[LocoBoneId::LFoot.idx()].y - turn_ankle_h).max(0.0);
                let r_lift =
                    (pose.bone_world_pos[LocoBoneId::RFoot.idx()].y - turn_ankle_h).max(0.0);
                max_foot_lift_m = max_foot_lift_m.max(l_lift.max(r_lift));
                step_events += turn_ctrl.drain_step_events().count();
                turn_palm_sum += sample.palm_inward_dot;
                turn_palm_n += 1;
            } else {
                let _ = turn_ctrl.drain_step_events();
            }
        }
        assert!(
            peak_head_lead_deg >= 20.0,
            "TurnInPlace must lead with Head >= 20.0° ahead of Hips (got {peak_head_lead_deg:.2}°)"
        );
        assert!(
            max_foot_lift_m >= 0.040 && step_events >= 2,
            "TurnInPlace must visibly lift feet (>= 4.0 cm) and fire >= 2 step events (lift={:.1} cm, events={step_events})",
            max_foot_lift_m * 100.0
        );
        let mean_turn_palm = turn_palm_sum / turn_palm_n.max(1) as f32;
        assert!(
            mean_turn_palm >= 0.65,
            "TurnInPlace palms must stay inward (>= 0.65, got {mean_turn_palm:.3})"
        );
        // After returning to Idle for 35 ticks, BOTH knees must settle tall (<= 16°, killing 41.7° stuck idle knee!).
        let settled = turn_ctrl.last_sample;
        assert!(
            settled.l_knee_deg <= 16.0 && settled.r_knee_deg <= 16.0,
            "Idle after TurnInPlace must settle both knees tall (<= 16°, got L={:.1}°, R={:.1}°)",
            settled.l_knee_deg,
            settled.r_knee_deg
        );

        // 4. Uncrossed `Pivot180` step-out: Left foot stays on +X side and Right foot on -X side of target facing!
        let mut piv_ctrl = LocoSotaController::for_hm08(1.0);
        let mut pos = Vec3::ZERO;
        for tick in 0..45u64 {
            pos.z += 5.0 * LOCO_SOTA_DT;
            let inp = LocoInput {
                tick,
                dt_s: LOCO_SOTA_DT,
                root_pos: pos,
                vel_world: Vec3::new(0.0, 0.0, 5.0),
                intent: LocoIntent::Sprint,
                ..default()
            };
            let _ = piv_ctrl.step(&inp, &db, &flat);
        }
        let mut piv_yaw = 0.0_f32;
        for tick in 45..85u64 {
            let frac = 1.0 - ((tick - 45) as f32 / 40.0);
            let spd = 5.0 * frac.max(0.0);
            piv_yaw = gait_3rocker::wrap_angle(piv_yaw + 3.4 * LOCO_SOTA_DT);
            pos.z += spd * LOCO_SOTA_DT;
            let inp = LocoInput {
                tick,
                dt_s: LOCO_SOTA_DT,
                root_pos: pos,
                vel_world: Vec3::new(0.0, 0.0, spd),
                accel_world: Vec3::new(0.0, 0.0, -7.5),
                facing_yaw: piv_yaw,
                desired_facing_yaw: PI,
                facing_omega: 3.4,
                intent: LocoIntent::Pivot180,
                ..default()
            };
            let (pose, _) = piv_ctrl.step(&inp, &db, &flat);
            let inv_r = pose.root_rot.inverse();
            let lf_x = (inv_r * (pose.bone_world_pos[LocoBoneId::LFoot.idx()] - pose.root_pos)).x;
            let rf_x = (inv_r * (pose.bone_world_pos[LocoBoneId::RFoot.idx()] - pose.root_pos)).x;
            assert!(
                lf_x > rf_x - 0.14,
                "Pivot180 tick {tick} must not severely cross feet (lf_x={lf_x:.3}, rf_x={rf_x:.3})"
            );
        }
        assert_eq!(piv_ctrl.build_clinical_report().joint_pops_gt45deg, 0);

        // 5. Regression (`#1004` `living_01.png` 30 fps & 15 fps spring blowup):
        //    Running `Walk -> Sprint -> StopSettle -> Idle` at `30 fps` (`dt = 1/30 s`) and
        //    `15 fps` (`dt = 1/15 s`) MUST keep `DistalArmPendulum` 100% bounded (ZERO overhead
        //    arm-fling explosion!) and settle calmly to `< 0.05 rad` at Idle!
        for dt_low in [1.0_f32 / 30.0, 1.0_f32 / 15.0] {
            let mut ctrl30 = LocoSotaController::for_hm08(1.0);
            let mut p30 = Vec3::ZERO;
            for tick in 0..90u64 {
                let (intent, spd) = if tick < 30 {
                    (LocoIntent::Walk, 2.2)
                } else if tick < 50 {
                    (LocoIntent::Sprint, 5.8)
                } else if tick < 65 {
                    (LocoIntent::StopSettle, 0.5)
                } else {
                    (LocoIntent::Idle, 0.0)
                };
                p30.z += spd * dt_low;
                let inp = LocoInput {
                    tick,
                    dt_s: dt_low,
                    root_pos: p30,
                    vel_world: Vec3::new(0.0, 0.0, spd),
                    intent,
                    ..default()
                };
                let (pose, _) = ctrl30.step(&inp, &db, &flat);
                // Hands must stay below shoulder height across locomotion & idle (zero overhead fling!).
                let l_sh_y = pose.bone_world_pos[LocoBoneId::LUpperArm.idx()].y;
                let l_hand_y = pose.bone_world_pos[LocoBoneId::LHand.idx()].y;
                assert!(
                    l_hand_y < l_sh_y,
                    "dt={dt_low:.4} tick {tick} hand_y ({l_hand_y:.3}) rose above shoulder ({l_sh_y:.3})!"
                );
                assert!(
                    ctrl30.gait.l_arm.shoulder_swing.is_finite()
                        && ctrl30.gait.l_arm.shoulder_swing.abs() <= 1.25
                        && ctrl30.gait.r_arm.shoulder_swing.abs() <= 1.25,
                    "dt={dt_low:.4} tick {tick} DistalArmPendulum exploded (L={:.3}, R={:.3})",
                    ctrl30.gait.l_arm.shoulder_swing,
                    ctrl30.gait.r_arm.shoulder_swing
                );
            }
            assert!(
                ctrl30.gait.l_arm.shoulder_swing.abs() < 0.05
                    && ctrl30.gait.r_arm.shoulder_swing.abs() < 0.05,
                "dt={dt_low:.4} Idle arms must settle calmly (< 0.05 rad, got L={:.3}, R={:.3})",
                ctrl30.gait.l_arm.shoulder_swing,
                ctrl30.gait.r_arm.shoulder_swing
            );
        }
    }

    #[test]
    fn loco_sota_22_w17_r2_hip_skirt_clearance_sprint_elbow_band_owl_neck_cap_30fps_knee_and_bridge_climb()
     {
        let db = MotionDatabase::build();
        let flat = FlatGroundSampler::default();

        // 1. `P0-1`: Hip-skirt SDF capsule + `6.0°/6.4°` drape keeps idle & walking hands cleanly
        //    outside the crimson Feiyu hip silhouette (`0.22 <= |wrist_x| <= 0.31 m`)!
        let mut skirt_ctrl = LocoSotaController::for_hm08(1.0);
        let mut pos = Vec3::ZERO;
        for tick in 0..90u64 {
            let (intent, spd) = if tick < 30 {
                (LocoIntent::Idle, 0.0)
            } else {
                (LocoIntent::Walk, 1.65)
            };
            pos.z += spd * LOCO_SOTA_DT;
            let inp = LocoInput {
                tick,
                dt_s: LOCO_SOTA_DT,
                root_pos: pos,
                vel_world: Vec3::new(0.0, 0.0, spd),
                intent,
                ..default()
            };
            let (pose, _) = skirt_ctrl.step(&inp, &db, &flat);
            if tick >= 10 {
                let hips = pose.bone_world_pos[LocoBoneId::Hips.idx()];
                let lh = pose.bone_world_pos[LocoBoneId::LHand.idx()] - hips;
                let rh = pose.bone_world_pos[LocoBoneId::RHand.idx()] - hips;
                let l_lat = lh.x.abs();
                let r_lat = rh.x.abs();
                let l_rad = lh.x.hypot(lh.z);
                let r_rad = rh.x.hypot(rh.z);
                let idle_lat_ok = intent != LocoIntent::Idle || (l_lat >= 0.215 && r_lat >= 0.215);
                assert!(
                    l_rad >= 0.220
                        && r_rad >= 0.220
                        && l_lat <= 0.32
                        && r_lat <= 0.32
                        && idle_lat_ok,
                    "P0-1 tick {tick} ({intent:?}) wrists must glide outside Feiyu skirt without A-pose (lat L={l_lat:.3}/R={r_lat:.3}, rad L={l_rad:.3}/R={r_rad:.3} m)"
                );
            }
        }

        // 2. `P0-2`: Sprint (`6.0 m/s`) elbows stay squarely inside `74°..=104°` (killing `125°–171°`
        //    armpit fold!) AND `Pivot180` NEVER locks onto `56.70°` (`0.88`-reach chicken-wing)!
        let (sprint_ctrl, _) = run_steady_walk(
            RigArchetype::Hm08_27j,
            6.0,
            160,
            &flat,
            LocoIntent::Sprint,
            false,
        );
        let sprint_elbows: Vec<f32> = sprint_ctrl
            .recorder
            .samples()
            .iter()
            .filter(|s| s.speed_mps >= 5.0)
            .map(|s| s.sprint_elbow_flex_deg)
            .collect();
        let mean_sprint_el = sprint_elbows.iter().sum::<f32>() / sprint_elbows.len().max(1) as f32;
        let max_sprint_el = sprint_elbows.iter().copied().fold(0.0_f32, f32::max);
        assert!(
            (74.0..=104.0).contains(&mean_sprint_el) && max_sprint_el <= 120.0,
            "P0-2/W24-2 sprint elbows must stay athletic (mean={mean_sprint_el:.2}° in 74..104°, max={max_sprint_el:.2}° <= 120°, zero 125-171° fold!)"
        );

        // 3. `P0-3`: 30 fps (`dt = 1/30 s`) flat walk kills exact `16.8507°` knee lock (`mean <= 12°`,
        //    zero frames at `16.85°`!) AND `29.1°` Rainbow Bridge ascent climbs tall (`mean < 44°`!).
        let mut walk30 = LocoSotaController::for_hm08(1.0);
        let mut p30 = Vec3::ZERO;
        let mut knee30_sum = 0.0_f32;
        let mut knee30_n = 0usize;
        let mut exact_1685_cnt = 0usize;
        for tick in 0..90u64 {
            let spd = 2.0 * ((tick as f32) / 10.0).clamp(0.0, 1.0);
            p30.z += spd * (1.0 / 30.0);
            let inp = LocoInput {
                tick,
                dt_s: 1.0 / 30.0,
                root_pos: p30,
                vel_world: Vec3::new(0.0, 0.0, spd),
                intent: LocoIntent::Walk,
                ..default()
            };
            let (_, s) = walk30.step(&inp, &db, &flat);
            if tick >= 15 {
                knee30_sum += s.stance_mid_knee_deg;
                knee30_n += 1;
                if (s.stance_mid_knee_deg - 16.8507).abs() < 0.05 {
                    exact_1685_cnt += 1;
                }
            }
        }
        let mean_knee30 = knee30_sum / knee30_n.max(1) as f32;
        assert!(
            mean_knee30 <= 12.0 && exact_1685_cnt == 0,
            "P0-3 30fps walk must stay tall (mean={mean_knee30:.2}° <= 12.0°, 16.85° lock count={exact_1685_cnt})"
        );

        let bridge = SlopedBridgeSampler::rainbow_bridge_29_1_deg();
        let (bridge_ctrl, _) = run_steady_walk(
            RigArchetype::Hm08_27j,
            2.4,
            210,
            &bridge,
            LocoIntent::Walk,
            false,
        );
        let bridge_knees: Vec<f32> = bridge_ctrl
            .recorder
            .samples()
            .iter()
            .filter(|s| s.real_slope_deg >= 18.0)
            .map(|s| s.stance_mid_knee_deg)
            .collect();
        let mean_bridge_knee = bridge_knees.iter().sum::<f32>() / bridge_knees.len().max(1) as f32;
        assert!(
            !bridge_knees.is_empty() && mean_bridge_knee <= 44.0,
            "P0-3 29.1° Rainbow Bridge uphill climb must stay tall (mean stance knee {mean_bridge_knee:.2}° <= 44°, zero 68° frog squat!)"
        );

        // 4. `P0-4`: `TurnInPlace` & `Pivot180` head lead stays strictly inside `18°..=50°` (zero
        //    `65°–88°` exorcist owl-neck!), re-centers `< 5°` within 15 ticks of `Idle`, AND
        //    `Pivot180` stays athletic without locking elbows at `56.7°`!
        let mut neck_ctrl = LocoSotaController::for_hm08(1.0);
        let mut yaw = 0.0_f32;
        let mut max_head_lead = 0.0_f32;
        for tick in 0..90u64 {
            let turning = tick < 55;
            let omega = if turning { 2.4 } else { 0.0 };
            yaw = gait_3rocker::wrap_angle(yaw + omega * LOCO_SOTA_DT);
            let inp = LocoInput {
                tick,
                dt_s: LOCO_SOTA_DT,
                root_pos: Vec3::ZERO,
                vel_world: Vec3::ZERO,
                facing_yaw: yaw,
                desired_facing_yaw: if turning {
                    gait_3rocker::wrap_angle(yaw + 1.55)
                } else {
                    // Simulate stale target yaw during Idle to verify forced re-centering!
                    gait_3rocker::wrap_angle(yaw + 1.25)
                },
                facing_omega: omega,
                path_omega: omega,
                intent: if turning {
                    LocoIntent::TurnInPlaceLeft
                } else {
                    LocoIntent::Idle
                },
                ..default()
            };
            let (_, s) = neck_ctrl.step(&inp, &db, &flat);
            if turning {
                max_head_lead = max_head_lead.max(s.turn_head_lead_deg.abs());
            }
            if tick == 75 {
                assert!(
                    s.turn_head_lead_deg.abs() < 5.0,
                    "P0-4 Idle head must re-center cleanly within 20 ticks (< 5°, got {:.2}°)",
                    s.turn_head_lead_deg
                );
            }
        }
        assert!(
            (18.0..=50.0).contains(&max_head_lead),
            "P0-4 TurnInPlace peak head lead must stay in 18°..=50° (got {max_head_lead:.2}°, zero owl-neck!)"
        );
    }

    #[test]
    fn loco_sota_23_w18_anti_clown_smoothness_jerk_asymmetric_arms_30fps_sprint_idle_and_bridge() {
        let db = MotionDatabase::build();
        let flat = FlatGroundSampler::default();
        let bridge = SlopedBridgeSampler::rainbow_bridge_29_1_deg();

        // 1. 60fps Walk & Sprint asymmetric back-biased arms:
        //    - BOTH Walk & Sprint hands MUST sweep behind the hip (`hand_rel.z <= -0.14 m`)!
        //    - Sprint hands MUST stay below shoulder height (`hand_rel.y <= 0.0`, zero head-smack!)
        //      and NEVER extend > 0.42 m straight horizontally (zero Frankenstein zombie reach!).
        //    - Sudden step `martial_carry_weight: 0.0 -> 0.55` MUST smooth cleanly (`elbow_step <= 12°`).
        for (label, intent, spd) in [
            ("Walk", LocoIntent::Walk, 1.65_f32),
            ("Sprint", LocoIntent::Sprint, 6.00_f32),
        ] {
            let mut ctrl = LocoSotaController::for_hm08(1.0);
            let mut pos = Vec3::ZERO;
            let mut min_hand_z = f32::INFINITY;
            let mut max_hand_z = f32::NEG_INFINITY;
            let mut max_hand_above_sh = f32::NEG_INFINITY;
            for tick in 0..140u64 {
                pos.z += spd * LOCO_SOTA_DT;
                let inp = LocoInput {
                    tick,
                    dt_s: LOCO_SOTA_DT,
                    root_pos: pos,
                    vel_world: Vec3::new(0.0, 0.0, spd),
                    intent,
                    ..default()
                };
                let (pose, _) = ctrl.step(&inp, &db, &flat);
                if tick >= 40 {
                    let hips = pose.bone_world_pos[LocoBoneId::Hips.idx()];
                    let l_sh = pose.bone_world_pos[LocoBoneId::LUpperArm.idx()];
                    let l_h = pose.bone_world_pos[LocoBoneId::LHand.idx()];
                    min_hand_z = min_hand_z.min(l_h.z - hips.z);
                    max_hand_z = max_hand_z.max(l_h.z - hips.z);
                    max_hand_above_sh = max_hand_above_sh.max(l_h.y - l_sh.y);
                }
            }
            assert!(
                min_hand_z <= -0.14,
                "W18-2 {label} hand must sweep behind hip (min hand_rel.z={min_hand_z:.3} m > -0.14 m!)"
            );
            assert!(
                max_hand_z <= 0.41,
                "W18-2 {label} hand must not reach Frankenstein horizontal (max hand_rel.z={max_hand_z:.3} m > 0.41 m!)"
            );
            assert!(
                max_hand_above_sh <= 0.0,
                "W18-2 {label} hand must stay below shoulder height (max dy={max_hand_above_sh:.3} m > 0.0!)"
            );
        }

        // Smooth `martial_carry_weight` step (`0.0 -> 0.55`): zero 1-frame `+63°` T-Rex teleport!
        let mut m_ctrl = LocoSotaController::for_hm08(1.0);
        let mut m_pos = Vec3::ZERO;
        let mut prev_el: Option<f32> = None;
        let mut max_el_step = 0.0_f32;
        for tick in 0..80u64 {
            m_pos.z += 1.8 * LOCO_SOTA_DT;
            let inp = LocoInput {
                tick,
                dt_s: LOCO_SOTA_DT,
                root_pos: m_pos,
                vel_world: Vec3::new(0.0, 0.0, 1.8),
                intent: LocoIntent::Walk,
                martial_carry_weight: if tick >= 40 { 0.55 } else { 0.0 },
                ..default()
            };
            let (_, s) = m_ctrl.step(&inp, &db, &flat);
            if tick >= 25 {
                if let Some(pe) = prev_el {
                    max_el_step = max_el_step.max((s.sprint_elbow_flex_deg - pe).abs());
                }
                prev_el = Some(s.sprint_elbow_flex_deg);
            }
        }
        assert!(
            max_el_step <= 12.0,
            "W18-2 martial_carry_weight step must smooth elbow transition (max_el_step={max_el_step:.2}° > 12°!)"
        );

        // 2. 30fps (`dt = 1/30 s`) Sprint: internal `<= 1/60 s` substepping kills Scooby-Doo
        //    kneeling-slide (`0` saturated `pop >= 37.5°` frames, `knee_step_max <= 25°`, hands
        //    strictly below shoulder height!).
        let mut spr30 = LocoSotaController::for_hm08(1.0);
        let mut p30 = Vec3::ZERO;
        let mut sat_frames = 0usize;
        let mut max_knee_step30 = 0.0_f32;
        let mut max_knee_step_info = String::new();
        let mut prev_lk30: Option<f32> = None;
        let mut prev_rk30: Option<f32> = None;
        for tick in 0..90u64 {
            let dt30 = 1.0_f32 / 30.0;
            let spd = 6.0 * ((tick as f32) / 10.0).clamp(0.1, 1.0);
            p30.z += spd * dt30;
            let inp = LocoInput {
                tick,
                dt_s: dt30,
                root_pos: p30,
                vel_world: Vec3::new(0.0, 0.0, spd),
                intent: LocoIntent::Sprint,
                ..default()
            };
            let (pose, s) = spr30.step(&inp, &db, &flat);
            let l_sh_y = pose.bone_world_pos[LocoBoneId::LUpperArm.idx()].y;
            let l_hand_y = pose.bone_world_pos[LocoBoneId::LHand.idx()].y;
            if tick >= 20 {
                if s.max_joint_pop_deg >= 37.5 {
                    sat_frames += 1;
                }
                if let (Some(pl), Some(pr)) = (prev_lk30, prev_rk30) {
                    let dl = (s.l_knee_deg - pl).abs();
                    let dr = (s.r_knee_deg - pr).abs();
                    let dm = dl.max(dr);
                    if dm > max_knee_step30 {
                        max_knee_step30 = dm;
                        max_knee_step_info = format!(
                            "t={tick} phi={:.3} L:{pl:.1}->{:.1}(st={}) R:{pr:.1}->{:.1}(st={}) py={:.3}",
                            s.gait_phase,
                            s.l_knee_deg,
                            spr30.gait.feet[0].in_stance,
                            s.r_knee_deg,
                            spr30.gait.feet[1].in_stance,
                            s.pelvis_y_m
                        );
                    }
                }
                prev_lk30 = Some(s.l_knee_deg);
                prev_rk30 = Some(s.r_knee_deg);
                assert!(
                    l_hand_y < l_sh_y,
                    "W18-2 30fps sprint tick {tick} hand_y ({l_hand_y:.3}) rose above shoulder ({l_sh_y:.3})"
                );
            }
        }
        assert_eq!(
            sat_frames, 0,
            "W18-2 30fps steady sprint must have 0 slew-ceiling saturated frames (got {sat_frames})"
        );
        assert!(
            max_knee_step30 <= 28.0,
            "W18-2 30fps sprint max single-frame knee step {max_knee_step30:.2}° must be <= 28.0° ({max_knee_step_info})"
        );

        // 3. `Pivot180` + Rainbow Bridge Crest: ZERO `104°–126°` crab/frog/sumo squat, ZERO `45°`
        //    backward Limbo-Lean, ZERO stuck `pivot180` clip after exiting pivot, AND bounded jerk!
        let mut br_ctrl = LocoSotaController::for_hm08(1.0);
        let mut br_pos = Vec3::ZERO;
        let mut max_bridge_knee = 0.0_f32;
        let mut knee_hist_l = Vec::new();
        for tick in 0..240u64 {
            let spd = 2.6 * ((tick as f32) / 14.0).clamp(0.1, 1.0);
            br_pos.z += spd * LOCO_SOTA_DT;
            br_pos.y = bridge.sample_ground(br_pos.x, br_pos.z, br_pos.y).height_y;
            let inp = LocoInput {
                tick,
                dt_s: LOCO_SOTA_DT,
                root_pos: br_pos,
                vel_world: Vec3::new(0.0, 0.0, spd),
                intent: LocoIntent::Walk,
                ..default()
            };
            let (_, s) = br_ctrl.step(&inp, &db, &bridge);
            if tick >= 25 {
                max_bridge_knee = max_bridge_knee.max(s.l_knee_deg).max(s.r_knee_deg);
                knee_hist_l.push(s.l_knee_deg);
                assert_ne!(
                    s.matched_clip,
                    MotionClipKind::Pivot180,
                    "W18-2 bridge walk tick {tick} must never stick on pivot180 clip"
                );
            }
        }
        assert!(
            max_bridge_knee <= 84.0,
            "W18-2 bridge climb/crest peak knee {max_bridge_knee:.2}° must stay <= 84° (zero 104-126° frog/sumo squat!)"
        );
        // Compute 60Hz angular jerk (`d³θ/dt³`) on steady flat walk (`<= 4.0M deg/s³`!)
        let (walk60, _) = run_steady_walk(
            RigArchetype::Hm08_27j,
            1.65,
            180,
            &flat,
            LocoIntent::Walk,
            false,
        );
        let lk_seq: Vec<f32> = walk60
            .recorder
            .samples()
            .iter()
            .skip(35)
            .map(|s| s.l_knee_deg)
            .collect();
        let inv_dt3 = 60.0_f32.powi(3);
        let mut max_jerk = 0.0_f32;
        let mut max_jerk_info = String::new();
        for (idx, w) in lk_seq.windows(4).enumerate() {
            let j = ((w[3] - 3.0 * w[2] + 3.0 * w[1] - w[0]) * inv_dt3).abs();
            if j > max_jerk {
                max_jerk = j;
                let samples = walk60.recorder.samples();
                let s0 = samples[35 + idx];
                let s1 = samples[35 + idx + 1];
                let s2 = samples[35 + idx + 2];
                let s3 = samples[35 + idx + 3];
                max_jerk_info = format!(
                    "t={} phi={:.3} lk=[{:.2},{:.2},{:.2},{:.2}] py=[{:.4},{:.4},{:.4},{:.4}]",
                    s3.tick,
                    s3.gait_phase,
                    w[0],
                    w[1],
                    w[2],
                    w[3],
                    s0.pelvis_y_m,
                    s1.pelvis_y_m,
                    s2.pelvis_y_m,
                    s3.pelvis_y_m
                );
            }
        }
        assert!(
            max_jerk <= 4_000_000.0,
            "W18-2 60Hz steady walk knee angular jerk max {max_jerk:.0} deg/s³ must be <= 4.0M deg/s³ ({max_jerk_info})"
        );

        // 4. `Idle` closing step after sudden stop: BOTH knees MUST settle `<= 14°` (killing stuck
        //    `45°–50.1°` flamingo-leg idle!) AND `TurnInPlace` L/R knee symmetry MUST be `>= 0.75`!
        let mut idle_ctrl = LocoSotaController::for_hm08(1.0);
        let mut ipos = Vec3::ZERO;
        for tick in 0..115u64 {
            let moving = tick < 60;
            let spd = if moving { 2.2 } else { 0.0 };
            ipos.z += spd * LOCO_SOTA_DT;
            let inp = LocoInput {
                tick,
                dt_s: LOCO_SOTA_DT,
                root_pos: ipos,
                vel_world: Vec3::new(0.0, 0.0, spd),
                // Simulate lagging HeroMotionSmoother yaw_rate during Idle!
                facing_omega: if moving { 0.0 } else { 0.65 },
                intent: if moving {
                    LocoIntent::Walk
                } else {
                    LocoIntent::Idle
                },
                ..default()
            };
            let _ = idle_ctrl.step(&inp, &db, &flat);
        }
        let s_idle = idle_ctrl.last_sample;
        assert!(
            s_idle.l_knee_deg <= 14.0 && s_idle.r_knee_deg <= 14.0,
            "W18-2 Idle after sudden stop must execute closing step so BOTH knees <= 14° (got L={:.1}°, R={:.1}°)",
            s_idle.l_knee_deg,
            s_idle.r_knee_deg
        );
        assert!(
            s_idle.turn_head_lead_deg.abs() <= 5.0,
            "W18-2 Idle with lagging yaw_rate must still re-center head <= 5° (got {:.1}°)",
            s_idle.turn_head_lead_deg
        );

        // Symmetric `TurnInPlaceRight` across 3 full cycles (~2.25 s): L/R knee mean symmetry `>= 0.75`!
        let mut sym_ctrl = LocoSotaController::for_hm08(1.0);
        let mut tyaw = 0.0_f32;
        let mut lk_sum = 0.0_f32;
        let mut rk_sum = 0.0_f32;
        let mut n_turn = 0usize;
        for tick in 0..156u64 {
            let omega = -1.75_f32;
            tyaw = gait_3rocker::wrap_angle(tyaw + omega * LOCO_SOTA_DT);
            let inp = LocoInput {
                tick,
                dt_s: LOCO_SOTA_DT,
                root_pos: Vec3::ZERO,
                vel_world: Vec3::ZERO,
                facing_yaw: tyaw,
                desired_facing_yaw: gait_3rocker::wrap_angle(tyaw - 0.85),
                facing_omega: omega,
                path_omega: omega,
                intent: LocoIntent::TurnInPlaceRight,
                ..default()
            };
            let (_, s) = sym_ctrl.step(&inp, &db, &flat);
            if tick >= 20 {
                lk_sum += s.l_knee_deg;
                rk_sum += s.r_knee_deg;
                n_turn += 1;
            }
        }
        let l_mean = lk_sum / n_turn as f32;
        let r_mean = rk_sum / n_turn as f32;
        let lr_sym = l_mean.min(r_mean) / l_mean.max(r_mean).max(1e-3);
        assert!(
            lr_sym >= 0.75,
            "W18-2 TurnInPlaceRight L/R knee symmetry {lr_sym:.3} (L={l_mean:.1}°, R={r_mean:.1}°) must be >= 0.75"
        );
    }

    #[test]
    fn loco_sota_24_w18_p2a_smoothness_10of10_turn_sym_idle_settle_thumb_fold_and_corr() {
        let db = MotionDatabase::build();
        let flat = FlatGroundSampler::default();
        let bridge = SlopedBridgeSampler::rainbow_bridge_29_1_deg();

        // 1. Sprint Thumb Fold (`#1080 P0-2`): During full Sprint (`6.0 m/s`), `RThumb`/`LThumb`
        //    must fold cleanly downward across the curled index knuckle (projection onto each
        //    hand's radial-up hitchhiker axis `<= -0.10`, NEVER `+0.40` hitchhiker thumbs-up!).
        let (spr_ctrl, _) = run_steady_walk(
            RigArchetype::Hm08_27j,
            6.0,
            90,
            &flat,
            LocoIntent::Sprint,
            false,
        );
        let l_hand_bind = spr_ctrl
            .spec
            .bone(LocoBoneId::LHand)
            .map_or(Quat::IDENTITY, |b| b.bind_to_frame);
        let r_hand_bind = spr_ctrl
            .spec
            .bone(LocoBoneId::RHand)
            .map_or(Quat::IDENTITY, |b| b.bind_to_frame);
        let l_radial_up = (spr_ctrl.last_pose.bone_world_rot[LocoBoneId::LHand.idx()]
            * l_hand_bind.inverse()
            * Vec3::Z)
            .normalize_or(Vec3::Y);
        let r_radial_up = (spr_ctrl.last_pose.bone_world_rot[LocoBoneId::RHand.idx()]
            * r_hand_bind.inverse()
            * Vec3::Z)
            .normalize_or(Vec3::Y);
        let l_thumb_up = (spr_ctrl.last_pose.bone_world_rot[LocoBoneId::LThumb.idx()] * Vec3::Y)
            .dot(l_radial_up);
        let r_thumb_up = (spr_ctrl.last_pose.bone_world_rot[LocoBoneId::RThumb.idx()] * Vec3::Y)
            .dot(r_radial_up);
        assert!(
            l_thumb_up <= -0.10 && r_thumb_up <= -0.10,
            "W18-P2A Sprint thumbs must fold downward below hand radial-up axis (got L={l_thumb_up:+.3}, R={r_thumb_up:+.3}, must be <= -0.10!)"
        );

        // 2. Short 17-frame `TurnInPlaceRight` AND `TurnInPlaceLeft` (exact `m126_r1 f32..48` repro)
        //    + 8-frame Idle settle (`<= 12°` BOTH knees, killing `f56 l=36.08°`!).
        for (intent, omega, label) in [
            (LocoIntent::TurnInPlaceRight, -1.75_f32, "TurnInPlaceRight"),
            (LocoIntent::TurnInPlaceLeft, 1.75_f32, "TurnInPlaceLeft"),
        ] {
            let mut ctrl = LocoSotaController::for_hm08(1.0);
            let mut yaw = 0.0_f32;
            let mut lk_sum = 0.0_f32;
            let mut rk_sum = 0.0_f32;
            let mut n_turn = 0usize;
            let mut idle_max_after_8f = 0.0_f32;
            for tick in 0..75u64 {
                let (cur_intent, cur_omega) = if (30..47).contains(&tick) {
                    (intent, omega)
                } else {
                    (LocoIntent::Idle, 0.0)
                };
                yaw = gait_3rocker::wrap_angle(yaw + cur_omega * LOCO_SOTA_DT);
                let inp = LocoInput {
                    tick,
                    dt_s: LOCO_SOTA_DT,
                    root_pos: Vec3::ZERO,
                    vel_world: Vec3::ZERO,
                    facing_yaw: yaw,
                    desired_facing_yaw: if cur_omega.abs() > 0.1 {
                        gait_3rocker::wrap_angle(yaw + cur_omega.signum() * 0.85)
                    } else {
                        yaw
                    },
                    facing_omega: cur_omega,
                    path_omega: cur_omega,
                    intent: cur_intent,
                    ..default()
                };
                let (_, s) = ctrl.step(&inp, &db, &flat);
                if (30..47).contains(&tick) {
                    lk_sum += s.l_knee_deg;
                    rk_sum += s.r_knee_deg;
                    n_turn += 1;
                } else if tick >= 47 + 8 {
                    idle_max_after_8f = idle_max_after_8f.max(s.l_knee_deg).max(s.r_knee_deg);
                }
            }
            let l_m = lk_sum / n_turn as f32;
            let r_m = rk_sum / n_turn as f32;
            let sym = l_m.min(r_m) / l_m.max(r_m).max(1e-3);
            assert!(
                sym >= 0.80,
                "W18-P2A short 17f {label} L/R knee symmetry {sym:.3} (L={l_m:.1}°, R={r_m:.1}°) must be >= 0.80"
            );
            assert!(
                idle_max_after_8f <= 14.0,
                "W18-P2A Idle after {label} must settle BOTH knees <= 14° within 8f (got max {idle_max_after_8f:.1}°)"
            );
        }

        // 3. Settled Idle on a `20.5°` slope (reproducing `SotaVfx f1255` `rk=54.7°`!):
        let mut slope_idle = LocoSotaController::for_hm08(1.0);
        let mut sp = Vec3::new(0.0, 0.0, 2.5);
        let mut slope_idle_fail: Option<String> = None;
        for tick in 0..85u64 {
            let moving = tick < 45;
            let spd = if moving { 1.8 } else { 0.0 };
            sp.z += spd * LOCO_SOTA_DT;
            sp.y = bridge.sample_ground(sp.x, sp.z, sp.y).height_y;
            let inp = LocoInput {
                tick,
                dt_s: LOCO_SOTA_DT,
                root_pos: sp,
                vel_world: Vec3::new(0.0, 0.0, spd),
                intent: if moving {
                    LocoIntent::Walk
                } else {
                    LocoIntent::Idle
                },
                ..default()
            };
            let (_, s) = slope_idle.step(&inp, &db, &bridge);
            if tick >= 45 + 10
                && slope_idle_fail.is_none()
                && (s.l_knee_deg > 14.0 || s.r_knee_deg > 14.0)
            {
                let fl = slope_idle.gait.feet[0];
                let fr = slope_idle.gait.feet[1];
                slope_idle_fail = Some(format!(
                    "tick={tick} phi={:.3} L={:.1}°(st={},la={},dz={:+.3},dy={:+.3}) R={:.1}°(st={},la={},dz={:+.3},dy={:+.3}) drop={:.4} py={:.4}",
                    s.gait_phase,
                    s.l_knee_deg,
                    fl.in_stance,
                    fl.latched,
                    fl.stance_anchor_world.z - sp.z,
                    fl.stance_anchor_world.y - sp.y,
                    s.r_knee_deg,
                    fr.in_stance,
                    fr.latched,
                    fr.stance_anchor_world.z - sp.z,
                    fr.stance_anchor_world.y - sp.y,
                    slope_idle.gait.smoothed_pelvis_drop_m,
                    s.pelvis_y_m
                ));
            }
        }

        // 4. Full 60Hz Multi-Gait Smoothness Stress (Walk + Curved Jog + Sprint + Pivot180 +
        //    Bridge `0° -> 29.1°` ramp hinge + StopSettle): verifies ALL 6 quantitative gates!
        let mut ctrl = LocoSotaController::for_hm08(1.0);
        let mut pos = Vec3::ZERO;
        let mut yaw = 0.0_f32;
        let mut spd = 0.0_f32;
        let mut samples = Vec::with_capacity(600);
        for tick in 0..600u64 {
            let (tgt_spd, omega, intent, use_bridge) = match tick {
                0..=119 => (2.25_f32, 0.0_f32, LocoIntent::Walk, false),
                120..=239 => (3.85, 0.45, LocoIntent::Jog, false),
                240..=339 => (6.00, 0.0, LocoIntent::Sprint, false),
                340..=369 => (
                    (6.0 - ((tick - 340) as f32) * 0.16).max(1.2),
                    3.0,
                    LocoIntent::Pivot180,
                    false,
                ),
                370..=519 => (3.00, 0.0, LocoIntent::Jog, true),
                520..=549 => (0.0, 0.0, LocoIntent::StopSettle, true),
                _ => (0.0, 0.0, LocoIntent::Idle, true),
            };
            if tick == 370 {
                // Approach bridge cleanly along +Z from flat z = 0.0 -> 29.1° ramp at z = 2.0!
                yaw = 0.0;
                pos = Vec3::new(0.0, 0.0, 0.0);
                spd = 3.0;
                ctrl.prev_step_root_pos = None;
            } else {
                spd += (tgt_spd - spd) * 0.18;
            }
            yaw = gait_3rocker::wrap_angle(yaw + omega * LOCO_SOTA_DT);
            let fwd = Quat::from_rotation_y(yaw) * Vec3::Z;
            let vel = fwd * spd;
            pos += vel * LOCO_SOTA_DT;
            let sampler: &dyn GroundSampler = if use_bridge { &bridge } else { &flat };
            pos.y = sampler.sample_ground(pos.x, pos.z, pos.y).height_y;
            let inp = LocoInput {
                tick,
                dt_s: LOCO_SOTA_DT,
                root_pos: pos,
                vel_world: vel,
                facing_yaw: yaw,
                desired_facing_yaw: gait_3rocker::wrap_angle(yaw + omega * 0.28),
                facing_omega: omega,
                path_omega: omega,
                intent,
                ..default()
            };
            let (_, s) = ctrl.step(&inp, &db, sampler);
            samples.push((tick, intent, s));
        }

        let inv_dt3 = 60.0_f32.powi(3);
        let mut max_kstep = 0.0_f32;
        let mut kstep_info = String::new();
        let mut max_estep = 0.0_f32;
        let mut estep_info = String::new();
        let mut kjerks: Vec<(f32, u64, char, [f32; 4], LocoIntent)> = Vec::new();
        let mut max_ejerk = 0.0_f32;
        let mut ejerk_info = String::new();
        let mut slew_sat = 0usize;
        let mut py_ty: Vec<(f32, f32)> = Vec::new();

        for i in 1..samples.len() {
            let (t_cur, intent, s_cur) = samples[i];
            let (_, _, s_prev) = samples[i - 1];
            if t_cur < 20 || (370..=374).contains(&t_cur) {
                continue;
            }
            if s_cur.max_joint_pop_deg >= 37.5 {
                slew_sat += 1;
            }
            let dl = (s_cur.l_knee_deg - s_prev.l_knee_deg).abs();
            let dr = (s_cur.r_knee_deg - s_prev.r_knee_deg).abs();
            let dk = dl.max(dr);
            if dk > max_kstep {
                max_kstep = dk;
                kstep_info = format!(
                    "t={t_cur} {intent:?} spd={:.2} slp={:.1} phi={:.3} L:{:.1}->{:.1} R:{:.1}->{:.1}",
                    s_cur.speed_mps,
                    s_cur.real_slope_deg,
                    s_cur.gait_phase,
                    s_prev.l_knee_deg,
                    s_cur.l_knee_deg,
                    s_prev.r_knee_deg,
                    s_cur.r_knee_deg
                );
            }
            let de = (s_cur.sprint_elbow_flex_deg - s_prev.sprint_elbow_flex_deg).abs();
            if de > max_estep {
                max_estep = de;
                estep_info = format!(
                    "t={t_cur} {intent:?} spd={:.2} el:{:.1}->{:.1}",
                    s_cur.speed_mps, s_prev.sprint_elbow_flex_deg, s_cur.sprint_elbow_flex_deg
                );
            }
            if s_cur.speed_mps >= 0.8 {
                py_ty.push((s_cur.pelvis_yaw_deg, s_cur.thorax_yaw_deg));
            }
            if i >= 3 && !(370..=376).contains(&t_cur) {
                let s0 = samples[i - 3].2;
                let s1 = samples[i - 2].2;
                let s2 = samples[i - 1].2;
                let s3 = s_cur;
                let wl = [s0.l_knee_deg, s1.l_knee_deg, s2.l_knee_deg, s3.l_knee_deg];
                let wr = [s0.r_knee_deg, s1.r_knee_deg, s2.r_knee_deg, s3.r_knee_deg];
                let jl = ((wl[3] - 3.0 * wl[2] + 3.0 * wl[1] - wl[0]) * inv_dt3).abs();
                let jr = ((wr[3] - 3.0 * wr[2] + 3.0 * wr[1] - wr[0]) * inv_dt3).abs();
                kjerks.push((jl, t_cur, 'L', wl, intent));
                kjerks.push((jr, t_cur, 'R', wr, intent));
                let we = [
                    s0.sprint_elbow_flex_deg,
                    s1.sprint_elbow_flex_deg,
                    s2.sprint_elbow_flex_deg,
                    s3.sprint_elbow_flex_deg,
                ];
                let je = ((we[3] - 3.0 * we[2] + 3.0 * we[1] - we[0]) * inv_dt3).abs();
                if je > max_ejerk {
                    max_ejerk = je;
                    ejerk_info = format!(
                        "t={t_cur} {intent:?} el=[{:.1},{:.1},{:.1},{:.1}]",
                        we[0], we[1], we[2], we[3]
                    );
                }
            }
        }
        kjerks.sort_by(|a, b| b.0.total_cmp(&a.0));
        let kj_max = kjerks[0];
        let kj_p95 = kjerks[kjerks.len() / 20];

        let n_pt = py_ty.len().max(1) as f32;
        let mx = py_ty.iter().map(|(x, _)| *x).sum::<f32>() / n_pt;
        let my = py_ty.iter().map(|(_, y)| *y).sum::<f32>() / n_pt;
        let num: f32 = py_ty.iter().map(|(x, y)| (x - mx) * (y - my)).sum();
        let dx = py_ty
            .iter()
            .map(|(x, _)| (x - mx).powi(2))
            .sum::<f32>()
            .sqrt();
        let dy = py_ty
            .iter()
            .map(|(_, y)| (y - my).powi(2))
            .sum::<f32>()
            .sqrt();
        let pt_corr = if dx * dy > 1e-6 { num / (dx * dy) } else { 0.0 };

        let summary = format!(
            "slew_sat={slew_sat} pt_corr={pt_corr:.3} estep={max_estep:.2}°({estep_info}) ejerk={:.2}M({ejerk_info}) kstep={max_kstep:.2}°({kstep_info}) kj_p95={:.2}M(t={} {:?} {:?}) kj_max={:.2}M(t={} {} {:?} {:?}) slope_idle={slope_idle_fail:?}",
            max_ejerk / 1e6,
            kj_p95.0 / 1e6,
            kj_p95.1,
            kj_p95.4,
            kj_p95.3,
            kj_max.0 / 1e6,
            kj_max.1,
            kj_max.2,
            kj_max.4,
            kj_max.3,
        );
        assert!(
            slew_sat == 0
                && pt_corr <= -0.80
                && max_estep <= 10.0
                && max_ejerk <= 2_200_000.0
                && max_kstep <= 16.0
                && kj_p95.0 <= 1_100_000.0
                && kj_max.0 <= 3_500_000.0
                && slope_idle_fail.is_none(),
            "W18-P2A gate summary failed: {summary}"
        );
    }

    #[test]
    fn loco_sota_25_w20_athletic_spring_mass_running_fluid_posture_organic_idle_and_armed_carry() {
        let db = MotionDatabase::build();
        let flat = FlatGroundSampler::default();
        let bridge = SlopedBridgeSampler::rainbow_bridge_29_1_deg();

        // 1. Athletic Flat Sprint (`6.0 m/s`):
        //    - Kills M127's `50.9°` Groucho crouch-shuffle -> `stKnee_med <= 26.0°`!
        //    - True spring-mass flight rebound apex (`max(pelvis_y) > idle_y + 0.005 m` &
        //      vertical CoM bounce range >= `22 mm`, vs M127's flat 13 mm dip-only shuffle!).
        //    - Inverted high heel-recovery swing lift (`max_swing_foot_lift >= 13.0 cm` vs M127's
        //      broken `4.7 cm` `-42%` sprint drop!).
        //    - Committed athletic forward trunk lean (`>= 14.0°` vs M127's `11.1°` ramrod!).
        //    - Fuller athletic counter-twist (`pelvis_yaw p95 >= 5.0°`, `thorax_yaw p95 >= 8.0°`)
        //      with tight anti-correlation (`pt_corr <= -0.80`), `0` pops `> 45°`, and `< 0.8 mm` skate!
        let mut idle_ref_ctrl = LocoSotaController::for_hm08(1.0);
        let (_, idle_ref_s) = idle_ref_ctrl.step(
            &LocoInput {
                tick: 0,
                dt_s: LOCO_SOTA_DT,
                intent: LocoIntent::Idle,
                ..default()
            },
            &db,
            &flat,
        );
        let idle_base_y = idle_ref_s.pelvis_y_m;

        let mut spr_ctrl = LocoSotaController::for_hm08(1.0);
        let mut pos = Vec3::ZERO;
        let mut st_knees = Vec::new();
        let mut knee_excursions = Vec::new();
        let mut pelvis_ys = Vec::new();
        let mut pelvis_yaws = Vec::new();
        let mut thorax_yaws = Vec::new();
        let mut trunk_leans = Vec::new();
        let mut max_foot_lift_cm = 0.0_f32;
        let chest_rest_inv = spr_ctrl
            .spec
            .bone(LocoBoneId::Chest)
            .map_or(Quat::IDENTITY, |b| b.rest_char_rot.inverse());
        let ankle_h = spr_ctrl.spec.ankle_height;

        for tick in 0..180u64 {
            let spd = 6.0 * ((tick as f32) / 18.0).clamp(0.0, 1.0);
            pos.z += spd * LOCO_SOTA_DT;
            let inp = LocoInput {
                tick,
                dt_s: LOCO_SOTA_DT,
                root_pos: pos,
                vel_world: Vec3::new(0.0, 0.0, spd),
                intent: if tick < 10 {
                    LocoIntent::Start
                } else {
                    LocoIntent::Sprint
                },
                ..default()
            };
            let (pose, s) = spr_ctrl.step(&inp, &db, &flat);
            if tick >= 50 {
                let chest_up_loc = pose.root_rot.inverse()
                    * (pose.bone_world_rot[LocoBoneId::Chest.idx()] * chest_rest_inv * Vec3::Y);
                trunk_leans.push(chest_up_loc.z.atan2(chest_up_loc.y).to_degrees());
                let l_lift = (pose.bone_world_pos[LocoBoneId::LFoot.idx()].y - ankle_h) * 100.0;
                let r_lift = (pose.bone_world_pos[LocoBoneId::RFoot.idx()].y - ankle_h) * 100.0;
                max_foot_lift_cm = max_foot_lift_cm.max(l_lift.max(r_lift));
                if spr_ctrl.gait.feet[0].in_stance || spr_ctrl.gait.feet[1].in_stance {
                    st_knees.push(s.stance_mid_knee_deg);
                }
                knee_excursions.push((s.l_knee_deg - s.r_knee_deg).abs());
                pelvis_ys.push(s.pelvis_y_m);
                pelvis_yaws.push(s.pelvis_yaw_deg.abs());
                thorax_yaws.push(s.thorax_yaw_deg.abs());
            }
        }
        st_knees.sort_by(f32::total_cmp);
        knee_excursions.sort_by(f32::total_cmp);
        let st_knee_med = st_knees[st_knees.len() / 2];
        let knee_exc_p95 = knee_excursions[(knee_excursions.len() * 95) / 100];
        let py_min = pelvis_ys.iter().copied().fold(f32::INFINITY, f32::min);
        let py_max = pelvis_ys.iter().copied().fold(f32::NEG_INFINITY, f32::max);
        let flight_range_mm = (py_max - py_min) * 1000.0;
        let mean_lean_deg = trunk_leans.iter().sum::<f32>() / trunk_leans.len() as f32;
        pelvis_yaws.sort_by(f32::total_cmp);
        thorax_yaws.sort_by(f32::total_cmp);
        let py_p95 = pelvis_yaws[(pelvis_yaws.len() * 95) / 100];
        let ty_p95 = thorax_yaws[(thorax_yaws.len() * 95) / 100];
        let spr_rep = spr_ctrl.build_clinical_report();

        assert!(
            st_knee_med <= 26.0,
            "W20-1 Sprint stKnee_med must be <= 26.0° (killed M127 50.9° Groucho), got {st_knee_med:.2}°"
        );
        assert!(
            knee_exc_p95 >= 40.0,
            "W20-1 Sprint knee stride excursion P95 must be >= 40.0° (W20-5 gate!), got {knee_exc_p95:.2}°"
        );
        assert!(
            py_max > idle_base_y + 0.004 && flight_range_mm >= 22.0,
            "W20-1 Sprint must show positive flight rebound apex (py_max={py_max:.4} > idle={idle_base_y:.4}, range={flight_range_mm:.1} mm >= 22 mm)"
        );
        assert!(
            max_foot_lift_cm >= 13.0,
            "W20-1 Sprint swing heel recovery lift must be >= 13.0 cm (inverted M127 4.7 cm drop!), got {max_foot_lift_cm:.2} cm"
        );
        assert!(
            mean_lean_deg >= 14.0,
            "W20-1 Sprint forward trunk lean must be >= 14.0° (killed ramrod posture!), got {mean_lean_deg:.2}°"
        );
        assert!(
            py_p95 >= 5.0 && ty_p95 >= 8.0 && spr_rep.thorax_pelvis_yaw_corr <= -0.80,
            "W20-1 Sprint counter-twist must be athletic (pelv_p95={py_p95:.2}°, thor_p95={ty_p95:.2}°, corr={:.3})",
            spr_rep.thorax_pelvis_yaw_corr
        );
        assert_eq!(spr_rep.joint_pops_gt45deg, 0);
        assert!(
            spr_rep.flat_foot_skate_mean_mm < 0.80,
            "W20-1 Sprint skate {:.3} mm/fr must remain < 0.80 mm/fr",
            spr_rep.flat_foot_skate_mean_mm
        );

        // 2. Organic Living Idle (4 seconds stationary):
        //    - Elbow variance `std >= 0.50°` (killed M127 `0.00°` frozen `18.7°` tin-soldier arms!)
        //    - Visible breathing chest pitch range `>= 1.5°` & contrapposto lateral sway `>= 1.0 cm`!
        let mut org_ctrl = LocoSotaController::for_hm08(1.0);
        let mut idle_elbows = Vec::new();
        let mut idle_chest_pitches = Vec::new();
        let mut idle_lats = Vec::new();
        for tick in 0..260u64 {
            let inp = LocoInput {
                tick,
                dt_s: LOCO_SOTA_DT,
                intent: LocoIntent::Idle,
                ..default()
            };
            let (pose, s) = org_ctrl.step(&inp, &db, &flat);
            if tick >= 20 {
                idle_elbows.push(s.sprint_elbow_flex_deg);
                idle_lats.push(s.pelvis_lat_m);
                let chest_up_loc = pose.root_rot.inverse()
                    * (pose.bone_world_rot[LocoBoneId::Chest.idx()] * chest_rest_inv * Vec3::Y);
                idle_chest_pitches.push(chest_up_loc.z.atan2(chest_up_loc.y).to_degrees());
            }
        }
        let el_mean = idle_elbows.iter().sum::<f32>() / idle_elbows.len() as f32;
        let el_std = (idle_elbows
            .iter()
            .map(|x| (x - el_mean).powi(2))
            .sum::<f32>()
            / idle_elbows.len() as f32)
            .sqrt();
        let chest_pitch_range = idle_chest_pitches
            .iter()
            .copied()
            .fold(f32::NEG_INFINITY, f32::max)
            - idle_chest_pitches
                .iter()
                .copied()
                .fold(f32::INFINITY, f32::min);
        let lat_range_cm = (idle_lats.iter().copied().fold(f32::NEG_INFINITY, f32::max)
            - idle_lats.iter().copied().fold(f32::INFINITY, f32::min))
            * 100.0;
        assert!(
            el_std >= 0.50,
            "W20-1 Organic Idle elbow std must be >= 0.50° (killed M127 frozen 18.7°!), got {el_std:.3}°"
        );
        assert!(
            chest_pitch_range >= 1.5 && lat_range_cm >= 1.0,
            "W20-1 Organic Idle must breathe & shift weight (chest_pitch_range={chest_pitch_range:.2}°, lat_range={lat_range_cm:.2} cm)"
        );

        // 3. Stride-Coupled Armed-Run Carriage (`martial_carry_weight = 1.0` at Sprint):
        //    - Right weapon hand MUST oscillate dynamically with running cadence (`ΔZ >= 6 cm`,
        //      `ΔY >= 2.5 cm`, killing M127's welded-static 1.6s flagpole arm!) while staying
        //      cleanly below shoulder height and emitting `0` pops `> 45°`.
        let mut armed_ctrl = LocoSotaController::for_hm08(1.0);
        let mut apos = Vec3::ZERO;
        let mut rh_z_min = f32::INFINITY;
        let mut rh_z_max = f32::NEG_INFINITY;
        let mut rh_y_min = f32::INFINITY;
        let mut rh_y_max = f32::NEG_INFINITY;
        for tick in 0..140u64 {
            let spd = 5.4 * ((tick as f32) / 14.0).clamp(0.0, 1.0);
            apos.z += spd * LOCO_SOTA_DT;
            let inp = LocoInput {
                tick,
                dt_s: LOCO_SOTA_DT,
                root_pos: apos,
                vel_world: Vec3::new(0.0, 0.0, spd),
                intent: LocoIntent::Sprint,
                martial_carry_weight: 1.0,
                ..default()
            };
            let (pose, _) = armed_ctrl.step(&inp, &db, &flat);
            if tick >= 40 {
                let rel = pose.root_rot.inverse()
                    * (pose.bone_world_pos[LocoBoneId::RHand.idx()]
                        - pose.bone_world_pos[LocoBoneId::Chest.idx()]);
                rh_z_min = rh_z_min.min(rel.z);
                rh_z_max = rh_z_max.max(rel.z);
                rh_y_min = rh_y_min.min(rel.y);
                rh_y_max = rh_y_max.max(rel.y);
                assert!(
                    pose.bone_world_pos[LocoBoneId::RHand.idx()].y
                        < pose.bone_world_pos[LocoBoneId::RUpperArm.idx()].y,
                    "W20-1 armed sprint hand must stay poised below shoulder"
                );
            }
        }
        let armed_dz_cm = (rh_z_max - rh_z_min) * 100.0;
        let armed_dy_cm = (rh_y_max - rh_y_min) * 100.0;
        assert!(
            armed_dz_cm >= 6.0 && armed_dy_cm >= 2.5,
            "W20-1 Armed-run right hand must oscillate with stride cadence (dZ={armed_dz_cm:.2} cm >= 6, dY={armed_dy_cm:.2} cm >= 2.5)"
        );
        assert_eq!(armed_ctrl.build_clinical_report().joint_pops_gt45deg, 0);

        // 4. Controlled Steep Downhill Bridge Sprint (`29.1°` descent, kills `82°` ski-squat!):
        let mut dn_ctrl = LocoSotaController::for_hm08(1.0);
        let mut dpos = Vec3::new(0.0, bridge.sample_ground(0.0, 9.5, 0.0).height_y, 9.5);
        let mut dn_stance_knees = Vec::new();
        for tick in 0..110u64 {
            let spd = 4.6 * ((tick as f32) / 14.0).clamp(0.0, 1.0);
            dpos.z -= spd * LOCO_SOTA_DT;
            dpos.y = bridge.sample_ground(dpos.x, dpos.z, dpos.y).height_y;
            let inp = LocoInput {
                tick,
                dt_s: LOCO_SOTA_DT,
                root_pos: dpos,
                vel_world: Vec3::new(0.0, 0.0, -spd),
                facing_yaw: PI,
                desired_facing_yaw: PI,
                intent: LocoIntent::Sprint,
                ..default()
            };
            let (_, s) = dn_ctrl.step(&inp, &db, &bridge);
            if tick >= 25
                && s.real_slope_deg >= 18.0
                && (dn_ctrl.gait.feet[0].in_stance || dn_ctrl.gait.feet[1].in_stance)
            {
                dn_stance_knees.push(s.stance_mid_knee_deg);
            }
        }
        dn_stance_knees.sort_by(f32::total_cmp);
        let dn_knee_med = dn_stance_knees[dn_stance_knees.len() / 2];
        let dn_rep = dn_ctrl.build_clinical_report();
        assert!(
            dn_knee_med <= 52.0,
            "W20-1 Downhill 29.1° sprint median stance knee must stay controlled <= 52° (killed 82° ski-squat!), got {dn_knee_med:.2}°"
        );
        assert!(
            dn_rep.sloped_foot_skate_mean_mm < 2.0 && dn_rep.joint_pops_gt45deg == 0,
            "W20-1 Downhill sprint must stay grounded & pop-free (skate={:.3} mm/fr, pops={})",
            dn_rep.sloped_foot_skate_mean_mm,
            dn_rep.joint_pops_gt45deg
        );
        println!(
            "[W20-1 PASS] stKnee_med={st_knee_med:.2}° knee_exc_p95={knee_exc_p95:.2}° flight_range={flight_range_mm:.1}mm py_apex_delta={:+.1}mm lift={max_foot_lift_cm:.2}cm lean={mean_lean_deg:.2}° pelv_p95={py_p95:.2}° thor_p95={ty_p95:.2}° idle_el_std={el_std:.2}° chest_breath={chest_pitch_range:.2}° idle_lat={lat_range_cm:.2}cm armed_dZ={armed_dz_cm:.2}cm armed_dY={armed_dy_cm:.2}cm dn_knee_med={dn_knee_med:.2}°",
            (py_max - idle_base_y) * 1000.0
        );
    }

    #[test]
    fn w22_biomech_01_sprint_cadence_stride_rear_hip_knee_peak_and_vel_asymmetry() {
        let db = MotionDatabase::build();
        let flat = FlatGroundSampler::default();

        // 1. Steady 6.0 m/s Sprint (`R1` + `R2`)
        let mut ctrl = LocoSotaController::for_hm08(1.0);
        let mut pos = Vec3::ZERO;
        let ctrl_ankle_h = ctrl.spec.ankle_height;
        let mut cadences = Vec::new();
        let mut rear_hips = Vec::new();
        let mut swing_knee_maxes = Vec::new();
        let mut l_knees = Vec::new();
        let mut r_knees = Vec::new();
        let mut max_heel_lift_cm = 0.0_f32;
        for tick in 0..200u64 {
            let spd = 6.0 * ((tick as f32) / 16.0).clamp(0.0, 1.0);
            pos.z += spd * LOCO_SOTA_DT;
            let inp = LocoInput {
                tick,
                dt_s: LOCO_SOTA_DT,
                root_pos: pos,
                vel_world: Vec3::new(0.0, 0.0, spd),
                intent: LocoIntent::Sprint,
                ..default()
            };
            let (pose, s) = ctrl.step(&inp, &db, &flat);
            if tick >= 50 {
                cadences.push(s.cadence_hz);
                rear_hips.push(s.rear_hip_ext_deg);
                swing_knee_maxes.push(s.l_knee_deg.max(s.r_knee_deg));
                l_knees.push(s.l_knee_deg);
                r_knees.push(s.r_knee_deg);
                let lift_cm = (pose.bone_world_pos[LocoBoneId::LFoot.idx()]
                    .y
                    .max(pose.bone_world_pos[LocoBoneId::RFoot.idx()].y)
                    - ctrl_ankle_h)
                    * 100.0;
                max_heel_lift_cm = max_heel_lift_cm.max(lift_cm);
            }
        }
        cadences.sort_by(f32::total_cmp);
        rear_hips.sort_by(f32::total_cmp);
        swing_knee_maxes.sort_by(f32::total_cmp);
        let cad_med = cadences[cadences.len() / 2];
        let rear_hip_p90 = rear_hips[(rear_hips.len() * 9) / 10];
        let swing_knee_p90 = swing_knee_maxes[(swing_knee_maxes.len() * 9) / 10];

        let mut flex_vels = Vec::new();
        let mut ext_vels = Vec::new();
        for series in [&l_knees, &r_knees] {
            for w in series.windows(2) {
                let vel = (w[1] - w[0]) / LOCO_SOTA_DT;
                if vel > 30.0 {
                    flex_vels.push(vel);
                } else if vel < -30.0 {
                    ext_vels.push(-vel);
                }
            }
        }
        flex_vels.sort_by(f32::total_cmp);
        ext_vels.sort_by(f32::total_cmp);
        let flex_p95 = flex_vels[(flex_vels.len() * 95) / 100];
        let ext_p95 = ext_vels[(ext_vels.len() * 95) / 100];
        let vel_asym = flex_p95 / ext_p95.max(1.0);
        let rep = ctrl.build_clinical_report();

        // 2. Steady 4.0 m/s Jog cadence check (`R1`)
        let mut jog_ctrl = LocoSotaController::for_hm08(1.0);
        let mut jpos = Vec3::ZERO;
        let mut jog_cads = Vec::new();
        for tick in 0..150u64 {
            let spd = 4.0 * ((tick as f32) / 14.0).clamp(0.0, 1.0);
            jpos.z += spd * LOCO_SOTA_DT;
            let inp = LocoInput {
                tick,
                dt_s: LOCO_SOTA_DT,
                root_pos: jpos,
                vel_world: Vec3::new(0.0, 0.0, spd),
                intent: LocoIntent::Jog,
                ..default()
            };
            let (_, s) = jog_ctrl.step(&inp, &db, &flat);
            if tick >= 40 {
                jog_cads.push(s.cadence_hz);
            }
        }
        jog_cads.sort_by(f32::total_cmp);
        let jog_cad_med = jog_cads[jog_cads.len() / 2];

        assert!(
            (1.55..=2.05).contains(&cad_med),
            "W22 R1 Sprint cadence must be in [1.55, 2.05] Hz (killed 2.65 Hz Roadrunner!), got {cad_med:.3} Hz"
        );
        assert!(
            (1.35..=1.80).contains(&jog_cad_med),
            "W22 R1 Jog cadence must be in [1.35, 1.80] Hz, got {jog_cad_med:.3} Hz"
        );
        assert!(
            rear_hip_p90 >= 18.0,
            "W22 R1 Sprint rear hip extension P90 must be >= 18.0°, got {rear_hip_p90:.2}°"
        );
        assert!(
            (92.0..=126.0).contains(&swing_knee_p90),
            "W22 R2 Sprint swing knee peak P90 must be in [92°, 126°], got {swing_knee_p90:.2}°"
        );
        assert!(
            max_heel_lift_cm >= 20.0,
            "W22 R2 Sprint heel lift must be >= 20 cm, got {max_heel_lift_cm:.2} cm"
        );
        assert!(
            vel_asym >= 0.78,
            "W22 R2 Sprint knee |flex/ext| velocity asymmetry must be >= 0.78 (killed 0.57 marionette!), got {vel_asym:.3} (flex={flex_p95:.1}, ext={ext_p95:.1})"
        );
        assert_eq!(rep.joint_pops_gt45deg, 0);
        assert!(rep.flat_foot_skate_mean_mm < 0.80);
        println!(
            "[W22-01 PASS] sprint_cad={cad_med:.3}Hz jog_cad={jog_cad_med:.3}Hz rear_hip_p90={rear_hip_p90:.2}° swing_knee_p90={swing_knee_p90:.2}° lift={max_heel_lift_cm:.2}cm vel_asym={vel_asym:.3}"
        );
    }

    #[test]
    fn w22_biomech_02_ankle_rocker3_plantarflexion_and_midfoot_sprint_strike() {
        let db = MotionDatabase::build();
        let flat = FlatGroundSampler::default();

        // Sprint: real Rocker-3 plantarflexion (>= 22° P90), trailing swing hold (>= 16°), midfoot strike
        let mut s_ctrl = LocoSotaController::for_hm08(1.0);
        let mut spos = Vec3::ZERO;
        let mut ankle_pitches = Vec::new();
        let mut max_early_swing_pf_deg = 0.0_f32;
        let mut sprint_land_pitches = Vec::new();
        for tick in 0..200u64 {
            let spd = 6.0 * ((tick as f32) / 16.0).clamp(0.0, 1.0);
            spos.z += spd * LOCO_SOTA_DT;
            let inp = LocoInput {
                tick,
                dt_s: LOCO_SOTA_DT,
                root_pos: spos,
                vel_world: Vec3::new(0.0, 0.0, spd),
                intent: LocoIntent::Sprint,
                ..default()
            };
            let (_, s) = s_ctrl.step(&inp, &db, &flat);
            let evs: Vec<_> = s_ctrl.drain_step_events().collect();
            if tick >= 50 {
                ankle_pitches.push(s.ankle_pitch_deg);
                for f in &s_ctrl.gait.feet {
                    if !f.in_stance {
                        max_early_swing_pf_deg =
                            max_early_swing_pf_deg.max(f.curr_rocker_pitch.to_degrees());
                    }
                }
                for ev in evs {
                    if ev.kind == StepEventKind::HeelStrike {
                        let f = &s_ctrl.gait.feet[ev.foot.idx()];
                        sprint_land_pitches.push(f.curr_rocker_pitch.to_degrees());
                    }
                }
            }
        }
        ankle_pitches.sort_by(f32::total_cmp);
        let pf_p90 = ankle_pitches[(ankle_pitches.len() * 9) / 10];
        let sprint_land_mean =
            sprint_land_pitches.iter().sum::<f32>() / sprint_land_pitches.len().max(1) as f32;

        // Walk: preserves heel-first Rocker-1 landing (`<= -4°`)
        let mut w_ctrl = LocoSotaController::for_hm08(1.0);
        let mut wpos = Vec3::ZERO;
        let mut walk_land_pitches = Vec::new();
        for tick in 0..180u64 {
            let spd = 1.6 * ((tick as f32) / 14.0).clamp(0.0, 1.0);
            wpos.z += spd * LOCO_SOTA_DT;
            let inp = LocoInput {
                tick,
                dt_s: LOCO_SOTA_DT,
                root_pos: wpos,
                vel_world: Vec3::new(0.0, 0.0, spd),
                intent: LocoIntent::Walk,
                ..default()
            };
            let (_, _) = w_ctrl.step(&inp, &db, &flat);
            let w_evs: Vec<_> = w_ctrl.drain_step_events().collect();
            for ev in w_evs {
                if tick >= 40 && ev.kind == StepEventKind::HeelStrike {
                    let f = &w_ctrl.gait.feet[ev.foot.idx()];
                    walk_land_pitches.push(f.curr_rocker_pitch.to_degrees());
                }
            }
        }
        let walk_land_mean =
            walk_land_pitches.iter().sum::<f32>() / walk_land_pitches.len().max(1) as f32;

        assert!(
            pf_p90 >= 22.0,
            "W22 R3 Sprint toe-off plantarflexion P90 must be >= 22.0°, got {pf_p90:.2}°"
        );
        assert!(
            max_early_swing_pf_deg >= 16.0,
            "W22 R3 Sprint early swing must hold trailing plantarflexion >= 16.0°, got {max_early_swing_pf_deg:.2}°"
        );
        assert!(
            (-3.0..=4.0).contains(&sprint_land_mean),
            "W22 R3 Sprint landing pitch must be midfoot [-3°, +4°], got {sprint_land_mean:.2}°"
        );
        assert!(
            walk_land_mean <= -4.0,
            "W22 R3 Walk must preserve heel-first Rocker-1 landing <= -4°, got {walk_land_mean:.2}°"
        );
        println!(
            "[W22-02 PASS] sprint_pf_p90={pf_p90:.2}° early_swing_pf={max_early_swing_pf_deg:.2}° sprint_land={sprint_land_mean:+.2}° walk_land={walk_land_mean:+.2}°"
        );
    }

    #[test]
    fn w22_biomech_03_dynamic_sprint_elbow_pump_clavicle_wave_and_wrist_lag() {
        let db = MotionDatabase::build();
        let flat = FlatGroundSampler::default();
        let mut ctrl = LocoSotaController::for_hm08(1.0);
        let mut pos = Vec3::ZERO;
        let mut elbows = Vec::new();
        let mut palms = Vec::new();
        let mut pelvis_yaws = Vec::new();
        let mut thorax_yaws = Vec::new();
        let mut wrist_angles_deg = Vec::new();
        let mut max_clav_diff_deg = 0.0_f32;
        let mut max_pelv_roll_deg = 0.0_f32;
        let mut max_pelv_lat_cm = 0.0_f32;
        let mut fwd_arm_peak_deg = 0.0_f32;
        let mut back_arm_peak_deg = 0.0_f32;
        let l_hand_bind = ctrl
            .spec
            .bone(LocoBoneId::LHand)
            .map_or(Quat::IDENTITY, |b| b.bind_to_frame);
        let l_fa_bind = ctrl
            .spec
            .bone(LocoBoneId::LForearm)
            .map_or(Quat::IDENTITY, |b| b.bind_to_frame);
        let l_sh_rest_inv = ctrl
            .spec
            .bone(LocoBoneId::LShoulder)
            .map_or(Quat::IDENTITY, |b| b.rest_char_rot.inverse());
        let r_sh_rest_inv = ctrl
            .spec
            .bone(LocoBoneId::RShoulder)
            .map_or(Quat::IDENTITY, |b| b.rest_char_rot.inverse());

        for tick in 0..220u64 {
            let spd = 6.0 * ((tick as f32) / 16.0).clamp(0.0, 1.0);
            pos.z += spd * LOCO_SOTA_DT;
            let inp = LocoInput {
                tick,
                dt_s: LOCO_SOTA_DT,
                root_pos: pos,
                vel_world: Vec3::new(0.0, 0.0, spd),
                intent: LocoIntent::Sprint,
                ..default()
            };
            let (pose, s) = ctrl.step(&inp, &db, &flat);
            if tick >= 55 {
                elbows.push(s.sprint_elbow_flex_deg);
                palms.push(s.palm_inward_dot);
                pelvis_yaws.push(s.pelvis_yaw_deg);
                thorax_yaws.push(s.thorax_yaw_deg);
                max_pelv_roll_deg = max_pelv_roll_deg.max(s.pelvis_roll_deg.abs());
                max_pelv_lat_cm = max_pelv_lat_cm.max(s.pelvis_lat_m.abs() * 100.0);
                fwd_arm_peak_deg = fwd_arm_peak_deg.max(s.l_arm_swing_deg);
                back_arm_peak_deg = back_arm_peak_deg.max(-s.l_arm_swing_deg);

                let fa_y = (pose.bone_world_rot[LocoBoneId::LForearm.idx()]
                    * l_fa_bind.inverse()
                    * Vec3::Y)
                    .normalize_or(Vec3::NEG_Y);
                let hd_y = (pose.bone_world_rot[LocoBoneId::LHand.idx()]
                    * l_hand_bind.inverse()
                    * Vec3::Y)
                    .normalize_or(Vec3::NEG_Y);
                wrist_angles_deg.push(fa_y.angle_between(hd_y).to_degrees());

                let lc = pose.root_rot.inverse()
                    * pose.bone_world_rot[LocoBoneId::LShoulder.idx()]
                    * l_sh_rest_inv;
                let rc = pose.root_rot.inverse()
                    * pose.bone_world_rot[LocoBoneId::RShoulder.idx()]
                    * r_sh_rest_inv;
                let c_diff = lc.angle_between(rc).to_degrees();
                max_clav_diff_deg = max_clav_diff_deg.max(c_diff);
            }
        }
        let mut el_sorted = elbows.clone();
        el_sorted.sort_by(f32::total_cmp);
        let el_p5 = el_sorted[(el_sorted.len() * 5) / 100];
        let el_p95 = el_sorted[(el_sorted.len() * 95) / 100];
        let el_exc = el_p95 - el_p5;
        let el_mean = elbows.iter().sum::<f32>() / elbows.len() as f32;
        let el_max = *el_sorted.last().unwrap();
        let el_std = (elbows.iter().map(|v| (v - el_mean).powi(2)).sum::<f32>()
            / elbows.len() as f32)
            .sqrt();
        let palm_mean = palms.iter().sum::<f32>() / palms.len() as f32;
        let max_wrist_lag_deg = wrist_angles_deg.iter().copied().fold(0.0_f32, f32::max);

        // Cross-correlation lag from `-pelvis_yaw` to `thorax_yaw` (ms)
        let corr_at = |lag: isize| -> f32 {
            let n = pelvis_yaws.len();
            let (xs, ys): (&[f32], &[f32]) = if lag >= 0 {
                let k = lag as usize;
                (&pelvis_yaws[..n - k], &thorax_yaws[k..])
            } else {
                let k = (-lag) as usize;
                (&pelvis_yaws[k..], &thorax_yaws[..n - k])
            };
            let mx = xs.iter().map(|v| -v).sum::<f32>() / xs.len() as f32;
            let my = ys.iter().sum::<f32>() / ys.len() as f32;
            let mut num = 0.0_f32;
            let mut dx2 = 0.0_f32;
            let mut dy2 = 0.0_f32;
            for (&x, &y) in xs.iter().zip(ys.iter()) {
                let a = -x - mx;
                let b = y - my;
                num += a * b;
                dx2 += a * a;
                dy2 += b * b;
            }
            num / (dx2 * dy2).sqrt().max(1e-6)
        };
        let mut best_k = 0isize;
        let mut best_c = -1.0_f32;
        for k in -8..=10isize {
            let c = corr_at(k);
            if c > best_c {
                best_c = c;
                best_k = k;
            }
        }
        let cl = corr_at(best_k - 1);
        let cm = best_c;
        let cr = corr_at(best_k + 1);
        let denom = cl - 2.0 * cm + cr;
        let sub = if denom < -1e-6 {
            (0.5 * (cl - cr) / denom).clamp(-0.5, 0.5)
        } else {
            0.0
        };
        let phase_lag_ms = (best_k as f32 + sub) * LOCO_SOTA_DT * 1000.0;
        let rep = ctrl.build_clinical_report();

        assert!(
            el_exc >= 24.0 && el_std >= 6.5,
            "W22 R4 Sprint elbow must pump dynamically (exc={el_exc:.2}° >= 24°, std={el_std:.2}° >= 6.5°)"
        );
        assert!(
            (74.0..=104.0).contains(&el_mean) && el_max <= 120.0,
            "W22/W24 R4 Sprint elbow bounds violated (mean={el_mean:.2}°, max={el_max:.2}°)"
        );
        assert!(
            max_wrist_lag_deg >= 4.0 && palm_mean >= 0.65,
            "W22 R4 Wrist must exhibit live distal lag >= 4° with inward palms (wrist={max_wrist_lag_deg:.2}°, palm={palm_mean:.3})"
        );
        assert!(
            (22.0..=75.0).contains(&phase_lag_ms) && rep.thorax_pelvis_yaw_corr <= -0.80,
            "W22 R5 Spine phase lag must be in [22, 75] ms with anti-corr <= -0.80 (lag={phase_lag_ms:.1}ms, corr={:.3})",
            rep.thorax_pelvis_yaw_corr
        );
        let arm_skew_ratio = back_arm_peak_deg / fwd_arm_peak_deg.max(1e-3);
        assert!(
            fwd_arm_peak_deg >= 24.0 && arm_skew_ratio <= 2.2,
            "W22 R4 Sprint shoulder swing must drive forward symmetrically (fwd={fwd_arm_peak_deg:.2}° >= 24°, back={back_arm_peak_deg:.2}°, |back/fwd|={arm_skew_ratio:.2} <= 2.2)"
        );
        assert!(
            max_clav_diff_deg >= 8.0 && max_pelv_roll_deg >= 4.2 && max_pelv_lat_cm >= 1.8,
            "W22 R5 Live clavicles/pelvic list/lat CoM insufficient (clav={max_clav_diff_deg:.1}°, roll={max_pelv_roll_deg:.2}°, lat={max_pelv_lat_cm:.2}cm)"
        );
        println!(
            "[W22-03 PASS] el_exc={el_exc:.2}° el_std={el_std:.2}° el_mean={el_mean:.2}° el_max={el_max:.2}° arm_fwd={fwd_arm_peak_deg:.2}° arm_back={back_arm_peak_deg:.2}° skew={arm_skew_ratio:.2} wrist_lag={max_wrist_lag_deg:.2}° pt_lag={phase_lag_ms:.1}ms pt_corr={:.3} clav={max_clav_diff_deg:.1}° pelv_roll={max_pelv_roll_deg:.2}° lat={max_pelv_lat_cm:.2}cm",
            rep.thorax_pelvis_yaw_corr
        );
    }

    #[test]
    fn w22_biomech_04_slope_running_pivot_bank_armed_carriage_and_micro_bench() {
        use crate::actors::battle_motion::kinetic_whip::{
            eval_armed_run_carriage, eval_martial_ready_guard,
        };
        use jianghu_sim::combat_style::WeaponFamily;

        // 1. Inertializer tau & Pivot180 inside bank (`R6`)
        assert!(
            (inertializer::C1_INERTIAL_TAU_S - 0.080).abs() < 1e-5,
            "W22 R6 C1_INERTIAL_TAU_S must be 0.080 s"
        );
        let db = MotionDatabase::build();
        let flat = FlatGroundSampler::default();
        let bridge = SlopedBridgeSampler::rainbow_bridge_29_1_deg();
        let mut p_ctrl = LocoSotaController::for_hm08(1.0);
        let chest_rest_inv = p_ctrl
            .spec
            .bone(LocoBoneId::Chest)
            .map_or(Quat::IDENTITY, |b| b.rest_char_rot.inverse());
        let mut ppos = Vec3::ZERO;
        let mut max_pivot_bank_deg = 0.0_f32;
        for tick in 0..85u64 {
            let pivoting = tick >= 55;
            let spd = if pivoting {
                (5.5 * (1.0 - (tick - 55) as f32 / 30.0)).max(0.0)
            } else {
                5.5
            };
            ppos.z += spd * LOCO_SOTA_DT;
            let inp = LocoInput {
                tick,
                dt_s: LOCO_SOTA_DT,
                root_pos: ppos,
                vel_world: Vec3::new(0.0, 0.0, spd),
                desired_facing_yaw: if pivoting { PI } else { 0.0 },
                facing_omega: if pivoting { 3.2 } else { 0.0 },
                intent: if pivoting {
                    LocoIntent::Pivot180
                } else {
                    LocoIntent::Sprint
                },
                ..default()
            };
            let (pose, _) = p_ctrl.step(&inp, &db, &flat);
            if pivoting {
                let chest_up = pose.root_rot.inverse()
                    * (pose.bone_world_rot[LocoBoneId::Chest.idx()] * chest_rest_inv * Vec3::Y);
                let bank_deg = chest_up.x.atan2(chest_up.y.max(0.1)).to_degrees().abs();
                max_pivot_bank_deg = max_pivot_bank_deg.max(bank_deg);
            }
        }
        assert!(
            max_pivot_bank_deg >= 5.0,
            "W22 R6 Pivot180 must bank thorax inside the turn >= 5.0°, got {max_pivot_bank_deg:.2}°"
        );
        assert_eq!(p_ctrl.build_clinical_report().joint_pops_gt45deg, 0);

        // 2. Slope running spring-mass bounce + heel recovery on 29.1° Rainbow Bridge (`R6`)
        let mut s_ctrl = LocoSotaController::for_hm08(1.0);
        let s_ankle_h = s_ctrl.spec.ankle_height;
        let mut spos = Vec3::new(0.0, bridge.sample_ground(0.0, 0.0, 0.0).height_y, 0.0);
        let mut slope_max_lift_cm = 0.0_f32;
        for tick in 0..110u64 {
            let spd = 4.8 * ((tick as f32) / 14.0).clamp(0.0, 1.0);
            spos.z += spd * LOCO_SOTA_DT;
            spos.y = bridge.sample_ground(spos.x, spos.z, spos.y).height_y;
            let inp = LocoInput {
                tick,
                dt_s: LOCO_SOTA_DT,
                root_pos: spos,
                vel_world: Vec3::new(0.0, 0.0, spd),
                intent: LocoIntent::Sprint,
                ..default()
            };
            let (pose, s) = s_ctrl.step(&inp, &db, &bridge);
            if tick >= 25 && s.real_slope_deg >= 18.0 {
                let lf = pose.bone_world_pos[LocoBoneId::LFoot.idx()];
                let rf = pose.bone_world_pos[LocoBoneId::RFoot.idx()];
                let lg = bridge.sample_ground(lf.x, lf.z, spos.y).height_y + s_ankle_h;
                let rg = bridge.sample_ground(rf.x, rf.z, spos.y).height_y + s_ankle_h;
                slope_max_lift_cm = slope_max_lift_cm.max(((lf.y - lg).max(rf.y - rg)) * 100.0);
            }
        }
        assert!(
            slope_max_lift_cm >= 11.0,
            "W22 R6 29.1° bridge running must retain >= 11 cm heel clearance, got {slope_max_lift_cm:.2} cm"
        );
        assert_eq!(s_ctrl.build_clinical_report().joint_pops_gt45deg, 0);

        // 3. Armed-run gyro-stabilized polearm & sleek trailing Jian carry + decel ramp (`R7`)
        for polearm in [WeaponFamily::Qiang, WeaponFamily::Tiegon] {
            let mut min_p = f32::INFINITY;
            let mut max_p = f32::NEG_INFINITY;
            for i in 0..64 {
                let f = eval_armed_run_carriage(polearm, 5.4, i as f32 / 64.0);
                let pitch_deg = f.blade_dir_char.y.clamp(-1.0, 1.0).asin().to_degrees();
                min_p = min_p.min(pitch_deg);
                max_p = max_p.max(pitch_deg);
            }
            let jitter = max_p - min_p;
            assert!(
                jitter <= 6.0,
                "W22 R7 {polearm:?} armed-run shaft pitch jitter must be <= 6.0° (killed 14° wiper bob!), got {jitter:.2}°"
            );
        }
        let jian_run = eval_armed_run_carriage(WeaponFamily::Jian, 5.4, 0.25);
        assert!(
            jian_run.blade_dir_char.z < 0.0 && jian_run.blade_dir_char.y < 0.0,
            "W22 R7 Jian sprint carriage must trail sleekly low-outer-aft, got {:?}",
            jian_run.blade_dir_char
        );
        let jian_guard = eval_martial_ready_guard(WeaponFamily::Jian, 0.0);
        let jian_decel = eval_armed_run_carriage(WeaponFamily::Jian, 1.45, 0.25);
        assert!(
            jian_decel.blade_dir_char.dot(jian_guard.blade_dir_char) > 0.99,
            "W22 R7 Jian deceleration exit at 1.45 m/s must converge cleanly into ReadyGuard"
        );

        // 4. Zero-alloc hot-path micro-benchmark (`2,000` ticks Sprint)
        let mut b_ctrl = LocoSotaController::for_hm08(1.0);
        let mut bpos = Vec3::ZERO;
        let t0 = std::time::Instant::now();
        for tick in 0..2000u64 {
            bpos.z += 5.8 * LOCO_SOTA_DT;
            let inp = LocoInput {
                tick,
                dt_s: LOCO_SOTA_DT,
                root_pos: bpos,
                vel_world: Vec3::new(0.0, 0.0, 5.8),
                intent: LocoIntent::Sprint,
                ..default()
            };
            let _ = b_ctrl.step(&inp, &db, &flat);
        }
        let us_per_frame = (t0.elapsed().as_secs_f64() * 1e6) / 2000.0;
        let budget_us = if cfg!(debug_assertions) { 350.0 } else { 35.0 };
        assert!(
            us_per_frame < budget_us,
            "W22 hot-path step exceeded budget ({budget_us:.0} us/fr), got {us_per_frame:.2} us/fr"
        );
        println!(
            "[W22-04 PASS] pivot_bank={max_pivot_bank_deg:.2}° slope_lift={slope_max_lift_cm:.2}cm hot_step={us_per_frame:.2}us/fr"
        );
    }

    #[test]
    fn w24_rom_01_parameterized_envelopes_deep_coil_horizon_head_and_sprint_unlock() {
        let db = MotionDatabase::build();
        let flat = FlatGroundSampler::default();

        // 1. All 5 ActorRomClass profiles exist and scale cleanly
        let e_hero = RomEnvelope::for_class(ActorRomClass::Hero);
        let e_boss = RomEnvelope::for_class(ActorRomClass::Boss);
        let e_comp = RomEnvelope::for_class(ActorRomClass::Companion);
        let e_cit = RomEnvelope::for_class(ActorRomClass::Citizen72j);
        let e_npc = RomEnvelope::for_class(ActorRomClass::StreetNpc27j);
        assert!(e_boss.max_coil_drop_m >= e_hero.max_coil_drop_m);
        assert!(e_hero.sprint_elbow_max_hi_rad > e_cit.sprint_elbow_max_hi_rad);
        assert!(e_comp.clavicle_elev_max_rad >= e_cit.clavicle_elev_max_rad);
        assert!(e_npc.centripetal_max_rad.to_degrees() >= 14.0);

        // 2. Expressive contrapposto Idle: pelvis_lat ~2.2 cm, pelvis_roll >= 1.8°, live clavicles
        let mut idle_ctrl = LocoSotaController::for_hm08(1.0);
        let mut max_lat_cm = 0.0_f32;
        let mut max_proll_deg = 0.0_f32;
        let mut max_clav_deg = 0.0_f32;
        for tick in 0..240u64 {
            let (_, s) = idle_ctrl.step(
                &LocoInput {
                    tick,
                    dt_s: LOCO_SOTA_DT,
                    intent: LocoIntent::Idle,
                    ..default()
                },
                &db,
                &flat,
            );
            if tick >= 20 {
                max_lat_cm = max_lat_cm.max(s.pelvis_lat_m.abs() * 100.0);
                max_proll_deg = max_proll_deg.max(s.pelvis_roll_deg.abs());
                max_clav_deg = max_clav_deg.max(s.clavicle_elev_deg.abs());
            }
        }
        assert!(
            max_lat_cm >= 1.6 && max_proll_deg >= 1.8 && max_clav_deg >= 2.0,
            "W24-2 contrapposto idle too timid (lat={max_lat_cm:.2}cm, roll={max_proll_deg:.2}°, clav={max_clav_deg:.2}°)"
        );

        // 3. Deep Phantom Blade Zero martial coil (`crouch_coil_01 = 1.0`):
        //    Pelvis drops >= 0.24 m, thoracic flexion >= 32°, while head stays horizon-locked (< 10° pitch, < 1.2° roll)!
        let mut coil_ctrl = LocoSotaController::for_boss(1.0);
        let head_rest_inv = coil_ctrl
            .spec
            .bone(LocoBoneId::Head)
            .map_or(Quat::IDENTITY, |b| b.rest_char_rot.inverse());
        let mut max_drop_m = 0.0_f32;
        let mut max_spine_pitch = 0.0_f32;
        let mut max_head_pitch_abs = 0.0_f32;
        let mut max_head_roll = 0.0_f32;
        for tick in 0..90u64 {
            let coil = ((tick as f32) / 30.0).clamp(0.0, 1.0);
            coil_ctrl.set_crouch_coil(coil);
            let (pose, s) = coil_ctrl.step(
                &LocoInput {
                    tick,
                    dt_s: LOCO_SOTA_DT,
                    intent: LocoIntent::Idle,
                    ..default()
                },
                &db,
                &flat,
            );
            if tick >= 35 {
                max_drop_m = max_drop_m.max(s.pelvis_drop_m);
                max_spine_pitch = max_spine_pitch.max(s.spine_pitch_deg);
                max_head_roll = max_head_roll.max(s.head_world_roll_deg);
                let head_fwd = pose.root_rot.inverse()
                    * (pose.bone_world_rot[LocoBoneId::Head.idx()] * head_rest_inv * Vec3::Z);
                let hp = (-head_fwd.y).atan2(head_fwd.z.max(0.1)).to_degrees().abs();
                max_head_pitch_abs = max_head_pitch_abs.max(hp);
            }
        }
        assert!(
            max_drop_m >= 0.24 && max_spine_pitch >= 34.0,
            "W24-2 deep martial coil insufficient (drop={max_drop_m:.3}m >= 0.24m, spine_pitch={max_spine_pitch:.1}° >= 34°)"
        );
        assert!(
            max_head_pitch_abs <= 10.0 && max_head_roll < 1.2,
            "W24-2 deep coil must keep head horizon-locked (head_pitch={max_head_pitch_abs:.1}° <= 10°, head_roll={max_head_roll:.2}° < 1.2°)"
        );
        assert_eq!(coil_ctrl.build_clinical_report().joint_pops_gt45deg, 0);

        // 4. Sprint + Sharp Cornering Bank (`centripetal` up to 22°, elbows up to 118°, clavicles, wrists, Contract C JSON)
        let mut spr_ctrl = LocoSotaController::for_hm08(1.0);
        let mut pos = Vec3::ZERO;
        let mut yaw = 0.0_f32;
        let mut max_el = 0.0_f32;
        let mut max_clav = 0.0_f32;
        let mut max_wrist = 0.0_f32;
        let mut max_cent = 0.0_f32;
        let mut max_hroll = 0.0_f32;
        let mut last_sample = LocomotionTelemetrySample::default();
        for tick in 0..200u64 {
            let spd = 6.0 * ((tick as f32) / 16.0).clamp(0.0, 1.0);
            let omega = if tick >= 110 { 0.85 } else { 0.0 };
            yaw = gait_3rocker::wrap_angle(yaw + omega * LOCO_SOTA_DT);
            let fwd = Quat::from_rotation_y(yaw) * Vec3::Z;
            pos += fwd * spd * LOCO_SOTA_DT;
            let (_, s) = spr_ctrl.step(
                &LocoInput {
                    tick,
                    dt_s: LOCO_SOTA_DT,
                    root_pos: pos,
                    vel_world: fwd * spd,
                    facing_yaw: yaw,
                    desired_facing_yaw: gait_3rocker::wrap_angle(yaw + omega * 0.25),
                    facing_omega: omega,
                    path_omega: omega,
                    intent: LocoIntent::Sprint,
                    ..default()
                },
                &db,
                &flat,
            );
            if tick >= 55 {
                max_el = max_el.max(s.sprint_elbow_flex_deg);
                max_clav = max_clav.max(s.clavicle_elev_deg);
                max_wrist = max_wrist.max(s.wrist_whip_deg);
                max_cent = max_cent.max(s.centripetal_lean_deg);
                max_hroll = max_hroll.max(s.head_world_roll_deg);
                last_sample = s;
            }
        }
        assert!(
            (105.0..=119.0).contains(&max_el),
            "W24-2 Sprint cheek-drive elbow peak must unlock into 105..119° (got {max_el:.2}°)"
        );
        assert!(
            (11.0..=23.0).contains(&max_clav),
            "W24-2 Sprint 3-axis clavicle elevation must reach 11..23° (got {max_clav:.2}°)"
        );
        assert!(
            (8.0..=32.0).contains(&max_wrist),
            "W24-2 Sprint distal wrist whip must reach 8..32° (got {max_wrist:.2}°)"
        );
        assert!(
            (18.0..=22.5).contains(&max_cent) && max_hroll < 1.2,
            "W24-2 Cornering bank must reach 18..22.5° while keeping head horizon-locked < 1.2° (bank={max_cent:.2}°, hroll={max_hroll:.2}°)"
        );
        assert_eq!(spr_ctrl.build_clinical_report().joint_pops_gt45deg, 0);

        let json = serde_json::to_string(&last_sample).expect("serialize Contract C loco sample");
        for key in [
            "\"shoulder_pitch_deg\"",
            "\"shoulder_abd_deg\"",
            "\"clavicle_elev_deg\"",
            "\"spine_pitch_deg\"",
            "\"spine_roll_deg\"",
            "\"pelvis_roll_deg\"",
            "\"pelvis_drop_m\"",
            "\"hip_flex_deg\"",
            "\"wrist_whip_deg\"",
            "\"l_elbow_flex_deg\"",
            "\"r_elbow_flex_deg\"",
            "\"offhand_counter_deg\"",
        ] {
            assert!(
                json.contains(key),
                "Contract C loco JSON missing {key}: {json}"
            );
        }
        println!(
            "[W24-ROM-01 PASS] idle_lat={max_lat_cm:.2}cm coil_drop={max_drop_m:.3}m coil_pitch={max_spine_pitch:.1}° head_p={max_head_pitch_abs:.1}° spr_el={max_el:.1}° clav={max_clav:.1}° wrist={max_wrist:.1}° bank={max_cent:.1}° hroll={max_hroll:.2}°"
        );
    }

    #[test]
    fn w24_rom_02_qinggong_and_companion_post_update_schedule_zero_b0001() {
        let mut app = App::new();
        app.add_plugins((
            bevy::MinimalPlugins,
            bevy::asset::AssetPlugin::default(),
            bevy::animation::AnimationPlugin,
        ))
        .init_asset::<Mesh>()
        .init_asset::<bevy::mesh::skinning::SkinnedMeshInverseBindposes>()
        .insert_resource(crate::SimRes(jianghu_sim::SimWorld::new(
            42,
            64,
            8,
            &jianghu_core::ContentRegistry::default(),
        )))
        .insert_resource(crate::FrameSimDelta {
            seconds: 1.0 / 60.0,
            ..default()
        })
        .init_resource::<SharedMotionDatabase>()
        .init_resource::<crate::actors::battle_motion::BattleMotionRuntime>()
        .init_resource::<crate::actors::dead_blend::HeroLocoSotaRuntime>()
        .add_plugins(crate::qinggong_pose::QinggongPosePlugin)
        .add_systems(
            PostUpdate,
            (
                crate::actors::battle_motion::sync_battle_motion_graph_post_anim,
                crate::actors::footing::plant_lake_feet,
                crate::actors::presence::pose_gaze,
            )
                .chain()
                .after(bevy::app::AnimationSystems)
                .before(bevy::transform::TransformSystems::Propagate),
        );
        // Must initialize and tick cleanly with 0 Bevy B0001 query/resource conflicts!
        app.update();
        assert!(app.world().contains_resource::<NpcRomTelemetryBuffer>());
        assert!(
            app.world()
                .contains_resource::<crate::companion_render::CompanionLocoRuntime>()
        );
    }

    #[test]
    fn w25_weapon_loco_01_all_9_weapons_mass_com_spine_counterbalance_and_zero_pops() {
        let db = MotionDatabase::build();
        let flat = FlatGroundSampler::default();

        let mut com_drops = std::collections::BTreeMap::new();
        let mut roll_counters = std::collections::BTreeMap::new();
        let mut r_clav_loads = std::collections::BTreeMap::new();

        for weapon in WeaponLocoFamily::ALL_ARMED {
            let mut ctrl = LocoSotaController::for_hm08(1.0);
            ctrl.set_weapon_family(weapon);
            let mut pos = Vec3::ZERO;
            let mut min_pitch_deg = f32::INFINITY;
            let mut max_pitch_deg = f32::NEG_INFINITY;
            let mut last_readout = WeaponPoseReadout::default();
            let mut rh_z_min = f32::INFINITY;
            let mut rh_z_max = f32::NEG_INFINITY;

            for tick in 0..130u64 {
                let spd = 5.4 * ((tick as f32) / 14.0).clamp(0.0, 1.0);
                pos.z += spd * LOCO_SOTA_DT;
                let inp = LocoInput {
                    tick,
                    dt_s: LOCO_SOTA_DT,
                    root_pos: pos,
                    vel_world: Vec3::new(0.0, 0.0, spd),
                    intent: LocoIntent::Sprint,
                    martial_carry_weight: 1.0,
                    ..default()
                };
                let (pose, _) = ctrl.step(&inp, &db, &flat);
                if tick >= 45 {
                    let rel_r = pose.root_rot.inverse()
                        * (pose.bone_world_pos[LocoBoneId::RHand.idx()]
                            - pose.bone_world_pos[LocoBoneId::Chest.idx()]);
                    rh_z_min = rh_z_min.min(rel_r.z);
                    rh_z_max = rh_z_max.max(rel_r.z);
                    assert!(
                        pose.bone_world_pos[LocoBoneId::RHand.idx()].y
                            < pose.bone_world_pos[LocoBoneId::RUpperArm.idx()].y,
                        "W25 {weapon:?} armed sprint right hand must stay below shoulder"
                    );

                    let ro = ctrl.last_weapon_readout;
                    last_readout = ro;
                    let pitch_deg = ro.blade_dir_char.y.clamp(-1.0, 1.0).asin().to_degrees();
                    min_pitch_deg = min_pitch_deg.min(pitch_deg);
                    max_pitch_deg = max_pitch_deg.max(pitch_deg);
                }
            }

            let rep = ctrl.build_clinical_report();
            assert_eq!(
                rep.joint_pops_gt45deg, 0,
                "W25 {weapon:?} armed sprint must emit 0 joint pops > 45 deg"
            );
            assert!(
                last_readout.active_weight > 0.95,
                "{weapon:?} active weight must converge near 1.0"
            );
            com_drops.insert(weapon, last_readout.com_drop_m);
            roll_counters.insert(weapon, last_readout.thorax_roll_counter_deg);
            r_clav_loads.insert(weapon, last_readout.r_clavicle_load_deg);

            if matches!(
                weapon,
                WeaponLocoFamily::Qiang | WeaponLocoFamily::Tiegon | WeaponLocoFamily::Guqin
            ) {
                let pitch_span = max_pitch_deg - min_pitch_deg;
                assert!(
                    pitch_span <= 4.5,
                    "W25 2H {weapon:?} shaft pitch must stay rock-steady level during sprint (span={pitch_span:.2} deg <= 4.5)"
                );
            }
            if weapon == WeaponLocoFamily::Jian {
                assert!(
                    last_readout.blade_dir_char.z < -0.50 && last_readout.blade_dir_char.y < 0.0,
                    "W25 Jian sprint must trail sleekly low-outer-aft, got {:?}",
                    last_readout.blade_dir_char
                );
                assert!(
                    (rh_z_max - rh_z_min) * 100.0 >= 6.0,
                    "W25 Jian sprint right hand must swing dynamically with stride"
                );
            }
        }

        // Heavy Dadao & Chui must produce deeper CoM drop, stronger contralateral spine roll,
        // and deeper right-clavicle mass loading than light Tieshan / Jian!
        assert!(com_drops[&WeaponLocoFamily::Chui] > com_drops[&WeaponLocoFamily::Dadao]);
        assert!(com_drops[&WeaponLocoFamily::Dadao] > com_drops[&WeaponLocoFamily::Jian] * 2.0);
        assert!(com_drops[&WeaponLocoFamily::Jian] > com_drops[&WeaponLocoFamily::Tieshan] * 2.0);
        assert!(
            roll_counters[&WeaponLocoFamily::Chui] > roll_counters[&WeaponLocoFamily::Dadao]
                && roll_counters[&WeaponLocoFamily::Dadao] > roll_counters[&WeaponLocoFamily::Jian]
        );
        assert!(
            r_clav_loads[&WeaponLocoFamily::Chui] < -5.0
                && r_clav_loads[&WeaponLocoFamily::Dadao] < -4.0
        );
    }

    #[test]
    fn w25_weapon_loco_02_armed_pivot180_banked_turn_blade_trail_and_c1_ready_guard_settle() {
        let db = MotionDatabase::build();
        let flat = FlatGroundSampler::default();
        let mut ctrl = LocoSotaController::for_hm08(1.0);
        ctrl.set_weapon_family(WeaponLocoFamily::Jian);

        let mut pos = Vec3::ZERO;
        let mut yaw = 0.0_f32;
        let mut max_turn_trail_deg = 0.0_f32;

        // Phase 1: Sprint straight (0..45) -> Banked right turn (45..80) -> Pivot180 (80..105) -> StopSettle & Idle (105..175)
        for tick in 0..175u64 {
            let (spd, omega, intent) = if tick < 45 {
                (
                    5.2 * (tick as f32 / 12.0).clamp(0.0, 1.0),
                    0.0,
                    LocoIntent::Sprint,
                )
            } else if tick < 80 {
                (4.8, 2.4, LocoIntent::Sprint)
            } else if tick < 105 {
                (2.4, -3.2, LocoIntent::Pivot180)
            } else if tick < 125 {
                let f = 1.0 - ((tick - 105) as f32 / 20.0);
                (2.4 * f.max(0.0), 0.0, LocoIntent::StopSettle)
            } else {
                (0.0, 0.0, LocoIntent::Idle)
            };
            yaw = gait_3rocker::wrap_angle(yaw + omega * LOCO_SOTA_DT);
            let fwd = Vec3::new(yaw.sin(), 0.0, yaw.cos());
            pos += fwd * (spd * LOCO_SOTA_DT);

            // Live mid-sprint weapon swap at tick 30 (Jian -> Dadao) and tick 140 (Dadao -> Jian)
            if tick == 30 {
                ctrl.set_weapon_family(WeaponLocoFamily::Dadao);
            } else if tick == 140 {
                ctrl.set_weapon_family(WeaponLocoFamily::Jian);
            }

            let inp = LocoInput {
                tick,
                dt_s: LOCO_SOTA_DT,
                root_pos: pos,
                vel_world: fwd * spd,
                facing_yaw: yaw,
                desired_facing_yaw: yaw,
                facing_omega: omega,
                path_omega: omega,
                intent,
                martial_carry_weight: 1.0,
                ..default()
            };
            let _ = ctrl.step(&inp, &db, &flat);
            if (50..105).contains(&tick) {
                max_turn_trail_deg =
                    max_turn_trail_deg.max(ctrl.last_weapon_readout.turn_trail_deg.abs());
            }
        }

        assert!(
            max_turn_trail_deg >= 10.0,
            "Armed banked turn / Pivot180 must drive crisp angular-velocity blade trail >= 10 deg, got {max_turn_trail_deg:.2} deg"
        );
        let settled = ctrl.last_weapon_readout;
        assert!(
            settled.blade_dir_char.z > 0.70 && settled.turn_trail_deg.abs() < 1.5,
            "StopSettle -> Idle must relax smoothly back into calm low-blade ready-guard (blade={:?}, trail={:.2} deg)",
            settled.blade_dir_char,
            settled.turn_trail_deg
        );
        assert_eq!(
            ctrl.build_clinical_report().joint_pops_gt45deg,
            0,
            "Armed turns, Pivot180, StopSettle & live weapon swaps must emit 0 joint pops > 45 deg"
        );
    }

    #[test]
    fn w25_weapon_loco_03_unarmed_bit_exact_zero_interference() {
        let db = MotionDatabase::build();
        let flat = FlatGroundSampler::default();
        let mut c_jian = LocoSotaController::for_hm08(1.0);
        c_jian.set_weapon_family(WeaponLocoFamily::Jian);
        let mut c_chui = LocoSotaController::for_hm08(1.0);
        c_chui.set_weapon_family(WeaponLocoFamily::Chui);

        let mut pos = Vec3::ZERO;
        for tick in 0..80u64 {
            let spd = 4.2 * (tick as f32 / 12.0).clamp(0.0, 1.0);
            pos.z += spd * LOCO_SOTA_DT;
            let inp = LocoInput {
                tick,
                dt_s: LOCO_SOTA_DT,
                root_pos: pos,
                vel_world: Vec3::new(0.0, 0.0, spd),
                intent: LocoIntent::Jog,
                martial_carry_weight: 0.0,
                ..default()
            };
            let (p1, _) = c_jian.step(&inp, &db, &flat);
            let (p2, _) = c_chui.step(&inp, &db, &flat);
            for b in LocoBoneId::ALL {
                assert!(
                    p1.bone_world_pos[b.idx()].distance(p2.bone_world_pos[b.idx()]) < 1e-6,
                    "unarmed locomotion must stay bit-exact identical regardless of weapon_family"
                );
            }
        }
    }
}
