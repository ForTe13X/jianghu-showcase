//! Wave-22 (`M130`, Track `W22-Q`): Unified Climbable Vertical Surfaces, Extended Rooftop/Tier
//! Supports & Water Surface Queries across Buildings, Towers, Pagodas, Mountain Cliffs & Terrain.
//!
//! 100% pure fixed-point integer/millimeter math — ZERO floats, ZERO `.sqrt()`, ZERO `HashMap`/`HashSet`.
//! Unifies ALL 5 vertical world layers for deterministic `轻功` (Qinggong) & Free-Form Climbing:
//!   1. Core `SettlementScene::buildings` + `rural_farmhouses`
//!   2. Outer 18 `MacroCityInterior` flagship halls + 54 `MacroCivicAnnex` + `MacroClusterBuilding` compounds
//!   3. `WatchtowerDef` 4-tier stepped frustums (`3.1 / 5.8 / 8.4 / 10.7 m` matching `world_render.rs`) +
//!      canonical Northern Song Pagoda tier registries (Leifeng 5F `18 m`, Yellow Crane `22 m`,
//!      Quanzhou Kaiyuan Twin `17 m`, Shaolin Pagoda Forest `14 m`)
//!   4. `TerrainPlatformDef` (`is_mountain_cliff`) vertical granite cliff faces & walkable rims
//!   5. `GeoTerrainField` & `continent_pcg` pure-integer finite-difference steep rock faces
//!      (`rise/run >= 7_800 bps` ≈ `38°`) for free-form mountain climbing continent-wide.

use jianghu_core::{cos_bps, isqrt_u64, sin_bps};

use crate::{
    GEO_OASIS_CX_M, GEO_OASIS_CZ_M, GEO_OASIS_WATER_Y_M, SettlementScene, linan,
    macro_city_water_boxes_mm,
};

/// Minimum slope rise-over-run in basis points (`7_800 bps` = `0.78` ≈ `tan(38°)`) for free-form natural rock climbing.
pub const TERRAIN_CLIMB_MIN_SLOPE_BPS: i32 = 7_800;
/// Canonical finite-difference probe span (`1.0 m`) for natural terrain slope detection.
const TERRAIN_SLOPE_SAMPLE_MM: i32 = 1_000;
/// Standard single-storey vertical rise (`3.8 m`) for outer macro-city halls & compound buildings.
pub const MACRO_BUILDING_STOREY_MM: i32 = 3_800;
/// Standard height (`3.4 m`) for rural Song village farmhouse eaves.
pub const RURAL_FARMHOUSE_WALL_MM: i32 = 3_400;

/// Classification of a vertical climbable wall, tower tier, pagoda eave, cliff, or rooftop lip.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum ClimbSurfaceKind {
    #[default]
    BuildingWall = 0,
    TowerTier = 1,
    PagodaEave = 2,
    MountainCliff = 3,
    TerrainRockFace = 4,
    RoofEave = 5,
}

impl ClimbSurfaceKind {
    #[inline]
    pub const fn label_zh(self) -> &'static str {
        match self {
            Self::BuildingWall => "飞檐砖墙",
            Self::TowerTier => "烽楼层檐",
            Self::PagodaEave => "古塔飞檐",
            Self::MountainCliff => "绝壁悬崖",
            Self::TerrainRockFace => "险峰岩壁",
            Self::RoofEave => "屋脊飞檐",
        }
    }

    #[inline]
    pub const fn default_grip_cost_bps(self) -> u16 {
        match self {
            Self::BuildingWall | Self::RoofEave => 26,
            Self::TowerTier | Self::PagodaEave => 30,
            Self::MountainCliff => 42,
            Self::TerrainRockFace => 48,
        }
    }
}

/// Deterministic vertical climb wall contact returned by `query_climb_wall`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ClimbWallHit {
    /// Horizontal point on the climbable face where the climber clings (offset outward by climber clearance).
    pub wall_x_mm: i32,
    pub wall_z_mm: i32,
    /// Outward horizontal unit normal in basis points (`±10_000` magnitude, pointing from wall toward climber).
    pub normal_x_bps: i32,
    pub normal_z_bps: i32,
    /// Vertical bottom & top edge elevations of this climbable face/tier (`mm`).
    pub base_y_mm: i32,
    pub top_y_mm: i32,
    /// Safe walkable stand point atop the ledge/balcony/roof/cliff rim for `LedgeMantle`.
    pub ledge_stand_x_mm: i32,
    pub ledge_stand_z_mm: i32,
    pub kind: ClimbSurfaceKind,
    /// Per-tick grip stamina drain in basis points while actively climbing this surface.
    pub grip_cost_bps: u16,
    pub label_zh: &'static str,
}

/// Extended walkable elevated horizontal support (core building roof, farmhouse roof, outer macro roof,
/// watchtower tier balcony, pagoda tier eave, or cliff rim).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ElevatedSurfaceHit {
    pub y_mm: i32,
    pub kind: ClimbSurfaceKind,
    pub label_zh: &'static str,
}

/// Canonical multi-tier Northern Song Pagoda landmark geometry bridging visual GLBs and sim climbing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PagodaLandmarkDef {
    pub name_zh: &'static str,
    pub center_x_mm: i32,
    pub center_z_mm: i32,
    pub base_y_mm: i32,
    pub tier_count: u8,
    /// Per-tier `(height_above_base_mm, half_span_mm)` for up to 5 ascending tiers.
    pub tiers: [(i32, i32); 5],
}

impl PagodaLandmarkDef {
    #[inline]
    pub const fn top_y_mm(&self) -> i32 {
        let idx = if self.tier_count == 0 {
            0
        } else if self.tier_count > 5 {
            4
        } else {
            (self.tier_count - 1) as usize
        };
        self.base_y_mm + self.tiers[idx].0
    }
}

/// Six canonical Northern Song Pagoda & Grand Tower landmarks with walkable tier balconies & top eaves:
/// - Lin'an Leifeng Pagoda (5F, `18.0 m`)
/// - Wuchang Yellow Crane Tower (5F, `22.0 m`)
/// - Quanzhou Kaiyuan East & West Granite Pagodas (5F, `17.0 m` each)
/// - Songshan Shaolin Pagoda Forest High Pagodas (4F, `14.0 m` each)
pub const CANONICAL_PAGODA_LANDMARKS: [PagodaLandmarkDef; 6] = [
    // 1. Lin'an Leifeng Pagoda (`雷峰夕照 · 雷峰古塔`, 5F, 18.0 m)
    PagodaLandmarkDef {
        name_zh: "雷峰古塔",
        center_x_mm: linan::X,
        center_z_mm: linan::PAGODA_Z,
        base_y_mm: linan::SHORE_Y,
        tier_count: 5,
        tiers: [
            (3_600, 6_200),
            (7_200, 5_400),
            (10_800, 4_600),
            (14_400, 3_800),
            (18_000, 3_000),
        ],
    },
    // 2. Wuchang Yellow Crane Tower (`武昌黄鹤楼`, 5F, 22.0 m)
    PagodaLandmarkDef {
        name_zh: "黄鹤楼",
        center_x_mm: -411_500,
        center_z_mm: 1_721_500,
        base_y_mm: 8_400,
        tier_count: 5,
        tiers: [
            (4_400, 9_800),
            (8_800, 8_400),
            (13_200, 7_000),
            (17_600, 5_600),
            (22_000, 4_200),
        ],
    },
    // 3. Quanzhou Kaiyuan West Stone Pagoda (`泉州镇国石塔`, 5F, 17.0 m)
    PagodaLandmarkDef {
        name_zh: "泉州西石塔",
        center_x_mm: 27_500,
        center_z_mm: -156_500,
        base_y_mm: 280,
        tier_count: 5,
        tiers: [
            (3_400, 4_200),
            (6_800, 3_600),
            (10_200, 3_000),
            (13_600, 2_400),
            (17_000, 1_800),
        ],
    },
    // 4. Quanzhou Kaiyuan East Stone Pagoda (`泉州仁寿石塔`, 5F, 17.0 m)
    PagodaLandmarkDef {
        name_zh: "泉州东石塔",
        center_x_mm: 80_500,
        center_z_mm: -156_500,
        base_y_mm: 280,
        tier_count: 5,
        tiers: [
            (3_400, 4_200),
            (6_800, 3_600),
            (10_200, 3_000),
            (13_600, 2_400),
            (17_000, 1_800),
        ],
    },
    // 5. Shaolin Pagoda Forest West Tall Pagoda (`少林塔林西高塔`, 4F, 14.0 m)
    PagodaLandmarkDef {
        name_zh: "少林西古塔",
        center_x_mm: -222_500,
        center_z_mm: -151_000,
        base_y_mm: 40,
        tier_count: 4,
        tiers: [
            (3_500, 3_600),
            (7_000, 3_000),
            (10_500, 2_400),
            (14_000, 1_800),
            (14_000, 1_800),
        ],
    },
    // 6. Shaolin Pagoda Forest East Tall Pagoda (`少林塔林东高塔`, 4F, 14.0 m)
    PagodaLandmarkDef {
        name_zh: "少林东古塔",
        center_x_mm: -193_500,
        center_z_mm: -151_000,
        base_y_mm: 40,
        tier_count: 4,
        tiers: [
            (3_500, 3_600),
            (7_000, 3_000),
            (10_500, 2_400),
            (14_000, 1_800),
            (14_000, 1_800),
        ],
    },
];

/// Exact 4-tier stepped frustum heights & half-spans for a `WatchtowerDef`, matching
/// `world_render.rs:2589-2635`:
/// - Tier 0 (Stone Podium): `0 .. 3_100 mm`, half-span `1.00 * hs` (`2.0 * hs` width)
/// - Tier 1 (Gallery 1): `3_100 .. 5_800 mm`, half-span `0.825 * hs` (`1.65 * hs` width)
/// - Tier 2 (Gallery 2): `5_800 .. 8_400 mm`, half-span `0.650 * hs` (`1.30 * hs` width)
/// - Tier 3 (Bell Chamber): `8_400 .. 10_700 mm`, half-span `0.480 * hs` (`0.96 * hs` width)
#[inline]
pub const fn watchtower_tier_frustums_mm(half_span_mm: i32) -> [(i32, i32, i32); 4] {
    [
        (0, 3_100, half_span_mm),
        (3_100, 5_800, (half_span_mm * 825) / 1_000),
        (5_800, 8_400, (half_span_mm * 650) / 1_000),
        (8_400, 10_700, (half_span_mm * 480) / 1_000),
    ]
}

/// Pure-integer helper testing whether an actor near `(x_mm, z_mm, y_mm)` facing `(fwd_x_bps, fwd_z_bps)`
/// can latch onto any vertical face of the axis-aligned solid `[min_x, max_x] × [min_z, max_z] × [base_y, top_y]`.
#[allow(clippy::too_many_arguments)]
fn probe_aabb_wall(
    x_mm: i32,
    z_mm: i32,
    y_mm: i32,
    fwd_x_bps: i32,
    fwd_z_bps: i32,
    probe_mm: i32,
    min_x: i32,
    max_x: i32,
    min_z: i32,
    max_z: i32,
    base_y_mm: i32,
    top_y_mm: i32,
    kind: ClimbSurfaceKind,
    label_zh: &'static str,
) -> Option<(i32, ClimbWallHit)> {
    // Require a meaningful vertical face above feet (`>= 700 mm`) and within climbable height span.
    if top_y_mm <= base_y_mm + 700 {
        return None;
    }
    if y_mm < base_y_mm - 900 || y_mm > top_y_mm - 250 {
        return None;
    }
    let margin = probe_mm.max(600);
    if x_mm < min_x - margin
        || x_mm > max_x + margin
        || z_mm < min_z - margin
        || z_mm > max_z + margin
    {
        return None;
    }

    // Closest point on the AABB perimeter in XZ
    let cx = x_mm.clamp(min_x, max_x);
    let cz = z_mm.clamp(min_z, max_z);
    let inside = x_mm > min_x && x_mm < max_x && z_mm > min_z && z_mm < max_z;

    let (face_x, face_z, nx_bps, nz_bps, dist_mm) = if inside {
        // Pick nearest exterior edge so climber never latches inside a wall core
        let d_left = x_mm - min_x;
        let d_right = max_x - x_mm;
        let d_north = z_mm - min_z;
        let d_south = max_z - z_mm;
        let d_min = d_left.min(d_right).min(d_north).min(d_south);
        if d_min > 750 {
            return None;
        }
        if d_min == d_left {
            (min_x, z_mm, -10_000, 0, d_left)
        } else if d_min == d_right {
            (max_x, z_mm, 10_000, 0, d_right)
        } else if d_min == d_north {
            (x_mm, min_z, 0, -10_000, d_north)
        } else {
            (x_mm, max_z, 0, 10_000, d_south)
        }
    } else {
        let dx = x_mm - cx;
        let dz = z_mm - cz;
        let d2 = (i64::from(dx) * i64::from(dx) + i64::from(dz) * i64::from(dz)) as u64;
        let dist = isqrt_u64(d2) as i32;
        if dist > margin {
            return None;
        }
        let (nx, nz) = if dx.abs() >= dz.abs() {
            if dx < 0 { (-10_000, 0) } else { (10_000, 0) }
        } else if dz < 0 {
            (0, -10_000)
        } else {
            (0, 10_000)
        };
        (cx, cz, nx, nz, dist)
    };

    // Require facing generally toward the wall (dot(fwd, -normal) >= 2_500 bps ≈ cos(75°))
    // so merely brushing parallel past a doorway doesn't hijack walking!
    let facing_into_wall = (i64::from(fwd_x_bps) * i64::from(-nx_bps)
        + i64::from(fwd_z_bps) * i64::from(-nz_bps))
        / 10_000;
    if facing_into_wall < 2_500 {
        return None;
    }

    // Climber clings `420 mm` outward from wall face; ledge mantle lands `700 mm` inward onto roof/tier/rim.
    let wall_x_mm = face_x + (nx_bps * 420) / 10_000;
    let wall_z_mm = face_z + (nz_bps * 420) / 10_000;
    let inset_x = ((max_x - min_x) / 2).clamp(250, 720);
    let inset_z = ((max_z - min_z) / 2).clamp(250, 720);
    let ledge_stand_x_mm = (face_x - (nx_bps * inset_x) / 10_000).clamp(min_x + 220, max_x - 220);
    let ledge_stand_z_mm = (face_z - (nz_bps * inset_z) / 10_000).clamp(min_z + 220, max_z - 220);

    Some((
        dist_mm,
        ClimbWallHit {
            wall_x_mm,
            wall_z_mm,
            normal_x_bps: nx_bps,
            normal_z_bps: nz_bps,
            base_y_mm,
            top_y_mm,
            ledge_stand_x_mm,
            ledge_stand_z_mm,
            kind,
            grip_cost_bps: kind.default_grip_cost_bps(),
            label_zh,
        },
    ))
}

#[inline]
fn consider_hit(best: &mut Option<(i32, ClimbWallHit)>, cand: Option<(i32, ClimbWallHit)>) {
    if let Some((d, hit)) = cand
        && best.is_none_or(|(bd, bh)| d < bd || (d == bd && hit.top_y_mm > bh.top_y_mm))
    {
        *best = Some((d, hit));
    }
}

/// Evaluates the roof eaves height (`mm`) of a core `BuildingDef`, matching `rooftop_surface_at`.
#[inline]
fn building_eaves_y_mm(scene: &SettlementScene, b: &crate::BuildingDef) -> (i32, i32) {
    let base_y = scene.building_base_y_mm(b.id);
    let floors = scene.building_floors_count(b.id);
    let eaves_y = base_y
        + if floors >= 3 {
            b.wall_height_mm * 2 + 3_240
        } else if floors == 2 {
            b.wall_height_mm + 3_340
        } else if b.has_upper_gallery {
            b.wall_height_mm + 3_080
        } else {
            b.wall_height_mm + 360
        };
    (base_y, eaves_y)
}

/// Queries the nearest climbable vertical surface in front of `(x_mm, z_mm, y_mm)` facing `yaw_u16`
/// within `probe_mm`, unifying ALL 5 vertical world layers:
/// 1. Core `buildings` + `rural_farmhouses`
/// 2. Outer 18 `macro_interiors` halls + 54 `macro_civic_annexes` + `cluster_compounds`
/// 3. `watchtowers` (4 stepped tiers `3.1/5.8/8.4/10.7 m`) + 6 canonical Pagodas (`14..22 m`)
/// 4. `terrain_platforms` (`is_mountain_cliff`) granite mountain cliffs
/// 5. Continuous `GeoTerrainField` & `continent_pcg` steep natural rock faces (`>= 780 bps` ≈ `38°`).
pub fn query_climb_wall(
    scene: &SettlementScene,
    x_mm: i32,
    z_mm: i32,
    y_mm: i32,
    yaw_u16: u16,
    probe_mm: i32,
) -> Option<ClimbWallHit> {
    let fwd_x = cos_bps(yaw_u16);
    let fwd_z = sin_bps(yaw_u16);
    let mut best: Option<(i32, ClimbWallHit)> = None;

    // 1a. Core settlement buildings (Qinghe, Suzhou, Bianjing, Wudang, etc.)
    for b in &scene.buildings {
        let (base_y, eaves_y) = building_eaves_y_mm(scene, b);
        consider_hit(
            &mut best,
            probe_aabb_wall(
                x_mm,
                z_mm,
                y_mm,
                fwd_x,
                fwd_z,
                probe_mm,
                b.min_x,
                b.max_x,
                b.min_z,
                b.max_z,
                base_y,
                eaves_y,
                ClimbSurfaceKind::BuildingWall,
                b.name_zh,
            ),
        );
    }

    // 1b. Rural Song village farmhouses
    for fh in &scene.rural_farmhouses {
        let hw = fh.width_mm / 2;
        let hd = fh.depth_mm / 2;
        let base_y = scene.ground_height_mm(fh.x_mm, fh.z_mm);
        consider_hit(
            &mut best,
            probe_aabb_wall(
                x_mm,
                z_mm,
                y_mm,
                fwd_x,
                fwd_z,
                probe_mm,
                fh.x_mm - hw,
                fh.x_mm + hw,
                fh.z_mm - hd,
                fh.z_mm + hd,
                base_y,
                base_y + RURAL_FARMHOUSE_WALL_MM,
                ClimbSurfaceKind::BuildingWall,
                fh.name_zh,
            ),
        );
    }

    // 2. Outer 18 Macro-City flagship halls, cluster compounds, and 54 civic annexes
    for mi in &scene.macro_interiors {
        if (x_mm - mi.anchor_x_mm).abs() > 140_000 || (z_mm - mi.anchor_z_mm).abs() > 140_000 {
            continue;
        }
        let storeys = i32::from(mi.max_storeys.max(1));
        consider_hit(
            &mut best,
            probe_aabb_wall(
                x_mm,
                z_mm,
                y_mm,
                fwd_x,
                fwd_z,
                probe_mm,
                mi.footprint_min_x_mm,
                mi.footprint_max_x_mm,
                mi.footprint_min_z_mm,
                mi.footprint_max_z_mm,
                mi.base_elev_mm,
                mi.base_elev_mm + storeys * MACRO_BUILDING_STOREY_MM,
                ClimbSurfaceKind::BuildingWall,
                "外域官堂飞檐",
            ),
        );
        for comp in &mi.cluster_compounds {
            let cs = i32::from(comp.storeys.max(1));
            consider_hit(
                &mut best,
                probe_aabb_wall(
                    x_mm,
                    z_mm,
                    y_mm,
                    fwd_x,
                    fwd_z,
                    probe_mm,
                    comp.footprint_min_x_mm,
                    comp.footprint_max_x_mm,
                    comp.footprint_min_z_mm,
                    comp.footprint_max_z_mm,
                    comp.base_elev_mm,
                    comp.base_elev_mm + cs * MACRO_BUILDING_STOREY_MM,
                    ClimbSurfaceKind::BuildingWall,
                    "外域坊市屋墙",
                ),
            );
        }
    }
    for an in &scene.macro_civic_annexes {
        if (x_mm - an.center_x_mm).abs() > an.half_w_mm + probe_mm + 800
            || (z_mm - an.center_z_mm).abs() > an.half_d_mm + probe_mm + 800
        {
            continue;
        }
        consider_hit(
            &mut best,
            probe_aabb_wall(
                x_mm,
                z_mm,
                y_mm,
                fwd_x,
                fwd_z,
                probe_mm,
                an.center_x_mm - an.half_w_mm,
                an.center_x_mm + an.half_w_mm,
                an.center_z_mm - an.half_d_mm,
                an.center_z_mm + an.half_d_mm,
                an.base_elev_mm,
                an.base_elev_mm + 3_600,
                ClimbSurfaceKind::BuildingWall,
                "外域驿亭飞檐",
            ),
        );
    }

    // 3a. Watchtowers — exact 4 stepped frustums (`3.1 / 5.8 / 8.4 / 10.7 m`)
    for wt in &scene.watchtowers {
        if (x_mm - wt.x_mm).abs() > wt.half_span_mm + probe_mm + 800
            || (z_mm - wt.z_mm).abs() > wt.half_span_mm + probe_mm + 800
        {
            continue;
        }
        let base_ground = scene.ground_height_mm(wt.x_mm, wt.z_mm).max(0);
        for (tier_lo, tier_hi, hs) in watchtower_tier_frustums_mm(wt.half_span_mm) {
            consider_hit(
                &mut best,
                probe_aabb_wall(
                    x_mm,
                    z_mm,
                    y_mm,
                    fwd_x,
                    fwd_z,
                    probe_mm,
                    wt.x_mm - hs,
                    wt.x_mm + hs,
                    wt.z_mm - hs,
                    wt.z_mm + hs,
                    base_ground + tier_lo,
                    base_ground + tier_hi,
                    ClimbSurfaceKind::TowerTier,
                    "望楼烽台",
                ),
            );
        }
    }

    // 3b. Canonical Pagodas & Grand Towers (Leifeng 5F 18m, Yellow Crane 22m, Quanzhou Twin 17m, Shaolin 14m)
    for pag in &CANONICAL_PAGODA_LANDMARKS {
        let max_hs = pag.tiers[0].1;
        if (x_mm - pag.center_x_mm).abs() > max_hs + probe_mm + 1_200
            || (z_mm - pag.center_z_mm).abs() > max_hs + probe_mm + 1_200
        {
            continue;
        }
        let mut prev_h = 0i32;
        for ti in 0..usize::from(pag.tier_count.min(5)) {
            let (tier_top_rel, hs) = pag.tiers[ti];
            consider_hit(
                &mut best,
                probe_aabb_wall(
                    x_mm,
                    z_mm,
                    y_mm,
                    fwd_x,
                    fwd_z,
                    probe_mm,
                    pag.center_x_mm - hs,
                    pag.center_x_mm + hs,
                    pag.center_z_mm - hs,
                    pag.center_z_mm + hs,
                    pag.base_y_mm + prev_h,
                    pag.base_y_mm + tier_top_rel,
                    ClimbSurfaceKind::PagodaEave,
                    pag.name_zh,
                ),
            );
            prev_h = tier_top_rel;
        }
    }

    // 4. Granite Mountain Cliffs (`TerrainPlatformDef` with `is_mountain_cliff == true`)
    for p in &scene.terrain_platforms {
        if !p.is_mountain_cliff {
            continue;
        }
        let base_y = (p.top_y_mm - 18_000).max(0);
        consider_hit(
            &mut best,
            probe_aabb_wall(
                x_mm,
                z_mm,
                y_mm,
                fwd_x,
                fwd_z,
                probe_mm,
                p.min_x,
                p.max_x,
                p.min_z,
                p.max_z,
                base_y,
                p.top_y_mm,
                ClimbSurfaceKind::MountainCliff,
                p.name_zh,
            ),
        );
    }

    if let Some((_, hit)) = best {
        return Some(hit);
    }

    // 5. Continuous `GeoTerrainField` & `continent_pcg` steep natural rock faces (`>= 7_800 bps` ≈ `38°`)
    probe_steep_terrain_rock_face(scene, x_mm, z_mm, y_mm, fwd_x, fwd_z, probe_mm)
}

/// Returns `true` when `(x_mm, z_mm)` stands on a constructed walkable bridge deck or causeway
/// (never a natural vertical mountain rock cliff).
#[inline]
fn is_walkable_bridge_surface(scene: &SettlementScene, x_mm: i32, z_mm: i32) -> bool {
    // Qinghe Rainbow Bridge (`苏堤跨虹桥`, 29.1° arched deck + approaches)
    if (-7_200..=-1_600).contains(&x_mm) && (10_800..=20_600).contains(&z_mm) {
        return true;
    }
    if scene.creek_bridge_height_mm(x_mm, z_mm).is_some()
        || scene.continent_bridge_height_mm(x_mm, z_mm).is_some()
    {
        return true;
    }
    if linan::SITE.contains(x_mm, z_mm) && linan::support(x_mm, z_mm).is_some() {
        return true;
    }
    false
}

/// Pure-integer finite-difference terrain slope probe allowing free-form mountain/crag climbing
/// whenever the ground ahead rises `>= 7_800 bps` (`>= 780 mm` per `1_000 mm` run ≈ `38°`).
fn probe_steep_terrain_rock_face(
    scene: &SettlementScene,
    x_mm: i32,
    z_mm: i32,
    y_mm: i32,
    fwd_x_bps: i32,
    fwd_z_bps: i32,
    probe_mm: i32,
) -> Option<ClimbWallHit> {
    let step = TERRAIN_SLOPE_SAMPLE_MM.min(probe_mm.max(900));
    let ahead_x = x_mm + (fwd_x_bps * step) / 10_000;
    let ahead_z = z_mm + (fwd_z_bps * step) / 10_000;
    if is_walkable_bridge_surface(scene, x_mm, z_mm)
        || is_walkable_bridge_surface(scene, ahead_x, ahead_z)
    {
        return None;
    }
    let h_here = scene.ground_height_mm(x_mm, z_mm);
    let h_ahead = scene.ground_height_mm(ahead_x, ahead_z);
    let rise = h_ahead - h_here;
    let slope_bps = (i64::from(rise) * 10_000 / i64::from(step.max(1))) as i32;
    if slope_bps < TERRAIN_CLIMB_MIN_SLOPE_BPS {
        return None;
    }
    // Scan up to `8 m` uphill in `1 m` steps to estimate the crest rim elevation for `LedgeMantle`
    let mut top_y = h_ahead;
    let mut rim_x = ahead_x;
    let mut rim_z = ahead_z;
    for k in 2..=8 {
        let sx = x_mm + (fwd_x_bps * step * k) / 10_000;
        let sz = z_mm + (fwd_z_bps * step * k) / 10_000;
        let sh = scene.ground_height_mm(sx, sz);
        if sh > top_y + 180 {
            top_y = sh;
            rim_x = sx;
            rim_z = sz;
        } else {
            break;
        }
    }
    if y_mm > top_y - 250 {
        return None;
    }
    // Compute pure-integer horizontal gradient outward normal pointing downhill toward climber
    let hx_p = scene.ground_height_mm(x_mm + 500, z_mm);
    let hx_m = scene.ground_height_mm(x_mm - 500, z_mm);
    let hz_p = scene.ground_height_mm(x_mm, z_mm + 500);
    let hz_m = scene.ground_height_mm(x_mm, z_mm - 500);
    let gx = hx_m - hx_p; // Downhill direction
    let gz = hz_m - hz_p;
    let g2 = (i64::from(gx) * i64::from(gx) + i64::from(gz) * i64::from(gz)) as u64;
    let glen = isqrt_u64(g2) as i32;
    let (nx_bps, nz_bps) = if glen > 10 {
        (
            (i64::from(gx) * 10_000 / i64::from(glen)) as i32,
            (i64::from(gz) * 10_000 / i64::from(glen)) as i32,
        )
    } else {
        (-fwd_x_bps, -fwd_z_bps)
    };

    Some(ClimbWallHit {
        wall_x_mm: x_mm,
        wall_z_mm: z_mm,
        normal_x_bps: nx_bps,
        normal_z_bps: nz_bps,
        base_y_mm: h_here.min(y_mm),
        top_y_mm: top_y.max(h_here + 2_200),
        ledge_stand_x_mm: rim_x,
        ledge_stand_z_mm: rim_z,
        kind: ClimbSurfaceKind::TerrainRockFace,
        grip_cost_bps: ClimbSurfaceKind::TerrainRockFace.default_grip_cost_bps(),
        label_zh: "险峰峭壁",
    })
}

/// Evaluates ALL walkable elevated horizontal supports at `(x_mm, z_mm)` reachable from `cur_elev_mm`:
/// - Core `buildings` rooftops (delegating cleanly to `SettlementScene::rooftop_surface_at`)
/// - `rural_farmhouses` pitched rooftops
/// - Outer 18 `macro_interiors` halls, `cluster_compounds`, and 54 `macro_civic_annexes` roofs
/// - `watchtowers` 4 stepped tier balconies & bell-chamber roof (`3.1 / 5.8 / 8.4 / 10.7 m`)
/// - All 6 canonical Pagoda tier balconies & summit eaves (`14..22 m`)
pub fn extended_rooftop_surface_at(
    scene: &SettlementScene,
    x_mm: i32,
    z_mm: i32,
    cur_elev_mm: i32,
) -> Option<ElevatedSurfaceHit> {
    let mut best: Option<ElevatedSurfaceHit> = None;
    let mut consider = |y_mm: i32, kind: ClimbSurfaceKind, label_zh: &'static str| {
        if cur_elev_mm + 780 >= y_mm && best.is_none_or(|b| y_mm > b.y_mm) {
            best = Some(ElevatedSurfaceHit {
                y_mm,
                kind,
                label_zh,
            });
        }
    };

    // 1a. Core settlement buildings
    if let Some((_, ry, lbl)) = scene.rooftop_surface_at(x_mm, z_mm, cur_elev_mm) {
        consider(ry, ClimbSurfaceKind::RoofEave, lbl);
    }

    // 1b. Rural Song village farmhouses
    for fh in &scene.rural_farmhouses {
        let hw = fh.width_mm / 2 + 350;
        let hd = fh.depth_mm / 2 + 350;
        if (x_mm - fh.x_mm).abs() <= hw && (z_mm - fh.z_mm).abs() <= hd {
            let base_y = scene.ground_height_mm(fh.x_mm, fh.z_mm);
            let nx = ((x_mm - fh.x_mm).abs() * 10_000 / hw.max(1)).clamp(0, 10_000);
            let nz = ((z_mm - fh.z_mm).abs() * 10_000 / hd.max(1)).clamp(0, 10_000);
            let pitch = ((10_000 - nx.max(nz)) * 950) / 10_000;
            consider(
                base_y + RURAL_FARMHOUSE_WALL_MM + pitch,
                ClimbSurfaceKind::RoofEave,
                fh.name_zh,
            );
        }
    }

    // 2. Outer 18 Macro-City halls, cluster compounds, and 54 civic annexes
    for mi in &scene.macro_interiors {
        if (x_mm - mi.anchor_x_mm).abs() > 140_000 || (z_mm - mi.anchor_z_mm).abs() > 140_000 {
            continue;
        }
        if x_mm >= mi.footprint_min_x_mm - 400
            && x_mm <= mi.footprint_max_x_mm + 400
            && z_mm >= mi.footprint_min_z_mm - 400
            && z_mm <= mi.footprint_max_z_mm + 400
        {
            let top = mi.base_elev_mm + i32::from(mi.max_storeys.max(1)) * MACRO_BUILDING_STOREY_MM;
            consider(top, ClimbSurfaceKind::RoofEave, "外域官堂屋脊");
        }
        for comp in &mi.cluster_compounds {
            if x_mm >= comp.footprint_min_x_mm - 350
                && x_mm <= comp.footprint_max_x_mm + 350
                && z_mm >= comp.footprint_min_z_mm - 350
                && z_mm <= comp.footprint_max_z_mm + 350
            {
                let top =
                    comp.base_elev_mm + i32::from(comp.storeys.max(1)) * MACRO_BUILDING_STOREY_MM;
                consider(top, ClimbSurfaceKind::RoofEave, "外域坊市屋顶");
            }
        }
    }
    for an in &scene.macro_civic_annexes {
        if (x_mm - an.center_x_mm).abs() <= an.half_w_mm + 350
            && (z_mm - an.center_z_mm).abs() <= an.half_d_mm + 350
        {
            consider(
                an.base_elev_mm + 3_600,
                ClimbSurfaceKind::RoofEave,
                "外域驿亭屋檐",
            );
        }
    }

    // 3a. Watchtowers — 4 stepped tier balconies & top platform (`3.1 / 5.8 / 8.4 / 10.7 m`)
    for wt in &scene.watchtowers {
        if (x_mm - wt.x_mm).abs() > wt.half_span_mm + 450
            || (z_mm - wt.z_mm).abs() > wt.half_span_mm + 450
        {
            continue;
        }
        let base_ground = scene.ground_height_mm(wt.x_mm, wt.z_mm).max(0);
        for (_, tier_hi, hs) in watchtower_tier_frustums_mm(wt.half_span_mm) {
            if (x_mm - wt.x_mm).abs() <= hs + 350 && (z_mm - wt.z_mm).abs() <= hs + 350 {
                consider(
                    base_ground + tier_hi,
                    ClimbSurfaceKind::TowerTier,
                    "望楼烽台",
                );
            }
        }
    }

    // 3b. Canonical Pagodas & Grand Towers (Leifeng 5F 18m, Yellow Crane 22m, Quanzhou Twin 17m, Shaolin 14m)
    for pag in &CANONICAL_PAGODA_LANDMARKS {
        let max_hs = pag.tiers[0].1;
        if (x_mm - pag.center_x_mm).abs() > max_hs + 450
            || (z_mm - pag.center_z_mm).abs() > max_hs + 450
        {
            continue;
        }
        for ti in 0..usize::from(pag.tier_count.min(5)) {
            let (tier_top_rel, hs) = pag.tiers[ti];
            if (x_mm - pag.center_x_mm).abs() <= hs + 350
                && (z_mm - pag.center_z_mm).abs() <= hs + 350
            {
                consider(
                    pag.base_y_mm + tier_top_rel,
                    ClimbSurfaceKind::PagodaEave,
                    pag.name_zh,
                );
            }
        }
    }

    best
}

/// Returns the authoritative open-water surface elevation (`mm`) at `(x_mm, z_mm)` for `水上漂`
/// (Water-Skimming), returning `None` on dry land, bridges, piers, causeways, or gazebos.
pub fn water_surface_y_at(scene: &SettlementScene, x_mm: i32, z_mm: i32) -> Option<i32> {
    // 1. Lin'an West Lake (`linan::WATER`, excluding walkable shore, causeway, island, piers & arch bridge)
    if linan::SITE.contains(x_mm, z_mm) {
        if linan::WATER.contains(x_mm, z_mm) && linan::support(x_mm, z_mm).is_none() {
            return Some(linan::WATER_Y);
        }
        return None;
    }

    // 2. Qinghe Grand Canal (excluding bridges & piers)
    if x_mm.abs() <= SettlementScene::CANAL_HALF_LENGTH_MM
        && z_mm > scene.canal_min_z
        && z_mm < scene.canal_max_z
    {
        let on_bridge = scene
            .bridges
            .iter()
            .any(|b| x_mm >= b.min_x && x_mm <= b.max_x);
        let on_pier = scene
            .piers
            .iter()
            .any(|p| x_mm >= p.min_x && x_mm <= p.max_x && z_mm >= p.min_z && z_mm <= p.max_z);
        if !on_bridge && !on_pier {
            return Some(-60);
        }
    }

    // 3. Qinghe Lotus Pond (excluding boardwalk causeway & octagonal gazebo)
    if x_mm >= scene.pond.min_x
        && x_mm <= scene.pond.max_x
        && z_mm >= scene.pond.min_z
        && z_mm <= scene.pond.max_z
    {
        let on_causeway = (18_100..=20_900).contains(&x_mm);
        let gdx = i64::from(x_mm - 19_500);
        let gdz = i64::from(z_mm - 34_000);
        let on_gazebo = gdx * gdx + gdz * gdz <= 3_150 * 3_150;
        if !on_causeway && !on_gazebo {
            return Some(-60);
        }
    }

    // 4. Qinghe Woodland Creeks (excluding stone creek bridges)
    for ck in &scene.woodland_creeks {
        if x_mm >= ck.min_x && x_mm <= ck.max_x && z_mm >= ck.min_z && z_mm <= ck.max_z {
            let on_creek_bridge = x_mm >= ck.bridge_min_x && x_mm <= ck.bridge_max_x;
            if !on_creek_bridge {
                return Some(-60);
            }
        }
    }

    // 5. Qilian Desert Crescent Oasis basin (`GeoTerrainField`)
    let odx = i64::from(x_mm - (GEO_OASIS_CX_M as i32) * 1_000);
    let odz = i64::from(z_mm - (GEO_OASIS_CZ_M as i32) * 1_000);
    if odx * odx + odz * odz <= 34_000i64 * 34_000i64 {
        let oasis_y = (GEO_OASIS_WATER_Y_M * 1_000.0) as i32;
        if scene.ground_height_mm(x_mm, z_mm) <= oasis_y - 80 {
            return Some(oasis_y);
        }
    }

    // 6. Outer Macro-City Water Boxes (`R15–R31` rivers, harbors, canals, moats)
    for &(min_x, max_x, min_z, max_z) in macro_city_water_boxes_mm() {
        if x_mm >= min_x && x_mm <= max_x && z_mm >= min_z && z_mm <= max_z {
            if let Some(mi) = scene.macro_interiors.iter().find(|m| {
                (x_mm - m.anchor_x_mm).abs() <= 160_000 && (z_mm - m.anchor_z_mm).abs() <= 160_000
            }) {
                return Some(mi.base_elev_mm - 120);
            }
            return Some(-80);
        }
    }

    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use jianghu_core::RngService;

    #[test]
    fn w22_climb_surfaces_cover_buildings_watchtowers_pagodas_cliffs_and_water() {
        let mut rng = RngService::new(42);
        let scene = SettlementScene::build_qinghe(&mut rng);

        // 1. Core building wall & roof
        let b = &scene.buildings[0];
        let bx = (b.min_x + b.max_x) / 2;
        let bz = b.max_z + 450; // South face facing North (`-Z`, yaw = 49_152)
        let wall = query_climb_wall(&scene, bx, bz, 0, 49_152, 900)
            .expect("core building wall must be climbable");
        assert_eq!(wall.kind, ClimbSurfaceKind::BuildingWall);
        assert!(wall.top_y_mm >= 3_500);
        let roof = extended_rooftop_surface_at(
            &scene,
            wall.ledge_stand_x_mm,
            wall.ledge_stand_z_mm,
            wall.top_y_mm,
        )
        .expect("core building eave ledge must support standing");
        assert!(roof.y_mm >= wall.top_y_mm);

        // 2. Watchtower 4 stepped tiers (`3.1 / 5.8 / 8.4 / 10.7 m`)
        let wt = scene
            .watchtowers
            .first()
            .expect("Qinghe must have watchtowers");
        let wt_hit = query_climb_wall(
            &scene,
            wt.x_mm,
            wt.z_mm + wt.half_span_mm + 450,
            0,
            49_152,
            900,
        )
        .expect("watchtower podium must be climbable");
        assert_eq!(wt_hit.kind, ClimbSurfaceKind::TowerTier);
        assert_eq!(wt_hit.top_y_mm, 3_100);
        let top_tier = extended_rooftop_surface_at(&scene, wt.x_mm, wt.z_mm, 10_700)
            .expect("watchtower 10.7 m top tier must be walkable");
        assert_eq!(top_tier.y_mm, 10_700);
        assert_eq!(top_tier.kind, ClimbSurfaceKind::TowerTier);

        // 3. Lin'an Leifeng Pagoda (`18.0 m` above shore)
        let leifeng = CANONICAL_PAGODA_LANDMARKS[0];
        let pag_hit = query_climb_wall(
            &scene,
            leifeng.center_x_mm,
            leifeng.center_z_mm + leifeng.tiers[0].1 + 450,
            leifeng.base_y_mm,
            49_152,
            900,
        )
        .expect("Leifeng Pagoda tier 1 must be climbable");
        assert_eq!(pag_hit.kind, ClimbSurfaceKind::PagodaEave);
        let pag_top = extended_rooftop_surface_at(
            &scene,
            leifeng.center_x_mm,
            leifeng.center_z_mm,
            leifeng.top_y_mm(),
        )
        .expect("Leifeng Pagoda 5F summit must be walkable");
        assert_eq!(pag_top.y_mm, leifeng.base_y_mm + 18_000);

        // 4. Mountain cliff (`TerrainPlatformDef` with `is_mountain_cliff`)
        let cliff = scene
            .terrain_platforms
            .iter()
            .find(|p| p.is_mountain_cliff && p.top_y_mm >= 4_000)
            .expect("scene must contain tall mountain cliff platform");
        let cx = (cliff.min_x + cliff.max_x) / 2;
        let cz = cliff.max_z + 450;
        let cliff_hit = query_climb_wall(&scene, cx, cz, cliff.top_y_mm - 3_500, 49_152, 900)
            .expect("mountain cliff must be climbable");
        assert_eq!(cliff_hit.kind, ClimbSurfaceKind::MountainCliff);
        assert_eq!(cliff_hit.top_y_mm, cliff.top_y_mm);

        // 5. Water surfaces: Qinghe canal & Lin'an West Lake
        let canal_z = (scene.canal_min_z + scene.canal_max_z) / 2;
        assert!(
            water_surface_y_at(&scene, 14_000, canal_z).is_some(),
            "Qinghe open canal must expose water surface"
        );
        assert_eq!(
            water_surface_y_at(&scene, linan::X + 4_000, linan::Z + 6_000),
            Some(linan::WATER_Y),
            "Lin'an West Lake open water must return WATER_Y"
        );

        // 6. Walkable 29.1° Rainbow Bridge deck must NEVER trigger natural rock-face WallRun
        for &(bx, bz, yaw) in &[
            (-4_400, 11_250, 16_384u16),
            (-4_400, 12_200, 16_384u16),
            (-4_482, 19_294, 49_152u16),
        ] {
            let y = scene.ground_height_mm(bx, bz);
            assert!(
                query_climb_wall(&scene, bx, bz, y, yaw, 900).is_none(),
                "Rainbow Bridge ramp at ({bx}, {bz}) must stay walkable, not latch WallRun"
            );
        }
    }
}
