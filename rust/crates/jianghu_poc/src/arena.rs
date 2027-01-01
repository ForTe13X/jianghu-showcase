//! Shared Dual-Showcase Northern Song Martial Courtyard arena (`28 m × 28 m`, 4 zones)
//! and authoritative Layer-A -> Layer-B read-only data contract for `jianghu_poc`.
//!
//! Coordinate convention (identical to `jianghu_client` and Bevy `0.20.1`):
//! - Right-handed Y-up meters (`1.0 m == 1_000 mm`).
//! - Floor of the main dark-flagstone courtyard sits at `y = 0.0` (`0 mm`).
//! - Yaw `0` faces `+Z` (`dir = Vec3::new(yaw.sin(), 0.0, yaw.cos())`).
//! - Fixed-point unit quaternions (`[i32; 4]`) store `[x, y, z, w]` scaled by `Q30_ONE = 1 << 30`.
//! - Fixed-point unit directions (`[i32; 3]`) store `[x, y, z]` scaled by `Q16_ONE = 65_536`.
#![allow(dead_code)]

use bevy::{
    asset::LoadState,
    image::{ImageAddressMode, ImageLoaderSettings, ImageSampler, ImageSamplerDescriptor},
    light::NotShadowCaster,
    math::Affine2,
    prelude::*,
};
use jianghu_core::user_options::GpuPbdTier;
use jianghu_world::zeroclip_v15::{TriangleBvh, TriangleMesh, Vec3 as ZcVec3};
use serde::{Deserialize, Serialize};

/// Canonical glTF paths for HM08 27J and 0-clip 72J martial duelists (R2 shared 8-pose parity).
pub const HERO_27J_GLB_PATH: &str = "models/m38_chars/song_hero_xingzhe_27j_fit.glb";
pub const OPPONENT_27J_GLB_PATH: &str = "models/m38_chars/song_warlord_hu_27j.glb";
pub const OPPONENT_72J_GLB_PATH: &str = "models/chargen_v2/song_citizen_72j_base.glb";

/// Fixed-point unit scale for Q30 quaternions (`2^30`).
pub const Q30_ONE: i32 = 1 << 30;
/// Fixed-point unit scale for Q16 directions/deltas (`2^16`).
pub const Q16_ONE: i32 = 65_536;
/// Fixed simulation timestep (`60 Hz`).
pub const POC_SIM_HZ: u32 = 60;
/// Total frames for the deterministic R0 showcase recording (`10.0 s @ 60 fps`).
pub const POC_R0_TOTAL_FRAMES: u32 = 600;

/// Courtyard half-extent (`28 m × 28 m` total).
pub const COURTYARD_HALF_EXTENT_M: f32 = 14.0;
/// Courtyard half-extent in integer millimeters.
pub const COURTYARD_HALF_EXTENT_MM: i32 = 14_000;

/// Zone 1: Open Dark-Flagstone Dueling Ring (`14 m × 14 m`, centered at origin).
pub const ZONE1_CENTER: Vec3 = Vec3::new(0.0, 0.0, 0.0);
pub const ZONE1_HALF_EXTENT_M: f32 = 7.0;

/// Zone 3: Destructible Song Furniture & Wine-Vat Cluster.
pub const ZONE3_CENTER: Vec3 = Vec3::new(7.5, 0.0, -3.5);
pub const ZONE3_WINE_JAR_POS: Vec3 = Vec3::new(6.8, 0.0, -2.5);
pub const ZONE3_WINE_JAR_POS_MM: [i32; 3] = [6_800, 0, -2_500];

/// Zone 4: Shallow Stone Water Basin & Daoist Bagua Sand Plate (`6 m` dia).
pub const ZONE4_BAGUA_CENTER: Vec3 = Vec3::new(5.0, 0.06, 6.5);
pub const ZONE4_BAGUA_CENTER_MM: [i32; 3] = [5_000, 60, 6_500];
pub const ZONE4_BAGUA_RADIUS_M: f32 = 3.0;
pub const ZONE4_WATER_BASIN_CENTER: Vec3 = Vec3::new(-2.5, 0.02, 6.5);
pub const ZONE4_WATER_BASIN_RADIUS_M: f32 = 2.8;

/// Timber pillars framing Zone 2 balcony & Zone 3 furniture cluster (`(x, z, radius, height)`).
pub const ARENA_PILLARS: [(f32, f32, f32, f32); 4] = [
    (-10.2, -5.0, 0.18, 5.2),
    (-6.8, -5.0, 0.18, 5.2),
    (5.2, -5.5, 0.20, 4.6),
    (9.8, -5.5, 0.20, 4.6),
];

/// Pure-integer millimeter mirror of [`ARENA_PILLARS`] (`[x_mm, z_mm, radius_mm, height_mm]`)
/// for Layer-A indoor pillar wall-clank CCD in `kinetic_damage.rs` / `combat_physics.rs`.
pub const ARENA_PILLARS_MM: [[i32; 4]; 4] = [
    [-10_200, -5_000, 180, 5_200],
    [-6_800, -5_000, 180, 5_200],
    [5_200, -5_500, 200, 4_600],
    [9_800, -5_500, 200, 4_600],
];

/// R3 Destructible Northern Song courtyard prop archetypes shared identically across
/// `arena.rs`, `destructibles.rs`, `active_ragdoll.rs`, `poc_vfx.rs` (RBD VAT 3.0), and `xpbd_debris.rs`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PocDestructibleKind {
    #[default]
    WineJar,
    TeaTable,
    WoodBench,
    StoneGuardianLion,
}

impl PocDestructibleKind {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::WineJar => "wine_jar",
            Self::TeaTable => "tea_table",
            Self::WoodBench => "wood_bench",
            Self::StoneGuardianLion => "stone_guardian_lion",
        }
    }

    /// Pure-integer half-extents `[hx, hy, hz]` in millimeters.
    pub const fn half_extents_mm(self) -> [i32; 3] {
        match self {
            Self::WineJar => [220, 290, 220],
            Self::TeaTable => [675, 410, 425],
            Self::WoodBench => [520, 230, 220],
            Self::StoneGuardianLion => [340, 520, 340],
        }
    }

    /// Pure-integer prop mass in grams for 6-DoF AVBD inertia & impulse calculation.
    pub const fn mass_grams(self) -> i32 {
        match self {
            Self::WineJar => 9_500,
            Self::TeaTable => 18_000,
            Self::WoodBench => 11_000,
            Self::StoneGuardianLion => 65_000,
        }
    }
}

/// Authoritative rest descriptor for a Zone 3 destructible Northern Song courtyard prop.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PocDestructiblePropDesc {
    pub prop_id: u16,
    pub kind: PocDestructibleKind,
    /// Ground-contact center position `[x, y_bottom, z]` in world millimeters (`y = 0` on floor).
    pub pos_mm: [i32; 3],
    /// Half-extents `[hx, hy, hz]` in millimeters.
    pub half_extents_mm: [i32; 3],
    /// Rest facing yaw in milliradians.
    pub yaw_mrad: i32,
}

impl PocDestructiblePropDesc {
    #[inline]
    pub fn center_m(self) -> Vec3 {
        Vec3::new(
            self.pos_mm[0] as f32 * 0.001,
            (self.pos_mm[1] + self.half_extents_mm[1]) as f32 * 0.001,
            self.pos_mm[2] as f32 * 0.001,
        )
    }

    #[inline]
    pub fn half_extents_m(self) -> Vec3 {
        mm_to_vec3(self.half_extents_mm)
    }

    #[inline]
    pub fn aabb_m(self) -> ArenaAabb {
        let c = self.center_m();
        let h = self.half_extents_m();
        ArenaAabb::new(c - h, c + h)
    }
}

/// Single-source-of-truth Zone 3 destructible courtyard prop layout (`12` props spanning all
/// 4 R3 RBD VAT archetypes: `WineJar`, `TeaTable`, `WoodBench`, `StoneGuardianLion`).
/// Note: `prop_id == 0` sits at `ZONE3_WINE_JAR_POS_MM` (`poc_vfx.rs` owns its VAT mesh directly);
/// `prop_id 1..=11` spawn intact visuals tagged with [`PocDestructiblePropVisual`] in `arena.rs`.
pub const ZONE3_DESTRUCTIBLE_PROPS: [PocDestructiblePropDesc; 12] = [
    PocDestructiblePropDesc {
        prop_id: 0,
        kind: PocDestructibleKind::WineJar,
        pos_mm: ZONE3_WINE_JAR_POS_MM,
        half_extents_mm: PocDestructibleKind::WineJar.half_extents_mm(),
        yaw_mrad: 0,
    },
    PocDestructiblePropDesc {
        prop_id: 1,
        kind: PocDestructibleKind::TeaTable,
        pos_mm: [6_400, 0, -4_400],
        half_extents_mm: PocDestructibleKind::TeaTable.half_extents_mm(),
        yaw_mrad: 0,
    },
    PocDestructiblePropDesc {
        prop_id: 2,
        kind: PocDestructibleKind::TeaTable,
        pos_mm: [8_800, 0, -4_200],
        half_extents_mm: PocDestructibleKind::TeaTable.half_extents_mm(),
        yaw_mrad: 0,
    },
    PocDestructiblePropDesc {
        prop_id: 3,
        kind: PocDestructibleKind::TeaTable,
        pos_mm: [9_200, 0, -1_800],
        half_extents_mm: PocDestructibleKind::TeaTable.half_extents_mm(),
        yaw_mrad: 0,
    },
    PocDestructiblePropDesc {
        prop_id: 4,
        kind: PocDestructibleKind::WoodBench,
        pos_mm: [6_400, 0, -3_550],
        half_extents_mm: PocDestructibleKind::WoodBench.half_extents_mm(),
        yaw_mrad: 0,
    },
    PocDestructiblePropDesc {
        prop_id: 5,
        kind: PocDestructibleKind::WoodBench,
        pos_mm: [8_800, 0, -3_350],
        half_extents_mm: PocDestructibleKind::WoodBench.half_extents_mm(),
        yaw_mrad: 0,
    },
    PocDestructiblePropDesc {
        prop_id: 6,
        kind: PocDestructibleKind::WoodBench,
        pos_mm: [9_200, 0, -950],
        half_extents_mm: PocDestructibleKind::WoodBench.half_extents_mm(),
        yaw_mrad: 0,
    },
    PocDestructiblePropDesc {
        prop_id: 7,
        kind: PocDestructibleKind::WineJar,
        pos_mm: [7_600, 0, -2_100],
        half_extents_mm: PocDestructibleKind::WineJar.half_extents_mm(),
        yaw_mrad: 0,
    },
    PocDestructiblePropDesc {
        prop_id: 8,
        kind: PocDestructibleKind::WineJar,
        pos_mm: [8_200, 0, -2_600],
        half_extents_mm: PocDestructibleKind::WineJar.half_extents_mm(),
        yaw_mrad: 0,
    },
    PocDestructiblePropDesc {
        prop_id: 9,
        kind: PocDestructibleKind::WineJar,
        pos_mm: [7_300, 0, -1_500],
        half_extents_mm: PocDestructibleKind::WineJar.half_extents_mm(),
        yaw_mrad: 0,
    },
    PocDestructiblePropDesc {
        prop_id: 10,
        kind: PocDestructibleKind::StoneGuardianLion,
        pos_mm: [5_450, 0, -3_650],
        half_extents_mm: PocDestructibleKind::StoneGuardianLion.half_extents_mm(),
        yaw_mrad: -450,
    },
    PocDestructiblePropDesc {
        prop_id: 11,
        kind: PocDestructibleKind::StoneGuardianLion,
        pos_mm: [9_750, 0, -4_700],
        half_extents_mm: PocDestructibleKind::StoneGuardianLion.half_extents_mm(),
        yaw_mrad: -785,
    },
];

/// Marker component attached to intact Zone 3 destructible visual roots so `main.rs` / `poc_vfx.rs`
/// can sync Layer-A 6-DoF AVBD transforms and hide intact props the instant RBD VAT shatter begins.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct PocDestructiblePropVisual {
    pub prop_id: u16,
    pub kind: PocDestructibleKind,
}

/// Live Layer-A pure-integer 6-DoF state for a destructible courtyard prop (`destructibles.rs`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PocDestructibleState {
    pub prop_id: u16,
    pub kind: PocDestructibleKind,
    /// Center-of-mass world position in millimeters.
    pub pos_mm: [i32; 3],
    /// Linear velocity in mm/s.
    pub vel_mm_s: [i32; 3],
    /// Orientation unit quaternion in Q30 (`[x, y, z, w]`).
    pub quat_q30: [i32; 4],
    /// Half-extents in millimeters.
    pub half_extents_mm: [i32; 3],
    pub awake: bool,
    pub shattered: bool,
    pub break_tick: u64,
}

impl PocDestructibleState {
    pub const fn from_desc(d: PocDestructiblePropDesc) -> Self {
        Self {
            prop_id: d.prop_id,
            kind: d.kind,
            pos_mm: [d.pos_mm[0], d.pos_mm[1] + d.half_extents_mm[1], d.pos_mm[2]],
            vel_mm_s: [0, 0, 0],
            quat_q30: [0, 0, 0, Q30_ONE],
            half_extents_mm: d.half_extents_mm,
            awake: false,
            shattered: false,
            break_tick: 0,
        }
    }

    #[inline]
    pub fn aabb_m(self) -> ArenaAabb {
        let c = mm_to_vec3(self.pos_mm);
        let h = mm_to_vec3(self.half_extents_mm);
        ArenaAabb::new(c - h, c + h)
    }
}

/// Deterministic prop-shatter event emitted by Layer-A `destructibles.rs` / `combat_physics.rs`
/// and consumed strictly one-way by `poc_vfx.rs` (RBD VAT 3.0) and `xpbd_debris.rs`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PocPropBreakEvent {
    pub tick: u64,
    pub prop_id: u16,
    pub kind: PocDestructibleKind,
    pub origin_mm: [i32; 3],
    pub impulse_mm_s: [i32; 3],
}

/// R3 `PARITY-4` NPC skill tier (`Hick-Hyman` perceptual delay + emotional blackboard).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PocAiTier {
    #[default]
    Novice,
    Elite,
    Boss,
}

/// Pure-integer live snapshot of the symmetrical `PARITY-4` combat AI state published by Layer A.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PocParityAiSnapshot {
    pub tier: PocAiTier,
    pub reflex_bps: u16,
    pub perception_bps: u16,
    pub fear_bps: u16,
    pub aggression_bps: u16,
    pub delay_ticks: u8,
    pub attack_tokens_active: u8,
    pub feint_active: bool,
    pub bit_on_feint: bool,
}

/// Axis-aligned bounding box in world meters for exact arena / staircase collision.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ArenaAabb {
    pub min: Vec3,
    pub max: Vec3,
}

impl ArenaAabb {
    #[inline]
    pub const fn new(min: Vec3, max: Vec3) -> Self {
        Self { min, max }
    }

    #[inline]
    pub fn center(self) -> Vec3 {
        (self.min + self.max) * 0.5
    }

    #[inline]
    pub fn size(self) -> Vec3 {
        self.max - self.min
    }

    /// Resolves a sphere `(pos, radius)` against this solid AABB, returning `(pushed_pos, normal)`
    /// when intersecting.
    pub fn resolve_sphere(self, pos: Vec3, radius: f32) -> Option<(Vec3, Vec3)> {
        let closest = pos.clamp(self.min, self.max);
        let delta = pos - closest;
        let dist_sq = delta.length_squared();
        if dist_sq >= radius * radius {
            return None;
        }
        if dist_sq > 1e-10 {
            let dist = dist_sq.sqrt();
            let normal = delta / dist;
            return Some((closest + normal * radius, normal));
        }
        // Center is inside AABB: push out along minimum penetration face (prefer +Y on ties).
        let dx_min = pos.x - self.min.x;
        let dx_max = self.max.x - pos.x;
        let dy_min = pos.y - self.min.y;
        let dy_max = self.max.y - pos.y;
        let dz_min = pos.z - self.min.z;
        let dz_max = self.max.z - pos.z;

        let mut best_pen = dy_max;
        let mut normal = Vec3::Y;
        let mut pushed = Vec3::new(pos.x, self.max.y + radius, pos.z);

        let candidates = [
            (
                dx_min,
                Vec3::NEG_X,
                Vec3::new(self.min.x - radius, pos.y, pos.z),
            ),
            (
                dx_max,
                Vec3::X,
                Vec3::new(self.max.x + radius, pos.y, pos.z),
            ),
            (
                dz_min,
                Vec3::NEG_Z,
                Vec3::new(pos.x, pos.y, self.min.z - radius),
            ),
            (
                dz_max,
                Vec3::Z,
                Vec3::new(pos.x, pos.y, self.max.z + radius),
            ),
            (
                dy_min,
                Vec3::NEG_Y,
                Vec3::new(pos.x, self.min.y - radius, pos.z),
            ),
        ];
        for (pen, n, p) in candidates {
            if pen < best_pen {
                best_pen = pen;
                normal = n;
                pushed = p;
            }
        }
        Some((pushed, normal))
    }
}

/// Exact specification of the Zone 2 Timber Tavern Staircase & Balcony (`10` steps, `28°` pitch).
///
/// Steps ascend as `z` becomes more negative (`step 0` front edge at `z = z_bottom_m = 0.0`,
/// `step 9` back edge meeting the `2.60 m` balcony landing at `z = -4.89 m`).
/// A shove toward `+Z` from the landing tumbles an active ragdoll cleanly down all 10 steps
/// into the main courtyard in full camera view.
#[derive(Clone, Copy, Debug)]
pub struct StaircaseSpec {
    pub x_min_m: f32,
    pub x_max_m: f32,
    pub z_bottom_m: f32,
    pub step_count: usize,
    pub step_rise_m: f32,
    pub step_run_m: f32,
    pub landing_depth_m: f32,
    pub landing_y_m: f32,
}

pub const ZONE2_STAIRCASE: StaircaseSpec = StaircaseSpec {
    x_min_m: -10.3,
    x_max_m: -6.7,
    z_bottom_m: 0.0,
    step_count: 10,
    step_rise_m: 0.26,
    step_run_m: 0.489, // atan(0.26 / 0.489) == 28.0 deg
    landing_depth_m: 3.11,
    landing_y_m: 2.60,
};

impl StaircaseSpec {
    #[inline]
    pub fn center_x_m(&self) -> f32 {
        0.5 * (self.x_min_m + self.x_max_m)
    }

    #[inline]
    pub fn landing_z_front_m(&self) -> f32 {
        self.z_bottom_m - (self.step_count as f32) * self.step_run_m
    }

    #[inline]
    pub fn landing_z_back_m(&self) -> f32 {
        self.landing_z_front_m() - self.landing_depth_m
    }

    /// Exact AABBs for the 10 solid stair steps (indices `0..10`) plus the top balcony landing
    /// (index `10`). Shared by `arena.rs` mesh generation AND `active_ragdoll.rs` collision.
    pub fn aabbs(&self) -> [ArenaAabb; 11] {
        let mut out = [ArenaAabb::new(Vec3::ZERO, Vec3::ZERO); 11];
        for (i, slot) in out.iter_mut().take(self.step_count).enumerate() {
            let z_max = self.z_bottom_m - (i as f32) * self.step_run_m;
            let z_min = z_max - self.step_run_m;
            let top_y = ((i + 1) as f32) * self.step_rise_m;
            *slot = ArenaAabb::new(
                Vec3::new(self.x_min_m, 0.0, z_min),
                Vec3::new(self.x_max_m, top_y, z_max),
            );
        }
        out[10] = ArenaAabb::new(
            Vec3::new(self.x_min_m - 0.2, 0.0, self.landing_z_back_m()),
            Vec3::new(
                self.x_max_m + 0.2,
                self.landing_y_m,
                self.landing_z_front_m(),
            ),
        );
        out
    }

    /// Analytic top-surface elevation in meters at `(x, z)` (returns `0.0` outside staircase).
    #[allow(clippy::manual_range_contains)]
    pub fn surface_height_m(&self, x: f32, z: f32) -> f32 {
        if x >= self.x_min_m - 0.2
            && x <= self.x_max_m + 0.2
            && z >= self.landing_z_back_m()
            && z <= self.landing_z_front_m()
        {
            return self.landing_y_m;
        }
        if x >= self.x_min_m
            && x <= self.x_max_m
            && z <= self.z_bottom_m
            && z >= self.landing_z_front_m()
        {
            let dist_in = (self.z_bottom_m - z).max(0.0);
            let step_idx = ((dist_in / self.step_run_m).floor() as usize).min(self.step_count - 1);
            return ((step_idx + 1) as f32) * self.step_rise_m;
        }
        0.0
    }
}

/// Returns the authoritative courtyard + Zone 2 staircase floor height in meters at `(x, z)`.
#[inline]
pub fn courtyard_floor_height_m(x: f32, z: f32) -> f32 {
    let stair_y = ZONE2_STAIRCASE.surface_height_m(x, z);
    if stair_y > 0.0 {
        return stair_y;
    }
    let dx_b = x - ZONE4_BAGUA_CENTER.x;
    let dz_b = z - ZONE4_BAGUA_CENTER.z;
    if dx_b * dx_b + dz_b * dz_b <= ZONE4_BAGUA_RADIUS_M * ZONE4_BAGUA_RADIUS_M {
        return ZONE4_BAGUA_CENTER.y;
    }
    0.0
}

/// Pure-integer millimeter version of [`courtyard_floor_height_m`] for Layer-A `combat_physics.rs`
/// (zero floating-point operations!).
#[allow(clippy::manual_range_contains)]
pub const fn courtyard_floor_height_mm(x_mm: i32, z_mm: i32) -> i32 {
    // Landing: x in [-10_500, -6_500], z in [-8_000, -4_890] -> 2_600 mm
    if x_mm >= -10_500 && x_mm <= -6_500 && z_mm >= -8_000 && z_mm <= -4_890 {
        return 2_600;
    }
    // 10 steps: x in [-10_300, -6_700], z in [-4_890, 0], rise 260 mm, run 489 mm
    if x_mm >= -10_300 && x_mm <= -6_700 && z_mm >= -4_890 && z_mm <= 0 {
        let dist_in = -z_mm;
        let mut step_idx = dist_in / 489;
        if step_idx > 9 {
            step_idx = 9;
        }
        return (step_idx + 1) * 260;
    }
    // Bagua raised plinth: center (5_000, 6_500), radius 3_000 mm -> 60 mm
    let dx = (x_mm - 5_000) as i64;
    let dz = (z_mm - 6_500) as i64;
    if dx * dx + dz * dz <= 3_000_i64 * 3_000_i64 {
        return 60;
    }
    0
}

/// Authoritative exact triangle BVH of the Northern Song martial courtyard (`ground_bvh` for
/// `0.000 mm` `TriangleBvh` dual-foot IK on the `28°` Zone 2 staircase, balcony, Bagua plinth,
/// and flagstone courtyard; `obstacles_bvh` for Zone 2/3 crimson pillars and perimeter walls).
#[derive(Resource, Clone)]
pub struct PocArenaBvh {
    pub ground_bvh: TriangleBvh,
    pub obstacles_bvh: TriangleBvh,
}

impl Default for PocArenaBvh {
    fn default() -> Self {
        Self::build_courtyard()
    }
}

impl PocArenaBvh {
    /// Builds the exact deterministic `TriangleBvh` matching every courtyard slab, all 10 Zone 2
    /// `28°` stair steps, the `2.60 m` balcony landing, Zone 4 circular Bagua plinth, and pillars.
    pub fn build_courtyard() -> Self {
        let mut ground = TriangleMesh::empty();
        // Main 28 m × 28 m dark-flagstone floor slab (top face exactly at y = 0.0).
        ground.push_box(
            ZcVec3::new(-COURTYARD_HALF_EXTENT_M, -0.20, -COURTYARD_HALF_EXTENT_M),
            ZcVec3::new(COURTYARD_HALF_EXTENT_M, 0.0, COURTYARD_HALF_EXTENT_M),
        );
        // Zone 2: all 10 solid 28° stair steps + top 2.60 m balcony landing.
        for aabb in ZONE2_STAIRCASE.aabbs() {
            ground.push_box(
                ZcVec3::new(aabb.min.x, aabb.min.y, aabb.min.z),
                ZcVec3::new(aabb.max.x, aabb.max.y, aabb.max.z),
            );
        }
        // Zone 4: exact 32-segment cylindrical Bagua raised sand plate (top face y = 0.06 m).
        push_cylinder_mesh(
            &mut ground,
            ZONE4_BAGUA_CENTER.x,
            0.0,
            ZONE4_BAGUA_CENTER.y,
            ZONE4_BAGUA_CENTER.z,
            ZONE4_BAGUA_RADIUS_M,
            32,
        );
        ground.ensure_outward_winding();

        let mut obstacles = TriangleMesh::empty();
        for (px, pz, pr, ph) in ARENA_PILLARS {
            push_cylinder_mesh(&mut obstacles, px, 0.0, ph, pz, pr, 16);
        }
        // Perimeter walls (`±14.0 m`, height `3.2 m`, thickness `0.48 m`).
        obstacles.push_box(
            ZcVec3::new(-14.2, 0.0, -14.24),
            ZcVec3::new(14.2, 3.2, -13.76),
        );
        obstacles.push_box(
            ZcVec3::new(-14.2, 0.0, 13.76),
            ZcVec3::new(14.2, 3.2, 14.24),
        );
        obstacles.push_box(
            ZcVec3::new(-14.24, 0.0, -14.2),
            ZcVec3::new(-13.76, 3.2, 14.2),
        );
        obstacles.push_box(
            ZcVec3::new(13.76, 0.0, -14.2),
            ZcVec3::new(14.24, 3.2, 14.2),
        );
        obstacles.ensure_outward_winding();

        Self {
            ground_bvh: TriangleBvh::build(&ground),
            obstacles_bvh: TriangleBvh::build(&obstacles),
        }
    }

    /// Exact Möller-Trumbore downward vertical `-Y` raycast against `ground_bvh` starting at
    /// `(x, probe_top_y, z)`. Returns `(hit_y_m, surface_normal)` to `0.000 mm` precision.
    pub fn raycast_ground(&self, x: f32, z: f32, probe_top_y: f32) -> Option<(f32, Vec3)> {
        let origin = ZcVec3::new(x, probe_top_y, z);
        let dir = ZcVec3::new(0.0, -1.0, 0.0);
        let max_t = (probe_top_y + 2.0).max(4.0);
        let (t, _tri_id) = self.ground_bvh.raycast(origin, dir, max_t)?;
        let hit_y = probe_top_y - t;
        let normal = self
            .ground_bvh
            .signed_distance_within(ZcVec3::new(x, hit_y + 0.002, z), 0.05)
            .map(|h| {
                Vec3::new(h.outward_normal.x, h.outward_normal.y, h.outward_normal.z)
                    .normalize_or_zero()
            })
            .filter(|n| n.y > 0.25)
            .unwrap_or(Vec3::Y);
        Some((hit_y, normal))
    }

    #[inline]
    pub fn ground_tri_count(&self) -> usize {
        self.ground_bvh.tri_count()
    }
}

fn push_cylinder_mesh(
    mesh: &mut TriangleMesh,
    cx: f32,
    y_min: f32,
    y_max: f32,
    cz: f32,
    radius: f32,
    segments: usize,
) {
    let segs = segments.max(8);
    let mut verts = Vec::with_capacity(segs * 2 + 2);
    let mut tris = Vec::with_capacity(segs * 4);
    let top_center = 0usize;
    let bot_center = 1usize;
    verts.push(ZcVec3::new(cx, y_max, cz));
    verts.push(ZcVec3::new(cx, y_min, cz));
    for i in 0..segs {
        let a = (i as f32) * std::f32::consts::TAU / (segs as f32);
        let x = cx + radius * a.cos();
        let z = cz + radius * a.sin();
        verts.push(ZcVec3::new(x, y_max, z));
        verts.push(ZcVec3::new(x, y_min, z));
    }
    for i in 0..segs {
        let next = (i + 1) % segs;
        let t0 = 2 + i * 2;
        let b0 = t0 + 1;
        let t1 = 2 + next * 2;
        let b1 = t1 + 1;
        tris.push([top_center, t1, t0]);
        tris.push([bot_center, b0, b1]);
        tris.push([t0, t1, b1]);
        tris.push([t0, b1, b0]);
    }
    mesh.append(&TriangleMesh::new(verts, tris));
}

/// Exact analytical collision push-out for a sphere against courtyard floor (`y = 0`),
/// all 10 Zone 2 staircase steps + landing, pillars, and outer courtyard boundary walls.
/// Returns `(resolved_pos, strongest_contact_normal)`.
pub fn resolve_sphere_vs_arena(mut pos: Vec3, radius: f32) -> (Vec3, Option<Vec3>) {
    let mut hit_normal: Option<Vec3> = None;

    // 1. Courtyard floor plane (`y = 0`).
    if pos.y < radius {
        pos.y = radius;
        hit_normal = Some(Vec3::Y);
    }

    // 2. Zone 2 staircase 10 steps + balcony landing.
    for aabb in ZONE2_STAIRCASE.aabbs() {
        if let Some((pushed, normal)) = aabb.resolve_sphere(pos, radius) {
            pos = pushed;
            hit_normal = Some(match hit_normal {
                Some(prev) => (prev + normal).normalize_or_zero(),
                None => normal,
            });
        }
    }

    // 3. Courtyard pillars (vertical cylinders).
    for (px, pz, pr, ph) in ARENA_PILLARS {
        if pos.y - radius <= ph {
            let dx = pos.x - px;
            let dz = pos.z - pz;
            let dist_sq = dx * dx + dz * dz;
            let min_d = pr + radius;
            if dist_sq < min_d * min_d {
                let dist = dist_sq.sqrt().max(1e-5);
                let nx = dx / dist;
                let nz = dz / dist;
                pos.x = px + nx * min_d;
                pos.z = pz + nz * min_d;
                let n = Vec3::new(nx, 0.0, nz);
                hit_normal = Some(match hit_normal {
                    Some(prev) => (prev + n).normalize_or_zero(),
                    None => n,
                });
            }
        }
    }

    // 4. Courtyard perimeter walls (`±13.8 m`).
    let wall_lim = COURTYARD_HALF_EXTENT_M - 0.2 - radius;
    if pos.x < -wall_lim {
        pos.x = -wall_lim;
        hit_normal = Some(Vec3::X);
    } else if pos.x > wall_lim {
        pos.x = wall_lim;
        hit_normal = Some(Vec3::NEG_X);
    }
    if pos.z < -wall_lim {
        pos.z = -wall_lim;
        hit_normal = Some(Vec3::Z);
    } else if pos.z > wall_lim {
        pos.z = wall_lim;
        hit_normal = Some(Vec3::NEG_Z);
    }

    (pos, hit_normal)
}

/// Convert integer millimeters `[x, y, z]` to Bevy world meters `Vec3`.
#[inline]
pub fn mm_to_vec3(mm: [i32; 3]) -> Vec3 {
    Vec3::new(
        mm[0] as f32 * 0.001,
        mm[1] as f32 * 0.001,
        mm[2] as f32 * 0.001,
    )
}

/// Convert Q16 fixed-point vector `[x, y, z]` to `Vec3`.
#[inline]
pub fn q16_to_vec3(v: [i32; 3]) -> Vec3 {
    const INV_Q16: f32 = 1.0 / 65_536.0;
    Vec3::new(
        v[0] as f32 * INV_Q16,
        v[1] as f32 * INV_Q16,
        v[2] as f32 * INV_Q16,
    )
}

/// Convert Q30 unit quaternion `[x, y, z, w]` to normalized Bevy `Quat`.
#[inline]
pub fn quat_q30_to_bevy(q: [i32; 4]) -> Quat {
    const INV_Q30: f32 = 1.0 / (Q30_ONE as f32);
    let raw = Quat::from_xyzw(
        q[0] as f32 * INV_Q30,
        q[1] as f32 * INV_Q30,
        q[2] as f32 * INV_Q30,
        q[3] as f32 * INV_Q30,
    );
    if raw.length_squared() > 1e-8 {
        raw.normalize()
    } else {
        Quat::IDENTITY
    }
}

/// Active POC benchmark/capture round (`r0..r4`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PocScenario {
    #[default]
    R0,
    R1,
    R2,
    R3,
    R4,
}

impl PocScenario {
    pub fn from_str_strict(s: &str) -> Result<Self, String> {
        match s.to_ascii_lowercase().as_str() {
            "r0" => Ok(Self::R0),
            "r1" => Ok(Self::R1),
            "r2" => Ok(Self::R2),
            "r3" => Ok(Self::R3),
            "r4" => Ok(Self::R4),
            other => Err(format!("unknown poc scenario `{other}` (expected r0..r4)")),
        }
    }

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::R0 => "r0",
            Self::R1 => "r1",
            Self::R2 => "r2",
            Self::R3 => "r3",
            Self::R4 => "r4",
        }
    }
}

/// Deterministic R0 dual-showcase beats (600 ticks @ 60 Hz = 10.0 s).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PocShowcaseBeat {
    /// Ticks `0..100` (Zone 1): Grounded Center Guard vs Vom Tag, static `qa/burst_00` + Water Slash + first bind.
    #[default]
    GuardAndWaterSlash,
    /// Ticks `100..210` (Zone 1): Compound *Zwerchhau/截剑* cross-cut, blade bind recoil, Fire Spell arcs + 8×8 Pyro detonation.
    ZwerchhauBindAndFire,
    /// Ticks `210..330` (Zone 1 -> Zone 3): Crawling Lightning arcs + POM fissure + WineJar RBD VAT shatter + wet blood pool + moving `qa/burst_01`.
    LightningAndWineJarShatter,
    /// Ticks `330..470` (Zone 2): 10-step 28° timber staircase clash -> shove -> 15-body active ragdoll auto-roll -> upright get-up!
    StairDismountAutoRoll,
    /// Ticks `470..600` (Zone 4): Daoist Bagua sand plate `4,096`-grain Chladni PBD + Water/Fire finale.
    CircleDivinChladniFinale,
}

impl PocShowcaseBeat {
    pub const fn from_tick(tick: u64) -> Self {
        match tick {
            0..100 => Self::GuardAndWaterSlash,
            100..210 => Self::ZwerchhauBindAndFire,
            210..330 => Self::LightningAndWineJarShatter,
            330..470 => Self::StairDismountAutoRoll,
            _ => Self::CircleDivinChladniFinale,
        }
    }

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::GuardAndWaterSlash => "guard_and_water_slash",
            Self::ZwerchhauBindAndFire => "zwerchhau_bind_and_fire",
            Self::LightningAndWineJarShatter => "lightning_and_wine_jar_shatter",
            Self::StairDismountAutoRoll => "stair_dismount_auto_roll",
            Self::CircleDivinChladniFinale => "circle_divin_chladni_finale",
        }
    }
}

/// Authoritative martial stance / action state computed in Layer-A `combat_physics.rs`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PocGuardStance {
    #[default]
    CenterGuard,
    VomTagHigh,
    AlberLow,
    SideLeft,
    SideRight,
    DiagonalSlash,
    ZwerchhauCrossCut,
    Thrust,
    BindRecoil,
    ShoveImpulse,
    RagdollFalling,
}

/// All 6 Northern Song martial weapon archetypes for R4 6-weapon & compound-technique mastery.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PocWeaponKind {
    /// Narrow Northern Song straight sword (`Jian`): *Zwerchhau / 截剑*, `< 5%` indoor wall-clank.
    #[default]
    Jian,
    /// Wide curved Song heavy ring-pommel saber (`Dadao`): *Chan-Tou / 缠头*, wide momentum cleave.
    Dadao,
    /// Long Song spear (`Qiang`): *Na-Zha / 拿扎* spiral bind + high-penetration axial thrust.
    Qiang,
    /// Iron-ferruled Song combat long staff (`Tiegon`): sweeping momentum control + shockwave stagger.
    Tiegon,
    /// Song folding iron war-fan (`Tieshan`): close-range wrist-bind fold + quick counter.
    Tieshan,
    /// Compact twin forged short daggers (`Shuangbi`): zero-wall-clank close-in slip + draw-cut shear.
    Shuangbi,
}

impl PocWeaponKind {
    pub const ALL: [Self; 6] = [
        Self::Jian,
        Self::Dadao,
        Self::Qiang,
        Self::Tiegon,
        Self::Tieshan,
        Self::Shuangbi,
    ];

    pub const fn bit(self) -> u8 {
        match self {
            Self::Jian => 1 << 0,
            Self::Dadao => 1 << 1,
            Self::Qiang => 1 << 2,
            Self::Tiegon => 1 << 3,
            Self::Tieshan => 1 << 4,
            Self::Shuangbi => 1 << 5,
        }
    }

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Jian => "jian",
            Self::Dadao => "dadao",
            Self::Qiang => "qiang",
            Self::Tiegon => "tiegon",
            Self::Tieshan => "tieshan",
            Self::Shuangbi => "shuangbi",
        }
    }

    pub const fn glb_asset_path(self) -> &'static str {
        match self {
            Self::Jian => "models/rbd_vat/weapons/jian.glb",
            Self::Dadao => "models/rbd_vat/weapons/dadao.glb",
            Self::Qiang => "models/rbd_vat/weapons/qiang.glb",
            Self::Tiegon => "models/rbd_vat/weapons/tiegon.glb",
            Self::Tieshan => "models/rbd_vat/weapons/tieshan.glb",
            Self::Shuangbi => "models/rbd_vat/weapons/shuangbi.glb",
        }
    }
}

/// R4 compound simultaneous offense+defense martial techniques across all 6 Northern Song weapons.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PocCompoundTechnique {
    #[default]
    None,
    /// `Jian`: *Zwerchhau / 截剑* high-guard horizontal cross-cut + cover.
    ZwerchhauJieJian,
    /// `Dadao`: *Chan-Tou / 缠头* heavy momentum wrap + armor cleave.
    ChanTouWrap,
    /// `Qiang`: *Na-Zha / 拿扎* spiral polearm bind + axial thrust.
    NaZhaSpiral,
    /// `Tiegon`: sweeping iron-staff momentum control + shockwave stagger.
    TiegonSweep,
    /// `Tieshan`: iron war-fan close-range wrist-bind fold + quick counter.
    TieshanWristFold,
    /// `Shuangbi`: twin short daggers close-in slip + draw-cut shear.
    ShuangbiSlipShear,
}

/// Opt-in R4 `Core3d` GPU compute PBD tier resource (wraps `jianghu_core::user_options::GpuPbdTier`:
/// `Off` default on R0..R3 and 12 GiB runs; `Low64k` default on `-PocScenario r4`).
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PocGpuPbdConfig {
    pub tier: GpuPbdTier,
}

/// Physical attack modality evaluated by `kinetic_damage.rs` (DP2 canonical fold).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PocAttackModality {
    #[default]
    Chop,
    DrawCut,
    Thrust,
    FlatSlap,
}

/// Skeletal rig archetype targeted by `poc_anim.rs` / `poc_footing.rs` (proves shared 8-pose
/// martial library parity across 27J HM08 and 0-clip 72J rigs in R2).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PocRigArchetype {
    #[default]
    Hm08_27j,
    Citizen72j,
}

/// R2 Zero-Moment Point support-polygon balance transition emitted by Layer-A `combat_physics.rs`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PocZmpBalanceEventKind {
    /// Reactive recovery slip-step when ZMP exceeds flat or stair support margin.
    ZmpSlipStep,
    /// Unrecoverable stair support-polygon overshoot triggering active-ragdoll stair dismount.
    ZmpStairDismount,
}

/// Pure-integer R2 ZMP balance event emitted by Layer A and consumed one-way by `poc_footing.rs`
/// and `active_ragdoll.rs`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PocZmpBalanceEvent {
    pub tick: u64,
    pub duelist_id: u8,
    pub kind: PocZmpBalanceEventKind,
    /// Zero-Moment Point world position in millimeters.
    pub zmp_mm: [i32; 3],
    /// Support polygon overshoot in millimeters (`> 0` when outside support hull).
    pub margin_overshoot_mm: i32,
    /// Recovery step or shove direction in Q16 fixed-point (`Q16_ONE = 65_536`).
    pub push_dir_q16: [i32; 3],
}

/// Authoritative per-duelist state published strictly one-way by Layer-A `combat_physics.rs`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PocDuelistState {
    /// `0` = Hero (`song_hero_xingzhe_27j_fit.glb`), `1` = Opponent (`song_warlord_hu_27j.glb`).
    pub id: u8,
    pub is_hero: bool,
    /// Root ground position in world millimeters.
    pub pos_mm: [i32; 3],
    /// Root velocity in mm/s.
    pub vel_mm_s: [i32; 3],
    /// Facing yaw in milliradians (`0` = `+Z`, `PI/2 ≈ 1571` = `+X`).
    pub facing_yaw_mrad: i32,
    /// Torso orientation quaternion (`[x, y, z, w]` in Q30).
    pub torso_quat_q30: [i32; 4],
    /// Sword-hand grip world position in mm.
    pub sword_hand_pos_mm: [i32; 3],
    /// Sword-hand world orientation (`[x, y, z, w]` in Q30).
    pub sword_hand_quat_q30: [i32; 4],
    /// Weapon blade hilt world position in mm.
    pub blade_hilt_mm: [i32; 3],
    /// Weapon blade tip world position in mm (`~1.05 m` Song longsword).
    pub blade_tip_mm: [i32; 3],
    /// Weapon blade world orientation (`[x, y, z, w]` in Q30).
    pub blade_quat_q30: [i32; 4],
    /// Crossguard left & right endpoints in mm (`±115 mm` perpendicular to blade).
    pub crossguard_l_mm: [i32; 3],
    pub crossguard_r_mm: [i32; 3],
    /// Blade tip velocity in mm/s (used by VFX wakes & slash trails).
    pub blade_vel_tip_mm_s: [i32; 3],
    /// Current martial guard / cut / bind / shove state.
    pub guard: PocGuardStance,
    /// Action progress in basis points (`0..=10_000`).
    pub attack_phase_bps: u16,
    /// Health & posture bars (`0..=10_000`).
    pub hp_bps: u16,
    pub posture_bps: u16,
    /// True while steel-on-steel blade/crossguard bind contact is active.
    pub in_bind: bool,
    /// True while Layer-B 15-body active ragdoll owns this duelist's pose (e.g., stair shove).
    pub in_ragdoll: bool,
    /// Tick when active ragdoll was triggered.
    pub ragdoll_trigger_tick: u64,
    /// Shove / knockdown impulse in mm/s applied at ragdoll entry.
    pub ragdoll_impulse_mm_s: [i32; 3],
    /// Instantaneous free-swing PD pose tracking error in millidegrees (`<= 2_000` = `<= 2.0°`).
    pub pd_pose_err_mdeg: i32,
    /// Maximum blade penetration depth in micrometers (`<= 2_000` = `<= 2.0 mm`).
    pub blade_penetration_um: i32,
    /// Equipped weapon archetype (`Jian` default for R0 parity; `Dadao` exercised in R1).
    pub weapon: PocWeaponKind,
    /// Remaining flat-slap AVBD bounce recovery ticks (`>= 8` on flat slap).
    pub flat_slap_recovery_ticks: u16,
    /// Remaining indoor pillar/wall-clank shock stun ticks.
    pub wall_clank_stun_ticks: u16,
    /// Current steel-on-steel Forte-vs-Foible bind leverage ratio (`10_000` = neutral).
    pub bind_leverage_bps: u16,
    /// Active recoil / push deflection unit vector in Q16 fixed-point (`Q16_ONE = 65_536`).
    pub recoil_dir_q16: [i32; 3],
    /// Skeletal rig archetype (`Hm08_27j` for Hero; `Citizen72j` for 0-clip 72J R2 Opponent).
    pub rig: PocRigArchetype,
    /// R2 phase-matched start-time ticks skipped on compatible follow-up cuts (`set_seek_time`).
    pub swing_entry_tick_skip: u16,
    /// R2 baseline full windup ticks prior to phase-matched entry skipping.
    pub swing_base_windup_ticks: u16,
    /// R2 signed ZMP support-polygon margin in mm (`>= 0` balanced, `< 0` unstable).
    pub zmp_margin_mm: i32,
    /// R2 lower-body strafe/locomotion velocity in mm/s for `AnimationMask (u64)` split.
    pub strafe_vel_mm_s: [i32; 3],
    /// R4 active compound offense+defense martial technique (all 6 Song weapons).
    pub compound_technique: PocCompoundTechnique,
}

impl PocDuelistState {
    pub fn hero_default() -> Self {
        Self {
            id: 0,
            is_hero: true,
            pos_mm: [-1_400, 0, 1_200],
            vel_mm_s: [0, 0, 0],
            facing_yaw_mrad: 2_356, // facing NE toward opponent at (+1.4, -1.2)
            torso_quat_q30: [0, 0, 0, Q30_ONE],
            sword_hand_pos_mm: [-1_150, 1_120, 880],
            sword_hand_quat_q30: [0, 0, 0, Q30_ONE],
            blade_hilt_mm: [-1_150, 1_120, 880],
            blade_tip_mm: [-420, 1_480, 140],
            blade_quat_q30: [0, 0, 0, Q30_ONE],
            crossguard_l_mm: [-1_230, 1_120, 800],
            crossguard_r_mm: [-1_070, 1_120, 960],
            blade_vel_tip_mm_s: [0, 0, 0],
            guard: PocGuardStance::CenterGuard,
            attack_phase_bps: 0,
            hp_bps: 10_000,
            posture_bps: 10_000,
            in_bind: false,
            in_ragdoll: false,
            ragdoll_trigger_tick: 0,
            ragdoll_impulse_mm_s: [0, 0, 0],
            pd_pose_err_mdeg: 0,
            blade_penetration_um: 0,
            weapon: PocWeaponKind::Jian,
            flat_slap_recovery_ticks: 0,
            wall_clank_stun_ticks: 0,
            bind_leverage_bps: 10_000,
            recoil_dir_q16: [0, 0, 0],
            rig: PocRigArchetype::Hm08_27j,
            swing_entry_tick_skip: 0,
            swing_base_windup_ticks: 0,
            zmp_margin_mm: 180,
            strafe_vel_mm_s: [0, 0, 0],
            compound_technique: PocCompoundTechnique::None,
        }
    }

    pub fn opponent_default() -> Self {
        Self {
            id: 1,
            is_hero: false,
            pos_mm: [1_400, 0, -1_200],
            vel_mm_s: [0, 0, 0],
            facing_yaw_mrad: -785, // facing SW toward hero
            torso_quat_q30: [0, 0, 0, Q30_ONE],
            sword_hand_pos_mm: [1_180, 1_540, -980],
            sword_hand_quat_q30: [0, 0, 0, Q30_ONE],
            blade_hilt_mm: [1_180, 1_540, -980],
            blade_tip_mm: [680, 2_260, -450],
            blade_quat_q30: [0, 0, 0, Q30_ONE],
            crossguard_l_mm: [1_100, 1_540, -1_060],
            crossguard_r_mm: [1_260, 1_540, -900],
            blade_vel_tip_mm_s: [0, 0, 0],
            guard: PocGuardStance::VomTagHigh,
            attack_phase_bps: 0,
            hp_bps: 10_000,
            posture_bps: 10_000,
            in_bind: false,
            in_ragdoll: false,
            ragdoll_trigger_tick: 0,
            ragdoll_impulse_mm_s: [0, 0, 0],
            pd_pose_err_mdeg: 0,
            blade_penetration_um: 0,
            weapon: PocWeaponKind::Jian,
            flat_slap_recovery_ticks: 0,
            wall_clank_stun_ticks: 0,
            bind_leverage_bps: 10_000,
            recoil_dir_q16: [0, 0, 0],
            rig: PocRigArchetype::Hm08_27j,
            swing_entry_tick_skip: 0,
            swing_base_windup_ticks: 0,
            zmp_margin_mm: 180,
            strafe_vel_mm_s: [0, 0, 0],
            compound_technique: PocCompoundTechnique::None,
        }
    }

    /// Secondary 0-clip 72J martial flanker (`id = 2`) for R4's 1v2 Attack-Token Director encounter.
    pub fn flanker_default() -> Self {
        Self {
            id: 2,
            is_hero: false,
            pos_mm: [2_800, 0, 1_400],
            vel_mm_s: [0, 0, 0],
            facing_yaw_mrad: -1_571,
            torso_quat_q30: [0, 0, 0, Q30_ONE],
            sword_hand_pos_mm: [2_520, 1_260, 1_360],
            sword_hand_quat_q30: [0, 0, 0, Q30_ONE],
            blade_hilt_mm: [2_520, 1_260, 1_360],
            blade_tip_mm: [1_420, 1_420, 1_260],
            blade_quat_q30: [0, 0, 0, Q30_ONE],
            crossguard_l_mm: [2_520, 1_260, 1_260],
            crossguard_r_mm: [2_520, 1_260, 1_460],
            blade_vel_tip_mm_s: [0, 0, 0],
            guard: PocGuardStance::CenterGuard,
            attack_phase_bps: 0,
            hp_bps: 10_000,
            posture_bps: 10_000,
            in_bind: false,
            in_ragdoll: false,
            ragdoll_trigger_tick: 0,
            ragdoll_impulse_mm_s: [0, 0, 0],
            pd_pose_err_mdeg: 0,
            blade_penetration_um: 0,
            weapon: PocWeaponKind::Qiang,
            flat_slap_recovery_ticks: 0,
            wall_clank_stun_ticks: 0,
            bind_leverage_bps: 10_000,
            recoil_dir_q16: [0, 0, 0],
            rig: PocRigArchetype::Citizen72j,
            swing_entry_tick_skip: 0,
            swing_base_windup_ticks: 0,
            zmp_margin_mm: 180,
            strafe_vel_mm_s: [0, 0, 0],
            compound_technique: PocCompoundTechnique::NaZhaSpiral,
        }
    }

    #[inline]
    pub fn pos_m(&self) -> Vec3 {
        mm_to_vec3(self.pos_mm)
    }

    #[inline]
    pub fn facing_yaw_rad(&self) -> f32 {
        self.facing_yaw_mrad as f32 * 0.001
    }
}

/// Canonical VFX / Audio trigger kinds emitted by Layer-A `combat_physics.rs` and consumed
/// strictly one-way by `poc_vfx.rs`, `poc_pbd.rs`, and `telemetry.rs::PocAudioSynth`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PocVfxEventKind {
    /// Steel-on-steel blade bind or crossguard catch sparks + metallic clang.
    BladeBindSpark,
    /// `[Water Slash]` (`sWmOa9It3bs`): AlphaMode::Mask WPO curling water slash + reflection + caustics.
    WaterSlashRibbon,
    /// `[Fire Spell]` (`IPAfyFhDJcA`): orbital WPO crescent flame/soot ribbon.
    FireSpellArc,
    /// `[Fire Spell]` (`IPAfyFhDJcA`): 8×8 FlipBook volumetric combustion detonation + scorch fissure.
    PyroDetonation,
    /// `[Lightning]` (`5ZQdZOK8hhg`): skeletal crawling lightning arcs + glowing POM crater fissure.
    LightningCrawl,
    /// `[Fallen Knight]` (`em_U_xk7pBk`): glossy wet crimson blood / wine POM floor decal.
    WetBloodSplatter,
    /// `[Fallen Knight]` (`em_U_xk7pBk`): Zone 3 Northern Song WineJar RBD VAT 3.0 shatter.
    WineJarShatter,
    /// `[Circle Divin]` (`IFG-IIUKKzk`): Zone 4 Bagua sand plate Chladni standing-wave PBD pulse.
    ChladniResonancePulse,
    /// `Buddy induced stair dismount`: Zone 2 balcony shove impulse burst.
    StairShoveImpact,
    /// R1 Zone 2 crimson timber pillar / wall-clank sparks + timber-steel knock.
    WallClankSpark,
    /// R1 poor edge-alignment flat-slap AVBD bounce deflection ring + dull metallic slap.
    FlatSlapBounce,
    /// R1 Forte-vs-Foible steel bind leverage push sparks + scraping steel ring.
    BindLeveragePush,
    /// R2 Vector-Heat crease-smoothed crawling elemental arc burst across live bones.
    VectorHeatArcBurst,
    /// R2 instanced ShaderBuffer POM fissure / wet-blood battle aftermath decal impact.
    DecalBatchImpact,
    /// R3 Song lacquer `TeaTable` / `WoodBench` splintering wood shatter.
    PropShatterWood,
    /// R3 carved Song `StoneGuardianLion` limestone fracture impact.
    PropShatterStone,
    /// R3 high-speed sword-wake aerodynamic silk cloth gust.
    ClothWakeGust,
    /// R4 `Core3d` 65,536-grain GPU compute PBD Bagua sand shockwave impulse ring.
    GpuPbdShockwave,
}

/// Deterministic event record emitted during a Layer-A physics tick.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PocVfxEvent {
    pub tick: u64,
    pub kind: PocVfxEventKind,
    pub origin_mm: [i32; 3],
    pub dir_q16: [i32; 3],
    pub intensity_bps: u16,
    /// `0` = hero, `1` = opponent, `255` = world/prop.
    pub target_duelist: u8,
}

/// R1 pure-integer kinetic impact event (Center of Percussion + edge alignment + DP2 fold)
/// emitted by Layer-A `combat_physics.rs`/`kinetic_damage.rs` and read one-way by
/// `poc_anim.rs`, `poc_vfx.rs`, and `telemetry.rs`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KineticHitEvent {
    pub tick: u64,
    pub attacker_id: u8,
    pub defender_id: u8,
    pub weapon: PocWeaponKind,
    pub modality: PocAttackModality,
    pub impact_mm: [i32; 3],
    /// Deflection / knockback impulse vector in mm/s.
    pub impulse_mm_s: [i32; 3],
    /// Contact location along blade (`0` = hilt, `10_000` = tip; sweet spot CoP `≈ 7_200`).
    pub blade_s_bps: u16,
    /// Center of Percussion multiplier (`5_500..=13_500` bps).
    pub cop_mult_bps: u16,
    /// Edge alignment `cos²θ` (`0..=10_000` bps; `< 4_500` triggers flat-slap bounce).
    pub edge_align_bps: u16,
    pub is_flat_slap: bool,
    /// AVBD bounce restitution in bps (`>= 4_000` on flat slap).
    pub bounce_restitution_bps: u16,
    /// Extra recovery ticks inflicted on attacker (`>= 8` on flat slap).
    pub recovery_ticks: u16,
    pub final_damage_bps: u16,
    pub posture_damage_bps: u16,
}

/// R1 pure-integer swept-blade indoor pillar/wall-clank event emitted by Layer-A CCD.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WallClankEvent {
    pub tick: u64,
    pub duelist_id: u8,
    pub weapon: PocWeaponKind,
    /// Index into `ARENA_PILLARS_MM` (`0..4`, or `u8::MAX` for perimeter courtyard wall).
    pub pillar_idx: u8,
    pub contact_mm: [i32; 3],
    /// Outward surface normal in Q16 fixed-point (`Q16_ONE = 65_536`).
    pub normal_q16: [i32; 3],
    /// Blade/hand deflection recoil velocity in mm/s.
    pub recoil_vel_mm_s: [i32; 3],
    pub stun_ticks: u16,
}

/// R1 pure-integer Forte-vs-Foible steel bind leverage displacement event.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BindLeverageEvent {
    pub tick: u64,
    /// Duelist holding stronger Forte leverage (`0` = hero, `1` = opponent).
    pub winner_id: u8,
    pub contact_mm: [i32; 3],
    /// Push direction from winner toward loser in Q16 fixed-point (`Q16_ONE = 65_536`).
    pub push_dir_q16: [i32; 3],
    /// Leverage ratio `ρ_bind` in bps (`10_000` = neutral; `> 10_000` = winner dominates).
    pub leverage_ratio_bps: u16,
    pub winner_s_bps: u16,
    pub loser_s_bps: u16,
    /// Physical guard displacement impulse applied to loser in mm.
    pub guard_disp_mm: i32,
    pub posture_drain_bps: u16,
}

/// Shared Layer-A authoritative state Resource owned/written ONLY by `combat_physics.rs`
/// and read strictly one-way by `poc_anim.rs`, `active_ragdoll.rs`, `poc_vfx.rs`, `poc_pbd.rs`,
/// camera director, and `telemetry.rs`.
#[derive(Resource, Clone, Debug)]
pub struct PocSimState {
    pub scenario: PocScenario,
    pub tick: u64,
    pub sim_time_s: f32,
    pub current_beat: PocShowcaseBeat,
    pub duelists: [PocDuelistState; 2],
    pub bind_active: bool,
    pub bind_events_total: u32,
    pub bind_point_mm: [i32; 3],
    pub blade_penetration_mm: f32,
    pub pd_pose_err_deg: f32,
    pub last_layer_a_step_us: u64,
    pub state_hash_hex: String,
    pub stair_shove_triggered: bool,
    pub stair_shove_tick: u64,
    pub stair_shove_impulse_mm_s: [i32; 3],
    pub wine_jar_shattered: bool,
    pub wine_jar_break_tick: u64,
    pub chladni_mode_m: u32,
    pub chladni_mode_n: u32,
    pub chladni_freq_hz: f32,
    /// Events emitted during the current tick (cleared by `combat_physics` at the start of the next tick).
    pub tick_events: Vec<PocVfxEvent>,
    /// R1 per-tick kinetic hit / flat-slap bounce events (cleared at start of each tick).
    pub tick_kinetic_hits: Vec<KineticHitEvent>,
    /// R1 per-tick indoor pillar/wall-clank events (cleared at start of each tick).
    pub tick_wall_clanks: Vec<WallClankEvent>,
    /// R1 per-tick Forte-vs-Foible bind leverage events (cleared at start of each tick).
    pub tick_bind_leverages: Vec<BindLeverageEvent>,
    /// R2 per-tick ZMP balance slip-step / stair-dismount events (cleared at start of each tick).
    pub tick_zmp_events: Vec<PocZmpBalanceEvent>,
    /// R3 live Layer-A 6-DoF AVBD destructible courtyard props (`ZONE3_DESTRUCTIBLE_PROPS`).
    pub destructible_props: Vec<PocDestructibleState>,
    /// R3 per-tick prop shatter events triggering RBD VAT 3.0 + XPBD debris (cleared each tick).
    pub tick_prop_breaks: Vec<PocPropBreakEvent>,
    /// R3 live `PARITY-4` AI snapshot (delay buffer, emotional blackboard, GDC attack tokens).
    pub parity_ai: PocParityAiSnapshot,
    /// R4 secondary 0-clip 72J martial flanker (`id = 2`) for the 1v2 Attack-Token encounter.
    pub flanker: Option<PocDuelistState>,
    /// True while R4's 1v2 flanker is actively engaged on the courtyard.
    pub flanker_active: bool,
    /// R4 active compound technique showcased on Hero or Opponent.
    pub active_compound_technique: PocCompoundTechnique,
    /// R4 bitmask of `PocWeaponKind::bit()` exercised during the live showcase (`0b0011_1111` = 6).
    pub weapons_exercised_mask: u8,
    /// R4 peak concurrent active attackers allowed by the GDC Attack-Token Director (`<= 2`).
    pub duel_1v2_attack_tokens_max: u8,
    /// Cumulative R1/R2/R3 event counters for `track_log.jsonl` telemetry.
    pub wall_clank_events_total: u32,
    pub flat_slap_events_total: u32,
    pub bind_leverage_events_total: u32,
    pub zmp_slip_steps_total: u32,
    pub phase_chain_skips_total: u32,
    pub prop_breaks_total: u32,
    /// Cumulative event log for deterministic 48 kHz WAV synthesis at capture finish.
    pub audio_event_history: Vec<PocVfxEvent>,
}

impl Default for PocSimState {
    fn default() -> Self {
        Self::new(PocScenario::R0)
    }
}

impl PocSimState {
    pub fn new(scenario: PocScenario) -> Self {
        let mut duelists = [
            PocDuelistState::hero_default(),
            PocDuelistState::opponent_default(),
        ];
        if scenario != PocScenario::R0 {
            duelists[1].weapon = PocWeaponKind::Dadao;
        }
        if matches!(
            scenario,
            PocScenario::R2 | PocScenario::R3 | PocScenario::R4
        ) {
            duelists[1].rig = PocRigArchetype::Citizen72j;
        }
        Self {
            scenario,
            tick: 0,
            sim_time_s: 0.0,
            current_beat: PocShowcaseBeat::GuardAndWaterSlash,
            duelists,
            bind_active: false,
            bind_events_total: 0,
            bind_point_mm: [0, 1_300, 0],
            blade_penetration_mm: 0.0,
            pd_pose_err_deg: 0.0,
            last_layer_a_step_us: 0,
            state_hash_hex: "0000000000000000".to_owned(),
            stair_shove_triggered: false,
            stair_shove_tick: 0,
            stair_shove_impulse_mm_s: [0, 0, 0],
            wine_jar_shattered: false,
            wine_jar_break_tick: 0,
            chladni_mode_m: 3,
            chladni_mode_n: 5,
            chladni_freq_hz: 1.4,
            tick_events: Vec::with_capacity(8),
            tick_kinetic_hits: Vec::with_capacity(4),
            tick_wall_clanks: Vec::with_capacity(4),
            tick_bind_leverages: Vec::with_capacity(4),
            tick_zmp_events: Vec::with_capacity(4),
            destructible_props: ZONE3_DESTRUCTIBLE_PROPS
                .iter()
                .copied()
                .map(PocDestructibleState::from_desc)
                .collect(),
            tick_prop_breaks: Vec::with_capacity(8),
            parity_ai: PocParityAiSnapshot {
                tier: PocAiTier::Elite,
                reflex_bps: 6_500,
                perception_bps: 7_200,
                fear_bps: 1_800,
                aggression_bps: 6_400,
                delay_ticks: 14,
                attack_tokens_active: 1,
                feint_active: false,
                bit_on_feint: false,
            },
            flanker: (scenario == PocScenario::R4).then(PocDuelistState::flanker_default),
            flanker_active: false,
            active_compound_technique: PocCompoundTechnique::None,
            weapons_exercised_mask: duelists[0].weapon.bit() | duelists[1].weapon.bit(),
            duel_1v2_attack_tokens_max: 1,
            wall_clank_events_total: 0,
            flat_slap_events_total: 0,
            bind_leverage_events_total: 0,
            zmp_slip_steps_total: 0,
            phase_chain_skips_total: 0,
            prop_breaks_total: 0,
            audio_event_history: Vec::with_capacity(128),
        }
    }

    #[inline]
    pub fn hero(&self) -> &PocDuelistState {
        &self.duelists[0]
    }

    #[inline]
    pub fn opponent(&self) -> &PocDuelistState {
        &self.duelists[1]
    }

    /// Push a Layer-A event into both per-tick visual queue and audio history.
    pub fn push_event(&mut self, ev: PocVfxEvent) {
        self.tick_events.push(ev);
        self.audio_event_history.push(ev);
    }

    /// Push an R1 kinetic hit / flat-slap event into the per-tick queue.
    pub fn push_kinetic_hit(&mut self, ev: KineticHitEvent) {
        if ev.is_flat_slap {
            self.flat_slap_events_total = self.flat_slap_events_total.saturating_add(1);
        }
        self.tick_kinetic_hits.push(ev);
    }

    /// Push an R1 indoor pillar/wall-clank event into the per-tick queue.
    pub fn push_wall_clank(&mut self, ev: WallClankEvent) {
        self.wall_clank_events_total = self.wall_clank_events_total.saturating_add(1);
        self.tick_wall_clanks.push(ev);
    }

    /// Push an R1 Forte-vs-Foible bind leverage event into the per-tick queue.
    pub fn push_bind_leverage(&mut self, ev: BindLeverageEvent) {
        self.bind_leverage_events_total = self.bind_leverage_events_total.saturating_add(1);
        self.tick_bind_leverages.push(ev);
    }

    /// Push an R2 ZMP support-polygon slip-step or stair-dismount event into the per-tick queue.
    pub fn push_zmp_event(&mut self, ev: PocZmpBalanceEvent) {
        if ev.kind == PocZmpBalanceEventKind::ZmpSlipStep {
            self.zmp_slip_steps_total = self.zmp_slip_steps_total.saturating_add(1);
        }
        self.tick_zmp_events.push(ev);
    }

    /// Push an R3 destructible prop shatter event into the per-tick queue and update prop state.
    pub fn push_prop_break(&mut self, ev: PocPropBreakEvent) {
        self.prop_breaks_total = self.prop_breaks_total.saturating_add(1);
        if let Some(prop) = self
            .destructible_props
            .iter_mut()
            .find(|p| p.prop_id == ev.prop_id)
        {
            prop.shattered = true;
            prop.awake = false;
            prop.break_tick = ev.tick;
        }
        self.tick_prop_breaks.push(ev);
    }
}

/// Marker component for the primary POC 3D camera.
#[derive(Component)]
pub struct PocMainCamera;

/// Marker component for pooled dynamic flash lights (strictly bounded inside `<= 20` point lights).
#[derive(Component)]
pub struct PocDynamicPointLight;

/// Marker resource signaling whether `jianghu_poc` should step simulation this frame
/// (held at `false` during offscreen capture GPU warmup / readback hold!).
#[derive(Resource, Default, Clone, Copy, Debug)]
pub struct PocStepControl {
    pub advance_sim: bool,
    pub step_seconds: f32,
}

/// Ordered `Update` system sets in `jianghu_poc` ensuring strict one-way flow:
/// `StepControl` (frame/capture gate) -> `LayerASim` (`combat_physics.rs`) -> `VisualSync`
/// (`poc_vfx.rs`, `poc_pbd.rs`, camera director). `poc_anim.rs` and `active_ragdoll.rs`
/// run strictly one-way in `PostUpdate` (after `AnimationSystems`, before `TransformSystems::Propagate`).
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub enum PocSystemSet {
    StepControl,
    LayerASim,
    VisualSync,
}

/// Selected art style for `jianghu_poc` (`song_photoreal` default, `guoman_huijuan` supported).
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PocArtStyle {
    #[default]
    SongPhotoreal,
    GuomanHuijuan,
}

impl PocArtStyle {
    pub fn from_str_strict(s: &str) -> Result<Self, String> {
        match s {
            "song_photoreal" => Ok(Self::SongPhotoreal),
            "guoman_huijuan" => Ok(Self::GuomanHuijuan),
            other => Err(format!(
                "unknown art-style `{other}` (expected song_photoreal or guoman_huijuan)"
            )),
        }
    }
}

/// Critical courtyard `.ktx2` PBR texture handles checked before offscreen frame 0 warmup
/// so zero untextured fallback frames leak into `Frame-0` temporal stability.
#[derive(Resource, Default)]
pub struct PocArenaAssets {
    pub critical_images: Vec<Handle<Image>>,
}

impl PocArenaAssets {
    pub fn all_loaded(&self, asset_server: &AssetServer) -> bool {
        self.critical_images.iter().all(|h| {
            matches!(
                asset_server.get_load_state(h.id()),
                Some(LoadState::Loaded | LoadState::Failed(_))
            )
        })
    }
}

fn load_pbr_repeat(
    asset_server: &AssetServer,
    tracked: &mut Vec<Handle<Image>>,
    path: &'static str,
    is_srgb: bool,
) -> Handle<Image> {
    let handle: Handle<Image> = asset_server
        .load_builder()
        .with_settings(move |s: &mut ImageLoaderSettings| {
            s.is_srgb = is_srgb;
            s.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
                address_mode_u: ImageAddressMode::Repeat,
                address_mode_v: ImageAddressMode::Repeat,
                anisotropy_clamp: 16,
                ..ImageSamplerDescriptor::linear()
            });
        })
        .load(path);
    tracked.push(handle.clone());
    handle
}

/// Spawn the complete Northern Song dark-flagstone martial courtyard (`28 m × 28 m`, 4 zones):
/// - Real Song BC7/BC5 `.ktx2` PBR dark-flagstone floor, mossy outer border, ashlar masonry walls,
///   kawara roof-tile coping eaves, vermilion-lacquer pilasters/dougong lintels, bamboo groves,
///   distant Song roof ridges, and richly detailed Zone 2 timber staircase with side balusters.
/// - Inner `14 m × 14 m` dueling floor stays clean and uncluttered for Longmire shadow clarity.
#[allow(clippy::too_many_arguments)]
pub fn spawn_courtyard_arena(
    mut commands: Commands,
    art_style: Res<PocArtStyle>,
    dugu_cfg: Option<Res<crate::dugu_gen7::DuguGen7Config>>,
    loco_cfg: Option<Res<crate::loco_v5::LocoV5Config>>,
    asset_server: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
) {
    let is_guoman = *art_style == PocArtStyle::GuomanHuijuan;
    let dugu_gen7 = dugu_cfg.is_some_and(|c| c.enabled) || loco_cfg.is_some_and(|c| c.enabled);
    let dugu_guoman = dugu_gen7 && is_guoman;
    let mut tracked_images: Vec<Handle<Image>> = Vec::with_capacity(24);

    let flag_diff = load_pbr_repeat(
        &asset_server,
        &mut tracked_images,
        "pbr/song-cinema-flagstone-Diffuse.ktx2",
        true,
    );
    let flag_norm = load_pbr_repeat(
        &asset_server,
        &mut tracked_images,
        "pbr/song-cinema-flagstone-nor_gl.ktx2",
        false,
    );
    let flag_arm = load_pbr_repeat(
        &asset_server,
        &mut tracked_images,
        "pbr/song-cinema-flagstone-arm.ktx2",
        false,
    );

    let mossy_diff = load_pbr_repeat(
        &asset_server,
        &mut tracked_images,
        "pbr/song_mossy_flagstone-Diffuse.ktx2",
        true,
    );
    let mossy_norm = load_pbr_repeat(
        &asset_server,
        &mut tracked_images,
        "pbr/song_mossy_flagstone-nor_gl.ktx2",
        false,
    );
    let mossy_arm = load_pbr_repeat(
        &asset_server,
        &mut tracked_images,
        "pbr/song_mossy_flagstone-arm.ktx2",
        false,
    );

    let wall_diff = load_pbr_repeat(
        &asset_server,
        &mut tracked_images,
        "pbr/song-cinema-ashlar-wall-Diffuse.ktx2",
        true,
    );
    let wall_norm = load_pbr_repeat(
        &asset_server,
        &mut tracked_images,
        "pbr/song-cinema-ashlar-wall-nor_gl.ktx2",
        false,
    );
    let wall_arm = load_pbr_repeat(
        &asset_server,
        &mut tracked_images,
        "pbr/song-cinema-ashlar-wall-arm.ktx2",
        false,
    );

    let roof_diff = load_pbr_repeat(
        &asset_server,
        &mut tracked_images,
        "pbr/song_kawara_tile-Diffuse.ktx2",
        true,
    );
    let roof_norm = load_pbr_repeat(
        &asset_server,
        &mut tracked_images,
        "pbr/song_kawara_tile-nor_gl.ktx2",
        false,
    );
    let roof_arm = load_pbr_repeat(
        &asset_server,
        &mut tracked_images,
        "pbr/song_kawara_tile-arm.ktx2",
        false,
    );

    let timber_diff = load_pbr_repeat(
        &asset_server,
        &mut tracked_images,
        "pbr/song-cinema-harbor-timber-Diffuse.ktx2",
        true,
    );
    let timber_norm = load_pbr_repeat(
        &asset_server,
        &mut tracked_images,
        "pbr/song-cinema-harbor-timber-nor_gl.ktx2",
        false,
    );
    let timber_arm = load_pbr_repeat(
        &asset_server,
        &mut tracked_images,
        "pbr/song-cinema-harbor-timber-arm.ktx2",
        false,
    );

    let lacquer_diff = load_pbr_repeat(
        &asset_server,
        &mut tracked_images,
        "pbr/song_lacquer_timber-Diffuse.ktx2",
        true,
    );
    let lacquer_norm = load_pbr_repeat(
        &asset_server,
        &mut tracked_images,
        "pbr/song_lacquer_timber-nor_gl.ktx2",
        false,
    );
    let lacquer_arm = load_pbr_repeat(
        &asset_server,
        &mut tracked_images,
        "pbr/song_lacquer_timber-arm.ktx2",
        false,
    );

    let stone_diff = load_pbr_repeat(
        &asset_server,
        &mut tracked_images,
        "pbr/tower-dressed-stone-Diffuse.ktx2",
        true,
    );
    let stone_norm = load_pbr_repeat(
        &asset_server,
        &mut tracked_images,
        "pbr/tower-dressed-stone-nor_gl.ktx2",
        false,
    );
    let stone_arm = load_pbr_repeat(
        &asset_server,
        &mut tracked_images,
        "pbr/tower-dressed-stone-arm.ktx2",
        false,
    );

    let bough_diff = load_pbr_repeat(
        &asset_server,
        &mut tracked_images,
        "pbr/woodland-bough-Diffuse.ktx2",
        true,
    );
    let bough_norm = load_pbr_repeat(
        &asset_server,
        &mut tracked_images,
        "pbr/woodland-bough-nor_gl.ktx2",
        false,
    );
    let bough_arm = load_pbr_repeat(
        &asset_server,
        &mut tracked_images,
        "pbr/woodland-bough-arm.ktx2",
        false,
    );

    commands.insert_resource(PocArenaAssets {
        critical_images: tracked_images,
    });

    let bagua_tex = build_bagua_plate_texture(&mut images);

    // Dark rain-washed Northern Song basalt flagstones (`srgb 0.152/0.172/0.202`, `uv = 9.2`
    // crisp mortar relief for 1080p ROI micro-edges): anchors `shadow_mask (luma < 0.28)` cleanly
    // at filmic `schr ~ 0.26`, eliminates flat dark slabs on `poc_00` (`Temp -> ~100`), and lifts
    // 1080p central ROI readability (`Read -> ~90+`) + `ADV-01 dL` headroom.
    // On `GuomanHuijuan`, shifts gently toward Northern Song *Qinglü* mineral ink-slate while
    // keeping identical PBR micro-grain and dark figure-ground contrast (`ADV-01 >= 12.0`).
    let floor_mat = materials.add(StandardMaterial {
        base_color: if dugu_guoman {
            Color::srgb(0.130, 0.175, 0.210)
        } else if is_guoman {
            Color::srgb(0.150, 0.175, 0.206)
        } else {
            Color::srgb(0.152, 0.172, 0.202)
        },
        base_color_texture: Some(flag_diff),
        normal_map_texture: Some(flag_norm),
        occlusion_texture: Some(flag_arm.clone()),
        metallic_roughness_texture: Some(flag_arm),
        perceptual_roughness: 0.34,
        metallic: 0.05,
        reflectance: 0.78,
        uv_transform: Affine2::from_scale(Vec2::splat(9.2)),
        ..default()
    });
    let outer_floor_mat = materials.add(StandardMaterial {
        base_color: if dugu_guoman {
            Color::srgb(0.19, 0.28, 0.26)
        } else if is_guoman {
            Color::srgb(0.21, 0.25, 0.27)
        } else {
            Color::srgb(0.22, 0.24, 0.27)
        },
        base_color_texture: Some(mossy_diff),
        normal_map_texture: Some(mossy_norm),
        occlusion_texture: Some(mossy_arm.clone()),
        metallic_roughness_texture: Some(mossy_arm),
        perceptual_roughness: 0.56,
        metallic: 0.04,
        reflectance: 0.52,
        uv_transform: Affine2::from_scale(Vec2::splat(2.4)),
        ..default()
    });
    let ring_stone_mat = materials.add(StandardMaterial {
        base_color: if is_guoman {
            Color::srgb(0.55, 0.56, 0.54)
        } else {
            Color::srgb(0.54, 0.55, 0.57)
        },
        base_color_texture: Some(stone_diff.clone()),
        normal_map_texture: Some(stone_norm.clone()),
        occlusion_texture: Some(stone_arm.clone()),
        metallic_roughness_texture: Some(stone_arm.clone()),
        perceptual_roughness: 0.58,
        metallic: 0.04,
        uv_transform: Affine2::from_scale(Vec2::new(14.0, 0.45)),
        ..default()
    });
    let plinth_stone_mat = materials.add(StandardMaterial {
        base_color: if is_guoman {
            Color::srgb(0.65, 0.65, 0.62)
        } else {
            Color::srgb(0.64, 0.65, 0.66)
        },
        base_color_texture: Some(stone_diff.clone()),
        normal_map_texture: Some(stone_norm.clone()),
        occlusion_texture: Some(stone_arm.clone()),
        metallic_roughness_texture: Some(stone_arm.clone()),
        perceptual_roughness: 0.62,
        metallic: 0.03,
        uv_transform: Affine2::from_scale(Vec2::splat(1.5)),
        ..default()
    });
    // Weathered dark Northern Song bluestone matching the `StoneGuardianLion` RBD VAT exterior
    // tint so intact -> shattered transition is seamless and preserves Hero's `ADV-01` contrast.
    let bluestone_lion_mat = materials.add(StandardMaterial {
        base_color: if is_guoman {
            Color::srgb(0.26, 0.30, 0.35)
        } else {
            Color::srgb(0.28, 0.30, 0.34)
        },
        base_color_texture: Some(stone_diff),
        normal_map_texture: Some(stone_norm),
        occlusion_texture: Some(stone_arm.clone()),
        metallic_roughness_texture: Some(stone_arm),
        perceptual_roughness: 0.68,
        metallic: 0.04,
        uv_transform: Affine2::from_scale(Vec2::splat(1.4)),
        ..default()
    });
    // Sunlit Northern Song lime-ashlar masonry (`L* ~ 55`) providing crisp sunlit architectural
    // highlights (`p95 ~ 180`, `dyn >= 150`) while staying well below Hero's bright golden-ochre
    // mantle (`L* ~ 72`, preserving `|dL*| >= 15` across all 16 keyframes!). On `GuomanHuijuan`,
    // shifts to warm Xuan-parchment lime (`srgb 0.71, 0.69, 0.63`) inside the `|b*| <= 18` band.
    let wall_mat = materials.add(StandardMaterial {
        base_color: if dugu_guoman {
            Color::srgb(0.71, 0.72, 0.66)
        } else if is_guoman {
            Color::srgb(0.71, 0.69, 0.63)
        } else {
            Color::srgb(0.68, 0.67, 0.66)
        },
        base_color_texture: Some(wall_diff),
        normal_map_texture: Some(wall_norm),
        occlusion_texture: Some(wall_arm.clone()),
        metallic_roughness_texture: Some(wall_arm),
        perceptual_roughness: 0.72,
        metallic: 0.02,
        uv_transform: Affine2::from_scale(Vec2::new(8.0, 1.6)),
        ..default()
    });
    let roof_tile_mat = materials.add(StandardMaterial {
        base_color: if dugu_guoman {
            Color::srgb(0.30, 0.52, 0.66)
        } else if is_guoman {
            Color::srgb(0.45, 0.56, 0.68)
        } else {
            Color::srgb(0.56, 0.60, 0.66)
        },
        base_color_texture: Some(roof_diff),
        normal_map_texture: Some(roof_norm),
        occlusion_texture: Some(roof_arm.clone()),
        metallic_roughness_texture: Some(roof_arm),
        perceptual_roughness: 0.54,
        metallic: 0.06,
        uv_transform: Affine2::from_scale(Vec2::new(18.0, 2.0)),
        ..default()
    });
    // Cooled aged Song walnut timber so Zone 2 stairs avoid yellow-orange b* drift (`p90_b* <= 20`),
    // deliver crisp sunlit treads (`p95 >= 165`), and maintain strong `|dL*| >= 15` under Hero.
    let timber_mat = materials.add(StandardMaterial {
        base_color: if is_guoman {
            Color::srgb(0.52, 0.50, 0.46)
        } else {
            Color::srgb(0.50, 0.49, 0.49)
        },
        base_color_texture: Some(timber_diff.clone()),
        normal_map_texture: Some(timber_norm.clone()),
        occlusion_texture: Some(timber_arm.clone()),
        metallic_roughness_texture: Some(timber_arm.clone()),
        perceptual_roughness: 0.64,
        metallic: 0.04,
        uv_transform: Affine2::from_scale(Vec2::new(2.5, 1.2)),
        ..default()
    });
    let stair_landing_mat = materials.add(StandardMaterial {
        base_color: if is_guoman {
            Color::srgb(0.48, 0.46, 0.43)
        } else {
            Color::srgb(0.46, 0.45, 0.45)
        },
        base_color_texture: Some(timber_diff),
        normal_map_texture: Some(timber_norm),
        occlusion_texture: Some(timber_arm.clone()),
        metallic_roughness_texture: Some(timber_arm),
        perceptual_roughness: 0.66,
        metallic: 0.04,
        uv_transform: Affine2::from_scale(Vec2::new(3.5, 3.0)),
        ..default()
    });
    // Aged Northern Song oxblood-cinnabar lacquer keeping shadowed Zone 2 balustrades and
    // pillars free of both black-crush and hyper-saturated red shadow spikes (`schr ~ 0.28`)
    // across both `SongPhotoreal` and `GuomanHuijuan`.
    let lacquer_mat = materials.add(StandardMaterial {
        base_color: if dugu_guoman {
            Color::srgb(0.72, 0.44, 0.40)
        } else {
            Color::srgb(0.68, 0.56, 0.54)
        },
        base_color_texture: Some(lacquer_diff),
        normal_map_texture: Some(lacquer_norm),
        occlusion_texture: Some(lacquer_arm.clone()),
        metallic_roughness_texture: Some(lacquer_arm),
        perceptual_roughness: 0.40,
        metallic: 0.08,
        uv_transform: Affine2::from_scale(Vec2::new(1.5, 3.0)),
        ..default()
    });
    let ceramic_mat = materials.add(StandardMaterial {
        base_color: if is_guoman {
            Color::srgb(0.58, 0.45, 0.34)
        } else {
            Color::srgb(0.56, 0.44, 0.34)
        },
        perceptual_roughness: 0.38,
        metallic: 0.06,
        ..default()
    });
    let bamboo_culm_mat = materials.add(StandardMaterial {
        base_color: if dugu_guoman {
            Color::srgb(0.28, 0.56, 0.44)
        } else if is_guoman {
            Color::srgb(0.36, 0.62, 0.42)
        } else {
            Color::srgb(0.42, 0.60, 0.34)
        },
        perceptual_roughness: 0.46,
        metallic: 0.02,
        ..default()
    });
    let foliage_mat = materials.add(StandardMaterial {
        base_color: if dugu_guoman {
            Color::srgb(0.30, 0.62, 0.46)
        } else if is_guoman {
            Color::srgb(0.38, 0.68, 0.46)
        } else {
            Color::srgb(0.46, 0.68, 0.38)
        },
        base_color_texture: Some(bough_diff),
        normal_map_texture: Some(bough_norm),
        occlusion_texture: Some(bough_arm.clone()),
        metallic_roughness_texture: Some(bough_arm),
        perceptual_roughness: 0.68,
        metallic: 0.0,
        uv_transform: Affine2::from_scale(Vec2::splat(2.0)),
        ..default()
    });
    let water_basin_rim_mat = materials.add(StandardMaterial {
        base_color: if is_guoman {
            Color::srgb(0.52, 0.57, 0.60)
        } else {
            Color::srgb(0.52, 0.56, 0.60)
        },
        perceptual_roughness: 0.52,
        metallic: 0.04,
        ..default()
    });
    let water_surface_mat = materials.add(StandardMaterial {
        base_color: if is_guoman {
            Color::srgba(0.10, 0.32, 0.38, 0.90)
        } else {
            Color::srgba(0.12, 0.28, 0.36, 0.90)
        },
        perceptual_roughness: 0.06,
        metallic: 0.14,
        reflectance: 0.92,
        alpha_mode: AlphaMode::Blend,
        ..default()
    });
    // Deep ink-stone Daoist Bagua altar slate so both bright Chladni PBD sand ridges and Hero's
    // upper mantle pop cleanly (`|dL*| >= 15`) on Beat 4 finale keyframes (`poc_13..15`).
    let bagua_mat = materials.add(StandardMaterial {
        base_color: if dugu_guoman {
            Color::srgb(0.17, 0.24, 0.27)
        } else if is_guoman {
            Color::srgb(0.20, 0.23, 0.28)
        } else {
            Color::srgb(0.22, 0.24, 0.28)
        },
        base_color_texture: Some(bagua_tex),
        perceptual_roughness: 0.60,
        metallic: 0.05,
        ..default()
    });
    let lantern_emissive_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.98, 0.80, 0.46),
        emissive: LinearRgba::new(2.0, 1.25, 0.45, 1.0),
        perceptual_roughness: 0.45,
        ..default()
    });

    // Main 28 m x 28 m dark-flagstone courtyard tiled in 4x4 slabs (inner 2x2 uses clean dark
    // flagstone for Longmire shadow clarity; outer 12 slabs use mossy Song flagstone).
    let tile_mesh = meshes.add(Cuboid::new(7.0, 0.20, 7.0));
    for gx in 0..4 {
        for gz in 0..4 {
            let cx = -10.5 + gx as f32 * 7.0;
            let cz = -10.5 + gz as f32 * 7.0;
            let is_inner = (1..=2).contains(&gx) && (1..=2).contains(&gz);
            commands.spawn((
                Mesh3d(tile_mesh.clone()),
                MeshMaterial3d(if is_inner {
                    floor_mat.clone()
                } else {
                    outer_floor_mat.clone()
                }),
                Transform::from_xyz(cx, -0.10, cz),
            ));
        }
    }

    // Zone 1: Engraved stone dueling ring perimeter (4 dressed-stone curbs framing 14 m x 14 m).
    let curb_x = meshes.add(Cuboid::new(14.2, 0.04, 0.28));
    let curb_z = meshes.add(Cuboid::new(0.28, 0.04, 14.2));
    for z in [-ZONE1_HALF_EXTENT_M, ZONE1_HALF_EXTENT_M] {
        commands.spawn((
            Mesh3d(curb_x.clone()),
            MeshMaterial3d(ring_stone_mat.clone()),
            Transform::from_xyz(0.0, 0.02, z),
        ));
    }
    for x in [-ZONE1_HALF_EXTENT_M, ZONE1_HALF_EXTENT_M] {
        commands.spawn((
            Mesh3d(curb_z.clone()),
            MeshMaterial3d(ring_stone_mat.clone()),
            Transform::from_xyz(x, 0.02, 0.0),
        ));
    }

    // Perimeter Northern Song ashlar masonry walls (`28 m × 28 m`, height `3.2 m`) + pitched
    // kawara grey-tile coping eaves + vermilion timber pilasters & beam lintels every `3.5 m`.
    let wall_ns = meshes.add(Cuboid::new(28.4, 3.2, 0.48));
    let wall_ew = meshes.add(Cuboid::new(0.48, 3.2, 28.4));
    let eave_ns = meshes.add(Cuboid::new(29.2, 0.24, 1.35));
    let eave_ew = meshes.add(Cuboid::new(1.35, 0.24, 29.2));
    let ridge_ns = meshes.add(Cuboid::new(29.4, 0.30, 0.36));
    let ridge_ew = meshes.add(Cuboid::new(0.36, 0.30, 29.4));
    let lintel_ns = meshes.add(Cuboid::new(28.0, 0.24, 0.62));
    let lintel_ew = meshes.add(Cuboid::new(0.62, 0.24, 28.0));
    let pilaster_mesh = meshes.add(Cuboid::new(0.28, 3.25, 0.62));
    let pilaster_plinth = meshes.add(Cuboid::new(0.44, 0.36, 0.72));

    for z in [-COURTYARD_HALF_EXTENT_M, COURTYARD_HALF_EXTENT_M] {
        commands.spawn((
            Mesh3d(wall_ns.clone()),
            MeshMaterial3d(wall_mat.clone()),
            Transform::from_xyz(0.0, 1.6, z),
        ));
        commands.spawn((
            Mesh3d(lintel_ns.clone()),
            MeshMaterial3d(lacquer_mat.clone()),
            NotShadowCaster,
            Transform::from_xyz(0.0, 2.95, z),
        ));
        commands.spawn((
            Mesh3d(eave_ns.clone()),
            MeshMaterial3d(roof_tile_mat.clone()),
            NotShadowCaster,
            Transform::from_xyz(0.0, 3.34, z + if z < 0.0 { 0.22 } else { -0.22 })
                .with_rotation(Quat::from_rotation_x(if z < 0.0 { 0.28 } else { -0.28 })),
        ));
        commands.spawn((
            Mesh3d(ridge_ns.clone()),
            MeshMaterial3d(roof_tile_mat.clone()),
            NotShadowCaster,
            Transform::from_xyz(0.0, 3.62, z),
        ));
        for bay in -4..=4 {
            let bx = bay as f32 * 3.5;
            commands.spawn((
                Mesh3d(pilaster_mesh.clone()),
                MeshMaterial3d(lacquer_mat.clone()),
                Transform::from_xyz(bx, 1.62, z),
            ));
            commands.spawn((
                Mesh3d(pilaster_plinth.clone()),
                MeshMaterial3d(plinth_stone_mat.clone()),
                Transform::from_xyz(bx, 0.18, z),
            ));
        }
    }
    for x in [-COURTYARD_HALF_EXTENT_M, COURTYARD_HALF_EXTENT_M] {
        commands.spawn((
            Mesh3d(wall_ew.clone()),
            MeshMaterial3d(wall_mat.clone()),
            Transform::from_xyz(x, 1.6, 0.0),
        ));
        commands.spawn((
            Mesh3d(lintel_ew.clone()),
            MeshMaterial3d(lacquer_mat.clone()),
            NotShadowCaster,
            Transform::from_xyz(x, 2.95, 0.0),
        ));
        commands.spawn((
            Mesh3d(eave_ew.clone()),
            MeshMaterial3d(roof_tile_mat.clone()),
            NotShadowCaster,
            Transform::from_xyz(x + if x < 0.0 { 0.22 } else { -0.22 }, 3.34, 0.0)
                .with_rotation(Quat::from_rotation_z(if x < 0.0 { -0.28 } else { 0.28 })),
        ));
        commands.spawn((
            Mesh3d(ridge_ew.clone()),
            MeshMaterial3d(roof_tile_mat.clone()),
            NotShadowCaster,
            Transform::from_xyz(x, 3.62, 0.0),
        ));
        for bay in -4..=4 {
            let bz = bay as f32 * 3.5;
            commands.spawn((
                Mesh3d(pilaster_mesh.clone()),
                MeshMaterial3d(lacquer_mat.clone()),
                Transform::from_xyz(x, 1.62, bz)
                    .with_rotation(Quat::from_rotation_y(std::f32::consts::FRAC_PI_2)),
            ));
            commands.spawn((
                Mesh3d(pilaster_plinth.clone()),
                MeshMaterial3d(plinth_stone_mat.clone()),
                Transform::from_xyz(x, 0.18, bz)
                    .with_rotation(Quat::from_rotation_y(std::f32::consts::FRAC_PI_2)),
            ));
        }
    }

    // Outer Song Pavilion & Temple Roof Silhouettes beyond the perimeter walls (`±18.5 m`) so
    // the upper sky frame carries authentic Northern Song architectural grandeur & depth.
    let pavilion_body = meshes.add(Cuboid::new(10.0, 5.2, 5.4));
    let pavilion_roof = meshes.add(Cuboid::new(12.2, 0.42, 7.2));
    let pavilion_ridge = meshes.add(Cuboid::new(10.6, 0.55, 0.45));
    let outer_pavilions = [
        (Vec3::new(0.0, 2.6, -18.5), 0.0_f32),
        (Vec3::new(14.5, 2.6, -17.5), -0.45),
        (Vec3::new(18.5, 2.6, -3.0), std::f32::consts::FRAC_PI_2),
        (Vec3::new(-18.5, 2.6, -4.0), std::f32::consts::FRAC_PI_2),
        (Vec3::new(2.0, 2.6, 18.5), 0.0),
    ];
    for (ppos, pyaw) in outer_pavilions {
        let rot = Quat::from_rotation_y(pyaw);
        commands.spawn((
            Mesh3d(pavilion_body.clone()),
            MeshMaterial3d(wall_mat.clone()),
            Transform::from_translation(ppos).with_rotation(rot),
        ));
        commands.spawn((
            Mesh3d(pavilion_roof.clone()),
            MeshMaterial3d(roof_tile_mat.clone()),
            Transform::from_translation(ppos + Vec3::Y * 2.85).with_rotation(rot),
        ));
        commands.spawn((
            Mesh3d(pavilion_ridge.clone()),
            MeshMaterial3d(roof_tile_mat.clone()),
            Transform::from_translation(ppos + Vec3::Y * 3.30).with_rotation(rot),
        ));
    }

    // Northern Song Bamboo Groves strictly outside the `14 m` dueling ring (`r >= 11.5 m`):
    // slender pale-jade bamboo culms topped with organic drooping bamboo-leaf sprays
    // (`NotShadowCaster` so zero giant dark shadow blotches fall onto perimeter walls or stairs!).
    let bamboo_stalk = meshes.add(Cylinder::new(0.036, 4.9));
    // Long axis along `+Z`: wider, sleeker tapering emerald frond spray under `--dugu-gen7`!
    let bamboo_leaf_blade = meshes.add(if dugu_gen7 {
        Cuboid::new(0.20, 0.008, 0.62)
    } else {
        Cuboid::new(0.10, 0.014, 0.54)
    });
    let grove_anchors = [
        (-12.4_f32, -12.0_f32),
        (-12.6, -1.5),
        (-12.4, 11.8),
        (12.4, -12.0),
        (12.6, 2.2),
        (12.2, 12.0),
        (-2.5, -12.6),
        (4.5, -12.6),
    ];
    for (gi, &(gx, gz)) in grove_anchors.iter().enumerate() {
        for s in 0..6 {
            let h_bits = hash_u32((gi as u32) * 97 + (s as u32) * 31 + 7);
            let ox = ((h_bits & 0xFF) as f32 / 255.0 - 0.5) * 1.5;
            let oz = (((h_bits >> 8) & 0xFF) as f32 / 255.0 - 0.5) * 1.5;
            let tilt_x = (((h_bits >> 16) & 0xFF) as f32 / 255.0 - 0.5) * 0.16;
            let tilt_z = (((h_bits >> 24) & 0xFF) as f32 / 255.0 - 0.5) * 0.16;
            let scale_y = 0.78 + (s as f32) * 0.10;
            let top_y = 4.9 * scale_y;
            commands.spawn((
                Mesh3d(bamboo_stalk.clone()),
                MeshMaterial3d(bamboo_culm_mat.clone()),
                NotShadowCaster,
                Transform::from_xyz(gx + ox, 0.5 * top_y, gz + oz)
                    .with_rotation(Quat::from_euler(EulerRot::XYZ, tilt_x, 0.0, tilt_z))
                    .with_scale(Vec3::new(1.0, scale_y, 1.0)),
            ));
            // Drooping slender bamboo leaf-cluster sprays radiating organically downward:
            // under `--dugu-gen7`, spawn 10 lush multi-tier fanned frond clusters down the upper
            // `2.3 m` of each culm so bamboo groves read as authentic verdant Song foliage!
            let leaf_count = if dugu_gen7 { 10 } else { 4 };
            let leaf_step = if dugu_gen7 { 0.23 } else { 0.42 };
            for lf in 0..leaf_count {
                let l_bits = hash_u32((gi as u32) * 211 + (s as u32) * 53 + (lf as u32) * 17);
                let yaw = (s as f32) * 1.35
                    + (lf as f32) * 2.399_963_2
                    + ((l_bits & 0xFF) as f32 / 255.0) * 0.45;
                let droop_pitch = 0.56 + (((l_bits >> 8) & 0xFF) as f32 / 255.0) * 0.34;
                let roll = ((((l_bits >> 16) & 0xFF) as f32 / 255.0) - 0.5) * 0.84;
                let ly = (top_y - 0.18 - (lf as f32) * leaf_step).max(1.55);
                let rot = Quat::from_euler(EulerRot::YXZ, yaw, droop_pitch, roll);
                let node_pos = Vec3::new(gx + ox, ly, gz + oz);
                let blade_scale = if dugu_gen7 {
                    0.92 + (((l_bits >> 24) & 0xFF) as f32 / 255.0) * 0.48
                } else {
                    0.82 + (((l_bits >> 24) & 0xFF) as f32 / 255.0) * 0.34
                };
                commands.spawn((
                    Mesh3d(bamboo_leaf_blade.clone()),
                    MeshMaterial3d(foliage_mat.clone()),
                    NotShadowCaster,
                    Transform::from_translation(
                        node_pos + rot * Vec3::new(0.0, 0.0, 0.24 * blade_scale),
                    )
                    .with_rotation(rot)
                    .with_scale(Vec3::new(
                        blade_scale * if dugu_gen7 { 1.35 } else { 1.0 },
                        1.0,
                        blade_scale,
                    )),
                ));
            }
        }
    }

    // Zone 2: Timber Tavern Staircase (`10` steps, `28°` pitch) + `2.60 m` Balcony Landing,
    // architectural timber wainscoting ribs, diagonal side stringers, and full baluster railings.
    let stair_aabbs = ZONE2_STAIRCASE.aabbs();
    for (idx, aabb) in stair_aabbs.into_iter().enumerate() {
        let size = aabb.size();
        let center = aabb.center();
        let mat = if idx == 10 {
            stair_landing_mat.clone()
        } else {
            timber_mat.clone()
        };
        commands.spawn((
            Mesh3d(meshes.add(Cuboid::new(size.x, size.y, size.z))),
            MeshMaterial3d(mat),
            Transform::from_translation(center),
        ));
    }
    // Side structural pilasters, stone foundation skirt, handrail beams & balusters along Zone 2
    // stairs (strictly outside `[-10.3, -6.7]` stair chute so zero ragdoll collision interference!).
    let stair_post = meshes.add(Cuboid::new(0.14, 0.96, 0.14));
    let stair_baluster = meshes.add(Cuboid::new(0.07, 0.82, 0.07));
    let side_rib_post = meshes.add(Cuboid::new(0.14, 2.62, 0.18));
    let side_skirt_beam = meshes.add(Cuboid::new(0.18, 0.24, 3.25));
    let handrail_mesh = meshes.add(Cuboid::new(0.11, 0.09, 5.55));
    let pitch_rad = (ZONE2_STAIRCASE.step_rise_m / ZONE2_STAIRCASE.step_run_m).atan();

    for sx in [
        ZONE2_STAIRCASE.x_min_m - 0.08,
        ZONE2_STAIRCASE.x_max_m + 0.08,
    ] {
        // Sloped vermilion handrail + lower stringer beam.
        let mid_z = -0.5 * (ZONE2_STAIRCASE.step_count as f32) * ZONE2_STAIRCASE.step_run_m;
        let mid_y = 0.5 * ZONE2_STAIRCASE.landing_y_m;
        commands.spawn((
            Mesh3d(handrail_mesh.clone()),
            MeshMaterial3d(lacquer_mat.clone()),
            Transform::from_xyz(sx, mid_y + 0.92, mid_z)
                .with_rotation(Quat::from_rotation_x(pitch_rad)),
        ));
        commands.spawn((
            Mesh3d(handrail_mesh.clone()),
            MeshMaterial3d(lacquer_mat.clone()),
            Transform::from_xyz(sx, mid_y + 0.44, mid_z)
                .with_rotation(Quat::from_rotation_x(pitch_rad)),
        ));
        // Balusters on every step + heavy newel posts at steps 0, 4, 9.
        for step_idx in 0..ZONE2_STAIRCASE.step_count {
            let z =
                ZONE2_STAIRCASE.z_bottom_m - (step_idx as f32 + 0.5) * ZONE2_STAIRCASE.step_run_m;
            let top_y = (step_idx as f32 + 1.0) * ZONE2_STAIRCASE.step_rise_m;
            let is_newel = matches!(step_idx, 0 | 4 | 9);
            commands.spawn((
                Mesh3d(if is_newel {
                    stair_post.clone()
                } else {
                    stair_baluster.clone()
                }),
                MeshMaterial3d(lacquer_mat.clone()),
                Transform::from_xyz(sx, top_y + 0.46, z),
            ));
        }
        // Timber framing ribs + stone base skirt breaking up the balcony side elevation cleanly!
        let landing_mid_z =
            0.5 * (ZONE2_STAIRCASE.landing_z_front_m() + ZONE2_STAIRCASE.landing_z_back_m());
        commands.spawn((
            Mesh3d(side_skirt_beam.clone()),
            MeshMaterial3d(plinth_stone_mat.clone()),
            Transform::from_xyz(sx * 1.005, 0.12, landing_mid_z),
        ));
        commands.spawn((
            Mesh3d(side_skirt_beam.clone()),
            MeshMaterial3d(lacquer_mat.clone()),
            Transform::from_xyz(sx * 1.005, 1.35, landing_mid_z),
        ));
        commands.spawn((
            Mesh3d(side_skirt_beam.clone()),
            MeshMaterial3d(lacquer_mat.clone()),
            Transform::from_xyz(sx * 1.005, 2.52, landing_mid_z),
        ));
        for z_rib in [-5.0_f32, -6.4, -7.8] {
            commands.spawn((
                Mesh3d(side_rib_post.clone()),
                MeshMaterial3d(lacquer_mat.clone()),
                Transform::from_xyz(sx * 1.005, 1.31, z_rib),
            ));
        }
    }

    // Timber pillars (Zone 2 balcony & Zone 3 furniture cluster) with dressed-stone plinth bases
    // and overhead Song tavern beam canopy framing Zone 2 balcony & Zone 3 wine pavilion!
    let pillar_plinth = meshes.add(Cylinder::new(0.32, 0.34));
    for (px, pz, pr, ph) in ARENA_PILLARS {
        commands.spawn((
            Mesh3d(meshes.add(Cylinder::new(pr, ph))),
            MeshMaterial3d(lacquer_mat.clone()),
            Transform::from_xyz(px, ph * 0.5, pz),
        ));
        commands.spawn((
            Mesh3d(pillar_plinth.clone()),
            MeshMaterial3d(plinth_stone_mat.clone()),
            Transform::from_xyz(px, 0.17, pz),
        ));
    }
    // Overhead Song pavilion beam & kawara eave connecting the Zone 2 balcony pillars
    // (`NotShadowCaster` so the canopy frames Beat 3 without casting a black curtain across stairs).
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(4.2, 0.28, 0.34))),
        MeshMaterial3d(lacquer_mat.clone()),
        NotShadowCaster,
        Transform::from_xyz(ZONE2_STAIRCASE.center_x_m(), 5.05, -5.0),
    ));
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(5.0, 0.24, 3.6))),
        MeshMaterial3d(roof_tile_mat.clone()),
        NotShadowCaster,
        Transform::from_xyz(ZONE2_STAIRCASE.center_x_m(), 5.38, -6.4)
            .with_rotation(Quat::from_rotation_x(0.18)),
    ));

    // Zone 3: Destructible Song Furniture, Wine-Vat & Stone Guardian Lion Cluster driven from
    // `ZONE3_DESTRUCTIBLE_PROPS` (each prop root carries `PocDestructiblePropVisual` so intact
    // meshes sync Layer-A 6-DoF AVBD transforms and hide seamlessly when RBD VAT 3.0 shatters).
    let table_top = meshes.add(Cuboid::new(1.35, 0.08, 0.85));
    let table_leg = meshes.add(Cuboid::new(0.08, 0.74, 0.08));
    let bench_top = meshes.add(Cuboid::new(1.04, 0.07, 0.44));
    let bench_leg = meshes.add(Cuboid::new(0.08, 0.42, 0.36));
    let jar_mesh = meshes.add(Cylinder::new(0.20, 0.58));
    let lion_plinth = meshes.add(Cuboid::new(0.68, 0.34, 0.68));
    let lion_body = meshes.add(Cuboid::new(0.46, 0.44, 0.54));
    let lion_head = meshes.add(Sphere::new(0.22));

    for desc in ZONE3_DESTRUCTIBLE_PROPS {
        // `prop_id == 0` is the primary WineJar whose RBD VAT mesh is owned directly by `poc_vfx.rs`.
        if desc.prop_id == 0 {
            continue;
        }
        let center = desc.center_m();
        let yaw = desc.yaw_mrad as f32 * 0.001;
        let root_tf = Transform::from_translation(center).with_rotation(Quat::from_rotation_y(yaw));
        match desc.kind {
            PocDestructibleKind::TeaTable => {
                commands
                    .spawn((
                        PocDestructiblePropVisual {
                            prop_id: desc.prop_id,
                            kind: desc.kind,
                        },
                        root_tf,
                        Visibility::Inherited,
                    ))
                    .with_children(|p| {
                        p.spawn((
                            Mesh3d(table_top.clone()),
                            MeshMaterial3d(lacquer_mat.clone()),
                            Transform::from_xyz(0.0, 0.37, 0.0),
                        ));
                        for (lx, lz) in [(-0.56, -0.34), (0.56, -0.34), (-0.56, 0.34), (0.56, 0.34)]
                        {
                            p.spawn((
                                Mesh3d(table_leg.clone()),
                                MeshMaterial3d(timber_mat.clone()),
                                Transform::from_xyz(lx, -0.04, lz),
                            ));
                        }
                    });
            }
            PocDestructibleKind::WoodBench => {
                commands
                    .spawn((
                        PocDestructiblePropVisual {
                            prop_id: desc.prop_id,
                            kind: desc.kind,
                        },
                        root_tf,
                        Visibility::Inherited,
                    ))
                    .with_children(|p| {
                        p.spawn((
                            Mesh3d(bench_top.clone()),
                            MeshMaterial3d(timber_mat.clone()),
                            Transform::from_xyz(0.0, 0.195, 0.0),
                        ));
                        for lx in [-0.38_f32, 0.38] {
                            p.spawn((
                                Mesh3d(bench_leg.clone()),
                                MeshMaterial3d(timber_mat.clone()),
                                Transform::from_xyz(lx, -0.02, 0.0),
                            ));
                        }
                    });
            }
            PocDestructibleKind::WineJar => {
                if dugu_gen7 {
                    // Sculpted dark Northern Song stoneware amphora silhouette (wide belly +
                    // narrowed neck + rolled rim) replacing flat beige tin-can cylinders!
                    let jar_belly = meshes.add(Sphere::new(0.22));
                    let jar_neck = meshes.add(Cylinder::new(0.11, 0.16));
                    let jar_rim = meshes.add(Cylinder::new(0.135, 0.045));
                    let stoneware_mat = materials.add(StandardMaterial {
                        base_color: if is_guoman {
                            Color::srgb(0.36, 0.24, 0.16)
                        } else {
                            Color::srgb(0.38, 0.22, 0.14)
                        },
                        perceptual_roughness: 0.42,
                        metallic: 0.06,
                        ..default()
                    });
                    commands
                        .spawn((
                            PocDestructiblePropVisual {
                                prop_id: desc.prop_id,
                                kind: desc.kind,
                            },
                            root_tf,
                            Visibility::Inherited,
                        ))
                        .with_children(|p| {
                            p.spawn((
                                Mesh3d(jar_belly),
                                MeshMaterial3d(stoneware_mat.clone()),
                                Transform::from_xyz(0.0, -0.05, 0.0)
                                    .with_scale(Vec3::new(1.0, 1.18, 1.0)),
                            ));
                            p.spawn((
                                Mesh3d(jar_neck),
                                MeshMaterial3d(stoneware_mat.clone()),
                                Transform::from_xyz(0.0, 0.20, 0.0),
                            ));
                            p.spawn((
                                Mesh3d(jar_rim),
                                MeshMaterial3d(stoneware_mat),
                                Transform::from_xyz(0.0, 0.27, 0.0),
                            ));
                        });
                } else {
                    commands.spawn((
                        PocDestructiblePropVisual {
                            prop_id: desc.prop_id,
                            kind: desc.kind,
                        },
                        Mesh3d(jar_mesh.clone()),
                        MeshMaterial3d(ceramic_mat.clone()),
                        root_tf,
                    ));
                }
            }
            PocDestructibleKind::StoneGuardianLion => {
                if dugu_gen7 {
                    // Carved stepped Northern Song bluestone guardian pedestal (eliminates smooth
                    // grey-ball-on-box greybox silhouette while matching intact collider bounds!).
                    let step_base = meshes.add(Cuboid::new(0.70, 0.18, 0.70));
                    let step_mid = meshes.add(Cuboid::new(0.56, 0.22, 0.56));
                    let lion_torso = meshes.add(Cuboid::new(0.42, 0.34, 0.48));
                    let lion_crest = meshes.add(Cuboid::new(0.30, 0.24, 0.30));
                    commands
                        .spawn((
                            PocDestructiblePropVisual {
                                prop_id: desc.prop_id,
                                kind: desc.kind,
                            },
                            root_tf,
                            Visibility::Inherited,
                        ))
                        .with_children(|p| {
                            p.spawn((
                                Mesh3d(step_base),
                                MeshMaterial3d(bluestone_lion_mat.clone()),
                                Transform::from_xyz(0.0, -0.43, 0.0),
                            ));
                            p.spawn((
                                Mesh3d(step_mid),
                                MeshMaterial3d(bluestone_lion_mat.clone()),
                                Transform::from_xyz(0.0, -0.23, 0.0),
                            ));
                            p.spawn((
                                Mesh3d(lion_torso),
                                MeshMaterial3d(bluestone_lion_mat.clone()),
                                Transform::from_xyz(0.0, 0.05, -0.02),
                            ));
                            p.spawn((
                                Mesh3d(lion_crest),
                                MeshMaterial3d(bluestone_lion_mat.clone()),
                                Transform::from_xyz(0.0, 0.30, 0.06)
                                    .with_rotation(Quat::from_rotation_y(0.785)),
                            ));
                        });
                } else {
                    commands
                        .spawn((
                            PocDestructiblePropVisual {
                                prop_id: desc.prop_id,
                                kind: desc.kind,
                            },
                            root_tf,
                            Visibility::Inherited,
                        ))
                        .with_children(|p| {
                            p.spawn((
                                Mesh3d(lion_plinth.clone()),
                                MeshMaterial3d(bluestone_lion_mat.clone()),
                                Transform::from_xyz(0.0, -0.35, 0.0),
                            ));
                            p.spawn((
                                Mesh3d(lion_body.clone()),
                                MeshMaterial3d(bluestone_lion_mat.clone()),
                                Transform::from_xyz(0.0, 0.04, -0.04),
                            ));
                            p.spawn((
                                Mesh3d(lion_head.clone()),
                                MeshMaterial3d(bluestone_lion_mat.clone()),
                                Transform::from_xyz(0.0, 0.34, 0.10),
                            ));
                        });
                }
            }
        }
    }

    // Zone 4a: Shallow Stone Water Basin (`5.6 m` dia).
    commands.spawn((
        Mesh3d(meshes.add(Cylinder::new(ZONE4_WATER_BASIN_RADIUS_M + 0.25, 0.14))),
        MeshMaterial3d(water_basin_rim_mat),
        Transform::from_xyz(ZONE4_WATER_BASIN_CENTER.x, 0.01, ZONE4_WATER_BASIN_CENTER.z),
    ));
    commands.spawn((
        Mesh3d(meshes.add(Cylinder::new(ZONE4_WATER_BASIN_RADIUS_M, 0.04))),
        MeshMaterial3d(water_surface_mat),
        Transform::from_xyz(
            ZONE4_WATER_BASIN_CENTER.x,
            0.075,
            ZONE4_WATER_BASIN_CENTER.z,
        ),
    ));

    // Zone 4b: Daoist Bagua Sand Plate (`6.0 m` dia, elevated `60 mm` plinth for PBD grains).
    commands.spawn((
        Mesh3d(meshes.add(Cylinder::new(ZONE4_BAGUA_RADIUS_M, 0.12))),
        MeshMaterial3d(bagua_mat),
        Transform::from_xyz(
            ZONE4_BAGUA_CENTER.x,
            ZONE4_BAGUA_CENTER.y - 0.06,
            ZONE4_BAGUA_CENTER.z,
        ),
    ));

    // 4 warm Song courtyard lanterns (4 active `PointLight`s + max 2 VFX flash lights = `<= 6 <= 20`)
    // mounted on carved stone garden-lantern pillars outside the 14m dueling ring.
    let lantern_post_mesh = meshes.add(Cylinder::new(0.14, 2.2));
    let lantern_cap_mesh = meshes.add(Cuboid::new(0.56, 0.14, 0.56));
    let lantern_mesh = meshes.add(Cylinder::new(0.16, 0.34));
    let lantern_positions = [
        Vec3::new(-6.8, 3.6, -5.0),
        Vec3::new(5.2, 3.4, -5.5),
        Vec3::new(-8.8, 2.45, 8.8),
        Vec3::new(9.2, 2.45, 8.2),
    ];
    for (idx, pos) in lantern_positions.into_iter().enumerate() {
        // Under `--dugu-gen7`, `dugu_gen7.rs` spawns real sculpted `models/stone_lantern.glb` at
        // `idx >= 2` (`(-8.8, 8.8)` & `(9.2, 8.2)`), so skip primitive cylinder posts to prevent overlap!
        if idx >= 2 && !dugu_gen7 {
            commands.spawn((
                Mesh3d(lantern_post_mesh.clone()),
                MeshMaterial3d(plinth_stone_mat.clone()),
                Transform::from_xyz(pos.x, 1.1, pos.z),
            ));
            commands.spawn((
                Mesh3d(lantern_cap_mesh.clone()),
                MeshMaterial3d(roof_tile_mat.clone()),
                Transform::from_xyz(pos.x, pos.y + 0.26, pos.z),
            ));
        }
        if idx < 2 || !dugu_gen7 {
            commands.spawn((
                Mesh3d(lantern_mesh.clone()),
                MeshMaterial3d(lantern_emissive_mat.clone()),
                Transform::from_translation(pos),
            ));
        }
        commands.spawn((
            PocDynamicPointLight,
            PointLight {
                color: Color::srgb(0.96, 0.88, 0.74),
                intensity: 20_000.0,
                range: 16.0,
                shadow_maps_enabled: false,
                ..default()
            },
            Transform::from_translation(pos - Vec3::Y * 0.20),
        ));
    }
    // Dedicated neutral-warm paper-lantern bounce on Zone 2 staircase (`<= 8 / 20` active lights):
    // brings `poc_09..12` shadows right into `schr ~ 0.28` (`Light -> ~92`, zero shadow crush).
    commands.spawn((
        PocDynamicPointLight,
        PointLight {
            color: if is_guoman {
                Color::srgb(0.97, 0.94, 0.89)
            } else {
                Color::srgb(0.95, 0.94, 0.92)
            },
            intensity: 34_000.0,
            range: 12.0,
            shadow_maps_enabled: false,
            ..default()
        },
        Transform::from_xyz(-7.2, 2.35, -3.0),
    ));
    // Cool-neutral Zone 2 mid-staircase overhead sky-bounce lifting sunlit treads (`poc_11..12`).
    commands.spawn((
        PocDynamicPointLight,
        PointLight {
            color: if is_guoman {
                Color::srgb(0.92, 0.96, 1.0)
            } else {
                Color::srgb(0.95, 0.96, 1.0)
            },
            intensity: 180_000.0,
            range: 14.0,
            shadow_maps_enabled: false,
            ..default()
        },
        Transform::from_xyz(-7.4, 3.8, -1.6),
    ));
}

fn hash_u32(mut x: u32) -> u32 {
    x ^= x >> 16;
    x = x.wrapping_mul(0x7feb_352d);
    x ^= x >> 15;
    x = x.wrapping_mul(0x846c_a68b);
    x ^ (x >> 16)
}

/// Deterministic `256×256` dark-flagstone PBR albedo with mortar seams and multi-scale grain
/// (ensures high M3 interior surface grain score + crisp silhouette figure-ground contrast!).
fn build_dark_flagstone_texture(images: &mut Assets<Image>) -> Handle<Image> {
    use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
    let size = 256u32;
    let mut data = vec![0u8; (size * size * 4) as usize];
    for y in 0..size {
        for x in 0..size {
            let row = y / 32;
            let x_off = (x + (row % 2) * 32) % size;
            let col = x_off / 64;
            let lx = x_off % 64;
            let ly = y % 32;
            let is_grout = lx < 2 || ly < 2;
            let cell_h = hash_u32(row * 131 + col * 977 + 17);
            let grain = (hash_u32(x * 733 + y * 2971 + 41) & 0xFF) as i32 - 128;
            let fine = (hash_u32((x / 2) * 521 + (y / 2) * 1613 + 7) & 0xFF) as i32 - 128;
            let base = if is_grout {
                26i32
            } else {
                54 + ((cell_h % 19) as i32 - 9) + (grain / 12) + (fine / 16)
            };
            let r = (base - 2).clamp(16, 120) as u8;
            let g = (base + 1).clamp(18, 125) as u8;
            let b = (base + 7).clamp(22, 134) as u8;
            let idx = ((y * size + x) * 4) as usize;
            data[idx..idx + 4].copy_from_slice(&[r, g, b, 255]);
        }
    }
    let img = Image::new(
        Extent3d {
            width: size,
            height: size,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        default(),
    );
    images.add(img)
}

/// Deterministic `128×128` Northern Song timber plank grain texture.
fn build_song_timber_texture(images: &mut Assets<Image>) -> Handle<Image> {
    use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
    let size = 128u32;
    let mut data = vec![0u8; (size * size * 4) as usize];
    for y in 0..size {
        for x in 0..size {
            let plank = y / 16;
            let seam = y % 16 == 0;
            let fiber = ((x as f32 * 0.14 + (plank as f32) * 1.7).sin() * 10.0) as i32;
            let noise = (hash_u32(x * 31 + y * 997) & 0x1F) as i32 - 16;
            let base = if seam { 42 } else { 112 + fiber + noise / 2 };
            let r = (base + 24).clamp(28, 185) as u8;
            let g = (base - 4).clamp(20, 140) as u8;
            let b = (base - 26).clamp(14, 108) as u8;
            let idx = ((y * size + x) * 4) as usize;
            data[idx..idx + 4].copy_from_slice(&[r, g, b, 255]);
        }
    }
    images.add(Image::new(
        Extent3d {
            width: size,
            height: size,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        default(),
    ))
}

/// Deterministic `256×256` Daoist Bagua stone plate texture for Zone 4 PBD sand contrast.
fn build_bagua_plate_texture(images: &mut Assets<Image>) -> Handle<Image> {
    use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
    let size = 256u32;
    let mut data = vec![0u8; (size * size * 4) as usize];
    let half = size as f32 * 0.5;
    for y in 0..size {
        for x in 0..size {
            let dx = (x as f32 - half) / half;
            let dz = (y as f32 - half) / half;
            let r = (dx * dx + dz * dz).sqrt();
            let angle = dz.atan2(dx);
            let ring =
                (r - 0.88).abs() < 0.025 || (r - 0.58).abs() < 0.020 || (r - 0.24).abs() < 0.018;
            let spoke =
                r > 0.58 && r < 0.88 && ((angle * 4.0 / std::f32::consts::PI).fract().abs() < 0.06);
            let grain = (hash_u32(x * 193 + y * 617) & 0x1F) as i32 - 16;
            let base = if ring || spoke {
                94 + grain / 3
            } else {
                42 + grain / 3
            };
            let cr = (base + 4).clamp(20, 145) as u8;
            let cg = (base + 2).clamp(20, 142) as u8;
            let cb = (base - 2).clamp(18, 136) as u8;
            let idx = ((y * size + x) * 4) as usize;
            data[idx..idx + 4].copy_from_slice(&[cr, cg, cb, 255]);
        }
    }
    images.add(Image::new(
        Extent3d {
            width: size,
            height: size,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        default(),
    ))
}
