//! M106 — Outer Wave 4–5B Frontier Cities Bespoke Boss Encounters & Secret Underground Crypt
//! Entrances (`外域四至五期十城专属首领战与地下暗窟入口`).
//!
//! Directly closes the `COMBAT_BOSSES_DUNGEONS` gap logged in `completion_ledger.rs`:
//! 1. Authors bespoke local Northern Song historical-wuxia boss encounters (`OuterBossSpec`) for
//!    ALL **10 outer Wave 4–5B frontier cities (`R22–R31`)**:
//!    - Wave 4: `HengshanYuelu`, `JianmenPass`, `BaidiThreeGorges`
//!    - Wave 5A: `JingdezhenKiln`, `WuchangYellowCrane`, `LushanWhiteDeer`
//!    - Wave 5B: `BianheCanalLock`, `CangzhouSaltGranary`, `LuzhouTeaPost`, `ZigongSaltWell`
//!
//!    Each boss features `2..=3` escalating phases, explicit telegraph signatures, Sekiro/Wukong
//!    counter weaknesses (`Deflect` / `Mikiri` / `JumpVault` / `SeeThrough`), verified arena
//!    clearance (`>= 10_000 mm`) strictly inside the flat macro pad plateau and clear of the
//!    flagship cutaway interior, zero-P2W loot drop tier (`1..=5`), and a deterministic
//!    skilled-vs-novice ACT difficulty-curve simulation check via `RngService(RngStreamId::Battle)`.
//! 2. Authors secret underground crypt entrances (`SecretCryptEntranceSpec`) for ALL **10 outer
//!    Wave 4–5B cities**, each strictly clear of every macro cutaway doorway (`>= 3_000 mm`),
//!    gated by a physical discovery trigger (`OpticalMirror` / `MechanismLever` / `PressurePlate`
//!    / `BellResonance`), descending `>= 6_000 mm` into `>= 3` BFS-connected subterranean rooms
//!    (`EntryVault -> PuzzleChamber -> ReliquaryBossSanctum`), furnished with `>= 6` destructible
//!    indoor props carrying `SubstanceKind` physics payloads, and equipped with a guaranteed exit
//!    shortcut loop.
//! 3. Provides `run_m106_outer_bosses_crypts_audit() -> OuterBossCryptAuditReport` +
//!    `render_markdown(&self) -> String` (EN-first / ZH-aux, bit-exact BLAKE3 `StateHash`) and
//!    three mandatory anti-tautology negative controls.
//!
//! 100% pure deterministic integer/millimeter math (`AGENTS.md` #1–#3): ZERO floats (`f32`/`f64`),
//! ZERO transcendentals, ZERO SceneTree/Bevy coupling, ZERO global RNG.

use crate::{
    MACRO_PAD_EXCLUSION_ZONES, MacroCityInterior, MacroPadExclusionZone, PropKind, SubstanceKind,
    WorldRegionId, build_macro_city_interior, dungeon::BOSS_DROP_TIERS,
};
use jianghu_core::{MenpaiId, RngService, RngStreamId, StateHash, WeaponClass, isqrt_u64};
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

/// Exact count of outer Wave 4–5B frontier cities (`R22–R31`).
pub const OUTER_WAVE4_5B_CITY_COUNT: usize = 10;
/// Minimum required boss arena clearance radius in millimeters (`10.0 m`).
pub const MIN_BOSS_ARENA_RADIUS_MM: i32 = 10_000;
/// Hard critical floor for boss arena clearance radius in millimeters (`6.0 m`, negative control).
pub const CRITICAL_BOSS_ARENA_RADIUS_FLOOR_MM: i32 = 6_000;
/// Minimum separation between a secret crypt entrance and any macro interior doorway (`3.0 m`).
pub const MIN_CRYPT_DOORWAY_SEPARATION_MM: i32 = 3_000;
/// Minimum subterranean vault depth below the city's surface elevation (`6.0 m`).
pub const MIN_CRYPT_DEPTH_MM: i32 = 6_000;
/// Minimum connected subterranean rooms per outer secret crypt (`EntryVault -> Puzzle -> Boss`).
pub const MIN_CRYPT_SUB_ROOMS: usize = 3;
/// Minimum destructible indoor physics props per outer secret crypt.
pub const MIN_CRYPT_DESTRUCTIBLE_PROPS: usize = 6;
/// Minimum subterranean room clear span along X/Z in millimeters (`5.0 m`).
pub const MIN_CRYPT_ROOM_SPAN_MM: i32 = 5_000;
/// Minimum subterranean ceiling height in millimeters (`3.4 m`).
pub const MIN_CRYPT_CEILING_MM: i32 = 3_400;
/// Canonical number of deterministic simulation bouts per skill tier in the difficulty curve gate.
pub const DIFFICULTY_CURVE_BOUTS: u32 = 12;
/// Minimum skilled ACT duelist win rate in basis points (`75.0%`).
pub const MIN_SKILLED_WIN_RATE_BPS: u16 = 7_500;
/// Maximum novice button-masher win rate in basis points (`25.0%`).
pub const MAX_NOVICE_WIN_RATE_BPS: u16 = 2_500;
/// Minimum required skilled-minus-novice win-rate separation in basis points (`+50.0%`).
pub const MIN_SKILL_SEPARATION_BPS: u16 = 5_000;
/// Canonical seed driving the M106 deterministic audit & `StateHash`.
pub const M106_CANONICAL_AUDIT_SEED: u64 = 0x0106_1082;

/// Canonical ordered list of all 10 outer Wave 4–5B `WorldRegionId`s (`R22–R31`).
pub const OUTER_WAVE4_5B_REGIONS: [WorldRegionId; OUTER_WAVE4_5B_CITY_COUNT] = [
    WorldRegionId::HengshanYuelu,
    WorldRegionId::JianmenPass,
    WorldRegionId::BaidiThreeGorges,
    WorldRegionId::JingdezhenKiln,
    WorldRegionId::WuchangYellowCrane,
    WorldRegionId::LushanWhiteDeer,
    WorldRegionId::BianheCanalLock,
    WorldRegionId::CangzhouSaltGranary,
    WorldRegionId::LuzhouTeaPost,
    WorldRegionId::ZigongSaltWell,
];

/// Exact Sekiro / Black Myth: Wukong counter weakness exposed by an outer boss telegraph.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum BossCounterWeakness {
    /// Precision blade parry (`精准弹反 · 打铁`) shattering combo posture.
    Deflect = 0,
    /// Forward-step counter against perilous linear thrust (`看破突刺`).
    Mikiri = 1,
    /// Qinggong aerial vault-kick over perilous low sweep (`凌空踏首`).
    JumpVault = 2,
    /// Black Myth: Wukong focus-stance heavy counter through red flash (`识破重击`).
    SeeThrough = 3,
}

impl BossCounterWeakness {
    pub const fn label_en(self) -> &'static str {
        match self {
            Self::Deflect => "Deflect",
            Self::Mikiri => "Mikiri",
            Self::JumpVault => "JumpVault",
            Self::SeeThrough => "SeeThrough",
        }
    }

    pub const fn label_zh(self) -> &'static str {
        match self {
            Self::Deflect => "精准弹反",
            Self::Mikiri => "看破突刺",
            Self::JumpVault => "凌空踏首",
            Self::SeeThrough => "识破重击",
        }
    }
}

/// Spatial telegraph geometry shape projected on the boss arena floor before impact.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum BossTelegraphArchetype {
    LinearThrust = 0,
    LowArcSweep = 1,
    RadialShockwave = 2,
    CrossSlashes = 3,
    ChainPullCone = 4,
    FlameColumnRing = 5,
}

impl BossTelegraphArchetype {
    pub const fn label_en(self) -> &'static str {
        match self {
            Self::LinearThrust => "Linear Thrust",
            Self::LowArcSweep => "Low Arc Sweep",
            Self::RadialShockwave => "Radial Shockwave",
            Self::CrossSlashes => "Cross Slashes",
            Self::ChainPullCone => "Chain-Pull Cone",
            Self::FlameColumnRing => "Flame-Column Ring",
        }
    }
}

/// Per-phase deterministic combat tuning for a bespoke Wave 4–5B boss.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BossPhaseSpec {
    pub phase_index: u8,
    pub name_en: String,
    pub name_zh: String,
    /// Share of total boss HP carried by this phase in basis points (sum across phases = `10_000`).
    pub hp_share_bps: u16,
    /// Share of total boss posture carried by this phase in basis points.
    pub poise_share_bps: u16,
    /// Phase attack scaling multiplier in basis points (`10_000` = `1.00x`).
    pub aggression_bps: u16,
    /// Probability of launching a perilous counterable signature attack per exchange (`0..=10_000`).
    pub perilous_freq_bps: u16,
    /// Counter window duration in 60 Hz simulation ticks (`18..=90` ticks = `0.30..1.50 s`).
    pub telegraph_window_ticks: u16,
    pub telegraph_shape: BossTelegraphArchetype,
    pub primary_counter: BossCounterWeakness,
}

/// Complete bespoke local boss encounter specification for one outer Wave 4–5B city (`R22–R31`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OuterBossSpec {
    pub region: WorldRegionId,
    /// Canonical 1-based Song Atlas region index (`22..=31`).
    pub region_index: u8,
    pub wave: u8,
    pub boss_code: String,
    pub title_en: String,
    pub title_zh: String,
    pub menpai_affinity: MenpaiId,
    pub menpai_style_en: String,
    pub menpai_style_zh: String,
    pub preferred_weapon_counter: WeaponClass,
    pub telegraph_signature_en: String,
    pub telegraph_signature_zh: String,
    /// Exact Sekiro/Wukong counter weaknesses exposed during the fight (must be non-empty!).
    pub counter_weaknesses: Vec<BossCounterWeakness>,
    /// `2..=3` escalating combat phases.
    pub phases: Vec<BossPhaseSpec>,
    pub max_hp: i32,
    pub max_poise: i32,
    pub atk_dmg: i32,
    /// World millimeter center of the outdoor/courtyard duel arena inside the flat macro pad.
    pub arena_center_x_mm: i32,
    pub arena_center_z_mm: i32,
    pub arena_elev_mm: i32,
    /// Unobstructed combat arena clearance radius in millimeters (`>= 10_000`).
    pub arena_clearance_radius_mm: i32,
    /// Zero-P2W loot drop tier (`1..=5` aligned with `BOSS_DROP_TIERS`).
    pub loot_drop_tier: u8,
    pub unique_relic_en: String,
    pub unique_relic_zh: String,
}

/// Physical overworld discovery trigger revealing a hidden underground crypt entrance.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum CryptDiscoveryTrigger {
    /// Align sunlit Song bronze mirrors onto an inscribed stone seal (`青铜聚光镜阵`).
    OpticalMirror = 0,
    /// Pull concealed counterweight iron winch / chain mechanism (`隐秘铁掣机括`).
    MechanismLever = 1,
    /// Activate stone Bagua floor plates in courtyard sequence (`八卦踏石暗阵`).
    PressurePlate = 2,
    /// Strike regional bronze bell / chime stone to open acoustic slab (`古钟声律共鸣`).
    BellResonance = 3,
}

impl CryptDiscoveryTrigger {
    pub const fn label_en(self) -> &'static str {
        match self {
            Self::OpticalMirror => "OpticalMirror",
            Self::MechanismLever => "MechanismLever",
            Self::PressurePlate => "PressurePlate",
            Self::BellResonance => "BellResonance",
        }
    }

    pub const fn label_zh(self) -> &'static str {
        match self {
            Self::OpticalMirror => "铜镜聚光",
            Self::MechanismLever => "铁掣机括",
            Self::PressurePlate => "八卦踏石",
            Self::BellResonance => "古钟共鸣",
        }
    }

    /// Wave-22 (`W22-2`): Maps each M106 crypt discovery trigger onto its multi-step secret puzzle family.
    pub const fn to_secret_puzzle_kind(self) -> crate::secret_dungeons::SecretPuzzleKind {
        use crate::secret_dungeons::SecretPuzzleKind;
        match self {
            Self::OpticalMirror => SecretPuzzleKind::BaguaTrigramDial,
            Self::MechanismLever => SecretPuzzleKind::WuXingBrazierSequence,
            Self::PressurePlate => SecretPuzzleKind::WeightedStelePlates,
            Self::BellResonance => SecretPuzzleKind::HarmonicBellChimes,
        }
    }
}

/// Functional progression role of a subterranean room inside an outer secret crypt.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum CryptRoomRole {
    EntryVault = 0,
    PuzzleChamber = 1,
    ReliquaryBossSanctum = 2,
    ShortcutGallery = 3,
}

impl CryptRoomRole {
    pub const fn label_en(self) -> &'static str {
        match self {
            Self::EntryVault => "Entry Vault",
            Self::PuzzleChamber => "Puzzle Chamber",
            Self::ReliquaryBossSanctum => "Reliquary Boss Sanctum",
            Self::ShortcutGallery => "Shortcut Gallery",
        }
    }
}

/// Destructible subterranean indoor physics prop with deterministic Song substance payload.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DestructibleCryptProp {
    pub prop_id: u16,
    pub kind: PropKind,
    pub substance: SubstanceKind,
    pub label_en: String,
    pub label_zh: String,
    pub local_x_mm: i32,
    pub local_z_mm: i32,
    pub hp_points: u16,
}

/// One connected subterranean chamber inside an outer secret crypt.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CryptSubRoomSpec {
    pub room_id: u8,
    pub role: CryptRoomRole,
    pub name_en: String,
    pub name_zh: String,
    pub span_x_mm: i32,
    pub span_z_mm: i32,
    pub ceiling_mm: i32,
    pub connected_to: Vec<u8>,
    pub destructible_props: Vec<DestructibleCryptProp>,
}

/// Complete secret underground crypt entrance & subterranean dungeon spec for one Wave 4–5B city.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SecretCryptEntranceSpec {
    pub region: WorldRegionId,
    /// Canonical 1-based Song Atlas region index (`22..=31`).
    pub region_index: u8,
    pub wave: u8,
    pub crypt_code: String,
    pub name_en: String,
    pub name_zh: String,
    /// Hidden overworld entrance coordinates strictly inside the flat macro pad & clear of doors.
    pub entrance_x_mm: i32,
    pub entrance_z_mm: i32,
    pub surface_elev_mm: i32,
    pub trigger: CryptDiscoveryTrigger,
    pub trigger_clue_en: String,
    pub trigger_clue_zh: String,
    /// Subterranean depth below `surface_elev_mm` in millimeters (`>= 6_000`).
    pub underground_depth_mm: i32,
    /// Connected subterranean rooms (`>= 3`: `EntryVault -> PuzzleChamber -> ReliquaryBossSanctum`).
    pub rooms: Vec<CryptSubRoomSpec>,
    /// Guaranteed Elden Ring-style exit shortcut loop from the boss sanctum back to entry/surface.
    pub has_exit_shortcut: bool,
    pub exit_shortcut_room_id: u8,
    pub exit_shortcut_x_mm: i32,
    pub exit_shortcut_z_mm: i32,
    pub exit_shortcut_label_en: String,
    pub exit_shortcut_label_zh: String,
}

impl SecretCryptEntranceSpec {
    /// Total count of destructible physics props across all subterranean rooms in this crypt.
    pub fn total_destructible_props(&self) -> usize {
        self.rooms.iter().map(|r| r.destructible_props.len()).sum()
    }

    /// Subterranean floor elevation in millimeters (`surface_elev_mm - underground_depth_mm`).
    #[inline]
    pub const fn floor_elev_mm(&self) -> i32 {
        self.surface_elev_mm - self.underground_depth_mm
    }

    /// Wave-22 (`W22-2`): Resolves any deeper Wave-22 hidden realm anchored in the same Song region.
    pub const fn linked_secret_realm(&self) -> Option<crate::secret_dungeons::SecretRealmId> {
        use crate::secret_dungeons::SecretRealmId;
        match self.region {
            WorldRegionId::JianmenPass => Some(SecretRealmId::TangCliffSwordSteleRuins),
            WorldRegionId::BianheCanalLock => Some(SecretRealmId::BianjingLanternCisternCity),
            _ => None,
        }
    }
}

/// Paired outer Wave 4–5B boss encounter and secret underground crypt entrance for one city.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OuterCityBossCryptPair {
    pub region: WorldRegionId,
    pub region_index: u8,
    pub wave: u8,
    pub region_name_en: String,
    pub region_name_zh: String,
    pub boss: OuterBossSpec,
    pub crypt: SecretCryptEntranceSpec,
}

/// Deterministic walkable subterranean chamber bounds matching client `tomb_render::OuterCryptLayout`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OuterCryptRoomBounds {
    pub room_id: u8,
    pub role: CryptRoomRole,
    pub min_x_mm: i32,
    pub max_x_mm: i32,
    pub min_z_mm: i32,
    pub max_z_mm: i32,
    pub floor_y_mm: i32,
    pub ceiling_mm: i32,
}

impl OuterCryptRoomBounds {
    #[inline]
    pub const fn center_x_mm(&self) -> i32 {
        (self.min_x_mm + self.max_x_mm) / 2
    }

    #[inline]
    pub const fn center_z_mm(&self) -> i32 {
        (self.min_z_mm + self.max_z_mm) / 2
    }

    #[inline]
    pub const fn span_x_mm(&self) -> i32 {
        self.max_x_mm - self.min_x_mm
    }

    #[inline]
    pub const fn span_z_mm(&self) -> i32 {
        self.max_z_mm - self.min_z_mm
    }

    #[inline]
    pub const fn contains_inset_mm(&self, x_mm: i32, z_mm: i32, inset_mm: i32) -> bool {
        let m = if inset_mm < 0 { 0 } else { inset_mm };
        x_mm >= self.min_x_mm + m
            && x_mm <= self.max_x_mm - m
            && z_mm >= self.min_z_mm + m
            && z_mm <= self.max_z_mm - m
    }
}

/// Deterministic walkable vaulted corridor connecting two rooms inside an M106 outer secret crypt.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OuterCryptCorridorBounds {
    pub from_room_id: u8,
    pub to_room_id: u8,
    pub min_x_mm: i32,
    pub max_x_mm: i32,
    pub min_z_mm: i32,
    pub max_z_mm: i32,
    pub floor_y_mm: i32,
    pub ceiling_mm: i32,
    pub is_east_west: bool,
}

impl OuterCryptCorridorBounds {
    /// Returns true if an actor circle of `radius_mm` is cleanly inside this vaulted corridor
    /// or its seamless room-threshold doorway apron.
    #[inline]
    pub const fn contains_walkable_mm(&self, x_mm: i32, z_mm: i32, radius_mm: i32) -> bool {
        let r = if radius_mm < 0 { 0 } else { radius_mm };
        let seam = r + 180;
        if self.is_east_west {
            x_mm >= self.min_x_mm - seam
                && x_mm <= self.max_x_mm + seam
                && z_mm >= self.min_z_mm + r
                && z_mm <= self.max_z_mm - r
        } else {
            x_mm >= self.min_x_mm + r
                && x_mm <= self.max_x_mm - r
                && z_mm >= self.min_z_mm - seam
                && z_mm <= self.max_z_mm + seam
        }
    }
}

/// Complete deterministic walkable 3D room/corridor graph for an M106 `SecretCryptEntranceSpec`,
/// shared between `SimWorld` spawn/collision (`T2`) and `tomb_render.rs` geometry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OuterCryptWalkLayout {
    pub region: WorldRegionId,
    pub entrance_x_mm: i32,
    pub entrance_z_mm: i32,
    pub surface_elev_mm: i32,
    pub floor_elev_mm: i32,
    pub rooms: Vec<OuterCryptRoomBounds>,
    pub corridors: Vec<OuterCryptCorridorBounds>,
    pub shortcut_x_mm: i32,
    pub shortcut_z_mm: i32,
}

impl OuterCryptWalkLayout {
    /// Canonical subterranean spawn point inside Room 0 (`EntryVault`, north of `entrance_z - 4_000`).
    #[inline]
    pub fn spawn_point_mm(&self) -> (i32, i32, i32) {
        self.room_center_mm(0).unwrap_or((
            self.entrance_x_mm,
            self.floor_elev_mm,
            self.entrance_z_mm - 6_500,
        ))
    }

    /// World millimeter center `(x_mm, floor_elev_mm, z_mm)` of subterranean chamber `room_idx`.
    #[inline]
    pub fn room_center_mm(&self, room_idx: usize) -> Option<(i32, i32, i32)> {
        self.rooms
            .get(room_idx)
            .map(|r| (r.center_x_mm(), r.floor_y_mm, r.center_z_mm()))
    }

    /// Pure-integer walkability check across all connected chambers and vaulted corridors.
    #[inline]
    pub fn is_walkable(&self, x_mm: i32, z_mm: i32, radius_mm: i32) -> bool {
        self.rooms
            .iter()
            .any(|r| r.contains_inset_mm(x_mm, z_mm, radius_mm))
            || self
                .corridors
                .iter()
                .any(|c| c.contains_walkable_mm(x_mm, z_mm, radius_mm))
    }

    /// Returns the index (`0..rooms.len()`) of the chamber containing `(x_mm, z_mm)`, if any.
    #[inline]
    pub fn room_index_at(&self, x_mm: i32, z_mm: i32) -> Option<u8> {
        self.rooms
            .iter()
            .position(|r| r.contains_inset_mm(x_mm, z_mm, 0))
            .map(|idx| idx as u8)
    }

    /// Clamps `(x_mm, z_mm)` cleanly inside `room_idx` (or Room 0 fallback) respecting `radius_mm`.
    #[inline]
    pub fn clamp_to_room(
        &self,
        room_idx: usize,
        x_mm: i32,
        z_mm: i32,
        radius_mm: i32,
    ) -> (i32, i32) {
        let Some(r) = self.rooms.get(room_idx).or_else(|| self.rooms.first()) else {
            return (x_mm, z_mm);
        };
        let m = radius_mm.max(0);
        let lo_x = (r.min_x_mm + m).min(r.center_x_mm());
        let hi_x = (r.max_x_mm - m).max(r.center_x_mm());
        let lo_z = (r.min_z_mm + m).min(r.center_z_mm());
        let hi_z = (r.max_z_mm - m).max(r.center_z_mm());
        (x_mm.clamp(lo_x, hi_x), z_mm.clamp(lo_z, hi_z))
    }
}

/// Deterministically builds the walkable subterranean room/corridor layout for an M106 outer crypt,
/// matching `jianghu_client::tomb_render::build_outer_crypt_layout` millimeter-for-millimeter.
pub fn build_outer_crypt_walk_layout(spec: &SecretCryptEntranceSpec) -> OuterCryptWalkLayout {
    let floor_y = spec.floor_elev_mm();
    let origin_x = spec.entrance_x_mm;
    let mut cursor_z = spec.entrance_z_mm - 4_000;
    let corridor_gap_mm = 4_000;

    let mut rooms: Vec<OuterCryptRoomBounds> = Vec::with_capacity(spec.rooms.len());
    let mut main_spine_indices: Vec<usize> = Vec::new();
    let mut shortcut_room_idx: Option<usize> = None;

    for sub in &spec.rooms {
        let sx = sub.span_x_mm.max(MIN_CRYPT_ROOM_SPAN_MM);
        let sz = sub.span_z_mm.max(MIN_CRYPT_ROOM_SPAN_MM);
        let ceil = sub.ceiling_mm.max(MIN_CRYPT_CEILING_MM);
        if sub.role == CryptRoomRole::ShortcutGallery {
            let max_main_half_x = rooms
                .iter()
                .map(|r| (r.max_x_mm - origin_x).max(0))
                .max()
                .unwrap_or(5_500);
            let min_x = origin_x + max_main_half_x + 3_200;
            let max_x = min_x + sx;
            let mid_z = if let (Some(first), Some(last)) = (rooms.first(), rooms.last()) {
                (first.center_z_mm() + last.center_z_mm()) / 2
            } else {
                cursor_z - sz / 2
            };
            shortcut_room_idx = Some(rooms.len());
            rooms.push(OuterCryptRoomBounds {
                room_id: sub.room_id,
                role: sub.role,
                min_x_mm: min_x,
                max_x_mm: max_x,
                min_z_mm: mid_z - sz / 2,
                max_z_mm: mid_z + sz / 2,
                floor_y_mm: floor_y,
                ceiling_mm: ceil,
            });
        } else {
            let max_z = cursor_z;
            let min_z = max_z - sz;
            main_spine_indices.push(rooms.len());
            rooms.push(OuterCryptRoomBounds {
                room_id: sub.room_id,
                role: sub.role,
                min_x_mm: origin_x - sx / 2,
                max_x_mm: origin_x + sx / 2,
                min_z_mm: min_z,
                max_z_mm: max_z,
                floor_y_mm: floor_y,
                ceiling_mm: ceil,
            });
            cursor_z = min_z - corridor_gap_mm;
        }
    }

    let mut corridors = Vec::new();
    for pair in main_spine_indices.windows(2) {
        let a = &rooms[pair[0]];
        let b = &rooms[pair[1]];
        let half_w = 1_600;
        corridors.push(OuterCryptCorridorBounds {
            from_room_id: a.room_id,
            to_room_id: b.room_id,
            min_x_mm: origin_x - half_w,
            max_x_mm: origin_x + half_w,
            min_z_mm: b.max_z_mm,
            max_z_mm: a.min_z_mm,
            floor_y_mm: floor_y,
            ceiling_mm: a.ceiling_mm.min(b.ceiling_mm).max(MIN_CRYPT_CEILING_MM),
            is_east_west: false,
        });
    }
    if let Some(sc_idx) = shortcut_room_idx
        && let Some(&boss_idx) = main_spine_indices.last()
    {
        let sc = &rooms[sc_idx];
        let boss = &rooms[boss_idx];
        let cz = sc
            .center_z_mm()
            .clamp(boss.min_z_mm + 1_400, boss.max_z_mm - 1_400);
        corridors.push(OuterCryptCorridorBounds {
            from_room_id: boss.room_id,
            to_room_id: sc.room_id,
            min_x_mm: boss.max_x_mm,
            max_x_mm: sc.min_x_mm,
            min_z_mm: cz - 1_400,
            max_z_mm: cz + 1_400,
            floor_y_mm: floor_y,
            ceiling_mm: sc.ceiling_mm.max(MIN_CRYPT_CEILING_MM),
            is_east_west: true,
        });
    }

    let shortcut_room = rooms
        .iter()
        .find(|r| r.room_id == spec.exit_shortcut_room_id)
        .or_else(|| rooms.last());
    let (shortcut_x_mm, shortcut_z_mm) = shortcut_room.map_or((origin_x, cursor_z), |r| {
        (r.center_x_mm() + r.span_x_mm() / 3, r.center_z_mm())
    });

    OuterCryptWalkLayout {
        region: spec.region,
        entrance_x_mm: spec.entrance_x_mm,
        entrance_z_mm: spec.entrance_z_mm,
        surface_elev_mm: spec.surface_elev_mm,
        floor_elev_mm: floor_y,
        rooms,
        corridors,
        shortcut_x_mm,
        shortcut_z_mm,
    }
}

// =============================================================================
// 1. Pure-Integer Deterministic Skilled-vs-Novice Boss Difficulty-Curve Simulator
// =============================================================================

/// Deterministic ACT combatant skill profile for difficulty-curve auditing (`0..=10_000` bps).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct CombatantSkillProfile {
    pub label_en: &'static str,
    pub deflect_bps: u16,
    pub perilous_counter_bps: u16,
    pub heal_gourds: u8,
    pub max_hp: i32,
    pub base_atk: i32,
    pub counter_hp_dmg: i32,
    pub counter_posture_dmg: i32,
    pub deflect_posture_dmg: i32,
    pub deathblow_hp_dmg: i32,
}

impl CombatantSkillProfile {
    /// Skilled Sekiro/Wukong ACT duelist reading telegraphs, deflecting combos, and countering `危`.
    pub const fn skilled_act_duelist() -> Self {
        Self {
            label_en: "Skilled ACT Duelist",
            deflect_bps: 8_600,
            perilous_counter_bps: 8_400,
            heal_gourds: 4,
            max_hp: 640,
            base_atk: 34,
            counter_hp_dmg: 54,
            counter_posture_dmg: 130,
            deflect_posture_dmg: 82,
            deathblow_hp_dmg: 350,
        }
    }

    /// Novice button-masher ignoring telegraphs and perilous counters while trading hits.
    pub const fn novice_masher() -> Self {
        Self {
            label_en: "Novice Button-Masher",
            deflect_bps: 1_400,
            perilous_counter_bps: 800,
            heal_gourds: 4,
            max_hp: 640,
            base_atk: 34,
            counter_hp_dmg: 54,
            counter_posture_dmg: 130,
            deflect_posture_dmg: 82,
            deathblow_hp_dmg: 350,
        }
    }
}

/// Outcome of a single deterministic simulated boss duel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct SingleBoutOutcome {
    player_won: bool,
    exchanges: u16,
    deathblows_landed: u8,
    remaining_player_hp: i32,
}

/// Deterministic aggregate difficulty-curve report for one `OuterBossSpec`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DifficultyCurveReport {
    pub bouts_per_tier: u32,
    pub skilled_wins: u32,
    pub novice_wins: u32,
    pub skilled_win_rate_bps: u16,
    pub novice_win_rate_bps: u16,
    pub skill_separation_bps: i32,
    pub skilled_avg_exchanges: u16,
    pub skilled_avg_deathblows_x10: u16,
    pub passes_difficulty_curve: bool,
    pub failure_reason: Option<String>,
}

/// Simulates one pure-integer boss encounter using `RngService(RngStreamId::Battle)`.
fn simulate_single_bout(
    boss: &OuterBossSpec,
    profile: CombatantSkillProfile,
    bout_seed: u64,
) -> SingleBoutOutcome {
    const MAX_EXCHANGES: u16 = 140;
    if boss.phases.is_empty() || boss.max_hp <= 0 || boss.max_poise <= 0 || boss.atk_dmg <= 0 {
        return SingleBoutOutcome {
            player_won: false,
            exchanges: 0,
            deathblows_landed: 0,
            remaining_player_hp: 0,
        };
    }

    let mut rng = RngService::new(bout_seed);
    let stream = rng.stream(RngStreamId::Battle);

    let mut player_hp = profile.max_hp;
    let mut gourds = profile.heal_gourds;
    let mut exchanges = 0u16;
    let mut deathblows = 0u8;

    for phase in &boss.phases {
        let mut phase_hp =
            ((i64::from(boss.max_hp) * i64::from(phase.hp_share_bps)) / 10_000).max(1) as i32;
        let phase_poise_max =
            ((i64::from(boss.max_poise) * i64::from(phase.poise_share_bps)) / 10_000).max(1) as i32;
        let mut phase_poise = phase_poise_max;
        let phase_atk =
            ((i64::from(boss.atk_dmg) * i64::from(phase.aggression_bps)) / 10_000).max(1) as i32;

        let counter_supported = boss.counter_weaknesses.contains(&phase.primary_counter);
        // Ultra-tight telegraphs (< 18 ticks) degrade human reaction window sharply.
        let effective_counter_bps = if !counter_supported {
            0
        } else if phase.telegraph_window_ticks < 18 {
            profile.perilous_counter_bps / 3
        } else {
            profile.perilous_counter_bps
        };

        while phase_hp > 0 && player_hp > 0 && exchanges < MAX_EXCHANGES {
            exchanges += 1;
            let is_perilous = stream.chance_bps(i32::from(phase.perilous_freq_bps));

            if is_perilous {
                if stream.chance_bps(i32::from(effective_counter_bps)) {
                    // Clean Sekiro/Wukong counter: zero player damage + massive posture break.
                    phase_hp -= profile.counter_hp_dmg;
                    phase_poise -= profile.counter_posture_dmg;
                } else {
                    // Missed perilous telegraph deals heavy `1.45x` punish.
                    let dmg = ((i64::from(phase_atk) * 145) / 100) as i32;
                    player_hp -= dmg;
                }
            } else if stream.chance_bps(i32::from(profile.deflect_bps)) {
                // Clean deflect chain: zero chip damage + posture build + punish opening.
                phase_hp -= profile.base_atk;
                phase_poise -= profile.deflect_posture_dmg;
            } else {
                // Trade / blocked blow: player eats combo damage while landing light swings.
                player_hp -= phase_atk;
                phase_hp -= profile.base_atk;
                phase_poise -= 18;
            }

            // Posture-Break Cinematic Deathblow (`破防绝杀`).
            if phase_hp > 0 && phase_poise <= 0 {
                deathblows = deathblows.saturating_add(1);
                phase_hp -= profile.deathblow_hp_dmg;
                phase_poise = (phase_poise_max / 2).max(1);
            }

            // Reactive medicinal gourd heal when low but still standing.
            if player_hp > 0 && player_hp <= 260 && gourds > 0 {
                gourds -= 1;
                player_hp = (player_hp + 200).min(profile.max_hp);
            }
        }

        if player_hp <= 0 || exchanges >= MAX_EXCHANGES {
            return SingleBoutOutcome {
                player_won: false,
                exchanges,
                deathblows_landed: deathblows,
                remaining_player_hp: player_hp.max(0),
            };
        }

        // Phase-transition breath recovery for surviving duelists.
        player_hp = (player_hp + 45).min(profile.max_hp);
    }

    SingleBoutOutcome {
        player_won: player_hp > 0,
        exchanges,
        deathblows_landed: deathblows,
        remaining_player_hp: player_hp.max(0),
    }
}

/// Evaluates the deterministic skilled-vs-novice ACT difficulty curve over `DIFFICULTY_CURVE_BOUTS`
/// seeds, rejecting both trivially unbeatable and novice-trivialized boss tuning.
pub fn evaluate_difficulty_curve(boss: &OuterBossSpec, seed: u64) -> DifficultyCurveReport {
    let skilled = CombatantSkillProfile::skilled_act_duelist();
    let novice = CombatantSkillProfile::novice_masher();

    let mut skilled_wins = 0u32;
    let mut novice_wins = 0u32;
    let mut skilled_exchanges_sum = 0u32;
    let mut skilled_deathblows_sum = 0u32;

    for bout in 0..DIFFICULTY_CURVE_BOUTS {
        let base_seed = seed
            ^ ((boss.region_index as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15))
            ^ (u64::from(bout).wrapping_mul(0xBF58_476D_1CE4_E5B9));

        let s_out = simulate_single_bout(boss, skilled, base_seed ^ 0x51A1_1ED0);
        if s_out.player_won {
            skilled_wins += 1;
        }
        skilled_exchanges_sum += u32::from(s_out.exchanges);
        skilled_deathblows_sum += u32::from(s_out.deathblows_landed);

        let n_out = simulate_single_bout(boss, novice, base_seed ^ 0x0B07_CA5E);
        if n_out.player_won {
            novice_wins += 1;
        }
    }

    let skilled_win_rate_bps = ((skilled_wins * 10_000) / DIFFICULTY_CURVE_BOUTS) as u16;
    let novice_win_rate_bps = ((novice_wins * 10_000) / DIFFICULTY_CURVE_BOUTS) as u16;
    let skill_separation_bps = i32::from(skilled_win_rate_bps) - i32::from(novice_win_rate_bps);
    let skilled_avg_exchanges = (skilled_exchanges_sum / DIFFICULTY_CURVE_BOUTS) as u16;
    let skilled_avg_deathblows_x10 =
        ((skilled_deathblows_sum * 10) / DIFFICULTY_CURVE_BOUTS) as u16;

    let failure_reason = if skilled_win_rate_bps < MIN_SKILLED_WIN_RATE_BPS {
        Some(format!(
            "Trivially unbeatable / overtuned boss: skilled win rate {} bps < {} bps",
            skilled_win_rate_bps, MIN_SKILLED_WIN_RATE_BPS
        ))
    } else if novice_win_rate_bps > MAX_NOVICE_WIN_RATE_BPS {
        Some(format!(
            "Novice-trivialized boss: novice win rate {} bps > {} bps",
            novice_win_rate_bps, MAX_NOVICE_WIN_RATE_BPS
        ))
    } else if skill_separation_bps < i32::from(MIN_SKILL_SEPARATION_BPS) {
        Some(format!(
            "Insufficient skill separation: {} bps < {} bps",
            skill_separation_bps, MIN_SKILL_SEPARATION_BPS
        ))
    } else if skilled_avg_exchanges < 5 {
        Some(format!(
            "Boss encounter too brief ({} avg exchanges < 5)",
            skilled_avg_exchanges
        ))
    } else {
        None
    };

    let passes_difficulty_curve = failure_reason.is_none();

    DifficultyCurveReport {
        bouts_per_tier: DIFFICULTY_CURVE_BOUTS,
        skilled_wins,
        novice_wins,
        skilled_win_rate_bps,
        novice_win_rate_bps,
        skill_separation_bps,
        skilled_avg_exchanges,
        skilled_avg_deathblows_x10,
        passes_difficulty_curve,
        failure_reason,
    }
}

// =============================================================================
// 2. Canonical Blueprints for ALL 10 Outer Wave 4–5B Cities (`R22–R31`)
// =============================================================================

#[derive(Clone, Copy)]
struct BossBlueprintSeed {
    region: WorldRegionId,
    region_index: u8,
    wave: u8,
    boss_code: &'static str,
    title_en: &'static str,
    title_zh: &'static str,
    menpai_affinity: MenpaiId,
    menpai_style_en: &'static str,
    menpai_style_zh: &'static str,
    preferred_weapon_counter: WeaponClass,
    telegraph_signature_en: &'static str,
    telegraph_signature_zh: &'static str,
    counter_weaknesses: &'static [BossCounterWeakness],
    phase_count: u8,
    p1_name_en: &'static str,
    p1_name_zh: &'static str,
    p1_shape: BossTelegraphArchetype,
    p1_counter: BossCounterWeakness,
    p2_name_en: &'static str,
    p2_name_zh: &'static str,
    p2_shape: BossTelegraphArchetype,
    p2_counter: BossCounterWeakness,
    p3_name_en: &'static str,
    p3_name_zh: &'static str,
    p3_shape: BossTelegraphArchetype,
    p3_counter: BossCounterWeakness,
    max_hp: i32,
    max_poise: i32,
    atk_dmg: i32,
    arena_offset_x_mm: i32,
    arena_offset_z_mm: i32,
    arena_clearance_radius_mm: i32,
    loot_drop_tier: u8,
    unique_relic_en: &'static str,
    unique_relic_zh: &'static str,
}

#[derive(Clone, Copy)]
struct CryptBlueprintSeed {
    region: WorldRegionId,
    region_index: u8,
    wave: u8,
    crypt_code: &'static str,
    name_en: &'static str,
    name_zh: &'static str,
    entrance_offset_x_mm: i32,
    entrance_offset_z_mm: i32,
    trigger: CryptDiscoveryTrigger,
    trigger_clue_en: &'static str,
    trigger_clue_zh: &'static str,
    underground_depth_mm: i32,
    entry_room_en: &'static str,
    entry_room_zh: &'static str,
    puzzle_room_en: &'static str,
    puzzle_room_zh: &'static str,
    sanctum_room_en: &'static str,
    sanctum_room_zh: &'static str,
    has_fourth_shortcut_gallery: bool,
    shortcut_label_en: &'static str,
    shortcut_label_zh: &'static str,
    prop_kinds: [(PropKind, SubstanceKind, &'static str, &'static str); 7],
}

const OUTER_BOSS_SEEDS: [BossBlueprintSeed; OUTER_WAVE4_5B_CITY_COUNT] = [
    // R22 — Hengshan Yuelu (Wave 4, Jinghunan Circuit)
    BossBlueprintSeed {
        region: WorldRegionId::HengshanYuelu,
        region_index: 22,
        wave: 4,
        boss_code: "boss.hengshan.zhurong_sword_dean",
        title_en: "Crimson Zhurong Sword-Dean · Duanmu Chi",
        title_zh: "祝融焚剑山长 · 端木赤",
        menpai_affinity: MenpaiId::Wudang,
        menpai_style_en: "Five-Peak Hengshan Ember-Sword",
        menpai_style_zh: "南岳衡山五峰焚剑流",
        preferred_weapon_counter: WeaponClass::Jian,
        telegraph_signature_en: "Cinnabar Lantern Flash -> Low Maple Sweep & Flaming Plunge",
        telegraph_signature_zh: "赤灯剑芒起手 · 枫叶低扫接祝融坠剑",
        counter_weaknesses: &[
            BossCounterWeakness::Deflect,
            BossCounterWeakness::JumpVault,
            BossCounterWeakness::SeeThrough,
        ],
        phase_count: 3,
        p1_name_en: "Yuelu Autumn Sword Stance",
        p1_name_zh: "岳麓秋枫剑势",
        p1_shape: BossTelegraphArchetype::CrossSlashes,
        p1_counter: BossCounterWeakness::Deflect,
        p2_name_en: "Zhurong Sweeping Cinder Arc",
        p2_name_zh: "祝融赤焰扫堂",
        p2_shape: BossTelegraphArchetype::LowArcSweep,
        p2_counter: BossCounterWeakness::JumpVault,
        p3_name_en: "Southern Peak Solar Nirvana",
        p3_name_zh: "南岳焚天绝剑",
        p3_shape: BossTelegraphArchetype::FlameColumnRing,
        p3_counter: BossCounterWeakness::SeeThrough,
        max_hp: 1_360,
        max_poise: 480,
        atk_dmg: 82,
        arena_offset_x_mm: -30_000,
        arena_offset_z_mm: 28_000,
        arena_clearance_radius_mm: 14_000,
        loot_drop_tier: 4,
        unique_relic_en: "Zhurong Maple-Ember Longsword",
        unique_relic_zh: "祝融赤枫长剑",
    },
    // R23 — Jianmen Pass (Wave 4, Lizhou Circuit)
    BossBlueprintSeed {
        region: WorldRegionId::JianmenPass,
        region_index: 23,
        wave: 4,
        boss_code: "boss.jianmen.iron_plank_warden",
        title_en: "Iron-Plank Halberd Warden · Yan Tieguan",
        title_zh: "铁栈断崖戟将 · 严铁关",
        menpai_affinity: MenpaiId::Gaibang,
        menpai_style_en: "Shu Plank-Road Heavy Polearm & Garrison Breaker",
        menpai_style_zh: "金牛蜀道重戟镇关流",
        preferred_weapon_counter: WeaponClass::Qiang,
        telegraph_signature_en: "Wolf-Smoke Drumbeat -> Piercing Cliff-Lunge & Halberd Cleave",
        telegraph_signature_zh: "烽燧战鼓震地 · 断崖长戟突刺接横劈",
        counter_weaknesses: &[
            BossCounterWeakness::Mikiri,
            BossCounterWeakness::Deflect,
            BossCounterWeakness::JumpVault,
        ],
        phase_count: 3,
        p1_name_en: "Golden-Ox Gate Spear Array",
        p1_name_zh: "金牛关重戟阵",
        p1_shape: BossTelegraphArchetype::LinearThrust,
        p1_counter: BossCounterWeakness::Mikiri,
        p2_name_en: "Twin-Cliff Overhead Smash",
        p2_name_zh: "双崖裂石斩",
        p2_shape: BossTelegraphArchetype::CrossSlashes,
        p2_counter: BossCounterWeakness::Deflect,
        p3_name_en: "Shu-Road Iron Avalanche",
        p3_name_zh: "蜀道铁瀑横扫",
        p3_shape: BossTelegraphArchetype::LowArcSweep,
        p3_counter: BossCounterWeakness::JumpVault,
        max_hp: 1_440,
        max_poise: 510,
        atk_dmg: 86,
        arena_offset_x_mm: 32_000,
        arena_offset_z_mm: -28_000,
        arena_clearance_radius_mm: 14_500,
        loot_drop_tier: 4,
        unique_relic_en: "Jianmen Cliff-Splitter Halberd",
        unique_relic_zh: "剑门裂崖长戟",
    },
    // R24 — Baidi Three Gorges (Wave 4, Kuizhou Circuit)
    BossBlueprintSeed {
        region: WorldRegionId::BaidiThreeGorges,
        region_index: 24,
        wave: 4,
        boss_code: "boss.baidi.qutang_chain_breaker",
        title_en: "Qutang Chain-Breaker · Gongsun Lang",
        title_zh: "瞿塘锁江悍将 · 公孙浪",
        menpai_affinity: MenpaiId::Gaibang,
        menpai_style_en: "Three-Gorges Iron-Chain & River-Saber",
        menpai_style_zh: "夔门锁江铁链狂刀",
        preferred_weapon_counter: WeaponClass::Dadao,
        telegraph_signature_en: "Iron Capstan Clank -> River-Chain Whip Sweep & Anchor Slam",
        telegraph_signature_zh: "锁江铁柱轰鸣 · 铁链横扫接惊涛重砸",
        counter_weaknesses: &[
            BossCounterWeakness::JumpVault,
            BossCounterWeakness::SeeThrough,
            BossCounterWeakness::Deflect,
        ],
        phase_count: 3,
        p1_name_en: "Qutang Chain-Boom Lash",
        p1_name_zh: "瞿塘锁江链鞭",
        p1_shape: BossTelegraphArchetype::LowArcSweep,
        p1_counter: BossCounterWeakness::JumpVault,
        p2_name_en: "Whirlpool Saber Barrage",
        p2_name_zh: "滟滪惊涛连斩",
        p2_shape: BossTelegraphArchetype::ChainPullCone,
        p2_counter: BossCounterWeakness::SeeThrough,
        p3_name_en: "Baidi Iron-Anchor Tempest",
        p3_name_zh: "白帝镇江狂澜",
        p3_shape: BossTelegraphArchetype::RadialShockwave,
        p3_counter: BossCounterWeakness::Deflect,
        max_hp: 1_480,
        max_poise: 520,
        atk_dmg: 88,
        arena_offset_x_mm: -34_000,
        arena_offset_z_mm: 26_000,
        arena_clearance_radius_mm: 15_000,
        loot_drop_tier: 5,
        unique_relic_en: "Qutang Iron-Chain War Saber",
        unique_relic_zh: "瞿塘锁江斩浪刀",
    },
    // R25 — Jingdezhen Kiln (Wave 5A, Jiangnandong Circuit)
    BossBlueprintSeed {
        region: WorldRegionId::JingdezhenKiln,
        region_index: 25,
        wave: 5,
        boss_code: "boss.jingdezhen.dragon_kiln_fiend",
        title_en: "Dragon-Kiln Glaze-Fiend · Tao Qingbai",
        title_zh: "龙窑影青釉煞 · 陶青白",
        menpai_affinity: MenpaiId::Xiaoyao,
        menpai_style_en: "Qingbai Porcelain-Fan & Kiln-Flame Ribbon",
        menpai_style_zh: "景德影青铁扇窑火流",
        preferred_weapon_counter: WeaponClass::Tieshan,
        telegraph_signature_en: "Porcelain Chime Ring -> Glaze-Shard Fan Combo & Kiln Flare",
        telegraph_signature_zh: "青瓷清鸣起势 · 碎釉铁扇连击接窑火环爆",
        counter_weaknesses: &[
            BossCounterWeakness::Deflect,
            BossCounterWeakness::SeeThrough,
        ],
        phase_count: 2,
        p1_name_en: "Shadow-Blue Porcelain Fan Dance",
        p1_name_zh: "影青瓷扇叠影",
        p1_shape: BossTelegraphArchetype::CrossSlashes,
        p1_counter: BossCounterWeakness::Deflect,
        p2_name_en: "Dragon-Kiln 1300-Degree Flare",
        p2_name_zh: "龙窑炽焰窑变",
        p2_shape: BossTelegraphArchetype::FlameColumnRing,
        p2_counter: BossCounterWeakness::SeeThrough,
        p3_name_en: "",
        p3_name_zh: "",
        p3_shape: BossTelegraphArchetype::CrossSlashes,
        p3_counter: BossCounterWeakness::Deflect,
        max_hp: 1_260,
        max_poise: 420,
        atk_dmg: 84,
        arena_offset_x_mm: -30_000,
        arena_offset_z_mm: 30_000,
        arena_clearance_radius_mm: 13_500,
        loot_drop_tier: 4,
        unique_relic_en: "Qingbai Kiln-Fire Iron Fan",
        unique_relic_zh: "影青窑火玄铁扇",
    },
    // R26 — Wuchang Yellow Crane (Wave 5A, Jinghubei Circuit)
    BossBlueprintSeed {
        region: WorldRegionId::WuchangYellowCrane,
        region_index: 26,
        wave: 5,
        boss_code: "boss.wuchang.yellow_crane_sovereign",
        title_en: "Yellow Crane Cloud-Flute Sovereign · Cui Lingxiao",
        title_zh: "黄鹤云笛剑尊 · 崔凌霄",
        menpai_affinity: MenpaiId::DaliTianlong,
        menpai_style_en: "Jingchu Sonic-Bell & Cloud-Crane Sword",
        menpai_style_zh: "江汉楚钟音波鹤剑流",
        preferred_weapon_counter: WeaponClass::Jian,
        telegraph_signature_en: "Jade Flute Trill -> Sonic Piercing Thrust & Crane Dive",
        telegraph_signature_zh: "玉笛清啸定音 · 音波穿云刺接黄鹤俯冲",
        counter_weaknesses: &[
            BossCounterWeakness::SeeThrough,
            BossCounterWeakness::Mikiri,
            BossCounterWeakness::Deflect,
        ],
        phase_count: 3,
        p1_name_en: "Parrot-Isle Sonic Sword Thrust",
        p1_name_zh: "鹦鹉洲穿云刺",
        p1_shape: BossTelegraphArchetype::LinearThrust,
        p1_counter: BossCounterWeakness::Mikiri,
        p2_name_en: "Chu Bronze-Bell Resonance Wave",
        p2_name_zh: "楚钟江汉音波",
        p2_shape: BossTelegraphArchetype::RadialShockwave,
        p2_counter: BossCounterWeakness::SeeThrough,
        p3_name_en: "Cloud-Soaring Crane Feather Tempest",
        p3_name_zh: "黄鹤凌霄绝影",
        p3_shape: BossTelegraphArchetype::CrossSlashes,
        p3_counter: BossCounterWeakness::Deflect,
        max_hp: 1_400,
        max_poise: 490,
        atk_dmg: 86,
        arena_offset_x_mm: 32_000,
        arena_offset_z_mm: 28_000,
        arena_clearance_radius_mm: 14_000,
        loot_drop_tier: 5,
        unique_relic_en: "Yellow-Crane Sonic Jade Flute-Sword",
        unique_relic_zh: "黄鹤云霄玉笛剑",
    },
    // R27 — Lushan White Deer (Wave 5A, Jiangnanxi Circuit)
    BossBlueprintSeed {
        region: WorldRegionId::LushanWhiteDeer,
        region_index: 27,
        wave: 5,
        boss_code: "boss.lushan.five_elders_hermit",
        title_en: "Five-Elders Ink-Brush Hermit · Bai Luyuan",
        title_zh: "五老峰墨笔剑隐 · 白鹿渊",
        menpai_affinity: MenpaiId::Wudang,
        menpai_style_en: "White-Deer Judge-Brush & Cloud-Mist Calligraphy Qi",
        menpai_style_zh: "白鹿洞铁笔点穴云雾剑",
        preferred_weapon_counter: WeaponClass::Jian,
        telegraph_signature_en: "Ink-Splash Seal -> Meridian Acupoint Thrust & Brush Arc",
        telegraph_signature_zh: "泼墨成篆起手 · 铁笔点脉突刺接行草连挥",
        counter_weaknesses: &[BossCounterWeakness::Deflect, BossCounterWeakness::Mikiri],
        phase_count: 2,
        p1_name_en: "Five-Elders Running-Script Combo",
        p1_name_zh: "五老行草连点",
        p1_shape: BossTelegraphArchetype::CrossSlashes,
        p1_counter: BossCounterWeakness::Deflect,
        p2_name_en: "Cloud-Mist Meridian Piercer",
        p2_name_zh: "云雾断脉铁笔刺",
        p2_shape: BossTelegraphArchetype::LinearThrust,
        p2_counter: BossCounterWeakness::Mikiri,
        p3_name_en: "",
        p3_name_zh: "",
        p3_shape: BossTelegraphArchetype::CrossSlashes,
        p3_counter: BossCounterWeakness::Deflect,
        max_hp: 1_280,
        max_poise: 430,
        atk_dmg: 82,
        arena_offset_x_mm: 30_000,
        arena_offset_z_mm: 30_000,
        arena_clearance_radius_mm: 13_000,
        loot_drop_tier: 4,
        unique_relic_en: "White-Deer Cold-Iron Judge Brush",
        unique_relic_zh: "白鹿玄铁判官笔",
    },
    // R28 — Bianhe Canal Lock (Wave 5B, Jingdongxi Circuit)
    BossBlueprintSeed {
        region: WorldRegionId::BianheCanalLock,
        region_index: 28,
        wave: 5,
        boss_code: "boss.bianhe.grand_sluice_overseer",
        title_en: "Grand Sluice Iron-Winch Overseer · Cao Zhahe",
        title_zh: "汴河复闸铁枭 · 曹闸河",
        menpai_affinity: MenpaiId::Gaibang,
        menpai_style_en: "Grand-Canal Sluice-Hook Polearm & Tow-Rope Sweep",
        menpai_style_zh: "汴河漕运铁钩枪法",
        preferred_weapon_counter: WeaponClass::Qiang,
        telegraph_signature_en: "Sluice Gate Ratchet -> Hooked-Spear Lunge & Tow-Chain Sweep",
        telegraph_signature_zh: "复闸铁轮咔响 · 倒钩长枪突刺接纤索低扫",
        counter_weaknesses: &[BossCounterWeakness::Mikiri, BossCounterWeakness::JumpVault],
        phase_count: 2,
        p1_name_en: "Pound-Lock Hooked Thrust",
        p1_name_zh: "复闸倒钩穿刺",
        p1_shape: BossTelegraphArchetype::LinearThrust,
        p1_counter: BossCounterWeakness::Mikiri,
        p2_name_en: "Canal-Barge Tow-Chain Sweep",
        p2_name_zh: "漕船铁缆扫水",
        p2_shape: BossTelegraphArchetype::LowArcSweep,
        p2_counter: BossCounterWeakness::JumpVault,
        p3_name_en: "",
        p3_name_zh: "",
        p3_shape: BossTelegraphArchetype::LinearThrust,
        p3_counter: BossCounterWeakness::Mikiri,
        max_hp: 1_300,
        max_poise: 440,
        atk_dmg: 84,
        arena_offset_x_mm: 32_000,
        arena_offset_z_mm: -28_000,
        arena_clearance_radius_mm: 13_500,
        loot_drop_tier: 4,
        unique_relic_en: "Bianhe Sluice-Hook Iron Pike",
        unique_relic_zh: "汴河水关倒钩铁枪",
    },
    // R29 — Cangzhou Salt Granary (Wave 5B, Hebeidong Circuit)
    BossBlueprintSeed {
        region: WorldRegionId::CangzhouSaltGranary,
        region_index: 29,
        wave: 5,
        boss_code: "boss.cangzhou.iron_lion_saltlord",
        title_en: "Bohai Iron-Lion Salt-Lord · Shi Canghai",
        title_zh: "沧州铁狮盐枭 · 石沧海",
        menpai_affinity: MenpaiId::Gaibang,
        menpai_style_en: "Cangzhou Cast-Iron Bajiquan & Brine-Quenched Heavy Blade",
        menpai_style_zh: "沧州铁狮八极重刀流",
        preferred_weapon_counter: WeaponClass::Dadao,
        telegraph_signature_en: "Iron-Lion Stomp -> Super-Armor Shoulder Ram & Heavy Cleave",
        telegraph_signature_zh: "铁狮踏地裂石 · 霸体贴山靠接沧海重刀",
        counter_weaknesses: &[
            BossCounterWeakness::SeeThrough,
            BossCounterWeakness::Deflect,
            BossCounterWeakness::JumpVault,
        ],
        phase_count: 3,
        p1_name_en: "Iron-Lion Shoulder-Check",
        p1_name_zh: "铁狮贴山靠",
        p1_shape: BossTelegraphArchetype::RadialShockwave,
        p1_counter: BossCounterWeakness::SeeThrough,
        p2_name_en: "Changlu Brine-Blade Flurry",
        p2_name_zh: "长芦卤铁连斩",
        p2_shape: BossTelegraphArchetype::CrossSlashes,
        p2_counter: BossCounterWeakness::Deflect,
        p3_name_en: "Bohai Salt-Tide Shatter",
        p3_name_zh: "渤海盐潮震地扫",
        p3_shape: BossTelegraphArchetype::LowArcSweep,
        p3_counter: BossCounterWeakness::JumpVault,
        max_hp: 1_500,
        max_poise: 530,
        atk_dmg: 88,
        arena_offset_x_mm: -32_000,
        arena_offset_z_mm: -28_000,
        arena_clearance_radius_mm: 14_500,
        loot_drop_tier: 5,
        unique_relic_en: "Cangzhou Cast-Iron Lion Broadsword",
        unique_relic_zh: "沧州铁狮镇海大刀",
    },
    // R30 — Luzhou Tea Post (Wave 5B, Huainanxi Circuit)
    BossBlueprintSeed {
        region: WorldRegionId::LuzhouTeaPost,
        region_index: 30,
        wave: 5,
        boss_code: "boss.luzhou.tea_horse_ghost_courier",
        title_en: "Tea-Horse Ghost-Courier · Ma Qianli",
        title_zh: "茶马夺命急使 · 马千里",
        menpai_affinity: MenpaiId::Xiaoyao,
        menpai_style_en: "Express-Courier Twin-Daggers & Iron-Stirrup Whip",
        menpai_style_zh: "急脚递双匕马鞭流",
        preferred_weapon_counter: WeaponClass::Shuangbi,
        telegraph_signature_en: "Relay Bell Toll -> Blinding Dash-Stab & Whip Snare",
        telegraph_signature_zh: "急递铜铃疾响 · 残影疾刺接铁鞭锁喉",
        counter_weaknesses: &[BossCounterWeakness::Mikiri, BossCounterWeakness::SeeThrough],
        phase_count: 2,
        p1_name_en: "Eight-Hundred-Li Express Thrust",
        p1_name_zh: "八百里加急突刺",
        p1_shape: BossTelegraphArchetype::LinearThrust,
        p1_counter: BossCounterWeakness::Mikiri,
        p2_name_en: "Huainan Iron-Whip Shadow Snare",
        p2_name_zh: "淮南夺命鞭影",
        p2_shape: BossTelegraphArchetype::ChainPullCone,
        p2_counter: BossCounterWeakness::SeeThrough,
        p3_name_en: "",
        p3_name_zh: "",
        p3_shape: BossTelegraphArchetype::LinearThrust,
        p3_counter: BossCounterWeakness::Mikiri,
        max_hp: 1_240,
        max_poise: 410,
        atk_dmg: 84,
        arena_offset_x_mm: 30_000,
        arena_offset_z_mm: 30_000,
        arena_clearance_radius_mm: 12_800,
        loot_drop_tier: 4,
        unique_relic_en: "Luzhou Express-Relay Twin Daggers",
        unique_relic_zh: "庐州急递追风双匕",
    },
    // R31 — Zigong Salt Well (Wave 5B, Zizhou Circuit)
    BossBlueprintSeed {
        region: WorldRegionId::ZigongSaltWell,
        region_index: 31,
        wave: 5,
        boss_code: "boss.zigong.fire_well_sovereign",
        title_en: "Deep-Bore Fire-Well Sovereign · Zhuo Yanlong",
        title_zh: "卓筒火井尊主 · 卓炎龙",
        menpai_affinity: MenpaiId::DaliTianlong,
        menpai_style_en: "Zhuotong Methane-Flame Spear & Bamboo-Derrick Counterweight",
        menpai_style_zh: "卓筒火井炎枪天车流",
        preferred_weapon_counter: WeaponClass::Qiang,
        telegraph_signature_en: "Well-Gas Ignition Roar -> Brine-Fire Sweep, Piercing Drill & Flame Ring",
        telegraph_signature_zh: "深井火气轰燃 · 炎枪扫堂·钻井突刺·火卤星环",
        counter_weaknesses: &[
            BossCounterWeakness::JumpVault,
            BossCounterWeakness::Deflect,
            BossCounterWeakness::Mikiri,
        ],
        phase_count: 3,
        p1_name_en: "Bamboo-Derrick Low Sweep",
        p1_name_zh: "卓筒天车低扫",
        p1_shape: BossTelegraphArchetype::LowArcSweep,
        p1_counter: BossCounterWeakness::JumpVault,
        p2_name_en: "Iron-Bit Deep-Bore Thrust",
        p2_name_zh: "铁锉凿井突刺",
        p2_shape: BossTelegraphArchetype::LinearThrust,
        p2_counter: BossCounterWeakness::Mikiri,
        p3_name_en: "Natural-Gas Crimson Eruption",
        p3_name_zh: "火井炎龙连环枪",
        p3_shape: BossTelegraphArchetype::FlameColumnRing,
        p3_counter: BossCounterWeakness::Deflect,
        max_hp: 1_540,
        max_poise: 540,
        atk_dmg: 90,
        arena_offset_x_mm: -34_000,
        arena_offset_z_mm: 30_000,
        arena_clearance_radius_mm: 15_500,
        loot_drop_tier: 5,
        unique_relic_en: "Zhuotong Bore-Flame Dragon Spear",
        unique_relic_zh: "卓筒火井钻龙枪",
    },
];

const OUTER_CRYPT_SEEDS: [CryptBlueprintSeed; OUTER_WAVE4_5B_CITY_COUNT] = [
    // R22 — Hengshan Yuelu
    CryptBlueprintSeed {
        region: WorldRegionId::HengshanYuelu,
        region_index: 22,
        wave: 4,
        crypt_code: "crypt.hengshan.zhurong_ember_vault",
        name_en: "Zhurong Ember-Stele Secret Crypt",
        name_zh: "祝融火碑秘窟",
        entrance_offset_x_mm: 36_000,
        entrance_offset_z_mm: 34_000,
        trigger: CryptDiscoveryTrigger::BellResonance,
        trigger_clue_en: "Strike the Maple Pavilion bronze bell three times at dusk to slide the bluestone slab",
        trigger_clue_zh: "暮时三击爱晚古铜钟，石阶暗板随之裂开",
        underground_depth_mm: 11_500,
        entry_room_en: "Maple-Ash Descent Vault",
        entry_room_zh: "赤枫灰烬前室",
        puzzle_room_en: "Five-Peak Acoustic Bell Chamber",
        puzzle_room_zh: "五峰鸣钟机关室",
        sanctum_room_en: "Zhurong Fire-Stele Reliquary Sanctum",
        sanctum_room_zh: "祝融火碑遗珍圣殿",
        has_fourth_shortcut_gallery: true,
        shortcut_label_en: "Yuelu Well-Shaft Iron Ladder Shortcut",
        shortcut_label_zh: "岳麓古井铁梯捷径",
        prop_kinds: [
            (
                PropKind::IncenseCenser,
                SubstanceKind::CoalCharcoal,
                "Ember Tripod Censer",
                "余烬青铜炉",
            ),
            (
                PropKind::WineJar,
                SubstanceKind::LampOil,
                "Pine-Oil Offering Jar",
                "松油供坛",
            ),
            (
                PropKind::TimberCrate,
                SubstanceKind::SeasonedTimber,
                "Sutra Rubbing Crate",
                "拓片木箱",
            ),
            (
                PropKind::BronzeBrazier,
                SubstanceKind::CoalCharcoal,
                "Zhurong Hearth Brazier",
                "祝融炭火盆",
            ),
            (
                PropKind::AmphoraCluster,
                SubstanceKind::GlazedCeramic,
                "Clay Ritual Amphorae",
                "祭器陶瓮",
            ),
            (
                PropKind::WeaponRack,
                SubstanceKind::WroughtIron,
                "Rusted Sword Rack",
                "古剑残架",
            ),
            (
                PropKind::FirewoodStack,
                SubstanceKind::DriedThatch,
                "Charred Maple Kindling",
                "干枫引火柴",
            ),
        ],
    },
    // R23 — Jianmen Pass
    CryptBlueprintSeed {
        region: WorldRegionId::JianmenPass,
        region_index: 23,
        wave: 4,
        crypt_code: "crypt.jianmen.golden_ox_arsenal_catacomb",
        name_en: "Golden-Ox Cliff Arsenal Catacomb",
        name_zh: "金牛栈道玄械窟",
        entrance_offset_x_mm: -38_000,
        entrance_offset_z_mm: -34_000,
        trigger: CryptDiscoveryTrigger::MechanismLever,
        trigger_clue_en: "Pull the cliff-edge iron winch hidden behind the shattered beacon parapet",
        trigger_clue_zh: "拉动烽燧残垣后的绝壁铁掣，开启栈道地宫",
        underground_depth_mm: 13_200,
        entry_room_en: "Cliff-Trestle Entry Vault",
        entry_room_zh: "悬栈暗门前厅",
        puzzle_room_en: "Counterweight Crossbow-Lock Gallery",
        puzzle_room_zh: "连弩配重机关廊",
        sanctum_room_en: "Shu-Road Iron-Armory Sanctum",
        sanctum_room_zh: "蜀道玄械藏锋殿",
        has_fourth_shortcut_gallery: true,
        shortcut_label_en: "Plank-Road Rope Hoist Exit Shortcut",
        shortcut_label_zh: "栈道绞盘升井捷径",
        prop_kinds: [
            (
                PropKind::TimberCrate,
                SubstanceKind::BlackPowder,
                "Signal-Powder Crate",
                "烽火黑药箱",
            ),
            (
                PropKind::WeaponRack,
                SubstanceKind::WroughtIron,
                "Crossbow Bolt Rack",
                "连弩箭架",
            ),
            (
                PropKind::OilPressVat,
                SubstanceKind::LampOil,
                "Garrison Pitch Vat",
                "守城猛火油缸",
            ),
            (
                PropKind::TimberCrate,
                SubstanceKind::SeasonedTimber,
                "Plank-Repair Timber Box",
                "栈道修木箱",
            ),
            (
                PropKind::WineJar,
                SubstanceKind::FermentedLiquor,
                "Soldier Firewater Jar",
                "边关烈酒坛",
            ),
            (
                PropKind::BronzeBrazier,
                SubstanceKind::CoalCharcoal,
                "Tunnel Coal Brazier",
                "暗道炭盆",
            ),
            (
                PropKind::CargoBale,
                SubstanceKind::DriedThatch,
                "Beacon Wolf-Smoke Bundle",
                "狼烟干草捆",
            ),
        ],
    },
    // R24 — Baidi Three Gorges
    CryptBlueprintSeed {
        region: WorldRegionId::BaidiThreeGorges,
        region_index: 24,
        wave: 4,
        crypt_code: "crypt.baidi.eight_trigram_gorge_crypt",
        name_en: "Submerged Eight-Trigram Gorge Crypt",
        name_zh: "八阵沉江水冢",
        entrance_offset_x_mm: 38_000,
        entrance_offset_z_mm: 32_000,
        trigger: CryptDiscoveryTrigger::PressurePlate,
        trigger_clue_en: "Step onto the Eight-Trigram river stones in Qian-Kan-Gen order to drain the crypt stair",
        trigger_clue_zh: "按乾坎艮序踏动江滩八阵石，排空暗阶积水",
        underground_depth_mm: 14_800,
        entry_room_en: "Qutang Floodgate Entry Vault",
        entry_room_zh: "瞿塘水闸前室",
        puzzle_room_en: "Eight-Trigram Sluice-Stone Chamber",
        puzzle_room_zh: "八阵水石机关厅",
        sanctum_room_en: "Iron-Chain Warlord Reliquary Sanctum",
        sanctum_room_zh: "锁江战将遗冢主殿",
        has_fourth_shortcut_gallery: true,
        shortcut_label_en: "Gorge Cliffside Dry-Drain Shortcut",
        shortcut_label_zh: "夔门崖壁暗渠捷径",
        prop_kinds: [
            (
                PropKind::WaterCistern,
                SubstanceKind::PureWater,
                "Gorge Tide Cistern",
                "江潮蓄水缸",
            ),
            (
                PropKind::AmphoraCluster,
                SubstanceKind::GlazedCeramic,
                "Sunken Barge Amphorae",
                "沉船青釉坛",
            ),
            (
                PropKind::TimberCrate,
                SubstanceKind::SeasonedTimber,
                "Iron-Link Spare Crate",
                "锁江链环箱",
            ),
            (
                PropKind::WineJar,
                SubstanceKind::LampOil,
                "River-Beacon Oil Jar",
                "航灯桐油罐",
            ),
            (
                PropKind::WeaponRack,
                SubstanceKind::WroughtIron,
                "Gorge Boarding-Hook Rack",
                "水战铁钩架",
            ),
            (
                PropKind::BronzeBrazier,
                SubstanceKind::CoalCharcoal,
                "Damp-Clearing Brazier",
                "驱湿炭火盆",
            ),
            (
                PropKind::CargoBale,
                SubstanceKind::WovenSilk,
                "Waterlogged Shu-Silk Bale",
                "巴蜀锦绸捆",
            ),
        ],
    },
    // R25 — Jingdezhen Kiln
    CryptBlueprintSeed {
        region: WorldRegionId::JingdezhenKiln,
        region_index: 25,
        wave: 5,
        crypt_code: "crypt.jingdezhen.sunken_qingbai_kiln_vault",
        name_en: "Sunken Qingbai Celadon Kiln-Vault",
        name_zh: "御窑幽火瓷陵",
        entrance_offset_x_mm: 36_000,
        entrance_offset_z_mm: 36_000,
        trigger: CryptDiscoveryTrigger::OpticalMirror,
        trigger_clue_en: "Reflect midday sunlight off three glazed celadon mirrors onto the dragon-kiln flue seal",
        trigger_clue_zh: "借三面影青铜镜引日光直射龙窑暗封",
        underground_depth_mm: 9_600,
        entry_room_en: "Collapsed Sagger Entry Vault",
        entry_room_zh: "废匣钵前窖",
        puzzle_room_en: "Glaze-Prism Optical Mirror Chamber",
        puzzle_room_zh: "影青聚光镜阵室",
        sanctum_room_en: "Imperial Dragon-Kiln Reliquary Sanctum",
        sanctum_room_zh: "御窑龙火圣殿",
        has_fourth_shortcut_gallery: false,
        shortcut_label_en: "Kiln Chimney Spiral-Stair Shortcut",
        shortcut_label_zh: "窑烟暗梯捷径",
        prop_kinds: [
            (
                PropKind::AmphoraCluster,
                SubstanceKind::GlazedCeramic,
                "Defect Qingbai Vase Stack",
                "影青试窑瓷堆",
            ),
            (
                PropKind::WaterCistern,
                SubstanceKind::PureWater,
                "Kaolin Slip Vat",
                "高岭瓷浆缸",
            ),
            (
                PropKind::TimberCrate,
                SubstanceKind::SeasonedTimber,
                "Pine-Wood Fuel Crate",
                "窑柴松木箱",
            ),
            (
                PropKind::WineJar,
                SubstanceKind::LampOil,
                "Glaze-Flux Oil Jar",
                "助熔桐油罐",
            ),
            (
                PropKind::HerbDryingRack,
                SubstanceKind::SeasonedTimber,
                "Unfired Biscuit Rack",
                "素坯木架",
            ),
            (
                PropKind::BronzeBrazier,
                SubstanceKind::CoalCharcoal,
                "Test-Firing Brazier",
                "试火炭炉",
            ),
            (
                PropKind::JadeDisplayPedestal,
                SubstanceKind::CrystallineJade,
                "Cracked Tribute Pedestal",
                "贡瓷玉座",
            ),
        ],
    },
    // R26 — Wuchang Yellow Crane
    CryptBlueprintSeed {
        region: WorldRegionId::WuchangYellowCrane,
        region_index: 26,
        wave: 5,
        crypt_code: "crypt.wuchang.chu_bronze_bell_sanctum",
        name_en: "Chu Bronze-Bell Riverbed Sanctum",
        name_zh: "荆楚古钟江底窟",
        entrance_offset_x_mm: -36_000,
        entrance_offset_z_mm: 36_000,
        trigger: CryptDiscoveryTrigger::BellResonance,
        trigger_clue_en: "Resonate the patinated Chu chime-bells in Gong-Shang-Jue harmony beneath Snake Hill",
        trigger_clue_zh: "依宫商角律敲响蛇山楚编钟，启开江底暗窟",
        underground_depth_mm: 12_400,
        entry_room_en: "Snake-Hill Stone-Stele Vault",
        entry_room_zh: "蛇山碑林前窟",
        puzzle_room_en: "Twelve-Pitch Chu Chime Chamber",
        puzzle_room_zh: "十二律编钟机关室",
        sanctum_room_en: "Yellow-Crane Riverbed Reliquary Sanctum",
        sanctum_room_zh: "黄鹤江底藏器圣殿",
        has_fourth_shortcut_gallery: true,
        shortcut_label_en: "Yangtze Bluff Lift-Shaft Shortcut",
        shortcut_label_zh: "江崖暗井捷径",
        prop_kinds: [
            (
                PropKind::BronzeBellStand,
                SubstanceKind::CastBronze,
                "Cracked Chu Bell Stand",
                "古楚铜钟架",
            ),
            (
                PropKind::WineVat,
                SubstanceKind::FermentedLiquor,
                "Jingchu Yellow-Wine Vat",
                "荆楚陈酿酒坛",
            ),
            (
                PropKind::IncenseCenser,
                SubstanceKind::HerbalResin,
                "Crane-Plume Incense Burner",
                "鹤羽熏香炉",
            ),
            (
                PropKind::ScrollBookshelf,
                SubstanceKind::SeasonedTimber,
                "Poetry Bamboo-Slip Rack",
                "楚辞竹简架",
            ),
            (
                PropKind::AmphoraCluster,
                SubstanceKind::GlazedCeramic,
                "Lacquer Ritual Jars",
                "漆绘礼陶坛",
            ),
            (
                PropKind::BronzeBrazier,
                SubstanceKind::CoalCharcoal,
                "Acoustic Hall Brazier",
                "律堂暖炭盆",
            ),
            (
                PropKind::TimberCrate,
                SubstanceKind::WovenSilk,
                "Silk Banner Offering Box",
                "幡帛礼箱",
            ),
        ],
    },
    // R27 — Lushan White Deer
    CryptBlueprintSeed {
        region: WorldRegionId::LushanWhiteDeer,
        region_index: 27,
        wave: 5,
        crypt_code: "crypt.lushan.white_deer_sutra_cavern",
        name_en: "White Deer Grotto Sutra-Spring Cavern",
        name_zh: "白鹿洞泉藏经窟",
        entrance_offset_x_mm: -34_000,
        entrance_offset_z_mm: 38_000,
        trigger: CryptDiscoveryTrigger::OpticalMirror,
        trigger_clue_en: "Focus mountain skylight through the stream-bridge bronze mirrors onto the White Deer stele",
        trigger_clue_zh: "转贯道溪畔铜镜引天光照白鹿石碑，洞门自开",
        underground_depth_mm: 10_800,
        entry_room_en: "Cloud-Spring Mossy Vestibule",
        entry_room_zh: "云泉青苔前室",
        puzzle_room_en: "Five-Elders Sundial Mirror Chamber",
        puzzle_room_zh: "五老峰日晷镜阵室",
        sanctum_room_en: "White-Deer Sealed Sutra Sanctum",
        sanctum_room_zh: "白鹿封经密殿",
        has_fourth_shortcut_gallery: false,
        shortcut_label_en: "Stream-Bridge Waterfall Crevice Shortcut",
        shortcut_label_zh: "溪桥瀑后暗隙捷径",
        prop_kinds: [
            (
                PropKind::ScrollBookshelf,
                SubstanceKind::SeasonedTimber,
                "Water-Stained Canon Rack",
                "残卷书架",
            ),
            (
                PropKind::WaterCistern,
                SubstanceKind::PureWater,
                "Alpine Spring Basin",
                "山泉石缸",
            ),
            (
                PropKind::IncenseCenser,
                SubstanceKind::HerbalResin,
                "Pine-Resin Censer",
                "松脂青铜炉",
            ),
            (
                PropKind::TeaKettleStove,
                SubstanceKind::CoalCharcoal,
                "Hermit Charcoal Stove",
                "隐士茶炉",
            ),
            (
                PropKind::AmphoraCluster,
                SubstanceKind::GlazedCeramic,
                "Ink-Stone Jar Cluster",
                "墨锭陶罐",
            ),
            (
                PropKind::HerbDryingRack,
                SubstanceKind::HerbalResin,
                "Lushan Cloud-Herb Rack",
                "庐山灵草架",
            ),
            (
                PropKind::TimberCrate,
                SubstanceKind::SeasonedTimber,
                "Woodblock Plate Chest",
                "雕版木箱",
            ),
        ],
    },
    // R28 — Bianhe Canal Lock
    CryptBlueprintSeed {
        region: WorldRegionId::BianheCanalLock,
        region_index: 28,
        wave: 5,
        crypt_code: "crypt.bianhe.under_sluice_contraband_vault",
        name_en: "Bianhe Under-Sluice Contraband Vault",
        name_zh: "汴渠闸底暗漕库",
        entrance_offset_x_mm: -36_000,
        entrance_offset_z_mm: -34_000,
        trigger: CryptDiscoveryTrigger::MechanismLever,
        trigger_clue_en: "Engage both dry-dock sluice ratchets to lower the hidden iron inspection hatch",
        trigger_clue_zh: "扳动旱闸双铁掣，降下闸底隐秘暗门",
        underground_depth_mm: 8_800,
        entry_room_en: "Silt-Drain Inspection Vault",
        entry_room_zh: "清淤暗涵前室",
        puzzle_room_en: "Twin-Winch Water-Level Chamber",
        puzzle_room_zh: "双轮水则机关室",
        sanctum_room_en: "Smuggler Grain-Tribute Reliquary Sanctum",
        sanctum_room_zh: "暗漕私粮秘库主殿",
        has_fourth_shortcut_gallery: true,
        shortcut_label_en: "Canal Quay Bolted Trapdoor Shortcut",
        shortcut_label_zh: "运河石岸暗门捷径",
        prop_kinds: [
            (
                PropKind::TimberCrate,
                SubstanceKind::SeasonedTimber,
                "Contraband Grain Crate",
                "私运漕粮箱",
            ),
            (
                PropKind::WineJar,
                SubstanceKind::FermentedLiquor,
                "Tax-Evaded Liquor Jar",
                "私酒封坛",
            ),
            (
                PropKind::OilPressVat,
                SubstanceKind::LampOil,
                "Waterproofing Tung-Oil Vat",
                "刷船桐油缸",
            ),
            (
                PropKind::CargoBale,
                SubstanceKind::DriedThatch,
                "Coiled Hemp Tow-Rope",
                "麻绳缆捆",
            ),
            (
                PropKind::WeaponRack,
                SubstanceKind::WroughtIron,
                "Barge-Guard Hook Rack",
                "水手铁钩架",
            ),
            (
                PropKind::WaterCistern,
                SubstanceKind::PureWater,
                "Sluice Bilge Cistern",
                "闸底渗水缸",
            ),
            (
                PropKind::BronzeBrazier,
                SubstanceKind::CoalCharcoal,
                "Night-Watch Coal Pan",
                "守夜煤盆",
            ),
        ],
    },
    // R29 — Cangzhou Salt Granary
    CryptBlueprintSeed {
        region: WorldRegionId::CangzhouSaltGranary,
        region_index: 29,
        wave: 5,
        crypt_code: "crypt.cangzhou.iron_lion_salt_cistern",
        name_en: "Cast-Iron Lion Subterranean Salt-Cistern",
        name_zh: "铁狮镇海盐窖陵",
        entrance_offset_x_mm: 38_000,
        entrance_offset_z_mm: -34_000,
        trigger: CryptDiscoveryTrigger::PressurePlate,
        trigger_clue_en: "Balance heavy salt-sacks across the nine-grid assay stones beside the Iron Lion pedestal",
        trigger_clue_zh: "以盐袋压稳铁狮座旁九宫验秤石板，开启地窖",
        underground_depth_mm: 10_400,
        entry_room_en: "Sea-Salt Assay Entry Vault",
        entry_room_zh: "海盐验窖前厅",
        puzzle_room_en: "Nine-Scale Counterweight Chamber",
        puzzle_room_zh: "九宫盐秤机关室",
        sanctum_room_en: "Iron-Lion Imperial Salt Vault Sanctum",
        sanctum_room_zh: "铁狮御盐藏宝圣殿",
        has_fourth_shortcut_gallery: true,
        shortcut_label_en: "Granary Cellar Iron-Grate Shortcut",
        shortcut_label_zh: "盐仓地窖铁栅捷径",
        prop_kinds: [
            (
                PropKind::TimberCrate,
                SubstanceKind::SeasonedTimber,
                "Crystallized Salt Box",
                "海盐封箱",
            ),
            (
                PropKind::WaterCistern,
                SubstanceKind::PureWater,
                "Saturated Brine Vat",
                "浓卤铜缸",
            ),
            (
                PropKind::WeaponRack,
                SubstanceKind::WroughtIron,
                "Salt-Smuggler Sabers",
                "盐枭兵械架",
            ),
            (
                PropKind::WineJar,
                SubstanceKind::LampOil,
                "Bohai Lamp-Oil Jar",
                "渔灯油坛",
            ),
            (
                PropKind::CargoBale,
                SubstanceKind::DriedThatch,
                "Reed-Mat Salt Sack",
                "芦席盐包",
            ),
            (
                PropKind::BronzeBrazier,
                SubstanceKind::CoalCharcoal,
                "Salt-Drying Brazier",
                "烘盐炭火盆",
            ),
            (
                PropKind::AmphoraCluster,
                SubstanceKind::GlazedCeramic,
                "Sealed Brine Amphorae",
                "封卤陶瓮",
            ),
        ],
    },
    // R30 — Luzhou Tea Post
    CryptBlueprintSeed {
        region: WorldRegionId::LuzhouTeaPost,
        region_index: 30,
        wave: 5,
        crypt_code: "crypt.luzhou.huainan_courier_catacomb",
        name_en: "Huainan Post-Road Courier Catacomb",
        name_zh: "淮南驿道暗递窟",
        entrance_offset_x_mm: -36_000,
        entrance_offset_z_mm: 34_000,
        trigger: CryptDiscoveryTrigger::MechanismLever,
        trigger_clue_en: "Twist the iron hitching ring in the deserted courier stable to unlatch the tunnel stair",
        trigger_clue_zh: "旋动废马厩暗桩铁环，显露地下密递通道",
        underground_depth_mm: 9_200,
        entry_room_en: "Courier Saddle-Cellar Vault",
        entry_room_zh: "驿马鞍具前窖",
        puzzle_room_en: "Tallied Seal-Lock Dispatch Chamber",
        puzzle_room_zh: "勘合符节机关室",
        sanctum_room_en: "Tea-Horse Secret Ledger Sanctum",
        sanctum_room_zh: "茶马密档圣殿",
        has_fourth_shortcut_gallery: false,
        shortcut_label_en: "Post-Road Dry-Well Exit Shortcut",
        shortcut_label_zh: "官道枯井捷径",
        prop_kinds: [
            (
                PropKind::CargoBale,
                SubstanceKind::DriedThatch,
                "Pressed Brick-Tea Bale",
                "紧压砖茶捆",
            ),
            (
                PropKind::TimberCrate,
                SubstanceKind::SeasonedTimber,
                "Sealed Dispatch Chest",
                "急递密箱",
            ),
            (
                PropKind::WineJar,
                SubstanceKind::FermentedLiquor,
                "Huainan Rice-Wine Jar",
                "淮南米酒坛",
            ),
            (
                PropKind::OilPressVat,
                SubstanceKind::LampOil,
                "Night-Ride Lantern Oil",
                "夜驰灯油缸",
            ),
            (
                PropKind::ScrollBookshelf,
                SubstanceKind::SeasonedTimber,
                "Post-Station Tally Rack",
                "驿站符册架",
            ),
            (
                PropKind::WeaponRack,
                SubstanceKind::WroughtIron,
                "Courier Whip & Dagger Rack",
                "驿使兵刃架",
            ),
            (
                PropKind::TeaKettleStove,
                SubstanceKind::CoalCharcoal,
                "Brick-Tea Hearth Stove",
                "煮茶火炉",
            ),
        ],
    },
    // R31 — Zigong Salt Well
    CryptBlueprintSeed {
        region: WorldRegionId::ZigongSaltWell,
        region_index: 31,
        wave: 5,
        crypt_code: "crypt.zigong.zhuotong_methane_cavern",
        name_en: "Zhuotong Deep-Bore Brine & Methane Cavern",
        name_zh: "卓筒深井火卤秘窟",
        entrance_offset_x_mm: 36_000,
        entrance_offset_z_mm: 36_000,
        trigger: CryptDiscoveryTrigger::OpticalMirror,
        trigger_clue_en: "Angle three polished bamboo-frame bronze mirrors down the capped salt bore to unseal the cavern",
        trigger_clue_zh: "以竹架铜镜分光射入废盐井口，启开深层火卤秘窟",
        underground_depth_mm: 18_000,
        entry_room_en: "Bamboo-Casing Borehole Vault",
        entry_room_zh: "楠竹井筒前窟",
        puzzle_room_en: "Gas-Vent Optical Mirror Chamber",
        puzzle_room_zh: "火气镜阵机关室",
        sanctum_room_en: "Deep-Brine Fire-Well Reliquary Sanctum",
        sanctum_room_zh: "深井火卤遗珍圣殿",
        has_fourth_shortcut_gallery: true,
        shortcut_label_en: "Zhuotong Bamboo-Winch Derrick Shortcut",
        shortcut_label_zh: "卓筒天车绞井捷径",
        prop_kinds: [
            (
                PropKind::OilPressVat,
                SubstanceKind::LampOil,
                "Seeping Bitumen-Oil Vat",
                "井底石漆油缸",
            ),
            (
                PropKind::WaterCistern,
                SubstanceKind::PureWater,
                "Yellow-Brine Settling Vat",
                "黄卤澄清缸",
            ),
            (
                PropKind::FirewoodStack,
                SubstanceKind::SeasonedTimber,
                "Oiled Bamboo Pipe Stack",
                "油竹盐管垛",
            ),
            (
                PropKind::TimberCrate,
                SubstanceKind::BlackPowder,
                "Bore-Blasting Powder Box",
                "凿岩黑药箱",
            ),
            (
                PropKind::AlchemyFurnace,
                SubstanceKind::CoalCharcoal,
                "Methane Brine Pan Hearth",
                "火井熬盐炉",
            ),
            (
                PropKind::AmphoraCluster,
                SubstanceKind::GlazedCeramic,
                "Snow-Salt Crystal Jars",
                "雪花盐晶陶坛",
            ),
            (
                PropKind::WeaponRack,
                SubstanceKind::WroughtIron,
                "Iron Drill-Bit Rack",
                "凿井铁锉架",
            ),
        ],
    },
];

fn macro_pad_for_region(region: WorldRegionId) -> Option<&'static MacroPadExclusionZone> {
    MACRO_PAD_EXCLUSION_ZONES
        .iter()
        .find(|z| z.region == region)
}

fn build_boss_from_seed(seed: &BossBlueprintSeed) -> OuterBossSpec {
    let zone = macro_pad_for_region(seed.region)
        .expect("Every Wave 4-5B region must have a registered MacroPadExclusionZone");
    let interior = build_macro_city_interior(seed.region)
        .expect("Every Wave 4-5B region must have a registered MacroCityInterior");

    let phases = if seed.phase_count >= 3 {
        vec![
            BossPhaseSpec {
                phase_index: 1,
                name_en: seed.p1_name_en.to_owned(),
                name_zh: seed.p1_name_zh.to_owned(),
                hp_share_bps: 3_200,
                poise_share_bps: 3_200,
                aggression_bps: 9_600,
                perilous_freq_bps: 4_200,
                telegraph_window_ticks: 36,
                telegraph_shape: seed.p1_shape,
                primary_counter: seed.p1_counter,
            },
            BossPhaseSpec {
                phase_index: 2,
                name_en: seed.p2_name_en.to_owned(),
                name_zh: seed.p2_name_zh.to_owned(),
                hp_share_bps: 3_400,
                poise_share_bps: 3_400,
                aggression_bps: 10_400,
                perilous_freq_bps: 4_600,
                telegraph_window_ticks: 30,
                telegraph_shape: seed.p2_shape,
                primary_counter: seed.p2_counter,
            },
            BossPhaseSpec {
                phase_index: 3,
                name_en: seed.p3_name_en.to_owned(),
                name_zh: seed.p3_name_zh.to_owned(),
                hp_share_bps: 3_400,
                poise_share_bps: 3_400,
                aggression_bps: 11_200,
                perilous_freq_bps: 5_000,
                telegraph_window_ticks: 26,
                telegraph_shape: seed.p3_shape,
                primary_counter: seed.p3_counter,
            },
        ]
    } else {
        vec![
            BossPhaseSpec {
                phase_index: 1,
                name_en: seed.p1_name_en.to_owned(),
                name_zh: seed.p1_name_zh.to_owned(),
                hp_share_bps: 4_800,
                poise_share_bps: 4_800,
                aggression_bps: 9_800,
                perilous_freq_bps: 4_300,
                telegraph_window_ticks: 34,
                telegraph_shape: seed.p1_shape,
                primary_counter: seed.p1_counter,
            },
            BossPhaseSpec {
                phase_index: 2,
                name_en: seed.p2_name_en.to_owned(),
                name_zh: seed.p2_name_zh.to_owned(),
                hp_share_bps: 5_200,
                poise_share_bps: 5_200,
                aggression_bps: 10_800,
                perilous_freq_bps: 4_900,
                telegraph_window_ticks: 28,
                telegraph_shape: seed.p2_shape,
                primary_counter: seed.p2_counter,
            },
        ]
    };

    OuterBossSpec {
        region: seed.region,
        region_index: seed.region_index,
        wave: seed.wave,
        boss_code: seed.boss_code.to_owned(),
        title_en: seed.title_en.to_owned(),
        title_zh: seed.title_zh.to_owned(),
        menpai_affinity: seed.menpai_affinity,
        menpai_style_en: seed.menpai_style_en.to_owned(),
        menpai_style_zh: seed.menpai_style_zh.to_owned(),
        preferred_weapon_counter: seed.preferred_weapon_counter,
        telegraph_signature_en: seed.telegraph_signature_en.to_owned(),
        telegraph_signature_zh: seed.telegraph_signature_zh.to_owned(),
        counter_weaknesses: seed.counter_weaknesses.to_vec(),
        phases,
        max_hp: seed.max_hp,
        max_poise: seed.max_poise,
        atk_dmg: seed.atk_dmg,
        arena_center_x_mm: zone.pad_center_x_mm + seed.arena_offset_x_mm,
        arena_center_z_mm: zone.pad_center_z_mm + seed.arena_offset_z_mm,
        arena_elev_mm: interior.base_elev_mm,
        arena_clearance_radius_mm: seed.arena_clearance_radius_mm,
        loot_drop_tier: seed.loot_drop_tier,
        unique_relic_en: seed.unique_relic_en.to_owned(),
        unique_relic_zh: seed.unique_relic_zh.to_owned(),
    }
}

fn build_crypt_from_seed(seed: &CryptBlueprintSeed) -> SecretCryptEntranceSpec {
    let zone = macro_pad_for_region(seed.region)
        .expect("Every Wave 4-5B region must have a registered MacroPadExclusionZone");
    let interior = build_macro_city_interior(seed.region)
        .expect("Every Wave 4-5B region must have a registered MacroCityInterior");

    let entrance_x_mm = zone.pad_center_x_mm + seed.entrance_offset_x_mm;
    let entrance_z_mm = zone.pad_center_z_mm + seed.entrance_offset_z_mm;

    let make_prop = |id: u16, idx: usize, lx: i32, lz: i32, hp: u16| -> DestructibleCryptProp {
        let (kind, substance, en, zh) = seed.prop_kinds[idx];
        DestructibleCryptProp {
            prop_id: id,
            kind,
            substance,
            label_en: en.to_owned(),
            label_zh: zh.to_owned(),
            local_x_mm: lx,
            local_z_mm: lz,
            hp_points: hp,
        }
    };

    let mut rooms = vec![
        CryptSubRoomSpec {
            room_id: 0,
            role: CryptRoomRole::EntryVault,
            name_en: seed.entry_room_en.to_owned(),
            name_zh: seed.entry_room_zh.to_owned(),
            span_x_mm: 8_400,
            span_z_mm: 7_200,
            ceiling_mm: 3_800,
            connected_to: if seed.has_fourth_shortcut_gallery {
                vec![1, 3]
            } else {
                vec![1]
            },
            destructible_props: vec![
                make_prop(1, 0, -2_600, 1_800, 35),
                make_prop(2, 1, 2_600, 1_800, 25),
            ],
        },
        CryptSubRoomSpec {
            room_id: 1,
            role: CryptRoomRole::PuzzleChamber,
            name_en: seed.puzzle_room_en.to_owned(),
            name_zh: seed.puzzle_room_zh.to_owned(),
            span_x_mm: 10_800,
            span_z_mm: 9_600,
            ceiling_mm: 4_200,
            connected_to: vec![0, 2],
            destructible_props: vec![
                make_prop(3, 2, -3_800, -2_400, 40),
                make_prop(4, 3, 3_800, -2_400, 45),
                make_prop(5, 4, 0, 3_200, 30),
            ],
        },
        CryptSubRoomSpec {
            room_id: 2,
            role: CryptRoomRole::ReliquaryBossSanctum,
            name_en: seed.sanctum_room_en.to_owned(),
            name_zh: seed.sanctum_room_zh.to_owned(),
            span_x_mm: 14_400,
            span_z_mm: 13_600,
            ceiling_mm: 5_200,
            connected_to: if seed.has_fourth_shortcut_gallery {
                vec![1, 3]
            } else {
                vec![1, 0]
            },
            destructible_props: vec![
                make_prop(6, 5, -5_200, -4_000, 50),
                make_prop(7, 6, 5_200, -4_000, 45),
            ],
        },
    ];

    let exit_shortcut_room_id = if seed.has_fourth_shortcut_gallery {
        rooms.push(CryptSubRoomSpec {
            room_id: 3,
            role: CryptRoomRole::ShortcutGallery,
            name_en: "Return Shortcut Gallery".to_owned(),
            name_zh: "归途暗廊捷径".to_owned(),
            span_x_mm: 6_400,
            span_z_mm: 6_000,
            ceiling_mm: 3_600,
            connected_to: vec![2, 0],
            destructible_props: vec![make_prop(8, 0, 1_800, -1_400, 30)],
        });
        3
    } else {
        2
    };

    SecretCryptEntranceSpec {
        region: seed.region,
        region_index: seed.region_index,
        wave: seed.wave,
        crypt_code: seed.crypt_code.to_owned(),
        name_en: seed.name_en.to_owned(),
        name_zh: seed.name_zh.to_owned(),
        entrance_x_mm,
        entrance_z_mm,
        surface_elev_mm: interior.base_elev_mm,
        trigger: seed.trigger,
        trigger_clue_en: seed.trigger_clue_en.to_owned(),
        trigger_clue_zh: seed.trigger_clue_zh.to_owned(),
        underground_depth_mm: seed.underground_depth_mm,
        rooms,
        has_exit_shortcut: true,
        exit_shortcut_room_id,
        exit_shortcut_x_mm: entrance_x_mm + 4_500,
        exit_shortcut_z_mm: entrance_z_mm - 3_200,
        exit_shortcut_label_en: seed.shortcut_label_en.to_owned(),
        exit_shortcut_label_zh: seed.shortcut_label_zh.to_owned(),
    }
}

/// Builds all 10 paired bespoke bosses & secret underground crypt entrances (`R22–R31`).
pub fn build_all_outer_bosses_and_crypts() -> Vec<OuterCityBossCryptPair> {
    OUTER_BOSS_SEEDS
        .iter()
        .zip(OUTER_CRYPT_SEEDS.iter())
        .map(|(b_seed, c_seed)| {
            let interior = build_macro_city_interior(b_seed.region)
                .expect("Wave 4-5B region must have MacroCityInterior");
            OuterCityBossCryptPair {
                region: b_seed.region,
                region_index: b_seed.region_index,
                wave: b_seed.wave,
                region_name_en: interior.region_name_en,
                region_name_zh: interior.region_name_zh,
                boss: build_boss_from_seed(b_seed),
                crypt: build_crypt_from_seed(c_seed),
            }
        })
        .collect()
}

/// Returns the bespoke `OuterBossSpec` for one outer Wave 4–5B `WorldRegionId` (`R22–R31`).
pub fn outer_boss_spec_for_region(region: WorldRegionId) -> Option<OuterBossSpec> {
    OUTER_BOSS_SEEDS
        .iter()
        .find(|s| s.region == region)
        .map(build_boss_from_seed)
}

/// Returns the `SecretCryptEntranceSpec` for one outer Wave 4–5B `WorldRegionId` (`R22–R31`).
pub fn secret_crypt_entrance_for_region(region: WorldRegionId) -> Option<SecretCryptEntranceSpec> {
    OUTER_CRYPT_SEEDS
        .iter()
        .find(|s| s.region == region)
        .map(build_crypt_from_seed)
}

// =============================================================================
// 3. Pure-Integer Validators (`validate_outer_boss`, `validate_crypt_entrance`)
// =============================================================================

/// Concrete validation defect emitted by `validate_outer_boss` or `validate_crypt_entrance`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct OuterBossCryptDefect {
    pub code: &'static str,
    pub detail_en: String,
    pub detail_zh: String,
}

/// Deterministic validation summary for a single `OuterBossSpec`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct OuterBossValidation {
    pub region: WorldRegionId,
    pub region_index: u8,
    pub boss_code: String,
    pub arena_dist_to_pad_edge_mm: i32,
    pub arena_dist_to_building_mm: i32,
    pub difficulty_curve: DifficultyCurveReport,
    pub passed: bool,
    pub defects: Vec<OuterBossCryptDefect>,
}

/// Deterministic validation summary for a single `SecretCryptEntranceSpec`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct CryptEntranceValidation {
    pub region: WorldRegionId,
    pub region_index: u8,
    pub crypt_code: String,
    pub min_doorway_separation_mm: i32,
    pub room_count: usize,
    pub reachable_room_count: usize,
    pub destructible_prop_count: usize,
    pub underground_depth_mm: i32,
    pub has_valid_exit_shortcut: bool,
    pub passed: bool,
    pub defects: Vec<OuterBossCryptDefect>,
}

/// Exact integer millimeter Euclidean distance between two 2D world points.
#[inline]
pub const fn dist_2d_mm(ax: i32, az: i32, bx: i32, bz: i32) -> i32 {
    let dx = ax as i64 - bx as i64;
    let dz = az as i64 - bz as i64;
    isqrt_u64((dx * dx + dz * dz) as u64) as i32
}

/// Exact integer millimeter distance from a point `(px, pz)` to an axis-aligned rectangle.
/// Returns `0` if the point lies inside or on the rectangle boundary.
#[inline]
pub const fn point_to_aabb_dist_mm(
    px: i32,
    pz: i32,
    min_x: i32,
    max_x: i32,
    min_z: i32,
    max_z: i32,
) -> i32 {
    let dx = if px < min_x {
        min_x as i64 - px as i64
    } else if px > max_x {
        px as i64 - max_x as i64
    } else {
        0
    };
    let dz = if pz < min_z {
        min_z as i64 - pz as i64
    } else if pz > max_z {
        pz as i64 - max_z as i64
    } else {
        0
    };
    isqrt_u64((dx * dx + dz * dz) as u64) as i32
}

/// Strictly validates a bespoke outer boss encounter against arena geometry, pad containment,
/// building clearance, phase count, Sekiro/Wukong counter weaknesses, loot tier, and the
/// deterministic skilled-vs-novice ACT difficulty-curve gate.
pub fn validate_outer_boss(boss: &OuterBossSpec, seed: u64) -> OuterBossValidation {
    let mut defects = Vec::new();
    let mut arena_dist_to_pad_edge_mm = -1;
    let mut arena_dist_to_building_mm = -1;

    if boss.title_en.trim().is_empty() || boss.title_zh.trim().is_empty() {
        defects.push(OuterBossCryptDefect {
            code: "MISSING_BOSS_TITLE",
            detail_en: "Boss must declare both EN and ZH titles".to_owned(),
            detail_zh: "首领必须具备完整中英文称号".to_owned(),
        });
    }

    if boss.counter_weaknesses.is_empty() {
        defects.push(OuterBossCryptDefect {
            code: "ZERO_COUNTER_WEAKNESSES",
            detail_en: format!(
                "Boss '{}' declares 0 Sekiro/Wukong counter weaknesses (requires >= 1)",
                boss.title_en
            ),
            detail_zh: format!("首领「{}」缺少有效破招弱点（须 >= 1）", boss.title_zh),
        });
    }

    if !(2..=3).contains(&boss.phases.len()) {
        defects.push(OuterBossCryptDefect {
            code: "INVALID_PHASE_COUNT",
            detail_en: format!(
                "Boss '{}' has {} phases (requires 2..=3)",
                boss.title_en,
                boss.phases.len()
            ),
            detail_zh: format!(
                "首领「{}」阶段数为 {}（须为 2..=3 阶）",
                boss.title_zh,
                boss.phases.len()
            ),
        });
    }

    let hp_share_sum: u32 = boss.phases.iter().map(|p| u32::from(p.hp_share_bps)).sum();
    if hp_share_sum != 10_000 {
        defects.push(OuterBossCryptDefect {
            code: "INVALID_PHASE_HP_SHARES",
            detail_en: format!("Phase HP shares sum to {hp_share_sum} bps (must equal 10_000)"),
            detail_zh: format!("阶段血量占比之和为 {hp_share_sum} bps（须等于 10_000）"),
        });
    }

    for ph in &boss.phases {
        if !(18..=90).contains(&ph.telegraph_window_ticks) {
            defects.push(OuterBossCryptDefect {
                code: "INVALID_TELEGRAPH_WINDOW",
                detail_en: format!(
                    "Phase {} telegraph window {} ticks outside fair 18..=90 range",
                    ph.phase_index, ph.telegraph_window_ticks
                ),
                detail_zh: format!(
                    "第 {} 阶预警帧窗 {} ticks 超出 18..=90 合理区间",
                    ph.phase_index, ph.telegraph_window_ticks
                ),
            });
        }
        if !boss.counter_weaknesses.contains(&ph.primary_counter) {
            defects.push(OuterBossCryptDefect {
                code: "UNLISTED_PHASE_COUNTER",
                detail_en: format!(
                    "Phase {} primary counter '{}' is missing from boss counter_weaknesses",
                    ph.phase_index,
                    ph.primary_counter.label_en()
                ),
                detail_zh: format!(
                    "第 {} 阶核心破招「{}」未登记于首领弱点表",
                    ph.phase_index,
                    ph.primary_counter.label_zh()
                ),
            });
        }
    }

    if boss.arena_clearance_radius_mm < MIN_BOSS_ARENA_RADIUS_MM {
        let code = if boss.arena_clearance_radius_mm < CRITICAL_BOSS_ARENA_RADIUS_FLOOR_MM {
            "ARENA_RADIUS_CRITICALLY_SMALL"
        } else {
            "ARENA_RADIUS_TOO_SMALL"
        };
        defects.push(OuterBossCryptDefect {
            code,
            detail_en: format!(
                "Boss '{}' arena radius {} mm < {} mm minimum",
                boss.title_en, boss.arena_clearance_radius_mm, MIN_BOSS_ARENA_RADIUS_MM
            ),
            detail_zh: format!(
                "首领「{}」战圈半径 {} mm < 最低 {} mm",
                boss.title_zh, boss.arena_clearance_radius_mm, MIN_BOSS_ARENA_RADIUS_MM
            ),
        });
    }

    if boss.loot_drop_tier < 1 || usize::from(boss.loot_drop_tier) > BOSS_DROP_TIERS.len() {
        defects.push(OuterBossCryptDefect {
            code: "INVALID_LOOT_TIER",
            detail_en: format!(
                "Loot tier {} outside valid 1..={} range",
                boss.loot_drop_tier,
                BOSS_DROP_TIERS.len()
            ),
            detail_zh: format!(
                "掉落档位 {} 超出 1..={} 范围",
                boss.loot_drop_tier,
                BOSS_DROP_TIERS.len()
            ),
        });
    }

    // Verify boss arena fits strictly inside the region's flattened macro pad plateau.
    if let Some(zone) = macro_pad_for_region(boss.region) {
        let dist_center = dist_2d_mm(
            boss.arena_center_x_mm,
            boss.arena_center_z_mm,
            zone.pad_center_x_mm,
            zone.pad_center_z_mm,
        );
        arena_dist_to_pad_edge_mm =
            zone.plateau_radius_mm - (dist_center + boss.arena_clearance_radius_mm);
        if arena_dist_to_pad_edge_mm < 0 {
            defects.push(OuterBossCryptDefect {
                code: "ARENA_OUTSIDE_REGION_PAD",
                detail_en: format!(
                    "Arena circle exceeds macro pad plateau by {} mm",
                    -arena_dist_to_pad_edge_mm
                ),
                detail_zh: format!("首领战圈超出城池平整台基 {} mm", -arena_dist_to_pad_edge_mm),
            });
        }
    } else {
        defects.push(OuterBossCryptDefect {
            code: "MISSING_REGION_PAD",
            detail_en: format!("No MacroPadExclusionZone for {:?}", boss.region),
            detail_zh: format!("区域 {:?} 缺少宏城台基定义", boss.region),
        });
    }

    // Verify boss arena does not clip into the region's flagship cutaway building.
    if let Some(interior) = build_macro_city_interior(boss.region) {
        let dist_bldg = point_to_aabb_dist_mm(
            boss.arena_center_x_mm,
            boss.arena_center_z_mm,
            interior.footprint_min_x_mm,
            interior.footprint_max_x_mm,
            interior.footprint_min_z_mm,
            interior.footprint_max_z_mm,
        );
        arena_dist_to_building_mm = dist_bldg - boss.arena_clearance_radius_mm;
        if arena_dist_to_building_mm < 2_000 {
            defects.push(OuterBossCryptDefect {
                code: "ARENA_OVERLAPS_CUTAWAY_BUILDING",
                detail_en: format!(
                    "Arena edge clears cutaway building by only {} mm (requires >= 2_000 mm)",
                    arena_dist_to_building_mm
                ),
                detail_zh: format!(
                    "首领战圈边缘距剖面主建筑仅 {} mm（须 >= 2_000 mm）",
                    arena_dist_to_building_mm
                ),
            });
        }
    }

    let difficulty_curve = evaluate_difficulty_curve(boss, seed);
    if !difficulty_curve.passes_difficulty_curve {
        let reason = difficulty_curve
            .failure_reason
            .clone()
            .unwrap_or_else(|| "Difficulty curve gate failed".to_owned());
        defects.push(OuterBossCryptDefect {
            code: "DIFFICULTY_CURVE_FAILED",
            detail_en: reason.clone(),
            detail_zh: format!("首领难度曲线校验失败：{reason}"),
        });
    }

    let passed = defects.is_empty();
    OuterBossValidation {
        region: boss.region,
        region_index: boss.region_index,
        boss_code: boss.boss_code.clone(),
        arena_dist_to_pad_edge_mm,
        arena_dist_to_building_mm,
        difficulty_curve,
        passed,
        defects,
    }
}

/// Strictly validates a secret underground crypt entrance against macro interior doorway
/// separation (`>= 3_000 mm`), plateau containment, subterranean depth (`>= 6_000 mm`),
/// `>= 3` BFS-connected subterranean rooms (`EntryVault -> PuzzleChamber -> ReliquaryBossSanctum`),
/// `>= 6` destructible indoor props, and guaranteed exit shortcut.
pub fn validate_crypt_entrance(
    crypt: &SecretCryptEntranceSpec,
    macro_interior: Option<&MacroCityInterior>,
) -> CryptEntranceValidation {
    let mut defects = Vec::new();
    let owned_interior;
    let interior_ref = match macro_interior {
        Some(i) => Some(i),
        None => {
            owned_interior = build_macro_city_interior(crypt.region);
            owned_interior.as_ref()
        }
    };

    // 1. Overworld plateau containment & doorway separation (`>= 3_000 mm`).
    if let Some(zone) = macro_pad_for_region(crypt.region) {
        if !zone.contains_flat_plateau_mm(crypt.entrance_x_mm, crypt.entrance_z_mm) {
            defects.push(OuterBossCryptDefect {
                code: "CRYPT_ENTRANCE_OUTSIDE_PAD",
                detail_en: format!(
                    "Crypt '{}' entrance ({}, {}) lies outside flat macro pad plateau",
                    crypt.name_en, crypt.entrance_x_mm, crypt.entrance_z_mm
                ),
                detail_zh: format!("暗窟「{}」入口超出平整城池台基", crypt.name_zh),
            });
        }
    } else {
        defects.push(OuterBossCryptDefect {
            code: "MISSING_REGION_PAD",
            detail_en: format!("No MacroPadExclusionZone for {:?}", crypt.region),
            detail_zh: format!("区域 {:?} 缺少宏城台基定义", crypt.region),
        });
    }

    let mut min_doorway_separation_mm = i32::MAX;
    if let Some(interior) = interior_ref {
        for dw in &interior.doorways {
            let d = dist_2d_mm(
                crypt.entrance_x_mm,
                crypt.entrance_z_mm,
                dw.center_x_mm,
                dw.center_z_mm,
            );
            min_doorway_separation_mm = min_doorway_separation_mm.min(d);
        }
        if min_doorway_separation_mm < MIN_CRYPT_DOORWAY_SEPARATION_MM {
            defects.push(OuterBossCryptDefect {
                code: "CRYPT_OVERLAPS_MACRO_DOORWAY",
                detail_en: format!(
                    "Crypt '{}' entrance is only {} mm from a macro doorway (requires >= {} mm)",
                    crypt.name_en, min_doorway_separation_mm, MIN_CRYPT_DOORWAY_SEPARATION_MM
                ),
                detail_zh: format!(
                    "暗窟「{}」入口距建筑门洞仅 {} mm（须 >= {} mm）",
                    crypt.name_zh, min_doorway_separation_mm, MIN_CRYPT_DOORWAY_SEPARATION_MM
                ),
            });
        }

        let bldg_dist = point_to_aabb_dist_mm(
            crypt.entrance_x_mm,
            crypt.entrance_z_mm,
            interior.footprint_min_x_mm,
            interior.footprint_max_x_mm,
            interior.footprint_min_z_mm,
            interior.footprint_max_z_mm,
        );
        if bldg_dist < 2_000 {
            defects.push(OuterBossCryptDefect {
                code: "CRYPT_CLIPS_BUILDING_FOOTPRINT",
                detail_en: format!(
                    "Crypt '{}' entrance clears building footprint by only {} mm (requires >= 2_000 mm)",
                    crypt.name_en, bldg_dist
                ),
                detail_zh: format!(
                    "暗窟「{}」入口距建筑外廓仅 {} mm（须 >= 2_000 mm）",
                    crypt.name_zh, bldg_dist
                ),
            });
        }
    }
    if min_doorway_separation_mm == i32::MAX {
        min_doorway_separation_mm = 0;
    }

    // 2. Subterranean depth (`>= 6_000 mm`).
    if crypt.underground_depth_mm < MIN_CRYPT_DEPTH_MM {
        defects.push(OuterBossCryptDefect {
            code: "SHALLOW_CRYPT_DEPTH",
            detail_en: format!(
                "Crypt '{}' underground depth {} mm < {} mm minimum",
                crypt.name_en, crypt.underground_depth_mm, MIN_CRYPT_DEPTH_MM
            ),
            detail_zh: format!(
                "暗窟「{}」埋深 {} mm < 最低 {} mm",
                crypt.name_zh, crypt.underground_depth_mm, MIN_CRYPT_DEPTH_MM
            ),
        });
    }

    // 3. Connected subterranean rooms (`>= 3`) + required progression roles + BFS reachability.
    if crypt.rooms.len() < MIN_CRYPT_SUB_ROOMS {
        defects.push(OuterBossCryptDefect {
            code: "INSUFFICIENT_CRYPT_ROOMS",
            detail_en: format!(
                "Crypt '{}' has {} subterranean room(s) (requires >= {})",
                crypt.name_en,
                crypt.rooms.len(),
                MIN_CRYPT_SUB_ROOMS
            ),
            detail_zh: format!(
                "暗窟「{}」仅含 {} 间地宫室（须 >= {} 间）",
                crypt.name_zh,
                crypt.rooms.len(),
                MIN_CRYPT_SUB_ROOMS
            ),
        });
    }

    let has_entry = crypt
        .rooms
        .iter()
        .any(|r| r.role == CryptRoomRole::EntryVault);
    let has_puzzle = crypt
        .rooms
        .iter()
        .any(|r| r.role == CryptRoomRole::PuzzleChamber);
    let has_sanctum = crypt
        .rooms
        .iter()
        .any(|r| r.role == CryptRoomRole::ReliquaryBossSanctum);
    if !(has_entry && has_puzzle && has_sanctum) {
        defects.push(OuterBossCryptDefect {
            code: "MISSING_REQUIRED_ROOM_ROLES",
            detail_en: "Crypt must include EntryVault, PuzzleChamber, and ReliquaryBossSanctum"
                .to_owned(),
            detail_zh: "暗窟必须包含前室、机关室与首领圣殿三类空间".to_owned(),
        });
    }

    for r in &crypt.rooms {
        if r.span_x_mm < MIN_CRYPT_ROOM_SPAN_MM || r.span_z_mm < MIN_CRYPT_ROOM_SPAN_MM {
            defects.push(OuterBossCryptDefect {
                code: "NARROW_CRYPT_ROOM",
                detail_en: format!(
                    "Crypt room '{}' span {}x{} mm < {} mm",
                    r.name_en, r.span_x_mm, r.span_z_mm, MIN_CRYPT_ROOM_SPAN_MM
                ),
                detail_zh: format!(
                    "地宫室「{}」尺度 {}x{} mm < {} mm",
                    r.name_zh, r.span_x_mm, r.span_z_mm, MIN_CRYPT_ROOM_SPAN_MM
                ),
            });
        }
        if r.ceiling_mm < MIN_CRYPT_CEILING_MM {
            defects.push(OuterBossCryptDefect {
                code: "LOW_CRYPT_CEILING",
                detail_en: format!(
                    "Crypt room '{}' ceiling {} mm < {} mm",
                    r.name_en, r.ceiling_mm, MIN_CRYPT_CEILING_MM
                ),
                detail_zh: format!(
                    "地宫室「{}」层高 {} mm < {} mm",
                    r.name_zh, r.ceiling_mm, MIN_CRYPT_CEILING_MM
                ),
            });
        }
    }

    // BFS reachability starting from EntryVault.
    let mut visited = vec![false; crypt.rooms.len()];
    let mut queue = VecDeque::new();
    if let Some(entry_pos) = crypt
        .rooms
        .iter()
        .position(|r| r.role == CryptRoomRole::EntryVault)
    {
        visited[entry_pos] = true;
        queue.push_back(crypt.rooms[entry_pos].room_id);
    }
    while let Some(curr_id) = queue.pop_front() {
        if let Some(curr_room) = crypt.rooms.iter().find(|r| r.room_id == curr_id) {
            for &next_id in &curr_room.connected_to {
                if let Some(pos) = crypt.rooms.iter().position(|r| r.room_id == next_id)
                    && !visited[pos]
                {
                    visited[pos] = true;
                    queue.push_back(next_id);
                }
            }
        }
    }
    let reachable_room_count = visited.iter().filter(|&&v| v).count();
    if reachable_room_count < crypt.rooms.len() {
        defects.push(OuterBossCryptDefect {
            code: "DISCONNECTED_CRYPT_ROOMS",
            detail_en: format!(
                "Only {}/{} subterranean rooms reachable from EntryVault",
                reachable_room_count,
                crypt.rooms.len()
            ),
            detail_zh: format!(
                "仅 {}/{} 间地宫室可从前室连通到达",
                reachable_room_count,
                crypt.rooms.len()
            ),
        });
    }

    // 4. Destructible indoor prop physics count (`>= 6`).
    let destructible_prop_count = crypt.total_destructible_props();
    if destructible_prop_count < MIN_CRYPT_DESTRUCTIBLE_PROPS {
        defects.push(OuterBossCryptDefect {
            code: "INSUFFICIENT_DESTRUCTIBLE_PROPS",
            detail_en: format!(
                "Crypt '{}' has {} destructible props (requires >= {})",
                crypt.name_en, destructible_prop_count, MIN_CRYPT_DESTRUCTIBLE_PROPS
            ),
            detail_zh: format!(
                "暗窟「{}」可破坏物理陈设仅 {} 件（须 >= {} 件）",
                crypt.name_zh, destructible_prop_count, MIN_CRYPT_DESTRUCTIBLE_PROPS
            ),
        });
    }

    // 5. Guaranteed exit shortcut loop.
    let shortcut_room_reachable = crypt
        .rooms
        .iter()
        .position(|r| r.room_id == crypt.exit_shortcut_room_id)
        .is_some_and(|pos| visited[pos]);
    let has_valid_exit_shortcut = crypt.has_exit_shortcut && shortcut_room_reachable;
    if !has_valid_exit_shortcut {
        defects.push(OuterBossCryptDefect {
            code: "MISSING_EXIT_SHORTCUT",
            detail_en: format!(
                "Crypt '{}' lacks a reachable guaranteed exit shortcut loop",
                crypt.name_en
            ),
            detail_zh: format!("暗窟「{}」缺少可达的归途捷径出口", crypt.name_zh),
        });
    }

    let passed = defects.is_empty();
    CryptEntranceValidation {
        region: crypt.region,
        region_index: crypt.region_index,
        crypt_code: crypt.crypt_code.clone(),
        min_doorway_separation_mm,
        room_count: crypt.rooms.len(),
        reachable_room_count,
        destructible_prop_count,
        underground_depth_mm: crypt.underground_depth_mm,
        has_valid_exit_shortcut,
        passed,
        defects,
    }
}

// =============================================================================
// 4. Anti-Tautology Negative Controls & Master M106 Audit Report
// =============================================================================

/// Summary of the three mandatory M106 anti-tautology negative-control checks.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct M106NegativeControlReport {
    /// (a1) Boss with `0` counterable weaknesses MUST fail `validate_outer_boss`.
    pub zero_weakness_boss_rejected: bool,
    /// (a2) Boss with arena radius `< 6_000 mm` MUST fail `validate_outer_boss`.
    pub cramped_arena_boss_rejected: bool,
    /// (b1) Crypt entrance overlapping a macro doorway (`< 2_000 mm`) MUST fail `validate_crypt_entrance`.
    pub doorway_overlap_crypt_rejected: bool,
    /// (b2) Crypt missing an exit shortcut MUST fail `validate_crypt_entrance`.
    pub missing_shortcut_crypt_rejected: bool,
    /// (c1) Trivially unbeatable boss curve MUST fail difficulty-curve gate.
    pub unbeatable_boss_curve_rejected: bool,
    /// (c2) Novice-trivialized boss curve MUST fail difficulty-curve gate.
    pub novice_trivialized_boss_curve_rejected: bool,
    pub all_passed: bool,
}

/// Runs all three anti-tautology negative-control groups deterministically.
pub fn run_m106_negative_controls() -> M106NegativeControlReport {
    let base_boss = outer_boss_spec_for_region(WorldRegionId::BaidiThreeGorges)
        .expect("BaidiThreeGorges outer boss must exist");
    let base_crypt = secret_crypt_entrance_for_region(WorldRegionId::JingdezhenKiln)
        .expect("JingdezhenKiln secret crypt must exist");
    let jingdezhen_interior = build_macro_city_interior(WorldRegionId::JingdezhenKiln)
        .expect("JingdezhenKiln macro interior must exist");

    // (a1) Boss with 0 counterable weaknesses.
    let mut no_weakness_boss = base_boss.clone();
    no_weakness_boss.counter_weaknesses.clear();
    let v_no_weak = validate_outer_boss(&no_weakness_boss, M106_CANONICAL_AUDIT_SEED);
    let zero_weakness_boss_rejected = !v_no_weak.passed
        && v_no_weak
            .defects
            .iter()
            .any(|d| d.code == "ZERO_COUNTER_WEAKNESSES");

    // (a2) Boss with arena radius < 6_000 mm (`4_500 mm`).
    let mut cramped_boss = base_boss.clone();
    cramped_boss.arena_clearance_radius_mm = 4_500;
    let v_cramped = validate_outer_boss(&cramped_boss, M106_CANONICAL_AUDIT_SEED);
    let cramped_arena_boss_rejected = !v_cramped.passed
        && v_cramped
            .defects
            .iter()
            .any(|d| d.code == "ARENA_RADIUS_CRITICALLY_SMALL");

    // (b1) Crypt entrance overlapping a macro doorway (`800 mm < 2_000 mm`).
    let mut overlap_crypt = base_crypt.clone();
    let door0 = &jingdezhen_interior.doorways[0];
    overlap_crypt.entrance_x_mm = door0.center_x_mm + 800;
    overlap_crypt.entrance_z_mm = door0.center_z_mm;
    let v_overlap = validate_crypt_entrance(&overlap_crypt, Some(&jingdezhen_interior));
    let doorway_overlap_crypt_rejected = !v_overlap.passed
        && v_overlap.min_doorway_separation_mm < 2_000
        && v_overlap
            .defects
            .iter()
            .any(|d| d.code == "CRYPT_OVERLAPS_MACRO_DOORWAY");

    // (b2) Crypt missing exit shortcut.
    let mut no_shortcut_crypt = base_crypt;
    no_shortcut_crypt.has_exit_shortcut = false;
    let v_no_shortcut = validate_crypt_entrance(&no_shortcut_crypt, Some(&jingdezhen_interior));
    let missing_shortcut_crypt_rejected = !v_no_shortcut.passed
        && v_no_shortcut
            .defects
            .iter()
            .any(|d| d.code == "MISSING_EXIT_SHORTCUT");

    // (c1) Trivially unbeatable boss curve.
    let mut unbeatable_boss = base_boss.clone();
    unbeatable_boss.max_hp = 80_000;
    unbeatable_boss.max_poise = 30_000;
    unbeatable_boss.atk_dmg = 900;
    let c_unbeatable = evaluate_difficulty_curve(&unbeatable_boss, M106_CANONICAL_AUDIT_SEED);
    let v_unbeatable = validate_outer_boss(&unbeatable_boss, M106_CANONICAL_AUDIT_SEED);
    let unbeatable_boss_curve_rejected = !c_unbeatable.passes_difficulty_curve
        && c_unbeatable.skilled_win_rate_bps == 0
        && !v_unbeatable.passed;

    // (c2) Novice-trivialized boss curve.
    let mut trivial_boss = base_boss;
    trivial_boss.max_hp = 60;
    trivial_boss.max_poise = 18;
    trivial_boss.atk_dmg = 4;
    let c_trivial = evaluate_difficulty_curve(&trivial_boss, M106_CANONICAL_AUDIT_SEED);
    let v_trivial = validate_outer_boss(&trivial_boss, M106_CANONICAL_AUDIT_SEED);
    let novice_trivialized_boss_curve_rejected = !c_trivial.passes_difficulty_curve
        && c_trivial.novice_win_rate_bps == 10_000
        && !v_trivial.passed;

    let all_passed = zero_weakness_boss_rejected
        && cramped_arena_boss_rejected
        && doorway_overlap_crypt_rejected
        && missing_shortcut_crypt_rejected
        && unbeatable_boss_curve_rejected
        && novice_trivialized_boss_curve_rejected;

    M106NegativeControlReport {
        zero_weakness_boss_rejected,
        cramped_arena_boss_rejected,
        doorway_overlap_crypt_rejected,
        missing_shortcut_crypt_rejected,
        unbeatable_boss_curve_rejected,
        novice_trivialized_boss_curve_rejected,
        all_passed,
    }
}

/// Per-city combined audit row inside `OuterBossCryptAuditReport`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct OuterCityAuditEntry {
    pub pair: OuterCityBossCryptPair,
    pub boss_validation: OuterBossValidation,
    pub crypt_validation: CryptEntranceValidation,
    pub boss_crypt_separation_mm: i32,
    pub passed: bool,
}

/// Master M106 audit report covering all 10 outer Wave 4–5B bosses, secret underground crypts,
/// skilled-vs-novice ACT difficulty curves, anti-tautology negative controls, and `StateHash`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OuterBossCryptAuditReport {
    pub audit_seed: u64,
    pub cities_total: usize,
    pub cities_passed: usize,
    pub bosses_passed: usize,
    pub crypts_passed: usize,
    pub difficulty_curves_passed: usize,
    pub total_boss_phases: usize,
    pub total_subterranean_rooms: usize,
    pub total_destructible_props: usize,
    pub min_arena_radius_mm: i32,
    pub min_doorway_separation_mm: i32,
    pub min_crypt_depth_mm: i32,
    pub skilled_win_rate_mean_bps: u16,
    pub novice_win_rate_mean_bps: u16,
    pub entries: Vec<OuterCityAuditEntry>,
    pub negative_controls: M106NegativeControlReport,
    pub all_passed: bool,
    pub state_hash: StateHash,
}

/// Executes the complete deterministic M106 outer Wave 4–5B bosses & secret crypts audit.
pub fn run_m106_outer_bosses_crypts_audit() -> OuterBossCryptAuditReport {
    let pairs = build_all_outer_bosses_and_crypts();
    let mut entries = Vec::with_capacity(pairs.len());
    let mut hb = StateHash::builder();
    hb.bytes(b"M106_OUTER_BOSSES_CRYPTS_V1")
        .u64(M106_CANONICAL_AUDIT_SEED)
        .u32(pairs.len() as u32);

    let mut bosses_passed = 0usize;
    let mut crypts_passed = 0usize;
    let mut difficulty_curves_passed = 0usize;
    let mut cities_passed = 0usize;
    let mut total_boss_phases = 0usize;
    let mut total_subterranean_rooms = 0usize;
    let mut total_destructible_props = 0usize;
    let mut min_arena_radius_mm = i32::MAX;
    let mut min_doorway_separation_mm = i32::MAX;
    let mut min_crypt_depth_mm = i32::MAX;
    let mut skilled_bps_sum = 0u32;
    let mut novice_bps_sum = 0u32;

    for pair in pairs {
        let interior = build_macro_city_interior(pair.region);
        let boss_validation = validate_outer_boss(&pair.boss, M106_CANONICAL_AUDIT_SEED);
        let crypt_validation = validate_crypt_entrance(&pair.crypt, interior.as_ref());
        let boss_crypt_separation_mm = dist_2d_mm(
            pair.boss.arena_center_x_mm,
            pair.boss.arena_center_z_mm,
            pair.crypt.entrance_x_mm,
            pair.crypt.entrance_z_mm,
        ) - pair.boss.arena_clearance_radius_mm;

        let entry_passed =
            boss_validation.passed && crypt_validation.passed && boss_crypt_separation_mm >= 5_000;

        if boss_validation.passed {
            bosses_passed += 1;
        }
        if crypt_validation.passed {
            crypts_passed += 1;
        }
        if boss_validation.difficulty_curve.passes_difficulty_curve {
            difficulty_curves_passed += 1;
        }
        if entry_passed {
            cities_passed += 1;
        }

        total_boss_phases += pair.boss.phases.len();
        total_subterranean_rooms += crypt_validation.room_count;
        total_destructible_props += crypt_validation.destructible_prop_count;
        min_arena_radius_mm = min_arena_radius_mm.min(pair.boss.arena_clearance_radius_mm);
        min_doorway_separation_mm =
            min_doorway_separation_mm.min(crypt_validation.min_doorway_separation_mm);
        min_crypt_depth_mm = min_crypt_depth_mm.min(pair.crypt.underground_depth_mm);
        skilled_bps_sum += u32::from(boss_validation.difficulty_curve.skilled_win_rate_bps);
        novice_bps_sum += u32::from(boss_validation.difficulty_curve.novice_win_rate_bps);

        hb.u8(pair.region as u8)
            .u8(pair.region_index)
            .u8(pair.wave)
            .bytes(pair.boss.boss_code.as_bytes())
            .i32(pair.boss.max_hp)
            .i32(pair.boss.max_poise)
            .i32(pair.boss.atk_dmg)
            .i32(pair.boss.arena_center_x_mm)
            .i32(pair.boss.arena_center_z_mm)
            .i32(pair.boss.arena_clearance_radius_mm)
            .u8(pair.boss.loot_drop_tier)
            .u32(u32::from(
                boss_validation.difficulty_curve.skilled_win_rate_bps,
            ))
            .u32(u32::from(
                boss_validation.difficulty_curve.novice_win_rate_bps,
            ))
            .bytes(pair.crypt.crypt_code.as_bytes())
            .i32(pair.crypt.entrance_x_mm)
            .i32(pair.crypt.entrance_z_mm)
            .i32(pair.crypt.underground_depth_mm)
            .u8(pair.crypt.trigger as u8)
            .u32(crypt_validation.room_count as u32)
            .u32(crypt_validation.destructible_prop_count as u32)
            .i32(crypt_validation.min_doorway_separation_mm)
            .u8(u8::from(entry_passed));

        entries.push(OuterCityAuditEntry {
            pair,
            boss_validation,
            crypt_validation,
            boss_crypt_separation_mm,
            passed: entry_passed,
        });
    }

    let cities_total = entries.len();
    let denom = cities_total.max(1) as u32;
    let skilled_win_rate_mean_bps = (skilled_bps_sum / denom) as u16;
    let novice_win_rate_mean_bps = (novice_bps_sum / denom) as u16;

    if min_arena_radius_mm == i32::MAX {
        min_arena_radius_mm = 0;
    }
    if min_doorway_separation_mm == i32::MAX {
        min_doorway_separation_mm = 0;
    }
    if min_crypt_depth_mm == i32::MAX {
        min_crypt_depth_mm = 0;
    }

    let negative_controls = run_m106_negative_controls();
    let all_passed = cities_total == OUTER_WAVE4_5B_CITY_COUNT
        && cities_passed == OUTER_WAVE4_5B_CITY_COUNT
        && bosses_passed == OUTER_WAVE4_5B_CITY_COUNT
        && crypts_passed == OUTER_WAVE4_5B_CITY_COUNT
        && difficulty_curves_passed == OUTER_WAVE4_5B_CITY_COUNT
        && negative_controls.all_passed;

    hb.u32(cities_passed as u32)
        .u32(total_boss_phases as u32)
        .u32(total_subterranean_rooms as u32)
        .u32(total_destructible_props as u32)
        .u8(u8::from(negative_controls.all_passed))
        .u8(u8::from(all_passed));

    OuterBossCryptAuditReport {
        audit_seed: M106_CANONICAL_AUDIT_SEED,
        cities_total,
        cities_passed,
        bosses_passed,
        crypts_passed,
        difficulty_curves_passed,
        total_boss_phases,
        total_subterranean_rooms,
        total_destructible_props,
        min_arena_radius_mm,
        min_doorway_separation_mm,
        min_crypt_depth_mm,
        skilled_win_rate_mean_bps,
        novice_win_rate_mean_bps,
        entries,
        negative_controls,
        all_passed,
        state_hash: hb.finish(),
    }
}

fn fmt_bps_pct(bps: u16) -> String {
    let tenths = (u32::from(bps) + 5) / 10;
    format!("{}.{}%", tenths / 10, tenths % 10)
}

fn fmt_mm_as_m(mm: i32) -> String {
    let sign = if mm < 0 { "-" } else { "" };
    let abs = mm.unsigned_abs();
    format!("{sign}{}.{:02} m", abs / 1_000, (abs % 1_000) / 10)
}

impl OuterBossCryptAuditReport {
    /// Renders an EN-first / ZH-auxiliary Markdown audit report ready for `jianghu_bench`
    /// (`--m106-outer-bosses-crypts-audit`).
    pub fn render_markdown(&self) -> String {
        let mut out = String::with_capacity(6144);
        out.push_str(
            "# M106 — Outer Wave 4–5B Bespoke Boss Encounters & Secret Underground Crypts Audit (外域十城首领战与暗窟审计)\n\n",
        );
        out.push_str(&format!(
            "- **Verdict (总验结论)**: **{}** | **Cities Covered**: `{}/{}` (`R22–R31`, Waves 4–5B) | **StateHash**: `{}`\n",
            if self.all_passed { "PASS" } else { "FAIL" },
            self.cities_passed,
            self.cities_total,
            self.state_hash.short_hex(),
        ));
        out.push_str(&format!(
            "- **Boss Encounters (专属首领)**: `{}/{}` passed | `{}` total phases | Min Arena Radius: `{}` (`>= 10.00 m`) | Skilled vs Novice Mean Win Rate: **`{}` vs `{}`**\n",
            self.bosses_passed,
            self.cities_total,
            self.total_boss_phases,
            fmt_mm_as_m(self.min_arena_radius_mm),
            fmt_bps_pct(self.skilled_win_rate_mean_bps),
            fmt_bps_pct(self.novice_win_rate_mean_bps),
        ));
        out.push_str(&format!(
            "- **Secret Underground Crypts (地下暗窟)**: `{}/{}` passed | `{}` BFS-connected subterranean rooms | `{}` destructible physics props | Min Depth: `{}` (`>= 6.00 m`) | Min Doorway Separation: `{}` (`>= 3.00 m`)\n",
            self.crypts_passed,
            self.cities_total,
            self.total_subterranean_rooms,
            self.total_destructible_props,
            fmt_mm_as_m(self.min_crypt_depth_mm),
            fmt_mm_as_m(self.min_doorway_separation_mm),
        ));
        out.push_str(&format!(
            "- **Anti-Tautology Negative Controls (反同义反复负控)**: **{}** (Zero-Weakness={}, Cramped-Arena={}, Doorway-Overlap={}, Missing-Shortcut={}, Unbeatable-Curve={}, Novice-Trivialized={})\n\n",
            if self.negative_controls.all_passed {
                "ALL PASS (6/6)"
            } else {
                "FAIL"
            },
            self.negative_controls.zero_weakness_boss_rejected,
            self.negative_controls.cramped_arena_boss_rejected,
            self.negative_controls.doorway_overlap_crypt_rejected,
            self.negative_controls.missing_shortcut_crypt_rejected,
            self.negative_controls.unbeatable_boss_curve_rejected,
            self.negative_controls.novice_trivialized_boss_curve_rejected,
        ));

        out.push_str("## 1. Per-City Bespoke Boss & Secret Crypt Matrix (`R22–R31`)\n\n");
        out.push_str("| Region | Wave | Bespoke Boss (EN / ZH) | Phases | Counters | Arena R | Skilled / Novice | Secret Crypt (Trigger) | Depth | Rooms | Props | Door Sep | Status |\n");
        out.push_str("|---|:---:|---|:---:|---|---:|:---:|---|---:|:---:|:---:|---:|:---:|\n");
        for e in &self.entries {
            let b = &e.pair.boss;
            let c = &e.pair.crypt;
            let dc = &e.boss_validation.difficulty_curve;
            let counters: Vec<&str> = b.counter_weaknesses.iter().map(|w| w.label_en()).collect();
            out.push_str(&format!(
                "| R{} `{:?}` | W{} | {} ({}) | {} | {} | {} | {} / {} | {} (`{}`) | {} | {}/{} | {} | {} | **{}** |\n",
                e.pair.region_index,
                e.pair.region,
                e.pair.wave,
                b.title_en,
                b.title_zh,
                b.phases.len(),
                counters.join(", "),
                fmt_mm_as_m(b.arena_clearance_radius_mm),
                fmt_bps_pct(dc.skilled_win_rate_bps),
                fmt_bps_pct(dc.novice_win_rate_bps),
                c.name_en,
                c.trigger.label_en(),
                fmt_mm_as_m(c.underground_depth_mm),
                e.crypt_validation.reachable_room_count,
                e.crypt_validation.room_count,
                e.crypt_validation.destructible_prop_count,
                fmt_mm_as_m(e.crypt_validation.min_doorway_separation_mm),
                if e.passed { "PASS" } else { "FAIL" },
            ));
        }

        out.push_str("\n## 2. Anti-Tautology Negative Controls Verification\n\n");
        out.push_str(&format!(
            "1. **Control (a) Boss Counter & Arena Gate**: Zero-weakness boss rejected = `{}`; Cramped `4.50 m < 6.00 m` arena rejected = `{}`.\n",
            self.negative_controls.zero_weakness_boss_rejected,
            self.negative_controls.cramped_arena_boss_rejected,
        ));
        out.push_str(&format!(
            "2. **Control (b) Crypt Doorway & Shortcut Gate**: Doorway-overlapping (`0.80 m < 2.00 m`) crypt rejected = `{}`; Missing exit shortcut rejected = `{}`.\n",
            self.negative_controls.doorway_overlap_crypt_rejected,
            self.negative_controls.missing_shortcut_crypt_rejected,
        ));
        out.push_str(&format!(
            "3. **Control (c) Difficulty-Curve Gate**: Trivially unbeatable boss rejected = `{}`; Novice-trivialized boss rejected = `{}`.\n",
            self.negative_controls.unbeatable_boss_curve_rejected,
            self.negative_controls.novice_trivialized_boss_curve_rejected,
        ));
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn all_10_outer_wave4_5b_cities_have_unique_valid_bosses_and_secret_crypts() {
        let pairs = build_all_outer_bosses_and_crypts();
        assert_eq!(pairs.len(), OUTER_WAVE4_5B_CITY_COUNT);

        let mut seen_regions = HashSet::new();
        let mut seen_boss_codes = HashSet::new();
        let mut seen_crypt_codes = HashSet::new();
        let mut triggers_seen = HashSet::new();
        let mut counters_seen = HashSet::new();

        for (idx, pair) in pairs.iter().enumerate() {
            assert_eq!(pair.region, OUTER_WAVE4_5B_REGIONS[idx]);
            assert_eq!(pair.region_index, (22 + idx) as u8);
            assert!(seen_regions.insert(pair.region));
            assert!(seen_boss_codes.insert(pair.boss.boss_code.clone()));
            assert!(seen_crypt_codes.insert(pair.crypt.crypt_code.clone()));

            triggers_seen.insert(pair.crypt.trigger);
            for &c in &pair.boss.counter_weaknesses {
                counters_seen.insert(c);
            }

            let interior = build_macro_city_interior(pair.region)
                .expect("Wave 4-5B region must have MacroCityInterior");
            let bv = validate_outer_boss(&pair.boss, M106_CANONICAL_AUDIT_SEED);
            assert!(
                bv.passed,
                "Boss '{}' failed validation: {:?}",
                pair.boss.title_en, bv.defects
            );
            assert!(pair.boss.arena_clearance_radius_mm >= MIN_BOSS_ARENA_RADIUS_MM);
            assert!((2..=3).contains(&pair.boss.phases.len()));
            assert!(bv.difficulty_curve.passes_difficulty_curve);

            let cv = validate_crypt_entrance(&pair.crypt, Some(&interior));
            assert!(
                cv.passed,
                "Crypt '{}' failed validation: {:?}",
                pair.crypt.name_en, cv.defects
            );
            assert!(cv.min_doorway_separation_mm >= MIN_CRYPT_DOORWAY_SEPARATION_MM);
            assert!(cv.underground_depth_mm >= MIN_CRYPT_DEPTH_MM);
            assert!(cv.room_count >= MIN_CRYPT_SUB_ROOMS);
            assert_eq!(cv.reachable_room_count, cv.room_count);
            assert!(cv.destructible_prop_count >= MIN_CRYPT_DESTRUCTIBLE_PROPS);
            assert!(cv.has_valid_exit_shortcut);
        }

        // All 4 discovery trigger archetypes and all 4 Sekiro/Wukong counter archetypes covered.
        assert_eq!(triggers_seen.len(), 4);
        assert_eq!(counters_seen.len(), 4);
    }

    #[test]
    fn negative_control_a_zero_weakness_or_cramped_arena_boss_fails_validation() {
        let base = outer_boss_spec_for_region(WorldRegionId::HengshanYuelu).unwrap();
        assert!(validate_outer_boss(&base, M106_CANONICAL_AUDIT_SEED).passed);

        let mut zero_weak = base.clone();
        zero_weak.counter_weaknesses.clear();
        let res_zero = validate_outer_boss(&zero_weak, M106_CANONICAL_AUDIT_SEED);
        assert!(
            !res_zero.passed,
            "Anti-tautology failure: 0 counter weaknesses MUST fail validate_outer_boss"
        );
        assert!(
            res_zero
                .defects
                .iter()
                .any(|d| d.code == "ZERO_COUNTER_WEAKNESSES")
        );

        let mut tiny_arena = base;
        tiny_arena.arena_clearance_radius_mm = 5_200; // < 6_000 mm
        let res_arena = validate_outer_boss(&tiny_arena, M106_CANONICAL_AUDIT_SEED);
        assert!(
            !res_arena.passed,
            "Anti-tautology failure: arena radius < 6_000 mm MUST fail validate_outer_boss"
        );
        assert!(
            res_arena
                .defects
                .iter()
                .any(|d| d.code == "ARENA_RADIUS_CRITICALLY_SMALL")
        );
    }

    #[test]
    fn negative_control_b_doorway_overlap_or_missing_shortcut_crypt_fails_validation() {
        let base = secret_crypt_entrance_for_region(WorldRegionId::ZigongSaltWell).unwrap();
        let interior = build_macro_city_interior(WorldRegionId::ZigongSaltWell).unwrap();
        assert!(validate_crypt_entrance(&base, Some(&interior)).passed);

        let mut overlap = base.clone();
        overlap.entrance_x_mm = interior.doorways[0].center_x_mm + 900; // < 2_000 mm
        overlap.entrance_z_mm = interior.doorways[0].center_z_mm + 400;
        let res_overlap = validate_crypt_entrance(&overlap, Some(&interior));
        assert!(
            !res_overlap.passed,
            "Anti-tautology failure: crypt entrance < 2_000 mm from doorway MUST fail"
        );
        assert!(res_overlap.min_doorway_separation_mm < 2_000);
        assert!(
            res_overlap
                .defects
                .iter()
                .any(|d| d.code == "CRYPT_OVERLAPS_MACRO_DOORWAY")
        );

        let mut no_shortcut = base;
        no_shortcut.has_exit_shortcut = false;
        let res_shortcut = validate_crypt_entrance(&no_shortcut, Some(&interior));
        assert!(
            !res_shortcut.passed,
            "Anti-tautology failure: crypt missing exit shortcut MUST fail"
        );
        assert!(
            res_shortcut
                .defects
                .iter()
                .any(|d| d.code == "MISSING_EXIT_SHORTCUT")
        );
    }

    #[test]
    fn negative_control_c_unbeatable_or_novice_trivialized_boss_fails_difficulty_curve() {
        let base = outer_boss_spec_for_region(WorldRegionId::JianmenPass).unwrap();
        let good_curve = evaluate_difficulty_curve(&base, M106_CANONICAL_AUDIT_SEED);
        assert!(good_curve.passes_difficulty_curve);

        let mut unbeatable = base.clone();
        unbeatable.max_hp = 100_000;
        unbeatable.max_poise = 40_000;
        unbeatable.atk_dmg = 1_200;
        let bad_hi = evaluate_difficulty_curve(&unbeatable, M106_CANONICAL_AUDIT_SEED);
        assert!(
            !bad_hi.passes_difficulty_curve,
            "Anti-tautology failure: trivially unbeatable boss MUST fail difficulty-curve gate"
        );
        assert_eq!(bad_hi.skilled_win_rate_bps, 0);
        assert!(!validate_outer_boss(&unbeatable, M106_CANONICAL_AUDIT_SEED).passed);

        let mut trivial = base;
        trivial.max_hp = 50;
        trivial.max_poise = 15;
        trivial.atk_dmg = 3;
        let bad_lo = evaluate_difficulty_curve(&trivial, M106_CANONICAL_AUDIT_SEED);
        assert!(
            !bad_lo.passes_difficulty_curve,
            "Anti-tautology failure: novice-trivialized boss MUST fail difficulty-curve gate"
        );
        assert_eq!(bad_lo.novice_win_rate_bps, 10_000);
        assert!(!validate_outer_boss(&trivial, M106_CANONICAL_AUDIT_SEED).passed);
    }

    #[test]
    fn master_m106_audit_is_bit_exact_deterministic_and_renders_en_zh_markdown() {
        let r1 = run_m106_outer_bosses_crypts_audit();
        let r2 = run_m106_outer_bosses_crypts_audit();
        assert_eq!(r1, r2, "M106 audit report must be bit-exact deterministic");
        assert!(r1.all_passed, "M106 master audit must pass all gates");
        assert_eq!(r1.cities_total, OUTER_WAVE4_5B_CITY_COUNT);
        assert_eq!(r1.cities_passed, OUTER_WAVE4_5B_CITY_COUNT);
        assert_eq!(r1.bosses_passed, OUTER_WAVE4_5B_CITY_COUNT);
        assert_eq!(r1.crypts_passed, OUTER_WAVE4_5B_CITY_COUNT);
        assert_eq!(r1.difficulty_curves_passed, OUTER_WAVE4_5B_CITY_COUNT);
        assert!(r1.negative_controls.all_passed);

        let md = r1.render_markdown();
        assert!(md.contains("M106 — Outer Wave 4–5B Bespoke Boss Encounters"));
        assert!(md.contains("10/10"));
        assert!(md.contains(&r1.state_hash.short_hex()));
        assert!(md.contains("ALL PASS (6/6)"));
        println!(
            "[m106_outer_bosses_crypts] cities={}/{} bosses={}/{} crypts={}/{} rooms={} props={} skilled={}bps novice={}bps hash={}",
            r1.cities_passed,
            r1.cities_total,
            r1.bosses_passed,
            r1.cities_total,
            r1.crypts_passed,
            r1.cities_total,
            r1.total_subterranean_rooms,
            r1.total_destructible_props,
            r1.skilled_win_rate_mean_bps,
            r1.novice_win_rate_mean_bps,
            r1.state_hash.short_hex()
        );
    }

    #[test]
    fn t2_outer_crypt_walk_layout_aligns_room0_spawn_and_connects_all_chambers_across_all_10_cities()
     {
        let pairs = build_all_outer_bosses_and_crypts();
        assert_eq!(pairs.len(), OUTER_WAVE4_5B_CITY_COUNT);
        let radius = 320;
        for pair in &pairs {
            let layout = build_outer_crypt_walk_layout(&pair.crypt);
            let (sx, sy, sz) = layout.spawn_point_mm();
            assert_eq!(sy, pair.crypt.floor_elev_mm());
            assert!(
                sz < pair.crypt.entrance_z_mm - 4_000,
                "{:?} Room 0 spawn z={sz} must lie north of entrance_z - 4_000 ({})",
                pair.region,
                pair.crypt.entrance_z_mm - 4_000
            );
            assert!(
                layout.is_walkable(sx, sz, radius),
                "{:?} Room 0 spawn must be walkable",
                pair.region
            );
            assert_eq!(layout.room_index_at(sx, sz), Some(0));
            // Old bugged spawn at entrance_z_mm is strictly outside Room 0 (4 m south)
            assert!(
                !layout.is_walkable(pair.crypt.entrance_x_mm, pair.crypt.entrance_z_mm, radius),
                "{:?} surface entrance_z must not be walkable inside subterranean Room 0",
                pair.region
            );
            // Every main-spine chamber must be continuously walkable via its connecting corridor
            for corr in &layout.corridors {
                if !corr.is_east_west {
                    let cx = (corr.min_x_mm + corr.max_x_mm) / 2;
                    let mut z = corr.max_z_mm + 400;
                    while z >= corr.min_z_mm - 400 {
                        assert!(
                            layout.is_walkable(cx, z, radius),
                            "{:?} N-S corridor snag at ({cx}, {z})",
                            pair.region
                        );
                        z -= 200;
                    }
                    // Outside lateral corridor stone wall must be blocked
                    assert!(
                        !layout.is_walkable(
                            corr.max_x_mm + 400,
                            (corr.min_z_mm + corr.max_z_mm) / 2,
                            radius
                        ),
                        "{:?} N-S corridor wall must block lateral exit",
                        pair.region
                    );
                } else {
                    let cz = (corr.min_z_mm + corr.max_z_mm) / 2;
                    let mut x = corr.min_x_mm - 400;
                    while x <= corr.max_x_mm + 400 {
                        assert!(
                            layout.is_walkable(x, cz, radius),
                            "{:?} E-W shortcut corridor snag at ({x}, {cz})",
                            pair.region
                        );
                        x += 200;
                    }
                }
            }
            // Every chamber center is walkable and strictly bounded by its outer walls
            for (idx, r) in layout.rooms.iter().enumerate() {
                let (rx, ry, rz) = layout.room_center_mm(idx).unwrap();
                assert_eq!(ry, layout.floor_elev_mm);
                assert!(layout.is_walkable(rx, rz, radius));
                assert_eq!(layout.room_index_at(rx, rz), Some(idx as u8));
                assert!(!layout.is_walkable(r.min_x_mm - 600, rz, radius));
            }
        }
    }
}
