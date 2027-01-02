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
    actors::{Hm08NpcRig, NpcMotionSmoother, NpcRoot, presence::resident_profile},
    biomech_v11::{SongBiomechV11State, SongFootwearClass},
    wave1_render::{LakeResident, Wave1RegionalCitizenVis},
};
use bevy::{camera::visibility::VisibilityRange, mesh::morph::MeshMorphWeights, prelude::*};
use jianghu_core::{
    AR7_REF_HEIGHT_MM, AgeCohort, CharGenCohortAudit, FACS_24_CHANNEL_COUNT, Facs24Targets,
    FacsMood, Faction, GenderPresentation, REGIONAL_COHORT_SIZE, ResidentDNA,
    SONG_RIG_72_JOINT_COUNT, SongFootwearArch, SongRig72Descriptor, SongSocialClass,
    SongWardrobeDescriptor, StateHash, resident_dna::APoseCalibration45, rng::mix_u64,
};
use jianghu_sim::{LiveActivityGoal, RoadRole};

pub(crate) mod likeness;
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
#[allow(dead_code)] // Retained for legacy unit test guard; skinned actors use CPU occlusion instead of Bayer dithering.
pub const NEAR_CAMERA_ACTOR_FADE_START_M: f32 = 0.68;
/// Near-camera `VisibilityRange` fade end (meters) — full opacity beyond `0.96 m` (preserves portraits).
#[allow(dead_code)]
pub const NEAR_CAMERA_ACTOR_FADE_END_M: f32 = 0.96;
/// Perspective-mode head-capsule distance below which an actor is culled so it never blocks `>52%` of lens.
pub const NEAR_CAMERA_ACTOR_HIDE_DIST_M: f32 = 0.90;
/// Hysteresis restore distance (meters) preventing visibility chatter when walking past the `[F10]` lens.
pub const NEAR_CAMERA_ACTOR_RESTORE_DIST_M: f32 = 0.98;

/// Wave-12 (`M120`): Far-only GPU `VisibilityRange` culling band (`110..145 m`) applied to all
/// skinned `HM08`/`72J` actor meshes (`start_margin: 0.0..0.0` guarantees ZERO near-camera Bayer
/// stippling while cutting distant skinned vertex/shadow load in `Horizon Odyssey`!).
pub const ACTOR_FAR_VIS_START_M: f32 = 110.0;
pub const ACTOR_FAR_VIS_END_M: f32 = 145.0;
/// Wave-12 (`M120`): Distance (meters) beyond which actor meshes receive `NotShadowCaster` (with
/// `±3 m` hysteresis: hide `> 58 m`, restore `< 52 m`).
pub const ACTOR_SHADOW_CUTOFF_M: f32 = 55.0;
const ACTOR_SHADOW_HIDE_DIST_M: f32 = ACTOR_SHADOW_CUTOFF_M + 3.0;
const ACTOR_SHADOW_RESTORE_DIST_M: f32 = ACTOR_SHADOW_CUTOFF_M - 3.0;
/// Wave-12 (`M120`): Active CPU animation / `ZeroClip` / `NpcRoot` visibility cutoff (`140 m`).
pub const ACTOR_ACTIVE_CUTOFF_M: f32 = 140.0;

/// Wave-12 (`M120`): Far-only GPU `VisibilityRange` (`start_margin == 0.0..0.0`, zero near-lens
/// Bayer dithering) that hard-culls distant skinned `HM08`/`72J` meshes beyond `110..145 m`.
#[inline]
#[must_use]
pub const fn actor_far_visibility_range() -> VisibilityRange {
    VisibilityRange {
        start_margin: 0.0..0.0,
        end_margin: ACTOR_FAR_VIS_START_M..ACTOR_FAR_VIS_END_M,
        use_aabb: true,
    }
}

/// Wave-12 (`M120`): Gates `SleepRestRecline` strictly to residents actually resting on an indoor
/// `PropKind::InnBed` (Qinghe) or indoor rest room (outer macro cities). Commuters heading home
/// at midnight (`子时`) who pause/yield outdoors stay standing in `Commuting` (`NeutralIdle`)
/// instead of flopping flat on their backs on outdoor streets or training yards (`living_17.png`).
#[inline]
#[must_use]
pub const fn resolve_effective_72j_activity_goal(
    raw_goal: LiveActivityGoal,
    can_recline_on_bed: bool,
) -> LiveActivityGoal {
    if matches!(
        raw_goal,
        LiveActivityGoal::SleepingIndoors | LiveActivityGoal::InnLodging
    ) && !can_recline_on_bed
    {
        LiveActivityGoal::Commuting
    } else {
        raw_goal
    }
}

/// Wave-25 Pass-2 (`P2-3`): Prevents outdoor street citizens from dropping `-0.26..-0.34 m`
/// into seated/kneeling/squatting postures (`SeatedDiningEat`, `LatrinePrivacyUse`,
/// `ChessStudyPlay`, `LaundryScrubWell`) on open cobblestones when they are neither indoors nor
/// adjacent to a real table, well, cistern, or latrine fixture (`loco 25.25–29.75s` knee-sink fix!).
#[inline]
#[must_use]
pub const fn resolve_outdoor_safe_72j_activity_goal(
    raw_goal: LiveActivityGoal,
    can_recline_on_bed: bool,
    indoors_or_at_fixture: bool,
) -> LiveActivityGoal {
    let g = resolve_effective_72j_activity_goal(raw_goal, can_recline_on_bed);
    if indoors_or_at_fixture {
        return g;
    }
    match Song72JGestureClass::from_activity_goal(g) {
        Song72JGestureClass::SeatedDiningEat
        | Song72JGestureClass::ChessStudyPlay
        | Song72JGestureClass::LaundryScrubWell => LiveActivityGoal::GreetingNeighbor,
        Song72JGestureClass::LatrinePrivacyUse => LiveActivityGoal::Commuting,
        _ => g,
    }
}

/// Wave-12 (`M120`): Resolves an actor's authoritative world-space position so child `Hm08NpcRig`
/// entities (whose local `Transform` is `(0, 0, 0)` relative to `NpcRoot` or
/// `MountainTrialBossRoot`) never measure distance from the world origin `(0, 0, 0)`!
#[inline]
#[must_use]
pub fn resolve_actor_world_pos(
    sim: &jianghu_sim::SimWorld,
    maybe_rig: Option<&Hm08NpcRig>,
    maybe_npc_root: Option<&NpcRoot>,
    maybe_tf: Option<&Transform>,
    maybe_gtf: Option<&GlobalTransform>,
) -> Option<Vec3> {
    if let Some(agent_idx) = maybe_rig
        .map(|r| r.sim_idx)
        .filter(|&i| i < sim.agents.tier0_count)
        .or_else(|| {
            maybe_npc_root
                .map(|n| n.idx)
                .filter(|&i| i < sim.agents.tier0_count)
        })
    {
        return Some(Vec3::new(
            sim.agents.rel_x_mm[agent_idx] as f32 * 0.001,
            sim.agents.agent_elevation_mm(agent_idx) as f32 * 0.001,
            sim.agents.rel_z_mm[agent_idx] as f32 * 0.001,
        ));
    }
    if let Some(gtf) = maybe_gtf {
        let g = gtf.translation();
        if g.is_finite() && (maybe_tf.is_none() || g.length_squared() > 1e-6) {
            return Some(g);
        }
    }
    maybe_tf.map(|tf| tf.translation)
}

/// Shared GPU `VisibilityRange` applied to spawned actor meshes so close-up back-of-head geometry
/// fades out smoothly near the `[F10]` perspective lens while remaining 100% visible in isometric play.
#[allow(dead_code)]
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

/// Marker placed on socketed actor hand/shoulder role props (e.g. peddler carrying pole, baskets,
/// pilgrim staff, saber, scholar fan) so `CharGen-ECS` never despawns or dyes them during 72J swap.
#[derive(Component, Clone, Copy, Debug)]
pub struct PreservedActorPropChild;

/// Marker placed on cached 72-joint bone entities so procedural `APoseCalibration45` + gait updates
/// stay strictly disjoint from root `Transform` queries.
#[derive(Component, Clone, Copy, Debug)]
pub struct Live72JBonePart;

/// Canonical 30 articulated 3-phalanx finger bone names in `song_citizen_72j_base.glb`
/// (`Thumb/Index/Middle/Ring/Pinky 01..03` × L/R, indices `0..15` Left, `15..30` Right).
pub const SONG_72J_FINGER_BONE_NAMES: [&str; 30] = [
    "Thumb01L",
    "Thumb02L",
    "Thumb03L",
    "Index01L",
    "Index02L",
    "Index03L",
    "Middle01L",
    "Middle02L",
    "Middle03L",
    "Ring01L",
    "Ring02L",
    "Ring03L",
    "Pinky01L",
    "Pinky02L",
    "Pinky03L",
    "Thumb01R",
    "Thumb02R",
    "Thumb03R",
    "Index01R",
    "Index02R",
    "Index03R",
    "Middle01R",
    "Middle02R",
    "Middle03R",
    "Ring01R",
    "Ring02R",
    "Ring03R",
    "Pinky01R",
    "Pinky02R",
    "Pinky03R",
];

/// Cached 72-joint skeleton bone handles on a `LiveSong72JRigSpawned` entity (`N1` full-body rig).
#[derive(Component, Clone, Copy, Debug)]
pub struct Live72JBoneRig {
    /// Live body shape, including any constraints from rigid garments.
    pub shape: Option<Entity>,
    pub pelvis: Option<Entity>,
    pub pelvis_bind_pos: Vec3,
    pub spine: Option<Entity>,
    pub spine02: Option<Entity>,
    pub spine03: Option<Entity>,
    pub neck01: Option<Entity>,
    pub head: Option<Entity>,
    pub clav_l: Option<Entity>,
    pub clav_r: Option<Entity>,
    pub arm_l: Option<Entity>,
    pub arm_r: Option<Entity>,
    pub fore_l: Option<Entity>,
    pub fore_r: Option<Entity>,
    pub wrist_twist_l: Option<Entity>,
    pub wrist_twist_r: Option<Entity>,
    pub hand_l: Option<Entity>,
    pub hand_r: Option<Entity>,
    /// Wave-17 (`W17-3`): All 30 articulated 3-phalanx finger bones matching `SONG_72J_FINGER_BONE_NAMES`.
    pub fingers: [Option<Entity>; 30],
    pub thigh_l: Option<Entity>,
    pub thigh_r: Option<Entity>,
    pub shin_l: Option<Entity>,
    pub shin_r: Option<Entity>,
    pub ankle_l: Option<Entity>,
    pub ankle_r: Option<Entity>,
    pub foot_ball_l: Option<Entity>,
    pub foot_ball_r: Option<Entity>,
    pub sleeve_l: Option<Entity>,
    pub sleeve_r: Option<Entity>,
    pub robe_hem_front: Option<Entity>,
    pub robe_hem_back: Option<Entity>,
    pub sash: Option<Entity>,
    /// 6th Northern Song garment/hair bone (`TopknotHair` from `SONG_RIG_72_SCHEMA`, Wave `U3`).
    pub topknot_hair: Option<Entity>,
}

impl Default for Live72JBoneRig {
    fn default() -> Self {
        Self {
            shape: None,
            pelvis: None,
            pelvis_bind_pos: Vec3::new(0.0, 0.90, 0.0),
            spine: None,
            spine02: None,
            spine03: None,
            neck01: None,
            head: None,
            clav_l: None,
            clav_r: None,
            arm_l: None,
            arm_r: None,
            fore_l: None,
            fore_r: None,
            wrist_twist_l: None,
            wrist_twist_r: None,
            hand_l: None,
            hand_r: None,
            fingers: [None; 30],
            thigh_l: None,
            thigh_r: None,
            shin_l: None,
            shin_r: None,
            ankle_l: None,
            ankle_r: None,
            foot_ball_l: None,
            foot_ball_r: None,
            sleeve_l: None,
            sleeve_r: None,
            robe_hem_front: None,
            robe_hem_back: None,
            sash: None,
            topknot_hair: None,
        }
    }
}

impl Live72JBoneRig {
    #[inline]
    pub fn has_any_bound(&self) -> bool {
        self.pelvis.is_some()
            || self.spine.is_some()
            || self.arm_l.is_some()
            || self.arm_r.is_some()
            || self.thigh_l.is_some()
            || self.shin_l.is_some()
    }

    /// Number of bound articulated 72J finger bones (`0..=30`).
    #[inline]
    #[must_use]
    pub fn bound_finger_count(&self) -> usize {
        self.fingers.iter().filter(|e| e.is_some()).count()
    }

    /// Returns all 6 Song garment & coiffure bones from `SONG_RIG_72_SCHEMA`
    /// (`SleeveDrapeL`, `SleeveDrapeR`, `RobeHemFront`, `RobeHemBack`, `SashTail`, `TopknotHair`).
    #[inline]
    #[must_use]
    pub fn garment_bone_entities(&self) -> [Option<Entity>; 6] {
        [
            self.sleeve_l,
            self.sleeve_r,
            self.robe_hem_front,
            self.robe_hem_back,
            self.sash,
            self.topknot_hair,
        ]
    }

    pub fn all_bone_entities(&self) -> [Option<Entity>; 28] {
        [
            self.pelvis,
            self.spine,
            self.spine02,
            self.spine03,
            self.neck01,
            self.head,
            self.clav_l,
            self.clav_r,
            self.arm_l,
            self.arm_r,
            self.fore_l,
            self.fore_r,
            self.wrist_twist_l,
            self.wrist_twist_r,
            self.hand_l,
            self.hand_r,
            self.thigh_l,
            self.thigh_r,
            self.shin_l,
            self.shin_r,
            self.ankle_l,
            self.ankle_r,
            self.foot_ball_l,
            self.foot_ball_r,
            self.sleeve_l,
            self.sleeve_r,
            self.robe_hem_front,
            self.robe_hem_back,
        ]
    }
}

/// Optional test/runtime override handle for `song_citizen_72j_base.glb#Scene0` when `AssetServer` is absent.
#[derive(Resource, Clone)]
pub struct Song72JRigSceneHandle(pub Handle<WorldAsset>);

/// Seventeen distinct stationary/working Northern Song `LiveActivityGoal` gesture loops (`MOT-06` + Wave-7 `W4` + Wave-9 `VAR-3`)
/// plus calm neutral idle (`Commuting`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Song72JGestureClass {
    NeutralIdle,
    /// `叉手寒暄 · 揖礼论茶` — Song *chashou* respectful bow & alternating conversational gestures.
    PairedBowConverse,
    /// `作坊精工 · 掌勺市买` — Workbench/wok crafting & stall-tending hand loop.
    ArtisanStallCraft,
    /// `市舶扛包 · 提盒运粮` — Braced two-hand cargo/food-box posture.
    StevedoreLoadCarry,
    /// `七汤点茶 · 捧盏品茗` — Left-hand tea-bowl cradle + rapid bamboo-whisk & sip cycle.
    TeaWhiskSip,
    /// `合十禅修 · 药庐祈福` — Symmetrical *heshi* prayer clasp & serene bowed head.
    MonasticPrayerClasp,
    /// `更鼓巡街 · 驻足瞭望` — Alert watchman hilt-rest & sweeping horizon head-scan.
    GuardPatrolScan,
    /// `安寝卧榻 · 客栈歇息` — Genuine supine/reclined rest posture on beds (fixes upright standing sleep!).
    SleepRestRecline,
    /// `围桌用膳 · 举箸尝鲜` — Seated dining posture with left bowl cradle & rhythmic chopsticks-to-mouth cycle.
    SeatedDiningEat,
    /// `井台盥洗 · 混堂沐浴` — Forward basin/tub lean with energetic two-hand wash & face-splash motion.
    WashBatheFreshen,
    /// `净房如厕 · 屏后静便` — Modest deep-squat toiletry posture behind privacy screen holding robe hems.
    LatrinePrivacyUse,
    /// `勾栏喝彩 · 拍案叫好` — Upright animated Song theater clapping & stage-watching applause loop.
    TheaterCheerWatch,
    /// `肩挑扁担 · 推车运货` — Asymmetric high-shoulder carrying-pole / yoke & haul brace (persists walking).
    CartPushHaul,
    /// `手谈对弈 · 落子沉思` — Seated Go/Xiangqi contemplation & forward stone-placement reach (`VAR-3`).
    ChessStudyPlay,
    /// `挥毫泼墨 · 悬腕书画` — Standing *xuanwan* calligraphy desk posture with sweeping ink brush (`VAR-3`).
    CalligraphyBrush,
    /// `抚琴拨琵 · 丝竹清音` — Asymmetric high-left fret & waist-right plucking *pipa/guqin* stance (`VAR-3`).
    InstrumentStrum,
    /// `井畔浣衣 · 捣杵漂洗` — Low kneeling laundry-slab scrub & rhythmic wooden beater swing (`VAR-3`).
    LaundryScrubWell,
    /// `挑担摇鼓 · 沿街叫卖` — Shoulder peddler rack brace + raised left-hand *bolanggu* rattle shake (`VAR-3`).
    PeddlerRattleCall,
}

impl Song72JGestureClass {
    fn occupies_both_hands(self) -> bool {
        matches!(
            self,
            Self::PeddlerRattleCall | Self::StevedoreLoadCarry | Self::CartPushHaul
        )
    }

    #[cfg_attr(not(test), allow(dead_code))]
    pub const ACTIVE_SIX: [Self; 6] = [
        Self::PairedBowConverse,
        Self::ArtisanStallCraft,
        Self::StevedoreLoadCarry,
        Self::TeaWhiskSip,
        Self::MonasticPrayerClasp,
        Self::GuardPatrolScan,
    ];

    #[cfg_attr(not(test), allow(dead_code))]
    pub const ACTIVE_TWELVE: [Self; 12] = [
        Self::PairedBowConverse,
        Self::ArtisanStallCraft,
        Self::StevedoreLoadCarry,
        Self::TeaWhiskSip,
        Self::MonasticPrayerClasp,
        Self::GuardPatrolScan,
        Self::SleepRestRecline,
        Self::SeatedDiningEat,
        Self::WashBatheFreshen,
        Self::LatrinePrivacyUse,
        Self::TheaterCheerWatch,
        Self::CartPushHaul,
    ];

    #[cfg_attr(not(test), allow(dead_code))]
    pub const ACTIVE_SEVENTEEN: [Self; 17] = [
        Self::PairedBowConverse,
        Self::ArtisanStallCraft,
        Self::StevedoreLoadCarry,
        Self::TeaWhiskSip,
        Self::MonasticPrayerClasp,
        Self::GuardPatrolScan,
        Self::SleepRestRecline,
        Self::SeatedDiningEat,
        Self::WashBatheFreshen,
        Self::LatrinePrivacyUse,
        Self::TheaterCheerWatch,
        Self::CartPushHaul,
        Self::ChessStudyPlay,
        Self::CalligraphyBrush,
        Self::InstrumentStrum,
        Self::LaundryScrubWell,
        Self::PeddlerRattleCall,
    ];

    #[inline]
    #[must_use]
    pub const fn from_activity_goal(goal: LiveActivityGoal) -> Self {
        match goal {
            LiveActivityGoal::GreetingNeighbor
            | LiveActivityGoal::TeaContestSocial
            | LiveActivityGoal::BrowsingNightMarket => Self::PairedBowConverse,
            LiveActivityGoal::WorkingCraft
            | LiveActivityGoal::CookingWok
            | LiveActivityGoal::MarketShopping
            | LiveActivityGoal::ForeignMerchantTrade
            | LiveActivityGoal::ApparelPurchase => Self::ArtisanStallCraft,
            LiveActivityGoal::DocksideStevedore
            | LiveActivityGoal::DeliveringTakeout
            | LiveActivityGoal::GranaryRelief => Self::StevedoreLoadCarry,
            LiveActivityGoal::WhiskingTea | LiveActivityGoal::SummerCoolDrink => Self::TeaWhiskSip,
            LiveActivityGoal::MonasticSutra
            | LiveActivityGoal::ClinicTreatment
            | LiveActivityGoal::KinSickCare
            | LiveActivityGoal::TempleWorship
            | LiveActivityGoal::WinterHearthWarm => Self::MonasticPrayerClasp,
            LiveActivityGoal::StreetPatrol | LiveActivityGoal::RainSheltering => {
                Self::GuardPatrolScan
            }
            LiveActivityGoal::SleepingIndoors | LiveActivityGoal::InnLodging => {
                Self::SleepRestRecline
            }
            LiveActivityGoal::DawnBreakfast
            | LiveActivityGoal::MiddayDining
            | LiveActivityGoal::NightMarketDining
            | LiveActivityGoal::HouseholdSupper
            | LiveActivityGoal::VegetarianRefectory => Self::SeatedDiningEat,
            LiveActivityGoal::BathingWashing => Self::WashBatheFreshen,
            LiveActivityGoal::ToiletryRelief => Self::LatrinePrivacyUse,
            LiveActivityGoal::WatchingTheater | LiveActivityGoal::PerformingStage => {
                Self::TheaterCheerWatch
            }
            LiveActivityGoal::FetchingWater
            | LiveActivityGoal::NightsoilSanitation
            | LiveActivityGoal::HaulingLogistics => Self::CartPushHaul,
            LiveActivityGoal::PlayingGoChess => Self::ChessStudyPlay,
            LiveActivityGoal::CalligraphyPainting => Self::CalligraphyBrush,
            LiveActivityGoal::PlayingMusic => Self::InstrumentStrum,
            LiveActivityGoal::LaundryAtWell => Self::LaundryScrubWell,
            LiveActivityGoal::PeddlingWares => Self::PeddlerRattleCall,
            LiveActivityGoal::Commuting => Self::NeutralIdle,
        }
    }
}

/// Maps an open-road `RoadRole` onto its canonical `LiveActivityGoal` for 72J gesture playback.
#[inline]
#[must_use]
pub const fn activity_goal_for_road_role(role: RoadRole) -> LiveActivityGoal {
    match role {
        RoadRole::Farmer | RoadRole::SilkWeaver => LiveActivityGoal::WorkingCraft,
        RoadRole::VillageElder | RoadRole::TouristScholar => LiveActivityGoal::GreetingNeighbor,
        RoadRole::TeaShedHost => LiveActivityGoal::WhiskingTea,
        RoadRole::Pilgrim => LiveActivityGoal::MonasticSutra,
        RoadRole::Peddler => LiveActivityGoal::PeddlingWares,
        RoadRole::CaravanEscort | RoadRole::Courier | RoadRole::Highwayman => {
            LiveActivityGoal::StreetPatrol
        }
    }
}

/// Per-actor displacement-integrated gait & head-gaze state eliminating wall-clock moonwalking
/// and 1-frame stop snaps on `LiveSong72JRigSpawned` citizens & open-road travelers (`N1`, `MOT-01`).
#[derive(Component, Clone, Copy, Debug)]
pub struct Live72JGaitState {
    pub gait_phase_rad: f32,
    pub stride_envelope: f32,
    pub last_xz: Option<Vec2>,
    pub last_sim_tick: u64,
    pub smoothed_speed_mps: f32,
    pub look_yaw_rad: f32,
    pub look_pitch_rad: f32,
    pub current_look_yaw_rad: f32,
    pub current_look_pitch_rad: f32,
    pub carry_load: f32,
}

impl Default for Live72JGaitState {
    fn default() -> Self {
        Self {
            gait_phase_rad: 0.0,
            stride_envelope: 0.0,
            last_xz: None,
            last_sim_tick: 0,
            smoothed_speed_mps: 0.0,
            look_yaw_rad: 0.0,
            look_pitch_rad: 0.0,
            current_look_yaw_rad: 0.0,
            current_look_pitch_rad: 0.0,
            carry_load: 0.0,
        }
    }
}

impl Live72JGaitState {
    #[inline]
    #[must_use]
    pub fn with_seed_and_load(seed_hash: u64, carry_load: f32) -> Self {
        let phase = ((seed_hash & 0xFFFF) as f32 / 65_536.0) * std::f32::consts::TAU;
        Self {
            gait_phase_rad: phase,
            carry_load: carry_load.clamp(0.0, 1.0),
            ..Self::default()
        }
    }

    /// Computes effective two-step stride wavelength (meters) from `ResidentDNA` stature, age, & load.
    #[inline]
    #[must_use]
    pub fn effective_stride_length_m(dna: &ResidentDNA, carry_load: f32) -> f32 {
        let stature_m = (f32::from(dna.height_mm) * 0.001).clamp(1.35, 2.05);
        let age_scale = if dna.age_years >= 60 {
            0.86
        } else if dna.age_years <= 22 {
            1.04
        } else {
            1.0
        };
        let load_scale = 1.0 - 0.18 * carry_load.clamp(0.0, 1.0);
        (0.76 * stature_m * age_scale * load_scale).max(0.45)
    }

    /// Integrates `gait_phase_rad` strictly from actual horizontal displacement `Δs_m` and updates
    /// the smooth C¹ `stride_envelope` (`0.0` advance when stopped/blocked — zero moonwalking!).
    pub fn step_displacement(&mut self, cur_xz: Vec2, sim_tick: u64, dna: &ResidentDNA) {
        if !cur_xz.is_finite() {
            return;
        }
        let Some(prev_xz) = self.last_xz else {
            self.last_xz = Some(cur_xz);
            self.last_sim_tick = sim_tick;
            return;
        };
        let delta_s_m = prev_xz.distance(cur_xz);
        let tick_delta = sim_tick.saturating_sub(self.last_sim_tick);
        // Ignore duplicate render frames on a paused/held simulation tick unless transform actually moved.
        if tick_delta == 0 && delta_s_m <= 1e-5 {
            let gaze_alpha = 0.22;
            self.current_look_yaw_rad +=
                (self.look_yaw_rad.clamp(-0.82, 0.82) - self.current_look_yaw_rad) * gaze_alpha;
            self.current_look_pitch_rad +=
                (self.look_pitch_rad.clamp(-0.35, 0.35) - self.current_look_pitch_rad) * gaze_alpha;
            return;
        }
        let dt_s = if tick_delta > 0 {
            (tick_delta.min(12) as f32) / 60.0
        } else {
            1.0 / 60.0
        };
        self.last_xz = Some(cur_xz);
        self.last_sim_tick = sim_tick;

        // Exclude discontinuous teleports (> 3.5 m in one sample).
        if delta_s_m > 3.5 {
            self.smoothed_speed_mps = 0.0;
        } else if delta_s_m > 1.5e-4 {
            let stride_len_m = Self::effective_stride_length_m(dna, self.carry_load);
            let d_phase = (delta_s_m / stride_len_m) * std::f32::consts::TAU;
            self.gait_phase_rad = (self.gait_phase_rad + d_phase).rem_euclid(std::f32::consts::TAU);
            let inst_speed = delta_s_m / dt_s;
            let vel_alpha = 1.0 - (-12.0 * dt_s).exp();
            self.smoothed_speed_mps += (inst_speed - self.smoothed_speed_mps) * vel_alpha;
            let target_env = (self.smoothed_speed_mps / 1.25).clamp(0.28, 1.0);
            let env_alpha = 1.0 - (-11.0 * dt_s).exp();
            self.stride_envelope += (target_env - self.stride_envelope) * env_alpha;
        } else {
            // Stationary or blocked against an obstacle: ZERO phase advance, smooth C¹ decay to rest!
            let decay = (-9.5 * dt_s).exp();
            self.smoothed_speed_mps *= decay;
            self.stride_envelope *= decay;
            if self.stride_envelope < 0.004 {
                self.stride_envelope = 0.0;
                self.smoothed_speed_mps = 0.0;
            }
        }

        let gaze_alpha = 1.0 - (-10.0 * dt_s).exp();
        self.current_look_yaw_rad +=
            (self.look_yaw_rad.clamp(-0.82, 0.82) - self.current_look_yaw_rad) * gaze_alpha;
        self.current_look_pitch_rad +=
            (self.look_pitch_rad.clamp(-0.35, 0.35) - self.current_look_pitch_rad) * gaze_alpha;
    }
}

/// Full-body 72-joint biomechanical pose covering pelvis double-bounce/sway, counter-twisted spine,
/// head/neck gaze, `π`-opposed left/right thighs/knees/ankles/forefeet, robe hems, and 6 Song
/// `LiveActivityGoal` working/social gesture loops (`N1`, `MOT-01`, `MOT-06`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Live72JFullPose {
    pub pelvis_offset: Vec3,
    pub pelvis_rot: Quat,
    pub spine01_rot: Quat,
    pub spine02_rot: Quat,
    pub spine03_rot: Quat,
    pub neck01_rot: Quat,
    pub head_rot: Quat,
    pub clavicle_l_z: f32,
    pub clavicle_r_z: f32,
    /// Wave-24 (`W24-4`): Full 3-axis clavicle quaternion (`eval_72j_expressive_clavicle_quat`).
    pub clavicle_l_rot: Quat,
    pub clavicle_r_rot: Quat,
    pub arm_l_rot: Quat,
    pub arm_r_rot: Quat,
    pub fore_l_rot: Quat,
    pub fore_r_rot: Quat,
    pub hand_l_rot: Quat,
    pub hand_r_rot: Quat,
    pub hip_abduct_z: f32,
    pub thigh_l_pitch_x: f32,
    pub thigh_r_pitch_x: f32,
    pub shin_l_bend_x: f32,
    pub shin_r_bend_x: f32,
    pub ankle_l_pitch_x: f32,
    pub ankle_r_pitch_x: f32,
    pub foot_ball_l_pitch_x: f32,
    pub foot_ball_r_pitch_x: f32,
    pub sleeve_l_x: f32,
    pub sleeve_r_x: f32,
    pub robe_hem_front_x: f32,
    pub robe_hem_back_x: f32,
    pub sash_x: f32,
    pub topknot_hair_x: f32,
}

#[inline]
fn swing_knee_flexion_rad(phi: f32, env: f32, rest_bend: f32) -> f32 {
    // At phi = 0 (mid-swing forward, d(-sin(phi))/dphi < 0), cos(0) = +1 -> peak ~0.62 rad clearance;
    // at phi = PI (mid-stance support), cos(PI) = -1 -> minimal ~0.04 rad stance cushion.
    let swing = (phi.cos() * 0.5 + 0.5).powi(2);
    rest_bend + (0.58 * swing) * env
}

#[inline]
fn gait_ankle_pitch_rad(phi: f32, env: f32) -> f32 {
    // Heel-strike (phi = PI/2, leg forward): dorsiflexion < 0 (toes up);
    // Push-off (phi = 3*PI/2, leg back): plantarflexion > 0 (heel lifts).
    (-0.22 * phi.sin() + 0.05 * (2.0 * phi).cos()) * env
}

#[inline]
fn gait_foot_ball_pitch_rad(phi: f32, env: f32) -> f32 {
    // Forefoot dorsiflexes (-X) during rear push-off (sin(phi) < 0) so toes roll against ground.
    (-phi.sin()).max(0.0) * -0.22 * env
}

/// Evaluates the complete 72-joint biomechanical & `LiveActivityGoal` gesture pose.
#[must_use]
pub fn eval_full_72j_biomech_pose(
    a_pose: &APoseCalibration45,
    dna: &ResidentDNA,
    gait: &Live72JGaitState,
    goal: LiveActivityGoal,
    t: f32,
) -> Live72JFullPose {
    let (delta_mrad, deltoid_bps) = a_pose.compute_shoulder_corrective_mrad(1_326);
    let deltoid_k = (f32::from(deltoid_bps) * 0.0001).clamp(0.0, 1.0);
    let clav_base_z = (f32::from(a_pose.clavicle_lift_mrad) * 0.001) * (0.28 + 0.16 * deltoid_k);
    // Wave-25 (`W25-3` + Pass-2 `P2-7`): Full anatomical shoulder adduction (`0.90`) dropping
    // 45° bind A-pose arms naturally down to relaxed Song sleeves (kills 36–45° standing A-pose!).
    let arm_adduct_z = (f32::from(delta_mrad).max(0.0) * 0.001) * 0.90;
    let fore_rest_x = -(f32::from(a_pose.elbow_bend_mrad) * 0.001);
    // W15-3: Zero outward bow-legged hip abduction (`0.0 rad`) — straight anatomical vertical legs!
    let hip_abduct_z = 0.0_f32;

    let env = gait.stride_envelope.clamp(0.0, 1.0);
    let load = gait.carry_load.clamp(0.0, 1.0);
    let is_elder = dna.age_years >= 60;
    let age_stoop_x = if is_elder { 0.065 } else { 0.0 };
    let bounce_age = if is_elder {
        0.78
    } else if dna.age_years <= 22 {
        1.06
    } else {
        1.0
    };
    let phase_seed = ((dna.dna_hash & 0xFFFF) as f32 / 65_536.0) * std::f32::consts::TAU;

    // 1. Opposite-phase (+PI) lower-body bipedal gait kinematics (`MOT-01`)
    let phi_l = gait.gait_phase_rad;
    let phi_r = phi_l + std::f32::consts::PI;
    let thigh_amp = 0.38 * (1.0 - 0.14 * load);
    // Negative X pitches downward limb forward (+Z); positive X swings limb aft (-Z).
    let thigh_l_pitch_x = -phi_l.sin() * thigh_amp * env;
    let thigh_r_pitch_x = -phi_r.sin() * thigh_amp * env;

    let rest_knee = 0.04 + 0.06 * load;
    let shin_l_bend_x = swing_knee_flexion_rad(phi_l, env, rest_knee);
    let shin_r_bend_x = swing_knee_flexion_rad(phi_r, env, rest_knee);
    let ankle_l_pitch_x = gait_ankle_pitch_rad(phi_l, env);
    let ankle_r_pitch_x = gait_ankle_pitch_rad(phi_r, env);
    let foot_ball_l_pitch_x = gait_foot_ball_pitch_rad(phi_l, env);
    let foot_ball_r_pitch_x = gait_foot_ball_pitch_rad(phi_r, env);

    // 2. Pelvis 2*omega vertical double-bounce, expressive contrapposto idle sway (`W24-4`),
    //    lateral stance weight-shift, frontal hip drop, and Spine02 opposite counter-twist!
    let double_bounce_y = (0.5 + 0.5 * (2.0 * phi_l).cos()) * 0.024 * bounce_age * env;
    let lateral_shift_x = -phi_l.cos() * 0.022 * env;
    let idle_sway_wave = (t * 0.85 + phase_seed).sin();
    let idle_sway_x = idle_sway_wave * 0.015 * (1.0 - env);

    let pelvis_roll_z = phi_l.cos() * 0.044 * env + idle_sway_wave * 0.036 * (1.0 - env);
    let pelvis_yaw_y = phi_l.sin() * 0.088 * env;

    let breath_wave = (t * 1.45 + phase_seed).sin();
    let breath_x = breath_wave * 0.042;
    let load_lean_x = 0.095 * load;
    let walk_lean_x = 0.055 * env;
    let spine_counter_yaw_y = -phi_l.sin() * 0.135 * env;

    // 3. Twelve distinct `LiveActivityGoal` stationary/working/resting gesture loops (`MOT-06` + `W24-4` 2x-2.5x ROM)
    let gesture = Song72JGestureClass::from_activity_goal(goal);
    let stat_w = 1.0 - env;
    let wt = t + phase_seed;

    let mut gest_pelvis_y_offset = 0.0f32;
    let mut gest_pelvis_pitch_x = 0.0f32;
    let mut gest_pelvis_roll_z = 0.0f32;
    let mut gest_thigh_l_x = 0.0f32;
    let mut gest_thigh_r_x = 0.0f32;
    let mut gest_shin_l_x = 0.0f32;
    let mut gest_shin_r_x = 0.0f32;
    let mut gest_spine_x = 0.0f32;
    let mut gest_spine_y = 0.0f32;
    let mut gest_head_yaw = 0.0f32;
    let gest_head_pitch;
    let gest_arm_l;
    let gest_arm_r;
    let gest_fore_l_x;
    let gest_fore_r_x;
    let mut gest_hand_l = Quat::IDENTITY;
    let mut gest_hand_r = Quat::IDENTITY;
    let carry_while_walking = load > 0.35 || gesture.occupies_both_hands();

    match gesture {
        Song72JGestureClass::NeutralIdle => {
            // Wave-24 (`W24-4`): Organic contrapposto idle vitality (breathing torso rise,
            // relaxed asymmetric arm sway, subtle head glance & weight shift — zero statue freeze!).
            let drift = (wt * 0.95).sin() * 0.11;
            let glance = (wt * 0.52).sin() * 0.16;
            gest_spine_y = (wt * 0.65).cos() * 0.045;
            gest_head_yaw = glance;
            gest_head_pitch = breath_wave * 0.045;
            gest_arm_l = Quat::from_rotation_z(-arm_adduct_z) * Quat::from_rotation_x(drift);
            gest_arm_r = Quat::from_rotation_z(arm_adduct_z) * Quat::from_rotation_x(-drift);
            gest_fore_l_x = fore_rest_x - 0.08 * drift.abs();
            gest_fore_r_x = fore_rest_x - 0.08 * drift.abs();
            gest_hand_l = Quat::from_rotation_x(0.10 * drift);
            gest_hand_r = Quat::from_rotation_x(-0.10 * drift);
        }
        Song72JGestureClass::PairedBowConverse => {
            // Song *chashou* (`叉手礼`) expressive courteous bow + lively conversational cadence (`2x` ROM)
            let bow_wave = ((wt * 1.15).sin() * 0.5 + 0.5).powi(2);
            let talk_wave = (wt * 2.7).sin();
            gest_pelvis_y_offset = -0.028 * bow_wave;
            gest_spine_x = 0.34 * bow_wave + 0.12;
            gest_spine_y = 0.11 * talk_wave;
            gest_head_pitch = 0.18 * bow_wave + 0.07 * talk_wave;
            gest_head_yaw = 0.24 + (wt * 1.3).cos() * 0.18;
            gest_arm_l = Quat::from_euler(
                EulerRot::YXZ,
                0.36,
                -0.58 - 0.12 * bow_wave,
                -arm_adduct_z * 0.82,
            );
            gest_arm_r = Quat::from_euler(
                EulerRot::YXZ,
                -0.38,
                -0.60 + 0.22 * talk_wave,
                arm_adduct_z * 0.82,
            );
            gest_fore_l_x = -1.16;
            gest_fore_r_x = -1.04 + 0.28 * talk_wave;
            gest_hand_l = Quat::from_rotation_x(-0.16 * bow_wave);
            gest_hand_r = Quat::from_rotation_z(0.32 * talk_wave);
        }
        Song72JGestureClass::ArtisanStallCraft => {
            // Workbench / wok crafting: braced left hand, dynamic rhythmic right-hand tool work (`2.2x` ROM)
            let stroke = (wt * 3.1).sin();
            let stir = (wt * 3.1).cos();
            gest_pelvis_y_offset = -0.030;
            gest_spine_x = 0.26 + 0.05 * stroke.abs();
            gest_spine_y = 0.18 * stroke;
            gest_head_pitch = 0.26;
            gest_head_yaw = -0.14 + 0.14 * stir;
            gest_arm_l = Quat::from_euler(EulerRot::YXZ, 0.28, -0.58, -arm_adduct_z * 0.86);
            gest_arm_r = Quat::from_euler(
                EulerRot::YXZ,
                -0.24 + 0.28 * stir,
                -0.84 + 0.34 * stroke,
                arm_adduct_z * 0.84,
            );
            gest_fore_l_x = -1.04;
            gest_fore_r_x = -1.08 - 0.34 * stroke.abs();
            gest_hand_r = Quat::from_rotation_x(0.42 * stroke);
        }
        Song72JGestureClass::StevedoreLoadCarry => {
            // Two-hand wide crate/food-box brace at waist/chest (deeper stance cushion, persists while walking!)
            let settle = (wt * 1.6).sin() * 0.04;
            gest_pelvis_y_offset = -0.062;
            gest_thigh_l_x = -0.15;
            gest_thigh_r_x = -0.15;
            gest_shin_l_x = 0.18;
            gest_shin_r_x = 0.18;
            gest_spine_x = 0.16 + settle;
            gest_head_pitch = -0.10;
            gest_arm_l = Quat::from_euler(EulerRot::YXZ, 0.12, -0.52, -arm_adduct_z * 0.78);
            gest_arm_r = Quat::from_euler(EulerRot::YXZ, -0.12, -0.52, arm_adduct_z * 0.78);
            gest_fore_l_x = -1.42;
            gest_fore_r_x = -1.42;
            gest_hand_l = Quat::from_rotation_z(-0.28);
            gest_hand_r = Quat::from_rotation_z(0.28);
        }
        Song72JGestureClass::TeaWhiskSip => {
            // Song *diancha* (`七汤点茶`): deeper attentive lean, crisp rapid bamboo-whisk wrist whip
            let cycle = (wt * 0.55).fract();
            let sipping = SmoothSip::eval(cycle);
            let whisk = (wt * 8.4).sin() * (1.0 - sipping);
            gest_spine_x = 0.15 + 0.09 * sipping;
            gest_spine_y = 0.08 * whisk;
            gest_head_pitch = 0.30 - 0.16 * sipping;
            gest_arm_l = Quat::from_euler(
                EulerRot::YXZ,
                0.52,
                -0.76 - 0.28 * sipping,
                -arm_adduct_z * 0.60,
            );
            gest_arm_r = Quat::from_euler(
                EulerRot::YXZ,
                -0.28 + 0.18 * whisk,
                -0.84 - 0.22 * sipping,
                arm_adduct_z * 0.65,
            );
            gest_fore_l_x = -1.42 - 0.18 * sipping;
            gest_fore_r_x = -1.28 + 0.22 * whisk;
            gest_hand_r = Quat::from_rotation_y(0.46 * whisk);
        }
        Song72JGestureClass::MonasticPrayerClasp => {
            // Serene *heshi* (`合十`) prayer clasp before heart with deeper reverent meditative bow
            let pray_breath = (wt * 0.95).sin() * 0.5 + 0.5;
            gest_pelvis_y_offset = -0.022 * pray_breath;
            gest_spine_x = 0.14 + 0.14 * pray_breath;
            gest_head_pitch = 0.22 + 0.10 * pray_breath;
            gest_arm_l = Quat::from_euler(EulerRot::YXZ, 0.58, -0.58, -arm_adduct_z * 0.78);
            gest_arm_r = Quat::from_euler(EulerRot::YXZ, -0.58, -0.58, arm_adduct_z * 0.78);
            gest_fore_l_x = -1.44;
            gest_fore_r_x = -1.44;
            gest_hand_l = Quat::from_rotation_y(0.28);
            gest_hand_r = Quat::from_rotation_y(-0.28);
        }
        Song72JGestureClass::GuardPatrolScan => {
            // Alert watchman stance: proud chest, sweeping lookout torso counter-twist & head-scan
            // with naturally adducted arms (no stiff 45° wide A-pose arms on standing market guards!).
            let scan = (wt * 1.15).sin();
            gest_spine_x = -0.05;
            gest_spine_y = scan * 0.22;
            gest_head_yaw = scan * 0.58;
            gest_head_pitch = -0.05;
            gest_arm_l = Quat::from_euler(EulerRot::YXZ, -0.10, -0.18, -arm_adduct_z * 0.92);
            gest_arm_r = Quat::from_euler(EulerRot::YXZ, 0.10, -0.22, arm_adduct_z * 0.92);
            gest_fore_l_x = -0.82;
            gest_fore_r_x = -0.52;
        }
        Song72JGestureClass::SleepRestRecline => {
            // Genuine reclined supine sleep on `InnBed` (`-1.46 rad` X pitch tilts torso horizontal,
            // face up toward ceiling, pelvis lowered `-0.36 m` onto ~0.54 m mattress height!).
            let sleep_breath = (wt * 0.55).sin();
            gest_pelvis_y_offset = -0.36;
            gest_pelvis_pitch_x = -1.46;
            gest_pelvis_roll_z = 0.08;
            gest_thigh_l_x = -0.14;
            gest_thigh_r_x = -0.22;
            gest_shin_l_x = 0.16;
            gest_shin_r_x = 0.28;
            gest_spine_x = 0.04 + 0.025 * sleep_breath;
            gest_head_pitch = 0.16;
            gest_head_yaw = 0.22;
            gest_arm_l = Quat::from_euler(EulerRot::YXZ, 0.28, -0.22, -arm_adduct_z * 0.72);
            gest_arm_r = Quat::from_euler(EulerRot::YXZ, -0.32, -0.28, arm_adduct_z * 0.72);
            gest_fore_l_x = -0.82;
            gest_fore_r_x = -0.94;
        }
        Song72JGestureClass::SeatedDiningEat => {
            // Seated bench dining (`围桌用膳`): hips seated (`-0.26 m`), thighs horizontal, shins down,
            // left hand cradles bowl while right hand cycles chopsticks to mouth!
            let bite = ((wt * 1.55).sin() * 0.5 + 0.5).powi(2);
            gest_pelvis_y_offset = -0.26;
            gest_thigh_l_x = -1.28;
            gest_thigh_r_x = -1.28;
            gest_shin_l_x = 1.24;
            gest_shin_r_x = 1.24;
            gest_spine_x = 0.11 + 0.06 * bite;
            gest_head_pitch = 0.18 - 0.06 * bite;
            gest_head_yaw = -0.05;
            gest_arm_l = Quat::from_euler(EulerRot::YXZ, 0.36, -0.68, -arm_adduct_z * 0.62);
            gest_arm_r = Quat::from_euler(
                EulerRot::YXZ,
                -0.24 - 0.12 * bite,
                -0.58 - 0.34 * bite,
                arm_adduct_z * 0.66,
            );
            gest_fore_l_x = -1.32;
            gest_fore_r_x = -1.04 - 0.44 * bite;
            gest_hand_r = Quat::from_rotation_x(-0.22 * bite);
        }
        Song72JGestureClass::WashBatheFreshen => {
            // Hand-washing & bathhouse freshening (`井台盥洗 / 混堂沐浴`): leaning forward over basin/tub
            // with rhythmic two-hand water-scoop & scrubbing motion.
            let scrub = (wt * 4.2).sin();
            let scoop = ((wt * 2.1).sin() * 0.5 + 0.5).powi(2);
            gest_pelvis_y_offset = -0.06;
            gest_thigh_l_x = -0.18;
            gest_thigh_r_x = -0.18;
            gest_shin_l_x = 0.22;
            gest_shin_r_x = 0.22;
            gest_spine_x = 0.24 + 0.05 * scoop;
            gest_head_pitch = 0.26 - 0.10 * scoop;
            gest_arm_l = Quat::from_euler(
                EulerRot::YXZ,
                0.28 + 0.10 * scrub,
                -0.76 - 0.18 * scoop,
                -arm_adduct_z * 0.55,
            );
            gest_arm_r = Quat::from_euler(
                EulerRot::YXZ,
                -0.28 + 0.10 * scrub,
                -0.76 - 0.18 * scoop,
                arm_adduct_z * 0.55,
            );
            gest_fore_l_x = -1.16 - 0.24 * scoop + 0.16 * scrub;
            gest_fore_r_x = -1.16 - 0.24 * scoop - 0.16 * scrub;
            gest_hand_l = Quat::from_rotation_z(0.24 * scrub);
            gest_hand_r = Quat::from_rotation_z(-0.24 * scrub);
        }
        Song72JGestureClass::LatrinePrivacyUse => {
            // Modest Song privacy-screened squat posture (`净房如厕`) tucked cleanly behind `影壁`
            gest_pelvis_y_offset = -0.34;
            gest_thigh_l_x = -1.42;
            gest_thigh_r_x = -1.42;
            gest_shin_l_x = 1.56;
            gest_shin_r_x = 1.56;
            gest_spine_x = 0.28;
            gest_head_pitch = 0.20;
            gest_arm_l = Quat::from_euler(EulerRot::YXZ, 0.18, -0.42, -arm_adduct_z * 0.85);
            gest_arm_r = Quat::from_euler(EulerRot::YXZ, -0.18, -0.42, arm_adduct_z * 0.85);
            gest_fore_l_x = -0.78;
            gest_fore_r_x = -0.78;
        }
        Song72JGestureClass::TheaterCheerWatch => {
            // Song *Wazi* opera cheering & applause (`勾栏喝彩`): buoyant chest-high rhythmic clapping
            // with head tilted up toward raised `StorytellerStage`!
            let clap = (wt * 5.6).sin() * 0.5 + 0.5;
            let sway = (wt * 1.4).sin();
            gest_spine_x = -0.05;
            gest_spine_y = sway * 0.08;
            gest_head_pitch = -0.15;
            gest_head_yaw = sway * 0.16;
            gest_arm_l = Quat::from_euler(
                EulerRot::YXZ,
                0.48 + 0.16 * clap,
                -0.88 - 0.06 * clap,
                -arm_adduct_z * 0.42,
            );
            gest_arm_r = Quat::from_euler(
                EulerRot::YXZ,
                -0.48 - 0.16 * clap,
                -0.88 - 0.06 * clap,
                arm_adduct_z * 0.42,
            );
            gest_fore_l_x = -1.18 - 0.12 * clap;
            gest_fore_r_x = -1.18 - 0.12 * clap;
            gest_hand_l = Quat::from_rotation_y(0.28 * clap);
            gest_hand_r = Quat::from_rotation_y(-0.28 * clap);
        }
        Song72JGestureClass::CartPushHaul => {
            // Asymmetric high-shoulder carrying-pole / yoke & haul brace (`肩挑扁担 / 脚夫运货`):
            // right hand raised high gripping shoulder yoke pole, left arm counterbalancing (persists walking!)
            let heave = (wt * 2.0).sin() * 0.03;
            gest_spine_x = 0.16 + heave;
            gest_spine_y = -0.10;
            gest_head_pitch = -0.06;
            gest_head_yaw = 0.06;
            gest_arm_l = Quat::from_euler(EulerRot::YXZ, 0.14, -0.44, -arm_adduct_z * 0.72);
            gest_arm_r = Quat::from_euler(EulerRot::YXZ, -0.12, -1.18, arm_adduct_z * 0.36);
            gest_fore_l_x = -0.58;
            gest_fore_r_x = -1.44;
            gest_hand_r = Quat::from_rotation_x(-0.26);
        }
        Song72JGestureClass::ChessStudyPlay => {
            // Seated Song *weiqi* / *xiangqi* play (`手谈对弈`): seated over board, left hand
            // resting near chin in thought while right arm reaches forward to place a stone!
            let place = ((wt * 1.1).sin() * 0.5 + 0.5).powi(2);
            let think = (wt * 0.85).cos();
            gest_pelvis_y_offset = -0.24;
            gest_thigh_l_x = -1.24;
            gest_thigh_r_x = -1.24;
            gest_shin_l_x = 1.20;
            gest_shin_r_x = 1.20;
            gest_spine_x = 0.24 + 0.05 * place;
            gest_head_pitch = 0.34;
            gest_head_yaw = 0.08 * think;
            gest_arm_l = Quat::from_euler(EulerRot::YXZ, 0.42, -0.34, -arm_adduct_z * 0.60);
            gest_arm_r = Quat::from_euler(
                EulerRot::YXZ,
                -0.16,
                -0.92 - 0.14 * place,
                arm_adduct_z * 0.52,
            );
            gest_fore_l_x = -1.52;
            gest_fore_r_x = -0.46 - 0.18 * place;
            gest_hand_r = Quat::from_rotation_x(0.24 * place);
        }
        Song72JGestureClass::CalligraphyBrush => {
            // Standing *xuanwan* (`悬腕书画`) desk calligraphy: left hand steadies Xuan paper,
            // right arm floats smoothly in sweeping brush strokes across the scroll!
            let sweep = (wt * 2.2).sin();
            let lift = (wt * 2.2).cos() * 0.5 + 0.5;
            gest_pelvis_y_offset = -0.02;
            gest_spine_x = 0.18;
            gest_spine_y = -0.06 + 0.06 * sweep;
            gest_head_pitch = 0.28;
            gest_head_yaw = -0.14 + 0.10 * sweep;
            gest_arm_l = Quat::from_euler(EulerRot::YXZ, 0.34, -0.62, -arm_adduct_z * 0.65);
            gest_arm_r = Quat::from_euler(
                EulerRot::YXZ,
                -0.34 + 0.18 * sweep,
                -0.82 + 0.08 * lift,
                arm_adduct_z * 0.54,
            );
            gest_fore_l_x = -0.64;
            gest_fore_r_x = -0.72 + 0.14 * lift;
            gest_hand_r = Quat::from_euler(EulerRot::YXZ, 0.22 * sweep, -0.18 * lift, 0.0);
        }
        Song72JGestureClass::InstrumentStrum => {
            // Song *pipa* / *guqin* music performance (`抚琴拨琵`): left arm elevated high on neck
            // frets while right arm curves across the soundbox in lyrical plucking rhythms!
            let strum = (wt * 5.2).sin();
            let sway = (wt * 1.15).sin();
            gest_pelvis_y_offset = -0.05;
            gest_thigh_l_x = -0.14;
            gest_thigh_r_x = -0.08;
            gest_shin_l_x = 0.14;
            gest_shin_r_x = 0.08;
            gest_spine_x = -0.02;
            gest_spine_y = 0.14 * sway;
            gest_head_pitch = 0.08;
            gest_head_yaw = -0.26 + 0.10 * sway;
            gest_arm_l = Quat::from_euler(EulerRot::YXZ, 0.58, -1.04, -arm_adduct_z * 0.45);
            gest_arm_r = Quat::from_euler(EulerRot::YXZ, -0.42, -0.52, arm_adduct_z * 0.55);
            gest_fore_l_x = -1.48;
            gest_fore_r_x = -1.12 - 0.16 * strum;
            gest_hand_l = Quat::from_rotation_z(-0.22);
            gest_hand_r = Quat::from_rotation_x(0.32 * strum);
        }
        Song72JGestureClass::LaundryScrubWell => {
            // Low kneeling laundry slab work (`井畔浣衣`): asymmetric crouch beside stone basin,
            // left hand anchors linen while right arm beats rhythmically with wooden washing paddle!
            let beat = (wt * 3.8).sin() * 0.5 + 0.5;
            gest_pelvis_y_offset = -0.32;
            gest_thigh_l_x = -1.12;
            gest_thigh_r_x = -1.36;
            gest_shin_l_x = 1.38;
            gest_shin_r_x = 1.52;
            gest_spine_x = 0.36 + 0.06 * beat;
            gest_head_pitch = 0.34;
            gest_head_yaw = 0.12 * (beat - 0.5);
            gest_arm_l = Quat::from_euler(EulerRot::YXZ, 0.24, -0.88, -arm_adduct_z * 0.55);
            gest_arm_r = Quat::from_euler(
                EulerRot::YXZ,
                -0.18,
                -0.62 - 0.36 * beat,
                arm_adduct_z * 0.62,
            );
            gest_fore_l_x = -0.52;
            gest_fore_r_x = -0.78 - 0.42 * beat;
            gest_hand_r = Quat::from_rotation_x(-0.28 * beat);
        }
        Song72JGestureClass::PeddlerRattleCall => {
            // Itinerant *huolang* peddler (`挑担摇鼓`, persists while walking!): right hand grips
            // shoulder pole rack high while left arm lifts outward shaking the rattle-drum (`拨浪鼓`)!
            let rattle = (wt * 7.5).sin();
            let call_sway = (wt * 1.4).sin();
            gest_spine_x = 0.04;
            gest_spine_y = 0.10;
            gest_head_pitch = -0.14;
            gest_head_yaw = 0.22 * call_sway;
            gest_arm_l = Quat::from_euler(
                EulerRot::YXZ,
                -0.11,
                -0.96 + 0.12 * rattle,
                -arm_adduct_z * 0.25,
            );
            gest_arm_r = Quat::from_euler(EulerRot::YXZ, -0.16, -1.24, arm_adduct_z * 0.34);
            gest_fore_l_x = -0.86;
            gest_fore_r_x = -1.48;
            gest_hand_l = Quat::from_rotation_y(0.65 * rattle);
            gest_hand_r = Quat::from_rotation_x(-0.24);
        }
    }

    let pelvis_offset = Vec3::new(
        lateral_shift_x + idle_sway_x,
        double_bounce_y + gest_pelvis_y_offset * stat_w,
        0.0,
    );
    let pelvis_rot = Quat::from_euler(
        EulerRot::YXZ,
        pelvis_yaw_y,
        gest_pelvis_pitch_x * stat_w,
        pelvis_roll_z + gest_pelvis_roll_z * stat_w,
    );
    let thigh_l_pitch_x = thigh_l_pitch_x + gest_thigh_l_x * stat_w;
    let thigh_r_pitch_x = thigh_r_pitch_x + gest_thigh_r_x * stat_w;
    let shin_l_bend_x = shin_l_bend_x + gest_shin_l_x * stat_w;
    let shin_r_bend_x = shin_r_bend_x + gest_shin_r_x * stat_w;

    // 4. Blend bipedal counter-arm swing with stationary/carrying upper-body gesture!
    // When Left thigh swings forward (phi_l.sin() > 0), Right arm swings forward (-X) and Left arm aft (+X).
    let arm_swing = phi_l.sin() * 0.46 * env;
    let walk_arm_l = Quat::from_rotation_z(-arm_adduct_z) * Quat::from_rotation_x(arm_swing);
    let walk_arm_r = Quat::from_rotation_z(arm_adduct_z) * Quat::from_rotation_x(-arm_swing);
    let walk_fore_l_x = fore_rest_x - (-arm_swing).max(0.0) * 0.42;
    let walk_fore_r_x = fore_rest_x - arm_swing.max(0.0) * 0.42;

    let arm_gest_blend = if carry_while_walking {
        (0.72 + 0.28 * stat_w).clamp(0.0, 1.0)
    } else {
        stat_w
    };
    let arm_l_rot = walk_arm_l.slerp(gest_arm_l, arm_gest_blend);
    let arm_r_rot = walk_arm_r.slerp(gest_arm_r, arm_gest_blend);
    let fore_l_x = walk_fore_l_x + (gest_fore_l_x - walk_fore_l_x) * arm_gest_blend;
    let fore_r_x = walk_fore_r_x + (gest_fore_r_x - walk_fore_r_x) * arm_gest_blend;
    let fore_l_rot = Quat::from_rotation_x(fore_l_x);
    let fore_r_rot = Quat::from_rotation_x(fore_r_x);
    let hand_l_rot = Quat::IDENTITY.slerp(gest_hand_l, arm_gest_blend);
    let hand_r_rot = Quat::IDENTITY.slerp(gest_hand_r, arm_gest_blend);

    let total_spine_x = age_stoop_x + load_lean_x + walk_lean_x + breath_x + gest_spine_x * stat_w;
    let spine01_rot = Quat::from_rotation_x(total_spine_x * 0.45);
    let spine02_rot = Quat::from_euler(
        EulerRot::YXZ,
        spine_counter_yaw_y * 0.55 + gest_spine_y * stat_w * 0.5,
        total_spine_x * 0.35,
        -pelvis_roll_z * 0.45,
    );
    let spine03_rot = Quat::from_euler(
        EulerRot::YXZ,
        spine_counter_yaw_y * 0.45 + gest_spine_y * stat_w * 0.5,
        total_spine_x * 0.20,
        0.0,
    );

    // Combine explicit external look-at gaze (passing warhorses/coaches) with gesture head motion
    let has_explicit_gaze =
        gait.current_look_yaw_rad.abs() > 0.02 || gait.current_look_pitch_rad.abs() > 0.02;
    let target_yaw = if has_explicit_gaze {
        gait.current_look_yaw_rad
    } else {
        gest_head_yaw * stat_w - spine_counter_yaw_y * 0.35
    };
    let target_pitch = if has_explicit_gaze {
        gait.current_look_pitch_rad
    } else {
        gest_head_pitch * stat_w - walk_lean_x * 0.4
    };
    let neck01_rot = Quat::from_euler(EulerRot::YXZ, target_yaw * 0.35, target_pitch * 0.35, 0.0);
    let head_rot = Quat::from_euler(EulerRot::YXZ, target_yaw * 0.65, target_pitch * 0.65, 0.0);

    // 5. Secondary cloth / wide-sleeve / front-back robe-hem follow-through
    let breeze = (wt * 2.0).sin() * 0.035;
    let sleeve_l_x = breeze + arm_swing * 0.38;
    let sleeve_r_x = -breeze - arm_swing * 0.38;
    let fwd_knee_kick = (-thigh_l_pitch_x).max(-thigh_r_pitch_x).max(0.0);
    let aft_leg_trail = thigh_l_pitch_x.max(thigh_r_pitch_x).max(0.0);
    // Wave-25 (`W25-3`): Match front/back robe-hem clearance to full thigh swing (`0.95x`/`0.85x`)
    // so knees & thighs clear the 72J skirt hem instead of clipping through!
    let robe_hem_front_x = -(fwd_knee_kick * 0.95 + 0.03 * env) - breeze.abs() * 0.35;
    let robe_hem_back_x = aft_leg_trail * 0.85 + 0.02 * env + breeze * 0.40;
    let sash_x = breeze * 0.8 + phi_l.sin() * 0.09 * env;
    let topknot_hair_x = breeze * 0.65 - target_pitch * 0.35;

    // Wave-24 (`W24-4`): Full 3-axis expressive clavicle quaternions driven by breathing, arm swing,
    // and working/social gesture weight (`eval_72j_expressive_clavicle_quat`).
    let citizen_rom_env =
        crate::loco_sota::RomEnvelope::for_class(crate::loco_sota::ActorRomClass::Citizen72j);
    let (_, arm_l_pitch, _) = arm_l_rot.to_euler(EulerRot::YXZ);
    let (_, arm_r_pitch, _) = arm_r_rot.to_euler(EulerRot::YXZ);
    let gesture_clav_w = if gesture == Song72JGestureClass::NeutralIdle {
        0.18 * stat_w
    } else {
        (0.85 * stat_w + 0.25 * env).clamp(0.0, 1.0)
    };
    let clavicle_l_rot = Quat::from_rotation_z(clav_base_z)
        * crate::loco_sota::npc_rom::eval_72j_expressive_clavicle_quat(
            false,
            arm_l_pitch,
            breath_wave,
            gesture_clav_w,
            &citizen_rom_env,
        );
    let clavicle_r_rot = Quat::from_rotation_z(-clav_base_z)
        * crate::loco_sota::npc_rom::eval_72j_expressive_clavicle_quat(
            true,
            arm_r_pitch,
            breath_wave,
            gesture_clav_w,
            &citizen_rom_env,
        );

    Live72JFullPose {
        pelvis_offset,
        pelvis_rot,
        spine01_rot,
        spine02_rot,
        spine03_rot,
        neck01_rot,
        head_rot,
        clavicle_l_z: clav_base_z,
        clavicle_r_z: -clav_base_z,
        clavicle_l_rot,
        clavicle_r_rot,
        arm_l_rot,
        arm_r_rot,
        fore_l_rot,
        fore_r_rot,
        hand_l_rot,
        hand_r_rot,
        hip_abduct_z,
        thigh_l_pitch_x,
        thigh_r_pitch_x,
        shin_l_bend_x,
        shin_r_bend_x,
        ankle_l_pitch_x,
        ankle_r_pitch_x,
        foot_ball_l_pitch_x,
        foot_ball_r_pitch_x,
        sleeve_l_x,
        sleeve_r_x,
        robe_hem_front_x,
        robe_hem_back_x,
        sash_x,
        topknot_hair_x,
    }
}

struct SmoothSip;
impl SmoothSip {
    #[inline]
    fn eval(cycle01: f32) -> f32 {
        // Gentle raise-to-sip window across cycle [0.62, 0.92]
        if !(0.62..=0.92).contains(&cycle01) {
            0.0
        } else {
            let u = (cycle01 - 0.62) / 0.30;
            (u * std::f32::consts::PI).sin().powi(2)
        }
    }
}

/// Evaluates relaxed `APoseCalibration45` + bipedal walk-cycle joint rotations for a live 72j rig.
#[allow(dead_code)]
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
#[allow(dead_code)]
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
    // Wave-25 (`W25-3`): Relaxed Song arm adduction (`0.85`) matching `eval_full_72j_biomech_pose`
    let arm_adduct_z = (f32::from(delta_mrad).max(0.0) * 0.001) * 0.85;
    let forearm_bend_x = -(f32::from(a_pose.elbow_bend_mrad) * 0.001);
    // W15-3: Zero outward bow-legged hip abduction (`0.0 rad`) — straight anatomical vertical legs!
    let hip_abduct_z = 0.0_f32;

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

/// Active Northern Song seasonal / utilitarian attire mode (`VAR-4` / `M117`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum SeasonalAttireMode {
    #[default]
    Standard = 0,
    WinterCloak = 1,
    SummerGauze = 2,
    WorkTunic = 3,
}

impl SeasonalAttireMode {
    #[inline]
    #[must_use]
    pub const fn label_zh(self) -> &'static str {
        match self {
            Self::Standard => "常服",
            Self::WinterCloak => "寒氅",
            Self::SummerGauze => "暑纱",
            Self::WorkTunic => "工衣",
        }
    }

    #[inline]
    #[must_use]
    pub const fn label_en(self) -> &'static str {
        match self {
            Self::Standard => "Everyday",
            Self::WinterCloak => "Winter Cloak",
            Self::SummerGauze => "Summer Gauze",
            Self::WorkTunic => "Work Tunic",
        }
    }
}

/// Deterministically resolves a citizen's or hero's visible seasonal/utilitarian attire mode (`VAR-4`)
/// from winter-cloak / summer-gauze ownership flags, live `AmbientWeather`, and active `LiveActivityGoal`.
#[inline]
#[must_use]
pub const fn resolve_seasonal_attire_mode(
    has_winter_cloak: bool,
    has_summer_gauze: bool,
    weather: jianghu_sim::life_sim::AmbientWeather,
    goal: LiveActivityGoal,
) -> SeasonalAttireMode {
    use jianghu_sim::life_sim::AmbientWeather as W;
    if has_winter_cloak
        && (matches!(weather, W::CrispColdWind)
            || matches!(goal, LiveActivityGoal::WinterHearthWarm))
    {
        return SeasonalAttireMode::WinterCloak;
    }
    if has_summer_gauze
        && (matches!(weather, W::SummerHeat) || matches!(goal, LiveActivityGoal::SummerCoolDrink))
    {
        return SeasonalAttireMode::SummerGauze;
    }
    if matches!(
        goal,
        LiveActivityGoal::DocksideStevedore
            | LiveActivityGoal::HaulingLogistics
            | LiveActivityGoal::FetchingWater
            | LiveActivityGoal::NightsoilSanitation
            | LiveActivityGoal::LaundryAtWell
            | LiveActivityGoal::WorkingCraft
            | LiveActivityGoal::CookingWok
            | LiveActivityGoal::PeddlingWares
    ) {
        return SeasonalAttireMode::WorkTunic;
    }
    if has_winter_cloak && !has_summer_gauze && matches!(weather, W::LightRain) {
        return SeasonalAttireMode::WinterCloak;
    }
    if has_summer_gauze && !has_winter_cloak && matches!(weather, W::ClearMild) {
        return SeasonalAttireMode::SummerGauze;
    }
    SeasonalAttireMode::Standard
}

/// Stores the original untinted material handle & slot parity on a dyed garment mesh so seasonal
/// attire shifts (`Standard <-> WinterCloak <-> SummerGauze <-> WorkTunic`) re-tint cleanly in place
/// with zero cumulative color drift or material allocation leaks.
#[derive(Component, Clone, Debug)]
pub struct CharGenGarmentSlot {
    pub base_mat: Handle<StandardMaterial>,
    pub is_trim: bool,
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
    pub seasonal_attire: SeasonalAttireMode,
    /// Wave-12 (`M120`): Tracks whether `NotShadowCaster` has been applied to descendant meshes
    /// (`> 58 m` hide / `< 52 m` restore) with zero per-frame command churn.
    pub shadow_culled: bool,
    /// Wave-12 (`M120`) + Wave-24 (`W24-4`): Cached modular `CharGenHeadgearAccent` entity so hats
    /// hide cleanly when a resident reclines in `SleepRestRecline`.
    pub headgear_entity: Option<Entity>,
    /// Wave-24 (`W24-4`): Cached GPU-instanced Houdini 22 occupation/gender/winter torso or collar
    /// kit attachment (`Spine03` or `Pelvis` bone, zero per-citizen material leaks!).
    pub kit_body_entity: Option<Entity>,
    last_window: Option<u64>,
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
            seasonal_attire: SeasonalAttireMode::Standard,
            shadow_culled: false,
            headgear_entity: None,
            kit_body_entity: None,
            last_window: None,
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

/// Report-79 (`LWR-06`) Live `soma_weights` Non-Morphing Wardrobe Guard:
/// prevents body volume morph channels (`shoulder_broad`, `waist_full`) from poking through
/// non-morphing modular Song robes while preserving all 4 live FACS expression channels (`4..8`)!
pub const NON_MORPHING_WARDROBE_SOMA_CAP: f32 = 0.25;

#[inline]
#[must_use]
pub fn guard_soma_weights_for_non_morphing_wardrobe(
    morph: &CharGenMorphWeights,
    has_non_morphing_wardrobe: bool,
) -> CharGenMorphWeights {
    if !has_non_morphing_wardrobe {
        return *morph;
    }
    let mut guarded = *morph;
    // Zero broad-shoulder & full-waist expansion on non-morphing robes (Report 79 v51 fix);
    // keep mild stature/stoop bounded safely and preserve all 4 FACS channels untouched!
    guarded.weights[0] = guarded.weights[0].clamp(0.0, NON_MORPHING_WARDROBE_SOMA_CAP);
    guarded.weights[1] = 0.0;
    guarded.weights[2] = 0.0;
    guarded.weights[3] = guarded.weights[3].clamp(0.0, NON_MORPHING_WARDROBE_SOMA_CAP);
    guarded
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
    // Preserve the full supported vertical range. Lateral growth is
    // intentionally softer at the two extremes.
    let height = f32::from(dna.height_mm.clamp(1_460, 1_960)) / f32::from(AR7_REF_HEIGHT_MM);
    let height_ratio = height.clamp(0.88, 1.12);
    let shoulder_ratio = (f32::from(dna.shoulder_bps) / 10_000.0).clamp(0.90, 1.14);
    let waist_ratio = (f32::from(dna.waist_bps) / 10_000.0).clamp(0.89, 1.13);

    // Blend lateral/depth axes gently with vertical stature so sleeves and knees never shear.
    let sx = (base.x * (0.55 * height_ratio + 0.45 * shoulder_ratio)).clamp(0.82, 1.38);
    let sy = (base.y * height).clamp(0.82, 1.38);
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

/// Builds the hollow silk headband `Torus(0.068, 0.082)` mesh (`ODY-V15`) translated `-0.031 m`
/// below the crown anchor so `ArtisanKerchief` (`0.146 m`) encircles the temples/brow at `y = 0.115 m`
/// with a completely open center (zero flat pink solid cylinder disc covering the scalp!).
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) fn build_headband_ring_mesh() -> Mesh {
    let mut mesh: Mesh = Torus::new(0.068, 0.082).into();
    if let Some(bevy::mesh::VertexAttributeValues::Float32x3(positions)) =
        mesh.attribute_mut(Mesh::ATTRIBUTE_POSITION)
    {
        for p in positions.iter_mut() {
            p[1] -= 0.031;
        }
    }
    mesh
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

fn fitted_headgear(headgear_id: u8, citizen: bool) -> Transform {
    let kind = HeadgearKind::from_headgear_id(headgear_id);
    if citizen
        && matches!(
            kind,
            HeadgearKind::BambooDouli | HeadgearKind::ReedBoatmanHat
        )
    {
        // Head is at 1555 mm. The lip of the inner band (43 mm
        // below the anchor) seats on the hair at 1649 mm.
        let mut offset = headgear_head_bone_offset(kind);
        offset.y = 0.137;
        offset.z = 0.004;
        debug_assert!(validate_headgear_crown_offset(offset).is_ok());
        return offset.to_transform();
    }
    headgear_bone_local_transform(headgear_id)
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

/// Wave-17 (`W17-3`, `#993 H3`): Pure zero-allocation evaluator for all 30 articulated
/// 3-phalanx finger bones on `song_citizen_72j_base.glb` (`SONG_72J_FINGER_BONE_NAMES`).
///
/// In `HandL`/`HandR` local rest frames (all 30 bones have identity bind rotation, fingers extend
/// down-outward `(±0.45, -0.89, 0)` with thumb at `+Z` and palm facing inward `∓X`):
/// - Negative `Z` rotation on Left (`0..15`) and positive `Z` rotation on Right (`15..30`) flex
///   Index/Middle/Ring/Pinky cleanly inward toward the palm with progressive anatomical cascade
///   (`Index 0.84 -> Middle 1.00 -> Ring 1.14 -> Pinky 1.26`).
/// - `Thumb01..03` oppose naturally inward toward the palm & slightly back toward the index tip.
/// - Grip tightens smoothly from relaxed idle/walk (`0.46`) -> jog/sprint (`0.60..0.72`) ->
///   carried loads / crafts / combat (`0.82..0.92`).
#[must_use]
pub fn eval_72j_finger_rotations(
    speed_mps: f32,
    carry_load: f32,
    gesture: Song72JGestureClass,
    fighting: bool,
    has_sku: bool,
    stride_phase: f32,
) -> [Quat; 30] {
    if gesture == Song72JGestureClass::PeddlerRattleCall && !fighting && !has_sku {
        return crate::open_road_render::pannier::grips();
    }
    let speed_t = ((speed_mps - 1.4) / 3.6).clamp(0.0, 1.0);
    let breathe = stride_phase.sin() * 0.03;
    let base_curl = (0.46 + 0.24 * speed_t + breathe).clamp(0.38, 0.76);
    let load_curl = if carry_load > 0.35 { 0.84 } else { 0.0 };
    let (gest_l, gest_r) = match gesture {
        Song72JGestureClass::StevedoreLoadCarry
        | Song72JGestureClass::CartPushHaul
        | Song72JGestureClass::PeddlerRattleCall => (0.86, 0.86),
        Song72JGestureClass::TeaWhiskSip | Song72JGestureClass::CalligraphyBrush => (0.70, 0.84),
        Song72JGestureClass::ArtisanStallCraft | Song72JGestureClass::LaundryScrubWell => {
            (0.76, 0.86)
        }
        Song72JGestureClass::InstrumentStrum => (0.64, 0.58),
        Song72JGestureClass::MonasticPrayerClasp => (0.34, 0.34),
        Song72JGestureClass::SleepRestRecline => (0.28, 0.28),
        _ => (0.0, 0.0),
    };
    let sku_curl = if has_sku { 0.74 } else { 0.0 };
    let fight_curl = if fighting { 0.92 } else { 0.0 };
    let curl_l = if matches!(
        gesture,
        Song72JGestureClass::MonasticPrayerClasp | Song72JGestureClass::SleepRestRecline
    ) && speed_mps < 0.2
        && !fighting
    {
        gest_l
    } else {
        base_curl
            .max(load_curl)
            .max(gest_l)
            .max(sku_curl)
            .max(fight_curl)
    };
    let curl_r = if matches!(
        gesture,
        Song72JGestureClass::MonasticPrayerClasp | Song72JGestureClass::SleepRestRecline
    ) && speed_mps < 0.2
        && !fighting
    {
        gest_r
    } else {
        base_curl
            .max(load_curl)
            .max(gest_r)
            .max(sku_curl)
            .max(fight_curl)
    };

    // Progressive anatomical cascade across Index -> Middle -> Ring -> Pinky.
    const CASCADE: [f32; 4] = [0.84, 1.00, 1.14, 1.26];
    let mut out = [Quat::IDENTITY; 30];

    for (hand_idx, (curl, side)) in [(curl_l, 1.0_f32), (curl_r, -1.0_f32)]
        .into_iter()
        .enumerate()
    {
        let base = hand_idx * 15;
        // Oppose around the base of the thumb. Leave most of the
        // forward bend to the two smaller joints so the web stays
        // outside the palm even in a clenched fist.
        out[base] = Quat::from_euler(
            EulerRot::YXZ,
            side * -0.45 * curl,
            0.04 * curl,
            side * -0.45 * curl,
        );
        out[base + 1] = Quat::from_euler(EulerRot::YXZ, 0.0, 0.14 * curl, side * -0.38 * curl);
        out[base + 2] = Quat::from_euler(EulerRot::YXZ, 0.0, 0.08 * curl, side * -0.28 * curl);

        // Index (3..6), Middle (6..9), Ring (9..12), Pinky (12..15): 3-phalanx flexion toward palm.
        for (f_idx, &scale) in CASCADE.iter().enumerate() {
            let slot = base + 3 + f_idx * 3;
            let s = curl * scale;
            out[slot] = Quat::from_rotation_z(-side * (0.52 * s).clamp(0.0, 1.12));
            out[slot + 1] = Quat::from_rotation_z(-side * (0.72 * s).clamp(0.0, 1.32));
            out[slot + 2] = Quat::from_rotation_z(-side * (0.48 * s).clamp(0.0, 0.96));
        }
    }
    out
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

    // Wave-17 (`W17-3`): Refined Northern Song silk vs matte hemp/cotton vs leather/iron PBR contrast.
    let (target_rough, target_refl): (f32, f32) = match wardrobe.fabric_weave {
        jianghu_core::resident_dna::SongFabricWeave::SongJinBrocade => (0.48, 0.34),
        jianghu_core::resident_dna::SongFabricWeave::RawSilkLing => (0.44, 0.38),
        jianghu_core::resident_dna::SongFabricWeave::RamieLinen => (0.84, 0.18),
        jianghu_core::resident_dna::SongFabricWeave::HempHomespun => (0.88, 0.16),
        jianghu_core::resident_dna::SongFabricWeave::OiledCotton => (0.78, 0.20),
        jianghu_core::resident_dna::SongFabricWeave::LacquerLeather => (0.44, 0.40),
        jianghu_core::resident_dna::SongFabricWeave::LamellarIron => (0.34, 0.56),
        jianghu_core::resident_dna::SongFabricWeave::MonasticWool => (0.88, 0.16),
    };
    let target_metal = f32::from(wardrobe.fabric_weave.metallic_bps()) / 10_000.0;
    let rough_eff = if is_trim_slot {
        (target_rough * 0.88).clamp(0.28, 0.92)
    } else {
        target_rough
    };
    mat.perceptual_roughness =
        (base.perceptual_roughness * 0.35 + rough_eff * 0.65).clamp(0.08, 0.98);
    mat.metallic = (base.metallic * 0.50 + target_metal * 0.50).clamp(0.0, 0.92);
    mat.reflectance = if is_trim_slot {
        (target_refl + 0.06).clamp(0.16, 0.64)
    } else {
        target_refl
    };
    mat
}

/// Modulates a cloned garment `StandardMaterial` with a citizen's active `SeasonalAttireMode`
/// (`WinterCloak`, `SummerGauze`, `WorkTunic`, or `Standard`) using historically calibrated
/// `SeasonalAttirePalette` natural Song dyes & regional mineral/botanical accents (`VAR-4`).
pub fn blend_seasonal_garment_material(
    base: &StandardMaterial,
    dna: &ResidentDNA,
    wardrobe: &SongWardrobeDescriptor,
    attire: SeasonalAttireMode,
    is_trim_slot: bool,
) -> StandardMaterial {
    if attire == SeasonalAttireMode::Standard {
        return blend_garment_material(base, wardrobe, is_trim_slot);
    }
    let pal = match attire {
        SeasonalAttireMode::WinterCloak => jianghu_core::resident_dna::winter_cloak_palette(dna),
        SeasonalAttireMode::SummerGauze => jianghu_core::resident_dna::summer_gauze_palette(dna),
        SeasonalAttireMode::WorkTunic => jianghu_core::resident_dna::work_tunic_palette(dna),
        SeasonalAttireMode::Standard => unreachable!(),
    };
    let mut mat = base.clone();
    let (pr, pg, pb) = if is_trim_slot {
        let t = pal.trim_pigment.srgb;
        let a = pal.regional_accent.srgb;
        (
            (f32::from(t[0]) * 0.78 + f32::from(a[0]) * 0.22) / 255.0,
            (f32::from(t[1]) * 0.78 + f32::from(a[1]) * 0.22) / 255.0,
            (f32::from(t[2]) * 0.78 + f32::from(a[2]) * 0.22) / 255.0,
        )
    } else {
        let p = pal.primary_pigment.srgb;
        (
            f32::from(p[0]) / 255.0,
            f32::from(p[1]) / 255.0,
            f32::from(p[2]) / 255.0,
        )
    };
    let src = base.base_color.to_srgba();
    let raw_blend = (f32::from(pal.mantle_tint_bps) / 10_000.0).clamp(0.45, 0.85);
    let blend = if is_trim_slot {
        raw_blend
    } else {
        (raw_blend * 0.90).clamp(0.42, 0.82)
    };
    let r = (src.red * (1.0 - blend) + pr * blend).clamp(0.04, 0.94);
    let g = (src.green * (1.0 - blend) + pg * blend).clamp(0.04, 0.94);
    let b = (src.blue * (1.0 - blend) + pb * blend).clamp(0.04, 0.94);
    mat.base_color = Color::srgba(r, g, b, src.alpha);

    let target_rough = f32::from(pal.roughness_bps) / 10_000.0;
    let target_metal = f32::from(pal.fabric_weave.metallic_bps()) / 10_000.0;
    let sheen = (f32::from(pal.sheen_bps) / 10_000.0).clamp(0.0, 1.0);
    mat.perceptual_roughness =
        (base.perceptual_roughness * 0.40 + target_rough * 0.60).clamp(0.14, 0.98);
    mat.metallic = (base.metallic * 0.50 + target_metal * 0.50).clamp(0.0, 0.88);
    mat.reflectance = (0.28 + 0.34 * sheen).clamp(0.25, 0.68);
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
        LiveActivityGoal::MonasticSutra
        | LiveActivityGoal::VegetarianRefectory
        | LiveActivityGoal::TempleWorship => SongSocialClass::Monk,
        LiveActivityGoal::StreetPatrol => SongSocialClass::Constable,
        LiveActivityGoal::ForeignMerchantTrade
        | LiveActivityGoal::MarketShopping
        | LiveActivityGoal::ApparelPurchase
        | LiveActivityGoal::PeddlingWares
        | LiveActivityGoal::BrowsingNightMarket => SongSocialClass::Merchant,
        LiveActivityGoal::DocksideStevedore
        | LiveActivityGoal::HaulingLogistics
        | LiveActivityGoal::NightsoilSanitation
        | LiveActivityGoal::FetchingWater
        | LiveActivityGoal::LaundryAtWell => SongSocialClass::Peasant,
        LiveActivityGoal::PerformingStage | LiveActivityGoal::PlayingMusic => {
            SongSocialClass::Performer
        }
        LiveActivityGoal::PlayingGoChess | LiveActivityGoal::CalligraphyPainting => {
            SongSocialClass::Scholar
        }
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

/// Wave-25 (`W25-3`): Deterministic social-class diversification for `Faction::Civilian` Qinghe
/// Tier-0 72J citizens so sunlit street crowds span scholars, merchants, artisans, performers,
/// monks, peasants & gentry instead of uniform charcoal clones.
#[inline]
#[must_use]
pub(crate) fn tier0_citizen_social_class(
    faction: Faction,
    is_boss: bool,
    idx: usize,
    seed: u64,
) -> SongSocialClass {
    if is_boss || faction != Faction::Civilian {
        return infer_social_class_for_faction(faction, is_boss);
    }
    const CLASSES: [SongSocialClass; 7] = [
        SongSocialClass::Scholar,
        SongSocialClass::Merchant,
        SongSocialClass::Artisan,
        SongSocialClass::Performer,
        SongSocialClass::Monk,
        SongSocialClass::Peasant,
        SongSocialClass::Noble,
    ];
    let h = mix_u64(seed ^ (idx as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15));
    CLASSES[(idx + ((h >> 16) as usize)) % CLASSES.len()]
}

/// Wave-25 (`W25-3`): Pure deterministic preview of a Tier-0 72J citizen's `ResidentDNA`
/// matching `sync_chargen_v2_residents` so showcase galleries select genuinely diverse Song outfits.
#[inline]
#[must_use]
pub(crate) fn preview_tier0_citizen_dna(
    seed: u64,
    idx: usize,
    faction: Faction,
    is_boss: bool,
) -> ResidentDNA {
    let social_class = tier0_citizen_social_class(faction, is_boss, idx, seed);
    let h = mix_u64(seed ^ (idx as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15));
    let gender = GenderPresentation::from_u8((h & 0xFF) as u8);
    let age_years = (18 + ((h >> 8) % 58)) as u8;
    ResidentDNA::from_seed_with_options(
        seed,
        idx as u32,
        0,
        social_class,
        gender,
        age_years,
        jianghu_core::resident_dna::SynthesisOptions::historical_song_strict(),
    )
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

/// Deterministically derives `ResidentDNA` for one of the 18 Northern Song open-road travelers
/// (`RoadTravelerVis`, `N2`), matching social class, gender presentation, and age to `RoadRole`.
pub fn derive_dna_for_road_traveler(seed: u64, traveler_id: u8, role: RoadRole) -> ResidentDNA {
    let cid = 30_000u32.saturating_add(u32::from(traveler_id));
    let h = mix_u64(seed ^ u64::from(cid).wrapping_mul(0x94D0_49BB_1331_11EB));
    let social_class = match role {
        RoadRole::Farmer => SongSocialClass::Peasant,
        RoadRole::SilkWeaver => SongSocialClass::Artisan,
        RoadRole::VillageElder | RoadRole::TouristScholar => SongSocialClass::Scholar,
        RoadRole::TeaShedHost | RoadRole::Peddler => SongSocialClass::Merchant,
        RoadRole::Pilgrim => SongSocialClass::Monk,
        RoadRole::CaravanEscort | RoadRole::Courier | RoadRole::Highwayman => {
            SongSocialClass::Constable
        }
    };
    let gender = match role {
        RoadRole::SilkWeaver => GenderPresentation::Feminine,
        RoadRole::Highwayman | RoadRole::CaravanEscort => GenderPresentation::Masculine,
        _ => match (h >> 5) % 10 {
            0..=2 => GenderPresentation::Feminine,
            3..=8 => GenderPresentation::Masculine,
            _ => GenderPresentation::Androgynous,
        },
    };
    let age_years = match role {
        RoadRole::VillageElder => (62 + (h % 14)) as u8,
        RoadRole::Courier => (19 + (h % 16)) as u8,
        _ => (20 + ((h >> 10) % 42)) as u8,
    };
    ResidentDNA::from_seed_with_options(
        seed,
        cid,
        0,
        social_class,
        gender,
        age_years,
        jianghu_core::resident_dna::SynthesisOptions::historical_song_strict(),
    )
}

/// Wave-11 (`P2.1`): Idempotently clamps `SleepRestRecline` Pelvis local Y offset so total pelvis
/// height above the local room floor lands strictly inside `0.57..=0.64 m` (target `0.60 m`)
/// whether `root_y` sits at floor level (`0.0 m`) or was already elevated onto a mattress (`+0.57 m`).
#[inline]
#[must_use]
pub fn clamp_recline_pelvis_offset_y(
    pelvis_bind_y: f32,
    root_above_floor_m: f32,
    raw_offset_y: f32,
) -> f32 {
    let lifted = root_above_floor_m.max(0.0);
    let current = lifted + pelvis_bind_y + raw_offset_y;
    if (0.57..=0.64).contains(&current) {
        raw_offset_y
    } else {
        0.60_f32 - lifted - pelvis_bind_y
    }
}

pub type StyledMaterialCache = rustc_hash::FxHashMap<
    (AssetId<StandardMaterial>, u8, u8, u8, u8, u8, u8),
    Handle<StandardMaterial>,
>;

/// Per-system cached resources for `sync_chargen_v2_residents` (keeps system params <= 16).
#[derive(Default)]
pub struct CharGenSyncCache {
    /// Wave-24 (`W24-4`): GPU-instanced 10-piece Houdini 22 modular NPC kit + shared woven douli
    /// material bank (`0` per-citizen `materials.add` leaks, `0` untextured Cylinder/Cuboid primitives!).
    pub npc_kit: Option<crate::actors::npc_kit::NpcKitAssetCache>,
    pub regional_132_unique: Option<u32>,
    pub rig_glb_verified: Option<bool>,
    pub rig_72j_scene: Option<Handle<WorldAsset>>,
    /// Wave-11 (`RC-2.4`): Deduplicates dyed Song garment `StandardMaterial` handles across all
    /// citizens sharing identical `(base_material, sRGB, roughness, metallic, reflectance)` values,
    /// slashing duplicate material assets & HM08 weave refreshes by ~15×!
    pub styled_materials: StyledMaterialCache,
    /// Wave-15 (`W15-3`): Shared Holden 27-D Motion Matching database + per-citizen `loco_sota`
    /// biomechanical controllers giving 72J Citizens 1:1 Hero parity (3-rocker zero-skate stance
    /// pinning, 2-bone Foot-IK, zero bow-legged splay, thoracic counter-rotation & relaxed arms).
    pub loco_db: Option<crate::loco_sota::MotionDatabase>,
    pub citizen_loco: std::collections::HashMap<Entity, Citizen72JLocoTrack>,
}

/// Wave-18 (`W18-3`, `#1045 §6`): Gates 72J citizen `carry_load` strictly to citizens visibly
/// holding a real prop (`carried_prop != None` or an attached visible role prop child), preventing
/// empty-handed background NPCs from jogging with "invisible shopping-cart" raised arms!
#[inline]
#[must_use]
pub(crate) fn compute_72j_visible_carry_load(
    carried_prop: jianghu_sim::CarriedPropKind,
    has_visible_role_prop: bool,
) -> f32 {
    if carried_prop != jianghu_sim::CarriedPropKind::None || has_visible_role_prop {
        0.65
    } else {
        0.0
    }
}

/// Persistent per-72J-citizen `loco_sota` controller + motion history (`W15-3` + `W18-3` hysteresis).
pub struct Citizen72JLocoTrack {
    pub controller: crate::loco_sota::LocoSotaController,
    pub prev_pos: Vec3,
    pub prev_yaw: f32,
    pub prev_tick: u64,
    pub smoothed_vel: Vec3,
    pub initialized: bool,
    /// `W18-3`: Hysteretic intent state preventing 1-to-2 frame Walk <-> Jog / Idle flickers.
    pub last_intent: crate::loco_sota::LocoIntent,
    pub intent_dwell_ticks: u8,
    pub smoothed_carry_load: f32,
    /// Wave-25 (`W25-3`): Post-spawn / post-teleport settle counter (`0..16` ticks) damping
    /// startup yaw-slew & acceleration spikes so citizens never lean `~25°` on frames `0–12`!
    pub settle_ticks: u16,
}

impl Citizen72JLocoTrack {
    pub fn new(stature_scale: f32, pos: Vec3, yaw: f32, tick: u64) -> Self {
        Self {
            controller: crate::loco_sota::LocoSotaController::for_citizen_72j(stature_scale),
            prev_pos: pos,
            prev_yaw: yaw,
            prev_tick: tick,
            smoothed_vel: Vec3::ZERO,
            initialized: false,
            last_intent: crate::loco_sota::LocoIntent::Idle,
            intent_dwell_ticks: 0,
            smoothed_carry_load: 0.0,
            settle_ticks: 0,
        }
    }

    /// Resolves `Walk <-> Jog <-> Idle` with deadbands (`Walk/Jog 2.25/2.85 m/s`, `Idle/Walk
    /// 0.10/0.22 m/s`) and `>= 4`-tick minimum dwell so crowd NPCs never flicker gaits!
    #[inline]
    fn resolve_hysteretic_intent(
        &mut self,
        speed: f32,
        omega: f32,
    ) -> crate::loco_sota::LocoIntent {
        use crate::loco_sota::LocoIntent;
        self.intent_dwell_ticks = self.intent_dwell_ticks.saturating_add(1);
        let prev = self.last_intent;
        let next = match prev {
            LocoIntent::Jog => {
                if speed < 0.10 {
                    if self.controller.gait.gait_blend > 0.15 {
                        LocoIntent::StopSettle
                    } else {
                        LocoIntent::Idle
                    }
                } else if speed < 2.25 && self.intent_dwell_ticks >= 4 {
                    LocoIntent::Walk
                } else {
                    LocoIntent::Jog
                }
            }
            LocoIntent::Walk => {
                if speed > 2.85 && self.intent_dwell_ticks >= 4 {
                    LocoIntent::Jog
                } else if speed < 0.10 {
                    if self.controller.gait.gait_blend > 0.15 {
                        LocoIntent::StopSettle
                    } else {
                        LocoIntent::Idle
                    }
                } else {
                    LocoIntent::Walk
                }
            }
            _ => {
                if speed > 2.85 {
                    LocoIntent::Jog
                } else if speed > 0.22 {
                    LocoIntent::Walk
                } else if omega.abs() > 0.35 {
                    if omega >= 0.0 {
                        LocoIntent::TurnInPlaceLeft
                    } else {
                        LocoIntent::TurnInPlaceRight
                    }
                } else if self.controller.gait.gait_blend > 0.15 {
                    LocoIntent::StopSettle
                } else {
                    LocoIntent::Idle
                }
            }
        };
        if next != prev {
            self.last_intent = next;
            self.intent_dwell_ticks = 0;
        }
        next
    }

    /// Steps this 72J citizen's `loco_sota` biomechanical controller from live world transform
    /// displacement and returns the exact zero-bow-leg [`crate::loco_sota::Citizen72JLocalPose`].
    pub fn step_live(
        &mut self,
        pos: Vec3,
        yaw: f32,
        sim_tick: u64,
        carry_load: f32,
        db: &crate::loco_sota::MotionDatabase,
        ground: &dyn crate::loco_sota::GroundSampler,
    ) -> crate::loco_sota::Citizen72JLocalPose {
        let first_init = !self.initialized;
        let teleported = pos.distance_squared(self.prev_pos) > 2.0 * 2.0;
        if first_init || teleported {
            self.prev_pos = pos;
            self.prev_yaw = yaw;
            self.prev_tick = sim_tick;
            self.smoothed_vel = Vec3::ZERO;
            self.initialized = true;
            self.last_intent = crate::loco_sota::LocoIntent::Idle;
            self.intent_dwell_ticks = 0;
            self.smoothed_carry_load = carry_load.clamp(0.0, 1.0);
            self.settle_ticks = 0;
            for ft in &mut self.controller.gait.feet {
                ft.initialized = false;
            }
        }
        let tick_delta = sim_tick.saturating_sub(self.prev_tick);
        if !first_init && tick_delta == 0 && pos.distance_squared(self.prev_pos) <= 1e-8 {
            return self.controller.current_72j_pose();
        }
        let dt_s = if tick_delta > 0 {
            ((tick_delta.min(4) as f32) / 60.0).clamp(1.0 / 120.0, 1.0 / 15.0)
        } else {
            1.0 / 60.0
        };
        let raw_vel = (pos - self.prev_pos) / dt_s;
        let planar_spd = Vec2::new(raw_vel.x, raw_vel.z).length();
        let clean_vel = if planar_spd > 10.0 {
            Vec3::ZERO
        } else {
            raw_vel
        };
        let vel_alpha = 1.0 - (-14.0 * dt_s).exp();
        let prev_v = self.smoothed_vel;
        self.smoothed_vel = self.smoothed_vel.lerp(clean_vel, vel_alpha);
        let speed = Vec2::new(self.smoothed_vel.x, self.smoothed_vel.z).length();

        let mut dyaw = yaw - self.prev_yaw;
        while dyaw > std::f32::consts::PI {
            dyaw -= std::f32::consts::TAU;
        }
        while dyaw < -std::f32::consts::PI {
            dyaw += std::f32::consts::TAU;
        }
        // Wave-25 (`W25-3` + Pass-2 `P2-7`): Detect discrete showcase/teleport yaw snaps
        // (`> 0.22 rad/step`, catching `NpcMotionSmoother`'s exponential startup slew!) and keep
        // `omega` & `accel_world` damped across world startup (`sim_tick <= 18`) and the first 20
        // settle ticks so citizens NEVER flash a `~25°` bank tilt on frames `0.00–0.25s`!
        let yaw_snapped = dyaw.abs() > 0.22;
        if yaw_snapped || sim_tick <= 18 {
            self.settle_ticks = 0;
        } else {
            self.settle_ticks = self.settle_ticks.saturating_add(1);
        }
        let settle_w = ((f32::from(self.settle_ticks) - 4.0) / 16.0).clamp(0.0, 1.0);
        let raw_omega = if yaw_snapped || first_init || teleported || sim_tick <= 18 {
            0.0
        } else {
            (dyaw / dt_s).clamp(-3.2, 3.2)
        };
        let omega = raw_omega * settle_w * settle_w;

        self.prev_pos = pos;
        self.prev_yaw = yaw;
        self.prev_tick = sim_tick;

        let intent = self.resolve_hysteretic_intent(speed, omega);
        let load_alpha = 1.0 - (-dt_s / 0.08).exp();
        self.smoothed_carry_load +=
            (carry_load.clamp(0.0, 1.0) - self.smoothed_carry_load) * load_alpha;

        let accel_world = (((self.smoothed_vel - prev_v) / dt_s).clamp_length_max(12.0)) * settle_w;
        let input = crate::loco_sota::LocoInput {
            tick: sim_tick,
            dt_s,
            root_pos: pos,
            vel_world: self.smoothed_vel,
            accel_world,
            facing_yaw: yaw,
            desired_facing_yaw: yaw + omega * 0.125,
            facing_omega: omega,
            path_omega: omega,
            intent,
            on_stairs: false,
            look_target_world: None,
            carry_load: self.smoothed_carry_load,
            martial_carry_weight: 0.0,
        };
        let _ = self.controller.step(&input, db, ground);
        self.controller.current_72j_pose()
    }
}

/// Wave-13 (W13-4): Quantized garment material cache key using 4-level sRGB bins (`>> 2`,
/// `<= 1.2%` visually indistinguishable delta) and `5%` roughness/metallic/reflectance bins,
/// collapsing continuous DNA jitter into shared handles (`~5-6x` fewer unique HM08 materials!).
#[inline]
pub(crate) fn styled_material_cache_key(
    orig_id: AssetId<StandardMaterial>,
    styled: &StandardMaterial,
) -> (AssetId<StandardMaterial>, u8, u8, u8, u8, u8, u8) {
    let c = styled.base_color.to_srgba();
    let q_srgb = |v: f32| -> u8 { ((v.clamp(0.0, 1.0) * 255.0).round() as u8) >> 2 };
    let q_5pct = |v: f32| -> u8 { (v.clamp(0.0, 1.0) * 20.0).round() as u8 };
    (
        orig_id,
        q_srgb(c.red),
        q_srgb(c.green),
        q_srgb(c.blue),
        q_5pct(styled.perceptual_roughness),
        q_5pct(styled.metallic),
        q_5pct(styled.reflectance),
    )
}

fn cache_or_insert_styled_material(
    styled_materials: &mut StyledMaterialCache,
    materials: &mut Assets<StandardMaterial>,
    orig_id: AssetId<StandardMaterial>,
    styled: StandardMaterial,
) -> Handle<StandardMaterial> {
    let key = styled_material_cache_key(orig_id, &styled);
    styled_materials
        .entry(key)
        .or_insert_with(|| materials.add(styled))
        .clone()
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
        Query<(&GlobalTransform, &Projection), crate::character_ui::preview::WorldView>,
        Option<Res<crate::sku_anim_sfx::SkuAnimStateCache>>,
        Option<Res<crate::actors::fabric::WeaveQueue>>,
        Option<Res<crate::zeroclip_runtime::ZeroClipSceneCache>>,
        Option<ResMut<crate::loco_sota::LocoStepEventBus>>,
        Option<ResMut<crate::loco_sota::NpcRomTelemetryBuffer>>,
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
        (
            Option<&Wave1RegionalCitizenVis>,
            Option<&crate::open_road_render::RoadTravelerVis>,
            Option<&NpcRoot>,
        ),
        (Option<&Transform>, Option<&GlobalTransform>),
        Option<&mut Visibility>,
        Has<NearCameraActorCulled>,
        Has<LiveSong72JRigSpawned>,
        Has<WorldAssetRoot>,
        Option<&Live72JBoneRig>,
        Option<&mut Live72JGaitState>,
    )>,
    hierarchy: (
        Query<&Children>,
        Query<&Name>,
        Query<&ChildOf>,
        Query<(), With<WorldAssetRoot>>,
        Query<(), With<ResidentDnaComponent>>,
    ),
    tinted_q: (
        Query<(
            Has<CharGenWardrobeTinted>,
            Option<&CharGenGarmentSlot>,
            Option<&MeshMorphWeights>,
            Has<CharGenHeadgearAccent>,
            Has<crate::actors::skin::Source>,
        )>,
        Query<
            Entity,
            (
                With<CharGenWardrobeTinted>,
                Or<(
                    Added<CharGenWardrobeTinted>,
                    Changed<MeshMorphWeights>,
                    Changed<ChildOf>,
                )>,
            ),
        >,
        RemovedComponents<MeshMorphWeights>,
        Query<Has<PreservedActorPropChild>>,
        Query<
            &mut Visibility,
            (
                With<CharGenHeadgearAccent>,
                Without<ResidentDnaComponent>,
                Without<NpcRoot>,
                Without<Wave1RegionalCitizenVis>,
                Without<Hm08NpcRig>,
            ),
        >,
        Query<
            (&crate::actors::npc_kit::NpcKitAttachment, &mut Transform),
            (
                Without<Live72JBonePart>,
                Without<PreservedActorPropChild>,
                Without<ResidentDnaComponent>,
                Without<Wave1RegionalCitizenVis>,
                Without<crate::open_road_render::RoadTravelerVis>,
                Without<Hm08NpcRig>,
                Without<NpcRoot>,
                Without<Camera3d>,
            ),
        >,
    ),
    mut mat_q: Query<&mut MeshMaterial3d<StandardMaterial>>,
    mut morph_q: Query<(Entity, &mut MorphWeights, Option<&Name>)>,
    mut bone_tf_q: Query<
        &mut Transform,
        (
            With<Live72JBonePart>,
            Without<PreservedActorPropChild>,
            Without<ResidentDnaComponent>,
            Without<Wave1RegionalCitizenVis>,
            Without<crate::open_road_render::RoadTravelerVis>,
            Without<Hm08NpcRig>,
            Without<NpcRoot>,
            Without<Camera3d>,
        ),
    >,
) {
    let (mut meshes, mut materials, mut images) = assets;
    let (
        asset_server,
        override_72j_handle,
        cam_q,
        sku_anim,
        weave,
        bvh_cache,
        mut step_bus,
        mut npc_rom_buf,
    ) = runtime_env;
    let (children_q, name_q, parents, world_asset_q, residents) = hierarchy;
    let (
        tinted_q,
        new_garments,
        mut removed_links,
        preserved_prop_q,
        mut headgear_vis_q,
        mut kit_tf_q,
    ) = tinted_q;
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

    let sync_cache = &mut *sync_cache;
    let npc_kit = sync_cache.npc_kit.get_or_insert_with(|| {
        crate::actors::npc_kit::NpcKitAssetCache::init(
            &mut meshes,
            &mut materials,
            &mut images,
            asset_server.as_deref(),
        )
    });
    if let Some(server) = asset_server.as_deref() {
        npc_kit.ensure_kit_glbs_loaded(server);
    }
    let styled_materials = &mut sync_cache.styled_materials;
    let loco_db = sync_cache
        .loco_db
        .get_or_insert_with(crate::loco_sota::MotionDatabase::build);
    let citizen_loco = &mut sync_cache.citizen_loco;
    let scene_bvh = bvh_cache
        .as_deref()
        .filter(|c| c.scene.bvh.tri_count() > 0)
        .map(|c| &c.scene.bvh);
    let citizen_ground = crate::actors::dead_blend::SceneGroundSampler::new(
        sim,
        scene_bvh,
        crate::loco_sota::FootSurface::Stone,
        false,
    );

    let player_xz = Vec2::new(
        sim.player.x_mm as f32 * 0.001,
        sim.player.z_mm as f32 * 0.001,
    );
    let confectioner = sim.confectioner().map(|r| r.agent_idx);
    // 1. Bind all newly spawned regional citizens (`Wave1RegionalCitizenVis`, up to 132 across 31 regions)
    //    and live-swap non-principal regional citizens onto `song_citizen_72j_base.glb` (safe HM08 fallback!).
    for (ent, vis, mut tf, maybe_bio, is_lake_resident) in &mut regional_unbound_q {
        let (region_id, goal, carried_prop) =
            sim.life_sim.regional_citizens.get(vis.citizen_idx).map_or(
                (
                    0u8,
                    LiveActivityGoal::WorkingCraft,
                    jianghu_sim::CarriedPropKind::None,
                ),
                |rc| {
                    (
                        rc.region as u8,
                        rc.goal,
                        crate::wave1_render::regional_goods(rc),
                    )
                },
            );
        let dna =
            derive_dna_for_regional_citizen(seed, vis.citizen_idx, region_id, vis.archetype, goal);
        // The generated rig has a calibrated 1.72 m bind pose. Regional
        // placeholder variation still belongs to the fallback scene.
        let replacement = rig_72j_handle.as_ref().filter(|_| !is_lake_resident);
        let base = if replacement.is_some() {
            Vec3::ONE
        } else {
            tf.scale
        };
        let comp = ResidentDnaComponent::from_dna(dna, base);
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
        if let Some(rig_h) = replacement {
            // Despawn any pre-spawned legacy HM08 scene children before attaching the unified 72j scene.
            if let Ok(kids) = children_q.get(ent) {
                for kid in kids.iter() {
                    if !preserved_prop_q.get(kid).unwrap_or(false) {
                        commands.entity(kid).try_despawn();
                    }
                }
            }
            commands.entity(ent).insert((
                WorldAssetRoot(rig_h.clone()),
                LiveSong72JRigSpawned,
                Live72JGaitState::with_seed_and_load(
                    dna.dna_hash,
                    compute_72j_visible_carry_load(carried_prop, false),
                ),
            ));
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
            // Hand-to-counter contacts were fitted to the authored model.
            comp.applied_scale = Vec3::ONE;
        } else if faction.is_some() {
            comp.applied_scale = rig.fit_stature(comp.applied_scale, dna.height_mm, is_boss);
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
        let dna = preview_tier0_citizen_dna(seed, npc.idx, fac, is_boss);
        // Promotion can occur after this binding. Keep the canonical
        // rig size ready without rescaling a proxy or its children.
        let comp = ResidentDnaComponent::from_dna(dna, Vec3::ONE);
        let morph_w = CharGenMorphWeights::from_dna_and_facs(&comp.dna, &comp.facs_24);
        if is_live_72j {
            tf.scale = comp.applied_scale;
        }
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
    for (entity, weights, name) in &mut morph_q {
        if !weights.is_added() {
            continue;
        }
        let count = weights.weights().len();
        if (count == CHARGEN_MORPH_TARGET_COUNT
            || count >= FACS_24_CHANNEL_COUNT
            || resident_profile(count, name.map(Name::as_str)).is_some())
            && let Some(root) = std::iter::once(entity)
                .chain(parents.iter_ancestors(entity))
                .find(|&e| bound_q.contains(e))
        {
            arriving.insert(root);
        }
    }
    for garment in new_garments.iter().chain(
        removed_links
            .read()
            .filter(|&e| tinted_q.get(e).is_ok_and(|(t, ..)| t)),
    ) {
        if let Some(root) = std::iter::once(garment)
            .chain(parents.iter_ancestors(garment))
            .find(|&e| bound_q.contains(e))
        {
            arriving.insert(root);
        }
    }

    // Reuse the traversal and controller lists across the whole crowd.
    let mut shape_walk = Vec::new();
    let mut bodies = Vec::new();
    let mut garments = Vec::new();

    for (
        root_ent,
        mut comp,
        mut maybe_morph,
        maybe_rig,
        maybe_bio,
        (maybe_regional, maybe_traveler, maybe_npc_root),
        (maybe_tf, maybe_gtf),
        maybe_vis,
        is_near_culled,
        is_live_72j,
        has_world_asset_root,
        maybe_72j_bones,
        mut maybe_72j_gait,
    ) in &mut bound_q
    {
        if is_live_72j {
            live_72j_spawned_count += 1;
            let child_has_world_asset = children_q
                .get(root_ent)
                .is_ok_and(|kids| kids.iter().any(|kid| world_asset_q.contains(kid)));
            if !has_world_asset_root
                && !child_has_world_asset
                && let Some(ref rig_h) = rig_72j_handle
            {
                commands
                    .entity(root_ent)
                    .insert(WorldAssetRoot(rig_h.clone()));
            }
            // Wave-11 (`V1`): If a Tier-0 NPC was promoted to 72J after its old primitive fallback
            // meshes were already tinted, reset `applied_visuals` until the 72J skeleton binds so
            // every streamed 72J garment mesh receives Song mineral-dyed PBR material (zero white A-poses).
            if comp.applied_visuals && maybe_72j_bones.is_none() {
                comp.applied_visuals = false;
            }
        }
        if comp.a_pose_45.is_valid_45deg_calibration() {
            active_apose45_calibrated += 1;
        }
        let actor_world_pos =
            resolve_actor_world_pos(sim, maybe_rig, maybe_npc_root, maybe_tf, maybe_gtf);
        let dist_to_player_m =
            actor_world_pos.map_or(0.0, |p| Vec2::new(p.x, p.z).distance(player_xz));
        let is_far_actor = dist_to_player_m > ACTOR_ACTIVE_CUTOFF_M;

        // [F10] ArchViz perspective near-camera actor occlusion guard (`VIS-10`)
        if !is_far_actor && let (Some(world_pos), Some(mut vis)) = (actor_world_pos, maybe_vis) {
            let hide = cam_perspective_pos.is_some_and(|cam_p| {
                should_hide_near_perspective_actor(cam_p, world_pos, true, is_near_culled)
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

        // Resolve live seasonal / utilitarian Song attire mode (`VAR-4`) + winter cloak flag.
        let (desired_attire, has_winter_cloak) = if let Some(reg) = maybe_regional {
            sim.life_sim.regional_citizens.get(reg.citizen_idx).map_or(
                (SeasonalAttireMode::Standard, false),
                |rc| {
                    (
                        resolve_seasonal_attire_mode(
                            rc.has_winter_cloak,
                            rc.has_summer_gauze,
                            sim.life_sim.weather,
                            rc.goal,
                        ),
                        rc.has_winter_cloak,
                    )
                },
            )
        } else if let Some(agent_idx) = maybe_rig
            .map(|r| r.sim_idx)
            .or_else(|| maybe_npc_root.map(|n| n.idx))
        {
            if let Some(res) = sim.life_sim.resident_for_agent(agent_idx) {
                (
                    resolve_seasonal_attire_mode(
                        res.has_winter_cloak,
                        res.has_summer_gauze,
                        sim.life_sim.weather,
                        res.goal,
                    ),
                    res.has_winter_cloak,
                )
            } else {
                (
                    resolve_seasonal_attire_mode(
                        false,
                        false,
                        sim.life_sim.weather,
                        sim.agents.agent_activity_goal(agent_idx),
                    ),
                    false,
                )
            }
        } else if let Some(tr_vis) = maybe_traveler {
            let cold = matches!(
                sim.life_sim.weather,
                jianghu_sim::life_sim::AmbientWeather::CrispColdWind
            );
            (
                resolve_seasonal_attire_mode(
                    cold,
                    matches!(
                        sim.life_sim.weather,
                        jianghu_sim::life_sim::AmbientWeather::SummerHeat
                    ),
                    sim.life_sim.weather,
                    activity_goal_for_road_role(tr_vis.role),
                ),
                cold,
            )
        } else {
            (SeasonalAttireMode::Standard, false)
        };
        let is_hostile_bandit = maybe_npc_root.is_some_and(|n| {
            n.idx < sim.agents.tier0_count
                && jianghu_core::Faction::from_u8(sim.agents.faction[n.idx])
                    == jianghu_core::Faction::BlackwindBandit
        });

        let seller = maybe_rig.is_some_and(|r| Some(r.sim_idx) == confectioner);
        // One-time modular garment pigment + micro-PBR weave tinting + far-only GPU VisibilityRange + calibrated headgear accent
        let want_shadow_cull = if comp.shadow_culled {
            dist_to_player_m >= ACTOR_SHADOW_RESTORE_DIST_M
        } else {
            dist_to_player_m > ACTOR_SHADOW_HIDE_DIST_M
        };
        // Wait on this outfit as a unit. Tinting just the ready pieces
        // changes the alternating trim order and can leave a bare sleeve.
        // Keep the shopkeeper's named materials on their own binding path.
        let preparing = !comp.applied_visuals
            && !seller
            && weave.as_deref().is_some_and(|queue| {
                queue.preparing(
                    std::iter::once(root_ent)
                        .chain(children_q.iter_descendants(root_ent))
                        .filter_map(|entity| mat_q.get(entity).ok().map(|mat| mat.id())),
                )
            });
        if !comp.applied_visuals && !preparing {
            let mut tinted_any = false;
            let mut saw_any_tinted = false;
            let mut has_builtin_hat = false;
            let mut slot_idx = 0usize;
            let mut head_bone: Option<Entity> = None;
            let mut spine03_bone: Option<Entity> = None;
            let mut pelvis_bone: Option<Entity> = None;
            let mut clav_l_bone: Option<Entity> = None;
            let mut stack = vec![(root_ent, false, None)];
            while let Some((desc, parent_organic, parent_cloth)) = stack.pop() {
                if desc != root_ent && preserved_prop_q.get(desc).unwrap_or(false) {
                    continue;
                }
                let desc_name = name_q.get(desc).ok().map(Name::as_str);
                let cloth = if seller {
                    desc_name.and_then(Cloth::from_node).or(parent_cloth)
                } else {
                    None
                };
                if head_bone.is_none() && desc_name.is_some_and(|n| n == "Head" || n == "head") {
                    head_bone = Some(desc);
                } else if spine03_bone.is_none() && desc_name == Some("Spine03") {
                    spine03_bone = Some(desc);
                } else if pelvis_bone.is_none() && desc_name == Some("Pelvis") {
                    pelvis_bone = Some(desc);
                } else if clav_l_bone.is_none() && desc_name == Some("ClavicleL") {
                    clav_l_bone = Some(desc);
                }
                if !has_builtin_hat && desc_name.is_some_and(is_builtin_hm08_headgear_mesh_name) {
                    has_builtin_hat = true;
                }
                let is_organic =
                    parent_organic || desc_name.is_some_and(is_organic_non_garment_mesh_name);
                if let Ok(mut mesh_mat) = mat_q.get_mut(desc) {
                    // Wave-12 (`M120`): Attach far-only GPU `VisibilityRange` (`start_margin: 0..0`,
                    // `end_margin: 110..145 m`) to EVERY skinned actor mesh (both cloth & body) for
                    // ZERO near-lens Bayer stippling AND hard far culling on Horizon Odyssey!
                    commands.entity(desc).insert(actor_far_visibility_range());
                    if want_shadow_cull {
                        commands.entity(desc).insert(bevy::light::NotShadowCaster);
                    } else if comp.shadow_culled {
                        commands
                            .entity(desc)
                            .remove::<bevy::light::NotShadowCaster>();
                    }
                    let already_tinted = tinted_q.get(desc).is_ok_and(|(t, ..)| t);
                    if already_tinted {
                        saw_any_tinted = true;
                    }
                    if is_organic && let Some(mut mat) = materials.get_mut(&mesh_mat.0) {
                        // Wave-17 (`W17-3`): Refine organic skin/hair/cornea PBR in-place on the
                        // loaded textured GLB material handle (zero new StandardMaterial allocations).
                        let nm = desc_name.unwrap_or("");
                        if nm.contains("Hair") || nm.contains("Topknot") || nm.contains("Beard") {
                            mat.perceptual_roughness = mat.perceptual_roughness.min(0.48);
                            mat.reflectance = 0.44;
                            mat.metallic = 0.0;
                        } else if (nm.contains("Eye") || nm.contains("Cornea"))
                            && !nm.contains("BootEyelet")
                        {
                            mat.perceptual_roughness = 0.09;
                            mat.reflectance = 0.72;
                            mat.metallic = 0.0;
                        } else if nm.contains("Body") || nm.contains("Skin") || nm.contains("Head")
                        {
                            mat.reflectance = 0.42;
                            mat.metallic = 0.0;
                            if mat.metallic_roughness_texture.is_none() {
                                mat.perceptual_roughness =
                                    mat.perceptual_roughness.clamp(0.50, 0.56);
                            } else if mat.perceptual_roughness > 0.62
                                && mat.perceptual_roughness < 0.95
                            {
                                // 72J `SongSkinPBR` ships at `0.68`; gently refine to `0.54` warmth.
                                mat.perceptual_roughness = 0.54;
                            }
                        }
                    } else if !is_organic
                        && !already_tinted
                        && let Some(base_mat) = materials.get(&mesh_mat.0).cloned()
                    {
                        let orig_handle = mesh_mat.0.clone();
                        let is_trim = slot_idx % 2 == 1;
                        let styled = if let Some(surface) = cloth {
                            surface.dye(base_mat)
                        } else {
                            blend_seasonal_garment_material(
                                &base_mat,
                                &comp.dna,
                                &comp.wardrobe,
                                desired_attire,
                                is_trim,
                            )
                        };
                        mesh_mat.0 = cache_or_insert_styled_material(
                            styled_materials,
                            &mut materials,
                            orig_handle.id(),
                            styled,
                        );
                        commands.entity(desc).insert((
                            CharGenWardrobeTinted,
                            CharGenGarmentSlot {
                                base_mat: orig_handle,
                                is_trim,
                            },
                        ));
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
                comp.seasonal_attire = desired_attire;
                comp.shadow_culled = want_shadow_cull;
                if let Some(old_hg) = comp.headgear_entity.take() {
                    commands.entity(old_hg).try_despawn();
                }
                if let Some(old_body) = comp.kit_body_entity.take() {
                    commands.entity(old_body).try_despawn();
                }
                // Wave-24 (`W24-4`): Mount GPU-instanced 10-piece Houdini 22 modular NPC kit
                // (`actors/npc_kit.rs`) onto exact `Head` / `Spine03` / `Pelvis` bones with
                // ZERO untextured Cylinder/Cuboid primitives and ZERO per-citizen material leaks!
                let hg = comp.wardrobe.headgear_id;
                let kit_loadout = crate::actors::npc_kit::resolve_72j_npc_kit_loadout(
                    &comp.dna,
                    hg,
                    has_winter_cloak,
                    is_hostile_bandit,
                );
                if !has_builtin_hat {
                    let attach_ent = head_bone.unwrap_or(root_ent);
                    if kit_loadout.use_douli_brim {
                        let local_tf = if head_bone.is_some() {
                            fitted_headgear(hg, is_live_72j)
                        } else {
                            Transform::from_xyz(0.0, headgear_local_crown_y(&comp) + 0.04, 0.0)
                        };
                        let mut spawned_hg: Option<Entity> = None;
                        commands.entity(attach_ent).with_children(|parent| {
                            let mut hg_cmd = parent.spawn((
                                CharGenHeadgearAccent { headgear_id: hg },
                                CharGenWardrobeTinted,
                                actor_far_visibility_range(),
                                Mesh3d(npc_kit.douli_brim_mesh.clone()),
                                MeshMaterial3d(npc_kit.douli_reed_mat.clone()),
                                local_tf,
                                Visibility::Inherited,
                            ));
                            if want_shadow_cull {
                                hg_cmd.insert(bevy::light::NotShadowCaster);
                            }
                            spawned_hg = Some(hg_cmd.id());
                        });
                        comp.headgear_entity = spawned_hg;
                    } else if let Some(hg_piece) = kit_loadout.headgear
                        && let Some(scene_h) = npc_kit.scene_handle(hg_piece)
                    {
                        let local_tf = if head_bone.is_some() {
                            hg_piece.bone_local_transform()
                        } else {
                            Transform::from_xyz(0.0, headgear_local_crown_y(&comp), 0.0)
                        };
                        let mut spawned_hg: Option<Entity> = None;
                        commands.entity(attach_ent).with_children(|parent| {
                            let mut hg_cmd = parent.spawn((
                                CharGenHeadgearAccent { headgear_id: hg },
                                crate::actors::npc_kit::NpcKitAttachment { piece: hg_piece },
                                CharGenWardrobeTinted,
                                actor_far_visibility_range(),
                                WorldAssetRoot(scene_h),
                                local_tf,
                                Visibility::Inherited,
                            ));
                            if want_shadow_cull {
                                hg_cmd.insert(bevy::light::NotShadowCaster);
                            }
                            spawned_hg = Some(hg_cmd.id());
                        });
                        comp.headgear_entity = spawned_hg;
                    }
                }
                if is_live_72j
                    && let Some(body_piece) = kit_loadout.body_piece
                    && let Some(scene_h) = npc_kit.scene_handle(body_piece)
                {
                    // Wave-25 (`W25-3`): Mount `SongBanditPauldron` directly onto `ClavicleL`
                    // (falling back to `Spine03`) so left-arm motion carries the iron pauldron!
                    let body_bone = match body_piece.runtime_mount_bone_name() {
                        "ClavicleL" => clav_l_bone.or(spine03_bone),
                        "Spine03" => spine03_bone,
                        "Pelvis" => pelvis_bone,
                        "Head" => head_bone,
                        _ => spine03_bone,
                    };
                    if let Some(attach_ent) = body_bone {
                        let mut spawned_body: Option<Entity> = None;
                        commands.entity(attach_ent).with_children(|parent| {
                            let mut b_cmd = parent.spawn((
                                crate::actors::npc_kit::NpcKitAttachment { piece: body_piece },
                                CharGenWardrobeTinted,
                                actor_far_visibility_range(),
                                WorldAssetRoot(scene_h),
                                body_piece.runtime_local_transform(),
                                Visibility::Inherited,
                            ));
                            if want_shadow_cull {
                                b_cmd.insert(bevy::light::NotShadowCaster);
                            }
                            spawned_body = Some(b_cmd.id());
                        });
                        comp.kit_body_entity = spawned_body;
                    }
                }
            } else if saw_any_tinted && (!is_live_72j || maybe_72j_bones.is_some()) {
                // All meshes under this bound actor were already tinted on an earlier pass
                // (e.g. after 72J bone-bind re-check); close the `!applied_visuals` loop so
                // shadow-cull hysteresis and far-actor posing skip activate cleanly!
                comp.applied_visuals = true;
                comp.shadow_culled = want_shadow_cull;
            }
        } else if comp.applied_visuals {
            if want_shadow_cull != comp.shadow_culled {
                for desc in children_q.iter_descendants(root_ent) {
                    if preserved_prop_q.get(desc).unwrap_or(false) {
                        continue;
                    }
                    if mat_q.contains(desc) || tinted_q.get(desc).is_ok_and(|t| t.4) {
                        if want_shadow_cull {
                            commands.entity(desc).insert(bevy::light::NotShadowCaster);
                        } else {
                            commands
                                .entity(desc)
                                .remove::<bevy::light::NotShadowCaster>();
                        }
                    }
                }
                comp.shadow_culled = want_shadow_cull;
            }
            if !seller && comp.seasonal_attire != desired_attire {
                // Live seasonal attire re-tint (`VAR-4` + Wave-11 deduplicated handle swap): preserves
                // `PreservedActorPropChild` & `seller` garments while reusing cached handles.
                let mut stack = vec![root_ent];
                while let Some(desc) = stack.pop() {
                    if desc != root_ent && preserved_prop_q.get(desc).unwrap_or(false) {
                        continue;
                    }
                    if let Ok((_, Some(slot), ..)) = tinted_q.get(desc)
                        && let Ok(mut mesh_mat) = mat_q.get_mut(desc)
                        && let Some(base_mat) = materials.get(&slot.base_mat).cloned()
                    {
                        let styled = blend_seasonal_garment_material(
                            &base_mat,
                            &comp.dna,
                            &comp.wardrobe,
                            desired_attire,
                            slot.is_trim,
                        );
                        mesh_mat.0 = cache_or_insert_styled_material(
                            styled_materials,
                            &mut materials,
                            slot.base_mat.id(),
                            styled,
                        );
                    }
                    if let Ok(kids) = children_q.get(desc) {
                        stack.extend(kids.iter());
                    }
                }
                comp.seasonal_attire = desired_attire;
            }
        }

        // Wave-12 (`M120`): Skip per-frame 72-bone posing for far off-horizon actors (`> 140 m`)
        // once their visuals are bound, slashing CPU transform writes on Horizon Odyssey!
        if is_far_actor && comp.applied_visuals {
            continue;
        }

        // Bind & drive live `APoseCalibration45` + full-body displacement-integrated biomechanics
        // + 6 `LiveActivityGoal` gesture loops on `LiveSong72JRigSpawned` citizens & road travelers!
        if is_live_72j {
            let bones = if let Some(&cached) = maybe_72j_bones {
                Some(cached)
            } else {
                let mut found = Live72JBoneRig::default();
                let mut face = likeness::Face::default();
                for desc in children_q.iter_descendants(root_ent) {
                    if preserved_prop_q.get(desc).unwrap_or(false) {
                        continue;
                    }
                    if found.shape.is_none()
                        && morph_q
                            .get(desc)
                            .is_ok_and(|(_, m, _)| m.weights().len() == CHARGEN_MORPH_TARGET_COUNT)
                    {
                        found.shape = Some(desc);
                    }
                    let Ok(nm) = name_q.get(desc) else {
                        continue;
                    };
                    match nm.as_str() {
                        "Pelvis" => found.pelvis = Some(desc),
                        "Spine01" => found.spine = Some(desc),
                        "Spine02" => found.spine02 = Some(desc),
                        "Spine03" => found.spine03 = Some(desc),
                        "Neck01" => found.neck01 = Some(desc),
                        "Head" => found.head = Some(desc),
                        "ClavicleL" => found.clav_l = Some(desc),
                        "ClavicleR" => found.clav_r = Some(desc),
                        "UpperArmL" => found.arm_l = Some(desc),
                        "UpperArmR" => found.arm_r = Some(desc),
                        "ForearmL" => found.fore_l = Some(desc),
                        "ForearmR" => found.fore_r = Some(desc),
                        "WristTwistL" => found.wrist_twist_l = Some(desc),
                        "WristTwistR" => found.wrist_twist_r = Some(desc),
                        "HandL" => found.hand_l = Some(desc),
                        "HandR" => found.hand_r = Some(desc),
                        "ThighL" => found.thigh_l = Some(desc),
                        "ThighR" => found.thigh_r = Some(desc),
                        "ShinL" => found.shin_l = Some(desc),
                        "ShinR" => found.shin_r = Some(desc),
                        "AnkleL" => found.ankle_l = Some(desc),
                        "AnkleR" => found.ankle_r = Some(desc),
                        "FootBallL" => found.foot_ball_l = Some(desc),
                        "FootBallR" => found.foot_ball_r = Some(desc),
                        "SleeveDrapeL" => found.sleeve_l = Some(desc),
                        "SleeveDrapeR" => found.sleeve_r = Some(desc),
                        "RobeHemFront" => found.robe_hem_front = Some(desc),
                        "RobeHemBack" => found.robe_hem_back = Some(desc),
                        "SashTail" => found.sash = Some(desc),
                        "TopknotHair" => found.topknot_hair = Some(desc),
                        other => {
                            face.bind(desc, other);
                            if let Some(fi) =
                                SONG_72J_FINGER_BONE_NAMES.iter().position(|&s| s == other)
                            {
                                found.fingers[fi] = Some(desc);
                            }
                        }
                    }
                }
                if found.has_any_bound() {
                    for b in found
                        .all_bone_entities()
                        .into_iter()
                        .chain(found.garment_bone_entities())
                        .chain(found.fingers)
                        .flatten()
                    {
                        commands.entity(b).insert(Live72JBonePart);
                    }
                    commands.entity(root_ent).insert((found, face));
                    // Ensure newly-streamed 72J garment meshes receive Song mineral-dyed PBR tinting.
                    comp.applied_visuals = false;
                    Some(found)
                } else {
                    None
                }
            };
            if let Some(b) = bones {
                let (goal, live_load) = if let Some(reg) = maybe_regional {
                    sim.life_sim.regional_citizens.get(reg.citizen_idx).map_or(
                        (LiveActivityGoal::WorkingCraft, 0.0f32),
                        |rc| {
                            let load = compute_72j_visible_carry_load(
                                crate::wave1_render::regional_goods(rc),
                                false,
                            );
                            let is_indoors_rc =
                                sim.scene.building_containing(rc.x_mm, rc.z_mm).is_some()
                                    || sim.scene.macro_interiors.iter().any(|mi| {
                                        mi.region == rc.region
                                            && rc.x_mm >= mi.footprint_min_x_mm
                                            && rc.x_mm <= mi.footprint_max_x_mm
                                            && rc.z_mm >= mi.footprint_min_z_mm
                                            && rc.z_mm <= mi.footprint_max_z_mm
                                    });
                            let eff_goal = resolve_outdoor_safe_72j_activity_goal(
                                rc.goal,
                                is_indoors_rc,
                                is_indoors_rc,
                            );
                            (eff_goal, load)
                        },
                    )
                } else if let Some(tr_vis) = maybe_traveler {
                    let g = resolve_outdoor_safe_72j_activity_goal(
                        activity_goal_for_road_role(tr_vis.role),
                        false,
                        false,
                    );
                    let has_visible_pole = matches!(tr_vis.role, RoadRole::Peddler)
                        && children_q.get(root_ent).is_ok_and(|kids| {
                            kids.iter()
                                .any(|k| preserved_prop_q.get(k).unwrap_or(false))
                        });
                    let load = compute_72j_visible_carry_load(
                        jianghu_sim::CarriedPropKind::None,
                        has_visible_pole,
                    );
                    (g, load)
                } else if let Some(npc) = maybe_npc_root {
                    let is_fleeing_npc = npc.idx < sim.agents.tier0_count
                        && sim.agents.ai_state[npc.idx] == jianghu_sim::AI_FLEE;
                    let raw_g = if is_fleeing_npc {
                        LiveActivityGoal::Commuting
                    } else {
                        sim.agents.agent_activity_goal(npc.idx)
                    };
                    let on_bed = sim.life_sim.resident_is_sleeping_on_bed(npc.idx);
                    let is_indoors_npc =
                        npc.idx < sim.agents.tier0_count && sim.agents.agent_is_indoors(npc.idx);
                    let at_outdoor_fixture =
                        !is_indoors_npc && npc.idx < sim.agents.tier0_count && {
                            let ax = sim.agents.rel_x_mm[npc.idx];
                            let az = sim.agents.rel_z_mm[npc.idx];
                            sim.scene.props.iter().any(|pr| {
                                !pr.is_destroyed
                                    && matches!(
                                        pr.kind,
                                        jianghu_world::PropKind::BanquetTable
                                            | jianghu_world::PropKind::TeaTable
                                            | jianghu_world::PropKind::StoneWell
                                            | jianghu_world::PropKind::WaterCistern
                                            | jianghu_world::PropKind::TimberLatrineStall
                                    )
                                    && (pr.x_mm - ax).abs() <= 1_850
                                    && (pr.z_mm - az).abs() <= 1_850
                            })
                        };
                    let g = resolve_outdoor_safe_72j_activity_goal(
                        raw_g,
                        on_bed,
                        is_indoors_npc || at_outdoor_fixture,
                    );
                    let p = crate::actors::rendered_agent_prop(sim, npc.idx);
                    let load = compute_72j_visible_carry_load(p, false);
                    (g, load)
                } else {
                    (LiveActivityGoal::WorkingCraft, 0.0)
                };

                // Wave-12 (`M120`): Hide modular headgear accents while actively reclining on a bed
                // so sleepers never wear bamboo hats/scholar caps in bed (`living_17.png`).
                if let Some(hg_ent) = comp.headgear_entity
                    && let Ok(mut hg_vis) = headgear_vis_q.get_mut(hg_ent)
                {
                    let want_vis = if Song72JGestureClass::from_activity_goal(goal)
                        == Song72JGestureClass::SleepRestRecline
                    {
                        Visibility::Hidden
                    } else {
                        Visibility::Inherited
                    };
                    hg_vis.set_if_neq(want_vis);
                }

                let gait_snapshot = match maybe_72j_gait.as_deref_mut() {
                    Some(g) => {
                        g.carry_load = live_load;
                        if let Some(tf) = maybe_tf {
                            g.step_displacement(
                                Vec2::new(tf.translation.x, tf.translation.z),
                                sim.tick,
                                &comp.dna,
                            );
                        }
                        *g
                    }
                    None => {
                        let mut fresh =
                            Live72JGaitState::with_seed_and_load(comp.dna.dna_hash, live_load);
                        if let Some(tf) = maybe_tf {
                            fresh.last_xz = Some(Vec2::new(tf.translation.x, tf.translation.z));
                            fresh.last_sim_tick = sim.tick;
                        }
                        if maybe_regional.is_some_and(|v| v.last_walking) {
                            fresh.stride_envelope = 0.72;
                        }
                        commands.entity(root_ent).insert(fresh);
                        fresh
                    }
                };

                let active_sku = sku_anim.as_deref().and_then(|cache| {
                    if let Some(reg) = maybe_regional {
                        cache.active_for_outer_citizen(reg.citizen_idx, sim.tick)
                    } else if let Some(agent_idx) = maybe_npc_root
                        .map(|n| n.idx)
                        .or_else(|| maybe_rig.map(|r| r.sim_idx))
                    {
                        cache.active_for_agent(agent_idx, sim.tick)
                    } else {
                        None
                    }
                });

                let mut pose =
                    eval_full_72j_biomech_pose(&comp.a_pose_45, &comp.dna, &gait_snapshot, goal, t);

                // Wave-15 (`W15-3`): Drive every live upright 72J Citizen directly with `loco_sota`'s
                // `Citizen72JLocalPose` (3-rocker zero-skate stance pinning, 2-bone Foot-IK,
                // pelvic Lissajous, thoracic counter-rotation, relaxed arms, zero bow-legged splay!).
                let gesture_class = Song72JGestureClass::from_activity_goal(goal);
                let mut sota_72j_pose: Option<crate::loco_sota::Citizen72JLocalPose> = None;
                if gesture_class != Song72JGestureClass::SleepRestRecline
                    && let Some(tf) = maybe_tf
                {
                    let stature_scale =
                        (f32::from(comp.dna.height_mm) * 0.001 / 1.72).clamp(0.82, 1.18);
                    // `NpcRoot` faces `+X` and mounts `song_citizen_72j_base.glb` on a `+FRAC_PI_2`
                    // child (`!has_world_asset_root`), whereas `Wave1RegionalCitizenVis` /
                    // `RoadTravelerVis` attach `WorldAssetRoot` directly on root (`+Z` forward).
                    let yaw = resolve_72j_rig_world_yaw(
                        tf.rotation,
                        maybe_npc_root.is_some() && !has_world_asset_root,
                    );
                    let track = citizen_loco.entry(root_ent).or_insert_with(|| {
                        Citizen72JLocoTrack::new(stature_scale, tf.translation, yaw, sim.tick)
                    });
                    let sota = track.step_live(
                        tf.translation,
                        yaw,
                        sim.tick,
                        live_load,
                        loco_db,
                        &citizen_ground,
                    );
                    if dist_to_player_m <= 18.0
                        && let Some(ref mut bus) = step_bus
                    {
                        bus.push_steps(track.controller.drain_step_events());
                    } else {
                        let _ = track.controller.drain_step_events().count();
                    }
                    let loco_w = track.controller.gait.gait_blend.clamp(0.0, 1.0);
                    let is_active_gesture = gesture_class != Song72JGestureClass::NeutralIdle;
                    // Wave-24 (`W24-4`): Preserve 100% of stationary social/craft gestures instead
                    // of overwriting 35% back toward neutral idle, while blending smoothly on walk!
                    let upper_w = if is_active_gesture {
                        loco_w
                    } else {
                        (0.18 + 0.82 * loco_w).clamp(0.0, 1.0)
                    };
                    let mut sota_pelvis_off = sota.pelvis_offset;
                    // Wave-24 (`W24-4`): Lift the flat-ground `max(0.0)` pelvis clamp so 72J
                    // citizens express natural vertical stance weight compression while the sole-
                    // clearance guard (`>= -0.085 m` flat, full `-0.45 m` on slopes/stairs >= 3 deg)
                    // keeps feet strictly above ground!
                    if track.controller.last_sample.real_slope_deg < 3.0 {
                        sota_pelvis_off.y = sota_pelvis_off.y.max(-0.085);
                    }
                    pose.pelvis_offset = pose.pelvis_offset.lerp(sota_pelvis_off, upper_w);
                    pose.pelvis_rot = pose.pelvis_rot.slerp(sota.pelvis_rot, upper_w);
                    pose.spine01_rot = pose.spine01_rot.slerp(sota.spine01_rot, upper_w);
                    pose.spine02_rot = pose.spine02_rot.slerp(sota.spine02_rot, upper_w);
                    pose.spine03_rot = pose.spine03_rot.slerp(sota.spine03_rot, upper_w);
                    pose.neck01_rot = pose.neck01_rot.slerp(sota.neck01_rot, upper_w);
                    pose.head_rot = pose.head_rot.slerp(sota.head_rot, upper_w);
                    // Carry gestures already mix in stride motion. Feeding
                    // gait back into the hands would erase the working pose
                    // entirely at cruising speed.
                    // Wave-25 (`W25-3` + Pass-2 `P2-7`): On `NeutralIdle` and standing `GuardPatrolScan`,
                    // keep arms naturally adducted via `loco_sota` so idle market/sidewalk citizens
                    // NEVER flare out into stiff 40–45° wide A-pose arms when `loco_w -> 0`!
                    if !gesture_class.occupies_both_hands() {
                        let arm_w = if !is_active_gesture {
                            loco_w.max(0.76)
                        } else if gesture_class == Song72JGestureClass::GuardPatrolScan {
                            loco_w.max(0.45)
                        } else {
                            loco_w
                        };
                        pose.arm_l_rot = pose.arm_l_rot.slerp(sota.arm_l_rot, arm_w);
                        pose.arm_r_rot = pose.arm_r_rot.slerp(sota.arm_r_rot, arm_w);
                        pose.fore_l_rot = pose.fore_l_rot.slerp(sota.fore_l_rot, arm_w);
                        pose.fore_r_rot = pose.fore_r_rot.slerp(sota.fore_r_rot, arm_w);
                        pose.hand_l_rot = pose.hand_l_rot.slerp(sota.hand_l_rot, arm_w);
                        pose.hand_r_rot = pose.hand_r_rot.slerp(sota.hand_r_rot, arm_w);
                    }
                    // Wave-25 (`W25-3` + Pass-2 `P2-7`): Ramp torso/pelvis rotation smoothly from
                    // upright across world startup (`sim.tick <= 18`) and the first 20 post-spawn /
                    // post-teleport ticks so citizens NEVER flash a `~25°` tilt on `0.00–0.25s`!
                    if track.settle_ticks < 20 || sim.tick <= 18 {
                        let sw = if sim.tick <= 12 {
                            0.0
                        } else {
                            (f32::from(track.settle_ticks.saturating_sub(2)) / 18.0).clamp(0.0, 1.0)
                        };
                        pose.pelvis_rot = Quat::IDENTITY.slerp(pose.pelvis_rot, sw);
                        pose.spine01_rot = Quat::IDENTITY.slerp(pose.spine01_rot, sw);
                        pose.spine02_rot = Quat::IDENTITY.slerp(pose.spine02_rot, sw);
                        pose.spine03_rot = Quat::IDENTITY.slerp(pose.spine03_rot, sw);
                    }
                    pose.robe_hem_front_x = sota.robe_hem_front_x;
                    pose.robe_hem_back_x = sota.robe_hem_back_x;
                    pose.sash_x = sota.sash_x;
                    sota_72j_pose = Some(sota);

                    // Wave-24 (`W24-4`, Contract C): Emit zero-alloc 72J citizen ROM telemetry
                    // into `NpcRomTelemetryBuffer` for nearby visible citizens (`<= 32 m`).
                    if dist_to_player_m <= 32.0
                        && let Some(ref mut rom_buf) = npc_rom_buf
                    {
                        let actor_id = maybe_regional
                            .map(|r| 20_000 + r.citizen_idx as i32)
                            .or_else(|| maybe_npc_root.map(|n| n.idx as i32))
                            .unwrap_or_else(|| (comp.dna.citizen_id & 0x7FFF) as i32);
                        let mut sample = crate::loco_sota::npc_rom::sample_72j_citizen_rom(
                            sim.tick,
                            actor_id,
                            &track.controller,
                            is_active_gesture || active_sku.is_some(),
                        );
                        // Enrich with actual live blended 72J upper-body & stance excursion so
                        // stationary breathing/gesturing citizens report truthful organic ROM.
                        let (sp_y, sp_p, _) =
                            (pose.spine01_rot * pose.spine02_rot * pose.spine03_rot)
                                .to_euler(EulerRot::YXZ);
                        let (_, _, cl_z) = pose.clavicle_l_rot.to_euler(EulerRot::YXZ);
                        let (_, _, cr_z) = pose.clavicle_r_rot.to_euler(EulerRot::YXZ);
                        let (_, al_p, _) = pose.arm_l_rot.to_euler(EulerRot::YXZ);
                        let (_, ar_p, _) = pose.arm_r_rot.to_euler(EulerRot::YXZ);
                        let (_, fl_p, _) = pose.fore_l_rot.to_euler(EulerRot::YXZ);
                        let (_, fr_p, _) = pose.fore_r_rot.to_euler(EulerRot::YXZ);
                        let live_sp_p = sp_p.to_degrees();
                        let live_sp_y = sp_y.to_degrees();
                        let live_clav = cl_z.abs().max(cr_z.abs()).to_degrees();
                        let live_sh = al_p.abs().max(ar_p.abs()).to_degrees();
                        let live_el = fl_p.abs().max(fr_p.abs()).to_degrees();
                        let live_drop = (-pose.pelvis_offset.y).max(0.0);
                        if sample.spine_pitch_deg.abs() < live_sp_p.abs() {
                            sample.spine_pitch_deg = live_sp_p;
                        }
                        if sample.spine_yaw_deg.abs() < live_sp_y.abs() {
                            sample.spine_yaw_deg = live_sp_y;
                        }
                        sample.clavicle_elev_deg = sample.clavicle_elev_deg.max(live_clav);
                        sample.shoulder_exc_deg = sample.shoulder_exc_deg.max(live_sh);
                        sample.elbow_flex_deg = sample.elbow_flex_deg.max(live_el);
                        sample.pelvis_drop_m = sample.pelvis_drop_m.max(live_drop);
                        rom_buf.push_sample(sample);
                    }
                }

                // Wave `U3`: Shared 8-Pose 6-Weapon `CombatPoseLib` on live 0-clip 72J combatants!
                let combat_snap = sim.combat_physics_snapshot();
                let live_combat_duelist = maybe_npc_root.and_then(|npc| {
                    combat_snap
                        .duelists
                        .iter()
                        .take(combat_snap.active_duelist_count as usize)
                        .find(|d| d.active && d.agent_idx == npc.idx as i32)
                        .copied()
                });
                let fallback_npc_fighting = maybe_npc_root.is_some_and(|npc| {
                    npc.idx < sim.agents.tier0_count
                        && matches!(
                            sim.agents.anim_state[npc.idx],
                            jianghu_sim::ANIM_ATTACK | jianghu_sim::ANIM_GUARD
                        )
                });
                if let Some(ds) = live_combat_duelist {
                    let pk =
                        crate::actors::combat_pose::CombatPoseKind::from_guard_v2(ds.guard_stance);
                    let ph = (f32::from(ds.attack_phase_bps) / 10_000.0).clamp(0.0, 1.0);
                    let telegraph =
                        crate::actors::combat_pose::classify_telegraph_from_snapshot(&ds, ph);
                    let ov = crate::actors::combat_pose::eval_72j_martial_pose_overlay_with_intent(
                        &comp.a_pose_45,
                        ds.weapon,
                        pk,
                        ds.compound_technique,
                        telegraph,
                        ph,
                        ds.in_bind,
                    );
                    pose.pelvis_offset = pose.pelvis_offset.lerp(ov.pelvis_offset, 0.85);
                    pose.pelvis_rot = pose.pelvis_rot.slerp(ov.pelvis_rot, 0.85);
                    pose.spine01_rot = ov.spine01_rot;
                    pose.spine02_rot = ov.spine02_rot;
                    pose.spine03_rot = ov.spine03_rot;
                    pose.clavicle_l_z = ov.clavicle_l_z;
                    pose.clavicle_r_z = ov.clavicle_r_z;
                    pose.clavicle_l_rot = Quat::from_rotation_z(ov.clavicle_l_z);
                    pose.clavicle_r_rot = Quat::from_rotation_z(ov.clavicle_r_z);
                    pose.arm_l_rot = ov.arm_l_rot;
                    pose.arm_r_rot = ov.arm_r_rot;
                    pose.fore_l_rot = ov.fore_l_rot;
                    pose.fore_r_rot = ov.fore_r_rot;
                    pose.hand_l_rot = ov.hand_l_rot;
                    pose.hand_r_rot = ov.hand_r_rot;
                    pose.sleeve_l_x = ov.sleeve_l_x;
                    pose.sleeve_r_x = ov.sleeve_r_x;
                    pose.topknot_hair_x = ov.topknot_hair_x;
                } else if fallback_npc_fighting {
                    let is_guard = maybe_npc_root.is_some_and(|npc| {
                        sim.agents.anim_state[npc.idx] == jianghu_sim::ANIM_GUARD
                    });
                    let pk = if is_guard {
                        crate::actors::combat_pose::CombatPoseKind::BindYield
                    } else {
                        crate::actors::combat_pose::CombatPoseKind::CutApex
                    };
                    let ph = (t * 2.2).fract();
                    let ov = crate::actors::combat_pose::eval_72j_martial_pose_overlay(
                        &comp.a_pose_45,
                        jianghu_core::WeaponClass::Jian,
                        pk,
                        jianghu_sim::sim::CompoundTechniqueKind::None,
                        ph,
                        is_guard,
                    );
                    pose.pelvis_offset = pose.pelvis_offset.lerp(ov.pelvis_offset, 0.70);
                    pose.pelvis_rot = pose.pelvis_rot.slerp(ov.pelvis_rot, 0.70);
                    pose.spine01_rot = pose.spine01_rot.slerp(ov.spine01_rot, 0.85);
                    pose.spine02_rot = pose.spine02_rot.slerp(ov.spine02_rot, 0.85);
                    pose.spine03_rot = pose.spine03_rot.slerp(ov.spine03_rot, 0.85);
                    pose.clavicle_l_z = ov.clavicle_l_z;
                    pose.clavicle_r_z = ov.clavicle_r_z;
                    pose.clavicle_l_rot = Quat::from_rotation_z(ov.clavicle_l_z);
                    pose.clavicle_r_rot = Quat::from_rotation_z(ov.clavicle_r_z);
                    pose.arm_l_rot = ov.arm_l_rot;
                    pose.arm_r_rot = ov.arm_r_rot;
                    pose.fore_l_rot = ov.fore_l_rot;
                    pose.fore_r_rot = ov.fore_r_rot;
                    pose.hand_l_rot = ov.hand_l_rot;
                    pose.hand_r_rot = ov.hand_r_rot;
                    pose.topknot_hair_x = ov.topknot_hair_x;
                }
                // Wave-24 (`W24-4`): Feed `BattleMotionGraph` directional hit-reacts & staggers
                // directly into active 72J duelists so hits produce full-body recoil & stumble!
                if let Some(npc) = maybe_npc_root
                    && npc.idx < sim.agents.tier0_count
                    && let Some(cs) = sim.combat_style_for_agent(npc.idx)
                    && cs.hit_react.ticks_remaining > 0
                {
                    let facing_yaw = crate::actors::sim_yaw_rad(sim.agents.yaw_u16[npc.idx])
                        + std::f32::consts::FRAC_PI_2;
                    let kf = crate::actors::battle_motion::eval_hit_react_kinematics(
                        &cs.hit_react,
                        facing_yaw,
                    );
                    let hr_w = 0.85_f32;
                    pose.pelvis_offset = pose.pelvis_offset.lerp(
                        kf.pelvis_offset_char
                            .clamp(Vec3::splat(-0.32), Vec3::splat(0.18)),
                        hr_w,
                    );
                    pose.pelvis_rot = pose.pelvis_rot.slerp(
                        Quat::from_euler(
                            EulerRot::YXZ,
                            kf.pelvis_euler.y,
                            kf.pelvis_euler.x,
                            kf.pelvis_euler.z,
                        ),
                        hr_w,
                    );
                    pose.spine01_rot = pose.spine01_rot.slerp(
                        Quat::from_euler(
                            EulerRot::YXZ,
                            kf.spine_euler.y * 0.55,
                            kf.spine_euler.x * 0.55,
                            kf.spine_euler.z * 0.55,
                        ),
                        hr_w,
                    );
                    pose.spine02_rot = pose.spine02_rot.slerp(
                        Quat::from_euler(
                            EulerRot::YXZ,
                            kf.chest_euler.y * 0.65,
                            kf.chest_euler.x * 0.65,
                            kf.chest_euler.z * 0.65,
                        ),
                        hr_w,
                    );
                    pose.spine03_rot = pose.spine03_rot.slerp(
                        Quat::from_euler(
                            EulerRot::YXZ,
                            kf.chest_euler.y * 0.35,
                            kf.chest_euler.x * 0.35,
                            kf.chest_euler.z * 0.35,
                        ),
                        hr_w,
                    );
                    pose.clavicle_l_rot = pose.clavicle_l_rot.slerp(
                        Quat::from_euler(
                            EulerRot::YXZ,
                            kf.l_clavicle_euler.y,
                            kf.l_clavicle_euler.x,
                            kf.l_clavicle_euler.z,
                        ),
                        hr_w,
                    );
                    pose.clavicle_r_rot = pose.clavicle_r_rot.slerp(
                        Quat::from_euler(
                            EulerRot::YXZ,
                            kf.r_clavicle_euler.y,
                            kf.r_clavicle_euler.x,
                            kf.r_clavicle_euler.z,
                        ),
                        hr_w,
                    );
                    pose.thigh_l_pitch_x -= kf.l_foot_lift_m * 1.4;
                    pose.thigh_r_pitch_x -= kf.r_foot_lift_m * 1.4;
                    pose.shin_l_bend_x += kf.l_foot_lift_m * 2.2;
                    pose.shin_r_bend_x += kf.r_foot_lift_m * 2.2;
                }
                if let Some((sku_act, sku_prog, sku_env)) = active_sku {
                    // Wave-10 (`M118`) Per-SKU 72J upper-body kinematic blend (pelvis & legs untouched!).
                    let sp =
                        crate::sku_anim_sfx::eval_sku_72j_upper_body_pose(sku_act.anim, sku_prog);
                    let w = sku_env.clamp(0.0, 1.0);
                    pose.spine01_rot = pose
                        .spine01_rot
                        .slerp(Quat::from_rotation_x(sp.spine_x * 0.45), w);
                    pose.spine02_rot = pose.spine02_rot.slerp(
                        Quat::from_euler(EulerRot::YXZ, sp.spine_y * 0.55, sp.spine_x * 0.55, 0.0),
                        w,
                    );
                    pose.head_rot = pose.head_rot.slerp(
                        Quat::from_euler(EulerRot::YXZ, sp.head_yaw, sp.head_pitch, 0.0),
                        w,
                    );
                    pose.arm_l_rot = pose.arm_l_rot.slerp(
                        Quat::from_euler(
                            EulerRot::YXZ,
                            sp.arm_l_yxz.x,
                            sp.arm_l_yxz.y,
                            sp.arm_l_yxz.z,
                        ),
                        w,
                    );
                    pose.arm_r_rot = pose.arm_r_rot.slerp(
                        Quat::from_euler(
                            EulerRot::YXZ,
                            sp.arm_r_yxz.x,
                            sp.arm_r_yxz.y,
                            sp.arm_r_yxz.z,
                        ),
                        w,
                    );
                    pose.fore_l_rot = pose.fore_l_rot.slerp(Quat::from_rotation_x(sp.fore_l_x), w);
                    pose.fore_r_rot = pose.fore_r_rot.slerp(Quat::from_rotation_x(sp.fore_r_x), w);
                    pose.hand_l_rot = pose.hand_l_rot.slerp(
                        Quat::from_euler(
                            EulerRot::YXZ,
                            sp.hand_l_yxz.x,
                            sp.hand_l_yxz.y,
                            sp.hand_l_yxz.z,
                        ),
                        w,
                    );
                    pose.hand_r_rot = pose.hand_r_rot.slerp(
                        Quat::from_euler(
                            EulerRot::YXZ,
                            sp.hand_r_yxz.x,
                            sp.hand_r_yxz.y,
                            sp.hand_r_yxz.z,
                        ),
                        w,
                    );
                }

                if let Some(e) = b.pelvis
                    && let Ok(mut btf) = bone_tf_q.get_mut(e)
                {
                    let mut pelvis_off = pose.pelvis_offset;
                    if Song72JGestureClass::from_activity_goal(goal)
                        == Song72JGestureClass::SleepRestRecline
                        && let Some(tf) = maybe_tf
                    {
                        let local_floor_y = if let Some(reg) = maybe_regional {
                            reg.base_y
                        } else {
                            let gx = (tf.translation.x * 1_000.0) as i32;
                            let gz = (tf.translation.z * 1_000.0) as i32;
                            let gy = sim.scene.ground_height_mm(gx, gz) as f32 * 0.001;
                            if tf.translation.y >= gy + 2.8 {
                                // 2F storey floor (`~3.45..3.60 m`)
                                (tf.translation.y - 0.58)
                                    .max(gy + 3.40)
                                    .min(tf.translation.y)
                            } else {
                                gy
                            }
                        };
                        let root_above_floor = (tf.translation.y - local_floor_y).clamp(0.0, 1.2);
                        pelvis_off.y = clamp_recline_pelvis_offset_y(
                            b.pelvis_bind_pos.y,
                            root_above_floor,
                            pelvis_off.y,
                        );
                    }
                    btf.translation = b.pelvis_bind_pos + pelvis_off;
                    btf.rotation = pose.pelvis_rot;
                }
                if let Some(e) = b.spine
                    && let Ok(mut btf) = bone_tf_q.get_mut(e)
                {
                    btf.rotation = pose.spine01_rot;
                }
                if let Some(e) = b.spine02
                    && let Ok(mut btf) = bone_tf_q.get_mut(e)
                {
                    btf.rotation = pose.spine02_rot;
                }
                if let Some(e) = b.spine03
                    && let Ok(mut btf) = bone_tf_q.get_mut(e)
                {
                    btf.rotation = pose.spine03_rot;
                }
                if let Some(e) = b.neck01
                    && let Ok(mut btf) = bone_tf_q.get_mut(e)
                {
                    btf.rotation = pose.neck01_rot;
                }
                if let Some(e) = b.head
                    && let Ok(mut btf) = bone_tf_q.get_mut(e)
                {
                    btf.rotation = pose.head_rot;
                }
                if let Some(e) = b.clav_l
                    && let Ok(mut btf) = bone_tf_q.get_mut(e)
                {
                    btf.rotation = pose.clavicle_l_rot;
                }
                if let Some(e) = b.clav_r
                    && let Ok(mut btf) = bone_tf_q.get_mut(e)
                {
                    btf.rotation = pose.clavicle_r_rot;
                }
                if let Some(e) = b.arm_l
                    && let Ok(mut btf) = bone_tf_q.get_mut(e)
                {
                    btf.rotation = pose.arm_l_rot;
                }
                if let Some(e) = b.arm_r
                    && let Ok(mut btf) = bone_tf_q.get_mut(e)
                {
                    btf.rotation = pose.arm_r_rot;
                }
                if let Some(e) = b.fore_l
                    && let Ok(mut btf) = bone_tf_q.get_mut(e)
                {
                    btf.rotation = pose.fore_l_rot;
                }
                if let Some(e) = b.fore_r
                    && let Ok(mut btf) = bone_tf_q.get_mut(e)
                {
                    btf.rotation = pose.fore_r_rot;
                }
                if let Some(e) = b.hand_l
                    && let Ok(mut btf) = bone_tf_q.get_mut(e)
                {
                    btf.rotation = pose.hand_l_rot;
                }
                if let Some(e) = b.hand_r
                    && let Ok(mut btf) = bone_tf_q.get_mut(e)
                {
                    btf.rotation = pose.hand_r_rot;
                }
                // Wave-17 (`W17-3`): Drive all 30 articulated 3-phalanx finger bones on 72J
                // citizens (`Thumb/Index/Middle/Ring/Pinky 01..03` × L/R) with progressive
                // anatomical cascade curl & thumb opposition (zero heap allocs!).
                if b.bound_finger_count() > 0 {
                    let finger_rots = eval_72j_finger_rotations(
                        gait_snapshot.smoothed_speed_mps,
                        live_load,
                        gesture_class,
                        live_combat_duelist.is_some() || fallback_npc_fighting,
                        active_sku.is_some(),
                        gait_snapshot.gait_phase_rad,
                    );
                    for (slot, rot) in b.fingers.iter().zip(finger_rots) {
                        if let Some(fe) = *slot
                            && let Ok(mut btf) = bone_tf_q.get_mut(fe)
                        {
                            btf.rotation = rot;
                        }
                    }
                }
                let keep_seated_legs = gesture_class == Song72JGestureClass::SleepRestRecline
                    || (sota_72j_pose.is_none()
                        || (gait_snapshot.stride_envelope < 0.08
                            && pose.thigh_l_pitch_x.abs() > 0.45));
                if let Some(sota) = sota_72j_pose.filter(|_| !keep_seated_legs) {
                    if let Some(e) = b.clav_l
                        && let Ok(mut btf) = bone_tf_q.get_mut(e)
                    {
                        btf.rotation = btf
                            .rotation
                            .slerp(sota.clavicle_l_rot, gait_snapshot.stride_envelope);
                    }
                    if let Some(e) = b.clav_r
                        && let Ok(mut btf) = bone_tf_q.get_mut(e)
                    {
                        btf.rotation = btf
                            .rotation
                            .slerp(sota.clavicle_r_rot, gait_snapshot.stride_envelope);
                    }
                    if let Some(e) = b.thigh_l
                        && let Ok(mut btf) = bone_tf_q.get_mut(e)
                    {
                        btf.rotation = sota.thigh_l_rot;
                    }
                    if let Some(e) = b.thigh_r
                        && let Ok(mut btf) = bone_tf_q.get_mut(e)
                    {
                        btf.rotation = sota.thigh_r_rot;
                    }
                    if let Some(e) = b.shin_l
                        && let Ok(mut btf) = bone_tf_q.get_mut(e)
                    {
                        btf.rotation = sota.shin_l_rot;
                    }
                    if let Some(e) = b.shin_r
                        && let Ok(mut btf) = bone_tf_q.get_mut(e)
                    {
                        btf.rotation = sota.shin_r_rot;
                    }
                    if let Some(e) = b.ankle_l
                        && let Ok(mut btf) = bone_tf_q.get_mut(e)
                    {
                        btf.rotation = sota.ankle_l_rot;
                    }
                    if let Some(e) = b.ankle_r
                        && let Ok(mut btf) = bone_tf_q.get_mut(e)
                    {
                        btf.rotation = sota.ankle_r_rot;
                    }
                    if let Some(e) = b.foot_ball_l
                        && let Ok(mut btf) = bone_tf_q.get_mut(e)
                    {
                        btf.rotation = sota.foot_ball_l_rot;
                    }
                    if let Some(e) = b.foot_ball_r
                        && let Ok(mut btf) = bone_tf_q.get_mut(e)
                    {
                        btf.rotation = sota.foot_ball_r_rot;
                    }
                } else {
                    if let Some(e) = b.thigh_l
                        && let Ok(mut btf) = bone_tf_q.get_mut(e)
                    {
                        btf.rotation = Quat::from_rotation_x(pose.thigh_l_pitch_x);
                    }
                    if let Some(e) = b.thigh_r
                        && let Ok(mut btf) = bone_tf_q.get_mut(e)
                    {
                        btf.rotation = Quat::from_rotation_x(pose.thigh_r_pitch_x);
                    }
                    if let Some(e) = b.shin_l
                        && let Ok(mut btf) = bone_tf_q.get_mut(e)
                    {
                        btf.rotation = Quat::from_rotation_x(pose.shin_l_bend_x);
                    }
                    if let Some(e) = b.shin_r
                        && let Ok(mut btf) = bone_tf_q.get_mut(e)
                    {
                        btf.rotation = Quat::from_rotation_x(pose.shin_r_bend_x);
                    }
                    if let Some(e) = b.ankle_l
                        && let Ok(mut btf) = bone_tf_q.get_mut(e)
                    {
                        btf.rotation = Quat::from_rotation_x(pose.ankle_l_pitch_x);
                    }
                    if let Some(e) = b.ankle_r
                        && let Ok(mut btf) = bone_tf_q.get_mut(e)
                    {
                        btf.rotation = Quat::from_rotation_x(pose.ankle_r_pitch_x);
                    }
                    if let Some(e) = b.foot_ball_l
                        && let Ok(mut btf) = bone_tf_q.get_mut(e)
                    {
                        btf.rotation = Quat::from_rotation_x(pose.foot_ball_l_pitch_x);
                    }
                    if let Some(e) = b.foot_ball_r
                        && let Ok(mut btf) = bone_tf_q.get_mut(e)
                    {
                        btf.rotation = Quat::from_rotation_x(pose.foot_ball_r_pitch_x);
                    }
                }
                if let Some(e) = b.sleeve_l
                    && let Ok(mut btf) = bone_tf_q.get_mut(e)
                {
                    btf.rotation = Quat::from_rotation_x(pose.sleeve_l_x);
                }
                if let Some(e) = b.sleeve_r
                    && let Ok(mut btf) = bone_tf_q.get_mut(e)
                {
                    btf.rotation = Quat::from_rotation_x(pose.sleeve_r_x);
                }
                if let Some(e) = b.robe_hem_front
                    && let Ok(mut btf) = bone_tf_q.get_mut(e)
                {
                    btf.rotation = Quat::from_rotation_x(pose.robe_hem_front_x);
                }
                if let Some(e) = b.robe_hem_back
                    && let Ok(mut btf) = bone_tf_q.get_mut(e)
                {
                    btf.rotation = Quat::from_rotation_x(pose.robe_hem_back_x);
                }
                if let Some(e) = b.sash
                    && let Ok(mut btf) = bone_tf_q.get_mut(e)
                {
                    btf.rotation = Quat::from_rotation_x(pose.sash_x);
                }
                if let Some(e) = b.topknot_hair
                    && let Ok(mut btf) = bone_tf_q.get_mut(e)
                {
                    btf.rotation = Quat::from_rotation_x(pose.topknot_hair_x);
                    // Wave-25 (`W25-3`): Tuck built-in `TopknotHair` cleanly inside crown-enclosing
                    // caps (`SongDongpoJin`, `SongFutouWinged`, bamboo `douli`) so hair never pokes through!
                    let kit_loadout_live = crate::actors::npc_kit::resolve_72j_npc_kit_loadout(
                        &comp.dna,
                        comp.wardrobe.headgear_id,
                        has_winter_cloak,
                        is_hostile_bandit,
                    );
                    let hide_bun = kit_loadout_live.use_douli_brim
                        || kit_loadout_live
                            .headgear
                            .is_some_and(crate::actors::npc_kit::NpcKitPiece::encloses_crown);
                    btf.scale = if hide_bun {
                        Vec3::splat(0.001)
                    } else {
                        Vec3::ONE
                    };
                }
                // Wave-25 (`W25-3`): Drive dynamic anti-clipping hinge tilts & somatotype scaling on
                // modular `npc_kit` torso/pelvis attachments (`SongArtisanApron`, `SongWinterCloak`,
                // `SongMaidenBeiziShawl`, `SongMonkMalaCollar`, `SongBanditPauldron`)!
                if let Some(kit_ent) = comp.kit_body_entity
                    && let Ok((kit_att, mut ktf)) = kit_tf_q.get_mut(kit_ent)
                {
                    let fwd_thigh = (-pose.robe_hem_front_x).max(0.0);
                    let (_, al_p, _) = pose.arm_l_rot.to_euler(EulerRot::YXZ);
                    let (_, ar_p, _) = pose.arm_r_rot.to_euler(EulerRot::YXZ);
                    let arm_back = al_p.max(ar_p).max(0.0);
                    let (_, sp_p, _) =
                        (pose.spine01_rot * pose.spine02_rot).to_euler(EulerRot::YXZ);
                    let sh_scale = (f32::from(comp.dna.shoulder_bps) * 0.0001).clamp(0.88, 1.14);
                    let wa_scale = (f32::from(comp.dna.waist_bps) * 0.0001).clamp(0.88, 1.14);
                    *ktf = kit_att.piece.eval_anti_clip_hinge_transform(
                        fwd_thigh, arm_back, sp_p, sh_scale, wa_scale,
                    );
                }
            }
        }

        let active_sku_for_facs = sku_anim.as_deref().and_then(|cache| {
            if let Some(reg) = maybe_regional {
                cache.active_for_outer_citizen(reg.citizen_idx, sim.tick)
            } else if let Some(agent_idx) = maybe_npc_root
                .map(|n| n.idx)
                .or_else(|| maybe_rig.map(|r| r.sim_idx))
            {
                cache.active_for_agent(agent_idx, sim.tick)
            } else {
                None
            }
        });
        let id = comp.dna.citizen_id;
        let facs_updated =
            sample_window(&mut comp.last_window, sim.tick, id) || active_sku_for_facs.is_some();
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
            if let Some((sku_act, sku_prog, sku_env)) = active_sku_for_facs {
                crate::sku_anim_sfx::apply_sku_facs24_overlay(
                    &mut comp.facs_24,
                    sku_act.anim,
                    sku_prog,
                    sku_env,
                );
            }
        }

        // A late face needs an initial sample even while time is stopped.
        // On HM08 only the resident profile belongs to this system.
        // Each nested rig owns its own controllers.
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
            // glTF material primitives normally point to MorphWeights on
            // their parent. Collect the controllers and links in one pass
            // so traversal order cannot change whether a garment follows.
            bodies.clear();
            garments.clear();
            shape_walk.push(root_ent);
            while let Some(desc) = shape_walk.pop() {
                if desc != root_ent && residents.contains(desc) {
                    continue;
                }
                // The calibrated hat attaches to Head and needs no torso morph.
                if let Ok((true, _, link, false, _)) = tinted_q.get(desc) {
                    garments.push(match link {
                        Some(MeshMorphWeights::Reference(entity)) => Some(*entity),
                        // Static values do not follow the actor's live body.
                        Some(MeshMorphWeights::Value { .. }) => None,
                        None => Some(desc),
                    });
                }
                if let Ok((_, mut mw, name)) = morph_q.get_mut(desc) {
                    let count = mw.weights().len();
                    if count >= FACS_24_CHANNEL_COUNT {
                        apply_facs_24_to_morph_weights(&comp.facs_24, mw.weights_mut());
                    } else if count == CHARGEN_MORPH_TARGET_COUNT {
                        bodies.push(desc);
                    } else if let Some(range) = resident_profile(count, name.map(Name::as_str)) {
                        // Expressions own the first ten. The eight signed
                        // coordinates come from the same DNA as the resident's costume.
                        let face = comp.dna.face_pca.map(|v| f32::from(v.max(-127)) / 127.);
                        if mw.weights()[range.clone()] != face {
                            mw.weights_mut()[range].copy_from_slice(&face);
                        }
                    }
                }
                if let Ok(kids) = children_q.get(desc) {
                    shape_walk.extend(kids.iter());
                }
            }
            if !bodies.is_empty() {
                // A stale link, a rigid garment or a controller on a
                // different resident must not enable torso expansion.
                let rigid = garments
                    .iter()
                    .any(|source| !source.is_some_and(|e| bodies.contains(&e)));
                let guarded = guard_soma_weights_for_non_morphing_wardrobe(&cmw, rigid);
                for &entity in &bodies {
                    if let Ok((_, mut mw, _)) = morph_q.get_mut(entity) {
                        let _ = apply_chargen_morph_weights(&guarded, mw.weights_mut());
                    }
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

/// Resolves the live 72J rig's world `+Z` heading (`rad`) for `loco_sota`:
/// - `NpcRoot` faces `+X` and spawns `song_citizen_72j_base.glb` under a child rotated
///   `+FRAC_PI_2` around Y (`has_npc_root_child_quarter_turn == true`), so the rig's `+Z`
///   points along `(tf_rotation * Quat::from_rotation_y(FRAC_PI_2)) * Vec3::Z == tf_rotation * Vec3::X`.
/// - `Wave1RegionalCitizenVis` and `RoadTravelerVis` attach `WorldAssetRoot` directly on root
///   (`has_npc_root_child_quarter_turn == false`), so the rig's `+Z` points along `tf_rotation * Vec3::Z`.
#[inline]
#[must_use]
fn resolve_72j_rig_world_yaw(tf_rotation: Quat, has_npc_root_child_quarter_turn: bool) -> f32 {
    let rig_rot = if has_npc_root_child_quarter_turn {
        tf_rotation * Quat::from_rotation_y(std::f32::consts::FRAC_PI_2)
    } else {
        tf_rotation
    };
    let fwd = rig_rot * Vec3::Z;
    fwd.x.atan2(fwd.z)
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
        let mut add = |label: &'static str, width| {
            world
                .spawn((
                    ChildOf(group),
                    Name::new(label),
                    MorphWeights::new(vec![0.25; width], None).unwrap(),
                ))
                .id()
        };
        let stranger = add("costume", 18);
        let skin = add("song_scholar_su_27j_BodyMesh", 20);
        let lashes = add("song_scholar_su_27j_LashesAndBrowsMesh", 18);
        let whiskers = add("song_scholar_su_27j_SongFacialHair", 18);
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
        let read = |id| world.get::<MorphWeights>(id).unwrap().weights();
        assert_eq!(read(stranger), &[0.25; 18]);
        assert_eq!(read(lashes), read(whiskers));
        assert_eq!(&read(lashes)[..10], &[0.25; 10]);
        assert_eq!(&read(skin)[..12], &[0.25; 12]);
        assert_eq!(&read(skin)[12..], &read(lashes)[10..]);
        assert_eq!(
            &read(skin)[12..],
            &dna.face_pca.map(|x| f32::from(x) / 127.)
        );
        assert_eq!(
            world.entity(hm).get::<MorphWeights>().unwrap().weights(),
            &[0.25; 10]
        );

        // Promotion can nest a rig under an earlier resident. Once the
        // inner root has sampled, a late sibling must not retarget it.
        let next = derive_dna_for_regional_citizen(42, 17, 0, 0, LiveActivityGoal::WorkingCraft);
        assert_ne!(next.face_pca, dna.face_pca);
        let inner = world
            .spawn((
                ChildOf(group),
                ResidentDnaComponent::from_dna(next, Vec3::ONE),
            ))
            .id();
        let guard = world
            .spawn((
                ChildOf(inner),
                Name::new("song_constable_zhan_27j_BodyMesh"),
                MorphWeights::new(vec![0.; 20], None).unwrap(),
            ))
            .id();
        schedule.run(&mut world);
        world.spawn((
            ChildOf(group),
            MorphWeights::new(vec![0.; 8], None).unwrap(),
        ));
        schedule.run(&mut world);
        assert_eq!(
            &world.get::<MorphWeights>(guard).unwrap().weights()[12..],
            &next.face_pca.map(|x| f32::from(x) / 127.)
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

        for &(root, child) in &morph_children {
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

        // Bevy 0.20 loads one node controller and a referenced primitive
        // for each material. Rebind the robe on an otherwise paused actor.
        let (owner, body) = morph_children[0];
        let other = morph_children[1].1;
        let original = *world.get::<CharGenMorphWeights>(owner).unwrap();
        assert!(original.weights[1] > 0. || original.weights[2] > 0.);
        let guarded = guard_soma_weights_for_non_morphing_wardrobe(&original, true);
        world.spawn((
            CharGenWardrobeTinted,
            CharGenHeadgearAccent { headgear_id: 4 },
            ChildOf(body),
        ));
        let robe = world.spawn((CharGenWardrobeTinted, ChildOf(body))).id();
        for (binding, expected) in [
            (None, guarded),
            (Some(MeshMorphWeights::Reference(body)), original),
            (Some(MeshMorphWeights::Reference(other)), guarded),
            (
                Some(MeshMorphWeights::Value {
                    weights: vec![0.; 8],
                }),
                guarded,
            ),
            (Some(MeshMorphWeights::Reference(body)), original),
            (None, guarded),
            (Some(MeshMorphWeights::Reference(body)), original),
        ] {
            if let Some(link) = binding {
                world.entity_mut(robe).insert(link);
            } else {
                world.entity_mut(robe).remove::<MeshMorphWeights>();
            }
            schedule.run(&mut world);
            let live = world.get::<MorphWeights>(body).unwrap();
            assert_eq!(live.weights(), expected.weights);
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
            assert_eq!(fitted_headgear(idx as u8, false), tf);
            let seated = fitted_headgear(idx as u8, true);
            if matches!(
                kind,
                HeadgearKind::BambooDouli | HeadgearKind::ReedBoatmanHat
            ) {
                let lip = 1.555 + seated.transform_point(Vec3::new(0., -0.043, 0.075)).y;
                assert!((1.643..1.653).contains(&lip));
            } else {
                assert_eq!(seated, tf);
            }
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
            let proportions = compute_somatotype_scale(&dna, Vec3::ONE);
            let body_mm = [1625., 1760., 1715., 1830., 1910.][usize::from(archetype)];
            let fit = rig.fit_stature(proportions, dna.height_mm, false);
            assert!((fit.y * body_mm - f32::from(dna.height_mm)).abs() < 0.01);
            let captain = rig.fit_stature(proportions, dna.height_mm, true);
            assert!((captain.y - 1.).abs() < 1.0e-6);
            for size in [fit, captain] {
                assert!((size.x / size.z - proportions.x / proportions.z).abs() < 1.0e-6);
            }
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

    #[test]
    fn mot01_and_mot06_72j_opposite_phase_knees_zero_moonwalk_and_six_activity_gestures() {
        let dna = derive_dna_for_regional_citizen(42, 3, 14, 1, LiveActivityGoal::WorkingCraft);
        let a_pose = APoseCalibration45::for_dna(&dna);

        // 1. MOT-01: Zero displacement (stationary or wall-blocked) advances gait_phase_rad by exact 0.0
        //    (eliminating wall-clock moonwalking!) and decays stride_envelope smoothly without 1-frame snap.
        let mut gait = Live72JGaitState::with_seed_and_load(0, 0.0);
        gait.step_displacement(Vec2::new(5.0, 10.0), 1, &dna);
        for step in 1..=30u64 {
            gait.step_displacement(Vec2::new(5.0, 10.0 + step as f32 * 0.022), 1 + step, &dna);
        }
        assert!(
            gait.stride_envelope > 0.70 && gait.gait_phase_rad > 0.5,
            "walking must integrate displacement phase and raise stride envelope"
        );
        let phase_at_stop = gait.gait_phase_rad;
        let env_before_stop = gait.stride_envelope;

        // Next tick with 0.0 m displacement: phase MUST NOT move, envelope decays smoothly (C1, not 0 in 1 tick!)
        let stop_pos = gait.last_xz.unwrap();
        gait.step_displacement(stop_pos, 32, &dna);
        assert_eq!(
            gait.gait_phase_rad, phase_at_stop,
            "stationary/blocked citizen must have zero gait phase advance (zero moonwalking)"
        );
        assert!(
            gait.stride_envelope > 0.40 && gait.stride_envelope < env_before_stop,
            "C1 stop decay must be smooth, not a 1-frame snap to 0 (got {})",
            gait.stride_envelope
        );
        for step in 33..=90u64 {
            gait.step_displacement(stop_pos, step, &dna);
        }
        assert_eq!(gait.gait_phase_rad, phase_at_stop);
        assert_eq!(gait.stride_envelope, 0.0);

        // 2. Opposite-phase (+PI) knees (`ShinL` vs `ShinR`), ankles, thighs, pelvis 2w bounce & Spine02 counter-twist!
        let mut walk_gait = Live72JGaitState {
            gait_phase_rad: 0.0, // Left mid-swing forward, Right mid-stance
            stride_envelope: 1.0,
            ..Default::default()
        };
        let pose_mid_swing_l =
            eval_full_72j_biomech_pose(&a_pose, &dna, &walk_gait, LiveActivityGoal::Commuting, 1.0);
        assert!(
            pose_mid_swing_l.shin_l_bend_x > 0.50 && pose_mid_swing_l.shin_r_bend_x < 0.12,
            "Left mid-swing must flex ShinL ({:.3}) while ShinR ({:.3}) stays extended in stance",
            pose_mid_swing_l.shin_l_bend_x,
            pose_mid_swing_l.shin_r_bend_x
        );

        walk_gait.gait_phase_rad = std::f32::consts::PI; // Right mid-swing forward, Left mid-stance
        let pose_mid_swing_r =
            eval_full_72j_biomech_pose(&a_pose, &dna, &walk_gait, LiveActivityGoal::Commuting, 1.0);
        assert!(
            pose_mid_swing_r.shin_r_bend_x > 0.50 && pose_mid_swing_r.shin_l_bend_x < 0.12,
            "Right mid-swing must flex ShinR ({:.3}) while ShinL ({:.3}) stays extended in stance",
            pose_mid_swing_r.shin_r_bend_x,
            pose_mid_swing_r.shin_l_bend_x
        );

        walk_gait.gait_phase_rad = std::f32::consts::FRAC_PI_2; // Left heel-strike, Right push-off
        let pose_strike =
            eval_full_72j_biomech_pose(&a_pose, &dna, &walk_gait, LiveActivityGoal::Commuting, 1.0);
        assert!(
            pose_strike.thigh_l_pitch_x < -0.25 && pose_strike.thigh_r_pitch_x > 0.25,
            "ThighL and ThighR must swing in opposite phase"
        );
        assert!(
            pose_strike.ankle_l_pitch_x < -0.10 && pose_strike.ankle_r_pitch_x > 0.10,
            "AnkleL must dorsiflex at heel-strike while AnkleR plantarflexes at push-off"
        );
        assert!(
            pose_strike.foot_ball_r_pitch_x < -0.10,
            "FootBallR must roll during rear push-off"
        );
        assert!(
            pose_mid_swing_l.pelvis_offset.y > pose_strike.pelvis_offset.y + 0.012
                && pose_strike.pelvis_offset.y >= 0.0,
            "Pelvis 2*omega bounce must peak at mid-stance and stay >= 0.0 m"
        );
        let pelvis_yaw = pose_strike.pelvis_rot.to_euler(EulerRot::YXZ).0;
        let spine2_yaw = pose_strike.spine02_rot.to_euler(EulerRot::YXZ).0;
        assert!(
            pelvis_yaw * spine2_yaw < 0.0,
            "Spine02 ({spine2_yaw:.3}) must counter-twist opposite Pelvis ({pelvis_yaw:.3})"
        );

        // 3. MOT-06: All 6 active `LiveActivityGoal` gesture loops produce pairwise-distinct upper-body poses!
        let representative_goals = [
            LiveActivityGoal::GreetingNeighbor,  // PairedBowConverse
            LiveActivityGoal::WorkingCraft,      // ArtisanStallCraft
            LiveActivityGoal::DocksideStevedore, // StevedoreLoadCarry
            LiveActivityGoal::WhiskingTea,       // TeaWhiskSip
            LiveActivityGoal::MonasticSutra,     // MonasticPrayerClasp
            LiveActivityGoal::StreetPatrol,      // GuardPatrolScan
        ];
        let classes: std::collections::HashSet<Song72JGestureClass> = representative_goals
            .iter()
            .map(|&g| Song72JGestureClass::from_activity_goal(g))
            .collect();
        assert_eq!(
            classes.len(),
            Song72JGestureClass::ACTIVE_SIX.len(),
            "MOT-06 requires 6 distinct gesture classes"
        );
        for expected in Song72JGestureClass::ACTIVE_SIX {
            assert!(
                classes.contains(&expected),
                "Missing MOT-06 gesture class {expected:?}"
            );
        }

        let idle_gait = Live72JGaitState::default();
        let feature_vecs: Vec<[f32; 8]> = representative_goals
            .iter()
            .map(|&goal| {
                let p = eval_full_72j_biomech_pose(&a_pose, &dna, &idle_gait, goal, 0.75);
                let al = p.arm_l_rot.to_euler(EulerRot::YXZ);
                let ar = p.arm_r_rot.to_euler(EulerRot::YXZ);
                let fl = p.fore_l_rot.to_euler(EulerRot::YXZ).1;
                let fr = p.fore_r_rot.to_euler(EulerRot::YXZ).1;
                let hd = p.head_rot.to_euler(EulerRot::YXZ);
                [al.0, al.1, ar.0, ar.1, fl, fr, hd.0, hd.1]
            })
            .collect();
        for i in 0..feature_vecs.len() {
            assert!(feature_vecs[i].iter().all(|v| v.is_finite()));
            for j in (i + 1)..feature_vecs.len() {
                let dist_sq: f32 = feature_vecs[i]
                    .iter()
                    .zip(&feature_vecs[j])
                    .map(|(a, b)| (a - b) * (a - b))
                    .sum();
                assert!(
                    dist_sq.sqrt() >= 0.18,
                    "Gesture classes {:?} and {:?} are not visually distinct (dist={:.3})",
                    representative_goals[i],
                    representative_goals[j],
                    dist_sq.sqrt()
                );
            }
        }

        // 4. Live ECS check: all new 72J joints bind (`Pelvis`, `Spine02`, `Neck01`, `Head`, `AnkleL/R`,
        //    `FootBallL/R`, `RobeHemFront/Back`) and preserve Pelvis bind Y (0.90 m)!
        let mut world = character_world();
        world.insert_resource(Song72JRigSceneHandle(Handle::default()));
        let root = world
            .spawn((
                Wave1RegionalCitizenVis {
                    citizen_idx: 0,
                    archetype: 0,
                    base_y: 0.0,
                    last_x: 0.0,
                    last_z: 0.0,
                    anim_bound: false,
                    last_walking: true,
                },
                Transform::from_xyz(0.0, 0.0, 0.0),
                Visibility::Visible,
            ))
            .id();
        let mut schedule = Schedule::default();
        schedule.add_systems(sync_chargen_v2_residents);
        schedule.run(&mut world);

        let mut joint_ents = std::collections::HashMap::new();
        for name in [
            "Pelvis",
            "Spine01",
            "Spine02",
            "Neck01",
            "Head",
            "UpperArmL",
            "UpperArmR",
            "ForearmL",
            "ForearmR",
            "ThighL",
            "ThighR",
            "ShinL",
            "ShinR",
            "AnkleL",
            "AnkleR",
            "FootBallL",
            "FootBallR",
            "RobeHemFront",
            "RobeHemBack",
        ] {
            let tf = if name == "Pelvis" {
                Transform::from_xyz(0.0, 0.90, 0.0)
            } else {
                Transform::IDENTITY
            };
            let je = world.spawn((Name::new(name), tf, ChildOf(root))).id();
            joint_ents.insert(name, je);
        }
        schedule.run(&mut world);
        schedule.run(&mut world);

        let rig = world
            .entity(root)
            .get::<Live72JBoneRig>()
            .expect("Live72JBoneRig must bind");
        assert!(
            rig.pelvis.is_some()
                && rig.spine02.is_some()
                && rig.neck01.is_some()
                && rig.head.is_some()
        );
        assert!(
            rig.ankle_l.is_some()
                && rig.ankle_r.is_some()
                && rig.foot_ball_l.is_some()
                && rig.foot_ball_r.is_some()
        );
        assert!(rig.robe_hem_front.is_some() && rig.robe_hem_back.is_some());

        // Stationary check (Δs == 0): stride_envelope stays 0.0 -> relaxed symmetrical standing knees.
        let idle_env = world
            .entity(root)
            .get::<Live72JGaitState>()
            .expect("Live72JGaitState")
            .stride_envelope;
        assert!(
            idle_env <= 1e-4,
            "Stationary ECS citizen must not moonwalk (env={idle_env})"
        );

        // Now translate the bound 72J citizen forward over 4 sim steps (~1.8 m/s walk) and verify
        // positive Pelvis double-bounce (>= 0.90 m bind Y) and opposite-phase ShinL != ShinR flexion!
        let mut saw_asymmetric_knees = false;
        for step in 1..=4 {
            world.resource_mut::<crate::SimRes>().0.tick += 6;
            world
                .entity_mut(root)
                .get_mut::<Transform>()
                .unwrap()
                .translation
                .z = (step as f32) * 0.18;
            schedule.run(&mut world);

            let pelvis_y = world
                .entity(joint_ents["Pelvis"])
                .get::<Transform>()
                .unwrap()
                .translation
                .y;
            assert!(
                (0.84..=0.95).contains(&pelvis_y),
                "Pelvis must preserve 0.90 m bind height with unlocked natural bipedal loading dip & bounce (got {pelvis_y})"
            );
            let shin_l_rot = world
                .entity(joint_ents["ShinL"])
                .get::<Transform>()
                .unwrap()
                .rotation;
            let shin_r_rot = world
                .entity(joint_ents["ShinR"])
                .get::<Transform>()
                .unwrap()
                .rotation;
            if shin_l_rot.angle_between(shin_r_rot) > 0.04 {
                saw_asymmetric_knees = true;
            }
        }
        assert!(
            saw_asymmetric_knees,
            "Walking 72J citizen must drive opposite-phase ShinL != ShinR knee flexion (never symmetric pogo-knees)"
        );
    }

    #[test]
    fn w7_all_12_gesture_classes_and_32_activity_goals_produce_distinct_finite_poses_and_reclined_sleep()
     {
        let dna = derive_dna_for_regional_citizen(42, 7, 26, 2, LiveActivityGoal::WorkingCraft);
        let a_pose = APoseCalibration45::canonical();
        let idle_gait = Live72JGaitState::default();

        // 1. Exhaustive 32/32 `LiveActivityGoal` coverage -> hits all 12/12 `ACTIVE_TWELVE` gesture classes
        //    and maps `SleepingIndoors` + `InnLodging` to `SleepRestRecline` (never upright `NeutralIdle`!).
        let mut seen_classes = std::collections::HashSet::new();
        for raw in 0..LiveActivityGoal::COUNT {
            let goal = LiveActivityGoal::from_u8(raw as u8);
            let cls = Song72JGestureClass::from_activity_goal(goal);
            seen_classes.insert(cls);
        }
        for expected in Song72JGestureClass::ACTIVE_TWELVE {
            assert!(
                seen_classes.contains(&expected),
                "Wave-7 32-goal mapping missing gesture class {expected:?}"
            );
        }
        assert_eq!(
            Song72JGestureClass::from_activity_goal(LiveActivityGoal::SleepingIndoors),
            Song72JGestureClass::SleepRestRecline
        );
        assert_eq!(
            Song72JGestureClass::from_activity_goal(LiveActivityGoal::InnLodging),
            Song72JGestureClass::SleepRestRecline
        );

        // 2. Genuine reclined sleep posture check (`SleepRestRecline` must rotate Pelvis horizontal
        //    on bed height instead of standing upright!).
        let sleep_pose = eval_full_72j_biomech_pose(
            &a_pose,
            &dna,
            &idle_gait,
            LiveActivityGoal::SleepingIndoors,
            1.25,
        );
        let sleep_torso_up_y = (sleep_pose.pelvis_rot * Vec3::Y).y;
        assert!(
            sleep_torso_up_y < 0.25,
            "SleepRestRecline must genuinely recline torso horizontal (up.y={sleep_torso_up_y:.3}, expected < 0.25)"
        );
        assert!(
            sleep_pose.pelvis_offset.y < -0.20 && 0.90 + sleep_pose.pelvis_offset.y > 0.40,
            "SleepRestRecline must lower Pelvis onto mattress height (offset.y={:.3})",
            sleep_pose.pelvis_offset.y
        );

        // 3. All 12/12 `ACTIVE_TWELVE` gesture classes produce strictly finite, pairwise-distinct full-body poses!
        let representative_12: [LiveActivityGoal; 12] = [
            LiveActivityGoal::GreetingNeighbor,  // PairedBowConverse
            LiveActivityGoal::WorkingCraft,      // ArtisanStallCraft
            LiveActivityGoal::DocksideStevedore, // StevedoreLoadCarry
            LiveActivityGoal::WhiskingTea,       // TeaWhiskSip
            LiveActivityGoal::MonasticSutra,     // MonasticPrayerClasp
            LiveActivityGoal::StreetPatrol,      // GuardPatrolScan
            LiveActivityGoal::SleepingIndoors,   // SleepRestRecline
            LiveActivityGoal::MiddayDining,      // SeatedDiningEat
            LiveActivityGoal::BathingWashing,    // WashBatheFreshen
            LiveActivityGoal::ToiletryRelief,    // LatrinePrivacyUse
            LiveActivityGoal::WatchingTheater,   // TheaterCheerWatch
            LiveActivityGoal::HaulingLogistics,  // CartPushHaul
        ];
        let mut features: Vec<[f32; 14]> = Vec::with_capacity(12);
        for &goal in &representative_12 {
            let p = eval_full_72j_biomech_pose(&a_pose, &dna, &idle_gait, goal, 0.85);
            let pel = p.pelvis_rot.to_euler(EulerRot::YXZ);
            let sp = p.spine01_rot.to_euler(EulerRot::YXZ);
            let al = p.arm_l_rot.to_euler(EulerRot::YXZ);
            let ar = p.arm_r_rot.to_euler(EulerRot::YXZ);
            let fl = p.fore_l_rot.to_euler(EulerRot::YXZ).1;
            let fr = p.fore_r_rot.to_euler(EulerRot::YXZ).1;
            let hd = p.head_rot.to_euler(EulerRot::YXZ);
            let v = [
                p.pelvis_offset.y * 2.0,
                pel.1,
                sp.1,
                p.thigh_l_pitch_x,
                p.shin_l_bend_x,
                al.0,
                al.1,
                ar.0,
                ar.1,
                fl,
                fr,
                hd.0,
                hd.1,
                p.thigh_r_pitch_x,
            ];
            assert!(
                v.iter().all(|x| x.is_finite())
                    && p.pelvis_offset.is_finite()
                    && p.pelvis_rot.is_finite()
                    && p.arm_l_rot.is_finite()
                    && p.arm_r_rot.is_finite(),
                "Pose for {goal:?} must be strictly finite"
            );
            features.push(v);
        }
        for i in 0..features.len() {
            for j in (i + 1)..features.len() {
                let dist_sq: f32 = features[i]
                    .iter()
                    .zip(&features[j])
                    .map(|(a, b)| (a - b) * (a - b))
                    .sum();
                assert!(
                    dist_sq.sqrt() >= 0.22,
                    "Wave-7 gesture classes {:?} and {:?} are not visually distinct (dist={:.3})",
                    representative_12[i],
                    representative_12[j],
                    dist_sq.sqrt()
                );
            }
        }
    }

    #[test]
    fn w8_ody_v15_headband_ring_is_hollow_torus_seated_at_brow_height() {
        let mesh = build_headband_ring_mesh();
        let pos = mesh
            .attribute(Mesh::ATTRIBUTE_POSITION)
            .and_then(|a| a.as_float3())
            .expect("headband torus positions");
        assert!(!pos.is_empty());
        let mut min_r = f32::INFINITY;
        let mut max_r = 0.0f32;
        let mut sum_y = 0.0f32;
        for p in pos {
            let r = p[0].hypot(p[2]);
            min_r = min_r.min(r);
            max_r = max_r.max(r);
            sum_y += p[1];
        }
        let mean_y = sum_y / pos.len() as f32;
        assert!(
            min_r >= 0.060,
            "headband_ring must be a hollow torus with open scalp center (min_r={min_r:.4})"
        );
        assert!(
            max_r <= 0.085,
            "headband_ring outer radius must hug temples snugly (max_r={max_r:.4})"
        );
        let effective_brow_y = headgear_head_bone_offset(HeadgearKind::ArtisanKerchief).y + mean_y;
        assert!(
            (0.110..=0.122).contains(&effective_brow_y),
            "ArtisanKerchief headband must seat around brow at ~0.115 m (got {effective_brow_y:.4})"
        );
    }

    #[test]
    fn w9_all_17_gestures_40_goals_and_seasonal_attire_palettes_distinct_and_calibrated() {
        use jianghu_sim::life_sim::AmbientWeather as W;
        // 1. Exhaustive 40/40 `LiveActivityGoal` coverage -> hits all 17/17 `ACTIVE_SEVENTEEN` classes
        assert_eq!(LiveActivityGoal::COUNT, 40);
        let mut seen = std::collections::HashSet::new();
        for i in 0..LiveActivityGoal::COUNT {
            let goal = LiveActivityGoal::from_u8(i as u8);
            seen.insert(Song72JGestureClass::from_activity_goal(goal));
        }
        for expected in Song72JGestureClass::ACTIVE_SEVENTEEN {
            assert!(
                seen.contains(&expected),
                "Missing Wave-9 Song72JGestureClass {expected:?} in 40-goal mapping"
            );
        }

        // 2. All 17/17 `ACTIVE_SEVENTEEN` gesture classes produce strictly finite, pairwise-distinct poses!
        let representative_17 = [
            LiveActivityGoal::GreetingNeighbor,    // PairedBowConverse
            LiveActivityGoal::WorkingCraft,        // ArtisanStallCraft
            LiveActivityGoal::DocksideStevedore,   // StevedoreLoadCarry
            LiveActivityGoal::WhiskingTea,         // TeaWhiskSip
            LiveActivityGoal::MonasticSutra,       // MonasticPrayerClasp
            LiveActivityGoal::StreetPatrol,        // GuardPatrolScan
            LiveActivityGoal::SleepingIndoors,     // SleepRestRecline
            LiveActivityGoal::MiddayDining,        // SeatedDiningEat
            LiveActivityGoal::BathingWashing,      // WashBatheFreshen
            LiveActivityGoal::ToiletryRelief,      // LatrinePrivacyUse
            LiveActivityGoal::WatchingTheater,     // TheaterCheerWatch
            LiveActivityGoal::FetchingWater,       // CartPushHaul
            LiveActivityGoal::PlayingGoChess,      // ChessStudyPlay
            LiveActivityGoal::CalligraphyPainting, // CalligraphyBrush
            LiveActivityGoal::PlayingMusic,        // InstrumentStrum
            LiveActivityGoal::LaundryAtWell,       // LaundryScrubWell
            LiveActivityGoal::PeddlingWares,       // PeddlerRattleCall
        ];
        let dna = ResidentDNA::from_seed_with_options(
            117,
            7,
            5,
            SongSocialClass::Scholar,
            GenderPresentation::Masculine,
            34,
            jianghu_core::resident_dna::SynthesisOptions::historical_song_strict(),
        );
        let a_pose = APoseCalibration45::for_dna(&dna);
        let idle_gait = Live72JGaitState::default();
        let mut features: Vec<[f32; 14]> = Vec::with_capacity(representative_17.len());
        for &goal in &representative_17 {
            let p = eval_full_72j_biomech_pose(&a_pose, &dna, &idle_gait, goal, 0.85);
            let pel = p.pelvis_rot.to_euler(EulerRot::YXZ);
            let sp = p.spine01_rot.to_euler(EulerRot::YXZ);
            let al = p.arm_l_rot.to_euler(EulerRot::YXZ);
            let ar = p.arm_r_rot.to_euler(EulerRot::YXZ);
            let fl = p.fore_l_rot.to_euler(EulerRot::YXZ).1;
            let fr = p.fore_r_rot.to_euler(EulerRot::YXZ).1;
            let hd = p.head_rot.to_euler(EulerRot::YXZ);
            let v = [
                p.pelvis_offset.y * 2.0,
                pel.1,
                sp.1,
                p.thigh_l_pitch_x,
                p.shin_l_bend_x,
                al.0,
                al.1,
                ar.0,
                ar.1,
                fl,
                fr,
                hd.0,
                hd.1,
                p.thigh_r_pitch_x,
            ];
            assert!(
                v.iter().all(|x| x.is_finite())
                    && p.pelvis_offset.is_finite()
                    && p.pelvis_rot.is_finite()
                    && p.arm_l_rot.is_finite()
                    && p.arm_r_rot.is_finite(),
                "Pose for {goal:?} must be strictly finite"
            );
            features.push(v);
        }
        for i in 0..features.len() {
            for j in (i + 1)..features.len() {
                let dist_sq: f32 = features[i]
                    .iter()
                    .zip(&features[j])
                    .map(|(a, b)| (a - b) * (a - b))
                    .sum();
                assert!(
                    dist_sq.sqrt() >= 0.22,
                    "Wave-9 gesture classes {:?} and {:?} are not visually distinct (dist={:.3})",
                    representative_17[i],
                    representative_17[j],
                    dist_sq.sqrt()
                );
            }
        }

        // 3. VAR-4 Seasonal attire resolution & natural calibrated PBR dye blending
        assert_eq!(
            resolve_seasonal_attire_mode(
                true,
                false,
                W::CrispColdWind,
                LiveActivityGoal::Commuting
            ),
            SeasonalAttireMode::WinterCloak
        );
        assert_eq!(
            resolve_seasonal_attire_mode(false, true, W::SummerHeat, LiveActivityGoal::Commuting),
            SeasonalAttireMode::SummerGauze
        );
        assert_eq!(
            resolve_seasonal_attire_mode(
                false,
                false,
                W::ClearMild,
                LiveActivityGoal::LaundryAtWell
            ),
            SeasonalAttireMode::WorkTunic
        );
        assert_eq!(
            resolve_seasonal_attire_mode(false, false, W::ClearMild, LiveActivityGoal::Commuting),
            SeasonalAttireMode::Standard
        );

        let base = StandardMaterial {
            base_color: Color::srgb(0.62, 0.58, 0.54),
            perceptual_roughness: 0.72,
            ..default()
        };
        let wardrobe = dna.wardrobe_descriptor();
        let mat_winter = blend_seasonal_garment_material(
            &base,
            &dna,
            &wardrobe,
            SeasonalAttireMode::WinterCloak,
            false,
        );
        let mat_summer = blend_seasonal_garment_material(
            &base,
            &dna,
            &wardrobe,
            SeasonalAttireMode::SummerGauze,
            false,
        );
        let mat_work = blend_seasonal_garment_material(
            &base,
            &dna,
            &wardrobe,
            SeasonalAttireMode::WorkTunic,
            true,
        );
        assert_ne!(
            mat_winter.base_color.to_srgba(),
            mat_summer.base_color.to_srgba(),
            "WinterCloak & SummerGauze must yield visibly distinct natural Song dyes"
        );
        for mat in [&mat_winter, &mat_summer, &mat_work] {
            let c = mat.base_color.to_srgba();
            assert!((0.04..=0.94).contains(&c.red));
            assert!((0.04..=0.94).contains(&c.green));
            assert!((0.04..=0.94).contains(&c.blue));
            assert!((0.14..=0.98).contains(&mat.perceptual_roughness));
        }
    }

    #[test]
    fn w11_chargen_no_visibility_range_no_double_72j_spawn_and_idempotent_sleep_height() {
        // 1. Idempotent `SleepRestRecline` bed mattress clamp (`0.57..=0.64 m` above local floor)
        for root_above_floor in [0.0_f32, 0.25, 0.57, 0.62] {
            let off = clamp_recline_pelvis_offset_y(0.90, root_above_floor, -0.36);
            let total_pelvis_y = root_above_floor + 0.90 + off;
            assert!(
                (0.57..=0.64).contains(&total_pelvis_y),
                "reclined pelvis height must stay in 0.57..=0.64 m for root_above_floor={root_above_floor:.2} (got {total_pelvis_y:.3})"
            );
        }

        // 2. Promoted 72J `NpcRoot` with a child `WorldAssetRoot` must NEVER spawn a duplicate
        //    parent `WorldAssetRoot`, must NEVER attach GPU `VisibilityRange` dithering, and must
        //    tint its 72J garment mesh cleanly even if `applied_visuals` was already true from fallback!
        let mut world = World::new();
        let content = jianghu_core::ContentRegistry::default();
        let sim = jianghu_sim::SimWorld::new(42, 64, 8, &content);
        world.insert_resource(SimRes(sim));
        world.insert_resource(Assets::<Mesh>::default());
        let white_mat = {
            let mut mats = Assets::<StandardMaterial>::default();
            let h = mats.add(StandardMaterial {
                base_color: Color::WHITE,
                perceptual_roughness: 0.72,
                ..default()
            });
            world.insert_resource(mats);
            h
        };
        world.insert_resource(Assets::<Image>::default());
        world.insert_resource(CharGenV2Telemetry::default());
        let dummy_scene = Handle::<WorldAsset>::default();
        world.insert_resource(Song72JRigSceneHandle(dummy_scene.clone()));

        let dna = derive_dna_for_regional_citizen(42, 3, 0, 1, LiveActivityGoal::WorkingCraft);
        let mut stale_comp = ResidentDnaComponent::from_dna(dna, Vec3::ONE);
        stale_comp.applied_visuals = true; // simulates fallback already tinted before 72J swap

        let root = world
            .spawn((
                NpcRoot {
                    idx: 1,
                    is_wildling: false,
                    base_scale: 1.0,
                },
                LiveSong72JRigSpawned,
                stale_comp,
                Transform::IDENTITY,
                Visibility::Visible,
            ))
            .id();
        let child_scene = world
            .spawn((
                ChildOf(root),
                WorldAssetRoot(dummy_scene),
                Transform::from_rotation(Quat::from_rotation_y(std::f32::consts::FRAC_PI_2)),
            ))
            .id();
        let robe_mesh = world
            .spawn((
                ChildOf(child_scene),
                Name::new("SongRobeOuter"),
                MeshMaterial3d(white_mat.clone()),
            ))
            .id();
        world.spawn((
            ChildOf(child_scene),
            Name::new("Pelvis"),
            Transform::IDENTITY,
        ));

        let mut sched = Schedule::default();
        sched.add_systems(sync_chargen_v2_residents);
        sched.run(&mut world);
        sched.run(&mut world);

        assert!(
            !world.entity(root).contains::<WorldAssetRoot>(),
            "promoted 72J NpcRoot with child WorldAssetRoot must not get a duplicate parent WorldAssetRoot"
        );
        // Wave-12 (`M120`): Skinned 72J garment mesh carries far-only VisibilityRange
        // (`start_margin == 0.0..0.0` => zero near-lens Bayer dithering; `end_margin == 110..145 m`).
        let vr = world
            .entity(robe_mesh)
            .get::<VisibilityRange>()
            .expect("skinned 72J garment mesh must carry far-only VisibilityRange");
        assert_eq!(
            vr.start_margin,
            0.0..0.0,
            "skinned 72J garment mesh must have zero near-lens Bayer dithering (start_margin == 0..0)"
        );
        assert_eq!(
            vr.end_margin,
            ACTOR_FAR_VIS_START_M..ACTOR_FAR_VIS_END_M,
            "skinned 72J garment mesh must far-cull cleanly at 110..145 m"
        );
        assert!(
            world.entity(robe_mesh).contains::<CharGenWardrobeTinted>(),
            "newly arrived 72J garment mesh must be tinted even when fallback had set applied_visuals"
        );
        assert_ne!(
            world
                .entity(robe_mesh)
                .get::<MeshMaterial3d<StandardMaterial>>()
                .unwrap()
                .0,
            white_mat,
            "72J garment mesh must receive dyed Song PBR material instead of untinted white"
        );
    }

    #[test]
    fn chargen_v2_243_extreme_somatotype_fit_stress_zero_inversion_and_safe_wardrobe_clearance() {
        // Report 79 (`LWR-06`): exhaustively stress all 3^5 = 243 extreme somatotype corners
        // (`[-127, 0, +127]^5`) mapped across stature, shoulder width, waist fullness, posture
        // stoop, and age cohort!
        let levels: [i8; 3] = [-127, 0, 127];
        let base_dna =
            derive_dna_for_regional_citizen(777, 0, 0, 0, LiveActivityGoal::WorkingCraft);
        let mut tested = 0usize;

        for &s_h in &levels {
            for &s_sh in &levels {
                for &s_w in &levels {
                    for &s_st in &levels {
                        for &s_age in &levels {
                            let mut dna = base_dna;
                            dna.height_mm = match s_h {
                                -127 => 1_460,
                                0 => 1_710,
                                _ => 1_960,
                            };
                            dna.shoulder_bps = match s_sh {
                                -127 => 8_200,
                                0 => 10_200,
                                _ => 12_200,
                            };
                            dna.waist_bps = match s_w {
                                -127 => 8_000,
                                0 => 10_250,
                                _ => 12_500,
                            };
                            dna.posture_stoop_bps = match s_st {
                                -127 => -600,
                                0 => 600,
                                _ => 1_800,
                            };
                            dna.age_years = match s_age {
                                -127 => 14,
                                0 => 42,
                                _ => 88,
                            };

                            // 1. Somatotype scale must stay strictly positive, finite, non-inverted.
                            let scale = compute_somatotype_scale(&dna, Vec3::ONE);
                            assert!(
                                (scale.y * f32::from(AR7_REF_HEIGHT_MM) - f32::from(dna.height_mm))
                                    .abs()
                                    < 0.001
                            );
                            assert!(
                                scale.is_finite()
                                    && scale.x > 0.75
                                    && scale.y > 0.75
                                    && scale.z > 0.75
                                    && scale.x < 1.45
                                    && scale.y < 1.45
                                    && scale.z < 1.45,
                                "extreme ({s_h},{s_sh},{s_w},{s_st},{s_age}) scale out of bounds: {scale:?}"
                            );

                            // 2. Non-morphing wardrobe guard must zero poke-through body volume
                            //    morphs while preserving live FACS facial channels untouched!
                            let mut facs = Facs24Targets::default();
                            facs.weights_bps[16] = 6_500; // jaw_open
                            facs.weights_bps[17] = 5_000; // smile_l
                            let raw_mw = CharGenMorphWeights::from_dna_and_facs(&dna, &facs);
                            let guarded =
                                guard_soma_weights_for_non_morphing_wardrobe(&raw_mw, true);
                            assert!(guarded.is_finite_and_bounded());
                            assert_eq!(guarded.weights[1], 0.0, "shoulder_broad must clamp to 0");
                            assert_eq!(guarded.weights[2], 0.0, "waist_full must clamp to 0");
                            assert!(guarded.weights[0] <= NON_MORPHING_WARDROBE_SOMA_CAP);
                            assert!(guarded.weights[3] <= NON_MORPHING_WARDROBE_SOMA_CAP);
                            assert!((guarded.weights[7] - raw_mw.weights[7]).abs() < 1e-6);

                            // 3. Full 72J biomech + APose45 + 6-garment pose + stepped sole guard!
                            let apose = APoseCalibration45::for_dna(&dna);
                            let gait = Live72JGaitState::with_seed_and_load(dna.dna_hash, 0.35);
                            let pose = eval_full_72j_biomech_pose(
                                &apose,
                                &dna,
                                &gait,
                                LiveActivityGoal::StreetPatrol,
                                1.5,
                            );
                            assert!(
                                pose.pelvis_offset.is_finite()
                                    && pose.arm_l_rot.is_finite()
                                    && pose.arm_r_rot.is_finite()
                                    && pose.topknot_hair_x.is_finite()
                            );
                            let grounded =
                                crate::actors::footing::resolve_plaza_grounded_y_from_sample(
                                    0.0,
                                    Some(0.0),
                                );
                            assert!(
                                grounded
                                    >= crate::actors::footing::STEPPED_COURTYARD_SOLE_GUARD_M
                                        - 1e-6
                            );
                            let (min_sole_mm, max_pen_mm) =
                                audit_dna_biomech_clearance(&dna, 1.3, 4);
                            assert!(min_sole_mm >= 0.45, "sole sunk ({min_sole_mm} mm)");
                            assert!(max_pen_mm <= 0.10, "capsule clip ({max_pen_mm} mm)");
                            tested += 1;
                        }
                    }
                }
            }
        }
        assert_eq!(
            tested, 243,
            "must test all 3^5 = 243 extreme somatotype corners"
        );
    }

    #[test]
    fn w12_far_visibility_range_bed_only_recline_headgear_hide_and_shadow_cull() {
        // 1. Far-only VisibilityRange invariant: zero near-lens Bayer stipple + 110..145 m far cull.
        let vr = actor_far_visibility_range();
        assert_eq!(vr.start_margin, 0.0..0.0);
        assert_eq!(vr.end_margin, 110.0..145.0);
        assert!(vr.use_aabb);

        // 2. Bed-only SleepRestRecline gate prevents outdoor midnight floor-sleepers (`living_17.png`).
        assert_eq!(
            resolve_effective_72j_activity_goal(LiveActivityGoal::SleepingIndoors, false),
            LiveActivityGoal::Commuting
        );
        assert_eq!(
            resolve_effective_72j_activity_goal(LiveActivityGoal::InnLodging, false),
            LiveActivityGoal::Commuting
        );
        assert_eq!(
            resolve_effective_72j_activity_goal(LiveActivityGoal::SleepingIndoors, true),
            LiveActivityGoal::SleepingIndoors
        );
        assert_eq!(
            resolve_effective_72j_activity_goal(LiveActivityGoal::InnLodging, true),
            LiveActivityGoal::InnLodging
        );

        // 3. Live ECS verification: outdoor `SleepingIndoors` commuter stays upright with visible hat;
        //    snapped `InnBed` sleeper reclines & hides headgear; far (`> 140 m`) actor gets `NotShadowCaster`.
        let mut world = World::new();
        let content = jianghu_core::ContentRegistry::default();
        let mut sim = jianghu_sim::SimWorld::new(42, 64, 8, &content);
        let res_idx = sim.life_sim.residents[0].agent_idx;
        sim.life_sim.residents[0].goal = LiveActivityGoal::SleepingIndoors;
        sim.life_sim.residents[0].target_venue = jianghu_sim::life_sim::TownVenue::HousingEast;
        // Mid-commute outdoors (`wp_idx < wp_len`) behind Six Doors training dummy!
        sim.life_sim.residents[0].wp_idx = 0;
        sim.life_sim.residents[0].wp_len = 3;
        sim.agents.set_agent_activity(
            res_idx,
            LiveActivityGoal::SleepingIndoors,
            jianghu_sim::CarriedPropKind::None,
        );
        sim.player.x_mm = 20_490;
        sim.player.z_mm = -11_550;
        world.insert_resource(SimRes(sim));
        world.insert_resource(Assets::<Mesh>::default());
        let base_mat = {
            let mut mats = Assets::<StandardMaterial>::default();
            let h = mats.add(StandardMaterial::default());
            world.insert_resource(mats);
            h
        };
        world.insert_resource(Assets::<Image>::default());
        world.insert_resource(CharGenV2Telemetry::default());
        let dummy_scene = Handle::<WorldAsset>::default();
        world.insert_resource(Song72JRigSceneHandle(dummy_scene.clone()));

        let dna = derive_dna_for_regional_citizen(42, 0, 0, 0, LiveActivityGoal::SleepingIndoors);
        let mut comp = ResidentDnaComponent::from_dna(dna, Vec3::ONE);
        comp.wardrobe.headgear_id = 1; // BambooDouli accent guaranteed
        let root = world
            .spawn((
                NpcRoot {
                    idx: res_idx,
                    is_wildling: false,
                    base_scale: 1.0,
                },
                LiveSong72JRigSpawned,
                comp,
                Transform::from_xyz(18.6, 0.0, -14.2),
                Visibility::Visible,
            ))
            .id();
        let child_scene = world
            .spawn((
                ChildOf(root),
                WorldAssetRoot(dummy_scene),
                Transform::IDENTITY,
            ))
            .id();
        let robe_mesh = world
            .spawn((
                ChildOf(child_scene),
                Name::new("SongRobeOuter"),
                MeshMaterial3d(base_mat),
            ))
            .id();
        let pelvis = world
            .spawn((
                ChildOf(child_scene),
                Name::new("Pelvis"),
                Transform::from_xyz(0.0, 0.90, 0.0),
            ))
            .id();
        let head = world
            .spawn((ChildOf(child_scene), Name::new("Head"), Transform::IDENTITY))
            .id();
        let _ = head;

        let mut sched = Schedule::default();
        sched.add_systems(sync_chargen_v2_residents);
        sched.run(&mut world);
        sched.run(&mut world);

        let pelvis_outdoor = world.get::<Transform>(pelvis).unwrap();
        let (rx_out, _, _) = pelvis_outdoor.rotation.to_euler(EulerRot::XYZ);
        assert!(
            rx_out.abs() < 0.35,
            "outdoor mid-commute SleepingIndoors resident must stay upright (not supine!), got pitch={rx_out:.3}"
        );
        let hg_ent = world
            .get::<ResidentDnaComponent>(root)
            .unwrap()
            .headgear_entity
            .expect("modular headgear accent must spawn");
        assert_eq!(
            *world.get::<Visibility>(hg_ent).unwrap(),
            Visibility::Inherited,
            "standing outdoor resident must keep headgear Visibility::Inherited so parent culling hides it"
        );
        assert!(
            !world
                .entity(robe_mesh)
                .contains::<bevy::light::NotShadowCaster>(),
            "near actor (<= 55 m) must cast shadows"
        );

        // Now complete arrival onto real `InnBed` (`wp_idx >= wp_len`) -> reclines & hides headgear!
        {
            let mut s = world.resource_mut::<SimRes>();
            s.0.life_sim.residents[0].wp_idx = s.0.life_sim.residents[0].wp_len;
        }
        sched.run(&mut world);
        let pelvis_bed = world.get::<Transform>(pelvis).unwrap();
        let (rx_bed, _, _) = pelvis_bed.rotation.to_euler(EulerRot::XYZ);
        assert!(
            rx_bed < -1.10,
            "arrived InnBed sleeper must recline supine (~-1.46 rad), got pitch={rx_bed:.3}"
        );
        assert_eq!(
            *world.get::<Visibility>(hg_ent).unwrap(),
            Visibility::Hidden,
            "reclining InnBed sleeper must hide modular headgear accent"
        );

        // Move player 220 m down the Odyssey highway -> NotShadowCaster applied (`shadow_culled == true`)!
        {
            let mut s = world.resource_mut::<SimRes>();
            s.0.player.z_mm = 220_000;
        }
        sched.run(&mut world);
        assert!(
            world
                .get::<ResidentDnaComponent>(root)
                .unwrap()
                .shadow_culled,
            "actor > 58 m from player must enable shadow_culled"
        );
        assert!(
            world
                .entity(robe_mesh)
                .contains::<bevy::light::NotShadowCaster>(),
            "actor > 58 m from player must carry NotShadowCaster on garment meshes"
        );

        // Verify child `Hm08NpcRig` entities (local `Transform::ZERO` under `NpcRoot` or
        // `MountainTrialBossRoot`) resolve authoritative world XZ instead of world origin `(0, 0)`:
        // (a) Tier-0 NPC child rig standing 2 m from a player at `(250 m, -180 m)`
        // (b) Mountain Trial Grandmaster child rig (`sim_idx == usize::MAX`) at `(3400 m, 120 m, -1500 m)`
        {
            let mut s = world.resource_mut::<SimRes>();
            s.0.player.x_mm = 250_000;
            s.0.player.z_mm = -180_000;
            s.0.agents.rel_x_mm[res_idx] = 252_000;
            s.0.agents.rel_z_mm[res_idx] = -180_000;
        }
        let child_hm08_mat = world
            .resource_mut::<Assets<StandardMaterial>>()
            .add(StandardMaterial::default());
        let child_hm08 = world
            .spawn((
                Hm08NpcRig {
                    sim_idx: res_idx,
                    archetype: 2,
                    mood: 0,
                    active_clip: 0,
                    clip_time: 0.0,
                    seed_phase: 0.0,
                },
                Transform::IDENTITY,
                GlobalTransform::default(),
                Visibility::Inherited,
            ))
            .id();
        let child_hm08_mesh = world
            .spawn((
                ChildOf(child_hm08),
                Name::new("SongRobeOuter"),
                MeshMaterial3d(child_hm08_mat),
            ))
            .id();
        sched.run(&mut world);
        sched.run(&mut world);
        assert!(
            !world
                .get::<ResidentDnaComponent>(child_hm08)
                .unwrap()
                .shadow_culled,
            "child Hm08NpcRig 2 m from far player must NOT be falsely shadow-culled via local Transform::ZERO"
        );
        assert!(
            !world
                .entity(child_hm08_mesh)
                .contains::<bevy::light::NotShadowCaster>(),
            "child Hm08NpcRig 2 m from far player must keep shadows enabled"
        );

        // Mountain Trial Grandmaster (`sim_idx == usize::MAX`) at `(3400, 120, -1500)` via GlobalTransform
        {
            let mut s = world.resource_mut::<SimRes>();
            s.0.player.x_mm = 3_403_000;
            s.0.player.elevation_mm = 120_000;
            s.0.player.z_mm = -1_500_000;
        }
        let boss_mat = world
            .resource_mut::<Assets<StandardMaterial>>()
            .add(StandardMaterial::default());
        let boss_hm08 = world
            .spawn((
                Hm08NpcRig {
                    sim_idx: usize::MAX,
                    archetype: 4,
                    mood: 2,
                    active_clip: 0,
                    clip_time: 0.0,
                    seed_phase: 0.0,
                },
                Transform::IDENTITY,
                GlobalTransform::from_xyz(3400.0, 120.0, -1500.0),
                Visibility::Inherited,
            ))
            .id();
        let boss_mesh = world
            .spawn((
                ChildOf(boss_hm08),
                Name::new("SongRobeOuter"),
                MeshMaterial3d(boss_mat),
            ))
            .id();
        sched.run(&mut world);
        sched.run(&mut world);
        assert!(
            !world
                .get::<ResidentDnaComponent>(boss_hm08)
                .unwrap()
                .shadow_culled,
            "MountainTrialBoss child Hm08NpcRig 3 m from player at (3400,-1500) must NOT be falsely shadow-culled"
        );
        assert!(
            !world
                .entity(boss_mesh)
                .contains::<bevy::light::NotShadowCaster>(),
            "MountainTrialBoss child Hm08NpcRig 3 m from player must cast shadows"
        );
    }

    #[test]
    fn w13_styled_material_cache_quantizes_4level_srgb_and_5pct_roughness() {
        let mut materials = Assets::<StandardMaterial>::default();
        let base_h = materials.add(StandardMaterial::default());
        let orig_id = base_h.id();
        let mut cache = StyledMaterialCache::default();

        // Two nearly identical DNA tints within the same 4-level sRGB bin (`128..131`) & 5%
        // roughness bin (`0.79..0.81 -> bin 16`) MUST share a single deduplicated handle!
        let m1 = StandardMaterial {
            base_color: Color::srgb_u8(128, 96, 64),
            perceptual_roughness: 0.79,
            metallic: 0.0,
            reflectance: 0.20,
            ..default()
        };
        let m2 = StandardMaterial {
            base_color: Color::srgb_u8(131, 99, 67),
            perceptual_roughness: 0.81,
            metallic: 0.01,
            reflectance: 0.21,
            ..default()
        };
        // A visually distinct Song dye (`indigo` vs `ochre`) MUST receive a separate handle!
        let m3 = StandardMaterial {
            base_color: Color::srgb_u8(48, 76, 118),
            perceptual_roughness: 0.80,
            metallic: 0.0,
            reflectance: 0.20,
            ..default()
        };
        let h1 = cache_or_insert_styled_material(&mut cache, &mut materials, orig_id, m1);
        let h2 = cache_or_insert_styled_material(&mut cache, &mut materials, orig_id, m2);
        let h3 = cache_or_insert_styled_material(&mut cache, &mut materials, orig_id, m3);

        assert_eq!(
            h1.id(),
            h2.id(),
            "nearby DNA jitter within 4-level sRGB + 5% roughness bin must deduplicate"
        );
        assert_ne!(
            h1.id(),
            h3.id(),
            "distinct Song mineral pigment hues must remain separate handles"
        );
        assert_eq!(cache.len(), 2);
    }

    #[test]
    fn w15_72j_citizen_loco_sota_zero_bow_leg_splay_zero_skate_and_step_events() {
        let dna = derive_dna_for_regional_citizen(77, 5, 0, 1, LiveActivityGoal::Commuting);
        let a_pose = APoseCalibration45::for_dna(&dna);
        let gait = Live72JGaitState {
            gait_phase_rad: 0.7,
            stride_envelope: 1.0,
            ..Default::default()
        };
        let legacy_pose =
            eval_full_72j_biomech_pose(&a_pose, &dna, &gait, LiveActivityGoal::Commuting, 1.0);
        assert_eq!(
            legacy_pose.hip_abduct_z, 0.0,
            "72J citizen hip_abduct_z must be 0.0 (zero outward bow-legged splay!)"
        );

        let db = crate::loco_sota::MotionDatabase::build();
        let flat = crate::loco_sota::FlatGroundSampler::default();
        let mut track = Citizen72JLocoTrack::new(1.0, Vec3::ZERO, 0.0, 0);
        let mut pos = Vec3::ZERO;
        let mut events = Vec::new();
        for tick in 1..=180u64 {
            let ramp = (tick as f32 / 14.0).clamp(0.0, 1.0);
            pos.z += 1.38 * ramp / 60.0;
            let p72 = track.step_live(pos, 0.0, tick, 0.0, &db, &flat);
            assert!(p72.thigh_l_rot.is_normalized() && p72.thigh_r_rot.is_normalized());
            assert!(p72.shin_l_rot.is_normalized() && p72.shin_r_rot.is_normalized());
            assert!(p72.ankle_l_rot.is_normalized() && p72.ankle_r_rot.is_normalized());
            events.extend(track.controller.drain_step_events());
        }
        let rep = track.controller.build_clinical_report();
        assert!(
            rep.flat_foot_skate_mean_mm < 0.80,
            "72J citizen flat walk foot skate {:.3} mm/fr must stay < 0.80 mm/fr",
            rep.flat_foot_skate_mean_mm
        );
        assert!(
            rep.thorax_pelvis_yaw_corr < -0.75,
            "72J citizen thoracic counter-rotation {:.3} must be < -0.75",
            rep.thorax_pelvis_yaw_corr
        );
        assert_eq!(rep.joint_pops_gt45deg, 0);
        assert!(
            events.len() >= 6,
            "72J citizen walk must emit authoritative step events"
        );
    }

    #[test]
    fn w15_72j_npc_root_child_quarter_turn_aligns_forward_heading_without_crab_walk() {
        // 1. `NpcRoot` facing `+X` (`tf.rotation = IDENTITY`, child rotated `+FRAC_PI_2`) -> rig `+Z` = `+X` (`yaw = +PI/2`)
        let yaw_npc_x = resolve_72j_rig_world_yaw(Quat::IDENTITY, true);
        let fwd_npc_x = Quat::from_rotation_y(yaw_npc_x) * Vec3::Z;
        assert!(
            (fwd_npc_x - Vec3::X).length() < 1e-4,
            "NpcRoot at identity must align 72J rig +Z with world +X, got {fwd_npc_x:?}"
        );

        // 2. `NpcRoot` facing `+Z` (`sim_yaw_rad(49152) = -FRAC_PI_2`, child rotated `+FRAC_PI_2`) -> rig `+Z` = `+Z` (`yaw = 0`)
        let yaw_npc_z =
            resolve_72j_rig_world_yaw(Quat::from_rotation_y(-std::f32::consts::FRAC_PI_2), true);
        let fwd_npc_z = Quat::from_rotation_y(yaw_npc_z) * Vec3::Z;
        assert!(
            (fwd_npc_z - Vec3::Z).length() < 1e-4,
            "NpcRoot facing +Z must align 72J rig +Z with world +Z, got {fwd_npc_z:?}"
        );

        // 3. `Wave1RegionalCitizenVis` directly on root (`has_npc_root_child_quarter_turn = false`) -> rig `+Z` = `+Z`
        let yaw_reg_z = resolve_72j_rig_world_yaw(Quat::IDENTITY, false);
        let fwd_reg_z = Quat::from_rotation_y(yaw_reg_z) * Vec3::Z;
        assert!(
            (fwd_reg_z - Vec3::Z).length() < 1e-4,
            "Wave1RegionalCitizenVis at identity must keep +Z forward, got {fwd_reg_z:?}"
        );

        // 4. Drive `Citizen72JLocoTrack` walking along `+X` with `yaw_npc_x` and confirm zero sideways crab-walk!
        let db = crate::loco_sota::MotionDatabase::build();
        let flat = crate::loco_sota::FlatGroundSampler::default();
        let mut track = Citizen72JLocoTrack::new(1.0, Vec3::ZERO, yaw_npc_x, 0);
        let mut pos = Vec3::ZERO;
        for tick in 1..=140u64 {
            let ramp = (tick as f32 / 12.0).clamp(0.0, 1.0);
            pos.x += 1.38 * ramp / 60.0;
            let _ = track.step_live(pos, yaw_npc_x, tick, 0.0, &db, &flat);
        }
        let rep = track.controller.build_clinical_report();
        assert!(
            rep.flat_foot_skate_mean_mm < 0.80,
            "NpcRoot +X walk must have zero crab-walk skate (<0.80 mm/fr), got {:.3}",
            rep.flat_foot_skate_mean_mm
        );
        assert!(
            rep.thorax_pelvis_yaw_corr < -0.70,
            "NpcRoot +X walk must maintain forward thoracic counter-rotation (<-0.70), got {:.3}",
            rep.thorax_pelvis_yaw_corr
        );
    }

    #[test]
    #[allow(clippy::field_reassign_with_default)]
    fn w17_72j_all_30_finger_bones_bind_and_curl_progressively_and_fabric_pbr_contrasts() {
        // 1. All 30 finger bone names must exist verbatim in `song_citizen_72j_base.glb`.
        let glb_path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../assets/models/chargen_v2/song_citizen_72j_base.glb");
        let bytes = std::fs::read(&glb_path).expect("read song_citizen_72j_base.glb");
        let json_len = u32::from_le_bytes(bytes[12..16].try_into().unwrap()) as usize;
        let doc: serde_json::Value =
            serde_json::from_slice(&bytes[20..20 + json_len]).expect("parse 72J glTF JSON");
        let node_names: std::collections::HashSet<&str> = doc["nodes"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|n| n["name"].as_str())
            .collect();
        for &bone_name in &SONG_72J_FINGER_BONE_NAMES {
            assert!(
                node_names.contains(bone_name),
                "song_citizen_72j_base.glb missing expected finger bone {bone_name}"
            );
        }

        // 2. Verify progressive anatomical cascade curl (`Index < Middle < Ring < Pinky`) across
        //    all 30 bones, tightening cleanly from idle -> sprint -> combat, with thumb opposition!
        let idle = eval_72j_finger_rotations(
            0.0,
            0.0,
            Song72JGestureClass::NeutralIdle,
            false,
            false,
            0.0,
        );
        let sprint = eval_72j_finger_rotations(
            5.2,
            0.0,
            Song72JGestureClass::NeutralIdle,
            false,
            false,
            0.0,
        );
        let combat =
            eval_72j_finger_rotations(1.5, 0.0, Song72JGestureClass::NeutralIdle, true, false, 0.0);
        for (i, rot) in idle.iter().enumerate() {
            assert!(rot.is_finite(), "finger {i} non-finite");
            assert!(
                rot.angle_between(Quat::IDENTITY).to_degrees() >= 4.0,
                "finger {i} ({}) must visibly curl (never flat splayed 0°)",
                SONG_72J_FINGER_BONE_NAMES[i]
            );
        }
        // Left MCP cascade: Index(3) < Middle(6) < Ring(9) < Pinky(12).
        let ang = |q: Quat| q.angle_between(Quat::IDENTITY);
        assert!(
            ang(idle[3]) < ang(idle[6])
                && ang(idle[6]) < ang(idle[9])
                && ang(idle[9]) < ang(idle[12])
        );
        // Right MCP mirrors Left cleanly.
        assert!((ang(idle[3]) - ang(idle[18])).abs() < 1e-4);
        assert!((ang(idle[12]) - ang(idle[27])).abs() < 1e-4);
        // Sprint & combat tighten curl smoothly over idle.
        assert!(ang(sprint[6]) > ang(idle[6]) && ang(combat[6]) > ang(sprint[6]));

        // 3. Verify ECS `sync_chargen_v2_residents` binds ALL 30 finger bones onto `Live72JBoneRig`
        //    and writes non-identity curled rotations to every single finger entity!
        let mut world = character_world();
        let citizen = world
            .spawn((
                Transform::from_xyz(0.0, 0.0, 7.0),
                crate::wave1_render::Wave1RegionalCitizenVis {
                    citizen_idx: 0,
                    archetype: 0,
                    base_y: 0.0,
                    last_x: 0.0,
                    last_z: 7.0,
                    anim_bound: false,
                    last_walking: false,
                },
                LiveSong72JRigSpawned,
            ))
            .id();
        let mut finger_ents = Vec::with_capacity(30);
        for &nm in &["Pelvis", "HandL", "HandR"] {
            world.spawn((Name::new(nm), Transform::IDENTITY, ChildOf(citizen)));
        }
        for &fnm in &SONG_72J_FINGER_BONE_NAMES {
            let fe = world
                .spawn((Name::new(fnm), Transform::IDENTITY, ChildOf(citizen)))
                .id();
            finger_ents.push(fe);
        }
        let mut schedule = Schedule::default();
        schedule.add_systems(sync_chargen_v2_residents);
        // Run 1 attaches CharGenResidentV2; Run 2 binds Live72JBoneRig + Live72JBonePart; Run 3 poses all 30 fingers.
        schedule.run(&mut world);
        schedule.run(&mut world);
        schedule.run(&mut world);

        let rig = world
            .get::<Live72JBoneRig>(citizen)
            .expect("Live72JBoneRig bound");
        assert_eq!(
            rig.bound_finger_count(),
            30,
            "all 30 articulated 72J finger bones must bind on Live72JBoneRig"
        );
        for (i, &fe) in finger_ents.iter().enumerate() {
            let rot = world.get::<Transform>(fe).unwrap().rotation;
            assert!(
                rot.angle_between(Quat::IDENTITY).to_degrees() >= 4.0,
                "live 72J finger {} must be posed by sync_chargen_v2_residents",
                SONG_72J_FINGER_BONE_NAMES[i]
            );
        }

        // 4. Verify silk vs hemp/cotton fabric PBR contrast (`W17-3` character quality).
        let mut base = StandardMaterial::default();
        base.perceptual_roughness = 0.72;
        let mut silk_w = ResidentDNA::derive(
            7,
            0,
            1,
            jianghu_core::resident_dna::SongSocialClass::Scholar,
            jianghu_core::resident_dna::GenderPresentation::Masculine,
            28,
        )
        .wardrobe_descriptor();
        silk_w.fabric_weave = jianghu_core::resident_dna::SongFabricWeave::RawSilkLing;
        let mut hemp_w = silk_w;
        hemp_w.fabric_weave = jianghu_core::resident_dna::SongFabricWeave::HempHomespun;
        let silk_m = blend_garment_material(&base, &silk_w, false);
        let hemp_m = blend_garment_material(&base, &hemp_w, false);
        assert!(
            silk_m.perceptual_roughness + 0.20 < hemp_m.perceptual_roughness
                && silk_m.reflectance > hemp_m.reflectance + 0.12,
            "Song silk must contrast cleanly against matte hemp (silk r={:.2}/rf={:.2}, hemp r={:.2}/rf={:.2})",
            silk_m.perceptual_roughness,
            silk_m.reflectance,
            hemp_m.perceptual_roughness,
            hemp_m.reflectance,
        );
    }

    #[test]
    fn w18_72j_citizen_hysteresis_and_visible_prop_carry_load_gating() {
        // 1. Visible-prop `carry_load` gating: empty-handed NPCs MUST stay at `0.0` (zero
        //    invisible-shopping-cart arms!); visibly carried props return `0.65`.
        assert_eq!(
            compute_72j_visible_carry_load(jianghu_sim::CarriedPropKind::None, false),
            0.0
        );
        assert!(
            (compute_72j_visible_carry_load(jianghu_sim::CarriedPropKind::MarketBasket, false)
                - 0.65)
                .abs()
                < 1e-5
        );
        assert!(
            (compute_72j_visible_carry_load(jianghu_sim::CarriedPropKind::None, true) - 0.65).abs()
                < 1e-5
        );

        // 2. Walk <-> Jog boundary jitter (`2.45 <-> 2.75 m/s`) MUST produce 0 intent flickers!
        let db = crate::loco_sota::MotionDatabase::build();
        let flat = crate::loco_sota::FlatGroundSampler::default();
        let mut track = Citizen72JLocoTrack::new(1.0, Vec3::ZERO, 0.0, 0);
        let mut pos = Vec3::ZERO;
        // Ramp cleanly into Walk (`1.8 m/s`)
        for tick in 1..=20u64 {
            pos.z += 1.8 / 60.0;
            let _ = track.step_live(pos, 0.0, tick, 0.0, &db, &flat);
        }
        assert_eq!(track.last_intent, crate::loco_sota::LocoIntent::Walk);
        // Oscillate speed across old `2.65` boundary (`2.45 <-> 2.75 m/s`): deadband `[2.25, 2.85]`
        // keeps `Walk` rock-steady with 0 Walk <-> Jog flickers!
        let mut transitions = 0u32;
        let mut prev = track.last_intent;
        for tick in 21..=80u64 {
            let spd = if (tick % 4) < 2 { 2.75 } else { 2.45 };
            pos.z += spd / 60.0;
            let _ = track.step_live(pos, 0.0, tick, 0.0, &db, &flat);
            if track.last_intent != prev {
                transitions += 1;
                prev = track.last_intent;
            }
        }
        assert_eq!(
            transitions, 0,
            "Walk <-> Jog boundary jitter (2.45..2.75 m/s) must produce 0 gait flickers!"
        );
    }

    #[test]
    fn w24_72j_expressive_rom_clavicles_gestures_and_flat_pelvis_unlock() {
        let dna = ResidentDNA::from_seed_with_options(
            42,
            7,
            0,
            jianghu_core::resident_dna::SongSocialClass::Scholar,
            jianghu_core::resident_dna::GenderPresentation::Masculine,
            29,
            jianghu_core::resident_dna::SynthesisOptions::historical_song_strict(),
        );
        let a_pose = APoseCalibration45::canonical();
        let idle_gait = Live72JGaitState::default();

        // 1. Verify full 3-axis clavicles (`clavicle_l_rot` / `clavicle_r_rot`) & organic idle
        //    breathing/weight-shift vitality (`NeutralIdle` non-mannequin micro-sway).
        let mut spine_y_samples = Vec::new();
        let mut max_clav_deg = 0.0f32;
        for step in 0..60u32 {
            let t = step as f32 * 0.10;
            let p = eval_full_72j_biomech_pose(
                &a_pose,
                &dna,
                &idle_gait,
                LiveActivityGoal::Commuting,
                t,
            );
            assert!(p.clavicle_l_rot.is_finite() && p.clavicle_r_rot.is_finite());
            max_clav_deg = max_clav_deg
                .max(p.clavicle_l_rot.angle_between(Quat::IDENTITY).to_degrees())
                .max(p.clavicle_r_rot.angle_between(Quat::IDENTITY).to_degrees());
            let (yaw, _, _) = p.spine02_rot.to_euler(EulerRot::YXZ);
            spine_y_samples.push(yaw.to_degrees());
        }
        let mean_y = spine_y_samples.iter().sum::<f32>() / spine_y_samples.len() as f32;
        let var_y = spine_y_samples
            .iter()
            .map(|v| (v - mean_y) * (v - mean_y))
            .sum::<f32>()
            / spine_y_samples.len() as f32;
        assert!(
            var_y.sqrt() >= 0.35,
            "NeutralIdle organic spine yaw vitality std must be >= 0.35 deg, got {:.3}",
            var_y.sqrt()
        );
        assert!(
            max_clav_deg >= 2.0,
            "3-axis 72J clavicles must articulate cleanly during idle/gestures (max={max_clav_deg:.2} deg)"
        );

        // 2. Verify amplified `PairedBowConverse` & `ArtisanStallCraft` gestures produce rich
        //    spine & upper-arm ROM while `SleepRestRecline` stays safely preserved.
        let mut max_bow_spine_deg = 0.0f32;
        let mut max_craft_arm_deg = 0.0f32;
        for step in 0..32u32 {
            let t = step as f32 * 0.12;
            let bow = eval_full_72j_biomech_pose(
                &a_pose,
                &dna,
                &idle_gait,
                LiveActivityGoal::GreetingNeighbor,
                t,
            );
            let craft = eval_full_72j_biomech_pose(
                &a_pose,
                &dna,
                &idle_gait,
                LiveActivityGoal::WorkingCraft,
                t,
            );
            let bow_total = bow.spine01_rot.angle_between(Quat::IDENTITY).to_degrees()
                + bow.spine02_rot.angle_between(Quat::IDENTITY).to_degrees()
                + bow.spine03_rot.angle_between(Quat::IDENTITY).to_degrees();
            max_bow_spine_deg = max_bow_spine_deg.max(bow_total);
            max_craft_arm_deg = max_craft_arm_deg
                .max(craft.arm_r_rot.angle_between(Quat::IDENTITY).to_degrees())
                .max(craft.arm_l_rot.angle_between(Quat::IDENTITY).to_degrees());
        }
        assert!(
            max_bow_spine_deg >= 18.0 && max_craft_arm_deg >= 28.0,
            "Amplified 72J gestures must yield expressive torso/arm ROM (bow={max_bow_spine_deg:.1}°, craft={max_craft_arm_deg:.1}°)"
        );
        let recline = eval_full_72j_biomech_pose(
            &a_pose,
            &dna,
            &idle_gait,
            LiveActivityGoal::SleepingIndoors,
            1.2,
        );
        assert!(
            recline
                .pelvis_rot
                .angle_between(Quat::IDENTITY)
                .to_degrees()
                >= 80.0,
            "SleepRestRecline supine posture must stay preserved"
        );
    }

    #[test]
    fn w25_72j_idle_arm_adduction_teleport_settle_and_citizen_class_diversity() {
        let dna = ResidentDNA::from_seed_with_options(
            42,
            7,
            0,
            SongSocialClass::Scholar,
            GenderPresentation::Masculine,
            30,
            jianghu_core::resident_dna::SynthesisOptions::historical_song_strict(),
        );
        let a_pose = APoseCalibration45::canonical();
        let idle_gait = Live72JGaitState::default();
        let pose =
            eval_full_72j_biomech_pose(&a_pose, &dna, &idle_gait, LiveActivityGoal::Commuting, 0.5);
        // 1. Relaxed idle arm adduction (`>= 0.70` of 45° A-pose) drops arm down near side (`> 26°` adduction)
        let arm_l_deg = pose.arm_l_rot.angle_between(Quat::IDENTITY).to_degrees();
        let arm_r_deg = pose.arm_r_rot.angle_between(Quat::IDENTITY).to_degrees();
        assert!(
            arm_l_deg >= 26.0 && arm_r_deg >= 26.0,
            "72J idle arms must adduct past stiff A-pose (L={arm_l_deg:.1}°, R={arm_r_deg:.1}°)"
        );

        // 2. Teleport/yaw-snap settle damping suppresses startup tilt (`npc_rom` frames 0..12)
        let db = crate::loco_sota::MotionDatabase::build();
        let flat = crate::loco_sota::FlatGroundSampler::default();
        let mut track = Citizen72JLocoTrack::new(1.0, Vec3::ZERO, 0.0, 0);
        let _ = track.step_live(Vec3::ZERO, 0.0, 1, 0.0, &db, &flat);
        // Simulate showcase stage teleport (`> 2.0 m` jump + yaw snap)
        let after_tp = track.step_live(Vec3::new(12.0, 0.0, 7.4), 1.57, 2, 0.0, &db, &flat);
        assert!(
            track.settle_ticks <= 2,
            "teleport/yaw snap must reset settle_ticks to damp 25° startup tilt, got {}",
            track.settle_ticks
        );
        let spine_tilt_deg = after_tp
            .spine01_rot
            .angle_between(Quat::IDENTITY)
            .to_degrees()
            + after_tp
                .spine02_rot
                .angle_between(Quat::IDENTITY)
                .to_degrees();
        assert!(
            spine_tilt_deg < 4.5,
            "post-teleport startup spine tilt must stay damped < 4.5°, got {spine_tilt_deg:.2}°"
        );

        // 3. `tier0_citizen_social_class` spans all 7 Song social classes across civilian slots
        let mut classes = std::collections::BTreeSet::new();
        for idx in 48..96 {
            classes.insert(tier0_citizen_social_class(Faction::Civilian, false, idx, 42) as u8);
        }
        assert_eq!(
            classes.len(),
            7,
            "Qinghe 72J civilians must span all 7 Song social classes instead of uniform Artisan clones"
        );
    }

    #[test]
    fn w25p2_72j_standing_market_adduction_startup_upright_and_outdoor_street_sink_guard() {
        let dna = ResidentDNA::from_seed_with_options(
            42,
            19,
            0,
            SongSocialClass::Merchant,
            GenderPresentation::Masculine,
            34,
            jianghu_core::resident_dna::SynthesisOptions::historical_song_strict(),
        );
        let a_pose = APoseCalibration45::canonical();
        let idle_gait = Live72JGaitState::default();

        // 1. Standing market watchman (`StreetPatrol` -> `GuardPatrolScan`) & neutral idle
        //    must both adduct arms cleanly past stiff 45° A-pose (`>= 24°` shoulder adduction).
        for goal in [LiveActivityGoal::Commuting, LiveActivityGoal::StreetPatrol] {
            let pose = eval_full_72j_biomech_pose(&a_pose, &dna, &idle_gait, goal, 0.8);
            let arm_l_deg = pose.arm_l_rot.angle_between(Quat::IDENTITY).to_degrees();
            let arm_r_deg = pose.arm_r_rot.angle_between(Quat::IDENTITY).to_degrees();
            assert!(
                arm_l_deg >= 24.0 && arm_r_deg >= 24.0,
                "P2-7: standing {goal:?} arms must adduct past 45° A-pose (L={arm_l_deg:.1}°, R={arm_r_deg:.1}°)"
            );
        }

        // 2. Startup yaw slew (`0.25 rad/tick` over frames 0..15) stays strictly upright (< 4° tilt)
        let db = crate::loco_sota::MotionDatabase::build();
        let flat = crate::loco_sota::FlatGroundSampler::default();
        let mut track = Citizen72JLocoTrack::new(1.0, Vec3::ZERO, 0.0, 0);
        for tick in 1..=15u64 {
            let pose = track.step_live(Vec3::ZERO, tick as f32 * 0.25, tick, 0.0, &db, &flat);
            let tilt_deg = pose.pelvis_rot.angle_between(Quat::IDENTITY).to_degrees()
                + pose.spine01_rot.angle_between(Quat::IDENTITY).to_degrees();
            assert!(
                tilt_deg < 4.5,
                "P2-7: startup tick {tick} yaw slew must not cause 25° tilt, got {tilt_deg:.2}°"
            );
        }

        // 3. `P2-3`: Outdoor street citizens away from tables/wells/latrines must NEVER enter
        //    floor-sinking seated/kneeling/squatting postures (`pelvis_offset.y >= -0.05 m`)!
        for raw in [
            LiveActivityGoal::DawnBreakfast,
            LiveActivityGoal::MiddayDining,
            LiveActivityGoal::ToiletryRelief,
        ] {
            let safe_outdoor = resolve_outdoor_safe_72j_activity_goal(raw, false, false);
            let pose = eval_full_72j_biomech_pose(&a_pose, &dna, &idle_gait, safe_outdoor, 0.5);
            assert!(
                pose.pelvis_offset.y >= -0.05,
                "P2-3: outdoor street {raw:?} -> {safe_outdoor:?} must stay standing upright (pelvis_y={:.3} m)",
                pose.pelvis_offset.y
            );
            // Indoors / at real fixture preserves authentic seated posture!
            let indoor = resolve_outdoor_safe_72j_activity_goal(raw, false, true);
            assert_eq!(indoor, raw);
        }
    }
}
