//! M98/M103 — `CharGen-ECS v2.0` Bevy Runtime Consumer (`大宋角色基因与模块化服饰实时渲染系统`).
//!
//! Bridges pure-integer 64-byte `jianghu_core::ResidentDNA` into live Bevy `0.20.1` citizen & NPC
//! entities across Qinghe Town and all 31 Song Empire regions:
//!   1. Attaches `ResidentDnaComponent` + deterministic 8-channel `CharGenMorphWeights` to every
//!      spawned regional citizen (`Wave1RegionalCitizenVis`), HM08 rig (`Hm08NpcRig`), and
//!      non-wildling Tier-0 NPC (`NpcRoot`), breaking the 4-clone HM08 ceiling (`132/132` unique!).
//!   2. Applies bounded, finite somatotype proportions (`height_mm`, `shoulder_bps`, `waist_bps`)
//!      to each citizen's `Transform` while calibrating `SongBiomechV11State` so `biomech_v11`'s
//!      8-probe sole floor guard (`>= +0.50 mm` clearance, zero ground clipping) is preserved!
//!   3. Applies modular Song garment pigment, contrasting trim, and micro-PBR fabric weave
//!      modulation onto cloned descendant `StandardMaterial`s (preserving baked seam/normal maps
//!      per Report 70 §2.4) plus calibrated per-`HeadgearKind` Song headgear crowns locked onto
//!      the animated `Head` bone (centered squarely atop the skull crown, zero aft slippage).
//!   4. Drives live 8-channel `CharGenMorphWeights` (`song_citizen_72j_base.glb`) and 24-channel
//!      FACS expression targets onto Bevy `MorphWeights` every frame, updating `CharGenV2Telemetry`.
//!
//! Strictly one-way client visual consumer — ZERO feedback into headless `jianghu_sim` `StateHash`es!

use crate::{
    SimRes,
    actors::{Hm08NpcRig, NpcMotionSmoother, NpcRoot},
    biomech_v11::{SongBiomechV11State, SongFootwearClass},
    wave1_render::{LakeResident, Wave1RegionalCitizenVis},
};
use bevy::{camera::visibility::VisibilityRange, prelude::*};
use jianghu_core::{
    AR7_REF_HEIGHT_MM, AgeCohort, CharGenCohortAudit, FACS_24_CHANNEL_COUNT, Facs24Targets,
    FacsMood, Faction, GenderPresentation, REGIONAL_COHORT_SIZE, ResidentDNA,
    SONG_RIG_72_JOINT_COUNT, SongFootwearArch, SongRig72Descriptor, SongSocialClass,
    SongWardrobeDescriptor, StateHash, resident_dna::APoseCalibration45, rng::mix_u64,
};
use jianghu_sim::LiveActivityGoal;
use std::path::{Path, PathBuf};

/// Minimum guaranteed sole-to-floor clearance in millimeters (`biomech_v11` invariant).
pub const MIN_PRESERVED_SOLE_CLEARANCE_MM: f32 = 0.50;

/// Relative asset path to the CC0-procedural 72-joint, 8-morph-target Song citizen base rig GLB.
pub const SONG_CITIZEN_72J_RIG_REL_PATH: &str = "models/chargen_v2/song_citizen_72j_base.glb";

/// Exact count of real vertex morph targets authored in `song_citizen_72j_base.glb`.
pub const CHARGEN_MORPH_TARGET_COUNT: usize = 8;

/// Canonical glTF `extras.targetNames` channel ordering matching `song_citizen_72j_base.glb`.
pub const CHARGEN_MORPH_TARGET_NAMES: [&str; CHARGEN_MORPH_TARGET_COUNT] = [
    "stature_tall",
    "shoulder_broad",
    "waist_full",
    "age_stoop",
    "facs_smile",
    "facs_brow_furrow",
    "facs_blink",
    "facs_jaw_open",
];

/// Maximum permitted lateral (`|x|`) deviation for centered Song headwear relative to `Head` bone.
pub const MAX_HEADGEAR_LATERAL_OFFSET_M: f32 = 0.005;
/// Maximum permitted fore/aft (`|z|`) offset from `Head` bone so headwear stays squarely centered.
pub const MAX_HEADGEAR_CROWN_Z_OFFSET_M: f32 = 0.025;
/// Minimum permitted crown height above HM08 `Head` bone origin (prevents sinking into face/cranium).
pub const MIN_HEADGEAR_CROWN_Y_M: f32 = 0.135;
/// Maximum permitted crown height above HM08 `Head` bone origin (prevents floating above skull).
pub const MAX_HEADGEAR_CROWN_Y_M: f32 = 0.175;
/// Maximum permitted absolute pitch adjustment (`rad`) relative to HM08 `Head` bone.
pub const MAX_HEADGEAR_PITCH_RAD: f32 = 0.15;

/// Near-camera `VisibilityRange` fade start (meters) in `[F10]` ArchViz perspective mode (`VIS-10`).
pub const NEAR_CAMERA_ACTOR_FADE_START_M: f32 = 0.68;
/// Near-camera `VisibilityRange` fade end (meters) — full opacity beyond `0.96 m` (preserves portraits).
pub const NEAR_CAMERA_ACTOR_FADE_END_M: f32 = 0.96;
/// Perspective-mode head-capsule distance below which an actor is culled so it never blocks `>52%` of lens.
pub const NEAR_CAMERA_ACTOR_HIDE_DIST_M: f32 = 0.90;
/// Hysteresis restore distance (meters) preventing visibility chatter when walking past the `[F10]` lens.
pub const NEAR_CAMERA_ACTOR_RESTORE_DIST_M: f32 = 0.98;

/// Shared GPU `VisibilityRange` applied to spawned actor meshes so close-up back-of-head geometry
/// fades out smoothly near the `[F10]` perspective lens while remaining 100% visible in isometric play.
#[inline]
pub const fn near_camera_actor_visibility_range() -> VisibilityRange {
    VisibilityRange {
        start_margin: NEAR_CAMERA_ACTOR_FADE_START_M..NEAR_CAMERA_ACTOR_FADE_END_M,
        end_margin: 260.0..340.0,
        use_aabb: true,
    }
}

/// Shortest 3D distance from `cam_pos` to an actor's standing torso-to-head vertical capsule
/// (`[feet_y + 0.55 m, feet_y + 1.72 m]`), catching eye-level back-of-head occlusion (`VIS-10`).
#[inline]
#[must_use]
pub fn actor_head_capsule_distance(cam_pos: Vec3, actor_feet_pos: Vec3) -> f32 {
    let clamped_y = cam_pos
        .y
        .clamp(actor_feet_pos.y + 0.55, actor_feet_pos.y + 1.72);
    cam_pos.distance(Vec3::new(actor_feet_pos.x, clamped_y, actor_feet_pos.z))
}

/// Deterministic near-camera occlusion guard for `[F10]` perspective mode (`VIS-10`).
/// Always returns `false` in `IsometricOrtho` mode; in perspective mode hides any actor whose
/// head/torso capsule intrudes within `0.15..0.90 m` of the lens (with `0.98 m` restore hysteresis).
#[inline]
#[must_use]
pub fn should_hide_near_perspective_actor(
    cam_pos: Vec3,
    actor_feet_pos: Vec3,
    is_perspective: bool,
    currently_culled: bool,
) -> bool {
    if !is_perspective || !cam_pos.is_finite() || !actor_feet_pos.is_finite() {
        return false;
    }
    let dist = actor_head_capsule_distance(cam_pos, actor_feet_pos);
    let threshold = if currently_culled {
        NEAR_CAMERA_ACTOR_RESTORE_DIST_M
    } else {
        NEAR_CAMERA_ACTOR_HIDE_DIST_M
    };
    dist < threshold
}

/// Marker tagging an actor entity currently hidden strictly by the `[F10]` near-camera occlusion guard.
#[derive(Component, Clone, Copy, Debug)]
pub struct NearCameraActorCulled;

/// Marker tagging a live regional citizen entity whose `WorldAssetRoot` has been swapped onto
/// `rust/assets/models/chargen_v2/song_citizen_72j_base.glb` (`VIS-08`).
#[derive(Component, Clone, Copy, Debug)]
pub struct LiveSong72JRigSpawned;

/// Marker placed on cached 72-joint bone entities so procedural `APoseCalibration45` + gait updates
/// stay strictly disjoint from root `Transform` queries.
#[derive(Component, Clone, Copy, Debug)]
pub struct Live72JBonePart;

/// Cached 72-joint skeleton bone handles on a `LiveSong72JRigSpawned` entity.
#[derive(Component, Clone, Copy, Debug, Default)]
pub struct Live72JBoneRig {
    pub spine: Option<Entity>,
    pub clav_l: Option<Entity>,
    pub clav_r: Option<Entity>,
    pub arm_l: Option<Entity>,
    pub arm_r: Option<Entity>,
    pub fore_l: Option<Entity>,
    pub fore_r: Option<Entity>,
    pub thigh_l: Option<Entity>,
    pub thigh_r: Option<Entity>,
    pub shin_l: Option<Entity>,
    pub shin_r: Option<Entity>,
    pub sleeve_l: Option<Entity>,
    pub sleeve_r: Option<Entity>,
    pub sash: Option<Entity>,
}

/// Optional test/runtime override handle for `song_citizen_72j_base.glb#Scene0` when `AssetServer` is absent.
#[derive(Resource, Clone)]
pub struct Song72JRigSceneHandle(pub Handle<WorldAsset>);

/// Evaluates relaxed `APoseCalibration45` + bipedal walk-cycle joint rotations for a live 72j rig.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Live72JPoseAngles {
    pub clavicle_z: f32,
    pub arm_adduct_z: f32,
    pub arm_swing_x: f32,
    pub forearm_bend_x: f32,
    pub hip_abduct_z: f32,
    pub thigh_swing_x: f32,
    pub shin_bend_x: f32,
    pub spine_breath_x: f32,
    pub cloth_sway_x: f32,
}

/// Computes deterministic finite joint angles from pure-integer `APoseCalibration45` and gait state.
#[must_use]
pub fn eval_apose45_72j_pose(
    a_pose: &APoseCalibration45,
    walking: bool,
    phase: f32,
    t: f32,
) -> Live72JPoseAngles {
    // Standing arm drop ~76 deg (1,326 mrad) evaluated against 45-deg A-pose rest (785 mrad)
    let (delta_mrad, deltoid_bps) = a_pose.compute_shoulder_corrective_mrad(1_326);
    let deltoid_k = (f32::from(deltoid_bps) * 0.0001).clamp(0.0, 1.0);
    let clavicle_z = (f32::from(a_pose.clavicle_lift_mrad) * 0.001) * (0.28 + 0.16 * deltoid_k);
    // Gentle inward arm adduction from bind A-pose to natural relaxed Song stance
    let arm_adduct_z = (f32::from(delta_mrad).max(0.0) * 0.001) * 0.30;
    let forearm_bend_x = -(f32::from(a_pose.elbow_bend_mrad) * 0.001);
    let hip_abduct_z = (f32::from(a_pose.hip_abduction_mrad) * 0.001) * 0.22;

    let gait_ang = t * 5.2 + phase;
    let stride = if walking { gait_ang.sin() } else { 0.0 };
    let arm_swing_x = stride * 0.28;
    let thigh_swing_x = stride * 0.34;
    let shin_bend_x = if walking {
        (gait_ang.cos().max(0.0)) * 0.36
    } else {
        0.04
    };
    let spine_breath_x = (t * 1.45 + phase).sin() * 0.018;
    let cloth_sway_x = (t * 2.1 + phase).sin() * 0.045 + stride * 0.10;

    Live72JPoseAngles {
        clavicle_z,
        arm_adduct_z,
        arm_swing_x,
        forearm_bend_x,
        hip_abduct_z,
        thigh_swing_x,
        shin_bend_x,
        spine_breath_x,
        cloth_sway_x,
    }
}

/// Live ECS component carrying a citizen's exact 64-byte `ResidentDNA`, 72-joint Song skeletal
/// descriptor, `45°` A-pose calibration, modular Song wardrobe specification, and live 24-channel FACS state.
#[derive(Component, Clone, Copy, Debug)]
pub struct ResidentDnaComponent {
    pub dna: ResidentDNA,
    pub rig_72: SongRig72Descriptor,
    pub a_pose_45: APoseCalibration45,
    pub wardrobe: SongWardrobeDescriptor,
    pub facs_24: Facs24Targets,
    #[allow(dead_code)]
    pub base_scale: Vec3,
    pub applied_scale: Vec3,
    pub sole_clearance_mm: f32,
    pub applied_visuals: bool,
    last_window: Option<u64>,
    last_xz: Option<Vec2>,
}

impl ResidentDnaComponent {
    /// Builds a validated runtime `ResidentDnaComponent` from a deterministic 64-byte `ResidentDNA`
    /// and its spawn-time base scale, verifying finite transforms, `APoseCalibration45`, and floor clearance.
    pub fn from_dna(dna: ResidentDNA, base_scale: Vec3) -> Self {
        let safe_base = sanitize_base_scale(base_scale);
        let applied_scale = compute_somatotype_scale(&dna, safe_base);
        let rig_72 = dna.rig_72_descriptor();
        let a_pose_45 = APoseCalibration45::for_dna(&dna);
        debug_assert!(a_pose_45.is_valid_45deg_calibration());
        let wardrobe = dna.wardrobe_descriptor();
        let facs_24 = dna.evaluate_facs_24(FacsMood::Serene, 0, 0);
        let biomech = calibrate_biomech_for_dna(&dna, 0.0);
        Self {
            dna,
            rig_72,
            a_pose_45,
            wardrobe,
            facs_24,
            base_scale: safe_base,
            applied_scale,
            sole_clearance_mm: biomech.min_sole_y_mm,
            applied_visuals: false,
            last_window: None,
            last_xz: None,
        }
    }
}

// Rendering two simulation steps at a time used to strand odd IDs on
// the wrong side of a modulo test. Consume each observed interval once,
// including the first sample after binding or returning from an absence.
fn sample_window(last: &mut Option<u64>, tick: u64, id: u32) -> bool {
    let window = tick.saturating_add(u64::from(id % 4)) / 4;
    last.replace(window) != Some(window)
}

#[cfg(test)]
#[test]
fn qinghe_face_windows_cover_both_parities_and_skip_stationary_repeats() {
    for id in 0..12 {
        let mut last = None;
        assert!(sample_window(&mut last, 0, id));
        for k in 0..16 {
            let mut calls = 0;
            for offset in [2, 2, 4, 4] {
                calls += usize::from(sample_window(&mut last, 4 * k + offset, id));
            }
            assert_eq!(calls, 1);
        }
        for tick in [109, 134, 99, 260] {
            assert!(sample_window(&mut last, tick, id));
            assert!(!sample_window(&mut last, tick, id));
        }
    }
}

/// HM08 pieces span a named node and its mesh children. Carry the
/// name-derived dye to primitives without relying on child enumeration.
#[derive(Clone, Copy)]
enum Cloth {
    Robe,
    Apron,
    Cuff,
    Lining,
    Cap,
    Sash,
    Shoes,
    Trouser,
}

impl Cloth {
    fn from_node(name: &str) -> Option<Self> {
        if name.contains("OuterGarment") {
            Some(Self::Robe)
        } else if name.contains("MerchantApron") {
            Some(Self::Apron)
        } else if name.contains("Jiaoling") || name.contains("Cuff") {
            Some(Self::Cuff)
        } else if name.contains("Inner") {
            Some(Self::Lining)
        } else if name.contains("Ruanjiao") {
            Some(Self::Cap)
        } else if name.contains("WaistSash") {
            Some(Self::Sash)
        } else if name.contains("Boot") {
            Some(Self::Shoes)
        } else if name.contains("Trousers") {
            Some(Self::Trouser)
        } else {
            None
        }
    }
    fn dye(self, mut material: StandardMaterial) -> StandardMaterial {
        // Linear multipliers applied over the baked ochre hemp, tan
        // apron and indigo twill. Leave skin and embroidery alone.
        let (r, g, b, roughness) = match self {
            Self::Robe => (0.118, 0.525, 1.23, 0.78),
            Self::Apron => (1.14, 0.96, 0.81, 0.84),
            Self::Cuff => (1.62, 1.10, 0.84, 0.49),
            Self::Lining => (0.95, 0.93, 0.90, 0.71),
            Self::Sash => (0.65, 0.33, 0.27, 0.57),
            Self::Cap => (0.64, 0.84, 1.14, 0.70),
            Self::Shoes => (0.69, 0.78, 0.98, 0.68),
            Self::Trouser => (0.55, 0.85, 1.13, 0.79),
        };
        material.base_color = Color::linear_rgb(r, g, b);
        material.perceptual_roughness = roughness;
        material.metallic = 0.;
        material
    }
}

/// Deterministic 8-channel `CharGen-ECS v2.0` vertex morph weights mapped from `ResidentDNA`
/// somatotype, age cohort, and live 24-channel FACS targets (aligned 1-to-1 with
/// `rust/assets/models/chargen_v2/song_citizen_72j_base.glb` `extras.targetNames`):
/// `[stature_tall, shoulder_broad, waist_full, age_stoop, facs_smile, facs_brow_furrow, facs_blink, facs_jaw_open]`.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct CharGenMorphWeights {
    pub weights: [f32; CHARGEN_MORPH_TARGET_COUNT],
}

impl Default for CharGenMorphWeights {
    fn default() -> Self {
        Self {
            weights: [0.0; CHARGEN_MORPH_TARGET_COUNT],
        }
    }
}

impl CharGenMorphWeights {
    /// Derives all 8 strictly bounded `[0.0, 1.0]`, finite morph weights deterministically from
    /// a citizen's 64-byte `ResidentDNA` and live `Facs24Targets`.
    pub fn from_dna_and_facs(dna: &ResidentDNA, facs: &Facs24Targets) -> Self {
        let stature_tall = ((f32::from(dna.height_mm) - 1_460.0) / 500.0).clamp(0.0, 1.0);
        let shoulder_broad = ((f32::from(dna.shoulder_bps) - 8_200.0) / 4_000.0).clamp(0.0, 1.0);
        let waist_full = ((f32::from(dna.waist_bps) - 8_000.0) / 4_500.0).clamp(0.0, 1.0);

        let age_norm = ((f32::from(dna.age_years) - 8.0) / 87.0).clamp(0.0, 1.0);
        let stoop_norm = ((f32::from(dna.posture_stoop_bps) + 600.0) / 2_400.0).clamp(0.0, 1.0);
        let cohort_floor = match dna.age_cohort() {
            AgeCohort::Youth => 0.00,
            AgeCohort::YoungAdult => 0.05,
            AgeCohort::PrimeAdult => 0.16,
            AgeCohort::Mature => 0.42,
            AgeCohort::Elder => 0.72,
        };
        let age_stoop = (0.25 * cohort_floor + 0.25 * age_norm + 0.50 * stoop_norm).clamp(0.0, 1.0);

        let mut out = Self {
            weights: [
                stature_tall,
                shoulder_broad,
                waist_full,
                age_stoop,
                0.0,
                0.0,
                0.0,
                0.0,
            ],
        };
        out.update_live_facs(facs);
        out
    }

    /// Refreshes the 4 live facial expression channels (`facs_smile`, `facs_brow_furrow`,
    /// `facs_blink`, `facs_jaw_open`) from 24-channel `Facs24Targets` without disturbing somatotype.
    #[inline]
    pub fn update_live_facs(&mut self, facs: &Facs24Targets) {
        self.weights[4] = ((f32::from(facs.weights_bps[17]) + f32::from(facs.weights_bps[18]))
            * 0.00005)
            .clamp(0.0, 1.0);
        self.weights[5] = ((f32::from(facs.weights_bps[11]) + f32::from(facs.weights_bps[12]))
            * 0.00005)
            .clamp(0.0, 1.0);
        self.weights[6] = ((f32::from(facs.weights_bps[0]) + f32::from(facs.weights_bps[1]))
            * 0.00005)
            .clamp(0.0, 1.0);
        self.weights[7] = (f32::from(facs.weights_bps[16]) * 0.0001).clamp(0.0, 1.0);
    }

    /// Returns `true` iff every morph channel is finite and within `[0.0, 1.0]`.
    #[inline]
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn is_finite_and_bounded(&self) -> bool {
        self.weights
            .iter()
            .all(|w| w.is_finite() && (0.0..=1.0).contains(w))
    }
}

/// Applies deterministic 8-channel `CharGenMorphWeights` onto a Bevy `MorphWeights` slice when
/// the mesh exposes the canonical 8-target `song_citizen_72j_base.glb` morph layout.
#[inline]
pub fn apply_chargen_morph_weights(morph: &CharGenMorphWeights, weights: &mut [f32]) -> bool {
    if weights.len() == CHARGEN_MORPH_TARGET_COUNT {
        for (dst, &src) in weights.iter_mut().zip(morph.weights.iter()) {
            *dst = if src.is_finite() {
                src.clamp(0.0, 1.0)
            } else {
                0.0
            };
        }
        true
    } else {
        false
    }
}

/// All 16 authentic Northern Song headwear / coiffure classes (`ResidentDNA::headgear` `0..=15`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum HeadgearKind {
    BareTopknot = 0,
    DongpojinCap = 1,
    ZhanjiaoFutou = 2,
    BambooDouli = 3,
    JadeHairpinCrown = 4,
    PeonyHaircomb = 5,
    ArtisanKerchief = 6,
    FeltCaravanHat = 7,
    LotusDaoistCoronet = 8,
    MonasticTonsure = 9,
    SilkRibbonChignon = 10,
    SifangjinCap = 11,
    LacqueredBambooCap = 12,
    IronKettleHelmet = 13,
    PearlCourtBun = 14,
    ReedBoatmanHat = 15,
}

impl HeadgearKind {
    pub const COUNT: usize = 16;

    #[cfg_attr(not(test), allow(dead_code))]
    pub const ALL: [Self; Self::COUNT] = [
        Self::BareTopknot,
        Self::DongpojinCap,
        Self::ZhanjiaoFutou,
        Self::BambooDouli,
        Self::JadeHairpinCrown,
        Self::PeonyHaircomb,
        Self::ArtisanKerchief,
        Self::FeltCaravanHat,
        Self::LotusDaoistCoronet,
        Self::MonasticTonsure,
        Self::SilkRibbonChignon,
        Self::SifangjinCap,
        Self::LacqueredBambooCap,
        Self::IronKettleHelmet,
        Self::PearlCourtBun,
        Self::ReedBoatmanHat,
    ];

    /// Maps a raw `ResidentDNA::headgear` discriminant (`0..=15`) onto its `HeadgearKind`.
    #[inline]
    pub const fn from_headgear_id(id: u8) -> Self {
        match id % 16 {
            0 => Self::BareTopknot,
            1 => Self::DongpojinCap,
            2 => Self::ZhanjiaoFutou,
            3 => Self::BambooDouli,
            4 => Self::JadeHairpinCrown,
            5 => Self::PeonyHaircomb,
            6 => Self::ArtisanKerchief,
            7 => Self::FeltCaravanHat,
            8 => Self::LotusDaoistCoronet,
            9 => Self::MonasticTonsure,
            10 => Self::SilkRibbonChignon,
            11 => Self::SifangjinCap,
            12 => Self::LacqueredBambooCap,
            13 => Self::IronKettleHelmet,
            14 => Self::PearlCourtBun,
            _ => Self::ReedBoatmanHat,
        }
    }

    /// Returns `true` for headwear classes that spawn a lightweight modular Song accent mesh.
    #[inline]
    pub const fn has_accent_mesh(self) -> bool {
        matches!(
            self,
            Self::DongpojinCap
                | Self::ZhanjiaoFutou
                | Self::BambooDouli
                | Self::JadeHairpinCrown
                | Self::ArtisanKerchief
                | Self::FeltCaravanHat
                | Self::LotusDaoistCoronet
                | Self::SilkRibbonChignon
                | Self::SifangjinCap
                | Self::LacqueredBambooCap
                | Self::IronKettleHelmet
                | Self::ReedBoatmanHat
        )
    }
}

/// Calibrated crown placement offset relative to the HM08 / 72-joint `Head` bone.
///
/// Audited against all 6 HM08 skull meshes (`rust/assets/models/m38_chars/song_*_27j.glb`):
/// - Skull apex `Y` in `Head`-local space spans `0.143..0.175 m` (median `0.162 m`).
/// - Skull apex `Z` in `Head`-local space spans `+0.005..+0.017 m` (`+Z` = anterior face;
///   negative `Z` shifts aft onto the occiput, producing the aft-slipped cap seen in `m97_05.png`).
/// - HM08 `Head` local `+Y` tilts slightly aft (`~-0.05 rad`), neutralized by a gentle positive
///   `pitch_rad` (`Quat::from_rotation_x`) so crowns sit horizontally level atop the skull.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HeadgearCrownOffset {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub pitch_rad: f32,
}

impl HeadgearCrownOffset {
    /// Converts this calibrated offset into a Bevy `Head`-bone-local `Transform`.
    #[inline]
    pub fn to_transform(self) -> Transform {
        Transform {
            translation: Vec3::new(self.x, self.y, self.z),
            rotation: Quat::from_rotation_x(self.pitch_rad),
            scale: Vec3::ONE,
        }
    }
}

/// Returns the calibrated `Head`-bone-local crown placement `(x, y, z, pitch_rad)` for every
/// Northern Song `HeadgearKind` so caps, futou, douli, headbands, helmets, crowns, and chignons
/// sit squarely centered atop the skull crown with `|z| <= 0.025 m`, zero floating, and zero aft slip.
#[inline]
pub const fn headgear_head_bone_offset(kind: HeadgearKind) -> HeadgearCrownOffset {
    match kind {
        HeadgearKind::BareTopknot => HeadgearCrownOffset {
            x: 0.0,
            y: 0.164,
            z: 0.006,
            pitch_rad: 0.035,
        },
        HeadgearKind::DongpojinCap => HeadgearCrownOffset {
            x: 0.0,
            y: 0.156,
            z: 0.010,
            pitch_rad: 0.055,
        },
        HeadgearKind::ZhanjiaoFutou => HeadgearCrownOffset {
            x: 0.0,
            y: 0.154,
            z: 0.012,
            pitch_rad: 0.050,
        },
        HeadgearKind::BambooDouli => HeadgearCrownOffset {
            x: 0.0,
            y: 0.166,
            z: 0.012,
            pitch_rad: 0.030,
        },
        HeadgearKind::JadeHairpinCrown => HeadgearCrownOffset {
            x: 0.0,
            y: 0.162,
            z: 0.006,
            pitch_rad: 0.040,
        },
        HeadgearKind::PeonyHaircomb => HeadgearCrownOffset {
            x: 0.0,
            y: 0.158,
            z: 0.008,
            pitch_rad: 0.040,
        },
        HeadgearKind::ArtisanKerchief => HeadgearCrownOffset {
            x: 0.0,
            y: 0.146,
            z: 0.010,
            pitch_rad: 0.045,
        },
        HeadgearKind::FeltCaravanHat => HeadgearCrownOffset {
            x: 0.0,
            y: 0.158,
            z: 0.011,
            pitch_rad: 0.040,
        },
        HeadgearKind::LotusDaoistCoronet => HeadgearCrownOffset {
            x: 0.0,
            y: 0.163,
            z: 0.007,
            pitch_rad: 0.045,
        },
        HeadgearKind::MonasticTonsure => HeadgearCrownOffset {
            x: 0.0,
            y: 0.162,
            z: 0.006,
            pitch_rad: 0.030,
        },
        HeadgearKind::SilkRibbonChignon => HeadgearCrownOffset {
            x: 0.0,
            y: 0.156,
            z: 0.004,
            pitch_rad: 0.035,
        },
        HeadgearKind::SifangjinCap => HeadgearCrownOffset {
            x: 0.0,
            y: 0.156,
            z: 0.010,
            pitch_rad: 0.055,
        },
        HeadgearKind::LacqueredBambooCap => HeadgearCrownOffset {
            x: 0.0,
            y: 0.155,
            z: 0.010,
            pitch_rad: 0.050,
        },
        HeadgearKind::IronKettleHelmet => HeadgearCrownOffset {
            x: 0.0,
            y: 0.152,
            z: 0.012,
            pitch_rad: 0.045,
        },
        HeadgearKind::PearlCourtBun => HeadgearCrownOffset {
            x: 0.0,
            y: 0.160,
            z: 0.005,
            pitch_rad: 0.035,
        },
        HeadgearKind::ReedBoatmanHat => HeadgearCrownOffset {
            x: 0.0,
            y: 0.166,
            z: 0.012,
            pitch_rad: 0.030,
        },
    }
}

/// Returns `true` for HM08 glTF mesh nodes that already carry a sculpted Song hat or helmet
/// (`FutouCrown`, `FutouWings`, `RuanjiaoFutou`, `DongpoJin`, `DoumouDome`, `FengchiWings`),
/// preventing duplicate procedural `CharGenHeadgearAccent` primitives from clipping through them.
#[inline]
pub fn is_builtin_hm08_headgear_mesh_name(name: &str) -> bool {
    let s = name.to_ascii_lowercase();
    s.contains("futou") || s.contains("dongpojin") || s.contains("doumou") || s.contains("fengchi")
}

/// Returns `true` for organic anatomy and hair mesh nodes that must retain natural skin/hair/eye
/// pigments instead of receiving modular silk garment dye tints.
#[inline]
pub fn is_organic_non_garment_mesh_name(name: &str) -> bool {
    let s = name.to_ascii_lowercase();
    s.contains("skin")
        || s.contains("body")
        || s.contains("eye")
        || s.contains("teeth")
        || s.contains("tongue")
        || s.contains("lash")
        || s.contains("hair")
        || s.contains("topknot")
        || s.contains("bun")
        || s.contains("beard")
        || s.contains("stubble")
}

/// Validates a `HeadgearCrownOffset` against strict centered-crown bounds (rejecting aft slippage,
/// floating hats, skull sinking, lateral skew, excessive pitch, or non-finite values).
pub fn validate_headgear_crown_offset(offset: HeadgearCrownOffset) -> Result<(), &'static str> {
    if !(offset.x.is_finite()
        && offset.y.is_finite()
        && offset.z.is_finite()
        && offset.pitch_rad.is_finite())
    {
        return Err("non-finite headgear crown offset");
    }
    if offset.x.abs() > MAX_HEADGEAR_LATERAL_OFFSET_M {
        return Err("headgear lateral x offset exceeds centered crown tolerance");
    }
    if offset.y < MIN_HEADGEAR_CROWN_Y_M {
        return Err("headgear y offset sinks below upper skull crown");
    }
    if offset.y > MAX_HEADGEAR_CROWN_Y_M {
        return Err("headgear y offset floats above skull crown");
    }
    if offset.z.abs() > MAX_HEADGEAR_CROWN_Z_OFFSET_M {
        return Err("headgear z offset exceeds |0.025 m| centered crown envelope");
    }
    if offset.z < -0.005 {
        return Err("headgear z offset slips aft behind skull center");
    }
    if offset.pitch_rad.abs() > MAX_HEADGEAR_PITCH_RAD {
        return Err("headgear pitch exceeds ergonomic crown leveling tolerance");
    }
    Ok(())
}

/// Locates `song_citizen_72j_base.glb` across client runtime & `cargo test` working directories.
pub fn resolve_song_citizen_72j_rig_path() -> Option<PathBuf> {
    let candidates = [
        PathBuf::from("assets").join(SONG_CITIZEN_72J_RIG_REL_PATH),
        PathBuf::from("rust/assets").join(SONG_CITIZEN_72J_RIG_REL_PATH),
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../assets")
            .join(SONG_CITIZEN_72J_RIG_REL_PATH),
    ];
    candidates.into_iter().find(|p| p.is_file())
}

/// Verifies a serialized `.glb` on disk is a valid glTF 2.0 binary carrying exact `72` skin joints,
/// `>= 8` canonical `CharGen-ECS v2.0` morph targets on every primitive, and `>= 4` PBR materials.
pub fn verify_song_citizen_72j_rig_glb_at(path: &Path) -> bool {
    let Ok(raw) = std::fs::read(path) else {
        return false;
    };
    if raw.len() < 28 {
        return false;
    }
    let magic = u32::from_le_bytes([raw[0], raw[1], raw[2], raw[3]]);
    let version = u32::from_le_bytes([raw[4], raw[5], raw[6], raw[7]]);
    let total_len = u32::from_le_bytes([raw[8], raw[9], raw[10], raw[11]]) as usize;
    if magic != 0x4654_6C67 || version != 2 || total_len != raw.len() {
        return false;
    }
    let c0_len = u32::from_le_bytes([raw[12], raw[13], raw[14], raw[15]]) as usize;
    let c0_type = u32::from_le_bytes([raw[16], raw[17], raw[18], raw[19]]);
    if c0_type != 0x4E4F_534A || 20 + c0_len > raw.len() {
        return false;
    }
    let Ok(doc) = serde_json::from_slice::<serde_json::Value>(&raw[20..20 + c0_len]) else {
        return false;
    };
    let joints_ok = doc
        .get("skins")
        .and_then(|s| s.get(0))
        .and_then(|s| s.get("joints"))
        .and_then(|j| j.as_array())
        .is_some_and(|arr| arr.len() == SONG_RIG_72_JOINT_COUNT);
    let mats_ok = doc
        .get("materials")
        .and_then(|m| m.as_array())
        .is_some_and(|arr| arr.len() >= 4);
    let mesh0 = doc.get("meshes").and_then(|m| m.get(0));
    let names_ok = mesh0
        .and_then(|m| m.get("extras"))
        .and_then(|e| e.get("targetNames"))
        .and_then(|t| t.as_array())
        .is_some_and(|arr| {
            arr.len() >= CHARGEN_MORPH_TARGET_COUNT
                && CHARGEN_MORPH_TARGET_NAMES
                    .iter()
                    .enumerate()
                    .all(|(i, expected)| arr[i].as_str() == Some(*expected))
        });
    let prims_ok = mesh0
        .and_then(|m| m.get("primitives"))
        .and_then(|p| p.as_array())
        .is_some_and(|prims| {
            !prims.is_empty()
                && prims.iter().all(|p| {
                    p.get("targets")
                        .and_then(|t| t.as_array())
                        .is_some_and(|t| t.len() >= CHARGEN_MORPH_TARGET_COUNT)
                })
        });
    joints_ok && mats_ok && names_ok && prims_ok
}

/// Checks whether the canonical `song_citizen_72j_base.glb` asset is present and valid on disk.
pub fn verify_song_citizen_72j_rig_glb() -> bool {
    resolve_song_citizen_72j_rig_path().is_some_and(|p| verify_song_citizen_72j_rig_glb_at(&p))
}

/// Marker preventing redundant `StandardMaterial` cloning on descendant citizen meshes.
#[derive(Component)]
pub struct CharGenWardrobeTinted;

/// Marker tagging a lightweight modular Song headgear accent spawned from `ResidentDNA::headgear`.
#[derive(Component, Clone, Copy, Debug)]
pub struct CharGenHeadgearAccent {
    #[allow(dead_code)]
    pub headgear_id: u8,
}

/// Shared primitive meshes for lightweight modular Song headgear accents (zero per-citizen mesh alloc).
#[derive(Clone)]
pub struct CharGenHeadgearMeshCache {
    pub douli_brim: Handle<Mesh>,
    weave: Handle<Image>,
    pub scholar_cap: Handle<Mesh>,
    pub jade_pin: Handle<Mesh>,
    pub headband_ring: Handle<Mesh>,
}

/// Live `CharGen-ECS v2.0` runtime diversity, rig, morph, FACS & wardrobe telemetry resource
/// (read by HUD / QA critics / showcase logs).
#[derive(Resource, Clone, Debug)]
pub struct CharGenV2Telemetry {
    pub unique_dna_count: u32,
    pub total_bound_entities: u32,
    pub active_72j_rigs: u32,
    pub live_72j_spawned_count: u32,
    pub active_apose45_calibrated: u32,
    pub active_facs_channels: u32,
    pub active_morph_entities: u32,
    pub morph_target_count: u32,
    pub rig_glb_verified: bool,
    pub wardrobe_variants: u32,
    pub max_clone_cluster: u32,
    pub entropy_milli_bits: u32,
    pub min_sole_clearance_mm: f32,
    pub regional_132_unique: u32,
    pub audit_hash: StateHash,
    pub last_audited_count: u32,
    pub last_audited_tick: u64,
}

impl Default for CharGenV2Telemetry {
    fn default() -> Self {
        Self {
            unique_dna_count: 0,
            total_bound_entities: 0,
            active_72j_rigs: 0,
            live_72j_spawned_count: 0,
            active_apose45_calibrated: 0,
            active_facs_channels: 0,
            active_morph_entities: 0,
            morph_target_count: CHARGEN_MORPH_TARGET_COUNT as u32,
            rig_glb_verified: false,
            wardrobe_variants: 0,
            max_clone_cluster: 0,
            entropy_milli_bits: 0,
            min_sole_clearance_mm: 0.0,
            regional_132_unique: 0,
            audit_hash: StateHash::builder().finish(),
            last_audited_count: u32::MAX,
            last_audited_tick: u64::MAX,
        }
    }
}

impl CharGenV2Telemetry {
    /// English-first, Chinese-auxiliary status summary for HUD & diagnostic reports.
    pub fn format_status_en_zh(&self) -> String {
        let sole_ok = self.min_sole_clearance_mm.is_finite()
            && self.min_sole_clearance_mm >= MIN_PRESERVED_SOLE_CLEARANCE_MM - 0.001;
        format!(
            "CharGen-ECS v2.0 (角色基因v2): DNA {}/{} unique | 72J rigs={} live_glb={} (glb={}) | \
             APose45={} | morphs={}x{}ch | FACS24={} ch | wardrobes={} | max_clone={} | H={} | \
             sole_clear={:.2} mm ({}) | reg132={}/132 | hash={}",
            self.unique_dna_count,
            self.total_bound_entities,
            self.active_72j_rigs,
            self.live_72j_spawned_count,
            if self.rig_glb_verified { "OK" } else { "MISS" },
            self.active_apose45_calibrated,
            self.active_morph_entities,
            self.morph_target_count,
            self.active_facs_channels,
            self.wardrobe_variants,
            self.max_clone_cluster,
            CharGenCohortAudit::fmt_milli_bits(self.entropy_milli_bits),
            self.min_sole_clearance_mm,
            if sole_ok { "PASS" } else { "FAIL" },
            self.regional_132_unique,
            self.audit_hash.short_hex(),
        )
    }

    /// Recomputes telemetry cleanly from a slice of active `ResidentDNA` structs and sole clearances.
    pub fn update_from_slice(
        &mut self,
        dnas: &[ResidentDNA],
        min_sole_clearance_mm: f32,
        regional_132_unique: u32,
        tick: u64,
    ) {
        let audit = CharGenCohortAudit::audit_roster(dnas);
        self.unique_dna_count = audit.unique_dna_count;
        self.total_bound_entities = audit.total_citizens;
        self.active_72j_rigs = audit.active_72j_rigs;
        self.active_facs_channels = audit.active_facs_channels;
        self.morph_target_count = CHARGEN_MORPH_TARGET_COUNT as u32;
        self.wardrobe_variants = audit.unique_wardrobe_variants;
        self.max_clone_cluster = audit.max_dna_clone_cluster;
        self.entropy_milli_bits = audit.wardrobe_soma_entropy_milli_bits;
        self.min_sole_clearance_mm = if min_sole_clearance_mm.is_finite() {
            min_sole_clearance_mm
        } else {
            f32::NEG_INFINITY
        };
        self.regional_132_unique = regional_132_unique;
        self.audit_hash = audit.state_hash;
        self.last_audited_count = audit.total_citizens;
        self.last_audited_tick = tick;
    }
}

/// Maps pure-core `SongFootwearArch` 1-to-1 onto `biomech_v11::SongFootwearClass`.
#[inline]
pub const fn map_footwear_class(arch: SongFootwearArch) -> SongFootwearClass {
    match arch {
        SongFootwearArch::SilkCloudSlipper => SongFootwearClass::SilkCloudSlipper,
        SongFootwearArch::OfficialLeatherBoot => SongFootwearClass::OfficialLeatherBoot,
        SongFootwearArch::WovenStrawSandal => SongFootwearClass::WovenStrawSandal,
        SongFootwearArch::EmbroideredCourtShoe => SongFootwearClass::EmbroideredCourtShoe,
        SongFootwearArch::HeavyIronWarBoot => SongFootwearClass::HeavyIronWarBoot,
    }
}

/// Sanitizes an entity's spawn scale against NaN/Inf/degenerate values before applying somatotype.
#[inline]
pub fn sanitize_base_scale(raw: Vec3) -> Vec3 {
    let clean = |v: f32| -> f32 {
        if v.is_finite() && v > 0.05 {
            v.clamp(0.70, 1.45)
        } else {
            1.0
        }
    };
    Vec3::new(clean(raw.x), clean(raw.y), clean(raw.z))
}

/// Computes strictly bounded, finite per-citizen somatotype proportions `(sx, sy, sz)` from
/// `ResidentDNA` while preserving natural Northern Song anatomical proportions and ground pivot.
#[inline]
pub fn compute_somatotype_scale(dna: &ResidentDNA, base_scale: Vec3) -> Vec3 {
    let base = sanitize_base_scale(base_scale);
    let height_ratio = (f32::from(dna.height_mm) / f32::from(AR7_REF_HEIGHT_MM)).clamp(0.88, 1.12);
    let shoulder_ratio = (f32::from(dna.shoulder_bps) / 10_000.0).clamp(0.90, 1.14);
    let waist_ratio = (f32::from(dna.waist_bps) / 10_000.0).clamp(0.89, 1.13);

    // Blend lateral/depth axes gently with vertical stature so sleeves and knees never shear.
    let sx = (base.x * (0.55 * height_ratio + 0.45 * shoulder_ratio)).clamp(0.82, 1.38);
    let sy = (base.y * height_ratio).clamp(0.82, 1.38);
    let sz = (base.z * (0.55 * height_ratio + 0.45 * waist_ratio)).clamp(0.82, 1.38);
    Vec3::new(sx, sy, sz)
}

/// Calibrates a `biomech_v11::SongBiomechV11State` directly from `ResidentDNA` stature, waist girth,
/// `APoseCalibration45` shoulder/hip/sole geometry, and Song footwear class, stepping one rest-stance
/// pass so `min_sole_y_mm >= +0.50 mm` from frame 0.
pub fn calibrate_biomech_for_dna(dna: &ResidentDNA, phase_offset: f32) -> SongBiomechV11State {
    let rig_scale = (f32::from(dna.height_mm) / f32::from(AR7_REF_HEIGHT_MM)).clamp(0.85, 1.15);
    let waist_mult = (f32::from(dna.waist_bps) / 10_000.0).clamp(0.88, 1.16);
    let a_pose = APoseCalibration45::for_dna(dna);
    let (_, deltoid_bps) = a_pose.compute_shoulder_corrective_mrad(1_326);
    let apose_clearance_bonus =
        (f32::from(a_pose.hip_abduction_mrad) * 0.00004) + (f32::from(deltoid_bps) * 0.0000004);
    let mut state = SongBiomechV11State::for_archetype(dna.footwear & 0x07, phase_offset);
    state.rig_scale = rig_scale;
    state.torso_clearance_m = (0.228 * rig_scale * waist_mult) + apose_clearance_bonus;
    state.footwear = map_footwear_class(dna.footwear_arch());
    let _ = state.step_full_body(1.0 / 60.0, 0.0, 0.0, 0.0);
    state
}

/// Computes child-local headgear crown Y offset compensating for `root_ent`'s `applied_scale.y`
/// so world crown height matches `rig_72.height_mm * 0.001` without double-scaling stature.
#[inline]
pub fn headgear_local_crown_y(comp: &ResidentDnaComponent) -> f32 {
    (f32::from(comp.rig_72.height_mm) * 0.001 / comp.applied_scale.y.max(0.5)).clamp(1.25, 2.15)
}

/// Computes snug `Head`-bone-local transform for modular Song headgear so hats lock onto the
/// animated skull (tracking walk bob, turns, and bows squarely centered atop the crown).
#[inline]
pub fn headgear_bone_local_transform(headgear_id: u8) -> Transform {
    let kind = HeadgearKind::from_headgear_id(headgear_id);
    let offset = headgear_head_bone_offset(kind);
    debug_assert!(validate_headgear_crown_offset(offset).is_ok());
    offset.to_transform()
}

/// Evaluates `biomech_v11` over `steps` locomotion frames for a DNA somatotype and returns
/// `(min_sole_y_mm, max_capsule_pen_mm)` to prove floor clearance & arm anti-clip invariants hold.
#[cfg_attr(not(test), allow(dead_code))]
pub fn audit_dna_biomech_clearance(
    dna: &ResidentDNA,
    move_speed_mps: f32,
    steps: u32,
) -> (f32, f32) {
    let phase = ((dna.dna_hash & 0xFFFF) as f32 / 65_536.0) * std::f32::consts::TAU;
    let mut st = calibrate_biomech_for_dna(dna, phase);
    let mut min_sole = st.min_sole_y_mm;
    let mut max_pen = st.max_capsule_pen_mm;
    let cadence = (f32::from(dna.gait_cadence_bps) / 10_000.0).clamp(0.82, 1.18);
    for step in 0..steps.max(1) {
        let t = step as f32 * (1.0 / 30.0) * cadence;
        let _ = st.step_full_body(1.0 / 30.0, t, move_speed_mps, 0.22);
        min_sole = min_sole.min(st.min_sole_y_mm);
        max_pen = max_pen.max(st.max_capsule_pen_mm);
    }
    (min_sole, max_pen)
}

/// Modulates a cloned garment `StandardMaterial` with a citizen's modular Song pigment and
/// micro-PBR weave roughness/metallic while preserving baked seam/normal textures (Report 70 §2.4).
pub fn blend_garment_material(
    base: &StandardMaterial,
    wardrobe: &SongWardrobeDescriptor,
    is_trim_slot: bool,
) -> StandardMaterial {
    let mut mat = base.clone();
    let pigment = if is_trim_slot {
        wardrobe.trim_pigment
    } else {
        wardrobe.primary_pigment
    };
    let pr = f32::from(pigment.srgb[0]) / 255.0;
    let pg = f32::from(pigment.srgb[1]) / 255.0;
    let pb = f32::from(pigment.srgb[2]) / 255.0;

    let src = base.base_color.to_srgba();
    let blend = if is_trim_slot { 0.64 } else { 0.56 };
    let r = (src.red * (1.0 - blend) + pr * blend).clamp(0.04, 0.98);
    let g = (src.green * (1.0 - blend) + pg * blend).clamp(0.04, 0.98);
    let b = (src.blue * (1.0 - blend) + pb * blend).clamp(0.04, 0.98);
    mat.base_color = Color::srgba(r, g, b, src.alpha);

    let target_rough = f32::from(wardrobe.fabric_weave.roughness_bps()) / 10_000.0;
    let target_metal = f32::from(wardrobe.fabric_weave.metallic_bps()) / 10_000.0;
    mat.perceptual_roughness =
        (base.perceptual_roughness * 0.45 + target_rough * 0.55).clamp(0.08, 0.98);
    mat.metallic = (base.metallic * 0.50 + target_metal * 0.50).clamp(0.0, 0.92);
    mat
}

/// Applies pure-integer 24-channel FACS targets onto a Bevy `MorphWeights` slice, supporting
/// full 24-channel `CharGen-ECS v2.0` meshes and graceful 10-channel HM08 projection.
pub fn apply_facs_24_to_morph_weights(facs: &Facs24Targets, weights: &mut [f32]) {
    if weights.len() >= FACS_24_CHANNEL_COUNT {
        for (dst, &bps) in weights
            .iter_mut()
            .take(FACS_24_CHANNEL_COUNT)
            .zip(facs.weights_bps.iter())
        {
            *dst = (f32::from(bps) * 0.0001).clamp(0.0, 1.0);
        }
    } else if weights.len() >= 10 {
        let hm10 = facs.to_hm08_10_bps();
        for (dst, &bps) in weights.iter_mut().take(10).zip(hm10.iter()) {
            *dst = (f32::from(bps) * 0.0001).clamp(0.0, 1.0);
        }
    }
}

/// Maps a regional citizen's activity goal & legacy archetype onto an authentic `SongSocialClass`.
#[inline]
pub const fn infer_social_class_for_regional(
    goal: LiveActivityGoal,
    archetype: usize,
    citizen_idx: usize,
) -> SongSocialClass {
    match goal {
        LiveActivityGoal::MonasticSutra | LiveActivityGoal::VegetarianRefectory => {
            SongSocialClass::Monk
        }
        LiveActivityGoal::StreetPatrol => SongSocialClass::Constable,
        LiveActivityGoal::ForeignMerchantTrade | LiveActivityGoal::MarketShopping => {
            SongSocialClass::Merchant
        }
        LiveActivityGoal::DocksideStevedore => SongSocialClass::Peasant,
        LiveActivityGoal::TeaContestSocial => {
            if citizen_idx.is_multiple_of(2) {
                SongSocialClass::Scholar
            } else {
                SongSocialClass::Performer
            }
        }
        LiveActivityGoal::CookingWok
        | LiveActivityGoal::WhiskingTea
        | LiveActivityGoal::WorkingCraft => SongSocialClass::Artisan,
        _ => match archetype % 4 {
            0 => SongSocialClass::Performer,
            1 => SongSocialClass::Scholar,
            2 => SongSocialClass::Merchant,
            _ => SongSocialClass::Constable,
        },
    }
}

/// Maps a core `Faction` & boss flag onto `SongSocialClass`.
#[inline]
pub const fn infer_social_class_for_faction(faction: Faction, is_boss: bool) -> SongSocialClass {
    if is_boss {
        return SongSocialClass::Noble;
    }
    match faction {
        Faction::Scholar => SongSocialClass::Scholar,
        Faction::Merchant => SongSocialClass::Merchant,
        Faction::SixDoorsConstable | Faction::BlackwindBandit => SongSocialClass::Constable,
        Faction::Monk => SongSocialClass::Monk,
        _ => SongSocialClass::Artisan,
    }
}

/// Deterministically derives `ResidentDNA` for one of the 132 regional citizens across the 31 regions.
pub fn derive_dna_for_regional_citizen(
    seed: u64,
    citizen_idx: usize,
    region_id: u8,
    archetype: usize,
    goal: LiveActivityGoal,
) -> ResidentDNA {
    let cid = 10_000u32.saturating_add(citizen_idx as u32);
    let social_class = infer_social_class_for_regional(goal, archetype, citizen_idx);
    let h = mix_u64(seed ^ (u64::from(cid).wrapping_mul(0x9E37_79B9_7F4A_7C15)));
    let gender = match archetype % 4 {
        0 => GenderPresentation::Feminine,
        _ => match (h >> 4) % 10 {
            0..=3 => GenderPresentation::Feminine,
            4..=8 => GenderPresentation::Masculine,
            _ => GenderPresentation::Androgynous,
        },
    };
    let age_years = (18 + ((h >> 12) % 58)) as u8;
    ResidentDNA::from_seed_with_options(
        seed,
        cid,
        region_id,
        social_class,
        gender,
        age_years,
        jianghu_core::resident_dna::SynthesisOptions::historical_song_strict(),
    )
}

/// Deterministically derives `ResidentDNA` for any live `Hm08NpcRig` entity (Tier-0 Qinghe town,
/// bosses, chunk travelers, or festival visitors).
pub fn derive_dna_for_hm08_rig(
    seed: u64,
    entity_bits: u64,
    rig: &Hm08NpcRig,
    faction: Option<Faction>,
    is_boss: bool,
) -> ResidentDNA {
    let cid = if rig.sim_idx < usize::MAX {
        rig.sim_idx as u32
    } else {
        let mixed = mix_u64(
            entity_bits ^ u64::from(rig.seed_phase.to_bits()) ^ (u64::from(rig.archetype) << 40),
        );
        20_000u32.saturating_add((mixed as u32) & 0x00FF_FFFF)
    };
    let social_class = faction
        .map(|f| infer_social_class_for_faction(f, is_boss))
        .unwrap_or_else(|| match rig.archetype {
            0 => SongSocialClass::Performer,
            1 => SongSocialClass::Scholar,
            2 => SongSocialClass::Merchant,
            3 => SongSocialClass::Constable,
            _ => SongSocialClass::Noble,
        });
    let gender = if rig.archetype == 0 {
        GenderPresentation::Feminine
    } else if mix_u64(u64::from(cid) ^ seed).is_multiple_of(11) {
        GenderPresentation::Androgynous
    } else {
        GenderPresentation::Masculine
    };
    let h = mix_u64(seed ^ u64::from(cid).wrapping_mul(0x517C_C1B7_2722_0A95));
    let age_years = if is_boss {
        (36 + (h % 24)) as u8
    } else {
        (18 + (h % 56)) as u8
    };
    let region_id = ((h >> 24) % 31) as u8;
    ResidentDNA::from_seed_with_options(
        seed,
        cid,
        region_id,
        social_class,
        gender,
        age_years,
        jianghu_core::resident_dna::SynthesisOptions::historical_song_strict(),
    )
}

/// Per-system cached resources for `sync_chargen_v2_residents` (keeps system params <= 16).
#[derive(Default)]
pub struct CharGenSyncCache {
    pub headgear_meshes: Option<CharGenHeadgearMeshCache>,
    pub regional_132_unique: Option<u32>,
    pub rig_glb_verified: Option<bool>,
    pub rig_72j_scene: Option<Handle<WorldAsset>>,
}

/// Live Bevy `0.20.1` system running `CharGen-ECS v2.1` across all spawned regional citizens,
/// HM08 NPCs/travelers, and non-wildling Tier-0 NPCs — wiring `APoseCalibration45`, live spawning
/// `song_citizen_72j_base.glb` on regional citizens (with safe HM08 fallback), and applying `[F10]`
/// near-camera occlusion guards.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn sync_chargen_v2_residents(
    mut commands: Commands,
    sim_res: Res<SimRes>,
    assets: (
        ResMut<Assets<Mesh>>,
        ResMut<Assets<StandardMaterial>>,
        ResMut<Assets<Image>>,
    ),
    mut telemetry: ResMut<CharGenV2Telemetry>,
    mut sync_cache: Local<CharGenSyncCache>,
    runtime_env: (
        Option<Res<AssetServer>>,
        Option<Res<Song72JRigSceneHandle>>,
        Query<(&GlobalTransform, &Projection), With<Camera3d>>,
    ),
    mut regional_unbound_q: Query<
        (
            Entity,
            &Wave1RegionalCitizenVis,
            &mut Transform,
            Option<&mut SongBiomechV11State>,
            Has<LakeResident>,
        ),
        Without<ResidentDnaComponent>,
    >,
    mut hm08_unbound_q: Query<
        (
            Entity,
            &Hm08NpcRig,
            &mut Transform,
            Option<&mut SongBiomechV11State>,
        ),
        (
            Without<ResidentDnaComponent>,
            Without<Wave1RegionalCitizenVis>,
        ),
    >,
    mut npc_fallback_unbound_q: Query<
        (
            Entity,
            &NpcRoot,
            &NpcMotionSmoother,
            &mut Transform,
            Has<LiveSong72JRigSpawned>,
        ),
        (
            Without<ResidentDnaComponent>,
            Without<Wave1RegionalCitizenVis>,
            Without<Hm08NpcRig>,
        ),
    >,
    mut bound_q: Query<(
        Entity,
        &mut ResidentDnaComponent,
        Option<&mut CharGenMorphWeights>,
        Option<&Hm08NpcRig>,
        Option<&SongBiomechV11State>,
        Option<&Wave1RegionalCitizenVis>,
        Option<&Transform>,
        Option<&mut Visibility>,
        Has<NearCameraActorCulled>,
        Has<LiveSong72JRigSpawned>,
        Option<&Live72JBoneRig>,
    )>,
    hierarchy: (Query<&Children>, Query<&Name>, Query<&ChildOf>),
    tinted_q: Query<Has<CharGenWardrobeTinted>>,
    mut mat_q: Query<&mut MeshMaterial3d<StandardMaterial>>,
    mut morph_q: Query<(Entity, &mut MorphWeights)>,
    mut bone_tf_q: Query<
        &mut Transform,
        (
            With<Live72JBonePart>,
            Without<ResidentDnaComponent>,
            Without<Wave1RegionalCitizenVis>,
            Without<Hm08NpcRig>,
            Without<NpcRoot>,
            Without<Camera3d>,
        ),
    >,
) {
    let (mut meshes, mut materials, mut images) = assets;
    let (asset_server, override_72j_handle, cam_q) = runtime_env;
    let (children_q, name_q, parents) = hierarchy;
    let sim = &sim_res.0;
    let seed = sim.rng.root_seed();
    let t = sim.tick as f32 / 60.0;
    let rig_glb_verified = *sync_cache
        .rig_glb_verified
        .get_or_insert_with(verify_song_citizen_72j_rig_glb);

    let rig_72j_handle: Option<Handle<WorldAsset>> = if !rig_glb_verified {
        None
    } else if let Some(ov) = override_72j_handle.as_deref() {
        Some(ov.0.clone())
    } else if let Some(ref server) = asset_server {
        Some(
            sync_cache
                .rig_72j_scene
                .get_or_insert_with(|| {
                    server.load(GltfAssetLabel::Scene(0).from_asset(SONG_CITIZEN_72J_RIG_REL_PATH))
                })
                .clone(),
        )
    } else {
        None
    };

    let cam_perspective_pos: Option<Vec3> = cam_q.iter().next().and_then(|(gtf, proj)| {
        matches!(proj, Projection::Perspective(_)).then(|| gtf.translation())
    });

    let cache = sync_cache
        .headgear_meshes
        .get_or_insert_with(|| CharGenHeadgearMeshCache {
            douli_brim: meshes.add(crate::actors::wicker::brim()),
            weave: images.add(crate::actors::wicker::weave()),
            scholar_cap: meshes.add(Cylinder::new(0.082, 0.072)),
            jade_pin: meshes.add(Cuboid::new(0.145, 0.018, 0.018)),
            headband_ring: meshes.add(Cylinder::new(0.088, 0.026)),
        });

    let confectioner = sim.confectioner().map(|r| r.agent_idx);
    // 1. Bind all newly spawned regional citizens (`Wave1RegionalCitizenVis`, up to 132 across 31 regions)
    //    and live-swap non-principal regional citizens onto `song_citizen_72j_base.glb` (safe HM08 fallback!).
    for (ent, vis, mut tf, maybe_bio, is_lake_resident) in &mut regional_unbound_q {
        let (region_id, goal) = sim
            .life_sim
            .regional_citizens
            .get(vis.citizen_idx)
            .map_or((0u8, LiveActivityGoal::WorkingCraft), |rc| {
                (rc.region as u8, rc.goal)
            });
        let dna =
            derive_dna_for_regional_citizen(seed, vis.citizen_idx, region_id, vis.archetype, goal);
        let comp = ResidentDnaComponent::from_dna(dna, tf.scale);
        let morph_w = CharGenMorphWeights::from_dna_and_facs(&comp.dna, &comp.facs_24);
        tf.scale = comp.applied_scale;
        // Preserve sole-to-floor ground anchor (never sink below `vis.base_y`)
        if tf.translation.y < vis.base_y {
            tf.translation.y = vis.base_y;
        }
        let phase = ((vis.citizen_idx as f32) * 0.73) % std::f32::consts::TAU;
        match maybe_bio {
            Some(mut bio) => {
                let cal = calibrate_biomech_for_dna(&dna, phase);
                bio.rig_scale = cal.rig_scale;
                bio.torso_clearance_m = cal.torso_clearance_m;
                bio.footwear = cal.footwear;
                bio.min_sole_y_mm = cal.min_sole_y_mm;
            }
            None => {
                commands
                    .entity(ent)
                    .insert(calibrate_biomech_for_dna(&dna, phase));
            }
        }
        commands.entity(ent).insert((comp, morph_w));
        if !is_lake_resident && let Some(ref rig_h) = rig_72j_handle {
            // Despawn any pre-spawned legacy HM08 scene children before attaching the unified 72j scene.
            if let Ok(kids) = children_q.get(ent) {
                for kid in kids.iter() {
                    commands.entity(kid).try_despawn();
                }
            }
            commands
                .entity(ent)
                .insert((WorldAssetRoot(rig_h.clone()), LiveSong72JRigSpawned));
        }
    }

    // 2. Bind all live `Hm08NpcRig` entities (Qinghe Tier-0 citizens, bosses, travelers, festivals)
    for (ent, rig, mut tf, maybe_bio) in &mut hm08_unbound_q {
        let (faction, is_boss) = if rig.sim_idx < sim.agents.tier0_count {
            let fac = Faction::from_u8(sim.agents.faction[rig.sim_idx]);
            let boss = sim
                .agents
                .cold
                .get(&(rig.sim_idx as u32))
                .is_some_and(|c| c.is_boss);
            (Some(fac), boss)
        } else {
            (None, false)
        };
        let dna = derive_dna_for_hm08_rig(seed, ent.to_bits(), rig, faction, is_boss);
        let mut comp = ResidentDnaComponent::from_dna(dna, tf.scale);
        if confectioner == Some(rig.sim_idx) {
            comp.applied_scale = Vec3::ONE;
        }
        let morph_w = CharGenMorphWeights::from_dna_and_facs(&comp.dna, &comp.facs_24);
        tf.scale = comp.applied_scale;
        if tf.translation.y.is_finite() && tf.translation.y < 0.0 {
            tf.translation.y = 0.0;
        }
        match maybe_bio {
            Some(mut bio) => {
                let cal = calibrate_biomech_for_dna(&dna, rig.seed_phase);
                bio.rig_scale = cal.rig_scale;
                bio.torso_clearance_m = cal.torso_clearance_m;
                bio.footwear = cal.footwear;
                bio.min_sole_y_mm = cal.min_sole_y_mm;
            }
            None => {
                commands
                    .entity(ent)
                    .insert(calibrate_biomech_for_dna(&dna, rig.seed_phase));
            }
        }
        commands.entity(ent).insert((comp, morph_w));
    }

    // 3. Bind non-HM08 fallback & 72j-promoted human Tier-0 NPCs (monks / outer townsfolk, excluding wildlings)
    for (ent, npc, smoother, mut tf, is_live_72j) in &mut npc_fallback_unbound_q {
        if npc.is_wildling || (smoother.has_hm08_rig && !is_live_72j) {
            continue;
        }
        let fac = if npc.idx < sim.agents.tier0_count {
            Faction::from_u8(sim.agents.faction[npc.idx])
        } else {
            Faction::Civilian
        };
        let is_boss = sim
            .agents
            .cold
            .get(&(npc.idx as u32))
            .is_some_and(|c| c.is_boss);
        let social_class = infer_social_class_for_faction(fac, is_boss);
        let h = mix_u64(seed ^ (npc.idx as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15));
        let gender = GenderPresentation::from_u8((h & 0xFF) as u8);
        let age_years = (18 + ((h >> 8) % 58)) as u8;
        let dna = ResidentDNA::from_seed_with_options(
            seed,
            npc.idx as u32,
            0,
            social_class,
            gender,
            age_years,
            jianghu_core::resident_dna::SynthesisOptions::historical_song_strict(),
        );
        let comp = ResidentDnaComponent::from_dna(dna, Vec3::splat(npc.base_scale));
        let morph_w = CharGenMorphWeights::from_dna_and_facs(&comp.dna, &comp.facs_24);
        tf.scale = comp.applied_scale;
        commands.entity(ent).insert((comp, morph_w));
    }

    // 4. Apply modular Song garment dyes/weaves + calibrated headgear accent once glTF descendants
    //    exist, and sync live 8-ch `CharGenMorphWeights` & 24-ch FACS targets onto `MorphWeights`.
    let mut active_dnas: Vec<ResidentDNA> = Vec::new();
    let mut active_morph_entities = 0u32;
    let mut live_72j_spawned_count = 0u32;
    let mut active_apose45_calibrated = 0u32;
    let mut min_sole_clearance = f32::MAX;
    let bound_count = bound_q.iter().len() as u32;
    let refresh_telemetry = bound_count != telemetry.last_audited_count
        || sim.tick.saturating_sub(telemetry.last_audited_tick) >= 60;

    // The glTF hierarchy can finish after the root has already sampled
    // the current interval. Only revisit actors with a new target. Use
    // ancestry instead of rescanning every bound skeleton during a load.
    let mut arriving = std::collections::BTreeSet::new();
    for (entity, weights) in &mut morph_q {
        if !weights.is_added() {
            continue;
        }
        let count = weights.weights().len();
        if (count == CHARGEN_MORPH_TARGET_COUNT || count >= FACS_24_CHANNEL_COUNT)
            && let Some(root) = std::iter::once(entity)
                .chain(parents.iter_ancestors(entity))
                .find(|&e| bound_q.contains(e))
        {
            arriving.insert(root);
        }
    }

    for (
        root_ent,
        mut comp,
        mut maybe_morph,
        maybe_rig,
        maybe_bio,
        maybe_regional,
        maybe_tf,
        maybe_vis,
        is_near_culled,
        is_live_72j,
        maybe_72j_bones,
    ) in &mut bound_q
    {
        if is_live_72j {
            live_72j_spawned_count += 1;
        }
        if comp.a_pose_45.is_valid_45deg_calibration() {
            active_apose45_calibrated += 1;
        }
        // [F10] ArchViz perspective near-camera actor occlusion guard (`VIS-10`)
        if let (Some(tf), Some(mut vis)) = (maybe_tf, maybe_vis) {
            let hide = cam_perspective_pos.is_some_and(|cam_p| {
                should_hide_near_perspective_actor(cam_p, tf.translation, true, is_near_culled)
            });
            if hide && !is_near_culled {
                *vis = Visibility::Hidden;
                commands.entity(root_ent).insert(NearCameraActorCulled);
            } else if !hide && is_near_culled {
                *vis = Visibility::Inherited;
                commands.entity(root_ent).remove::<NearCameraActorCulled>();
            }
        }

        if let Some(bio) = maybe_bio {
            comp.sole_clearance_mm = bio.min_sole_y_mm;
        }
        if !comp.sole_clearance_mm.is_finite() {
            min_sole_clearance = f32::NEG_INFINITY;
        } else if min_sole_clearance.is_finite() {
            min_sole_clearance = min_sole_clearance.min(comp.sole_clearance_mm);
        }
        if refresh_telemetry {
            active_dnas.push(comp.dna);
        }

        // One-time modular garment pigment + micro-PBR weave tinting + GPU VisibilityRange + calibrated headgear accent
        if !comp.applied_visuals {
            let mut tinted_any = false;
            let mut has_builtin_hat = false;
            let mut slot_idx = 0usize;
            let mut head_bone: Option<Entity> = None;
            let seller = maybe_rig.is_some_and(|r| Some(r.sim_idx) == confectioner);
            let mut stack = vec![(root_ent, false, None)];
            while let Some((desc, parent_organic, parent_cloth)) = stack.pop() {
                let desc_name = name_q.get(desc).ok().map(Name::as_str);
                let cloth = if seller {
                    desc_name.and_then(Cloth::from_node).or(parent_cloth)
                } else {
                    None
                };
                if head_bone.is_none() && desc_name.is_some_and(|n| n == "Head" || n == "head") {
                    head_bone = Some(desc);
                }
                if !has_builtin_hat && desc_name.is_some_and(is_builtin_hm08_headgear_mesh_name) {
                    has_builtin_hat = true;
                }
                let is_organic =
                    parent_organic || desc_name.is_some_and(is_organic_non_garment_mesh_name);
                if let Ok(mut mesh_mat) = mat_q.get_mut(desc) {
                    // Attach smooth near-camera GPU VisibilityRange guard to every actor mesh sub-entity
                    commands
                        .entity(desc)
                        .insert(near_camera_actor_visibility_range());
                    if !is_organic
                        && !tinted_q.get(desc).unwrap_or(false)
                        && let Some(base_mat) = materials.get(&mesh_mat.0).cloned()
                    {
                        let is_trim = slot_idx % 2 == 1;
                        let styled = if let Some(surface) = cloth {
                            surface.dye(base_mat)
                        } else {
                            blend_garment_material(&base_mat, &comp.wardrobe, is_trim)
                        };
                        mesh_mat.0 = materials.add(styled);
                        commands.entity(desc).insert(CharGenWardrobeTinted);
                        tinted_any = true;
                        slot_idx += 1;
                    }
                }
                if let Ok(kids) = children_q.get(desc) {
                    stack.extend(kids.iter().map(|kid| (kid, is_organic, cloth)));
                }
            }
            if tinted_any {
                comp.applied_visuals = true;
                // Spawn calibrated modular Song headgear locked squarely onto the live `Head` bone
                // ONLY when the base HM08 rig does not already carry a sculpted woven Song hat
                // (prevents double-hat clipping through `RuanjiaoFutou` / `DongpoJin` / `FutouCrown`).
                let hg = comp.wardrobe.headgear_id;
                let hg_kind = HeadgearKind::from_headgear_id(hg);
                if hg_kind.has_accent_mesh() && !has_builtin_hat {
                    let trim_rgb = comp.wardrobe.trim_pigment.srgb;
                    let tint = Color::srgb_u8(trim_rgb[0], trim_rgb[1], trim_rgb[2]);
                    let reed = matches!(
                        hg_kind,
                        HeadgearKind::BambooDouli | HeadgearKind::ReedBoatmanHat
                    );
                    let hg_mat = materials.add(StandardMaterial {
                        base_color: if reed {
                            Color::WHITE.mix(&tint, 0.18)
                        } else {
                            tint
                        },
                        base_color_texture: reed.then(|| cache.weave.clone()),
                        perceptual_roughness: if reed { 0.85 } else { 0.72 },
                        ..default()
                    });
                    let mesh_h = match hg_kind {
                        HeadgearKind::BambooDouli | HeadgearKind::ReedBoatmanHat => {
                            cache.douli_brim.clone()
                        }
                        HeadgearKind::JadeHairpinCrown | HeadgearKind::LotusDaoistCoronet => {
                            cache.jade_pin.clone()
                        }
                        HeadgearKind::ArtisanKerchief | HeadgearKind::SilkRibbonChignon => {
                            cache.headband_ring.clone()
                        }
                        _ => cache.scholar_cap.clone(),
                    };
                    let (attach_ent, local_tf) = if let Some(hb) = head_bone {
                        (hb, headgear_bone_local_transform(hg))
                    } else {
                        let crown_y = headgear_local_crown_y(&comp);
                        let fallback_tf = match hg_kind {
                            HeadgearKind::BambooDouli | HeadgearKind::ReedBoatmanHat => {
                                Transform::from_xyz(0.0, crown_y + 0.04, 0.0)
                            }
                            HeadgearKind::JadeHairpinCrown | HeadgearKind::LotusDaoistCoronet => {
                                Transform::from_xyz(0.0, crown_y + 0.02, 0.0)
                            }
                            _ => Transform::from_xyz(0.0, crown_y, 0.0),
                        };
                        (root_ent, fallback_tf)
                    };
                    commands.entity(attach_ent).with_children(|parent| {
                        parent.spawn((
                            CharGenHeadgearAccent { headgear_id: hg },
                            CharGenWardrobeTinted,
                            near_camera_actor_visibility_range(),
                            Mesh3d(mesh_h),
                            MeshMaterial3d(hg_mat),
                            local_tf,
                            Visibility::Visible,
                        ));
                    });
                }
            }
        }

        // Bind & drive live `APoseCalibration45` + bipedal stride poses on `LiveSong72JRigSpawned` citizens
        if is_live_72j {
            let bones = if let Some(&cached) = maybe_72j_bones {
                Some(cached)
            } else {
                let mut found = Live72JBoneRig::default();
                for desc in children_q.iter_descendants(root_ent) {
                    let Ok(nm) = name_q.get(desc) else {
                        continue;
                    };
                    match nm.as_str() {
                        "Spine01" => found.spine = Some(desc),
                        "ClavicleL" => found.clav_l = Some(desc),
                        "ClavicleR" => found.clav_r = Some(desc),
                        "UpperArmL" => found.arm_l = Some(desc),
                        "UpperArmR" => found.arm_r = Some(desc),
                        "ForearmL" => found.fore_l = Some(desc),
                        "ForearmR" => found.fore_r = Some(desc),
                        "ThighL" => found.thigh_l = Some(desc),
                        "ThighR" => found.thigh_r = Some(desc),
                        "ShinL" => found.shin_l = Some(desc),
                        "ShinR" => found.shin_r = Some(desc),
                        "SleeveDrapeL" => found.sleeve_l = Some(desc),
                        "SleeveDrapeR" => found.sleeve_r = Some(desc),
                        "SashTail" => found.sash = Some(desc),
                        _ => {}
                    }
                }
                if found.arm_l.is_some() || found.arm_r.is_some() || found.spine.is_some() {
                    for b in [
                        found.spine,
                        found.clav_l,
                        found.clav_r,
                        found.arm_l,
                        found.arm_r,
                        found.fore_l,
                        found.fore_r,
                        found.thigh_l,
                        found.thigh_r,
                        found.shin_l,
                        found.shin_r,
                        found.sleeve_l,
                        found.sleeve_r,
                        found.sash,
                    ]
                    .into_iter()
                    .flatten()
                    {
                        commands.entity(b).insert(Live72JBonePart);
                    }
                    commands.entity(root_ent).insert(found);
                    Some(found)
                } else {
                    None
                }
            };
            if let Some(b) = bones {
                let moved = maybe_tf.is_some_and(|tf| {
                    let cur = Vec2::new(tf.translation.x, tf.translation.z);
                    let d = comp.last_xz.map_or(0.0, |prev| prev.distance(cur));
                    comp.last_xz = Some(cur);
                    d > 0.002 && d < 2.0
                });
                let walking = moved || maybe_regional.is_some_and(|v| v.last_walking);
                let phase =
                    ((comp.dna.dna_hash & 0xFFFF) as f32 / 65_536.0) * std::f32::consts::TAU;
                let pose = eval_apose45_72j_pose(&comp.a_pose_45, walking, phase, t);
                if let Some(e) = b.spine
                    && let Ok(mut btf) = bone_tf_q.get_mut(e)
                {
                    btf.rotation = Quat::from_rotation_x(pose.spine_breath_x);
                }
                if let Some(e) = b.clav_l
                    && let Ok(mut btf) = bone_tf_q.get_mut(e)
                {
                    btf.rotation = Quat::from_rotation_z(pose.clavicle_z);
                }
                if let Some(e) = b.clav_r
                    && let Ok(mut btf) = bone_tf_q.get_mut(e)
                {
                    btf.rotation = Quat::from_rotation_z(-pose.clavicle_z);
                }
                if let Some(e) = b.arm_l
                    && let Ok(mut btf) = bone_tf_q.get_mut(e)
                {
                    btf.rotation = Quat::from_rotation_z(-pose.arm_adduct_z)
                        * Quat::from_rotation_x(pose.arm_swing_x);
                }
                if let Some(e) = b.arm_r
                    && let Ok(mut btf) = bone_tf_q.get_mut(e)
                {
                    btf.rotation = Quat::from_rotation_z(pose.arm_adduct_z)
                        * Quat::from_rotation_x(-pose.arm_swing_x);
                }
                if let Some(e) = b.fore_l
                    && let Ok(mut btf) = bone_tf_q.get_mut(e)
                {
                    btf.rotation = Quat::from_rotation_x(pose.forearm_bend_x);
                }
                if let Some(e) = b.fore_r
                    && let Ok(mut btf) = bone_tf_q.get_mut(e)
                {
                    btf.rotation = Quat::from_rotation_x(pose.forearm_bend_x);
                }
                if let Some(e) = b.thigh_l
                    && let Ok(mut btf) = bone_tf_q.get_mut(e)
                {
                    btf.rotation = Quat::from_rotation_z(pose.hip_abduct_z)
                        * Quat::from_rotation_x(-pose.thigh_swing_x);
                }
                if let Some(e) = b.thigh_r
                    && let Ok(mut btf) = bone_tf_q.get_mut(e)
                {
                    btf.rotation = Quat::from_rotation_z(-pose.hip_abduct_z)
                        * Quat::from_rotation_x(pose.thigh_swing_x);
                }
                if let Some(e) = b.shin_l
                    && let Ok(mut btf) = bone_tf_q.get_mut(e)
                {
                    btf.rotation = Quat::from_rotation_x(pose.shin_bend_x);
                }
                if let Some(e) = b.shin_r
                    && let Ok(mut btf) = bone_tf_q.get_mut(e)
                {
                    btf.rotation = Quat::from_rotation_x(pose.shin_bend_x);
                }
                if let Some(e) = b.sleeve_l
                    && let Ok(mut btf) = bone_tf_q.get_mut(e)
                {
                    btf.rotation = Quat::from_rotation_x(pose.cloth_sway_x);
                }
                if let Some(e) = b.sleeve_r
                    && let Ok(mut btf) = bone_tf_q.get_mut(e)
                {
                    btf.rotation = Quat::from_rotation_x(-pose.cloth_sway_x);
                }
                if let Some(e) = b.sash
                    && let Ok(mut btf) = bone_tf_q.get_mut(e)
                {
                    btf.rotation = Quat::from_rotation_x(pose.cloth_sway_x * 0.7);
                }
            }
        }

        let id = comp.dna.citizen_id;
        let facs_updated = sample_window(&mut comp.last_window, sim.tick, id);
        if facs_updated {
            let phase = ((comp.dna.dna_hash & 0xFF) as f32) * 0.05;
            let blink_c = ((t + phase) * 0.27).fract();
            let blink_bps = if blink_c > 0.94 {
                ((((blink_c - 0.94) / 0.06) * std::f32::consts::PI).sin() * 10_000.0)
                    .clamp(0.0, 10_000.0) as u16
            } else {
                0
            };
            let speech_bps =
                if ((sim.tick / 180) + u64::from(comp.dna.citizen_id)).is_multiple_of(3) {
                    (((t * 6.0 + phase).sin().abs()) * 3_400.0).clamp(0.0, 10_000.0) as u16
                } else {
                    0
                };
            let mood = maybe_rig.map_or(FacsMood::Serene, |r| FacsMood::from_u8(r.mood));
            comp.facs_24 = comp.dna.evaluate_facs_24(mood, blink_bps, speech_bps);
        }

        // A new 8- or 24-channel face needs a first sample, even while
        // simulation time is stopped. HM08 has its own animator.
        let new_component = maybe_morph.is_none();
        let cmw = match maybe_morph.as_deref_mut() {
            Some(mw_comp) => {
                if facs_updated {
                    mw_comp.update_live_facs(&comp.facs_24);
                }
                active_morph_entities += 1;
                *mw_comp
            }
            None => {
                let fresh = CharGenMorphWeights::from_dna_and_facs(&comp.dna, &comp.facs_24);
                commands.entity(root_ent).insert(fresh);
                fresh
            }
        };

        if facs_updated || new_component || arriving.contains(&root_ent) {
            let mut stack = vec![root_ent];
            while let Some(desc) = stack.pop() {
                if let Ok((_, mut mw)) = morph_q.get_mut(desc) {
                    let slice = mw.weights_mut();
                    if slice.len() >= FACS_24_CHANNEL_COUNT {
                        apply_facs_24_to_morph_weights(&comp.facs_24, slice);
                    } else if slice.len() == CHARGEN_MORPH_TARGET_COUNT {
                        let _ = apply_chargen_morph_weights(&cmw, slice);
                    }
                }
                if let Ok(kids) = children_q.get(desc) {
                    stack.extend(kids.iter());
                }
            }
        }
    }

    // 5. Refresh live `CharGenV2Telemetry` resource (always surface live min sole clearance, 72j spawns & APose45!)
    telemetry.active_morph_entities = active_morph_entities;
    telemetry.live_72j_spawned_count = live_72j_spawned_count;
    telemetry.active_apose45_calibrated = active_apose45_calibrated;
    telemetry.morph_target_count = CHARGEN_MORPH_TARGET_COUNT as u32;
    telemetry.rig_glb_verified = rig_glb_verified;
    if refresh_telemetry {
        let reg132 = *sync_cache.regional_132_unique.get_or_insert_with(|| {
            let mut reg_dnas = Vec::with_capacity(
                sim.life_sim
                    .regional_citizens
                    .len()
                    .max(REGIONAL_COHORT_SIZE),
            );
            for (idx, rc) in sim.life_sim.regional_citizens.iter().enumerate() {
                reg_dnas.push(derive_dna_for_regional_citizen(
                    seed,
                    idx,
                    rc.region as u8,
                    idx % 4,
                    rc.goal,
                ));
            }
            CharGenCohortAudit::audit_roster(&reg_dnas).unique_dna_count
        });
        let sole = if active_dnas.is_empty() {
            0.0
        } else {
            min_sole_clearance
        };
        let first_population = telemetry.total_bound_entities == 0 && !active_dnas.is_empty();
        telemetry.update_from_slice(&active_dnas, sole, reg132, sim.tick);
        if first_population {
            println!("[chargen_v2] {}", telemetry.format_status_en_zh());
        }
    } else if bound_count > 0 {
        telemetry.min_sole_clearance_mm = if min_sole_clearance.is_finite() {
            min_sole_clearance
        } else {
            f32::NEG_INFINITY
        };
    }
}

/// Helper summarizing the 72-joint rig & 24-ch FACS capability constants for diagnostics.
pub const fn chargen_v2_spec_summary() -> (usize, usize, usize) {
    (
        jianghu_core::RESIDENT_DNA_BYTES,
        SONG_RIG_72_JOINT_COUNT,
        FACS_24_CHANNEL_COUNT,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use jianghu_core::{ContentRegistry, MIN_ENTROPY_MILLI_BITS, SONG_REGION_COUNT};
    use jianghu_sim::SimWorld;

    #[test]
    fn m98_chargen_v2_regional_132_unique_and_high_entropy() {
        let content = ContentRegistry::load_or_empty(std::path::Path::new(".."));
        let sim = SimWorld::new(42, 400, 64, &content);
        assert_eq!(
            sim.life_sim.regional_citizens.len(),
            REGIONAL_COHORT_SIZE,
            "SimWorld must contain exactly 132 regional citizens"
        );
        let dnas: Vec<ResidentDNA> = sim
            .life_sim
            .regional_citizens
            .iter()
            .enumerate()
            .map(|(idx, rc)| {
                derive_dna_for_regional_citizen(
                    sim.rng.root_seed(),
                    idx,
                    rc.region as u8,
                    idx % 4,
                    rc.goal,
                )
            })
            .collect();

        let audit = CharGenCohortAudit::audit_roster(&dnas);
        assert_eq!(audit.total_citizens, 132);
        assert_eq!(
            audit.unique_dna_count, 132,
            "All 132 live regional citizens must receive unique ResidentDNA hashes"
        );
        assert_eq!(audit.max_dna_clone_cluster, 1);
        assert!(
            audit.wardrobe_soma_entropy_milli_bits > MIN_ENTROPY_MILLI_BITS,
            "Regional 132 wardrobe+somatotype entropy ({} milli-bits) must exceed 4.500 bits",
            audit.wardrobe_soma_entropy_milli_bits
        );
        assert!(audit.passes_diversity_gate);
        assert_eq!(chargen_v2_spec_summary(), (64, 72, 24));
    }

    #[test]
    fn m98_chargen_v2_preserves_biomech_v11_sole_floor_clearance() {
        let roster = ResidentDNA::generate_regional_cohort_132(42);
        let mut worst_sole_mm = f32::MAX;
        let mut worst_pen_mm = 0.0f32;
        for dna in &roster {
            let (sole_idle, pen_idle) = audit_dna_biomech_clearance(dna, 0.0, 15);
            let (sole_walk, pen_walk) = audit_dna_biomech_clearance(dna, 1.35, 60);
            worst_sole_mm = worst_sole_mm.min(sole_idle).min(sole_walk);
            worst_pen_mm = worst_pen_mm.max(pen_idle).max(pen_walk);
            assert!(
                sole_idle >= 0.499 && sole_walk >= 0.499,
                "Citizen {} (height={} mm, fw={:?}) violated +0.50 mm sole clearance: idle={}, walk={}",
                dna.citizen_id,
                dna.height_mm,
                dna.footwear_arch(),
                sole_idle,
                sole_walk
            );
            assert!(
                pen_idle <= 0.001 && pen_walk <= 0.001,
                "Citizen {} clipped arm capsule: idle={}, walk={}",
                dna.citizen_id,
                pen_idle,
                pen_walk
            );
        }
        assert!(worst_sole_mm >= 0.499);
        assert!(worst_pen_mm <= 0.001);
    }

    #[test]
    fn m98_chargen_v2_transforms_and_materials_strictly_finite_no_nan() {
        let roster = ResidentDNA::generate_regional_cohort_132(1082);
        let base_probes = [
            Vec3::ONE,
            Vec3::splat(0.955),
            Vec3::splat(1.28),
            Vec3::new(f32::NAN, f32::INFINITY, f32::NEG_INFINITY),
            Vec3::new(0.0, -3.5, 99.0),
        ];
        let base_mat = StandardMaterial {
            base_color: Color::srgb(0.75, 0.72, 0.68),
            perceptual_roughness: 0.80,
            metallic: 0.05,
            ..default()
        };

        for dna in &roster {
            for &base_s in &base_probes {
                let comp = ResidentDnaComponent::from_dna(*dna, base_s);
                let s = comp.applied_scale;
                assert!(
                    s.x.is_finite() && s.y.is_finite() && s.z.is_finite(),
                    "Non-finite somatotype scale: {s:?}"
                );
                assert!(
                    s.x >= 0.82
                        && s.x <= 1.38
                        && s.y >= 0.82
                        && s.y <= 1.38
                        && s.z >= 0.82
                        && s.z <= 1.38,
                    "Scale out of safe bounds: {s:?}"
                );
                assert!(comp.sole_clearance_mm.is_finite() && comp.sole_clearance_mm >= 0.499);
            }

            let mat_primary = blend_garment_material(&base_mat, &dna.wardrobe_descriptor(), false);
            let mat_trim = blend_garment_material(&base_mat, &dna.wardrobe_descriptor(), true);
            for m in [&mat_primary, &mat_trim] {
                let c = m.base_color.to_srgba();
                assert!(c.red.is_finite() && c.green.is_finite() && c.blue.is_finite());
                assert!(
                    m.perceptual_roughness.is_finite()
                        && (0.05..=1.0).contains(&m.perceptual_roughness)
                );
                assert!(m.metallic.is_finite() && (0.0..=1.0).contains(&m.metallic));
            }
            assert_ne!(
                mat_primary.base_color.to_srgba().to_f32_array(),
                mat_trim.base_color.to_srgba().to_f32_array(),
                "Primary and trim Song garments must produce visually distinct material tints"
            );

            let facs = dna.evaluate_facs_24(FacsMood::Joyful, 5_000, 2_500);
            let mut buf24 = [f32::NAN; 24];
            apply_facs_24_to_morph_weights(&facs, &mut buf24);
            for v in buf24 {
                assert!(v.is_finite() && (0.0..=1.0).contains(&v));
            }
            let mut buf10 = [f32::NAN; 10];
            apply_facs_24_to_morph_weights(&facs, &mut buf10);
            for v in buf10 {
                assert!(v.is_finite() && (0.0..=1.0).contains(&v));
            }
        }
    }

    fn character_world() -> World {
        let mut world = World::new();
        let content = ContentRegistry::load_or_empty(std::path::Path::new(".."));
        let sim = SimWorld::new(42, 400, 64, &content);
        world.insert_resource(SimRes(sim));
        world.insert_resource(Assets::<Mesh>::default());
        world.insert_resource(Assets::<StandardMaterial>::default());
        world.insert_resource(Assets::<Image>::default());
        world.insert_resource(CharGenV2Telemetry::default());
        world
    }

    #[test]
    fn qinghe_new_face_under_a_bound_actor_receives_the_current_sample() {
        let mut world = character_world();
        let dna = derive_dna_for_regional_citizen(42, 1, 0, 0, LiveActivityGoal::WorkingCraft);
        let comp = ResidentDnaComponent::from_dna(dna, Vec3::ONE);
        let weights = CharGenMorphWeights::from_dna_and_facs(&dna, &comp.facs_24);
        let root = world.spawn((comp, weights)).id();
        let group = world.spawn(ChildOf(root)).id();
        let mut schedule = Schedule::default();
        schedule.add_systems(sync_chargen_v2_residents);
        schedule.run(&mut world);
        let live = world
            .entity(root)
            .get::<CharGenMorphWeights>()
            .unwrap()
            .weights;
        // Late scene children can be published while the clock is stopped.
        let surface = world
            .spawn((
                ChildOf(group),
                MorphWeights::new(vec![f32::NAN; 8], None).unwrap(),
            ))
            .id();
        let hm = world
            .spawn((
                ChildOf(group),
                MorphWeights::new(vec![0.25; 10], None).unwrap(),
            ))
            .id();
        schedule.run(&mut world);
        assert_eq!(
            world
                .entity(surface)
                .get::<MorphWeights>()
                .unwrap()
                .weights(),
            &live
        );
        assert_eq!(
            world.entity(hm).get::<MorphWeights>().unwrap().weights(),
            &[0.25; 10]
        );
    }

    #[test]
    fn m98_chargen_v2_ecs_system_binds_132_regional_citizens_and_updates_telemetry() {
        let mut world = character_world();

        // Spawn all 132 regional citizen visual entities covering all regional cohorts
        for idx in 0..REGIONAL_COHORT_SIZE {
            world.spawn((
                Wave1RegionalCitizenVis {
                    citizen_idx: idx,
                    archetype: idx % 4,
                    base_y: 1.50,
                    last_x: 0.0,
                    last_z: 0.0,
                    anim_bound: false,
                    last_walking: false,
                },
                Transform::from_xyz(idx as f32 * 1.5, 1.50, 0.0),
            ));
        }

        let mut schedule = Schedule::default();
        schedule.add_systems(sync_chargen_v2_residents);
        // Frame 1 attaches `ResidentDnaComponent` + `SongBiomechV11State`; Frame 2 aggregates telemetry!
        schedule.run(&mut world);
        schedule.run(&mut world);

        let tel = world.resource::<CharGenV2Telemetry>().clone();
        assert_eq!(tel.total_bound_entities, 132);
        assert_eq!(tel.unique_dna_count, 132);
        assert_eq!(tel.active_72j_rigs, 132);
        assert_eq!(tel.active_facs_channels, 132 * 24);
        assert_eq!(tel.max_clone_cluster, 1);
        assert_eq!(tel.regional_132_unique, 132);
        assert!(tel.wardrobe_variants >= 120);
        assert!(tel.entropy_milli_bits > MIN_ENTROPY_MILLI_BITS);
        assert!(tel.min_sole_clearance_mm >= 0.499);
        assert!(tel.format_status_en_zh().starts_with("CharGen-ECS v2.0"));

        // Verify every spawned entity has finite non-NaN transform & preserved ground clearance
        let mut q = world.query::<(&Wave1RegionalCitizenVis, &Transform, &ResidentDnaComponent)>();
        let mut count = 0usize;
        for (vis, tf, comp) in q.iter(&world) {
            assert!(tf.scale.x.is_finite() && tf.scale.y.is_finite() && tf.scale.z.is_finite());
            assert!(tf.translation.y >= vis.base_y);
            assert_eq!(comp.rig_72.joint_count, 72);
            assert!(comp.dna.region_id < SONG_REGION_COUNT);
            // Verify headgear crown local Y avoids double-scaling stature (`local_y * applied_scale.y == height_m`)
            let world_crown_m = headgear_local_crown_y(comp) * comp.applied_scale.y;
            let expected_m = f32::from(comp.rig_72.height_mm) * 0.001;
            assert!(
                (world_crown_m - expected_m).abs() <= 0.005,
                "Headgear crown double-scaled: world={world_crown_m:.4} m vs height={expected_m:.4} m"
            );
            count += 1;
        }
        assert_eq!(count, 132);
    }

    #[test]
    fn m98_chargen_v2_telemetry_anti_tautology_surfaces_negative_sole_penetration() {
        let mut world = character_world();

        let mut entities = Vec::new();
        for idx in 0..8usize {
            let e = world
                .spawn((
                    Wave1RegionalCitizenVis {
                        citizen_idx: idx,
                        archetype: idx % 4,
                        base_y: 1.50,
                        last_x: 0.0,
                        last_z: 0.0,
                        anim_bound: false,
                        last_walking: false,
                    },
                    Transform::from_xyz(idx as f32 * 1.5, 1.50, 0.0),
                ))
                .id();
            entities.push(e);
        }

        let mut schedule = Schedule::default();
        schedule.add_systems(sync_chargen_v2_residents);
        // Frame 1 binds DNA + biomech; Frame 2 reads honest healthy clearance (>= +0.50 mm).
        schedule.run(&mut world);
        schedule.run(&mut world);
        let healthy_clear = world.resource::<CharGenV2Telemetry>().min_sole_clearance_mm;
        assert!(
            healthy_clear >= 0.499,
            "Healthy calibrated cohort should pass >= +0.50 mm, got {healthy_clear}"
        );

        // Negative Control A: Inject a real -2.50 mm sole floor penetration onto one citizen and
        // verify CharGenV2Telemetry surfaces `-2.50 mm` verbatim (zero upward clamping/greenwashing!).
        world
            .entity_mut(entities[3])
            .get_mut::<SongBiomechV11State>()
            .expect("citizen must have SongBiomechV11State")
            .min_sole_y_mm = -2.50;
        schedule.run(&mut world);
        let fault_clear = world.resource::<CharGenV2Telemetry>().min_sole_clearance_mm;
        assert!(
            (fault_clear - (-2.50)).abs() < 1e-4,
            "Telemetry MUST surface real -2.50 mm sole penetration honestly without clamping, got {fault_clear}"
        );

        // Negative Control B: Non-finite solver output must surface failure (`NEG_INFINITY`), never +0.50 mm!
        world
            .entity_mut(entities[3])
            .get_mut::<SongBiomechV11State>()
            .expect("citizen must have SongBiomechV11State")
            .min_sole_y_mm = f32::NAN;
        schedule.run(&mut world);
        let nan_clear = world.resource::<CharGenV2Telemetry>().min_sole_clearance_mm;
        assert!(
            nan_clear == f32::NEG_INFINITY && nan_clear < MIN_PRESERVED_SOLE_CLEARANCE_MM,
            "Non-finite sole clearance must fail telemetry gate instead of greenwashing, got {nan_clear}"
        );
    }

    #[test]
    fn m103_chargen_morph_weights_deterministic_bounded_unique_132_and_ecs_sync() {
        let roster = ResidentDNA::generate_regional_cohort_132(42);
        assert_eq!(roster.len(), REGIONAL_COHORT_SIZE);

        let mut unique_keys = std::collections::HashSet::with_capacity(roster.len());
        for dna in &roster {
            let facs = dna.evaluate_facs_24(FacsMood::Serene, 0, 0);
            let a = CharGenMorphWeights::from_dna_and_facs(dna, &facs);
            let b = CharGenMorphWeights::from_dna_and_facs(dna, &facs);
            assert_eq!(a, b, "CharGenMorphWeights must be bit-exact deterministic");
            assert!(
                a.is_finite_and_bounded(),
                "Morph weights out of [0, 1] or non-finite for citizen {}: {:?}",
                dna.citizen_id,
                a.weights
            );
            let bit_key: [u32; CHARGEN_MORPH_TARGET_COUNT] = a.weights.map(f32::to_bits);
            unique_keys.insert(bit_key);
        }
        assert_eq!(
            unique_keys.len(),
            REGIONAL_COHORT_SIZE,
            "All 132 regional citizens must receive unique deterministic CharGenMorphWeights profiles"
        );

        // Physiological monotonicity & FACS channel responsiveness checks
        let youth = ResidentDNA::derive(
            42,
            7,
            5,
            SongSocialClass::Artisan,
            GenderPresentation::Masculine,
            16,
        );
        let elder = ResidentDNA::derive(
            42,
            7,
            5,
            SongSocialClass::Artisan,
            GenderPresentation::Masculine,
            76,
        );
        let m_youth = CharGenMorphWeights::from_dna_and_facs(
            &youth,
            &youth.evaluate_facs_24(FacsMood::Serene, 0, 0),
        );
        let m_elder = CharGenMorphWeights::from_dna_and_facs(
            &elder,
            &elder.evaluate_facs_24(FacsMood::Serene, 0, 0),
        );
        assert!(
            m_elder.weights[3] > m_youth.weights[3] + 0.35,
            "Elder age_stoop ({}) must clearly exceed youth ({})",
            m_elder.weights[3],
            m_youth.weights[3]
        );
        let m_joy = CharGenMorphWeights::from_dna_and_facs(
            &elder,
            &elder.evaluate_facs_24(FacsMood::Joyful, 8_000, 4_500),
        );
        let m_fierce = CharGenMorphWeights::from_dna_and_facs(
            &elder,
            &elder.evaluate_facs_24(FacsMood::Fierce, 0, 0),
        );
        assert!(m_joy.weights[4] > 0.50, "Joyful mood must drive facs_smile");
        assert!(
            m_fierce.weights[5] > 0.50,
            "Fierce mood must drive facs_brow_furrow"
        );
        assert!(
            m_joy.weights[6] >= 0.75,
            "Blink input must drive facs_blink"
        );
        assert!(
            m_joy.weights[7] >= 0.40,
            "Speech input must drive facs_jaw_open"
        );

        // Verify live ECS sync into Bevy `MorphWeights` + `CharGenV2Telemetry` + real GLB probe
        assert!(
            verify_song_citizen_72j_rig_glb(),
            "Generated song_citizen_72j_base.glb must pass on-disk glTF 2.0 72-joint/8-morph check"
        );
        assert!(
            !verify_song_citizen_72j_rig_glb_at(Path::new("nonexistent_m103_rig.glb")),
            "Missing GLB path must honestly fail verification"
        );

        let mut world = character_world();

        let mut morph_children = Vec::new();
        for idx in 0..8usize {
            let root = world
                .spawn((
                    Wave1RegionalCitizenVis {
                        citizen_idx: idx,
                        archetype: idx % 4,
                        base_y: 1.50,
                        last_x: 0.0,
                        last_z: 0.0,
                        anim_bound: false,
                        last_walking: false,
                    },
                    Transform::from_xyz(idx as f32 * 1.5, 1.50, 0.0),
                ))
                .id();
            let child_mw = MorphWeights::new(vec![f32::NAN; CHARGEN_MORPH_TARGET_COUNT], None)
                .expect("8-channel Bevy MorphWeights must construct");
            let child = world.spawn((child_mw, ChildOf(root))).id();
            morph_children.push((root, child));
        }

        let mut schedule = Schedule::default();
        schedule.add_systems(sync_chargen_v2_residents);
        schedule.run(&mut world);
        schedule.run(&mut world);

        let tel = world.resource::<CharGenV2Telemetry>().clone();
        assert_eq!(tel.active_morph_entities, 8);
        assert_eq!(tel.morph_target_count, CHARGEN_MORPH_TARGET_COUNT as u32);
        assert!(tel.rig_glb_verified);
        assert!(tel.format_status_en_zh().contains("morphs=8x8ch"));

        for (root, child) in morph_children {
            let expected = *world
                .entity(root)
                .get::<CharGenMorphWeights>()
                .expect("citizen must have CharGenMorphWeights");
            let live_mw = world
                .entity(child)
                .get::<MorphWeights>()
                .expect("descendant must have Bevy MorphWeights");
            assert_eq!(live_mw.weights().len(), CHARGEN_MORPH_TARGET_COUNT);
            for (got, exp) in live_mw.weights().iter().zip(expected.weights.iter()) {
                assert!(got.is_finite() && (0.0..=1.0).contains(got));
                assert!((*got - *exp).abs() < 1e-6);
            }
        }
    }

    #[test]
    fn m103_headgear_crown_calibration_all_variants_and_aft_slippage_negative_control() {
        assert_eq!(HeadgearKind::ALL.len(), 16);
        for (idx, &kind) in HeadgearKind::ALL.iter().enumerate() {
            assert_eq!(HeadgearKind::from_headgear_id(idx as u8), kind);
            let off = headgear_head_bone_offset(kind);
            assert!(
                validate_headgear_crown_offset(off).is_ok(),
                "HeadgearKind::{kind:?} failed crown alignment validation: {off:?}"
            );
            assert!(
                off.x.abs() <= MAX_HEADGEAR_LATERAL_OFFSET_M,
                "HeadgearKind::{kind:?} lateral skew: {}",
                off.x
            );
            assert!(
                off.z.abs() <= MAX_HEADGEAR_CROWN_Z_OFFSET_M && off.z >= 0.0,
                "HeadgearKind::{kind:?} not centered atop skull crown (z={})",
                off.z
            );
            assert!(
                (MIN_HEADGEAR_CROWN_Y_M..=MAX_HEADGEAR_CROWN_Y_M).contains(&off.y),
                "HeadgearKind::{kind:?} crown height out of seated bounds (y={})",
                off.y
            );
            assert!(
                off.pitch_rad.abs() <= MAX_HEADGEAR_PITCH_RAD,
                "HeadgearKind::{kind:?} pitch out of bounds ({})",
                off.pitch_rad
            );

            let tf = headgear_bone_local_transform(idx as u8);
            assert_eq!(tf, off.to_transform());
            assert!(tf.translation.is_finite());
            assert!(tf.rotation.is_normalized());
        }

        // Anti-tautology negative controls: reject aft-slipped (`|z_off| > 0.05 m`), floating, & NaN!
        let aft_pos_slip = HeadgearCrownOffset {
            x: 0.0,
            y: 0.160,
            z: 0.065, // > 0.05 m off-center
            pitch_rad: 0.04,
        };
        assert!(
            validate_headgear_crown_offset(aft_pos_slip).is_err(),
            "Validator MUST reject excessive z_off > 0.05 m"
        );

        let aft_neg_slip = HeadgearCrownOffset {
            x: 0.0,
            y: 0.160,
            z: -0.060, // Slipped aft onto back of skull (m97_05.png defect!)
            pitch_rad: 0.04,
        };
        assert!(
            validate_headgear_crown_offset(aft_neg_slip).is_err(),
            "Validator MUST reject aft-slipped negative z_off"
        );

        let floating_hat = HeadgearCrownOffset {
            x: 0.0,
            y: 0.240,
            z: 0.010,
            pitch_rad: 0.03,
        };
        assert!(
            validate_headgear_crown_offset(floating_hat).is_err(),
            "Validator MUST reject floating crown offset"
        );

        let nan_hat = HeadgearCrownOffset {
            x: 0.0,
            y: f32::NAN,
            z: 0.010,
            pitch_rad: 0.03,
        };
        assert!(
            validate_headgear_crown_offset(nan_hat).is_err(),
            "Validator MUST reject non-finite crown offset"
        );

        // Built-in HM08 hat guard & organic hair/skin guard (prevents double-hat clipping & dyed hair)
        for builtin_hat in [
            "song_merchant_zhang_27j_RuanjiaoFutou",
            "song_scholar_su_27j_DongpoJin",
            "song_constable_zhan_27j_FutouCrown",
            "song_constable_zhan_27j_FutouWings",
            "song_warlord_hu_27j_DoumouDome",
            "song_warlord_hu_27j_FengchiWings",
        ] {
            assert!(
                is_builtin_hm08_headgear_mesh_name(builtin_hat),
                "Built-in HM08 sculpted hat `{builtin_hat}` must suppress duplicate procedural cap"
            );
        }
        for hatless_node in [
            "song_hero_xingzhe_27j_Topknot",
            "song_heroine_linwan_27j_MaidenBun",
            "song_heroine_linwan_27j_SongHairCap",
        ] {
            assert!(
                !is_builtin_hm08_headgear_mesh_name(hatless_node),
                "Hatless HM08 rig node `{hatless_node}` must still allow modular headgear"
            );
            assert!(
                is_organic_non_garment_mesh_name(hatless_node),
                "Organic hair node `{hatless_node}` must not receive silk garment dye"
            );
        }
        assert!(is_organic_non_garment_mesh_name(
            "song_merchant_zhang_27j_BodyMesh"
        ));
        assert!(is_organic_non_garment_mesh_name(
            "song_merchant_zhang_27j_SongFacialHair"
        ));
        assert!(!is_organic_non_garment_mesh_name(
            "song_merchant_zhang_27j_OuterGarment"
        ));
    }

    #[test]
    fn m111_live_chargen_uses_strict_v21_historical_coherence_and_apose_45() {
        let content = ContentRegistry::load_or_empty(std::path::Path::new(".."));
        let sim = SimWorld::new(42, 400, 64, &content);
        let seed = sim.rng.root_seed();
        for (idx, rc) in sim.life_sim.regional_citizens.iter().enumerate() {
            let dna = derive_dna_for_regional_citizen(seed, idx, rc.region as u8, idx % 4, rc.goal);
            assert!(
                dna.first_coherence_issue().is_none(),
                "Regional citizen {idx} breached strict Song attire coherence: {:?}",
                dna.first_coherence_issue()
            );
            assert!(!dna.has_frontier_nomad_attire());
            assert_ne!(
                dna.rig_profile_flags & jianghu_core::resident_dna::RIG_FLAG_APOSE_45_CALIBRATED,
                0,
                "Regional citizen {idx} missing 45-deg A-pose calibration flag"
            );
        }
        for archetype in 0..5u8 {
            let rig = Hm08NpcRig {
                sim_idx: usize::from(archetype) + 3,
                archetype,
                mood: 0,
                active_clip: 0,
                clip_time: 0.0,
                seed_phase: 0.25,
            };
            let dna = derive_dna_for_hm08_rig(seed, 99, &rig, None, false);
            assert!(
                dna.first_coherence_issue().is_none(),
                "HM08 rig archetype {archetype} breached strict Song attire coherence"
            );
            assert_ne!(
                dna.rig_profile_flags & jianghu_core::resident_dna::RIG_FLAG_APOSE_45_CALIBRATED,
                0
            );
        }
    }

    #[test]
    fn vis08_live_72j_rig_spawns_on_regional_citizens_and_drives_apose45_bones() {
        let mut world = character_world();
        let dummy_72j_handle: Handle<WorldAsset> = Handle::default();
        world.insert_resource(Song72JRigSceneHandle(dummy_72j_handle.clone()));

        // Spawn 4 normal regional citizens (must live-swap onto song_citizen_72j_base.glb)
        // + 1 West Lake named LakeResident (must preserve bespoke HM08 rig!).
        let mut reg_ents = Vec::new();
        for idx in 0..4usize {
            let root = world
                .spawn((
                    Wave1RegionalCitizenVis {
                        citizen_idx: idx,
                        archetype: idx % 4,
                        base_y: 1.20,
                        last_x: 0.0,
                        last_z: 0.0,
                        anim_bound: false,
                        last_walking: idx % 2 == 1,
                    },
                    Transform::from_xyz(idx as f32 * 2.0, 1.20, 0.0),
                    Visibility::Visible,
                ))
                .id();
            reg_ents.push(root);
        }
        let lake_ent = world
            .spawn((
                Wave1RegionalCitizenVis {
                    citizen_idx: 27,
                    archetype: 2,
                    base_y: 1.50,
                    last_x: 0.0,
                    last_z: 0.0,
                    anim_bound: false,
                    last_walking: false,
                },
                LakeResident::new(LakeResident::BOATMAN, None),
                Transform::from_xyz(10.0, 1.50, 0.0),
                Visibility::Visible,
            ))
            .id();

        let mut schedule = Schedule::default();
        schedule.add_systems(sync_chargen_v2_residents);
        // Frame 1 binds DNA, APoseCalibration45, and swaps non-lake citizens onto 72j WorldAssetRoot
        schedule.run(&mut world);
        // Attach synthetic 72j bone children (simulating glTF scene instantiation) to reg_ents[0]
        let arm_l = world
            .spawn((
                Name::new("UpperArmL"),
                Transform::IDENTITY,
                ChildOf(reg_ents[0]),
            ))
            .id();
        let fore_l = world
            .spawn((
                Name::new("ForearmL"),
                Transform::IDENTITY,
                ChildOf(reg_ents[0]),
            ))
            .id();
        let thigh_l = world
            .spawn((
                Name::new("ThighL"),
                Transform::IDENTITY,
                ChildOf(reg_ents[0]),
            ))
            .id();
        // Frame 2 binds Live72JBoneRig + tags Live72JBonePart; Frame 3 drives APoseCalibration45 rotations!
        schedule.run(&mut world);
        schedule.run(&mut world);

        for &e in &reg_ents {
            assert!(
                world.entity(e).contains::<LiveSong72JRigSpawned>(),
                "Non-lake regional citizen must live-spawn song_citizen_72j_base.glb"
            );
            assert!(world.entity(e).contains::<WorldAssetRoot>());
            let dna_c = world.entity(e).get::<ResidentDnaComponent>().unwrap();
            assert!(dna_c.a_pose_45.is_valid_45deg_calibration());
        }
        assert!(
            !world.entity(lake_ent).contains::<LiveSong72JRigSpawned>(),
            "West Lake principal LakeResident must stay on bespoke HM08 rig"
        );

        let arm_rot = world.entity(arm_l).get::<Transform>().unwrap().rotation;
        let fore_rot = world.entity(fore_l).get::<Transform>().unwrap().rotation;
        let thigh_rot = world.entity(thigh_l).get::<Transform>().unwrap().rotation;
        assert_ne!(
            arm_rot,
            Quat::IDENTITY,
            "APoseCalibration45 must rotate UpperArmL"
        );
        assert_ne!(
            fore_rot,
            Quat::IDENTITY,
            "APoseCalibration45 must flex ForearmL"
        );
        assert_ne!(
            thigh_rot,
            Quat::IDENTITY,
            "APoseCalibration45 must abduct ThighL"
        );

        let tel = world.resource::<CharGenV2Telemetry>().clone();
        assert_eq!(tel.live_72j_spawned_count, 4);
        assert_eq!(tel.active_apose45_calibrated, 5);
        assert!(tel.format_status_en_zh().contains("live_glb=4"));
    }

    #[test]
    fn vis10_near_camera_perspective_guard_hides_lens_occluders_and_preserves_iso_and_portraits() {
        let cam_pos = Vec3::new(0.0, 1.55, 0.0);
        // Back-of-head NPC 0.35 m in front of [F10] lens MUST be culled!
        let occluder = Vec3::new(0.0, 0.0, -0.35);
        assert!(actor_head_capsule_distance(cam_pos, occluder) < 0.40);
        assert!(should_hide_near_perspective_actor(
            cam_pos, occluder, true, false
        ));
        // Never cull in IsometricOrtho gameplay mode
        assert!(!should_hide_near_perspective_actor(
            cam_pos, occluder, false, false
        ));
        // Close-up portrait / counter NPC at 1.25 m stays 100% visible!
        let portrait = Vec3::new(0.0, 0.0, -1.25);
        assert!(!should_hide_near_perspective_actor(
            cam_pos, portrait, true, false
        ));
        // Hysteresis prevents flicker at boundary (0.93 m stays hidden if already culled, visible if not)
        let boundary = Vec3::new(0.0, 0.0, -0.93);
        assert!(!should_hide_near_perspective_actor(
            cam_pos, boundary, true, false
        ));
        assert!(should_hide_near_perspective_actor(
            cam_pos, boundary, true, true
        ));

        // End-to-end ECS check: regional citizen at 0.35 m in front of perspective camera gets hidden
        let mut world = character_world();
        let cam = world
            .spawn((
                Camera3d::default(),
                Projection::Perspective(PerspectiveProjection::default()),
                GlobalTransform::from_translation(cam_pos),
            ))
            .id();
        let npc = world
            .spawn((
                Wave1RegionalCitizenVis {
                    citizen_idx: 0,
                    archetype: 0,
                    base_y: 0.0,
                    last_x: 0.0,
                    last_z: -0.35,
                    anim_bound: false,
                    last_walking: false,
                },
                Transform::from_translation(occluder),
                Visibility::Visible,
            ))
            .id();
        let mut schedule = Schedule::default();
        schedule.add_systems(sync_chargen_v2_residents);
        schedule.run(&mut world);
        schedule.run(&mut world);
        assert_eq!(
            *world.entity(npc).get::<Visibility>().unwrap(),
            Visibility::Hidden,
            "NPC at 0.35 m from [F10] lens must be hidden"
        );
        // Move camera away to 2.0 m -> actor must smoothly reappear!
        *world.entity_mut(cam).get_mut::<GlobalTransform>().unwrap() =
            GlobalTransform::from_translation(Vec3::new(0.0, 1.55, 2.0));
        schedule.run(&mut world);
        assert_ne!(
            *world.entity(npc).get::<Visibility>().unwrap(),
            Visibility::Hidden,
            "NPC must reappear once camera clears restore distance"
        );
    }
}
