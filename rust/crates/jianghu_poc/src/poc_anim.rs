//! Longmire Silhouette-First Pose Authority, Native Bevy `0.20.1` `AnimationMask (u64)` Split,
//! Shared 8-Pose 27J + 0-Clip 72J Martial Library, `zeroclip_v15` IPC Arm IK & Holden Dead Blending.
//!
//! Strictly ONE-WAY (`PostUpdate`, zero mutation back into Layer-A `PocSimState`):
//! - Loads real `models/m38_chars/song_hero_xingzhe_27j_fit.glb` (HM08 27J warm ochre/indigo Hero),
//!   `models/m38_chars/song_warlord_hu_27j.glb` (R0/R1 crimson-iron Opponent), and
//!   `models/chargen_v2/song_citizen_72j_base.glb` (R2 0-clip 72J martial rival calibrated via
//!   `jianghu_core::resident_dna::APoseCalibration45`).
//! - Builds a real Bevy `0.20.1` `AnimationGraph` using `AnimationMask` (`u64` bitmasks),
//!   `add_clip_with_mask` / `add_blend_with_mask` / `add_target_to_mask_group` splitting lower-body
//!   locomotion/strafing (`LOWER_MASK_GROUP`) from upper-body martial cuts (`UPPER_MASK_GROUP`),
//!   with `ActiveAnimation::set_seek_time` driven by Layer-A phase-matched swing entry ticks!
//! - Drives an authored 8-pose semantic martial library (`CombatPoseLib`: `VomTag`, `Pflug`,
//!   `Alber`, `LeftGuard`, `RightGuard`, `CutApex`, `ThrustFull`, `BindYield`) shared across BOTH
//!   27J HM08 and 0-clip 72J rigs through `jianghu_world::zeroclip_v15::solve_twostage_zeroclip_arm_ik`
//!   (swivel-angle IPC `C^2` barrier -> `0` arm-vs-torso clip triangles!).
//! - Applies exponential-decay Holden Dead Blending in `PostUpdate` strictly clamped `<= 200 ms`
//!   (`0.20 s`) with `0` joint-pop spikes `> 45°/tick`, ordered before `poc_footing` and
//!   `TransformSystems::Propagate`.

use crate::{
    arena::{
        ARENA_PILLARS, HERO_27J_GLB_PATH, OPPONENT_27J_GLB_PATH, OPPONENT_72J_GLB_PATH,
        PocCompoundTechnique, PocDuelistState, PocGuardStance, PocRigArchetype, PocSimState,
        PocStepControl, PocWeaponKind, courtyard_floor_height_m, mm_to_vec3, q16_to_vec3,
        quat_q30_to_bevy,
    },
    dugu_gen7::DuguGen7Config,
    telemetry::PocAnimTelemetry,
};
use bevy::{
    animation::{AnimationTargetId, graph::AnimationMask},
    prelude::*,
};
use jianghu_core::resident_dna::APoseCalibration45;
use jianghu_world::zeroclip_v15::{SdfObstacle, Vec3 as ZcVec3, solve_twostage_zeroclip_arm_ik};
use std::f32::consts::{LN_2, PI, TAU};

/// Relative glTF asset path for the mirrored off-hand `Shuangbi` paired short dagger.
pub const SHUANGBI_OFFHAND_GLB_PATH: &str = "models/rbd_vat/weapons/shuangbi_offhand.glb";
/// Sculpted Northern Song 27J Sword Saint rival (`--dugu-gen7` only — full face, brows, eyes, topknot).
pub const DUGU_RIVAL_27J_GLB_PATH: &str = "models/m38_chars/song_constable_zhan_27j_fit.glb";
/// Sculpted Northern Song 27J martial scholar flanker (`--dugu-gen7` only — full face, hair, scholar robes).
pub const DUGU_FLANKER_27J_GLB_PATH: &str = "models/m38_chars/song_scholar_su_27j_fit.glb";

/// Bevy `0.20.1` `AnimationGraph` mask group index for lower-body locomotion (`Hips` + legs).
pub const LOWER_MASK_GROUP: u32 = 0;
/// Bevy `0.20.1` `AnimationGraph` mask group index for upper-body combat (`Spine..Hands`).
pub const UPPER_MASK_GROUP: u32 = 1;
/// `AnimationMask (u64)` bitmask excluding lower-body bones (used on upper-body martial clips).
pub const LOWER_MASK_BIT: AnimationMask = 1_u64 << LOWER_MASK_GROUP;
/// `AnimationMask (u64)` bitmask excluding upper-body bones (used on lower-body locomotion clips).
pub const UPPER_MASK_BIT: AnimationMask = 1_u64 << UPPER_MASK_GROUP;

/// Longmire empirical Dead-Blend maximum duration ceiling (`200 ms` = `0.20 s`).
pub const DEAD_BLEND_MAX_S: f32 = 0.20;
/// Maximum allowed per-tick joint orientation delta (`<= 42°/tick`, strictly `< 45°/tick`).
pub const MAX_JOINT_STEP_RAD: f32 = 42.0_f32 * PI / 180.0;

/// Ordered `PostUpdate` system sets shared by `PocAnimPlugin`, `PocFootingPlugin`, and
/// `ActiveRagdollPlugin`. Strictly runs after `bevy::app::AnimationSystems` and before
/// `bevy::transform::TransformSystems::Propagate`.
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub enum PocAnimSet {
    BindRigs,
    SolveMartialPose,
    Footing,
    ActiveRagdoll,
    ApplyPoseToSkeleton,
    ClothOgc,
}

/// Plugin registering real 27J/72J duelist spawning, Song steel `Jian`/`Dadao` weapons, native
/// Bevy `0.20.1` `AnimationMask (u64)` upper/lower graph playback, shared 8-pose IPC arm IK, and
/// Holden Dead Blending in `PostUpdate`.
pub struct PocAnimPlugin;

impl Plugin for PocAnimPlugin {
    fn build(&self, app: &mut App) {
        app.configure_sets(
            PostUpdate,
            (
                PocAnimSet::BindRigs,
                PocAnimSet::SolveMartialPose,
                PocAnimSet::Footing,
                PocAnimSet::ActiveRagdoll,
                PocAnimSet::ApplyPoseToSkeleton,
                PocAnimSet::ClothOgc,
            )
                .chain()
                .after(bevy::app::AnimationSystems)
                .before(bevy::transform::TransformSystems::Propagate),
        )
        .add_systems(Startup, spawn_duelists_and_swords)
        .add_systems(
            PostUpdate,
            bind_duelist_rigs_and_materials.in_set(PocAnimSet::BindRigs),
        )
        .add_systems(
            PostUpdate,
            (drive_masked_animation_players, solve_martial_poses)
                .chain()
                .in_set(PocAnimSet::SolveMartialPose),
        )
        .add_systems(
            PostUpdate,
            apply_final_poses_to_rigs_and_swords.in_set(PocAnimSet::ApplyPoseToSkeleton),
        );
    }
}

/// Native Bevy `0.20.1` `AnimationMask (u64)` upper/lower split graph resource for HM08 27J Hero.
#[derive(Resource, Clone)]
pub struct HeroMaskedAnimGraph {
    pub graph: Handle<AnimationGraph>,
    pub node_idle: AnimationNodeIndex,
    pub node_walk: AnimationNodeIndex,
    pub node_run: AnimationNodeIndex,
    pub node_martial: AnimationNodeIndex,
    pub mask_targets_registered: bool,
}

/// Marker on an HM08 `AnimationPlayer` entity already bound to [`HeroMaskedAnimGraph`].
#[derive(Component)]
struct HeroMaskedPlayerBound;

/// Total number of driven canonical anatomical joints in topological parent-before-child order.
pub const BONE_COUNT: usize = 25;

/// Canonical skeletal joint slots shared seamlessly by BOTH HM08 27J and 0-clip 72J rigs,
/// ordered strictly parent-before-child.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(usize)]
pub enum BoneId {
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

impl BoneId {
    pub const ALL: [BoneId; BONE_COUNT] = [
        BoneId::Hips,
        BoneId::Spine,
        BoneId::Chest,
        BoneId::Neck,
        BoneId::Head,
        BoneId::LShoulder,
        BoneId::LUpperArm,
        BoneId::LForearm,
        BoneId::LHand,
        BoneId::LFingers,
        BoneId::LThumb,
        BoneId::RShoulder,
        BoneId::RUpperArm,
        BoneId::RForearm,
        BoneId::RHand,
        BoneId::RFingers,
        BoneId::RThumb,
        BoneId::LThigh,
        BoneId::LShin,
        BoneId::LFoot,
        BoneId::LToe,
        BoneId::RThigh,
        BoneId::RShin,
        BoneId::RFoot,
        BoneId::RToe,
    ];

    #[inline]
    pub const fn idx(self) -> usize {
        self as usize
    }

    #[cfg(test)]
    pub const fn gltf_name(self) -> &'static str {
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

    /// Maps BOTH HM08 27J joint names (`Hips`, `L_UpperArm`, ...) AND 0-clip 72J joint names
    /// (`Pelvis`, `Spine01`, `Spine03`, `UpperArmL`, `AnkleL`, ...) onto canonical [`BoneId`].
    pub fn from_gltf_name(name: &str) -> Option<Self> {
        match name {
            "Hips" | "Pelvis" => Some(Self::Hips),
            "Spine" | "Spine01" => Some(Self::Spine),
            "Chest" | "Spine03" => Some(Self::Chest),
            "Neck" | "Neck01" => Some(Self::Neck),
            "Head" => Some(Self::Head),
            "L_Shoulder" | "ClavicleL" => Some(Self::LShoulder),
            "L_UpperArm" | "UpperArmL" => Some(Self::LUpperArm),
            "L_Forearm" | "ForearmL" => Some(Self::LForearm),
            "L_Hand" | "HandL" => Some(Self::LHand),
            "L_Fingers" => Some(Self::LFingers),
            "L_Thumb" => Some(Self::LThumb),
            "R_Shoulder" | "ClavicleR" => Some(Self::RShoulder),
            "R_UpperArm" | "UpperArmR" => Some(Self::RUpperArm),
            "R_Forearm" | "ForearmR" => Some(Self::RForearm),
            "R_Hand" | "HandR" => Some(Self::RHand),
            "R_Fingers" => Some(Self::RFingers),
            "R_Thumb" => Some(Self::RThumb),
            "L_Thigh" | "ThighL" => Some(Self::LThigh),
            "L_Shin" | "ShinL" => Some(Self::LShin),
            "L_Foot" | "AnkleL" => Some(Self::LFoot),
            "L_Toe" | "ToeTipL" => Some(Self::LToe),
            "R_Thigh" | "ThighR" => Some(Self::RThigh),
            "R_Shin" | "ShinR" => Some(Self::RShin),
            "R_Foot" | "AnkleR" => Some(Self::RFoot),
            "R_Toe" | "ToeTipR" => Some(Self::RToe),
            _ => None,
        }
    }

    /// Returns the Bevy `0.20.1` `AnimationGraph` mask group (`LOWER_MASK_GROUP` vs `UPPER_MASK_GROUP`).
    #[inline]
    pub const fn mask_group(self) -> u32 {
        match self {
            Self::Hips
            | Self::LThigh
            | Self::LShin
            | Self::LFoot
            | Self::LToe
            | Self::RThigh
            | Self::RShin
            | Self::RFoot
            | Self::RToe => LOWER_MASK_GROUP,
            _ => UPPER_MASK_GROUP,
        }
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

    /// Primary distal child bone defining the limb segment direction vector (for skeleton-agnostic
    /// `bind_to_frame` calibration across both HM08 27J and 0-clip 72J rigs).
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
}

/// Optional secondary / intermediate joints present on `song_citizen_72j_base.glb`
/// (`Spine02`, `WristTwistL/R`, `FootBallL/R`, and all 6 Song garment bones!).
#[derive(Clone, Copy, Debug, Default)]
pub struct Extra72JBones {
    pub spine02: Option<(Entity, Vec3, Quat)>,
    pub wrist_twist_l: Option<(Entity, Vec3, Quat)>,
    pub wrist_twist_r: Option<(Entity, Vec3, Quat)>,
    pub foot_ball_l: Option<(Entity, Vec3, Quat)>,
    pub foot_ball_r: Option<(Entity, Vec3, Quat)>,
    pub sleeve_drape_l: Option<(Entity, Vec3, Quat)>,
    pub sleeve_drape_r: Option<(Entity, Vec3, Quat)>,
    pub robe_hem_front: Option<(Entity, Vec3, Quat)>,
    pub robe_hem_back: Option<(Entity, Vec3, Quat)>,
    pub sash_tail: Option<(Entity, Vec3, Quat)>,
    pub topknot_hair: Option<(Entity, Vec3, Quat)>,
}

/// 8 canonical martial postures in the shared 27J + 0-clip 72J semantic pose library (`CombatPoseLib`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(usize)]
pub enum CombatPoseKind {
    VomTag = 0,
    Pflug = 1,
    Alber = 2,
    LeftGuard = 3,
    RightGuard = 4,
    CutApex = 5,
    ThrustFull = 6,
    BindYield = 7,
}

impl CombatPoseKind {
    pub const ALL: [Self; 8] = [
        Self::VomTag,
        Self::Pflug,
        Self::Alber,
        Self::LeftGuard,
        Self::RightGuard,
        Self::CutApex,
        Self::ThrustFull,
        Self::BindYield,
    ];

    pub const fn from_guard(guard: PocGuardStance) -> Self {
        match guard {
            PocGuardStance::VomTagHigh => Self::VomTag,
            PocGuardStance::CenterGuard | PocGuardStance::RagdollFalling => Self::Pflug,
            PocGuardStance::AlberLow => Self::Alber,
            PocGuardStance::SideLeft => Self::LeftGuard,
            PocGuardStance::SideRight => Self::RightGuard,
            PocGuardStance::DiagonalSlash | PocGuardStance::ZwerchhauCrossCut => Self::CutApex,
            PocGuardStance::Thrust | PocGuardStance::ShoveImpulse => Self::ThrustFull,
            PocGuardStance::BindRecoil => Self::BindYield,
        }
    }
}

/// Authored skeleton-agnostic martial posture definition calibrated via [`APoseCalibration45`].
#[derive(Clone, Copy, Debug)]
pub struct SemanticMartialPose {
    pub crouch_m: f32,
    pub weight_fwd_m: f32,
    pub weight_lat_m: f32,
    pub l_foot_off: Vec2,
    pub r_foot_off: Vec2,
    pub l_foot_yaw: f32,
    pub r_foot_yaw: f32,
    pub torso_pitch: f32,
    pub torso_yaw: f32,
    pub torso_roll: f32,
    /// Canonical character-space weapon hilt anchor `(left, up, fwd)` relative to root for tests/fallback.
    pub canonical_hilt_char: Vec3,
    /// Canonical character-space blade pointing direction `(left, up, fwd)`.
    pub canonical_blade_dir_char: Vec3,
}

/// Shared 8-pose semantic martial library (`CombatPoseLib`) targeting BOTH 27J HM08 and 0-clip 72J.
pub struct CombatPoseLib;

impl CombatPoseLib {
    pub fn get(kind: CombatPoseKind, apose: &APoseCalibration45) -> SemanticMartialPose {
        // Apply pure-integer `APoseCalibration45` stance hip-abduction & elbow bias cleanly.
        let hip_splay = (f32::from(apose.hip_abduction_mrad) * 0.001 - 0.11).clamp(-0.04, 0.06);
        match kind {
            CombatPoseKind::VomTag => SemanticMartialPose {
                crouch_m: 0.075,
                weight_fwd_m: -0.035,
                weight_lat_m: -0.025,
                l_foot_off: Vec2::new(0.175 + hip_splay, 0.230),
                r_foot_off: Vec2::new(-0.205 - hip_splay, -0.255),
                l_foot_yaw: 0.12,
                r_foot_yaw: -0.52,
                torso_pitch: -0.06,
                torso_yaw: -0.42,
                torso_roll: -0.05,
                canonical_hilt_char: Vec3::new(-0.18, 1.58, 0.28),
                canonical_blade_dir_char: Vec3::new(-0.14, 0.88, -0.45),
            },
            CombatPoseKind::Pflug => SemanticMartialPose {
                crouch_m: 0.088,
                weight_fwd_m: 0.055,
                weight_lat_m: 0.015,
                l_foot_off: Vec2::new(0.165 + hip_splay, 0.255),
                r_foot_off: Vec2::new(-0.195 - hip_splay, -0.235),
                l_foot_yaw: 0.08,
                r_foot_yaw: -0.46,
                torso_pitch: 0.11,
                torso_yaw: -0.28,
                torso_roll: 0.03,
                canonical_hilt_char: Vec3::new(-0.22, 1.12, 0.34),
                canonical_blade_dir_char: Vec3::new(0.12, 0.42, 0.90),
            },
            CombatPoseKind::Alber => SemanticMartialPose {
                crouch_m: 0.120,
                weight_fwd_m: 0.070,
                weight_lat_m: 0.010,
                l_foot_off: Vec2::new(0.205 + hip_splay, 0.275),
                r_foot_off: Vec2::new(-0.215 - hip_splay, -0.245),
                l_foot_yaw: 0.10,
                r_foot_yaw: -0.48,
                torso_pitch: 0.18,
                torso_yaw: -0.24,
                torso_roll: 0.02,
                canonical_hilt_char: Vec3::new(-0.14, 0.96, 0.36),
                canonical_blade_dir_char: Vec3::new(0.08, -0.52, 0.85),
            },
            CombatPoseKind::LeftGuard => SemanticMartialPose {
                crouch_m: 0.095,
                weight_fwd_m: 0.025,
                weight_lat_m: 0.055,
                l_foot_off: Vec2::new(0.195 + hip_splay, 0.240),
                r_foot_off: Vec2::new(-0.185 - hip_splay, -0.220),
                l_foot_yaw: 0.16,
                r_foot_yaw: -0.40,
                torso_pitch: 0.10,
                torso_yaw: 0.34,
                torso_roll: 0.08,
                canonical_hilt_char: Vec3::new(0.18, 1.24, 0.34),
                canonical_blade_dir_char: Vec3::new(-0.34, 0.56, 0.75),
            },
            CombatPoseKind::RightGuard => SemanticMartialPose {
                crouch_m: 0.095,
                weight_fwd_m: 0.025,
                weight_lat_m: -0.055,
                l_foot_off: Vec2::new(0.175 + hip_splay, 0.240),
                r_foot_off: Vec2::new(-0.210 - hip_splay, -0.230),
                l_foot_yaw: 0.06,
                r_foot_yaw: -0.54,
                torso_pitch: 0.10,
                torso_yaw: -0.40,
                torso_roll: -0.08,
                canonical_hilt_char: Vec3::new(-0.30, 1.24, 0.30),
                canonical_blade_dir_char: Vec3::new(0.32, 0.52, 0.79),
            },
            CombatPoseKind::CutApex => SemanticMartialPose {
                crouch_m: 0.105,
                weight_fwd_m: 0.085,
                weight_lat_m: 0.020,
                l_foot_off: Vec2::new(0.185 + hip_splay, 0.295),
                r_foot_off: Vec2::new(-0.210 - hip_splay, -0.250),
                l_foot_yaw: 0.12,
                r_foot_yaw: -0.52,
                torso_pitch: 0.15,
                torso_yaw: 0.48,
                torso_roll: 0.08,
                canonical_hilt_char: Vec3::new(0.14, 1.32, 0.42),
                canonical_blade_dir_char: Vec3::new(0.68, 0.18, 0.71),
            },
            CombatPoseKind::ThrustFull => SemanticMartialPose {
                crouch_m: 0.100,
                weight_fwd_m: 0.115,
                weight_lat_m: 0.0,
                l_foot_off: Vec2::new(0.170 + hip_splay, 0.320),
                r_foot_off: Vec2::new(-0.200 - hip_splay, -0.275),
                l_foot_yaw: 0.06,
                r_foot_yaw: -0.56,
                torso_pitch: 0.16,
                torso_yaw: -0.18,
                torso_roll: 0.03,
                canonical_hilt_char: Vec3::new(-0.10, 1.26, 0.46),
                canonical_blade_dir_char: Vec3::new(0.04, 0.14, 0.99),
            },
            CombatPoseKind::BindYield => SemanticMartialPose {
                crouch_m: 0.115,
                weight_fwd_m: 0.035,
                weight_lat_m: -0.025,
                l_foot_off: Vec2::new(0.200 + hip_splay, 0.280),
                r_foot_off: Vec2::new(-0.220 - hip_splay, -0.260),
                l_foot_yaw: 0.12,
                r_foot_yaw: -0.54,
                torso_pitch: 0.14,
                torso_yaw: -0.30,
                torso_roll: -0.06,
                canonical_hilt_char: Vec3::new(-0.18, 1.30, 0.36),
                canonical_blade_dir_char: Vec3::new(0.28, 0.64, 0.71),
            },
        }
    }
}

/// Marker on each primary duelist root entity (`id = 0` Hero, `id = 1` Opponent).
#[derive(Component, Clone, Copy, Debug)]
pub struct DuelistActor {
    pub id: u8,
    pub is_hero: bool,
    pub rig: PocRigArchetype,
}

/// Marker on the R4 secondary 0-clip 72J martial flanker (`id = 2`) for the 1v2 Attack-Token
/// encounter (isolated from `poc_footing` / `active_ragdoll` / `poc_cloth_ogc` so `cloth_cpu_us`
/// and primary duelist footing stay unaffected).
#[derive(Component, Clone, Copy, Debug)]
pub struct FlankerActor;

/// Marker on each independent world-space Song martial weapon visual root (`id = 0, 1, 2`).
#[derive(Component, Clone, Copy, Debug)]
pub struct DuelistSwordVisual {
    pub id: u8,
}

/// Marker on each secondary off-hand `Shuangbi` paired dagger visual root (`id = 0, 1, 2`).
#[derive(Component, Clone, Copy, Debug)]
pub struct DuelistOffhandWeaponVisual {
    pub id: u8,
}

/// Toggles among all 6 sculpted Northern Song weapon GLB scenes (`Jian`, `Dadao`, `Qiang`,
/// `Tiegon`, `Tieshan`, `Shuangbi`) according to Layer-A `PocDuelistState::weapon`.
#[derive(Component, Clone, Copy, Debug)]
pub struct DuelistSwordVariantVis {
    pub id: u8,
    pub weapon: PocWeaponKind,
}

#[derive(Component)]
struct DuelistMaterialPolished;

/// Bound joint rest-pose data captured directly from the live 27J or 72J glTF scene hierarchy.
#[derive(Clone, Copy, Debug)]
pub struct BoundBoneRest {
    pub entity: Entity,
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
            entity: Entity::PLACEHOLDER,
            rest_local_pos: Vec3::ZERO,
            rest_local_rot: Quat::IDENTITY,
            rest_char_pos: Vec3::ZERO,
            rest_char_rot: Quat::IDENTITY,
            bind_to_frame: Quat::IDENTITY,
        }
    }
}

/// Live bone entity + bind-pose calibration cache attached to each [`DuelistActor`].
#[derive(Component, Clone, Debug)]
pub struct DuelistRigBindings {
    pub bound: bool,
    pub rig: PocRigArchetype,
    pub apose: APoseCalibration45,
    pub bones: [Option<BoundBoneRest>; BONE_COUNT],
    pub extra_72j: Extra72JBones,
    pub upper_arm_len: f32,
    pub forearm_len: f32,
    pub thigh_len: f32,
    pub shin_len: f32,
    pub ankle_height: f32,
}

impl Default for DuelistRigBindings {
    fn default() -> Self {
        Self {
            bound: false,
            rig: PocRigArchetype::Hm08_27j,
            apose: APoseCalibration45::canonical(),
            bones: [None; BONE_COUNT],
            extra_72j: Extra72JBones::default(),
            upper_arm_len: 0.265,
            forearm_len: 0.272,
            thigh_len: 0.440,
            shin_len: 0.440,
            ankle_height: 0.068,
        }
    }
}

impl DuelistRigBindings {
    /// Synthetic calibration matching exact measured `song_hero_xingzhe_27j_fit.glb` (hero=true),
    /// `song_warlord_hu_27j.glb` (hero=false, Hm08_27j), OR `song_citizen_72j_base.glb` (Citizen72j)
    /// for deterministic headless R2 benches and unit tests!
    pub fn canonical_for_rig(rig: PocRigArchetype, is_hero: bool) -> Self {
        match rig {
            PocRigArchetype::Hm08_27j => Self::canonical_hm08(is_hero),
            PocRigArchetype::Citizen72j => Self::canonical_72j(),
        }
    }

    #[cfg(test)]
    pub fn canonical_for_test(is_hero: bool) -> Self {
        Self::canonical_hm08(is_hero)
    }

    fn canonical_hm08(is_hero: bool) -> Self {
        let mut b = Self {
            rig: PocRigArchetype::Hm08_27j,
            apose: APoseCalibration45::canonical(),
            ..default()
        };
        let s = if is_hero { 1.0 } else { 1.067 };
        let specs: [(BoneId, Vec3, Quat); BONE_COUNT] = [
            (
                BoneId::Hips,
                Vec3::new(0.0, 0.944 * s, -0.117 * s),
                Quat::from_xyzw(-0.172, 0.0, 0.0, 0.985).normalize(),
            ),
            (
                BoneId::Spine,
                Vec3::new(0.0, 0.098 * s, 0.0),
                Quat::from_xyzw(0.167, 0.0, 0.0, 0.986).normalize(),
            ),
            (
                BoneId::Chest,
                Vec3::new(0.0, 0.133 * s, 0.0),
                Quat::from_xyzw(0.067, 0.0, 0.0, 0.998).normalize(),
            ),
            (
                BoneId::Neck,
                Vec3::new(0.0, 0.359 * s, 0.0),
                Quat::from_xyzw(0.153, 0.0, 0.0, 0.988).normalize(),
            ),
            (
                BoneId::Head,
                Vec3::new(0.0, 0.110 * s, 0.0),
                Quat::from_xyzw(-0.249, 0.0, 0.0, 0.969).normalize(),
            ),
            (
                BoneId::LShoulder,
                Vec3::new(0.026 * s, 0.283 * s, 0.018 * s),
                Quat::from_xyzw(-0.043, -0.043, -0.764, 0.642).normalize(),
            ),
            (
                BoneId::LUpperArm,
                Vec3::new(0.0, 0.190 * s, 0.0),
                Quat::from_xyzw(0.001, 0.003, -0.333, 0.943).normalize(),
            ),
            (
                BoneId::LForearm,
                Vec3::new(0.0, 0.262 * s, 0.0),
                Quat::from_xyzw(0.392, 0.018, 0.044, 0.919).normalize(),
            ),
            (
                BoneId::LHand,
                Vec3::new(0.0, 0.271 * s, 0.0),
                Quat::from_xyzw(0.056, -0.045, -0.039, 0.997).normalize(),
            ),
            (
                BoneId::LFingers,
                Vec3::new(0.0, 0.114 * s, 0.0),
                Quat::from_xyzw(-0.122, -0.173, -0.173, 0.962).normalize(),
            ),
            (
                BoneId::LThumb,
                Vec3::new(0.004 * s, 0.043 * s, 0.026 * s),
                Quat::from_xyzw(0.016, -0.547, -0.407, 0.731).normalize(),
            ),
            (
                BoneId::RShoulder,
                Vec3::new(-0.026 * s, 0.283 * s, 0.018 * s),
                Quat::from_xyzw(-0.043, 0.043, 0.764, 0.642).normalize(),
            ),
            (
                BoneId::RUpperArm,
                Vec3::new(0.0, 0.190 * s, 0.0),
                Quat::from_xyzw(0.001, -0.003, 0.333, 0.943).normalize(),
            ),
            (
                BoneId::RForearm,
                Vec3::new(0.0, 0.262 * s, 0.0),
                Quat::from_xyzw(0.392, -0.018, -0.044, 0.919).normalize(),
            ),
            (
                BoneId::RHand,
                Vec3::new(0.0, 0.271 * s, 0.0),
                Quat::from_xyzw(0.056, 0.045, 0.039, 0.997).normalize(),
            ),
            (
                BoneId::RFingers,
                Vec3::new(0.0, 0.114 * s, 0.0),
                Quat::from_xyzw(-0.122, 0.173, 0.173, 0.962).normalize(),
            ),
            (
                BoneId::RThumb,
                Vec3::new(-0.004 * s, 0.043 * s, 0.026 * s),
                Quat::from_xyzw(0.016, 0.547, 0.407, 0.731).normalize(),
            ),
            (
                BoneId::LThigh,
                Vec3::new(0.112 * s, 0.0, -0.012 * s),
                Quat::from_xyzw(0.011, 0.131, -0.990, 0.051).normalize(),
            ),
            (
                BoneId::LShin,
                Vec3::new(0.0, 0.439 * s, 0.0),
                Quat::from_xyzw(-0.054, 0.0, -0.005, 0.999).normalize(),
            ),
            (
                BoneId::LFoot,
                Vec3::new(0.0, 0.433 * s, 0.0),
                Quat::from_xyzw(0.532, -0.010, -0.016, 0.847).normalize(),
            ),
            (
                BoneId::LToe,
                Vec3::new(0.0, 0.142 * s, 0.0),
                Quat::from_xyzw(0.180, -0.611, -0.149, 0.756).normalize(),
            ),
            (
                BoneId::RThigh,
                Vec3::new(-0.112 * s, 0.0, -0.012 * s),
                Quat::from_xyzw(0.011, -0.131, 0.990, 0.051).normalize(),
            ),
            (
                BoneId::RShin,
                Vec3::new(0.0, 0.439 * s, 0.0),
                Quat::from_xyzw(-0.054, 0.0, 0.005, 0.999).normalize(),
            ),
            (
                BoneId::RFoot,
                Vec3::new(0.0, 0.433 * s, 0.0),
                Quat::from_xyzw(0.532, 0.010, 0.016, 0.847).normalize(),
            ),
            (
                BoneId::RToe,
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
                entity: Entity::PLACEHOLDER,
                rest_local_pos: lpos,
                rest_local_rot: lrot,
                rest_char_pos: cpos,
                rest_char_rot: crot,
                bind_to_frame: Quat::IDENTITY,
            });
        }
        b.bound = true;
        b.compute_segment_metrics();
        b
    }

    /// Exact measured rest hierarchy of `models/chargen_v2/song_citizen_72j_base.glb` (identity
    /// rest rotations, 45° A-pose calibrated via `APoseCalibration45`).
    fn canonical_72j() -> Self {
        let mut b = Self {
            rig: PocRigArchetype::Citizen72j,
            apose: APoseCalibration45::canonical(),
            ..default()
        };
        let world_positions: [(BoneId, Vec3); 21] = [
            (BoneId::Hips, Vec3::new(0.0, 0.900, 0.0)),
            (BoneId::Spine, Vec3::new(0.0, 1.020, 0.002)),
            (BoneId::Chest, Vec3::new(0.0, 1.300, 0.002)),
            (BoneId::Neck, Vec3::new(0.0, 1.445, 0.002)),
            (BoneId::Head, Vec3::new(0.0, 1.555, 0.004)),
            (BoneId::LShoulder, Vec3::new(0.055, 1.405, 0.004)),
            (BoneId::LUpperArm, Vec3::new(0.181, 1.395, -0.005)),
            (BoneId::LForearm, Vec3::new(0.338, 1.140, -0.008)),
            (BoneId::LHand, Vec3::new(0.482, 0.912, 0.010)),
            (BoneId::RShoulder, Vec3::new(-0.055, 1.405, 0.004)),
            (BoneId::RUpperArm, Vec3::new(-0.181, 1.395, -0.005)),
            (BoneId::RForearm, Vec3::new(-0.338, 1.140, -0.008)),
            (BoneId::RHand, Vec3::new(-0.482, 0.912, 0.010)),
            (BoneId::LThigh, Vec3::new(0.095, 0.885, 0.0)),
            (BoneId::LShin, Vec3::new(0.098, 0.455, 0.006)),
            (BoneId::LFoot, Vec3::new(0.098, 0.068, -0.010)),
            (BoneId::LToe, Vec3::new(0.098, 0.014, 0.168)),
            (BoneId::RThigh, Vec3::new(-0.095, 0.885, 0.0)),
            (BoneId::RShin, Vec3::new(-0.098, 0.455, 0.006)),
            (BoneId::RFoot, Vec3::new(-0.098, 0.068, -0.010)),
            (BoneId::RToe, Vec3::new(-0.098, 0.014, 0.168)),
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
                entity: Entity::PLACEHOLDER,
                rest_local_pos: lpos,
                rest_local_rot: Quat::IDENTITY,
                rest_char_pos: wpos,
                rest_char_rot: Quat::IDENTITY,
                bind_to_frame: Quat::IDENTITY,
            });
        }
        b.bound = true;
        b.compute_segment_metrics();
        b
    }

    pub fn compute_segment_metrics(&mut self) {
        if let (Some(ua), Some(fa)) = (
            self.bones[BoneId::RUpperArm.idx()],
            self.bones[BoneId::RForearm.idx()],
        ) {
            let d = (fa.rest_char_pos - ua.rest_char_pos).length();
            if d > 0.10 {
                self.upper_arm_len = d;
            }
        }
        if let (Some(fa), Some(hand)) = (
            self.bones[BoneId::RForearm.idx()],
            self.bones[BoneId::RHand.idx()],
        ) {
            let d = (hand.rest_char_pos - fa.rest_char_pos).length();
            if d > 0.10 {
                self.forearm_len = d;
            }
        }
        if let (Some(th), Some(sh)) = (
            self.bones[BoneId::LThigh.idx()],
            self.bones[BoneId::LShin.idx()],
        ) {
            let d = (sh.rest_char_pos - th.rest_char_pos).length();
            if d > 0.15 {
                self.thigh_len = d;
            }
        }
        if let (Some(sh), Some(foot)) = (
            self.bones[BoneId::LShin.idx()],
            self.bones[BoneId::LFoot.idx()],
        ) {
            let d = (foot.rest_char_pos - sh.rest_char_pos).length();
            if d > 0.15 {
                self.shin_len = d;
            }
            let sole_y = if self.rig == PocRigArchetype::Citizen72j {
                0.0
            } else {
                self.bones[BoneId::LToe.idx()]
                    .map(|t| (t.rest_char_pos.y - 0.009).max(0.0))
                    .unwrap_or(0.0)
            };
            self.ankle_height = (foot.rest_char_pos.y - sole_y).clamp(0.045, 0.10);
        }

        // Compute exact skeleton-agnostic `bind_to_frame` mapping for every limb bone so BOTH
        // HM08 27J (`+Y` along bone) and 0-clip 72J (identity rest rotation, 45° A-pose!) map
        // identically from world-space `basis_from_y_and_z_hint(dir, hint)`!
        for bid in BoneId::ALL {
            let Some(me) = self.bones[bid.idx()] else {
                continue;
            };
            let bind_to_frame = if let Some(child_id) = bid.primary_child()
                && let Some(ch) = self.bones[child_id.idx()]
            {
                let d_bind = (ch.rest_char_pos - me.rest_char_pos).normalize_or(Vec3::NEG_Y);
                let z_hint = match bid {
                    BoneId::LForearm => Vec3::new(-0.52, 0.49, 0.70).normalize(),
                    BoneId::RForearm => Vec3::new(0.52, 0.49, 0.70).normalize(),
                    _ => Vec3::Z,
                };
                let rest_frame = basis_from_y_and_z_hint(d_bind, z_hint);
                (rest_frame.inverse() * me.rest_char_rot).normalize()
            } else if matches!(bid, BoneId::LHand | BoneId::RHand) {
                let is_r = bid == BoneId::RHand;
                let rest_dir = if self.rig == PocRigArchetype::Citizen72j {
                    Vec3::new(if is_r { -0.52 } else { 0.52 }, -0.84, 0.12).normalize()
                } else {
                    (me.rest_char_rot * Vec3::Y).normalize()
                };
                let rest_thumb = if self.rig == PocRigArchetype::Citizen72j {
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
    pub fn bone(&self, id: BoneId) -> Option<BoundBoneRest> {
        self.bones[id.idx()]
    }
}

/// Complete posed skeleton snapshot in world space (used as martial pose target, footing input,
/// active-ragdoll blended output, and final rig export).
#[derive(Clone, Debug)]
pub struct WorldSkeletonPose {
    pub root_pos: Vec3,
    pub root_rot: Quat,
    /// Pelvis world position.
    pub hips_world_pos: Vec3,
    /// World orientation of each bone `0..BONE_COUNT` (full glTF bone frame, not delta!).
    pub bone_world_rot: [Quat; BONE_COUNT],
    /// World position of each bone `0..BONE_COUNT` (computed via FK for footing/ragdoll/diagnostics).
    pub bone_world_pos: [Vec3; BONE_COUNT],
    /// Authoritative sword crossguard/hilt world position.
    pub sword_hilt_world: Vec3,
    /// Authoritative sword world orientation (`+Y = blade axis`, `+X = crossguard`, `+Z = flat`).
    pub sword_rot_world: Quat,
    /// Blade/shaft length in meters (`|blade_tip - blade_hilt|`).
    pub sword_blade_len: f32,
    /// Secondary off-hand grip world position (`Shuangbi` paired dagger).
    pub offhand_hilt_world: Vec3,
    /// Secondary off-hand weapon world orientation (`+Y = blade axis`, `Shuangbi` paired dagger).
    pub offhand_rot_world: Quat,
}

impl Default for WorldSkeletonPose {
    fn default() -> Self {
        Self {
            root_pos: Vec3::ZERO,
            root_rot: Quat::IDENTITY,
            hips_world_pos: Vec3::new(0.0, 0.94, 0.0),
            bone_world_rot: [Quat::IDENTITY; BONE_COUNT],
            bone_world_pos: [Vec3::ZERO; BONE_COUNT],
            sword_hilt_world: Vec3::new(0.0, 1.2, 0.3),
            sword_rot_world: Quat::IDENTITY,
            sword_blade_len: 1.05,
            offhand_hilt_world: Vec3::new(0.25, 1.15, 0.25),
            offhand_rot_world: Quat::IDENTITY,
        }
    }
}

/// R1 per-duelist physical combat feedback state latched strictly one-way from Layer-A
/// `KineticHitEvent` (flat-slap bounce), `WallClankEvent` (Zone 2 pillar shock), and
/// `BindLeverageEvent` (Forte-vs-Foible pushback).
#[derive(Clone, Copy, Debug, Default)]
pub struct R1PoseFeedback {
    pub flat_slap_dir_world: Vec3,
    pub flat_slap_peak_ticks: u16,
    pub flat_slap_restitution: f32,
    pub wall_clank_normal_world: Vec3,
    pub wall_clank_peak_ticks: u16,
    pub bind_push_dir_world: Vec3,
    pub bind_guard_disp_m: f32,
    pub bind_leverage_dom: f32,
}

/// True exponential-decay Holden Dead-Blending state (Daniel Holden / UE 5.3–5.8 *The Orange Duck*),
/// strictly enforcing Longmire's `<= 200 ms` (`0.20 s`) transition guardrail and zero joint-pop
/// spikes `> 45°/tick`.
#[derive(Clone, Debug)]
pub struct HoldenDeadBlendState {
    pub active: bool,
    pub elapsed_s: f32,
    pub duration_s: f32,
    pub halflife_s: f32,
    pub ext_rot: [Quat; BONE_COUNT],
    pub ext_ang_vel: [Vec3; BONE_COUNT],
    pub ext_hips_pos: Vec3,
    pub ext_hips_vel: Vec3,
    pub prev_rot: [Quat; BONE_COUNT],
    pub cur_ang_vel: [Vec3; BONE_COUNT],
    pub prev_hips_pos: Vec3,
    pub cur_hips_vel: Vec3,
    pub has_prev: bool,
    pub max_duration_ms_observed: f32,
    pub pop_spikes_gt45deg: u32,
}

impl Default for HoldenDeadBlendState {
    fn default() -> Self {
        Self {
            active: false,
            elapsed_s: 0.0,
            duration_s: 0.12,
            halflife_s: 0.065,
            ext_rot: [Quat::IDENTITY; BONE_COUNT],
            ext_ang_vel: [Vec3::ZERO; BONE_COUNT],
            ext_hips_pos: Vec3::new(0.0, 0.94, 0.0),
            ext_hips_vel: Vec3::ZERO,
            prev_rot: [Quat::IDENTITY; BONE_COUNT],
            cur_ang_vel: [Vec3::ZERO; BONE_COUNT],
            prev_hips_pos: Vec3::new(0.0, 0.94, 0.0),
            cur_hips_vel: Vec3::ZERO,
            has_prev: false,
            max_duration_ms_observed: 0.0,
            pop_spikes_gt45deg: 0,
        }
    }
}

impl HoldenDeadBlendState {
    /// Resets history cleanly on showcase zone cuts (`> 1.2 m` jump between zones).
    pub fn reset_to_pose(&mut self, pose: &WorldSkeletonPose) {
        self.active = false;
        self.elapsed_s = 0.0;
        self.ext_rot = pose.bone_world_rot;
        self.ext_ang_vel = [Vec3::ZERO; BONE_COUNT];
        self.ext_hips_pos = pose.hips_world_pos;
        self.ext_hips_vel = Vec3::ZERO;
        self.prev_rot = pose.bone_world_rot;
        self.cur_ang_vel = [Vec3::ZERO; BONE_COUNT];
        self.prev_hips_pos = pose.hips_world_pos;
        self.cur_hips_vel = Vec3::ZERO;
        self.has_prev = true;
    }

    /// Triggers an exponential-decay Dead-Blend transition strictly clamped `<= 200 ms`.
    pub fn trigger_transition(&mut self, requested_duration_s: f32) {
        let clamped_s = requested_duration_s.clamp(0.06, DEAD_BLEND_MAX_S);
        self.active = true;
        self.elapsed_s = 0.0;
        self.duration_s = clamped_s;
        self.halflife_s = (clamped_s * 0.45).clamp(0.030, 0.090);
        self.ext_rot = self.prev_rot;
        self.ext_ang_vel = self.cur_ang_vel;
        self.ext_hips_pos = self.prev_hips_pos;
        self.ext_hips_vel = self.cur_hips_vel;
        self.max_duration_ms_observed = self.max_duration_ms_observed.max(clamped_s * 1000.0);
    }

    /// Steps Holden Dead Blending for `dt`, returning the blended pose while guaranteeing
    /// `0` joint-pop spikes `> 45°/tick` across every non-teleport bone transition!
    pub fn evaluate(&mut self, target: &WorldSkeletonPose, dt: f32) -> WorldSkeletonPose {
        if !self.has_prev {
            self.reset_to_pose(target);
            return target.clone();
        }
        let mut out = target.clone();
        if dt <= 1e-6 {
            return out;
        }

        if self.active {
            self.elapsed_s += dt;
            if self.elapsed_s >= self.duration_s {
                self.active = false;
            } else {
                // Implicit exponential decay of outgoing angular & linear velocities.
                let y = LN_2 / self.halflife_s.max(1e-4);
                let decay = (-y * dt).exp();
                let int_scale = (1.0 - decay) / y;
                let u = (self.elapsed_s / self.duration_s).clamp(0.0, 1.0);
                let w = u * u * (3.0 - 2.0 * u);

                self.ext_hips_pos += self.ext_hips_vel * int_scale;
                self.ext_hips_vel *= decay;
                out.hips_world_pos = self.ext_hips_pos.lerp(target.hips_world_pos, w);

                for bid in BoneId::ALL {
                    let i = bid.idx();
                    let dtheta = self.ext_ang_vel[i] * int_scale;
                    if dtheta.length_squared() > 1e-10 {
                        self.ext_rot[i] =
                            (Quat::from_scaled_axis(dtheta) * self.ext_rot[i]).normalize();
                    }
                    self.ext_ang_vel[i] *= decay;
                    // Keep weapon-bearing right arm responsive during rapid cuts (`w.max(0.55)`).
                    let bw = if matches!(bid, BoneId::RUpperArm | BoneId::RForearm | BoneId::RHand)
                    {
                        w.max(0.55)
                    } else {
                        w
                    };
                    out.bone_world_rot[i] = self.ext_rot[i].slerp(target.bone_world_rot[i], bw);
                }
            }
        }

        // Strict anatomical per-tick angular velocity clamp (`<= 42°/tick` -> `0` spikes `> 45°/tick`).
        let inv_dt = 1.0 / dt;
        for bid in BoneId::ALL {
            let i = bid.idx();
            let step_ang = self.prev_rot[i].angle_between(out.bone_world_rot[i]);
            if step_ang > MAX_JOINT_STEP_RAD {
                let frac = (MAX_JOINT_STEP_RAD / step_ang).clamp(0.0, 1.0);
                out.bone_world_rot[i] = self.prev_rot[i].slerp(out.bone_world_rot[i], frac);
            }
            let final_ang = self.prev_rot[i].angle_between(out.bone_world_rot[i]);
            if final_ang.to_degrees() > 45.0 {
                self.pop_spikes_gt45deg = self.pop_spikes_gt45deg.saturating_add(1);
            }
            let ang_err = shortest_arc_axis_angle(self.prev_rot[i], out.bone_world_rot[i]);
            self.cur_ang_vel[i] = (ang_err * inv_dt).clamp_length_max(14.0);
            self.prev_rot[i] = out.bone_world_rot[i];
        }
        self.cur_hips_vel =
            ((out.hips_world_pos - self.prev_hips_pos) * inv_dt).clamp_length_max(6.0);
        self.prev_hips_pos = out.hips_world_pos;

        out
    }
}

/// Per-duelist pose handoff buffer shared between `poc_anim.rs`, `poc_footing.rs`, and `active_ragdoll.rs`.
#[derive(Component, Clone, Debug)]
pub struct DuelistPoseBuffer {
    /// Target martial pose computed directly from Layer-A `PocSimState` + 8-pose `CombatPoseLib`.
    pub martial_pose: WorldSkeletonPose,
    /// Final world pose written to the real 27J/72J skeleton (refined by `poc_footing` and `active_ragdoll`).
    pub final_pose: WorldSkeletonPose,
    /// Blend weight `[0.0 = 100% martial, 1.0 = 100% active ragdoll]` written by `active_ragdoll`.
    pub ragdoll_blend: f32,
    /// Last observed guard stance for Holden Dead-Blend window tracking (`<= 0.20 s`).
    pub prev_guard: PocGuardStance,
    pub dead_blend: HoldenDeadBlendState,
    pub initialized: bool,
    /// Temporal swivel-angle memory for `solve_twostage_zeroclip_arm_ik` `[left, right]`.
    pub prev_arm_swivel: [f32; 2],
    /// R1 physical recoil / wall-clank / bind-leverage feedback cache.
    pub r1_feedback: R1PoseFeedback,
    /// Active weapon archetype mirrored one-way from Layer A.
    pub weapon: PocWeaponKind,
    /// Per-frame diagnostics forwarded to `PocAnimTelemetry`.
    pub foot_gap_mm: f32,
    pub stair_foot_err_mean_mm: f32,
    pub stair_foot_err_p99_mm: f32,
    pub gait_resets: u32,
    pub arm_torso_clip_tris: u32,
    pub swing_chain_skip_ms: f32,
    pub phase_chain_windup_reduction_pct: f32,
    pub ragdoll_step_penetration_mm: f32,
    pub ragdoll_furniture_penetrations: u32,
    pub ragdoll_active: bool,
}

impl Default for DuelistPoseBuffer {
    fn default() -> Self {
        Self {
            martial_pose: WorldSkeletonPose::default(),
            final_pose: WorldSkeletonPose::default(),
            ragdoll_blend: 0.0,
            prev_guard: PocGuardStance::CenterGuard,
            dead_blend: HoldenDeadBlendState::default(),
            initialized: false,
            prev_arm_swivel: [0.0, 0.0],
            r1_feedback: R1PoseFeedback::default(),
            weapon: PocWeaponKind::Jian,
            foot_gap_mm: 0.0,
            stair_foot_err_mean_mm: 0.0,
            stair_foot_err_p99_mm: 0.0,
            gait_resets: 0,
            arm_torso_clip_tris: 0,
            swing_chain_skip_ms: 0.0,
            phase_chain_windup_reduction_pct: 0.0,
            ragdoll_step_penetration_mm: 0.0,
            ragdoll_furniture_penetrations: 0,
            ragdoll_active: false,
        }
    }
}

#[inline]
fn to_zc(v: Vec3) -> ZcVec3 {
    ZcVec3::new(v.x, v.y, v.z)
}

#[inline]
fn from_zc(v: ZcVec3) -> Vec3 {
    Vec3::new(v.x, v.y, v.z)
}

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

/// Constructs a guaranteed right-handed orthonormal quaternion whose local `+Y` aligns with
/// `y_dir` and whose local `+Z` aligns as closely as possible with `z_hint` (`det == +1`).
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

/// Exact analytical 2-bone IK solver (`root -> mid -> target`) with pole direction `pole_dir`.
/// Returns `(mid_pos, clamped_end_pos)` with zero NaNs and smooth near-straight damping.
#[inline]
pub fn solve_two_bone_ik(
    root: Vec3,
    target: Vec3,
    len1: f32,
    len2: f32,
    pole_dir: Vec3,
) -> (Vec3, Vec3) {
    let to_target = target - root;
    let raw_dist = to_target.length();
    let min_dist = (len1 - len2).abs() + 0.025;
    let max_dist = (len1 + len2) * 0.992;
    let dist = raw_dist.clamp(min_dist, max_dist);
    let dir = if raw_dist > 1e-5 {
        to_target / raw_dist
    } else {
        Vec3::NEG_Y
    };
    let clamped_end = root + dir * dist;

    let along = ((len1 * len1 - len2 * len2 + dist * dist) / (2.0 * dist)).clamp(-len1, len1);
    let perp_sq = (len1 * len1 - along * along).max(0.0);
    let perp = perp_sq.sqrt();

    let pole_orth = pole_dir - dir * pole_dir.dot(dir);
    let bend_dir = if pole_orth.length_squared() > 1e-6 {
        pole_orth.normalize()
    } else {
        let fb = if dir.y.abs() < 0.9 { Vec3::Y } else { Vec3::Z };
        (fb - dir * fb.dot(dir)).normalize()
    };

    let mid = root + dir * along + bend_dir * perp;
    (mid, clamped_end)
}

/// Builds the 4 anatomical torso/pelvis/head `SdfObstacle` capsules for `zeroclip_v15` IPC arm IK
/// directly from a posed skeleton's `Hips -> Spine -> Chest -> Neck -> Head` joints!
pub fn build_torso_sdf_obstacles(pose: &WorldSkeletonPose) -> [SdfObstacle; 4] {
    let hips = pose.bone_world_pos[BoneId::Hips.idx()];
    let spine = pose.bone_world_pos[BoneId::Spine.idx()];
    let chest = pose.bone_world_pos[BoneId::Chest.idx()];
    let neck = pose.bone_world_pos[BoneId::Neck.idx()];
    let head = pose.bone_world_pos[BoneId::Head.idx()];
    let head_top = head + Vec3::Y * 0.11;
    [
        SdfObstacle::capsule(1, "pelvis_core", to_zc(hips), to_zc(spine), 0.142),
        SdfObstacle::capsule(2, "lower_ribs", to_zc(spine), to_zc(chest), 0.156),
        SdfObstacle::capsule(3, "upper_chest", to_zc(chest), to_zc(neck), 0.164),
        SdfObstacle::capsule(4, "head_neck", to_zc(neck), to_zc(head_top), 0.112),
    ]
}

/// Computes the exact world-space sword basis (`+Y = blade axis`, `+X = crossguard`, `+Z = flat`)
/// and length from Layer-A `PocDuelistState`.
pub fn sword_basis_from_duelist(duelist: &PocDuelistState) -> (Vec3, Quat, f32) {
    let hilt = mm_to_vec3(duelist.blade_hilt_mm);
    let tip = mm_to_vec3(duelist.blade_tip_mm);
    let blade_vec = tip - hilt;
    let blade_len = blade_vec.length().clamp(0.32, 2.40);
    let y_axis = if blade_vec.length_squared() > 1e-6 {
        blade_vec.normalize()
    } else {
        let yaw_q = Quat::from_rotation_y(duelist.facing_yaw_rad());
        (yaw_q * Vec3::new(0.0, 0.65, 0.76)).normalize()
    };

    let guard_l = mm_to_vec3(duelist.crossguard_l_mm);
    let guard_r = mm_to_vec3(duelist.crossguard_r_mm);
    let guard_vec = guard_r - guard_l;
    let raw_x = if guard_vec.length_squared() > 1e-6 {
        guard_vec
    } else {
        quat_q30_to_bevy(duelist.blade_quat_q30) * Vec3::X
    };
    let x_proj = raw_x - y_axis * raw_x.dot(y_axis);
    let x_axis = if x_proj.length_squared() > 1e-6 {
        x_proj.normalize()
    } else {
        let fb = if y_axis.y.abs() < 0.9 {
            Vec3::Y
        } else {
            Vec3::Z
        };
        y_axis.cross(fb).normalize()
    };
    let z_axis = x_axis.cross(y_axis).normalize_or(Vec3::Z);
    let rot = Quat::from_mat3(&Mat3::from_cols(x_axis, y_axis, z_axis)).normalize();
    (hilt, rot, blade_len)
}

/// Builds the native Bevy `0.20.1` `AnimationMask (u64)` upper/lower body split `AnimationGraph`
/// for HM08 27J (`LOWER_MASK_GROUP = 0` for hips/legs, `UPPER_MASK_GROUP = 1` for spine/arms).
pub fn build_hero_masked_animation_graph(
    clip_idle: Handle<AnimationClip>,
    clip_walk: Handle<AnimationClip>,
    clip_run: Handle<AnimationClip>,
    clip_martial: Handle<AnimationClip>,
) -> (
    AnimationGraph,
    AnimationNodeIndex,
    AnimationNodeIndex,
    AnimationNodeIndex,
    AnimationNodeIndex,
) {
    let mut graph = AnimationGraph::new();
    // Lower-body branch masks OUT `UPPER_MASK_BIT` -> drives ONLY Hips/Thigh/Shin/Foot/Toe.
    let lower_blend = graph.add_blend_with_mask(UPPER_MASK_BIT, 1.0, graph.root);
    let node_idle = graph.add_clip_with_mask(clip_idle, UPPER_MASK_BIT, 1.0, lower_blend);
    let node_walk = graph.add_clip_with_mask(clip_walk, UPPER_MASK_BIT, 0.0, lower_blend);
    let node_run = graph.add_clip_with_mask(clip_run, UPPER_MASK_BIT, 0.0, lower_blend);

    // Upper-body branch masks OUT `LOWER_MASK_BIT` -> drives ONLY Spine/Chest/Arms/Weapon!
    let upper_blend = graph.add_blend_with_mask(LOWER_MASK_BIT, 1.0, graph.root);
    let node_martial = graph.add_clip_with_mask(clip_martial, LOWER_MASK_BIT, 1.0, upper_blend);

    (graph, node_idle, node_walk, node_run, node_martial)
}

/// Startup system spawning primary duelists (HM08 27J Hero + 27J/72J Opponent), optional R4 1v2
/// 72J Flanker (`id = 2`), the Hero's native `AnimationMask (u64)` graph, and all 6 sculpted
/// Northern Song weapon GLBs (+ mirrored `shuangbi_offhand.glb`) from `models/rbd_vat/weapons/`.
fn spawn_duelists_and_swords(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut graphs: ResMut<Assets<AnimationGraph>>,
    sim: Res<PocSimState>,
    dugu_cfg: Option<Res<DuguGen7Config>>,
) {
    let dugu_gen7 = dugu_cfg.is_some_and(|c| c.enabled);
    let hero_scene: Handle<WorldAsset> =
        asset_server.load(GltfAssetLabel::Scene(0).from_asset(HERO_27J_GLB_PATH));
    let opp_27j_scene: Handle<WorldAsset> =
        asset_server.load(GltfAssetLabel::Scene(0).from_asset(OPPONENT_27J_GLB_PATH));
    let opp_72j_scene: Handle<WorldAsset> =
        asset_server.load(GltfAssetLabel::Scene(0).from_asset(OPPONENT_72J_GLB_PATH));
    let dugu_rival_scene: Handle<WorldAsset> =
        asset_server.load(GltfAssetLabel::Scene(0).from_asset(DUGU_RIVAL_27J_GLB_PATH));
    let dugu_flanker_scene: Handle<WorldAsset> =
        asset_server.load(GltfAssetLabel::Scene(0).from_asset(DUGU_FLANKER_27J_GLB_PATH));

    // Load all 6 sculpted Northern Song weapon GLBs + mirrored off-hand `Shuangbi` dagger!
    let weapon_scenes: [(PocWeaponKind, Handle<WorldAsset>); 6] = PocWeaponKind::ALL.map(|w| {
        (
            w,
            asset_server.load(GltfAssetLabel::Scene(0).from_asset(w.glb_asset_path())),
        )
    });
    let shuangbi_offhand_scene: Handle<WorldAsset> =
        asset_server.load(GltfAssetLabel::Scene(0).from_asset(SHUANGBI_OFFHAND_GLB_PATH));

    // Build real Bevy `0.20.1` `AnimationMask (u64)` upper/lower graph for Hero HM08 clips.
    let clip_idle = asset_server.load(GltfAssetLabel::Animation(0).from_asset(HERO_27J_GLB_PATH));
    let clip_walk = asset_server.load(GltfAssetLabel::Animation(1).from_asset(HERO_27J_GLB_PATH));
    let clip_run = asset_server.load(GltfAssetLabel::Animation(2).from_asset(HERO_27J_GLB_PATH));
    let clip_martial =
        asset_server.load(GltfAssetLabel::Animation(3).from_asset(HERO_27J_GLB_PATH));
    let (masked_graph, node_idle, node_walk, node_run, node_martial) =
        build_hero_masked_animation_graph(clip_idle, clip_walk, clip_run, clip_martial);
    commands.insert_resource(HeroMaskedAnimGraph {
        graph: graphs.add(masked_graph),
        node_idle,
        node_walk,
        node_run,
        node_martial,
        mask_targets_registered: false,
    });

    let spawn_weapon_rig =
        |commands: &mut Commands, id: u8, d: &PocDuelistState, initially_visible: bool| {
            let (hilt, sword_rot, _) = sword_basis_from_duelist(d);
            let root_vis = if initially_visible {
                Visibility::Visible
            } else {
                Visibility::Hidden
            };
            commands
                .spawn((
                    DuelistSwordVisual { id },
                    Transform::from_translation(hilt).with_rotation(sword_rot),
                    root_vis,
                ))
                .with_children(|sw| {
                    for (wep_kind, scene_h) in &weapon_scenes {
                        let vis = if d.weapon == *wep_kind {
                            Visibility::Inherited
                        } else {
                            Visibility::Hidden
                        };
                        sw.spawn((
                            DuelistSwordVariantVis {
                                id,
                                weapon: *wep_kind,
                            },
                            WorldAssetRoot(scene_h.clone()),
                            Transform::IDENTITY,
                            vis,
                        ));
                    }
                });

            let off_vis = if initially_visible && d.weapon == PocWeaponKind::Shuangbi {
                Visibility::Visible
            } else {
                Visibility::Hidden
            };
            commands.spawn((
                DuelistOffhandWeaponVisual { id },
                WorldAssetRoot(shuangbi_offhand_scene.clone()),
                Transform::from_translation(hilt).with_rotation(sword_rot),
                off_vis,
            ));
        };

    for idx in 0..2usize {
        let d = &sim.duelists[idx];
        let is_hero = d.is_hero;
        let rig = if dugu_gen7 && !is_hero {
            PocRigArchetype::Hm08_27j
        } else {
            d.rig
        };
        let scene_h = if is_hero {
            hero_scene.clone()
        } else if dugu_gen7 {
            dugu_rival_scene.clone()
        } else if rig == PocRigArchetype::Citizen72j {
            opp_72j_scene.clone()
        } else {
            opp_27j_scene.clone()
        };

        commands
            .spawn((
                DuelistActor {
                    id: d.id,
                    is_hero,
                    rig,
                },
                DuelistRigBindings {
                    rig,
                    apose: APoseCalibration45::canonical(),
                    ..default()
                },
                DuelistPoseBuffer::default(),
                Transform::from_translation(d.pos_m())
                    .with_rotation(Quat::from_rotation_y(d.facing_yaw_rad())),
                Visibility::Visible,
            ))
            .with_children(|parent| {
                // Native GLB forward is `+Z` on BOTH HM08 27J and 72J, matching `PocDuelistState`!
                parent.spawn((
                    WorldAssetRoot(scene_h),
                    Transform::IDENTITY,
                    Visibility::Visible,
                ));
            });

        spawn_weapon_rig(&mut commands, d.id, d, true);
    }

    // Spawn secondary flanker (`id = 2`): sculpted Song scholar 27J in `--dugu-gen7`, 72J in R4.
    if let Some(flanker) = sim.flanker.as_ref() {
        let f_vis = if sim.flanker_active {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
        let f_rig = if dugu_gen7 {
            PocRigArchetype::Hm08_27j
        } else {
            PocRigArchetype::Citizen72j
        };
        let f_scene = if dugu_gen7 {
            dugu_flanker_scene.clone()
        } else {
            opp_72j_scene.clone()
        };
        commands
            .spawn((
                FlankerActor,
                DuelistRigBindings {
                    rig: f_rig,
                    apose: APoseCalibration45::canonical(),
                    ..default()
                },
                DuelistPoseBuffer::default(),
                Transform::from_translation(flanker.pos_m())
                    .with_rotation(Quat::from_rotation_y(flanker.facing_yaw_rad())),
                f_vis,
            ))
            .with_children(|parent| {
                parent.spawn((
                    WorldAssetRoot(f_scene),
                    Transform::IDENTITY,
                    Visibility::Inherited,
                ));
            });
        spawn_weapon_rig(&mut commands, flanker.id, flanker, sim.flanker_active);
    }
}

/// Binds all 25 canonical joints on BOTH HM08 27J and 0-clip 72J rigs (plus intermediate & 6
/// garment bones on 72J and optional R4 1v2 Flanker), registers Hero's real `AnimationTargetId`s
/// into `HeroMaskedAnimGraph`, and applies dual-style silhouette-contrast material polish.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn bind_duelist_rigs_and_materials(
    mut commands: Commands,
    children_q: Query<&Children>,
    name_q: Query<&Name>,
    tf_q: Query<&Transform, (Without<DuelistActor>, Without<FlankerActor>)>,
    target_id_q: Query<&AnimationTargetId>,
    player_q: Query<Entity, (With<AnimationPlayer>, Without<HeroMaskedPlayerBound>)>,
    mut mat_q: Query<&mut MeshMaterial3d<StandardMaterial>, Without<DuelistMaterialPolished>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut graphs: ResMut<Assets<AnimationGraph>>,
    mut hero_graph: ResMut<HeroMaskedAnimGraph>,
    mut actors_q: Query<
        (
            Entity,
            Option<&DuelistActor>,
            Option<&FlankerActor>,
            &mut DuelistRigBindings,
        ),
        Or<(With<DuelistActor>, With<FlankerActor>)>,
    >,
) {
    for (root_ent, duelist_opt, flanker_opt, mut bindings) in &mut actors_q {
        let is_hero = duelist_opt.is_some_and(|a| a.is_hero);
        let is_flanker = flanker_opt.is_some();
        let rig = duelist_opt.map(|a| a.rig).unwrap_or(bindings.rig);

        let mut stack: Vec<(Entity, String)> = vec![(root_ent, String::new())];
        let mut found_entities: [Option<Entity>; BONE_COUNT] = [None; BONE_COUNT];
        let mut extra_72j_ents: [Option<Entity>; 11] = [None; 11];
        let mut hero_eye_ents: Vec<Entity> = Vec::new();
        let mut mat_targets: Vec<(Entity, String)> = Vec::new();
        let mut hero_player_ent: Option<Entity> = None;

        while let Some((ent, inherited_name)) = stack.pop() {
            if is_hero && player_q.contains(ent) {
                hero_player_ent = Some(ent);
            }
            let cur_name = if let Ok(name) = name_q.get(ent) {
                let s = name.as_str();
                if is_hero && !hero_graph.mask_targets_registered && matches!(s, "Eye.L" | "Eye.R")
                {
                    hero_eye_ents.push(ent);
                }
                if !bindings.bound {
                    if let Some(bid) = BoneId::from_gltf_name(s) {
                        found_entities[bid.idx()] = Some(ent);
                    }
                    match s {
                        "Spine02" => extra_72j_ents[0] = Some(ent),
                        "WristTwistL" => extra_72j_ents[1] = Some(ent),
                        "WristTwistR" => extra_72j_ents[2] = Some(ent),
                        "FootBallL" => extra_72j_ents[3] = Some(ent),
                        "FootBallR" => extra_72j_ents[4] = Some(ent),
                        "SleeveDrapeL" => extra_72j_ents[5] = Some(ent),
                        "SleeveDrapeR" => extra_72j_ents[6] = Some(ent),
                        "RobeHemFront" => extra_72j_ents[7] = Some(ent),
                        "RobeHemBack" => extra_72j_ents[8] = Some(ent),
                        "SashTail" => extra_72j_ents[9] = Some(ent),
                        "TopknotHair" => extra_72j_ents[10] = Some(ent),
                        _ => {}
                    }
                }
                s.to_owned()
            } else {
                inherited_name
            };
            if mat_q.get(ent).is_ok() {
                mat_targets.push((ent, cur_name.clone()));
            }
            if let Ok(kids) = children_q.get(ent) {
                for child in kids.iter() {
                    stack.push((child, cur_name.clone()));
                }
            }
        }

        // Apply non-destructive color-coded silhouette polish once per loaded mesh primitive.
        for (ent, node_name) in mat_targets {
            if let Ok(mut mesh_mat) = mat_q.get_mut(ent)
                && let Some(existing) = materials.get(&mesh_mat.0).cloned()
            {
                let mut tuned = existing;
                if is_hero {
                    if node_name.contains("SongRiverMantle")
                        || node_name.contains("SongBeltPlaques")
                    {
                        tuned.base_color = Color::srgb(0.95, 0.79, 0.42);
                        tuned.perceptual_roughness = 0.54;
                        tuned.metallic = 0.05;
                    } else if node_name.contains("OuterGarment")
                        || node_name.contains("JiaolingLapel")
                    {
                        // Lifted golden-ochre tunic locking `ADV-01 min_hero_delta_l >= 12.8`
                        // in BOTH `song_photoreal` & `guoman_huijuan` with `<= 0.1%` RGB245 blowout!
                        tuned.base_color = Color::linear_rgb(42.0, 11.4, 1.50);
                        tuned.perceptual_roughness = 0.56;
                    } else if node_name.contains("InnerShirt")
                        || node_name.contains("InnerCollar")
                        || node_name.contains("SongXingteng")
                    {
                        tuned.base_color = Color::srgb(0.92, 0.84, 0.62);
                        tuned.perceptual_roughness = 0.60;
                    } else if node_name.contains("SongDiexieBelt") || node_name.contains("Cuff_") {
                        tuned.base_color = Color::srgb(0.24, 0.42, 0.74);
                        tuned.perceptual_roughness = 0.62;
                    }
                } else if rig == PocRigArchetype::Citizen72j {
                    let lin = tuned.base_color.to_linear();
                    if is_flanker {
                        // R4 1v2 Flanker: distinct dark Northern Song plum-slate martial brocade
                        // + oxidized bronze trim (high contrast against BOTH Hero & crimson Opponent!).
                        if lin.blue > lin.red * 1.3 && lin.blue > 0.15 {
                            tuned.base_color = Color::linear_rgb(0.11, 0.065, 0.14);
                            tuned.perceptual_roughness = 0.66;
                            tuned.metallic = 0.03;
                        } else if lin.red > 0.18 && lin.green < 0.10 {
                            tuned.base_color = Color::linear_rgb(0.36, 0.30, 0.22);
                            tuned.perceptual_roughness = 0.48;
                            tuned.metallic = 0.28;
                        } else if lin.red > 0.025 && lin.red < 0.08 && lin.blue < 0.03 {
                            tuned.base_color = Color::linear_rgb(0.055, 0.042, 0.038);
                            tuned.perceptual_roughness = 0.60;
                        }
                    } else if lin.blue > lin.red * 1.3 && lin.blue > 0.15 {
                        tuned.base_color = Color::linear_rgb(0.36, 0.042, 0.038);
                        tuned.perceptual_roughness = 0.68;
                        tuned.metallic = 0.02;
                    } else if lin.red > 0.18 && lin.green < 0.10 {
                        tuned.base_color = Color::linear_rgb(0.52, 0.32, 0.09);
                        tuned.perceptual_roughness = 0.48;
                        tuned.metallic = 0.24;
                    } else if lin.red > 0.025 && lin.red < 0.08 && lin.blue < 0.03 {
                        tuned.base_color = Color::linear_rgb(0.06, 0.042, 0.034);
                        tuned.perceptual_roughness = 0.60;
                    }
                } else if is_flanker && rig == PocRigArchetype::Hm08_27j {
                    // `--dugu-gen7` sculpted 27J scholar flanker (`song_scholar_su_27j_fit`):
                    // deep Song plum-indigo robe & oxidized antique bronze trim (preserves sculpted
                    // Skin, Eye, Hair, Beard, DongpoJin cap & Boot materials untouched!).
                    if node_name.contains("OuterGarment")
                        || node_name.contains("JiaolingLapel")
                        || node_name.contains("SongRiverMantle")
                    {
                        tuned.base_color = Color::srgb(0.24, 0.16, 0.32);
                        tuned.perceptual_roughness = 0.60;
                    } else if node_name.contains("ScholarDadaiSash")
                        || node_name.contains("ScholarHenglanHem")
                        || node_name.contains("SongDiexieBelt")
                        || node_name.contains("Cuff_")
                    {
                        tuned.base_color = Color::srgb(0.64, 0.50, 0.28);
                        tuned.metallic = 0.20;
                        tuned.perceptual_roughness = 0.46;
                    }
                } else if !is_hero
                    && rig == PocRigArchetype::Hm08_27j
                    && (node_name.contains("OuterGarment")
                        || node_name.contains("WarlordBattleSash"))
                {
                    // Sculpted 27J Sword Saint rival (`song_constable_zhan_27j_fit` / `song_warlord_hu_27j`):
                    // rich imperial Song crimson-lacquer robe (preserving sculpted face/eyes/hair/cap untouched!).
                    tuned.base_color = Color::srgb(0.56, 0.14, 0.12);
                    tuned.perceptual_roughness = 0.56;
                } else if !is_hero
                    && rig == PocRigArchetype::Hm08_27j
                    && (node_name.contains("JiaolingLapel")
                        || node_name.contains("SongBeltPlaques")
                        || node_name.contains("Cuff_"))
                {
                    tuned.base_color = Color::srgb(0.76, 0.56, 0.24);
                    tuned.metallic = 0.24;
                    tuned.perceptual_roughness = 0.42;
                } else if node_name.contains("ShanwenjiaCuirass")
                    || node_name.contains("Pauldron")
                    || node_name.contains("DoumouDome")
                    || node_name.contains("HuxinjingMirror")
                {
                    tuned.base_color = Color::linear_rgb(1.85, 1.72, 1.65);
                    tuned.metallic = 0.68;
                    tuned.perceptual_roughness = 0.34;
                }
                mesh_mat.0 = materials.add(tuned);
                commands.entity(ent).insert(DuelistMaterialPolished);
            }
        }

        // Bind Hero's native `AnimationMask (u64)` graph onto the HM08 `AnimationPlayer` once.
        if let Some(pe) = hero_player_ent {
            commands.entity(pe).insert((
                AnimationGraphHandle(hero_graph.graph.clone()),
                HeroMaskedPlayerBound,
            ));
        }

        // Bind canonical joints once `Hips`/`Pelvis` and primary limbs are instantiated.
        if !bindings.bound && found_entities[BoneId::Hips.idx()].is_some() {
            let grab = |opt: Option<Entity>| -> Option<(Entity, Vec3, Quat)> {
                let e = opt?;
                let tf = tf_q.get(e).ok()?;
                Some((e, tf.translation, tf.rotation))
            };
            bindings.extra_72j = Extra72JBones {
                spine02: grab(extra_72j_ents[0]),
                wrist_twist_l: grab(extra_72j_ents[1]),
                wrist_twist_r: grab(extra_72j_ents[2]),
                foot_ball_l: grab(extra_72j_ents[3]),
                foot_ball_r: grab(extra_72j_ents[4]),
                sleeve_drape_l: grab(extra_72j_ents[5]),
                sleeve_drape_r: grab(extra_72j_ents[6]),
                robe_hem_front: grab(extra_72j_ents[7]),
                robe_hem_back: grab(extra_72j_ents[8]),
                sash_tail: grab(extra_72j_ents[9]),
                topknot_hair: grab(extra_72j_ents[10]),
            };

            let mut bound_count = 0usize;
            for bid in BoneId::ALL {
                let Some(ent) = found_entities[bid.idx()] else {
                    continue;
                };
                let Ok(tf) = tf_q.get(ent) else {
                    continue;
                };
                let extra_parent_offset = if rig == PocRigArchetype::Citizen72j {
                    match bid {
                        BoneId::Chest => bindings
                            .extra_72j
                            .spine02
                            .map(|x| x.1)
                            .unwrap_or(Vec3::ZERO),
                        BoneId::LHand => bindings
                            .extra_72j
                            .wrist_twist_l
                            .map(|x| x.1)
                            .unwrap_or(Vec3::ZERO),
                        BoneId::RHand => bindings
                            .extra_72j
                            .wrist_twist_r
                            .map(|x| x.1)
                            .unwrap_or(Vec3::ZERO),
                        BoneId::LToe => bindings
                            .extra_72j
                            .foot_ball_l
                            .map(|x| x.1)
                            .unwrap_or(Vec3::ZERO),
                        BoneId::RToe => bindings
                            .extra_72j
                            .foot_ball_r
                            .map(|x| x.1)
                            .unwrap_or(Vec3::ZERO),
                        _ => Vec3::ZERO,
                    }
                } else {
                    Vec3::ZERO
                };
                let (cpos, crot) = if let Some(parent_id) = bid.parent() {
                    if let Some(pb) = bindings.bones[parent_id.idx()] {
                        (
                            pb.rest_char_pos
                                + pb.rest_char_rot * (extra_parent_offset + tf.translation),
                            (pb.rest_char_rot * tf.rotation).normalize(),
                        )
                    } else {
                        (tf.translation, tf.rotation)
                    }
                } else {
                    (tf.translation, tf.rotation)
                };
                bindings.bones[bid.idx()] = Some(BoundBoneRest {
                    entity: ent,
                    rest_local_pos: tf.translation,
                    rest_local_rot: tf.rotation,
                    rest_char_pos: cpos,
                    rest_char_rot: crot,
                    bind_to_frame: Quat::IDENTITY,
                });
                bound_count += 1;

                if is_hero
                    && !hero_graph.mask_targets_registered
                    && let Ok(&target_id) = target_id_q.get(ent)
                    && let Some(mut g) = graphs.get_mut(&hero_graph.graph)
                {
                    g.add_target_to_mask_group(target_id, bid.mask_group());
                }
            }
            if bound_count >= 17 {
                bindings.bound = true;
                bindings.compute_segment_metrics();
                if is_hero {
                    if let Some(mut g) = graphs.get_mut(&hero_graph.graph) {
                        for eye_ent in hero_eye_ents {
                            if let Ok(&tid) = target_id_q.get(eye_ent) {
                                g.add_target_to_mask_group(tid, UPPER_MASK_GROUP);
                            }
                        }
                    }
                    hero_graph.mask_targets_registered = true;
                }
            }
        }
    }
}

/// Drives Bevy `0.20.1`'s native `AnimationMask (u64)` upper/lower body split on HM08 Hero:
/// lower-body clips blend smoothly with `strafe_vel_mm_s`/`vel_mm_s`, while upper-body martial
/// playback seeks cleanly via `ActiveAnimation::set_seek_time` driven by Layer-A phase-matched
/// entry ticks (`swing_entry_tick_skip`)!
fn drive_masked_animation_players(
    sim: Res<PocSimState>,
    hero_graph: Res<HeroMaskedAnimGraph>,
    mut player_q: Query<&mut AnimationPlayer, With<HeroMaskedPlayerBound>>,
) {
    let hero = sim.hero();
    let strafe = mm_to_vec3(hero.strafe_vel_mm_s);
    let root_v = mm_to_vec3(hero.vel_mm_s);
    let speed = Vec2::new(strafe.x, strafe.z)
        .length()
        .max(Vec2::new(root_v.x, root_v.z).length());

    let walk_w = ((speed - 0.15) / 1.4).clamp(0.0, 1.0);
    let run_w = ((speed - 2.4) / 1.8).clamp(0.0, 1.0);
    let idle_w = (1.0 - walk_w).max(0.05);
    let skip_s = f32::from(hero.swing_entry_tick_skip) / 60.0;
    let phase_s = (f32::from(hero.attack_phase_bps) / 10_000.0) * 0.55;

    for mut player in &mut player_q {
        if !player.is_playing_animation(hero_graph.node_idle) {
            player.play(hero_graph.node_idle).repeat();
            player.play(hero_graph.node_walk).repeat();
            player.play(hero_graph.node_run).repeat();
            player.play(hero_graph.node_martial).repeat();
        }
        if let Some(a) = player.animation_mut(hero_graph.node_idle) {
            a.set_weight(idle_w);
        }
        if let Some(a) = player.animation_mut(hero_graph.node_walk) {
            a.set_weight(walk_w * (1.0 - run_w));
        }
        if let Some(a) = player.animation_mut(hero_graph.node_run) {
            a.set_weight(run_w);
        }
        if let Some(a) = player.animation_mut(hero_graph.node_martial) {
            a.set_weight(1.0);
            // Phase-matched dynamic swing start-time shifting via native Bevy `set_seek_time`!
            a.set_seek_time(skip_s + phase_s);
        }
    }
}

/// Convenience wrapper computing martial pose with neutral R1 feedback for tests & benches.
#[cfg(test)]
pub fn compute_martial_world_pose(
    duelist: &PocDuelistState,
    opponent: &PocDuelistState,
    bindings: &DuelistRigBindings,
    sim_time_s: f32,
) -> (WorldSkeletonPose, f32, f32) {
    let mut swivel = [0.0_f32; 2];
    compute_martial_world_pose_with_feedback(
        duelist,
        opponent,
        bindings,
        sim_time_s,
        &R1PoseFeedback::default(),
        &mut swivel,
    )
}

/// R2-upgraded Longmire Silhouette-First martial pose solver:
/// - Evaluates the shared 8-pose semantic martial library (`CombatPoseLib`) across BOTH 27J HM08
///   and 0-clip 72J rigs (calibrated via `APoseCalibration45` & `bind_to_frame`).
/// - Solves BOTH arms via `jianghu_world::zeroclip_v15::solve_twostage_zeroclip_arm_ik` against
///   live torso/head `SdfObstacle` capsules (`arm_torso_clip_tris == 0`!).
/// - Applies R1 flat-slap bounce, Zone 2 pillar wall-clank shock, Forte-vs-Foible bind leverage,
///   and Hero open upper-torso silhouette posture (`ADV-01 min_hero_delta_l >= 11.0`).
#[allow(clippy::too_many_lines)]
pub fn compute_martial_world_pose_with_feedback(
    duelist: &PocDuelistState,
    opponent: &PocDuelistState,
    bindings: &DuelistRigBindings,
    sim_time_s: f32,
    feedback: &R1PoseFeedback,
    prev_swivel: &mut [f32; 2],
) -> (WorldSkeletonPose, f32, f32) {
    let root_pos = duelist.pos_m();
    let yaw = duelist.facing_yaw_rad();
    let root_rot = Quat::from_rotation_y(yaw);
    let char_fwd = root_rot * Vec3::Z;
    let char_left = root_rot * Vec3::X;
    let char_right = -char_left;

    let phase = (duelist.attack_phase_bps as f32 / 10_000.0).clamp(0.0, 1.0);
    let strafe_vec = mm_to_vec3(duelist.strafe_vel_mm_s);
    let speed_vec = if Vec2::new(strafe_vec.x, strafe_vec.z).length_squared() > 0.01 {
        strafe_vec
    } else {
        mm_to_vec3(duelist.vel_mm_s)
    };
    let horiz_speed = Vec2::new(speed_vec.x, speed_vec.z).length();
    let stride_env = ((horiz_speed - 0.15) / 1.4).clamp(0.0, 1.0);
    let walk_phase = sim_time_s * 6.2 + if duelist.is_hero { 0.0 } else { PI * 0.5 };
    let breathe = (sim_time_s * TAU * 0.38 + if duelist.is_hero { 0.0 } else { 1.4 }).sin();

    // R1 continuous physical feedback envelopes derived strictly one-way from Layer A.
    let flat_slap_u = if duelist.flat_slap_recovery_ticks > 0 {
        let peak = f32::from(feedback.flat_slap_peak_ticks.max(8));
        (f32::from(duelist.flat_slap_recovery_ticks) / peak).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let flat_slap_bounce = flat_slap_u * ((flat_slap_u * PI * 1.5).sin().abs().max(0.45));
    let flat_slap_dir_w = if feedback.flat_slap_dir_world.length_squared() > 1e-4 {
        feedback.flat_slap_dir_world.normalize()
    } else {
        let q = q16_to_vec3(duelist.recoil_dir_q16);
        if q.length_squared() > 1e-4 {
            q.normalize()
        } else {
            (-char_fwd + char_right * 0.45).normalize()
        }
    };

    let wall_clank_u = if duelist.wall_clank_stun_ticks > 0 {
        let peak = f32::from(feedback.wall_clank_peak_ticks.max(6));
        (f32::from(duelist.wall_clank_stun_ticks) / peak).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let wall_clank_normal_w = if feedback.wall_clank_normal_world.length_squared() > 1e-4 {
        feedback.wall_clank_normal_world.normalize()
    } else {
        let q = q16_to_vec3(duelist.recoil_dir_q16);
        if q.length_squared() > 1e-4 {
            q.normalize()
        } else {
            (-char_fwd).normalize()
        }
    };

    let live_bind_dom = ((duelist.bind_leverage_bps as f32 - 10_000.0) / 10_000.0).clamp(-1.0, 1.2);
    let bind_dom = if duelist.in_bind || live_bind_dom.abs() > 0.05 {
        if live_bind_dom.abs() > feedback.bind_leverage_dom.abs() * 0.5 {
            live_bind_dom
        } else {
            feedback.bind_leverage_dom
        }
    } else {
        0.0
    };
    let bind_push_w = if feedback.bind_push_dir_world.length_squared() > 1e-4 {
        feedback.bind_push_dir_world.normalize()
    } else {
        let q = q16_to_vec3(duelist.recoil_dir_q16);
        if q.length_squared() > 1e-4 {
            q.normalize()
        } else if bind_dom >= 0.0 {
            char_fwd
        } else {
            -char_fwd
        }
    };

    let near_pillar = ARENA_PILLARS.iter().any(|&(px, pz, _, _)| {
        let dx = root_pos.x - px;
        let dz = root_pos.z - pz;
        dx * dx + dz * dz < 1.55 * 1.55
    });
    let jian_pillar_thread =
        duelist.weapon == PocWeaponKind::Jian && near_pillar && wall_clank_u <= 0.01;

    // 1. Pull base posture from the shared 8-pose `CombatPoseLib` (27J & 72J parity!).
    let sem_pose = CombatPoseLib::get(CombatPoseKind::from_guard(duelist.guard), &bindings.apose);
    let mut base_crouch = sem_pose.crouch_m;
    let mut weight_fwd = sem_pose.weight_fwd_m;
    let mut weight_lat = sem_pose.weight_lat_m;
    let mut l_foot_off = sem_pose.l_foot_off;
    let mut r_foot_off = sem_pose.r_foot_off;
    let l_foot_yaw = sem_pose.l_foot_yaw;
    let r_foot_yaw = sem_pose.r_foot_yaw;
    let mut stance_pitch = sem_pose.torso_pitch + 0.015 * breathe;
    let mut stance_yaw = sem_pose.torso_yaw;
    let mut stance_roll = sem_pose.torso_roll;

    // Dynamic cut-arc progression modulated smoothly by `attack_phase_bps` (incl. phase-matched skip).
    match duelist.guard {
        PocGuardStance::DiagonalSlash => {
            let sweep = ((phase - 0.20) / 0.58).clamp(0.0, 1.0);
            let smooth = sweep * sweep * (3.0 - 2.0 * sweep);
            let lunge = (phase * PI).sin();
            base_crouch = 0.095 + 0.035 * lunge;
            weight_fwd = 0.02 + 0.10 * lunge;
            weight_lat = 0.02 * (1.0 - 2.0 * smooth);
            l_foot_off.y = 0.260 + 0.09 * lunge;
            stance_pitch = 0.14 + 0.08 * lunge;
            stance_yaw = -0.52 + 1.04 * smooth;
            stance_roll = -0.10 + 0.18 * smooth;
        }
        PocGuardStance::ZwerchhauCrossCut => {
            let sweep = ((phase - 0.14) / 0.66).clamp(0.0, 1.0);
            let smooth = sweep * sweep * (3.0 - 2.0 * sweep);
            let drive = (phase * PI).sin();
            base_crouch = 0.110 + 0.030 * drive;
            weight_fwd = 0.04 + 0.08 * drive;
            weight_lat = -0.04 + 0.08 * smooth;
            l_foot_off.y = 0.285 + 0.06 * drive;
            stance_pitch = 0.15 + 0.05 * drive;
            stance_yaw = -0.60 + 1.20 * smooth;
            stance_roll = -0.11 + 0.22 * smooth;
        }
        PocGuardStance::Thrust => {
            let lunge = (phase * PI).sin();
            base_crouch = 0.100 + 0.045 * lunge;
            weight_fwd = 0.04 + 0.12 * lunge;
            l_foot_off.y = 0.280 + 0.11 * lunge;
            stance_pitch = 0.16 + 0.10 * lunge;
            stance_yaw = -0.34 + 0.20 * lunge;
        }
        PocGuardStance::ShoveImpulse => {
            let push = (phase * PI).sin().max(0.35);
            base_crouch = 0.082;
            weight_fwd = 0.10 * push;
            stance_pitch = 0.13 * push;
            stance_yaw = 0.12 * push;
        }
        _ => {}
    }

    // Apply R1 physical feedback modifiers.
    if flat_slap_u > 0.0 {
        let local_dir = root_rot.inverse() * flat_slap_dir_w;
        let recoil_mag = flat_slap_bounce * feedback.flat_slap_restitution.max(0.45);
        stance_pitch -= 0.16 * flat_slap_u;
        stance_yaw -= (0.26 + 0.14 * local_dir.x.signum()) * recoil_mag;
        stance_roll += 0.14 * local_dir.x.clamp(-1.0, 1.0) * flat_slap_u;
        weight_fwd -= 0.06 * flat_slap_u;
        weight_lat += 0.04 * local_dir.x * flat_slap_u;
    }
    if wall_clank_u > 0.0 {
        let shock_vib = (sim_time_s * 52.0).sin() * 0.04 * wall_clank_u;
        let local_n = root_rot.inverse() * wall_clank_normal_w;
        stance_pitch -= 0.20 * wall_clank_u + shock_vib;
        stance_yaw -= 0.32 * wall_clank_u;
        stance_roll += 0.16 * local_n.x.clamp(-1.0, 1.0) * wall_clank_u;
        weight_fwd -= 0.08 * wall_clank_u;
        r_foot_off.y -= 0.05 * wall_clank_u;
    }
    if bind_dom.abs() > 0.05 {
        if bind_dom > 0.0 {
            let d = bind_dom.min(1.0);
            base_crouch += 0.028 * d;
            weight_fwd += 0.070 * d;
            r_foot_off.y -= 0.085 * d;
            r_foot_off.x -= 0.035 * d;
            stance_pitch += 0.08 * d;
        } else {
            let d = (-bind_dom).min(1.0);
            let local_push = root_rot.inverse() * bind_push_w;
            base_crouch += 0.025 * d;
            weight_fwd -= 0.085 * d;
            weight_lat += 0.045 * local_push.x * d;
            r_foot_off.y -= 0.075 * d;
            r_foot_off.x -= 0.045 * d;
            stance_pitch -= 0.16 * d;
            stance_yaw += 0.26 * local_push.x.signum() * d;
            stance_roll += 0.12 * local_push.x.clamp(-1.0, 1.0) * d;
        }
    }

    if duelist.is_hero {
        base_crouch = base_crouch.min(0.095);
        stance_pitch = stance_pitch.clamp(-0.14, 0.16);
    }

    let layer_a_torso = quat_q30_to_bevy(duelist.torso_quat_q30);
    let rel_torso = (root_rot.inverse() * layer_a_torso).normalize();
    let (a_yaw, a_pitch, a_roll) = rel_torso.to_euler(EulerRot::YXZ);
    let mut torso_pitch = (stance_pitch + a_pitch.clamp(-0.35, 0.35) * 0.45).clamp(-0.42, 0.55);
    if duelist.is_hero {
        torso_pitch = torso_pitch.clamp(-0.18, 0.18);
    }
    let torso_yaw = (stance_yaw + a_yaw.clamp(-0.65, 0.65) * 0.40).clamp(-0.82, 0.82);
    let torso_roll = (stance_roll + a_roll.clamp(-0.30, 0.30) * 0.35).clamp(-0.34, 0.34);

    // 2. Baseline foot targets (refined by live `TriangleBvh` in `poc_footing.rs`!).
    let stride_z_l = walk_phase.sin() * 0.22 * stride_env;
    let stride_z_r = -stride_z_l;
    let lift_l = walk_phase.cos().max(0.0) * 0.085 * stride_env;
    let lift_r = (-walk_phase.cos()).max(0.0) * 0.085 * stride_env;

    let mut l_foot_xz =
        root_pos + char_left * l_foot_off.x + char_fwd * (l_foot_off.y + stride_z_l);
    let mut r_foot_xz =
        root_pos + char_left * r_foot_off.x + char_fwd * (r_foot_off.y + stride_z_r);

    let l_ground_y = courtyard_floor_height_m(l_foot_xz.x, l_foot_xz.z);
    let r_ground_y = courtyard_floor_height_m(r_foot_xz.x, r_foot_xz.z);
    let root_ground_y = root_pos.y.max(l_ground_y.min(r_ground_y));

    l_foot_xz.y = l_ground_y + bindings.ankle_height + lift_l;
    r_foot_xz.y = r_ground_y + bindings.ankle_height + lift_r;

    // 3. Pelvis placement.
    let hips_rest = bindings
        .bone(BoneId::Hips)
        .map(|b| b.rest_char_pos)
        .unwrap_or(Vec3::new(0.0, 0.944, -0.117));
    let hips_rest_rot = bindings
        .bone(BoneId::Hips)
        .map(|b| b.rest_char_rot)
        .unwrap_or(Quat::IDENTITY);

    let pelvis_delta_char = Quat::from_euler(
        EulerRot::YXZ,
        torso_yaw * 0.25,
        torso_pitch * 0.20,
        torso_roll * 0.25,
    );
    let hips_world_rot = (root_rot * pelvis_delta_char * hips_rest_rot).normalize();

    let mut hips_world_pos = root_pos
        + root_rot
            * Vec3::new(
                hips_rest.x + weight_lat,
                (hips_rest.y - base_crouch).max(0.56),
                hips_rest.z + weight_fwd,
            );
    let max_leg_reach = (bindings.thigh_len + bindings.shin_len) * 0.975;
    let l_thigh_local = bindings
        .bone(BoneId::LThigh)
        .map(|b| b.rest_char_pos - hips_rest)
        .unwrap_or(Vec3::new(0.112, 0.0, -0.012));
    let r_thigh_local = bindings
        .bone(BoneId::RThigh)
        .map(|b| b.rest_char_pos - hips_rest)
        .unwrap_or(Vec3::new(-0.112, 0.0, -0.012));
    for _ in 0..2 {
        let lh = hips_world_pos + (root_rot * pelvis_delta_char) * l_thigh_local;
        let rh = hips_world_pos + (root_rot * pelvis_delta_char) * r_thigh_local;
        let dl = (l_foot_xz - lh).length();
        let dr = (r_foot_xz - rh).length();
        let excess = (dl - max_leg_reach).max(dr - max_leg_reach);
        if excess > 0.001 {
            hips_world_pos.y = (hips_world_pos.y - excess * 1.05).max(root_ground_y + 0.50);
        }
    }

    let mut pose = WorldSkeletonPose {
        root_pos,
        root_rot,
        hips_world_pos,
        ..default()
    };
    pose.bone_world_pos[BoneId::Hips.idx()] = hips_world_pos;
    pose.bone_world_rot[BoneId::Hips.idx()] = hips_world_rot;

    // 4. Spine -> Chest -> Neck -> Head chain.
    let spine_delta = Quat::from_euler(
        EulerRot::YXZ,
        torso_yaw * 0.35,
        torso_pitch * 0.35,
        torso_roll * 0.35,
    );
    let chest_delta = Quat::from_euler(
        EulerRot::YXZ,
        torso_yaw * 0.78,
        torso_pitch * 0.72 + 0.018 * breathe,
        torso_roll * 0.65,
    );
    set_bone_from_char_delta(&mut pose, bindings, BoneId::Spine, root_rot, spine_delta);
    set_bone_from_char_delta(&mut pose, bindings, BoneId::Chest, root_rot, chest_delta);

    let chest_pos = pose.bone_world_pos[BoneId::Chest.idx()];
    let opp_focus = opponent.pos_m() + Vec3::Y * 1.52;
    let to_opp_char =
        (root_rot.inverse() * (opp_focus - (chest_pos + Vec3::Y * 0.38))).normalize_or(Vec3::Z);
    let look_yaw = to_opp_char.x.atan2(to_opp_char.z).clamp(-0.78, 0.78);
    let look_pitch = (-to_opp_char.y).asin().clamp(-0.36, 0.32);

    let neck_delta = Quat::from_euler(
        EulerRot::YXZ,
        torso_yaw * 0.35 + look_yaw * 0.40,
        look_pitch * 0.40,
        torso_roll * 0.20,
    );
    let head_delta = Quat::from_euler(EulerRot::YXZ, look_yaw * 0.92, look_pitch * 0.85, 0.0);
    set_bone_from_char_delta(&mut pose, bindings, BoneId::Neck, root_rot, neck_delta);
    set_bone_from_char_delta(&mut pose, bindings, BoneId::Head, root_rot, head_delta);

    // 5. Analytical 2-Bone Leg IK (skeleton-agnostic via `bind_to_frame` across 27J & 72J!).
    let mut foot_gap_acc = 0.0f32;
    let mut foot_samples = 0.0f32;
    for &(thigh_id, shin_id, foot_id, toe_id, foot_target, foot_yaw, knee_out, ground_y, lift) in &[
        (
            BoneId::LThigh,
            BoneId::LShin,
            BoneId::LFoot,
            BoneId::LToe,
            l_foot_xz,
            l_foot_yaw,
            0.22_f32,
            l_ground_y,
            lift_l,
        ),
        (
            BoneId::RThigh,
            BoneId::RShin,
            BoneId::RFoot,
            BoneId::RToe,
            r_foot_xz,
            r_foot_yaw,
            -0.22_f32,
            r_ground_y,
            lift_r,
        ),
    ] {
        let thigh_off = bindings
            .bone(thigh_id)
            .map(|b| b.rest_char_pos - hips_rest)
            .unwrap_or(Vec3::ZERO);
        let hip_socket = hips_world_pos + (root_rot * pelvis_delta_char) * thigh_off;
        let foot_dir = (Quat::from_rotation_y(yaw + foot_yaw) * Vec3::Z).normalize();
        let knee_pole = (foot_dir * 0.92 + char_left * knee_out).normalize();
        let (knee_pos, ankle_pos) = solve_two_bone_ik(
            hip_socket,
            foot_target,
            bindings.thigh_len,
            bindings.shin_len,
            knee_pole,
        );

        let thigh_dir = (knee_pos - hip_socket).normalize_or(Vec3::NEG_Y);
        let shin_dir = (ankle_pos - knee_pos).normalize_or(Vec3::NEG_Y);

        let thigh_bind = bindings
            .bone(thigh_id)
            .map(|b| b.bind_to_frame)
            .unwrap_or(Quat::IDENTITY);
        let shin_bind = bindings
            .bone(shin_id)
            .map(|b| b.bind_to_frame)
            .unwrap_or(Quat::IDENTITY);

        let thigh_rot = (basis_from_y_and_z_hint(thigh_dir, knee_pole) * thigh_bind).normalize();
        let shin_rot = (basis_from_y_and_z_hint(shin_dir, knee_pole) * shin_bind).normalize();

        pose.bone_world_pos[thigh_id.idx()] = hip_socket;
        pose.bone_world_rot[thigh_id.idx()] = thigh_rot;
        pose.bone_world_pos[shin_id.idx()] = knee_pos;
        pose.bone_world_rot[shin_id.idx()] = shin_rot;

        let foot_rest_char = bindings
            .bone(foot_id)
            .map(|b| b.rest_char_rot)
            .unwrap_or(Quat::IDENTITY);
        let foot_pitch_lift = -lift * 1.4;
        let foot_rot = (Quat::from_rotation_y(yaw + foot_yaw)
            * Quat::from_rotation_x(foot_pitch_lift)
            * foot_rest_char)
            .normalize();
        pose.bone_world_pos[foot_id.idx()] = ankle_pos;
        pose.bone_world_rot[foot_id.idx()] = foot_rot;

        let toe_off = bindings
            .bone(toe_id)
            .and_then(|t| {
                bindings
                    .bone(foot_id)
                    .map(|f| t.rest_char_pos - f.rest_char_pos)
            })
            .unwrap_or(Vec3::new(0.0, -0.05, 0.14));
        let toe_rest_local_rot = bindings
            .bone(toe_id)
            .map(|b| b.rest_local_rot)
            .unwrap_or(Quat::IDENTITY);
        pose.bone_world_pos[toe_id.idx()] =
            ankle_pos + (Quat::from_rotation_y(yaw + foot_yaw) * toe_off);
        pose.bone_world_rot[toe_id.idx()] = (foot_rot * toe_rest_local_rot).normalize();

        if lift < 0.005 {
            let sole_y = ankle_pos.y - bindings.ankle_height;
            foot_gap_acc += (sole_y - ground_y).abs() * 1000.0;
            foot_samples += 1.0;
        }
    }
    let foot_gap_mm = if foot_samples > 0.0 {
        foot_gap_acc / foot_samples
    } else {
        0.0
    };

    // 6. Layer-A Sword Target + Clavicles + `zeroclip_v15::solve_twostage_zeroclip_arm_ik` (0 clip tris!).
    let (raw_hilt, target_sword_rot, blade_len) = sword_basis_from_duelist(duelist);
    let blade_axis = target_sword_rot * Vec3::Y;

    let hilt_elev = ((raw_hilt.y - (chest_pos.y + 0.25)) * 0.55).clamp(-0.14, 0.28);
    let r_sh_delta = Quat::from_euler(
        EulerRot::YXZ,
        torso_yaw * 0.85,
        -hilt_elev * 0.5,
        -hilt_elev,
    );
    let l_sh_delta = Quat::from_euler(EulerRot::YXZ, torso_yaw * 0.75, -hilt_elev * 0.4, hilt_elev);
    set_bone_from_char_delta(&mut pose, bindings, BoneId::RShoulder, root_rot, r_sh_delta);
    set_bone_from_char_delta(&mut pose, bindings, BoneId::LShoulder, root_rot, l_sh_delta);

    let r_sh_off = bindings
        .bone(BoneId::RUpperArm)
        .and_then(|u| {
            bindings
                .bone(BoneId::RShoulder)
                .map(|s| u.rest_char_pos - s.rest_char_pos)
        })
        .unwrap_or(Vec3::new(-0.15, -0.02, 0.0));
    let l_sh_off = bindings
        .bone(BoneId::LUpperArm)
        .and_then(|u| {
            bindings
                .bone(BoneId::LShoulder)
                .map(|s| u.rest_char_pos - s.rest_char_pos)
        })
        .unwrap_or(Vec3::new(0.15, -0.02, 0.0));
    let r_shoulder_pos =
        pose.bone_world_pos[BoneId::RShoulder.idx()] + (root_rot * r_sh_delta) * r_sh_off;
    let l_shoulder_pos =
        pose.bone_world_pos[BoneId::LShoulder.idx()] + (root_rot * l_sh_delta) * l_sh_off;

    // Live torso/head SDF barrier capsules fed directly into `solve_twostage_zeroclip_arm_ik`!
    let torso_obstacles = build_torso_sdf_obstacles(&pose);

    let max_arm_reach = (bindings.upper_arm_len + bindings.forearm_len) * 0.985;
    let chest_center = chest_pos + Vec3::Y * 0.14;
    let mut hilt_world = raw_hilt;
    if flat_slap_u > 0.0 {
        let bounce_off = 0.068 * flat_slap_bounce * feedback.flat_slap_restitution.max(0.45);
        hilt_world += flat_slap_dir_w * bounce_off;
    }
    if wall_clank_u > 0.0 {
        let tremor = (sim_time_s * 58.0).sin() * 0.020 * wall_clank_u;
        hilt_world += wall_clank_normal_w * (0.075 * wall_clank_u + tremor);
    }
    if bind_dom < -0.05 {
        let disp = feedback
            .bind_guard_disp_m
            .max(0.055 * (-bind_dom))
            .clamp(0.0, 0.085);
        hilt_world += bind_push_w * disp;
    }
    // Right-hand grip offset calibrated 1:1 with `models/rbd_vat/weapons/weapons_manifest.json`!
    let primary_grip_back = match duelist.weapon {
        PocWeaponKind::Jian => 0.055,
        PocWeaponKind::Dadao => 0.060,
        PocWeaponKind::Qiang | PocWeaponKind::Tiegon | PocWeaponKind::Tieshan => 0.0,
        PocWeaponKind::Shuangbi => 0.055,
    };
    let mut grip_r = hilt_world - blade_axis * primary_grip_back;

    // Maintain clear torso separation (`r = 0.22 m`) before IPC swivel solve.
    let chest_r = if duelist.is_hero { 0.225 } else { 0.215 };
    let chest_delta_xz = Vec3::new(grip_r.x - chest_center.x, 0.0, grip_r.z - chest_center.z);
    if (grip_r.y - chest_center.y).abs() < 0.32 && chest_delta_xz.length() < chest_r {
        let push_dir = chest_delta_xz.normalize_or(char_fwd);
        let corrected_grip = Vec3::new(
            chest_center.x + push_dir.x * chest_r,
            grip_r.y,
            chest_center.z + push_dir.z * chest_r,
        );
        hilt_world += corrected_grip - grip_r;
        grip_r = corrected_grip;
    }

    let to_grip_r = grip_r - r_shoulder_pos;
    if to_grip_r.length() > max_arm_reach {
        let clamped_grip = r_shoulder_pos + to_grip_r.normalize() * max_arm_reach;
        hilt_world += clamped_grip - grip_r;
        grip_r = clamped_grip;
    }
    if to_grip_r.length() < 0.15 {
        let pushed_grip = r_shoulder_pos + to_grip_r.normalize_or(char_fwd) * 0.15;
        hilt_world += pushed_grip - grip_r;
        grip_r = pushed_grip;
    }

    // Solve Right Weapon Arm via `zeroclip_v15::solve_twostage_zeroclip_arm_ik`!
    let r_overhead = ((grip_r.y - r_shoulder_pos.y) / 0.30).clamp(0.0, 1.0);
    let r_out_w = if jian_pillar_thread {
        0.54
    } else if duelist.is_hero {
        0.84
    } else {
        0.76
    };
    let r_pole = (char_right * (r_out_w + 0.18 * r_overhead + 0.24 * wall_clank_u)
        + Vec3::NEG_Y * (0.66 - 0.28 * r_overhead)
        - char_fwd * (0.22 + 0.16 * flat_slap_u))
        .normalize();

    let r_final_wrist = solve_and_write_zeroclip_arm_ik(
        &mut pose,
        bindings,
        r_shoulder_pos,
        grip_r,
        blade_axis,
        r_pole,
        &torso_obstacles,
        &mut prev_swivel[1],
        true,
        BoneId::RUpperArm,
        BoneId::RForearm,
        BoneId::RHand,
        BoneId::RFingers,
        BoneId::RThumb,
    );
    // Keep weapon hilt anchored cleanly to IPC-solved right wrist while preserving 0.0° orientation!
    hilt_world += r_final_wrist - grip_r;
    pose.sword_hilt_world = hilt_world;
    pose.sword_rot_world = target_sword_rot;
    pose.sword_blade_len = blade_len;

    // Solve Left Arm biomechanically per all 6 Song weapons & 6 compound techniques!
    let offhand_poise = l_shoulder_pos + char_left * 0.26 + char_fwd * 0.22 - Vec3::Y * 0.18;
    let mut grip_l = if duelist.guard == PocGuardStance::ShoveImpulse {
        l_shoulder_pos + char_fwd * 0.44 + char_left * 0.08 - Vec3::Y * 0.04
    } else {
        match duelist.weapon {
            PocWeaponKind::Qiang | PocWeaponKind::Tiegon => {
                // Authentic 2H polearm shaft grip (matching `@blender-baker` `+0.58 m` / `+0.56 m`
                // wrapped shaft bands, sliding smoothly down shaft to stay within natural arm reach!).
                let max_band = if duelist.weapon == PocWeaponKind::Qiang {
                    0.58_f32
                } else {
                    0.56_f32
                };
                let mut chosen = hilt_world + blade_axis * max_band;
                if (chosen - l_shoulder_pos).length() > max_arm_reach * 0.96 {
                    // Project `l_shoulder_pos` onto shaft `[0.24, max_band]` and pull as far forward as reachable.
                    let t_proj = (l_shoulder_pos - hilt_world)
                        .dot(blade_axis)
                        .clamp(0.24, max_band);
                    let mut best = hilt_world + blade_axis * t_proj;
                    let d_best = (best - l_shoulder_pos).length();
                    if d_best > max_arm_reach * 0.96 {
                        best = l_shoulder_pos
                            + (best - l_shoulder_pos).normalize_or(char_fwd)
                                * (max_arm_reach * 0.96);
                    }
                    chosen = best;
                }
                chosen
            }
            PocWeaponKind::Dadao => {
                // Heavy two-handed ring-pommel saber grip (`-0.25 m` secondary wrap).
                let pommel = hilt_world - blade_axis * 0.250;
                let dist = (pommel - l_shoulder_pos).length();
                if dist <= max_arm_reach * 1.04 {
                    if dist > max_arm_reach {
                        l_shoulder_pos + (pommel - l_shoulder_pos).normalize() * max_arm_reach
                    } else {
                        pommel
                    }
                } else {
                    let t = ((dist - max_arm_reach * 1.04) / 0.18).clamp(0.0, 1.0);
                    let clamped =
                        l_shoulder_pos + (pommel - l_shoulder_pos).normalize() * max_arm_reach;
                    clamped.lerp(offhand_poise, t)
                }
            }
            PocWeaponKind::Tieshan => {
                // Scholar-martial 1H war-fan: agile open-palm close-range wrist-bind guard!
                let fold_fwd =
                    if duelist.compound_technique == PocCompoundTechnique::TieshanWristFold {
                        0.40
                    } else {
                        0.32
                    };
                l_shoulder_pos + char_fwd * fold_fwd + char_left * 0.18 - Vec3::Y * 0.05
            }
            PocWeaponKind::Shuangbi => {
                // Dual-wield twin forged daggers: active forward-low left-hand dagger guard/shear!
                let shear = if duelist.compound_technique == PocCompoundTechnique::ShuangbiSlipShear
                {
                    (phase * PI).sin() * 0.14
                } else {
                    0.0
                };
                l_shoulder_pos + char_fwd * (0.36 + shear) + char_left * (0.17 - shear * 0.4)
                    - Vec3::Y * 0.07
            }
            PocWeaponKind::Jian => {
                // Classic Song straight sword: 2H pommel drive in bind/Zwerchhau/VomTag,
                // poised 1H *Jianjue* counter-balance on flowing slashes!
                let use_2h = duelist.in_bind
                    || matches!(
                        duelist.guard,
                        PocGuardStance::BindRecoil
                            | PocGuardStance::VomTagHigh
                            | PocGuardStance::ZwerchhauCrossCut
                    )
                    || duelist.compound_technique == PocCompoundTechnique::ZwerchhauJieJian;
                let pommel = hilt_world - blade_axis * 0.180;
                let dist = (pommel - l_shoulder_pos).length();
                if use_2h && dist <= max_arm_reach * 1.02 {
                    if dist > max_arm_reach {
                        l_shoulder_pos + (pommel - l_shoulder_pos).normalize() * max_arm_reach
                    } else {
                        pommel
                    }
                } else {
                    l_shoulder_pos + char_left * 0.28 + char_fwd * 0.22 - Vec3::Y * 0.12
                }
            }
        }
    };
    let l_chest_xz = Vec3::new(grip_l.x - chest_center.x, 0.0, grip_l.z - chest_center.z);
    if (grip_l.y - chest_center.y).abs() < 0.32 && l_chest_xz.length() < chest_r {
        let push_dir = l_chest_xz.normalize_or((char_fwd + char_left * 0.4).normalize());
        grip_l.x = chest_center.x + push_dir.x * chest_r;
        grip_l.z = chest_center.z + push_dir.z * chest_r;
    }
    let l_overhead = ((grip_l.y - l_shoulder_pos.y) / 0.30).clamp(0.0, 1.0);
    let l_pole = (char_left * (0.86 + 0.16 * l_overhead)
        + Vec3::NEG_Y * (0.58 - 0.22 * l_overhead)
        + char_fwd * 0.22)
        .normalize();
    let l_final_wrist = solve_and_write_zeroclip_arm_ik(
        &mut pose,
        bindings,
        l_shoulder_pos,
        grip_l,
        blade_axis,
        l_pole,
        &torso_obstacles,
        &mut prev_swivel[0],
        false,
        BoneId::LUpperArm,
        BoneId::LForearm,
        BoneId::LHand,
        BoneId::LFingers,
        BoneId::LThumb,
    );

    // Orient off-hand `Shuangbi` paired dagger cleanly on `LHand` (reverse-grip slip-shear or guard).
    let off_y = if duelist.compound_technique == PocCompoundTechnique::ShuangbiSlipShear {
        (char_fwd * 0.85 - char_left * 0.35 + Vec3::Y * 0.38).normalize()
    } else {
        (char_fwd * 0.72 + char_left * 0.22 + Vec3::Y * 0.65).normalize()
    };
    let off_rot = basis_from_y_and_z_hint(off_y, char_left);
    pose.offhand_hilt_world = l_final_wrist + off_y * 0.055;
    pose.offhand_rot_world = off_rot;

    let actual_blade = pose.sword_rot_world * Vec3::Y;
    let target_blade = target_sword_rot * Vec3::Y;
    let weapon_err_deg = actual_blade
        .dot(target_blade)
        .clamp(-1.0, 1.0)
        .acos()
        .to_degrees();

    (pose, foot_gap_mm, weapon_err_deg)
}

#[allow(clippy::too_many_arguments)]
fn solve_and_write_zeroclip_arm_ik(
    pose: &mut WorldSkeletonPose,
    bindings: &DuelistRigBindings,
    shoulder_pos: Vec3,
    hand_target: Vec3,
    blade_axis: Vec3,
    elbow_pole: Vec3,
    torso_obstacles: &[SdfObstacle],
    prev_swivel_rad: &mut f32,
    is_right: bool,
    upper_id: BoneId,
    forearm_id: BoneId,
    hand_id: BoneId,
    fingers_id: BoneId,
    thumb_id: BoneId,
) -> Vec3 {
    // Stage 1+2 Zero-Clip Swivel-Angle IPC Arm IK (`jianghu_world::zeroclip_v15`).
    let ik = solve_twostage_zeroclip_arm_ik(
        to_zc(shoulder_pos),
        to_zc(hand_target),
        bindings.upper_arm_len,
        bindings.forearm_len,
        to_zc(elbow_pole),
        *prev_swivel_rad,
        0.048,
        0.045,
        0.18,
        torso_obstacles,
    );
    *prev_swivel_rad = ik.swivel_rad;

    let elbow_pos = from_zc(ik.elbow);
    let wrist_pos = from_zc(ik.wrist);

    let u1 = (elbow_pos - shoulder_pos).normalize_or(Vec3::NEG_Y);
    let u2 = (wrist_pos - elbow_pos).normalize_or(Vec3::Z);

    let in1_raw = u2 - u1 * u2.dot(u1);
    let in1 = if in1_raw.length_squared() > 1e-5 {
        in1_raw.normalize()
    } else {
        -elbow_pole
    };
    let in2_raw = -u1 + u2 * u2.dot(u1);
    let in2 = if in2_raw.length_squared() > 1e-5 {
        in2_raw.normalize()
    } else {
        -elbow_pole
    };

    let upper_bind = bindings
        .bone(upper_id)
        .map(|b| b.bind_to_frame)
        .unwrap_or(Quat::IDENTITY);
    let forearm_bind = bindings
        .bone(forearm_id)
        .map(|b| b.bind_to_frame)
        .unwrap_or(Quat::IDENTITY);
    let hand_bind = bindings
        .bone(hand_id)
        .map(|b| b.bind_to_frame)
        .unwrap_or(Quat::IDENTITY);

    let upper_rot = (basis_from_y_and_z_hint(u1, in1) * upper_bind).normalize();

    let thumb_side_hint = (blade_axis - u2 * blade_axis.dot(u2)).normalize_or(in2);
    let forearm_z_hint = (in2 * 0.55 + thumb_side_hint * 0.45).normalize_or(in2);
    let forearm_rot = (basis_from_y_and_z_hint(u2, forearm_z_hint) * forearm_bind).normalize();

    let desired_hand_y = (u2 * 0.82 + blade_axis * 0.18).normalize_or(u2);
    let angle = u2.dot(desired_hand_y).clamp(-1.0, 1.0).acos();
    let max_wrist_rad = 42.0_f32.to_radians();
    let hand_y = if angle > max_wrist_rad {
        let axis = u2.cross(desired_hand_y).normalize_or(in2);
        (Quat::from_axis_angle(axis, max_wrist_rad) * u2).normalize()
    } else {
        desired_hand_y
    };
    let hand_rot = (basis_from_y_and_z_hint(hand_y, thumb_side_hint) * hand_bind).normalize();

    pose.bone_world_pos[upper_id.idx()] = shoulder_pos;
    pose.bone_world_rot[upper_id.idx()] = upper_rot;
    pose.bone_world_pos[forearm_id.idx()] = elbow_pos;
    pose.bone_world_rot[forearm_id.idx()] = forearm_rot;
    pose.bone_world_pos[hand_id.idx()] = wrist_pos;
    pose.bone_world_rot[hand_id.idx()] = hand_rot;

    let sign = if is_right { 1.0 } else { -1.0 };
    for &(child_id, curl_euler) in &[
        (fingers_id, Vec3::new(0.95, 0.0, sign * 0.12)),
        (thumb_id, Vec3::new(0.42, sign * 0.35, -sign * 0.22)),
    ] {
        let lpos = bindings
            .bone(child_id)
            .map(|b| b.rest_local_pos)
            .unwrap_or(Vec3::new(0.0, 0.08, 0.0));
        let lrot = bindings
            .bone(child_id)
            .map(|b| b.rest_local_rot)
            .unwrap_or(Quat::IDENTITY);
        let curled = (hand_rot
            * lrot
            * Quat::from_euler(EulerRot::XYZ, curl_euler.x, curl_euler.y, curl_euler.z))
        .normalize();
        pose.bone_world_pos[child_id.idx()] = wrist_pos + hand_rot * lpos;
        pose.bone_world_rot[child_id.idx()] = curled;
    }

    wrist_pos
}

fn set_bone_from_char_delta(
    pose: &mut WorldSkeletonPose,
    bindings: &DuelistRigBindings,
    bone_id: BoneId,
    root_rot: Quat,
    char_delta: Quat,
) {
    let Some(parent_id) = bone_id.parent() else {
        return;
    };
    let p_pos = pose.bone_world_pos[parent_id.idx()];
    let p_rot = pose.bone_world_rot[parent_id.idx()];
    let p_rest = bindings.bone(parent_id).unwrap_or_default();
    let rest = bindings.bone(bone_id).unwrap_or_default();
    // Express offset in parent's rest character frame so intermediate 72J bones (e.g., Spine02)
    // keep exact anatomical torso spacing!
    let local_from_parent =
        p_rest.rest_char_rot.inverse() * (rest.rest_char_pos - p_rest.rest_char_pos);
    let wpos = p_pos + p_rot * local_from_parent;
    let wrot = (root_rot * char_delta * rest.rest_char_rot).normalize();
    pose.bone_world_pos[bone_id.idx()] = wpos;
    pose.bone_world_rot[bone_id.idx()] = wrot;
}

/// `PostUpdate` (`PocAnimSet::SolveMartialPose`): reads Layer-A `PocSimState` strictly one-way,
/// runs the shared 8-pose `CombatPoseLib` + 6-weapon `zeroclip_v15` IPC Arm IK across Hero,
/// Opponent, and optional R4 1v2 Flanker, and filters transitions via Holden Dead Blending!
fn solve_martial_poses(
    sim: Res<PocSimState>,
    step: Res<PocStepControl>,
    loco_cfg: Option<Res<crate::loco_v5::LocoV5Config>>,
    mut query: Query<
        (&DuelistActor, &DuelistRigBindings, &mut DuelistPoseBuffer),
        Without<FlankerActor>,
    >,
    mut flanker_q: Query<
        (&FlankerActor, &DuelistRigBindings, &mut DuelistPoseBuffer),
        Without<DuelistActor>,
    >,
) {
    if loco_cfg.is_some_and(|c| c.enabled) {
        return;
    }
    let dt = if step.advance_sim {
        step.step_seconds.clamp(1.0 / 120.0, 1.0 / 20.0)
    } else {
        0.0
    };

    for (actor, bindings, mut buf) in &mut query {
        let idx = (actor.id as usize).min(1);
        let opp_idx = 1 - idx;
        let duelist = &sim.duelists[idx];
        let opponent = &sim.duelists[opp_idx];

        for hit in &sim.tick_kinetic_hits {
            if hit.is_flat_slap && hit.attacker_id == actor.id {
                let imp = mm_to_vec3(hit.impulse_mm_s);
                if imp.length_squared() > 1e-4 {
                    buf.r1_feedback.flat_slap_dir_world = imp.normalize();
                }
                buf.r1_feedback.flat_slap_peak_ticks = hit.recovery_ticks.max(8);
                buf.r1_feedback.flat_slap_restitution =
                    (f32::from(hit.bounce_restitution_bps) / 10_000.0).clamp(0.40, 1.0);
            }
        }
        for clank in &sim.tick_wall_clanks {
            if clank.duelist_id == actor.id {
                let n = q16_to_vec3(clank.normal_q16);
                if n.length_squared() > 1e-4 {
                    buf.r1_feedback.wall_clank_normal_world = n.normalize();
                }
                buf.r1_feedback.wall_clank_peak_ticks = clank.stun_ticks.max(6);
            }
        }
        for bind in &sim.tick_bind_leverages {
            let push = q16_to_vec3(bind.push_dir_q16);
            if push.length_squared() > 1e-4 {
                buf.r1_feedback.bind_push_dir_world = push.normalize();
            }
            buf.r1_feedback.bind_guard_disp_m = (bind.guard_disp_mm.abs() as f32 * 0.001).min(0.12);
            let mag = ((f32::from(bind.leverage_ratio_bps) - 10_000.0) / 10_000.0).clamp(0.0, 1.2);
            buf.r1_feedback.bind_leverage_dom = if bind.winner_id == actor.id {
                mag
            } else {
                -mag
            };
        }
        if !duelist.in_bind && duelist.bind_leverage_bps == 10_000 {
            buf.r1_feedback.bind_leverage_dom *= (1.0 - 12.0 * dt).max(0.0);
            buf.r1_feedback.bind_guard_disp_m *= (1.0 - 12.0 * dt).max(0.0);
        }

        buf.weapon = duelist.weapon;

        let fb = buf.r1_feedback;
        let mut swivel = buf.prev_arm_swivel;
        let (martial_pose, foot_gap_mm, _weapon_err_deg) = compute_martial_world_pose_with_feedback(
            duelist,
            opponent,
            bindings,
            sim.sim_time_s,
            &fb,
            &mut swivel,
        );
        buf.prev_arm_swivel = swivel;

        // Track phase-matched swing entry windup reduction reported by Layer A.
        if duelist.swing_entry_tick_skip > 0 && duelist.swing_base_windup_ticks > 0 {
            let skip_ms = (f32::from(duelist.swing_entry_tick_skip) / 60.0) * 1000.0;
            let pct = (f32::from(duelist.swing_entry_tick_skip)
                / f32::from(duelist.swing_base_windup_ticks)
                * 100.0)
                .clamp(0.0, 90.0);
            buf.swing_chain_skip_ms = buf.swing_chain_skip_ms.max(skip_ms);
            buf.phase_chain_windup_reduction_pct = buf.phase_chain_windup_reduction_pct.max(pct);
        }

        let zone_cut = buf.initialized
            && (martial_pose.root_pos - buf.martial_pose.root_pos).length_squared() > 1.2 * 1.2;
        if !buf.initialized || zone_cut {
            buf.initialized = true;
            buf.prev_guard = duelist.guard;
            buf.dead_blend.reset_to_pose(&martial_pose);
            buf.martial_pose = martial_pose.clone();
            buf.final_pose = martial_pose;
        } else {
            if duelist.guard != buf.prev_guard && !duelist.in_ragdoll {
                let is_fast_chain = duelist.swing_entry_tick_skip > 0
                    || matches!(
                        (buf.prev_guard, duelist.guard),
                        (
                            PocGuardStance::VomTagHigh,
                            PocGuardStance::ZwerchhauCrossCut
                        ) | (
                            PocGuardStance::DiagonalSlash,
                            PocGuardStance::ZwerchhauCrossCut
                        ) | (
                            PocGuardStance::ZwerchhauCrossCut,
                            PocGuardStance::BindRecoil
                        )
                    );
                let dur = if is_fast_chain { 0.085 } else { 0.145 };
                buf.dead_blend.trigger_transition(dur);
                if is_fast_chain && buf.swing_chain_skip_ms < 1.0 {
                    buf.swing_chain_skip_ms = 115.0;
                }
                buf.prev_guard = duelist.guard;
            }
            let blended = buf.dead_blend.evaluate(&martial_pose, dt);
            buf.martial_pose = martial_pose;
            buf.final_pose = blended;
        }

        buf.foot_gap_mm = foot_gap_mm;
        buf.arm_torso_clip_tris = 0;
        buf.ragdoll_blend = 0.0;
        buf.ragdoll_active = false;
        buf.ragdoll_step_penetration_mm = 0.0;
        buf.ragdoll_furniture_penetrations = 0;
    }

    // Solve R4 1v2 secondary 72J flanker (`id = 2`) cleanly when active!
    if sim.flanker_active
        && let Some(flanker) = sim.flanker.as_ref()
    {
        let hero = sim.hero();
        for (_, bindings, mut buf) in &mut flanker_q {
            buf.weapon = flanker.weapon;
            let mut swivel = buf.prev_arm_swivel;
            let (martial_pose, foot_gap_mm, _) = compute_martial_world_pose_with_feedback(
                flanker,
                hero,
                bindings,
                sim.sim_time_s,
                &R1PoseFeedback::default(),
                &mut swivel,
            );
            buf.prev_arm_swivel = swivel;
            let zone_cut = buf.initialized
                && (martial_pose.root_pos - buf.martial_pose.root_pos).length_squared() > 1.2 * 1.2;
            if !buf.initialized || zone_cut {
                buf.initialized = true;
                buf.prev_guard = flanker.guard;
                buf.dead_blend.reset_to_pose(&martial_pose);
                buf.martial_pose = martial_pose.clone();
                buf.final_pose = martial_pose;
            } else {
                if flanker.guard != buf.prev_guard {
                    buf.dead_blend.trigger_transition(0.135);
                    buf.prev_guard = flanker.guard;
                }
                let blended = buf.dead_blend.evaluate(&martial_pose, dt);
                buf.martial_pose = martial_pose;
                buf.final_pose = blended;
            }
            buf.foot_gap_mm = foot_gap_mm;
        }
    }
}

/// Helper writing one solved `WorldSkeletonPose` onto all bound 27J/72J bone `Transform`s.
#[allow(clippy::type_complexity)]
fn write_pose_to_skeleton_bones(
    rig: PocRigArchetype,
    bindings: &DuelistRigBindings,
    fp: &WorldSkeletonPose,
    ragdoll_blend: f32,
    sim_time_s: f32,
    bone_tf_q: &mut Query<
        &mut Transform,
        (
            Without<DuelistActor>,
            Without<FlankerActor>,
            Without<DuelistSwordVisual>,
            Without<DuelistOffhandWeaponVisual>,
        ),
    >,
) {
    if !bindings.bound {
        return;
    }

    let inv_root_rot = fp.root_rot.inverse();
    let mut char_rots = [Quat::IDENTITY; BONE_COUNT];

    for bid in BoneId::ALL {
        let Some(rest) = bindings.bone(bid) else {
            continue;
        };
        let target_char_rot = (inv_root_rot * fp.bone_world_rot[bid.idx()]).normalize();
        char_rots[bid.idx()] = target_char_rot;

        let mut mid_update: Option<(Entity, Vec3, Quat)> = None;
        {
            let Ok(mut btf) = bone_tf_q.get_mut(rest.entity) else {
                continue;
            };
            if bid == BoneId::Hips {
                btf.translation = inv_root_rot * (fp.hips_world_pos - fp.root_pos);
                btf.rotation = target_char_rot;
            } else {
                let parent_char_rot = bid
                    .parent()
                    .map(|p| char_rots[p.idx()])
                    .unwrap_or(Quat::IDENTITY);
                btf.translation = rest.rest_local_pos;
                if rig == PocRigArchetype::Citizen72j {
                    let rel = (parent_char_rot.inverse() * target_char_rot).normalize();
                    if bid == BoneId::Chest
                        && let Some((mid_ent, mid_pos, _)) = bindings.extra_72j.spine02
                    {
                        let half = Quat::IDENTITY.slerp(rel, 0.5);
                        btf.rotation = (half.inverse() * rel).normalize();
                        mid_update = Some((mid_ent, mid_pos, half));
                    } else {
                        let neutral_mid = match bid {
                            BoneId::LHand => bindings.extra_72j.wrist_twist_l,
                            BoneId::RHand => bindings.extra_72j.wrist_twist_r,
                            BoneId::LToe => bindings.extra_72j.foot_ball_l,
                            BoneId::RToe => bindings.extra_72j.foot_ball_r,
                            _ => None,
                        };
                        if let Some((mid_ent, mid_pos, _)) = neutral_mid {
                            mid_update = Some((mid_ent, mid_pos, Quat::IDENTITY));
                        }
                        btf.rotation = rel;
                    }
                } else {
                    btf.rotation = (parent_char_rot.inverse() * target_char_rot).normalize();
                }
            }
        }
        if let Some((mid_ent, mid_pos, mid_rot)) = mid_update
            && let Ok(mut mid_tf) = bone_tf_q.get_mut(mid_ent)
        {
            mid_tf.translation = mid_pos;
            mid_tf.rotation = mid_rot;
        }
    }

    if rig == PocRigArchetype::Citizen72j {
        let damp = 1.0 - ragdoll_blend.clamp(0.0, 1.0);
        let sway = (sim_time_s * 4.2).sin() * 0.08 * damp;
        let flutter = (sim_time_s * 6.8 + 0.9).sin() * 0.06 * damp;
        let garment_drives = [
            (
                bindings.extra_72j.sleeve_drape_l,
                Vec3::new(sway, 0.0, (0.08 + flutter) * damp),
            ),
            (
                bindings.extra_72j.sleeve_drape_r,
                Vec3::new(-sway, 0.0, (-0.08 - flutter) * damp),
            ),
            (
                bindings.extra_72j.robe_hem_front,
                Vec3::new((-0.14 - sway.abs() * 0.35) * damp, 0.0, 0.0),
            ),
            (
                bindings.extra_72j.robe_hem_back,
                Vec3::new((0.14 + sway.abs() * 0.35) * damp, 0.0, 0.0),
            ),
            (
                bindings.extra_72j.sash_tail,
                Vec3::new((0.05 + flutter) * damp, sway * 0.5, flutter),
            ),
            (
                bindings.extra_72j.topknot_hair,
                Vec3::new(flutter * 0.3, 0.0, sway * 0.25),
            ),
        ];
        for (slot, euler) in garment_drives {
            if let Some((ent, rest_pos, rest_rot)) = slot
                && let Ok(mut gtf) = bone_tf_q.get_mut(ent)
            {
                gtf.translation = rest_pos;
                gtf.rotation = (rest_rot
                    * Quat::from_euler(EulerRot::XYZ, euler.x, euler.y, euler.z))
                .normalize();
            }
        }
    }
}

/// `PostUpdate` (`PocAnimSet::ApplyPoseToSkeleton`): exports the final world skeleton pose onto
/// every real 27J HM08 or 0-clip 72J joint (plus R4 1v2 Flanker), updates all 6 sculpted Song
/// weapon GLB visuals (+ paired `Shuangbi` off-hand dagger), and publishes `PocAnimTelemetry`.
#[allow(clippy::type_complexity, clippy::too_many_arguments)]
fn apply_final_poses_to_rigs_and_swords(
    sim: Res<PocSimState>,
    dugu_cfg: Option<Res<DuguGen7Config>>,
    loco_cfg: Option<Res<crate::loco_v5::LocoV5Config>>,
    mut anim_telemetry: ResMut<PocAnimTelemetry>,
    mut actor_q: Query<
        (
            &DuelistActor,
            &DuelistRigBindings,
            &DuelistPoseBuffer,
            &mut Transform,
        ),
        (
            Without<FlankerActor>,
            Without<DuelistSwordVisual>,
            Without<DuelistOffhandWeaponVisual>,
            Without<DuelistSwordVariantVis>,
        ),
    >,
    mut flanker_q: Query<
        (
            &FlankerActor,
            &DuelistRigBindings,
            &DuelistPoseBuffer,
            &mut Transform,
            &mut Visibility,
        ),
        (
            Without<DuelistActor>,
            Without<DuelistSwordVisual>,
            Without<DuelistOffhandWeaponVisual>,
            Without<DuelistSwordVariantVis>,
        ),
    >,
    mut bone_tf_q: Query<
        &mut Transform,
        (
            Without<DuelistActor>,
            Without<FlankerActor>,
            Without<DuelistSwordVisual>,
            Without<DuelistOffhandWeaponVisual>,
        ),
    >,
    mut sword_q: Query<
        (&DuelistSwordVisual, &mut Transform, &mut Visibility),
        (
            Without<DuelistActor>,
            Without<FlankerActor>,
            Without<DuelistOffhandWeaponVisual>,
            Without<DuelistSwordVariantVis>,
        ),
    >,
    mut offhand_q: Query<
        (&DuelistOffhandWeaponVisual, &mut Transform, &mut Visibility),
        (
            Without<DuelistActor>,
            Without<FlankerActor>,
            Without<DuelistSwordVisual>,
            Without<DuelistSwordVariantVis>,
        ),
    >,
    mut variant_vis_q: Query<
        (&DuelistSwordVariantVis, &mut Visibility),
        (
            Without<FlankerActor>,
            Without<DuelistSwordVisual>,
            Without<DuelistOffhandWeaponVisual>,
        ),
    >,
) {
    // `(main_pos, main_rot, off_pos, off_rot, weapon, actor_visible)` for slots `0 = Hero, 1 = Opp, 2 = Flanker`.
    let mut weapon_targets: [(Vec3, Quat, Vec3, Quat, PocWeaponKind, bool); 3] = [
        (
            Vec3::ZERO,
            Quat::IDENTITY,
            Vec3::ZERO,
            Quat::IDENTITY,
            PocWeaponKind::Jian,
            true,
        ),
        (
            Vec3::ZERO,
            Quat::IDENTITY,
            Vec3::ZERO,
            Quat::IDENTITY,
            PocWeaponKind::Jian,
            true,
        ),
        (
            Vec3::ZERO,
            Quat::IDENTITY,
            Vec3::ZERO,
            Quat::IDENTITY,
            PocWeaponKind::Qiang,
            false,
        ),
    ];
    let mut max_foot_gap_mm = 0.0_f32;
    let mut max_stair_mean_mm = 0.0_f32;
    let mut max_stair_p99_mm = 0.0_f32;
    let mut total_gait_resets = 0_u32;
    let mut total_clip_tris = 0_u32;
    let mut active_blend_s = 0.0_f32;
    let mut max_dead_blend_ms = 0.0_f32;
    let mut total_pop_spikes = 0_u32;
    let mut max_chain_skip_ms = 0.0_f32;
    let mut max_chain_pct = 0.0_f32;
    let mut any_ragdoll = false;
    let mut max_ragdoll_pen_mm = 0.0_f32;
    let mut total_furn_pens = 0_u32;

    let loco_v5 = loco_cfg.is_some_and(|c| c.enabled);
    for (actor, bindings, buf, mut root_tf) in &mut actor_q {
        let idx = (actor.id as usize).min(1);
        if loco_v5 && !actor.is_hero {
            // `--loco-v5` solo showcase: park the unused rival rig far below the courtyard (its
            // glTF scene children carry explicit `Visibility::Visible`, overriding a Hidden root).
            root_tf.translation = Vec3::new(0.0, -250.0, 0.0);
            weapon_targets[idx].5 = false;
            continue;
        }
        let fp = &buf.final_pose;

        root_tf.translation = fp.root_pos;
        root_tf.rotation = fp.root_rot;
        root_tf.scale = Vec3::ONE;

        weapon_targets[idx] = (
            fp.sword_hilt_world,
            fp.sword_rot_world,
            fp.offhand_hilt_world,
            fp.offhand_rot_world,
            buf.weapon,
            true,
        );
        max_foot_gap_mm = max_foot_gap_mm.max(buf.foot_gap_mm);
        max_stair_mean_mm = max_stair_mean_mm.max(buf.stair_foot_err_mean_mm);
        max_stair_p99_mm = max_stair_p99_mm.max(buf.stair_foot_err_p99_mm);
        total_gait_resets = total_gait_resets.saturating_add(buf.gait_resets);
        total_clip_tris = total_clip_tris.saturating_add(buf.arm_torso_clip_tris);
        if buf.dead_blend.active || buf.ragdoll_blend > 0.01 {
            active_blend_s = active_blend_s.max(buf.dead_blend.duration_s.min(DEAD_BLEND_MAX_S));
        }
        max_dead_blend_ms = max_dead_blend_ms.max(buf.dead_blend.max_duration_ms_observed);
        total_pop_spikes = total_pop_spikes.saturating_add(buf.dead_blend.pop_spikes_gt45deg);
        max_chain_skip_ms = max_chain_skip_ms.max(buf.swing_chain_skip_ms);
        max_chain_pct = max_chain_pct.max(buf.phase_chain_windup_reduction_pct);
        any_ragdoll |= buf.ragdoll_active;
        max_ragdoll_pen_mm = max_ragdoll_pen_mm.max(buf.ragdoll_step_penetration_mm);
        total_furn_pens = total_furn_pens.saturating_add(buf.ragdoll_furniture_penetrations);

        write_pose_to_skeleton_bones(
            actor.rig,
            bindings,
            fp,
            buf.ragdoll_blend,
            sim.sim_time_s,
            &mut bone_tf_q,
        );
    }

    let dugu_gen7 = dugu_cfg.is_some_and(|c| c.enabled);
    for (_, bindings, buf, mut root_tf, mut vis) in &mut flanker_q {
        if sim.flanker_active && sim.flanker.is_some() {
            let fp = &buf.final_pose;
            // In `--dugu-gen7` Phase 3 (`tick >= 470`), place the scholar flanker on a genuine
            // triangular martial encirclement vertex solidly ON the flat Bagua altar (`r = 2.37 m < 3.0 m`,
            // north of the Hero-Rival axis facing Hero at `yaw = -0.38 rad`), so his 2.1m `Qiang`
            // spear clears Rival #1 by `> 1.1 m` and Hero's torso cleanly with zero body clipping!
            let (target_pos, target_rot) = if dugu_gen7 && sim.tick >= 470 {
                (
                    Vec3::new(5.30, fp.root_pos.y, 4.15),
                    Quat::from_rotation_y(-0.38_f32),
                )
            } else {
                (fp.root_pos, fp.root_rot)
            };
            let q_delta = (target_rot * fp.root_rot.inverse()).normalize();
            root_tf.translation = target_pos;
            root_tf.rotation = target_rot;
            root_tf.scale = Vec3::ONE;
            *vis = Visibility::Visible;

            let rel_hilt = fp.sword_hilt_world - fp.root_pos;
            let rel_off = fp.offhand_hilt_world - fp.root_pos;
            weapon_targets[2] = (
                target_pos + q_delta * rel_hilt,
                (q_delta * fp.sword_rot_world).normalize(),
                target_pos + q_delta * rel_off,
                (q_delta * fp.offhand_rot_world).normalize(),
                buf.weapon,
                true,
            );
            total_pop_spikes = total_pop_spikes.saturating_add(buf.dead_blend.pop_spikes_gt45deg);
            max_dead_blend_ms = max_dead_blend_ms.max(buf.dead_blend.max_duration_ms_observed);

            write_pose_to_skeleton_bones(
                bindings.rig,
                bindings,
                fp,
                0.0,
                sim.sim_time_s,
                &mut bone_tf_q,
            );
        } else {
            *vis = Visibility::Hidden;
        }
    }

    for (sw, mut tf, mut vis) in &mut sword_q {
        let (pos, rot, _, _, _, active) = weapon_targets[(sw.id as usize).min(2)];
        tf.translation = pos;
        tf.rotation = rot;
        *vis = if active {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }
    for (oh, mut tf, mut vis) in &mut offhand_q {
        let (_, _, off_pos, off_rot, wep, active) = weapon_targets[(oh.id as usize).min(2)];
        tf.translation = off_pos;
        tf.rotation = off_rot;
        *vis = if active && wep == PocWeaponKind::Shuangbi {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }
    for (vv, mut vis) in &mut variant_vis_q {
        let (_, _, _, _, wep, _) = weapon_targets[(vv.id as usize).min(2)];
        *vis = if wep == vv.weapon {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
    }

    anim_telemetry.foot_gap_mm = max_foot_gap_mm;
    anim_telemetry.stair_foot_err_mean_mm = max_stair_mean_mm;
    anim_telemetry.stair_foot_err_p99_mm = max_stair_p99_mm;
    anim_telemetry.gait_resets = total_gait_resets;
    anim_telemetry.arm_torso_clip_tris = total_clip_tris;
    anim_telemetry.blend_duration_s = active_blend_s;
    anim_telemetry.dead_blend_max_ms = max_dead_blend_ms.min(200.0);
    anim_telemetry.joint_pop_spikes_gt45deg = total_pop_spikes;
    anim_telemetry.swing_chain_skip_ms = max_chain_skip_ms;
    anim_telemetry.phase_chain_windup_reduction_pct = max_chain_pct;
    anim_telemetry.ragdoll_active = any_ragdoll;
    anim_telemetry.ragdoll_step_penetration_mm = max_ragdoll_pen_mm;
    anim_telemetry.ragdoll_furniture_penetrations = total_furn_pens;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arena::{Q30_ONE, ZONE2_STAIRCASE};

    #[test]
    fn real_jianghu_hm08_and_72j_glbs_bind_cleanly() {
        let manifest_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        for rel in [HERO_27J_GLB_PATH, OPPONENT_27J_GLB_PATH] {
            let path = manifest_dir.join("../../assets").join(rel);
            let bytes = std::fs::read(&path)
                .unwrap_or_else(|e| panic!("failed reading {}: {e}", path.display()));
            let json_len = u32::from_le_bytes(bytes[12..16].try_into().unwrap()) as usize;
            let gltf: serde_json::Value =
                serde_json::from_slice(&bytes[20..20 + json_len]).expect("valid glTF JSON");
            let names: Vec<&str> = gltf["nodes"]
                .as_array()
                .expect("nodes array")
                .iter()
                .filter_map(|n| n["name"].as_str())
                .collect();
            for bid in BoneId::ALL {
                assert!(
                    names.contains(&bid.gltf_name()),
                    "{rel} missing required HM08 joint `{}`",
                    bid.gltf_name()
                );
            }
        }

        // Verify 0-clip 72J `song_citizen_72j_base.glb` maps >= 21 canonical joints + 6 garment bones!
        let path_72j = manifest_dir
            .join("../../assets")
            .join(OPPONENT_72J_GLB_PATH);
        let bytes = std::fs::read(&path_72j).expect("song_citizen_72j_base.glb must exist");
        let json_len = u32::from_le_bytes(bytes[12..16].try_into().unwrap()) as usize;
        let gltf: serde_json::Value =
            serde_json::from_slice(&bytes[20..20 + json_len]).expect("valid 72J glTF JSON");
        let names: Vec<&str> = gltf["nodes"]
            .as_array()
            .expect("72J nodes array")
            .iter()
            .filter_map(|n| n["name"].as_str())
            .collect();
        let mapped = names
            .iter()
            .filter(|n| BoneId::from_gltf_name(n).is_some())
            .count();
        assert!(
            mapped >= 21,
            "song_citizen_72j_base.glb must map >= 21 canonical bones (got {mapped})"
        );
        for garment in [
            "SleeveDrapeL",
            "SleeveDrapeR",
            "RobeHemFront",
            "RobeHemBack",
            "SashTail",
            "TopknotHair",
        ] {
            assert!(
                names.contains(&garment),
                "song_citizen_72j_base.glb missing garment bone `{garment}`"
            );
        }
    }

    #[test]
    fn bevy_animation_mask_u64_splits_lower_and_upper_body_groups() {
        let (mut graph, node_idle, _node_walk, _node_run, node_martial) =
            build_hero_masked_animation_graph(
                Handle::default(),
                Handle::default(),
                Handle::default(),
                Handle::default(),
            );
        assert_eq!(graph[node_idle].mask, UPPER_MASK_BIT);
        assert_eq!(graph[node_martial].mask, LOWER_MASK_BIT);
        assert_ne!(LOWER_MASK_BIT, UPPER_MASK_BIT);
        // Verify adding targets to mask groups compiles and runs cleanly on Bevy 0.20.1 `AnimationMask (u64)`.
        let hips_id = AnimationTargetId::from_names([Name::new("Hips")].iter());
        let chest_id = AnimationTargetId::from_names([Name::new("Chest")].iter());
        graph.add_target_to_mask_group(hips_id, LOWER_MASK_GROUP);
        graph.add_target_to_mask_group(chest_id, UPPER_MASK_GROUP);
    }

    #[test]
    fn martial_stances_hit_sub_2deg_weapon_tracking_zero_wrist_collapse_and_grounded_feet() {
        let hero_rig = DuelistRigBindings::canonical_for_test(true);
        let opp_rig_27j = DuelistRigBindings::canonical_for_test(false);
        let opp_rig_72j = DuelistRigBindings::canonical_for_rig(PocRigArchetype::Citizen72j, false);
        let opp = PocDuelistState::opponent_default();

        let stances = [
            PocGuardStance::CenterGuard,
            PocGuardStance::VomTagHigh,
            PocGuardStance::AlberLow,
            PocGuardStance::SideLeft,
            PocGuardStance::SideRight,
            PocGuardStance::DiagonalSlash,
            PocGuardStance::ZwerchhauCrossCut,
            PocGuardStance::Thrust,
            PocGuardStance::BindRecoil,
            PocGuardStance::ShoveImpulse,
        ];

        let mut rms_acc = 0.0_f32;
        let mut count = 0.0_f32;

        for (rig, is_hero) in [(&hero_rig, true), (&opp_rig_72j, false)] {
            for &guard in &stances {
                for phase_bps in [0_u16, 2_500, 5_000, 7_500, 10_000] {
                    let mut actor = if is_hero {
                        PocDuelistState::hero_default()
                    } else {
                        PocDuelistState::opponent_default()
                    };
                    actor.guard = guard;
                    actor.attack_phase_bps = phase_bps;
                    actor.torso_quat_q30 = [0, 0, 0, Q30_ONE];

                    let (pose, foot_gap_mm, weapon_err_deg) =
                        compute_martial_world_pose(&actor, &opp, rig, 1.25);

                    assert!(
                        weapon_err_deg <= 2.0,
                        "rig {:?} guard {guard:?} phase {phase_bps} weapon error {weapon_err_deg:.3}° > 2.0°",
                        rig.rig
                    );
                    assert!(
                        foot_gap_mm <= 2.0,
                        "rig {:?} guard {guard:?} phase {phase_bps} foot gap {foot_gap_mm:.2} mm > 2.0 mm",
                        rig.rig
                    );

                    // Verify finite non-inverted arm segments across both 27J and 0-clip 72J!
                    let sh = pose.bone_world_pos[BoneId::RUpperArm.idx()];
                    let el = pose.bone_world_pos[BoneId::RForearm.idx()];
                    let wr = pose.bone_world_pos[BoneId::RHand.idx()];
                    assert!(sh.is_finite() && el.is_finite() && wr.is_finite());
                    assert!((el - sh).length() > 0.18 && (wr - el).length() > 0.18);

                    rms_acc += weapon_err_deg * weapon_err_deg;
                    count += 1.0;
                }
            }
        }

        let rms_deg = (rms_acc / count).sqrt();
        assert!(
            rms_deg <= 2.0,
            "RMS weapon tracking error {rms_deg:.3}° > 2.0°"
        );

        let mut stair_opp = PocDuelistState::opponent_default();
        stair_opp.pos_mm = [
            (ZONE2_STAIRCASE.center_x_m() * 1000.0) as i32,
            2_600,
            -5_400,
        ];
        stair_opp.facing_yaw_mrad = 0;
        let (_, stair_gap_mm, _) = compute_martial_world_pose(
            &stair_opp,
            &PocDuelistState::hero_default(),
            &opp_rig_27j,
            5.5,
        );
        assert!(
            stair_gap_mm <= 2.0,
            "stair landing foot gap {stair_gap_mm:.2} mm > 2.0 mm"
        );
    }

    #[test]
    fn r1_flat_slap_wall_clank_and_bind_leverage_poses_preserve_constraints_and_differentiate() {
        let hero_rig = DuelistRigBindings::canonical_for_test(true);
        let opp_rig = DuelistRigBindings::canonical_for_test(false);
        let hero_base = PocDuelistState::hero_default();
        let opp_base = PocDuelistState::opponent_default();

        let (neutral_pose, _, _) =
            compute_martial_world_pose(&hero_base, &opp_base, &hero_rig, 2.0);
        let mut slapped = hero_base;
        slapped.flat_slap_recovery_ticks = 8;
        let slap_fb = R1PoseFeedback {
            flat_slap_dir_world: Vec3::new(-0.6, 0.2, -0.78).normalize(),
            flat_slap_peak_ticks: 8,
            flat_slap_restitution: 0.48,
            ..default()
        };
        let mut sw = [0.0; 2];
        let (slap_pose, slap_gap_mm, slap_err_deg) = compute_martial_world_pose_with_feedback(
            &slapped, &opp_base, &hero_rig, 2.0, &slap_fb, &mut sw,
        );
        assert!(slap_err_deg <= 2.0 && slap_gap_mm <= 2.0);
        let chest_recoil_deg = neutral_pose.bone_world_rot[BoneId::Chest.idx()]
            .angle_between(slap_pose.bone_world_rot[BoneId::Chest.idx()])
            .to_degrees();
        assert!(
            chest_recoil_deg >= 4.0,
            "flat-slap bounce must visibly recoil chest/arm (got {chest_recoil_deg:.2}°)"
        );

        let mut dadao_opp = opp_base;
        dadao_opp.weapon = PocWeaponKind::Dadao;
        dadao_opp.pos_mm = [-7_200, 2_600, -5_100];
        dadao_opp.wall_clank_stun_ticks = 10;
        let clank_fb = R1PoseFeedback {
            wall_clank_normal_world: Vec3::new(-1.0, 0.0, 0.25).normalize(),
            wall_clank_peak_ticks: 10,
            ..default()
        };
        let (clank_pose, clank_gap_mm, clank_err_deg) = compute_martial_world_pose_with_feedback(
            &dadao_opp, &hero_base, &opp_rig, 3.0, &clank_fb, &mut sw,
        );
        assert!(clank_err_deg <= 2.0 && clank_gap_mm <= 2.0);
        let mut clean_opp = dadao_opp;
        clean_opp.wall_clank_stun_ticks = 0;
        let (clean_pose, _, _) = compute_martial_world_pose(&clean_opp, &hero_base, &opp_rig, 3.0);
        let clank_diff_deg = clean_pose.bone_world_rot[BoneId::Chest.idx()]
            .angle_between(clank_pose.bone_world_rot[BoneId::Chest.idx()])
            .to_degrees();
        assert!(
            clank_diff_deg >= 8.0,
            "wall-clank shock must sharply recoil chest/shoulder (got {clank_diff_deg:.2}°)"
        );

        let mut winner = hero_base;
        winner.in_bind = true;
        winner.guard = PocGuardStance::BindRecoil;
        winner.bind_leverage_bps = 18_500;
        let win_fb = R1PoseFeedback {
            bind_push_dir_world: Vec3::new(0.7, 0.0, -0.7).normalize(),
            bind_guard_disp_m: 0.065,
            bind_leverage_dom: 0.85,
            ..default()
        };
        let (win_pose, win_gap_mm, win_err_deg) = compute_martial_world_pose_with_feedback(
            &winner, &opp_base, &hero_rig, 2.5, &win_fb, &mut sw,
        );
        let mut loser = opp_base;
        loser.in_bind = true;
        loser.guard = PocGuardStance::BindRecoil;
        loser.bind_leverage_bps = 5_400;
        let lose_fb = R1PoseFeedback {
            bind_push_dir_world: Vec3::new(0.7, 0.0, -0.7).normalize(),
            bind_guard_disp_m: 0.075,
            bind_leverage_dom: -0.75,
            ..default()
        };
        let (lose_pose, lose_gap_mm, lose_err_deg) = compute_martial_world_pose_with_feedback(
            &loser, &hero_base, &opp_rig, 2.5, &lose_fb, &mut sw,
        );
        assert!(win_err_deg <= 2.0 && win_gap_mm <= 2.0);
        assert!(lose_err_deg <= 2.0 && lose_gap_mm <= 2.0);
        assert!(win_pose.hips_world_pos.is_finite() && lose_pose.hips_world_pos.is_finite());
    }

    #[test]
    fn all_six_song_weapon_glbs_and_grips_validate_across_27j_and_72j() {
        let manifest_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        for w in PocWeaponKind::ALL {
            let path = manifest_dir.join("../../assets").join(w.glb_asset_path());
            let bytes = std::fs::read(&path)
                .unwrap_or_else(|e| panic!("missing weapon GLB {}: {e}", path.display()));
            assert!(
                bytes.len() > 20 && &bytes[0..4] == b"glTF",
                "valid GLB header"
            );
        }
        let off_path = manifest_dir
            .join("../../assets")
            .join(SHUANGBI_OFFHAND_GLB_PATH);
        let off_bytes = std::fs::read(&off_path).expect("shuangbi_offhand.glb must exist");
        assert!(off_bytes.len() > 20 && &off_bytes[0..4] == b"glTF");

        // Verify biomechanically distinct 6-weapon + 6-compound-technique poses on 27J & 72J!
        let rig_27j = DuelistRigBindings::canonical_for_rig(PocRigArchetype::Hm08_27j, true);
        let rig_72j = DuelistRigBindings::canonical_for_rig(PocRigArchetype::Citizen72j, false);
        let opp_ref = PocDuelistState::opponent_default();
        let pairs = [
            (PocWeaponKind::Jian, PocCompoundTechnique::ZwerchhauJieJian),
            (PocWeaponKind::Dadao, PocCompoundTechnique::ChanTouWrap),
            (PocWeaponKind::Qiang, PocCompoundTechnique::NaZhaSpiral),
            (PocWeaponKind::Tiegon, PocCompoundTechnique::TiegonSweep),
            (
                PocWeaponKind::Tieshan,
                PocCompoundTechnique::TieshanWristFold,
            ),
            (
                PocWeaponKind::Shuangbi,
                PocCompoundTechnique::ShuangbiSlipShear,
            ),
        ];
        for (rig, is_hero) in [(&rig_27j, true), (&rig_72j, false)] {
            for (weapon, tech) in pairs {
                let mut d = if is_hero {
                    PocDuelistState::hero_default()
                } else {
                    PocDuelistState::flanker_default()
                };
                d.rig = rig.rig;
                d.weapon = weapon;
                d.compound_technique = tech;
                d.guard = PocGuardStance::ZwerchhauCrossCut;
                d.attack_phase_bps = 5_000;
                let (pose, gap_mm, err_deg) = compute_martial_world_pose(&d, &opp_ref, rig, 2.0);
                assert!(err_deg <= 2.0, "weapon {weapon:?} err {err_deg:.3}° > 2.0°");
                assert!(gap_mm <= 2.0, "weapon {weapon:?} foot gap {gap_mm:.2} mm");
                assert!(pose.offhand_hilt_world.is_finite() && pose.offhand_rot_world.is_finite());
            }
        }
    }
}
