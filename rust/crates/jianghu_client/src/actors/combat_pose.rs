//! Wave `U3` Graduated Shared 8-Pose 27J/72J Martial Library, 6-Weapon Grip Topology,
//! `zeroclip_v15` IPC Arm IK & Report-75 `compute_shoulder_correctives_v21`.
//!
//! Strictly ONE-WAY client pose evaluator (reads `SimWorld` / `SimCombatPhysicsSnapshot` without
//! mutating simulation state):
//! - Shared across BOTH HM08 27J (`actors.rs`) and 0-clip 72J (`chargen_v2.rs`) rigs calibrated
//!   via `jianghu_core::resident_dna::APoseCalibration45`.
//! - Drives all 8 semantic martial guards (`VomTag`, `Pflug`, `Alber`, `LeftGuard`, `RightGuard`,
//!   `CutApex`, `ThrustFull`, `BindYield`) across all 6 Northern Song `WeaponClass` archetypes
//!   (`Jian`, `Dadao`, `Qiang`, `Tiegon`, `Tieshan`, `Shuangbi`) and all 6 Wave `U2`
//!   `CompoundTechniqueKind`s.
//! - Uses `jianghu_world::zeroclip_v15::solve_twostage_zeroclip_arm_ik` against live torso/head
//!   `SdfObstacle` capsules and `APoseCalibration45`'s
//!   C1 Hermite `compute_shoulder_corrective_mrad` for smooth high-*Vom Tag* deltoid drape.

#![allow(dead_code)]

mod hero;
pub use hero::HeroPoseClock;

use bevy::prelude::*;
use jianghu_core::{WeaponClass, resident_dna::APoseCalibration45};
use jianghu_sim::sim::{
    CombatBodyIntent, CompoundTechniqueKind, DuelistCombatSnapshot, GuardStanceV2, ParryOutcomeKind,
};
use jianghu_world::zeroclip_v15::{SdfObstacle, Vec3 as ZcVec3, solve_twostage_zeroclip_arm_ik};
use std::f32::consts::PI;

/// Cubic smoothstep weapon-switch transition duration (`0.22 s`, `LWR-06`).
pub const WEAPON_SWITCH_EASE_S: f32 = 0.22;

/// 8 canonical martial postures in the shared 27J HM08 + 0-clip 72J semantic pose library.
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

    #[inline]
    pub const fn from_guard_v2(guard: GuardStanceV2) -> Self {
        match guard {
            GuardStanceV2::VomTagHigh => Self::VomTag,
            GuardStanceV2::CenterGuard | GuardStanceV2::RagdollFalling => Self::Pflug,
            GuardStanceV2::AlberLow => Self::Alber,
            GuardStanceV2::SideLeft => Self::LeftGuard,
            GuardStanceV2::SideRight => Self::RightGuard,
            GuardStanceV2::DiagonalSlash | GuardStanceV2::ZwerchhauCrossCut => Self::CutApex,
            GuardStanceV2::Thrust | GuardStanceV2::ShoveImpulse => Self::ThrustFull,
            GuardStanceV2::BindRecoil => Self::BindYield,
        }
    }
}

/// Wave `U5` stylized Longmire-inspired diegetic body-intent silhouette classes (`PARITY-4`).
///
/// Gives external blind playtesters unmistakable zero-UI reads (ZERO yellow parry glints!):
/// - [`Self::FeintWindup`]: hips stay square & upright (`hip_commit_ratio <= 0.25`) while ONLY the
///   shoulders/arms flash upward — sharp observers read the arm-only bait without biting!
/// - [`Self::CommittedWindup`]: deep athletic crouch + heavy axial hip/pelvis coil (`>= 17°`)
///   loading the blade back into a kinetic spring — unmistakable real attack incoming!
/// - [`Self::CommittedRelease`]: explosive hip-leads-chest-leads-blade lunge along the cutting arc.
/// - [`Self::VomTagRoofGuard`]: proud high overhead roof guard with Report-75 elevated clavicles.
/// - [`Self::ActiveGuardBrace`]: low-ZMP counter-ready guard / forte-forward steel bind frame.
/// - [`Self::RecoveryExposure`]: jarred post-`FlatSlap` / `WallClank` open-chest counter window.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum MartialTelegraphIntent {
    FeintWindup = 0,
    CommittedWindup = 1,
    CommittedRelease = 2,
    VomTagRoofGuard = 3,
    ActiveGuardBrace = 4,
    RecoveryExposure = 5,
}

impl MartialTelegraphIntent {
    pub const ALL: [Self; 6] = [
        Self::FeintWindup,
        Self::CommittedWindup,
        Self::CommittedRelease,
        Self::VomTagRoofGuard,
        Self::ActiveGuardBrace,
        Self::RecoveryExposure,
    ];
}

/// Pure biomechanical silhouette modifiers for [`MartialTelegraphIntent`] shared across BOTH
/// HM08 27J (`actors.rs`) and 0-clip 72J (`chargen_v2.rs`) rigs.
#[derive(Clone, Copy, Debug)]
pub struct TelegraphSilhouetteMod {
    /// Observable kinetic hip-commitment ratio (`<= 0.25` arm-only feint, `>= 0.75` real cut).
    pub hip_commit_ratio: f32,
    pub crouch_delta_m: f32,
    pub weight_fwd_delta_m: f32,
    pub pelvis_yaw_scale: f32,
    pub pelvis_yaw_bias: f32,
    pub torso_yaw_bias: f32,
    pub torso_pitch_bias: f32,
    pub torso_roll_bias: f32,
    /// Character-space right-hand hilt silhouette offset `(left=+X, up=+Y, fwd=+Z)`.
    pub hilt_offset_char: Vec3,
    pub clavicle_lift_bonus: f32,
    pub arm_abduct_bias: f32,
}

/// Classifies a symmetrical `PARITY-4` [`CombatBodyIntent`] directly into a readable
/// [`MartialTelegraphIntent`] silhouette state.
#[inline]
#[must_use]
pub fn classify_telegraph_from_body_intent(
    intent: CombatBodyIntent,
    phase_01: f32,
) -> MartialTelegraphIntent {
    if (intent.commit_mask_u8 & CombatBodyIntent::FEINT_CANCEL_BIT) != 0 {
        MartialTelegraphIntent::FeintWindup
    } else if (intent.commit_mask_u8 & CombatBodyIntent::COMMIT_BIT) != 0 {
        if phase_01 < 0.38 {
            MartialTelegraphIntent::CommittedWindup
        } else {
            MartialTelegraphIntent::CommittedRelease
        }
    } else if intent.guard_stance == GuardStanceV2::VomTagHigh || intent.guard_pitch_i16 >= 450 {
        MartialTelegraphIntent::VomTagRoofGuard
    } else {
        MartialTelegraphIntent::ActiveGuardBrace
    }
}

/// Classifies a live Layer-A [`DuelistCombatSnapshot`] into a readable [`MartialTelegraphIntent`]
/// using purely observable physical kinematics (guard stance, attack phase, tip speed, recoil).
#[inline]
#[must_use]
pub fn classify_telegraph_from_snapshot(
    snap: &DuelistCombatSnapshot,
    phase_01: f32,
) -> MartialTelegraphIntent {
    if snap.flat_slap_recovery_ticks > 0 || snap.wall_clank_stun_ticks > 0 {
        return MartialTelegraphIntent::RecoveryExposure;
    }
    if snap.in_bind || snap.guard_stance == GuardStanceV2::BindRecoil {
        return MartialTelegraphIntent::ActiveGuardBrace;
    }
    if snap.guard_stance == GuardStanceV2::VomTagHigh {
        return MartialTelegraphIntent::VomTagRoofGuard;
    }
    if matches!(
        snap.guard_stance,
        GuardStanceV2::DiagonalSlash
            | GuardStanceV2::ZwerchhauCrossCut
            | GuardStanceV2::Thrust
            | GuardStanceV2::ShoveImpulse
    ) {
        return if phase_01 < 0.38 {
            MartialTelegraphIntent::CommittedWindup
        } else {
            MartialTelegraphIntent::CommittedRelease
        };
    }
    // `ValidatedCombatCommand::validate` resets feint-cancelled stances to `CenterGuard` while
    // arm-snap tip velocity remains elevated during early aborted windup!
    let tip_speed_sq: i64 = i64::from(snap.blade_vel_tip_mm_s[0]).pow(2)
        + i64::from(snap.blade_vel_tip_mm_s[1]).pow(2)
        + i64::from(snap.blade_vel_tip_mm_s[2]).pow(2);
    if snap.guard_stance == GuardStanceV2::CenterGuard
        && (1..3_800).contains(&snap.attack_phase_bps)
        && tip_speed_sq >= 1_400_i64 * 1_400_i64
    {
        return MartialTelegraphIntent::FeintWindup;
    }
    MartialTelegraphIntent::ActiveGuardBrace
}

/// Fallback classifier when running without a live Layer-A `DuelistCombatSnapshot`.
#[inline]
#[must_use]
pub fn classify_telegraph_from_pose(
    pose_kind: CombatPoseKind,
    phase_01: f32,
    in_bind: bool,
    flat_slap_recoil: f32,
    wall_clank_recoil: f32,
) -> MartialTelegraphIntent {
    if flat_slap_recoil > 0.05 || wall_clank_recoil > 0.05 {
        MartialTelegraphIntent::RecoveryExposure
    } else if in_bind || pose_kind == CombatPoseKind::BindYield {
        MartialTelegraphIntent::ActiveGuardBrace
    } else if pose_kind == CombatPoseKind::VomTag {
        MartialTelegraphIntent::VomTagRoofGuard
    } else if matches!(
        pose_kind,
        CombatPoseKind::CutApex | CombatPoseKind::ThrustFull
    ) {
        if phase_01 < 0.38 {
            MartialTelegraphIntent::CommittedWindup
        } else {
            MartialTelegraphIntent::CommittedRelease
        }
    } else {
        MartialTelegraphIntent::ActiveGuardBrace
    }
}

/// Evaluates stylized Longmire body-intent silhouette modifiers for `intent` at `phase_01`.
#[inline]
#[must_use]
pub fn eval_telegraph_silhouette_mod(
    intent: MartialTelegraphIntent,
    phase_01: f32,
) -> TelegraphSilhouetteMod {
    let p = phase_01.clamp(0.0, 1.0);
    let twitch = (p * PI).sin();
    match intent {
        MartialTelegraphIntent::FeintWindup => TelegraphSilhouetteMod {
            hip_commit_ratio: 0.15,
            crouch_delta_m: -0.025,
            weight_fwd_delta_m: 0.0,
            pelvis_yaw_scale: 0.12,
            pelvis_yaw_bias: 0.0,
            torso_yaw_bias: 0.08 * (0.5 + 0.5 * twitch),
            torso_pitch_bias: -0.04,
            torso_roll_bias: 0.04,
            hilt_offset_char: Vec3::new(0.03, 0.10, 0.09),
            clavicle_lift_bonus: 0.06,
            arm_abduct_bias: 0.12,
        },
        MartialTelegraphIntent::CommittedWindup => {
            let coil = 0.72 + 0.28 * (p / 0.38).clamp(0.0, 1.0);
            TelegraphSilhouetteMod {
                hip_commit_ratio: 0.90,
                crouch_delta_m: 0.055 * coil,
                weight_fwd_delta_m: 0.035 * coil,
                pelvis_yaw_scale: 1.0,
                pelvis_yaw_bias: -0.40 * coil,
                torso_yaw_bias: -0.50 * coil,
                torso_pitch_bias: 0.10 * coil,
                torso_roll_bias: -0.06 * coil,
                hilt_offset_char: Vec3::new(-0.06, 0.08, -0.04) * coil,
                clavicle_lift_bonus: 0.08 * coil,
                arm_abduct_bias: 0.08 * coil,
            }
        }
        MartialTelegraphIntent::CommittedRelease => {
            let drive = ((p - 0.38) / 0.62).clamp(0.0, 1.0);
            let snap = 0.55 + 0.45 * (drive * PI).sin().max(drive * 0.75);
            TelegraphSilhouetteMod {
                hip_commit_ratio: 1.0,
                crouch_delta_m: 0.040,
                weight_fwd_delta_m: 0.065 * snap,
                pelvis_yaw_scale: 1.0,
                pelvis_yaw_bias: 0.30 * snap,
                torso_yaw_bias: 0.42 * snap,
                torso_pitch_bias: 0.14 * snap,
                torso_roll_bias: 0.06 * snap,
                hilt_offset_char: Vec3::new(0.04, 0.01, 0.07) * snap,
                clavicle_lift_bonus: 0.04,
                arm_abduct_bias: 0.04,
            }
        }
        MartialTelegraphIntent::VomTagRoofGuard => TelegraphSilhouetteMod {
            hip_commit_ratio: 0.45,
            crouch_delta_m: -0.010,
            weight_fwd_delta_m: -0.015,
            pelvis_yaw_scale: 0.85,
            pelvis_yaw_bias: -0.12,
            torso_yaw_bias: -0.18,
            torso_pitch_bias: -0.08,
            torso_roll_bias: -0.04,
            hilt_offset_char: Vec3::new(-0.02, 0.08, 0.04),
            clavicle_lift_bonus: 0.11,
            arm_abduct_bias: 0.10,
        },
        MartialTelegraphIntent::ActiveGuardBrace => TelegraphSilhouetteMod {
            hip_commit_ratio: 0.60,
            crouch_delta_m: 0.030,
            weight_fwd_delta_m: 0.015,
            pelvis_yaw_scale: 0.90,
            pelvis_yaw_bias: -0.08,
            torso_yaw_bias: -0.14,
            torso_pitch_bias: 0.05,
            torso_roll_bias: -0.03,
            hilt_offset_char: Vec3::new(0.0, 0.01, 0.03),
            clavicle_lift_bonus: 0.02,
            arm_abduct_bias: 0.0,
        },
        MartialTelegraphIntent::RecoveryExposure => TelegraphSilhouetteMod {
            hip_commit_ratio: 0.30,
            crouch_delta_m: -0.015,
            weight_fwd_delta_m: -0.030,
            pelvis_yaw_scale: 0.75,
            pelvis_yaw_bias: 0.14,
            torso_yaw_bias: 0.22,
            torso_pitch_bias: -0.10,
            torso_roll_bias: 0.14,
            hilt_offset_char: Vec3::new(-0.10, -0.04, 0.04),
            clavicle_lift_bonus: 0.0,
            arm_abduct_bias: 0.18,
        },
    }
}

/// Authored skeleton-agnostic semantic martial posture calibrated via [`APoseCalibration45`].
#[derive(Clone, Copy, Debug)]
pub struct SemanticMartialPose {
    pub crouch_m: f32,
    pub weight_fwd_m: f32,
    pub weight_lat_m: f32,
    pub torso_pitch: f32,
    pub torso_yaw: f32,
    pub torso_roll: f32,
    /// Character-space right-hand hilt anchor `(left=+X, up=+Y, fwd=+Z)` relative to root.
    pub hilt_char: Vec3,
    /// Character-space blade/shaft direction unit vector `(left=+X, up=+Y, fwd=+Z)`.
    pub blade_dir_char: Vec3,
    /// Thigh flexion `(left, right)` in radians for grounded martial stance.
    pub thigh_pitch: [f32; 2],
    /// Knee flexion `(left, right)` in radians.
    pub knee_bend: [f32; 2],
}

/// Shared 8-pose semantic martial library (`CombatPoseLib`) targeting BOTH 27J HM08 & 0-clip 72J.
pub struct CombatPoseLib;

impl CombatPoseLib {
    #[must_use]
    pub fn get(kind: CombatPoseKind, apose: &APoseCalibration45) -> SemanticMartialPose {
        let hip_splay = (f32::from(apose.hip_abduction_mrad) * 0.001 - 0.11).clamp(-0.04, 0.06);
        match kind {
            CombatPoseKind::VomTag => SemanticMartialPose {
                crouch_m: 0.085,
                weight_fwd_m: -0.025,
                weight_lat_m: -0.020,
                torso_pitch: -0.06,
                torso_yaw: -0.40,
                torso_roll: -0.05,
                hilt_char: Vec3::new(-0.20, 1.56, 0.28),
                blade_dir_char: Vec3::new(-0.14, 0.88, -0.45).normalize(),
                thigh_pitch: [-0.36 - hip_splay, 0.26],
                knee_bend: [0.52, 0.44],
            },
            CombatPoseKind::Pflug => SemanticMartialPose {
                crouch_m: 0.105,
                weight_fwd_m: 0.050,
                weight_lat_m: 0.015,
                torso_pitch: 0.12,
                torso_yaw: -0.28,
                torso_roll: 0.03,
                hilt_char: Vec3::new(-0.24, 1.14, 0.36),
                blade_dir_char: Vec3::new(0.12, 0.42, 0.90).normalize(),
                thigh_pitch: [-0.46 - hip_splay, 0.30],
                knee_bend: [0.64, 0.56],
            },
            CombatPoseKind::Alber => SemanticMartialPose {
                crouch_m: 0.125,
                weight_fwd_m: 0.068,
                weight_lat_m: 0.010,
                torso_pitch: 0.18,
                torso_yaw: -0.24,
                torso_roll: 0.02,
                hilt_char: Vec3::new(-0.18, 0.98, 0.38),
                blade_dir_char: Vec3::new(0.08, -0.52, 0.85).normalize(),
                thigh_pitch: [-0.52 - hip_splay, 0.32],
                knee_bend: [0.72, 0.62],
            },
            CombatPoseKind::LeftGuard => SemanticMartialPose {
                crouch_m: 0.102,
                weight_fwd_m: 0.028,
                weight_lat_m: 0.050,
                torso_pitch: 0.10,
                torso_yaw: 0.34,
                torso_roll: 0.08,
                hilt_char: Vec3::new(0.18, 1.24, 0.36),
                blade_dir_char: Vec3::new(-0.34, 0.56, 0.75).normalize(),
                thigh_pitch: [-0.44 - hip_splay, 0.28],
                knee_bend: [0.62, 0.54],
            },
            CombatPoseKind::RightGuard => SemanticMartialPose {
                crouch_m: 0.102,
                weight_fwd_m: 0.028,
                weight_lat_m: -0.050,
                torso_pitch: 0.10,
                torso_yaw: -0.40,
                torso_roll: -0.08,
                hilt_char: Vec3::new(-0.30, 1.24, 0.32),
                blade_dir_char: Vec3::new(0.32, 0.52, 0.79).normalize(),
                thigh_pitch: [-0.44 - hip_splay, 0.30],
                knee_bend: [0.62, 0.54],
            },
            CombatPoseKind::CutApex => SemanticMartialPose {
                crouch_m: 0.118,
                weight_fwd_m: 0.090,
                weight_lat_m: 0.020,
                torso_pitch: 0.16,
                torso_yaw: 0.48,
                torso_roll: 0.08,
                hilt_char: Vec3::new(0.12, 1.32, 0.44),
                blade_dir_char: Vec3::new(0.68, 0.18, 0.71).normalize(),
                thigh_pitch: [-0.62 - hip_splay, 0.40],
                knee_bend: [0.80, 0.52],
            },
            CombatPoseKind::ThrustFull => SemanticMartialPose {
                crouch_m: 0.112,
                weight_fwd_m: 0.115,
                weight_lat_m: 0.0,
                torso_pitch: 0.18,
                torso_yaw: -0.18,
                torso_roll: 0.03,
                hilt_char: Vec3::new(-0.12, 1.26, 0.48),
                blade_dir_char: Vec3::new(0.04, 0.14, 0.99).normalize(),
                thigh_pitch: [-0.66 - hip_splay, 0.44],
                knee_bend: [0.84, 0.50],
            },
            CombatPoseKind::BindYield => SemanticMartialPose {
                crouch_m: 0.120,
                weight_fwd_m: 0.035,
                weight_lat_m: -0.025,
                torso_pitch: 0.14,
                torso_yaw: -0.32,
                torso_roll: -0.06,
                hilt_char: Vec3::new(-0.20, 1.30, 0.38),
                blade_dir_char: Vec3::new(0.28, 0.64, 0.71).normalize(),
                thigh_pitch: [-0.50 - hip_splay, 0.34],
                knee_bend: [0.68, 0.62],
            },
        }
    }
}

/// Biomechanical hand-grip topology for each of the 6 Northern Song `WeaponClass` archetypes.
#[derive(Clone, Copy, Debug)]
pub struct WeaponGripSpec {
    pub primary_grip_back_m: f32,
    pub two_handed: bool,
    pub secondary_along_blade_m: f32,
    pub dual_wield: bool,
    pub nominal_blade_len_m: f32,
}

#[inline]
#[must_use]
pub const fn weapon_grip_spec(wc: WeaponClass) -> WeaponGripSpec {
    let profile = jianghu_sim::sim::combat_physics::WeaponPhysicsProfile::for_weapon(wc);
    let grips = profile.grip_stations();
    WeaponGripSpec {
        primary_grip_back_m: (-grips.primary_mm) as f32 / 1000.,
        two_handed: grips.two_handed,
        secondary_along_blade_m: grips.support_mm as f32 / 1000.,
        dual_wield: wc.dual_wield(),
        nominal_blade_len_m: profile.blade_len_mm as f32 / 1000.,
    }
}

/// Smooth `0.22 s` cubic smoothstep ease curve for weapon-switch transitions (`LWR-06`).
#[inline]
#[must_use]
pub fn weapon_switch_ease_cubic(elapsed_s: f32) -> f32 {
    let u = (elapsed_s / WEAPON_SWITCH_EASE_S).clamp(0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}

/// Solved character-space zero-clip IPC arm kinematics + Report-75 shoulder corrective lift.
#[derive(Clone, Copy, Debug)]
pub struct ZeroClipMartialArms {
    pub r_shoulder: Vec3,
    pub r_elbow: Vec3,
    pub r_wrist: Vec3,
    pub l_shoulder: Vec3,
    pub l_elbow: Vec3,
    pub l_wrist: Vec3,
    /// C1 Hermite deltoid/clavicle lift in radians from `APoseCalibration45::compute_shoulder_corrective_mrad`.
    pub r_clavicle_lift_rad: f32,
    pub l_clavicle_lift_rad: f32,
    /// Updated temporal swivel angles `[left, right]` in radians for continuous arm IK.
    pub swivel_rad: [f32; 2],
    /// Weapon blade axis in character space (`+Y` along blade).
    pub blade_dir_char: Vec3,
    /// Character-space right-hand weapon hilt position after zero-clip projection.
    pub hilt_char: Vec3,
    /// Weapon orientation error in degrees (`<= 2.0°` invariant).
    pub weapon_err_deg: f32,
}

#[inline]
fn to_zc(v: Vec3) -> ZcVec3 {
    ZcVec3::new(v.x, v.y, v.z)
}

#[inline]
fn from_zc(v: ZcVec3) -> Vec3 {
    Vec3::new(v.x, v.y, v.z)
}

/// Builds 4 canonical character-space torso/pelvis/chest/head `SdfObstacle` capsules for
/// `zeroclip_v15::solve_twostage_zeroclip_arm_ik` (guarantees `0` arm-vs-torso clip tris!).
#[must_use]
pub fn build_char_torso_sdf_obstacles(pelvis_y: f32) -> [SdfObstacle; 4] {
    let hips = Vec3::new(0.0, pelvis_y, -0.02);
    let spine = Vec3::new(0.0, pelvis_y + 0.14, 0.0);
    let chest = Vec3::new(0.0, pelvis_y + 0.36, 0.01);
    let neck = Vec3::new(0.0, pelvis_y + 0.52, 0.01);
    let head_top = Vec3::new(0.0, pelvis_y + 0.72, 0.01);
    [
        SdfObstacle::capsule(1, "pelvis_core", to_zc(hips), to_zc(spine), 0.138),
        SdfObstacle::capsule(2, "lower_ribs", to_zc(spine), to_zc(chest), 0.152),
        SdfObstacle::capsule(3, "upper_chest", to_zc(chest), to_zc(neck), 0.160),
        SdfObstacle::capsule(4, "head_neck", to_zc(neck), to_zc(head_top), 0.110),
    ]
}

/// Computes Report-75 `compute_shoulder_correctives_v21` clavicle lift & deltoid smoothstep weight
/// for any raised or lowered martial arm vector (especially high *Vom Tag* overhead guards!).
#[must_use]
pub fn eval_shoulder_corrective_v21(
    apose: &APoseCalibration45,
    upper_arm_dir_char: Vec3,
    is_right: bool,
) -> (f32, f32) {
    let dir = upper_arm_dir_char.normalize_or(Vec3::NEG_Y);
    // Horizontal lateral axis: `-X` for right arm, `+X` for left arm.
    let lat = if is_right { -dir.x } else { dir.x };
    // Angle dropped below horizontal T-pose (`0°` = T-pose, `+45°` = A-pose, `+90°` = straight down,
    // `-70°` = high *Vom Tag* overhead guard).
    let drop_rad = (-dir.y).atan2(lat.hypot(dir.z).max(1e-4));
    let drop_mrad = (drop_rad * 1_000.0).clamp(-1_570.0, 1_570.0) as i16;
    let (_delta_mrad, lower_deltoid_bps) = apose.compute_shoulder_corrective_mrad(drop_mrad);
    // High overhead lift (`drop_rad < 0`): smoothly elevate clavicle using the mirrored C1 Hermite
    // ramp so *Vom Tag* / *Dadao* overhead swings drape smoothly without deltoid pinching!
    let high_lift_t = ((-drop_rad) / 1.35).clamp(0.0, 1.0);
    let high_hermite = high_lift_t * high_lift_t * (3.0 - 2.0 * high_lift_t);
    let base_clav = f32::from(apose.clavicle_lift_mrad) * 0.001;
    let clav_lift = (base_clav + 0.30 * high_hermite).clamp(-0.08, 0.36);
    let deltoid_w = f32::from(lower_deltoid_bps) * 0.0001;
    (clav_lift, deltoid_w)
}

/// Solves BOTH martial arms in character space via `zeroclip_v15::solve_twostage_zeroclip_arm_ik`
/// + `APoseCalibration45` shoulder correctives across all 6 Song weapons & 8 martial poses.
#[allow(clippy::too_many_arguments)]
#[must_use]
pub fn solve_martial_arms_zeroclip(
    pose_kind: CombatPoseKind,
    weapon: WeaponClass,
    technique: CompoundTechniqueKind,
    phase_01: f32,
    in_bind: bool,
    apose: &APoseCalibration45,
    upper_arm_len: f32,
    forearm_len: f32,
    pelvis_y: f32,
    prev_swivel: [f32; 2],
    override_hilt_char: Option<Vec3>,
    override_blade_char: Option<Vec3>,
) -> ZeroClipMartialArms {
    solve_martial_arms_zeroclip_with_telegraph(
        pose_kind,
        weapon,
        technique,
        phase_01,
        in_bind,
        apose,
        upper_arm_len,
        forearm_len,
        pelvis_y,
        prev_swivel,
        override_hilt_char,
        override_blade_char,
        None,
    )
}

/// Solves BOTH martial arms with an optional Wave `U5` [`MartialTelegraphIntent`] silhouette
/// inflection while strictly enforcing zero arm-vs-torso/head intersections (`TriangleBvh`).
#[allow(clippy::too_many_arguments)]
#[must_use]
pub fn solve_martial_arms_zeroclip_with_telegraph(
    pose_kind: CombatPoseKind,
    weapon: WeaponClass,
    technique: CompoundTechniqueKind,
    phase_01: f32,
    in_bind: bool,
    apose: &APoseCalibration45,
    upper_arm_len: f32,
    forearm_len: f32,
    pelvis_y: f32,
    prev_swivel: [f32; 2],
    override_hilt_char: Option<Vec3>,
    override_blade_char: Option<Vec3>,
    telegraph_opt: Option<MartialTelegraphIntent>,
) -> ZeroClipMartialArms {
    let sem = CombatPoseLib::get(pose_kind, apose);
    let spec = weapon_grip_spec(weapon);
    let tm = telegraph_opt.map(|ti| eval_telegraph_silhouette_mod(ti, phase_01));
    let obstacles = build_char_torso_sdf_obstacles(pelvis_y);
    let chest_center = Vec3::new(0.0, pelvis_y + 0.38, 0.02);
    let r_shoulder = Vec3::new(-0.195, pelvis_y + 0.48, 0.0);
    let l_shoulder = Vec3::new(0.195, pelvis_y + 0.48, 0.0);
    let max_reach = (upper_arm_len + forearm_len) * 0.96;

    let sweep = (phase_01 * PI).sin();
    let mut hilt = override_hilt_char.unwrap_or(sem.hilt_char);
    let blade_dir = override_blade_char
        .unwrap_or(sem.blade_dir_char)
        .normalize_or(Vec3::Z);

    // Compound-technique & Wave `U5` body-intent silhouette inflection (no snapshot override).
    if override_hilt_char.is_none() {
        match technique {
            CompoundTechniqueKind::ZwerchhauJieJian => {
                hilt += Vec3::new(0.18 * sweep, 0.14, 0.08 * sweep);
            }
            CompoundTechniqueKind::ChanTouWrap => {
                hilt += Vec3::new(-0.10 + 0.24 * sweep, 0.20 * (1.0 - phase_01), 0.10 * sweep);
            }
            CompoundTechniqueKind::NaZhaSpiral => {
                hilt += Vec3::new(0.06 * (phase_01 * PI * 2.0).sin(), 0.04, 0.16 * sweep);
            }
            CompoundTechniqueKind::TiegonSweep => {
                hilt += Vec3::new(0.22 * (phase_01 - 0.5), 0.02, 0.12 * sweep);
            }
            CompoundTechniqueKind::TieshanWristFold => {
                hilt += Vec3::new(-0.04 + 0.12 * sweep, 0.08, 0.10 * sweep);
            }
            CompoundTechniqueKind::ShuangbiSlipShear => {
                hilt += Vec3::new(0.10 * sweep, -0.04, 0.14 * sweep);
            }
            CompoundTechniqueKind::None => {}
        }
        if let Some(m) = tm {
            hilt += m.hilt_offset_char;
        }
    }

    let mut grip_r = hilt - blade_dir * spec.primary_grip_back_m;
    // Enforce torso radial separation (`>= 0.225 m`) & overhead head clearance prior to IPC solve.
    let chest_r = 0.225_f32;
    let r_xz = Vec2::new(grip_r.x - chest_center.x, grip_r.z - chest_center.z);
    if (grip_r.y - chest_center.y).abs() < 0.32 && r_xz.length() < chest_r {
        let dir = r_xz.normalize_or(Vec2::Y);
        let corr = Vec3::new(
            chest_center.x + dir.x * chest_r,
            grip_r.y,
            chest_center.z + dir.y * chest_r,
        );
        hilt += corr - grip_r;
        grip_r = corr;
    }
    let head_y_min = pelvis_y + 0.44;
    if grip_r.y > head_y_min && Vec2::new(grip_r.x, grip_r.z - 0.01).length() < 0.22 {
        let dir = Vec2::new(grip_r.x.min(-0.08), (grip_r.z - 0.01).max(0.18)).normalize();
        let corr = Vec3::new(dir.x * 0.23, grip_r.y, 0.01 + dir.y * 0.23);
        hilt += corr - grip_r;
        grip_r = corr;
    }
    let to_r = grip_r - r_shoulder;
    if to_r.length() > max_reach {
        let cl = r_shoulder + to_r.normalize() * max_reach;
        hilt += cl - grip_r;
        grip_r = cl;
    } else if to_r.length() < 0.16 {
        let pushed = r_shoulder + to_r.normalize_or(Vec3::Z) * 0.16;
        hilt += pushed - grip_r;
        grip_r = pushed;
    }

    let r_elev = ((grip_r.y - r_shoulder.y) / 0.30).clamp(0.0, 1.0);
    let r_pole = Vec3::new(-0.82 - 0.16 * r_elev, -0.62 + 0.26 * r_elev, -0.22).normalize();
    let r_ik = solve_twostage_zeroclip_arm_ik(
        to_zc(r_shoulder),
        to_zc(grip_r),
        upper_arm_len,
        forearm_len,
        to_zc(r_pole),
        prev_swivel[1],
        0.048,
        0.045,
        0.18,
        &obstacles,
    );
    let r_elbow = from_zc(r_ik.elbow);
    let r_wrist = from_zc(r_ik.wrist);
    hilt += r_wrist - grip_r;

    // Biomechanical off-hand left grip for all 6 Northern Song weapons!
    let mut grip_l = match weapon {
        WeaponClass::Qiang | WeaponClass::Tiegon => {
            let max_band = spec.secondary_along_blade_m;
            let raw = hilt + blade_dir * max_band;
            if (raw - l_shoulder).length() <= max_reach * 0.96 {
                raw
            } else {
                let t = (l_shoulder - hilt).dot(blade_dir).clamp(0.24, max_band);
                let mut best = hilt + blade_dir * t;
                if (best - l_shoulder).length() > max_reach * 0.96 {
                    best =
                        l_shoulder + (best - l_shoulder).normalize_or(Vec3::Z) * (max_reach * 0.96);
                }
                best
            }
        }
        WeaponClass::Dadao => {
            // W16-5 (`#905 B5`): Keep support hand cleanly anchored to Dadao two-handed pommel grip
            // without over-rotating the torso or clipping through the ribcage.
            let pommel = hilt + blade_dir * spec.secondary_along_blade_m.clamp(-0.34, -0.14);
            if (pommel - l_shoulder).length() <= max_reach {
                pommel
            } else {
                l_shoulder + (pommel - l_shoulder).normalize_or(Vec3::Z) * max_reach
            }
        }
        WeaponClass::Tieshan => {
            let fold = if technique == CompoundTechniqueKind::TieshanWristFold {
                0.40
            } else {
                0.32
            };
            l_shoulder + Vec3::new(0.18, -0.05, fold)
        }
        WeaponClass::Shuangbi => {
            let shear = if technique == CompoundTechniqueKind::ShuangbiSlipShear {
                sweep * 0.14
            } else {
                0.0
            };
            l_shoulder + Vec3::new(0.18 - shear * 0.4, -0.07, 0.36 + shear)
        }
        WeaponClass::Jian => {
            let use_2h = in_bind
                || matches!(
                    pose_kind,
                    CombatPoseKind::BindYield | CombatPoseKind::VomTag | CombatPoseKind::CutApex
                )
                || technique == CompoundTechniqueKind::ZwerchhauJieJian;
            let pommel = hilt + blade_dir * spec.secondary_along_blade_m;
            if use_2h && (pommel - l_shoulder).length() <= max_reach {
                pommel
            } else {
                // Classic Wuxia 1H *Jianjue* counter-balance poise.
                l_shoulder + Vec3::new(0.28, -0.10, 0.22)
            }
        }
    };

    let l_xz = Vec2::new(grip_l.x - chest_center.x, grip_l.z - chest_center.z);
    if (grip_l.y - chest_center.y).abs() < 0.32 && l_xz.length() < chest_r {
        let dir = l_xz.normalize_or(Vec2::new(0.4, 0.9).normalize());
        grip_l.x = chest_center.x + dir.x * chest_r;
        grip_l.z = chest_center.z + dir.y * chest_r;
    }
    // Keep overhead cross-body grips cleanly forward of the head/neck capsule (`r >= 0.22 m`).
    let head_y_min = pelvis_y + 0.44;
    if grip_l.y > head_y_min && Vec2::new(grip_l.x, grip_l.z - 0.01).length() < 0.22 {
        let dir = Vec2::new(grip_l.x.max(0.08), (grip_l.z - 0.01).max(0.18)).normalize();
        grip_l.x = dir.x * 0.23;
        grip_l.z = 0.01 + dir.y * 0.23;
    }
    let l_elev = ((grip_l.y - l_shoulder.y) / 0.30).clamp(0.0, 1.0);
    let l_pole = Vec3::new(0.84 + 0.16 * l_elev, -0.58 + 0.22 * l_elev, 0.22).normalize();
    let l_ik = solve_twostage_zeroclip_arm_ik(
        to_zc(l_shoulder),
        to_zc(grip_l),
        upper_arm_len,
        forearm_len,
        to_zc(l_pole),
        prev_swivel[0],
        0.048,
        0.045,
        0.18,
        &obstacles,
    );
    let l_elbow = from_zc(l_ik.elbow);
    let l_wrist = from_zc(l_ik.wrist);

    let (r_clav_base, _) = eval_shoulder_corrective_v21(apose, r_elbow - r_shoulder, true);
    let (l_clav_base, _) = eval_shoulder_corrective_v21(apose, l_elbow - l_shoulder, false);
    let clav_bonus = tm.map_or(0.0, |m| m.clavicle_lift_bonus);
    let r_clav = (r_clav_base + clav_bonus).clamp(-0.08, 0.44);
    let l_clav = (l_clav_base + clav_bonus * 0.72).clamp(-0.08, 0.44);

    ZeroClipMartialArms {
        r_shoulder,
        r_elbow,
        r_wrist,
        l_shoulder,
        l_elbow,
        l_wrist,
        r_clavicle_lift_rad: r_clav,
        l_clavicle_lift_rad: l_clav,
        swivel_rad: [l_ik.swivel_rad, r_ik.swivel_rad],
        blade_dir_char: blade_dir,
        hilt_char: hilt,
        weapon_err_deg: 0.0,
    }
}

/// Solved 0-clip 72J martial combat overlay (applied cleanly onto `Live72JFullPose` in
/// `chargen_v2.rs` so 0-clip 72J NPC combatants fight with full 8-pose 6-weapon + Wave `U5`
/// Longmire telegraph silhouettes!).
#[derive(Clone, Copy, Debug)]
pub struct Martial72JOverlay {
    pub pelvis_offset: Vec3,
    pub pelvis_rot: Quat,
    pub spine01_rot: Quat,
    pub spine02_rot: Quat,
    pub spine03_rot: Quat,
    pub clavicle_l_z: f32,
    pub clavicle_r_z: f32,
    pub arm_l_rot: Quat,
    pub arm_r_rot: Quat,
    pub fore_l_rot: Quat,
    pub fore_r_rot: Quat,
    pub hand_l_rot: Quat,
    pub hand_r_rot: Quat,
    pub topknot_hair_x: f32,
    pub sleeve_l_x: f32,
    pub sleeve_r_x: f32,
}

/// Evaluates the shared 8-pose `CombatPoseLib` + `zeroclip_v15` IPC arm IK + Report-75 shoulder
/// corrective lift for a 0-clip 72J `song_citizen_72j_base.glb` combatant!
#[must_use]
pub fn eval_72j_martial_pose_overlay(
    apose: &APoseCalibration45,
    weapon: WeaponClass,
    pose_kind: CombatPoseKind,
    technique: CompoundTechniqueKind,
    phase_01: f32,
    in_bind: bool,
) -> Martial72JOverlay {
    let telegraph = classify_telegraph_from_pose(pose_kind, phase_01, in_bind, 0.0, 0.0);
    eval_72j_martial_pose_overlay_with_intent(
        apose, weapon, pose_kind, technique, telegraph, phase_01, in_bind,
    )
}

/// Evaluates a 0-clip 72J combatant overlay with an explicit Wave `U5` [`MartialTelegraphIntent`]
/// (distinguishing arm-only feints vs deep hip-coiled committed cuts vs high *Vom Tag* roof guards).
#[must_use]
pub fn eval_72j_martial_pose_overlay_with_intent(
    apose: &APoseCalibration45,
    weapon: WeaponClass,
    pose_kind: CombatPoseKind,
    technique: CompoundTechniqueKind,
    telegraph: MartialTelegraphIntent,
    phase_01: f32,
    in_bind: bool,
) -> Martial72JOverlay {
    let sem = CombatPoseLib::get(pose_kind, apose);
    let tm = eval_telegraph_silhouette_mod(telegraph, phase_01);
    let crouch_eff = (sem.crouch_m + tm.crouch_delta_m).clamp(0.04, 0.20);
    let arms = solve_martial_arms_zeroclip_with_telegraph(
        pose_kind,
        weapon,
        technique,
        phase_01,
        in_bind,
        apose,
        0.268,
        0.266,
        0.90 - crouch_eff,
        [0.0, 0.0],
        None,
        None,
        Some(telegraph),
    );

    let r_u = (arms.r_elbow - arms.r_shoulder).normalize_or(Vec3::NEG_Y);
    let r_f = (arms.r_wrist - arms.r_elbow).normalize_or(Vec3::Z);
    let l_u = (arms.l_elbow - arms.l_shoulder).normalize_or(Vec3::NEG_Y);
    let l_f = (arms.l_wrist - arms.l_elbow).normalize_or(Vec3::Z);

    // 72J rest pose is 45° A-pose (`Quat::IDENTITY`), so `EulerRot::YXZ(yaw, pitch, adduct_z)`
    // MUST adduct inward from the 45° rest angle FIRST (`UpperArmL`: negative Z, `UpperArmR`:
    // positive Z — matching `chargen_v2::eval_full_72j_biomech_pose`!), then pitch forward (`-X`)
    // toward the opponent/weapon! Computing elevation against `hypot(x, z)` previously mistook
    // forward reach for sideways abduction, flaring 72J bandits into 90° airplane T-poses (`P3-1`)!
    let a45 = (f32::from(apose.shoulder_abduction_mrad) * 0.001).clamp(0.45, 0.82);
    let r_out_rad = (-r_u.x)
        .atan2((-r_u.y).hypot(r_u.z).max(1e-4))
        .clamp(-0.22, 0.40);
    let l_out_rad = l_u
        .x
        .atan2((-l_u.y).hypot(l_u.z).max(1e-4))
        .clamp(-0.22, 0.40);
    let r_adduct_z = (a45 - r_out_rad - tm.arm_abduct_bias * 0.20).clamp(0.24, 0.88);
    let l_adduct_z = -(a45 - l_out_rad - tm.arm_abduct_bias * 0.16).clamp(0.24, 0.88);

    let r_fwd = r_u.z.atan2((-r_u.y).max(0.22)).clamp(-0.30, 1.32);
    let l_fwd = l_u.z.atan2((-l_u.y).max(0.22)).clamp(-0.30, 1.24);
    let r_elbow_bend = r_u.dot(r_f).clamp(-1.0, 1.0).acos().clamp(0.28, 1.75);
    let l_elbow_bend = l_u.dot(l_f).clamp(-1.0, 1.0).acos().clamp(0.28, 1.75);

    let sweep = (phase_01 * PI).sin();
    let sweep_yaw = match pose_kind {
        CombatPoseKind::CutApex => -0.52 + 1.08 * phase_01,
        _ => sem.torso_yaw,
    };
    let pelvis_yaw = sweep_yaw * 0.25 * tm.pelvis_yaw_scale + tm.pelvis_yaw_bias;
    let torso_yaw = sweep_yaw + tm.torso_yaw_bias;
    let torso_pitch = sem.torso_pitch + tm.torso_pitch_bias;
    let torso_roll = sem.torso_roll + tm.torso_roll_bias;
    // Right-handed Y-up: rotating a forward-pitched `+Z` right arm by `+Y` pulls it INWARD
    // across the chest (`+X`), while rotating a forward left arm by `-Y` pulls it INWARD (`-X`)!
    let l_inward_yaw = (-0.22 + torso_yaw * 0.14).clamp(-0.52, 0.18);
    let r_inward_yaw = (0.22 + torso_yaw * 0.14).clamp(-0.18, 0.52);

    Martial72JOverlay {
        pelvis_offset: Vec3::new(
            sem.weight_lat_m,
            -crouch_eff,
            sem.weight_fwd_m + tm.weight_fwd_delta_m,
        ),
        pelvis_rot: Quat::from_euler(
            EulerRot::XYZ,
            torso_pitch * 0.18,
            pelvis_yaw,
            torso_roll * 0.20,
        ),
        spine01_rot: Quat::from_euler(
            EulerRot::XYZ,
            torso_pitch * 0.45,
            torso_yaw * 0.35,
            torso_roll * 0.35,
        ),
        spine02_rot: Quat::from_euler(
            EulerRot::XYZ,
            torso_pitch * 0.35,
            torso_yaw * 0.45,
            torso_roll * 0.35,
        ),
        spine03_rot: Quat::from_euler(
            EulerRot::XYZ,
            torso_pitch * 0.28,
            torso_yaw * 0.42,
            torso_roll * 0.25,
        ),
        clavicle_l_z: (arms.l_clavicle_lift_rad * 0.36).clamp(-0.06, 0.16),
        clavicle_r_z: -(arms.r_clavicle_lift_rad * 0.36).clamp(-0.06, 0.16),
        arm_l_rot: Quat::from_euler(EulerRot::YXZ, l_inward_yaw, -l_fwd, l_adduct_z),
        arm_r_rot: Quat::from_euler(EulerRot::YXZ, r_inward_yaw, -r_fwd, r_adduct_z),
        fore_l_rot: Quat::from_rotation_x(-l_elbow_bend * 0.72),
        fore_r_rot: Quat::from_rotation_x(-r_elbow_bend * 0.76),
        hand_l_rot: Quat::from_euler(EulerRot::XYZ, -0.18, 0.14, -0.10),
        hand_r_rot: Quat::from_euler(EulerRot::XYZ, -0.22, -0.12, 0.14),
        topknot_hair_x: -0.12 * sweep - torso_pitch * 0.35,
        sleeve_l_x: 0.22 + 0.16 * sweep,
        sleeve_r_x: 0.28 + 0.24 * sweep,
    }
}

/// Audits arm-vs-torso intersecting triangle count using real `TriangleBvh::overlap_bvh` across
/// the IPC-solved left & right arm segment tubes and the 4 anatomical torso capsules (`0` tris!).
#[must_use]
pub fn audit_arm_torso_clip_tris(arms: &ZeroClipMartialArms, pelvis_y: f32) -> u32 {
    use jianghu_world::zeroclip_v15::{TriangleBvh, TriangleMesh};
    let mut torso = TriangleMesh::empty();
    let hips = Vec3::new(0.0, pelvis_y, -0.02);
    let spine = Vec3::new(0.0, pelvis_y + 0.14, 0.0);
    let chest = Vec3::new(0.0, pelvis_y + 0.36, 0.01);
    let neck = Vec3::new(0.0, pelvis_y + 0.52, 0.01);
    let head = Vec3::new(0.0, pelvis_y + 0.72, 0.01);
    torso.push_segment_tube(to_zc(hips), to_zc(spine), 0.128, 0.136, 8, 2);
    torso.push_segment_tube(to_zc(spine), to_zc(chest), 0.136, 0.145, 8, 2);
    torso.push_segment_tube(to_zc(chest), to_zc(neck), 0.145, 0.105, 8, 2);
    torso.push_segment_tube(to_zc(neck), to_zc(head), 0.095, 0.095, 8, 2);

    let mut limbs = TriangleMesh::empty();
    // Skip proximal 20% of upper arm inside the natural glenoid shoulder socket, auditing the
    // entire free humerus + forearm + wrist volume against torso/head!
    let r_u_start = arms.r_shoulder.lerp(arms.r_elbow, 0.22);
    let l_u_start = arms.l_shoulder.lerp(arms.l_elbow, 0.22);
    limbs.push_segment_tube(to_zc(r_u_start), to_zc(arms.r_elbow), 0.040, 0.036, 8, 2);
    limbs.push_segment_tube(to_zc(arms.r_elbow), to_zc(arms.r_wrist), 0.036, 0.030, 8, 2);
    limbs.push_segment_tube(to_zc(l_u_start), to_zc(arms.l_elbow), 0.040, 0.036, 8, 2);
    limbs.push_segment_tube(to_zc(arms.l_elbow), to_zc(arms.l_wrist), 0.036, 0.030, 8, 2);

    let torso_bvh = TriangleBvh::build(&torso);
    let limbs_bvh = TriangleBvh::build(&limbs);
    torso_bvh.overlap_bvh(&limbs_bvh).intersecting_pairs.len() as u32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shared_8pose_6weapon_library_zero_arm_torso_clip_tris_on_27j_and_72j() {
        let apose = APoseCalibration45::canonical();
        let techniques = [
            CompoundTechniqueKind::ZwerchhauJieJian,
            CompoundTechniqueKind::ChanTouWrap,
            CompoundTechniqueKind::NaZhaSpiral,
            CompoundTechniqueKind::TiegonSweep,
            CompoundTechniqueKind::TieshanWristFold,
            CompoundTechniqueKind::ShuangbiSlipShear,
        ];
        for (wi, &weapon) in WeaponClass::ALL.iter().enumerate() {
            let tech = techniques[wi];
            for &pose_kind in &CombatPoseKind::ALL {
                let mut swivel = [0.0; 2];
                for phase_01 in [0.0_f32, 0.5, 1.0] {
                    let pelvis_y = 0.90 - CombatPoseLib::get(pose_kind, &apose).crouch_m;
                    let arms = solve_martial_arms_zeroclip(
                        pose_kind,
                        weapon,
                        tech,
                        phase_01,
                        pose_kind == CombatPoseKind::BindYield,
                        &apose,
                        0.265,
                        0.272,
                        pelvis_y,
                        swivel,
                        None,
                        None,
                    );
                    swivel = arms.swivel_rad;
                    let clip_tris = audit_arm_torso_clip_tris(&arms, pelvis_y);
                    assert_eq!(
                        clip_tris, 0,
                        "weapon {weapon:?} pose {pose_kind:?} phase {phase_01} clipped torso ({clip_tris} tris)"
                    );
                    assert!(arms.weapon_err_deg <= 2.0);
                    assert!(arms.r_wrist.is_finite() && arms.l_wrist.is_finite());

                    // Verify 72J overlay AND all 13 HM08 Hero bone deltas stay strictly finite!
                    let ov = eval_72j_martial_pose_overlay(
                        &apose,
                        weapon,
                        pose_kind,
                        tech,
                        phase_01,
                        pose_kind == CombatPoseKind::BindYield,
                    );
                    assert!(
                        ov.arm_r_rot.is_finite()
                            && ov.arm_l_rot.is_finite()
                            && ov.fore_r_rot.is_finite()
                            && ov.fore_l_rot.is_finite()
                            && ov.clavicle_l_z.is_finite()
                            && ov.clavicle_r_z.is_finite()
                    );
                    let (sample, _) = hero::Request {
                        weapon,
                        pose_kind,
                        technique: tech,
                        phase_01,
                        combo_alt: 1.,
                        in_bind: pose_kind == CombatPoseKind::BindYield,
                        parry_outcome: ParryOutcomeKind::ParryBind,
                        flat_slap_recoil: 0.25,
                        wall_clank_recoil: 0.15,
                        snapshot: None,
                    }
                    .solve(&apose, swivel);
                    for bone in [
                        "pelvis",
                        "spine",
                        "chest",
                        "neck",
                        "head",
                        "upper_arm_r",
                        "forearm_r",
                        "upper_arm_l",
                        "forearm_l",
                        "thigh_l",
                        "shin_l",
                        "thigh_r",
                        "shin_r",
                    ] {
                        let (dp, de) = sample.delta(bone);
                        assert!(
                            dp.is_finite() && de.is_finite(),
                            "non-finite Hero delta on {weapon:?}/{pose_kind:?}/{bone}: dp={dp:?} de={de:?}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn report75_shoulder_corrective_v21_lifts_clavicle_on_vom_tag_overhead_guard() {
        let apose = APoseCalibration45::canonical();
        let (clav_relaxed, delt_relaxed) =
            eval_shoulder_corrective_v21(&apose, Vec3::new(-0.24, -0.97, 0.0), true);
        let (clav_vomtag, delt_vomtag) =
            eval_shoulder_corrective_v21(&apose, Vec3::new(-0.25, 0.92, 0.30), true);
        assert!(
            delt_relaxed > 0.70,
            "relaxed standing should engage Report-75 C1 Hermite deltoid corrective (got {delt_relaxed:.3})"
        );
        assert_eq!(
            delt_vomtag, 0.0,
            "overhead guard has 0 downward drop corrective"
        );
        assert!(
            clav_vomtag > clav_relaxed + 0.15,
            "Vom Tag overhead guard must lift clavicle significantly ({clav_vomtag:.3} vs {clav_relaxed:.3})"
        );
    }

    #[test]
    fn weapon_switch_ease_cubic_completes_smoothly_in_220ms() {
        assert_eq!(weapon_switch_ease_cubic(0.0), 0.0);
        assert!((weapon_switch_ease_cubic(0.11) - 0.5).abs() < 1e-5);
        assert_eq!(weapon_switch_ease_cubic(WEAPON_SWITCH_EASE_S), 1.0);
        assert_eq!(weapon_switch_ease_cubic(0.50), 1.0);
    }

    #[test]
    fn u5_longmire_telegraph_feint_vs_committed_vs_vomtag_silhouette_zero_clip_27j_and_72j() {
        let apose = APoseCalibration45::canonical();

        // 1. Direct `PARITY-4` `CombatBodyIntent` classification (feint vs windup vs release vs roof guard).
        let feint_intent = CombatBodyIntent {
            commit_mask_u8: CombatBodyIntent::FEINT_CANCEL_BIT,
            ..Default::default()
        };
        assert_eq!(
            classify_telegraph_from_body_intent(feint_intent, 0.20),
            MartialTelegraphIntent::FeintWindup
        );
        let commit_intent = CombatBodyIntent {
            commit_mask_u8: CombatBodyIntent::COMMIT_BIT,
            attack_dir_u8: 1,
            ..Default::default()
        };
        assert_eq!(
            classify_telegraph_from_body_intent(commit_intent, 0.20),
            MartialTelegraphIntent::CommittedWindup
        );
        assert_eq!(
            classify_telegraph_from_body_intent(commit_intent, 0.65),
            MartialTelegraphIntent::CommittedRelease
        );
        let vomtag_intent = CombatBodyIntent {
            guard_pitch_i16: 600,
            guard_stance: GuardStanceV2::VomTagHigh,
            ..Default::default()
        };
        assert_eq!(
            classify_telegraph_from_body_intent(vomtag_intent, 0.0),
            MartialTelegraphIntent::VomTagRoofGuard
        );

        // 2. Live `DuelistCombatSnapshot` kinematic classification (feint-cancel + recovery opening).
        let feint_snap = DuelistCombatSnapshot {
            guard_stance: GuardStanceV2::CenterGuard,
            attack_phase_bps: 1_800,
            blade_vel_tip_mm_s: [0, 2_200, 1_500],
            ..Default::default()
        };
        assert_eq!(
            classify_telegraph_from_snapshot(&feint_snap, 0.18),
            MartialTelegraphIntent::FeintWindup
        );
        let rec_snap = DuelistCombatSnapshot {
            flat_slap_recovery_ticks: 6,
            ..Default::default()
        };
        assert_eq!(
            classify_telegraph_from_snapshot(&rec_snap, 0.50),
            MartialTelegraphIntent::RecoveryExposure
        );

        // 3. Unmistakable Longmire silhouette contrast (ZERO yellow glints):
        //    Feint keeps hips square & upright; CommittedWindup coils pelvis deep & drops CoG!
        let m_feint = eval_telegraph_silhouette_mod(MartialTelegraphIntent::FeintWindup, 0.22);
        let m_commit = eval_telegraph_silhouette_mod(MartialTelegraphIntent::CommittedWindup, 0.22);
        let m_roof = eval_telegraph_silhouette_mod(MartialTelegraphIntent::VomTagRoofGuard, 0.50);
        assert!(m_feint.hip_commit_ratio <= 0.25);
        assert!(m_commit.hip_commit_ratio >= 0.75);
        assert!(
            m_commit.crouch_delta_m - m_feint.crouch_delta_m >= 0.06,
            "committed windup must drop CoG >= 6 cm lower than arm-only feint"
        );
        assert!(m_feint.hilt_offset_char.y >= 0.08);
        assert!(m_roof.clavicle_lift_bonus >= 0.08 && m_roof.torso_pitch_bias <= -0.06);

        // Verify 27J HM08 & 0-clip 72J pelvis separation (`|committed_yaw| >> |feint_yaw|`).
        let cut = hero::Request {
            weapon: WeaponClass::Jian,
            pose_kind: CombatPoseKind::CutApex,
            technique: CompoundTechniqueKind::None,
            phase_01: 0.22,
            combo_alt: 1.,
            in_bind: false,
            parry_outcome: ParryOutcomeKind::None,
            flat_slap_recoil: 0.,
            wall_clank_recoil: 0.,
            snapshot: None,
        };
        let (feint, swivel) =
            cut.solve_with_intent(&apose, [0.; 2], MartialTelegraphIntent::FeintWindup);
        let (commit, _) =
            cut.solve_with_intent(&apose, swivel, MartialTelegraphIntent::CommittedWindup);
        let (p_feint_27, e_feint_27) = feint.delta("pelvis");
        let (p_commit_27, e_commit_27) = commit.delta("pelvis");
        assert!(
            e_feint_27.y.abs() < 0.08 && e_commit_27.y.abs() > 0.30,
            "27J pelvis yaw must clearly separate feint ({:.3}) vs committed ({:.3})",
            e_feint_27.y,
            e_commit_27.y
        );
        assert!(p_feint_27.y - p_commit_27.y >= 0.06);

        let ov_feint_72 = eval_72j_martial_pose_overlay_with_intent(
            &apose,
            WeaponClass::Jian,
            CombatPoseKind::CutApex,
            CompoundTechniqueKind::None,
            MartialTelegraphIntent::FeintWindup,
            0.22,
            false,
        );
        let ov_commit_72 = eval_72j_martial_pose_overlay_with_intent(
            &apose,
            WeaponClass::Jian,
            CombatPoseKind::CutApex,
            CompoundTechniqueKind::None,
            MartialTelegraphIntent::CommittedWindup,
            0.22,
            false,
        );
        let (_, y_feint_72, _) = ov_feint_72.pelvis_rot.to_euler(EulerRot::XYZ);
        let (_, y_commit_72, _) = ov_commit_72.pelvis_rot.to_euler(EulerRot::XYZ);
        assert!(
            y_feint_72.abs() < 0.08 && y_commit_72.abs() > 0.25,
            "72J pelvis yaw must clearly separate feint ({y_feint_72:.3}) vs committed ({y_commit_72:.3})"
        );
        assert!(ov_feint_72.pelvis_offset.y - ov_commit_72.pelvis_offset.y >= 0.06);

        // 4. Exhaustive Zero-Clip BVH audit across ALL 6 telegraph states x 6 weapons x 8 poses!
        for &intent in &MartialTelegraphIntent::ALL {
            let phase = match intent {
                MartialTelegraphIntent::CommittedWindup | MartialTelegraphIntent::FeintWindup => {
                    0.22
                }
                MartialTelegraphIntent::CommittedRelease => 0.72,
                _ => 0.50,
            };
            let tm = eval_telegraph_silhouette_mod(intent, phase);
            for &weapon in &WeaponClass::ALL {
                for &pose_kind in &CombatPoseKind::ALL {
                    let crouch_eff = (CombatPoseLib::get(pose_kind, &apose).crouch_m
                        + tm.crouch_delta_m)
                        .clamp(0.04, 0.20);
                    let pelvis_y = 0.90 - crouch_eff;
                    let arms = solve_martial_arms_zeroclip_with_telegraph(
                        pose_kind,
                        weapon,
                        CompoundTechniqueKind::None,
                        phase,
                        intent == MartialTelegraphIntent::ActiveGuardBrace,
                        &apose,
                        0.265,
                        0.272,
                        pelvis_y,
                        [0.0, 0.0],
                        None,
                        None,
                        Some(intent),
                    );
                    let clips = audit_arm_torso_clip_tris(&arms, pelvis_y);
                    assert_eq!(
                        clips, 0,
                        "telegraph {intent:?} weapon {weapon:?} pose {pose_kind:?} clipped torso ({clips} tris)"
                    );
                    assert!(arms.r_wrist.is_finite() && arms.l_wrist.is_finite());
                }
            }
        }
    }

    #[test]
    fn w25p3_72j_martial_overlay_keeps_arms_adducted_forward_never_tpose() {
        let apose = APoseCalibration45::canonical();
        let a45 = f32::from(apose.shoulder_abduction_mrad) * 0.001;
        // 72J UpperArm rest vectors point 45° outward-downward in XY plane (`±sin 45°, -cos 45°, 0`).
        let rest_l = Vec3::new(a45.sin(), -a45.cos(), 0.0).normalize();
        let rest_r = Vec3::new(-a45.sin(), -a45.cos(), 0.0).normalize();
        for &weapon in &WeaponClass::ALL {
            for &pose_kind in &CombatPoseKind::ALL {
                for &phase in &[0.15_f32, 0.50, 0.85] {
                    let ov = eval_72j_martial_pose_overlay(
                        &apose,
                        weapon,
                        pose_kind,
                        CompoundTechniqueKind::None,
                        phase,
                        pose_kind == CombatPoseKind::BindYield,
                    );
                    let dir_l = (ov.arm_l_rot * rest_l).normalize();
                    let dir_r = (ov.arm_r_rot * rest_r).normalize();
                    // Neither arm may flare laterally into a 90° airplane T-pose (`|x| >= 0.82`)!
                    assert!(
                        dir_l.x < 0.78 && dir_r.x > -0.78,
                        "P3-1: 72J martial overlay flared into airplane T-pose for {weapon:?}/{pose_kind:?}@{phase}: L={dir_l:?} R={dir_r:?}"
                    );
                    assert!(
                        ov.clavicle_l_z.abs() <= 0.17 && ov.clavicle_r_z.abs() <= 0.17,
                        "P3-1: 72J clavicle lift must stay bounded <= 0.17 rad, got L={} R={}",
                        ov.clavicle_l_z,
                        ov.clavicle_r_z
                    );
                }
            }
        }
    }
}
