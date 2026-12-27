//! M73 — High-Density Multi-Stratum Botaniq Vegetation & Ecological Enrichment Engine.
//!
//! Transforms all 8 dynamically streamed Song Continent macro-regions (`R14–R21`) AND the Qinghe
//! Core Hub into lush, dense, multi-layered Northern Song landscapes (`千里江山`) using:
//!   - **Stratum 1 (Meadow Grass & Alpine/Steppe Tussock Mega-Batch)**: 680–960 curved 3-plane
//!     star-crossed botanical tufts per region merged into **1 single GPU draw call** with vertex-color
//!     chlorophyll variation & strict exclusion masking away from stone plazas, roads & canals.
//!   - **Stratum 2 (Understory Ferns & Wildflower Mega-Batch)**: 280–420 lush fern rosettes &
//!     wildflower bursts hugging stone borders, tree rings & hill skirts in **1 single draw call**.
//!   - **Stratum 3 (Riparian Reed, Cattail & Aquatic Lotus Belt)**: 160–240 shoreline sedge/reed
//!     clusters + floating emerald lotus pads (`1` batched draw call) + hero `m73_botaniq_lotus_reed_cluster.glb`.
//!   - **Stratum 4 (Mid-Story Sculpted Bamboo Groves & Peony/Azalea Shrubs)**: hero Blender GLBs
//!     (`m73_botaniq_bamboo_grove.glb`, `m73_botaniq_peony_shrub.glb`) framing garden & forest edges.
//!   - **Stratum 5 (Botaniq Signature Canopy Trees)**: hero alpha-cutout multi-bough Blender GLBs
//!     (`m73_botaniq_weeping_willow.glb`, `m73_botaniq_taishan_pine.glb`, `m73_botaniq_lingnan_banyan.glb`)
//!     densely blanketing embankments, groves, and rolling outer hills while respecting camera vistas.
//!
//! Every macro-region entity is tagged with `RegionEntityScope(target)` so M71's strict `<= 3` GPU
//! residency LRU streamer despawns 100% of a region's botanical ecosystem atomically on eviction!

#[path = "grass_lawn.rs"]
pub(crate) mod grass_lawn;

use bevy::{light::NotShadowCaster, prelude::*};
use jianghu_world::{GEO_RIVER_WATER_Y_M, TreeKind, WorldRegionId};
use std::f32::consts::TAU;

use crate::{
    SimRes,
    textures::{
        BotaniqWindExt, BotaniqWindMaterial, BotaniqWindParams, PbrTriple, ProceduralTextures,
        set_botaniq_trample_pos_radius,
    },
    world_render::{OverworldGroundSlab, RegionEntityScope},
};

/// Foliage slot upgraded cleanly from startup `StandardMaterial` placeholders to live
/// `BotaniqWindMaterial` (`botaniq_wind.wesl`) on frame 1 inside `sync_botaniq_wind_and_seasons`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WindFoliageSlot {
    Tree(TreeKind),
    Grass,
    Wildflower,
    Reed,
    Fern,
    #[allow(dead_code)]
    Bamboo,
}

/// Marker attached during `spawn_settlement` so procedural tree canopies and Qinghe groundcover
/// bind directly to `SharedBotaniqWindMats` without modifying `main.rs` startup signatures.
#[derive(Component, Clone, Copy, Debug)]
pub struct PendingWindFoliage(pub WindFoliageSlot);

/// Wave-12 (`M120`): Shared live `BotaniqWindMaterial` pool (`botaniq_wind.wesl`) driving wind
/// sway, hero/horse footstep trampling, backlit translucency, and 4-season shift across ALL 8
/// procedural `TreeKind` canopies, curved multi-blade lawns, wildflower sprays, reeds, and ferns.
#[derive(Resource, Clone)]
pub struct SharedBotaniqWindMats {
    pub grass_blade_mat: Handle<BotaniqWindMaterial>,
    pub wildflower_spray_mat: Handle<BotaniqWindMaterial>,
    pub reed_mat: Handle<BotaniqWindMaterial>,
    pub fern_mat: Handle<BotaniqWindMaterial>,
    pub bamboo_spray_mat: Handle<BotaniqWindMaterial>,
    pub tree_canopy_mats: [Handle<BotaniqWindMaterial>; 8],
}

impl SharedBotaniqWindMats {
    #[inline]
    pub const fn tree_index(kind: TreeKind) -> usize {
        match kind {
            TreeKind::Willow => 0,
            TreeKind::Pine => 1,
            TreeKind::Maple => 2,
            TreeKind::Ginkgo => 3,
            TreeKind::Birch => 4,
            TreeKind::HuYangPoplar => 5,
            TreeKind::CliffCypress => 6,
            TreeKind::PeachBlossom => 7,
        }
    }

    pub fn build(
        wind_materials: &mut Assets<BotaniqWindMaterial>,
        tex: &ProceduralTextures,
    ) -> Self {
        let make_card = |mats: &mut Assets<BotaniqWindMaterial>,
                         albedo: &Handle<Image>,
                         normal: &Handle<Image>,
                         tint: Color,
                         rough: f32,
                         cutoff: f32,
                         bend_scale: f32,
                         flower_preserve: f32| {
            mats.add(BotaniqWindMaterial {
                base: StandardMaterial {
                    base_color: tint,
                    base_color_texture: Some(albedo.clone()),
                    normal_map_texture: Some(normal.clone()),
                    perceptual_roughness: rough,
                    reflectance: 0.24,
                    diffuse_transmission: 0.42,
                    alpha_mode: AlphaMode::Mask(cutoff),
                    double_sided: true,
                    cull_mode: None,
                    ..default()
                },
                extension: BotaniqWindExt {
                    wind_cfg: BotaniqWindParams {
                        wind_params: Vec4::new(0.0, 0.30, 0.84, 0.54),
                        season_params: Vec4::new(0.0, 0.0, bend_scale, flower_preserve),
                    },
                },
            })
        };
        let make_tree = |mats: &mut Assets<BotaniqWindMaterial>,
                         triple: &PbrTriple,
                         tint: [f32; 3],
                         cutoff: f32,
                         trans: f32,
                         bend_scale: f32,
                         flower_preserve: f32| {
            mats.add(BotaniqWindMaterial {
                base: StandardMaterial {
                    base_color: Color::srgb(tint[0], tint[1], tint[2]),
                    base_color_texture: Some(triple.diffuse.clone()),
                    normal_map_texture: None,
                    occlusion_texture: Some(triple.arm.clone()),
                    perceptual_roughness: 0.84,
                    reflectance: 0.24,
                    diffuse_transmission: trans,
                    alpha_mode: AlphaMode::Mask(cutoff),
                    double_sided: true,
                    cull_mode: None,
                    ..default()
                },
                extension: BotaniqWindExt {
                    wind_cfg: BotaniqWindParams {
                        wind_params: Vec4::new(0.0, 0.30, 0.84, 0.54),
                        season_params: Vec4::new(0.0, 0.0, bend_scale, flower_preserve),
                    },
                },
            })
        };

        let grass_blade_mat = make_card(
            wind_materials,
            &tex.botaniq_grass_blades_albedo,
            &tex.botaniq_grass_blades_normal,
            Color::WHITE,
            0.84,
            grass_lawn::GRASS_ALPHA_CUTOFF,
            1.00,
            0.12,
        );
        let wildflower_spray_mat = make_card(
            wind_materials,
            &tex.botaniq_wildflower_spray_albedo,
            &tex.botaniq_wildflower_spray_normal,
            Color::WHITE,
            0.78,
            grass_lawn::GRASS_ALPHA_CUTOFF,
            0.88,
            0.94,
        );
        let reed_mat = make_card(
            wind_materials,
            &tex.botaniq_grass_blades_albedo,
            &tex.botaniq_grass_blades_normal,
            Color::srgb(0.90, 0.96, 0.84),
            0.80,
            grass_lawn::GRASS_ALPHA_CUTOFF,
            1.42,
            0.18,
        );
        let fern_mat = make_card(
            wind_materials,
            &tex.botaniq_grass_blades_albedo,
            &tex.botaniq_grass_blades_normal,
            Color::srgb(0.80, 0.94, 0.80),
            0.82,
            grass_lawn::GRASS_ALPHA_CUTOFF,
            0.85,
            0.22,
        );
        let bamboo_spray_mat = make_tree(
            wind_materials,
            &tex.birch_spray,
            [0.34, 0.48, 0.32],
            0.36,
            0.42,
            0.72,
            0.15,
        );
        let tree_canopy_mats = [
            make_tree(
                wind_materials,
                &tex.birch_spray,
                [0.44, 0.52, 0.36],
                0.34,
                0.42,
                0.58,
                0.15,
            ), // Willow
            make_tree(
                wind_materials,
                &tex.woodland_bough,
                [0.30, 0.40, 0.30],
                0.36,
                0.36,
                0.36,
                0.10,
            ), // Pine
            make_tree(
                wind_materials,
                &tex.oak_spray,
                [0.68, 0.30, 0.20],
                0.34,
                0.44,
                0.48,
                0.68,
            ), // Maple
            make_tree(
                wind_materials,
                &tex.birch_spray,
                [0.76, 0.64, 0.30],
                0.34,
                0.44,
                0.48,
                0.72,
            ), // Ginkgo
            make_tree(
                wind_materials,
                &tex.birch_spray,
                [0.58, 0.64, 0.38],
                0.36,
                0.42,
                0.52,
                0.20,
            ), // Birch
            make_tree(
                wind_materials,
                &tex.oak_spray,
                [0.80, 0.58, 0.22],
                0.34,
                0.42,
                0.46,
                0.75,
            ), // HuYangPoplar
            make_tree(
                wind_materials,
                &tex.woodland_bough,
                [0.24, 0.35, 0.28],
                0.36,
                0.36,
                0.34,
                0.10,
            ), // CliffCypress
            make_tree(
                wind_materials,
                &tex.birch_spray,
                [0.82, 0.58, 0.64],
                0.34,
                0.44,
                0.50,
                0.92,
            ), // PeachBlossom
        ];
        Self {
            grass_blade_mat,
            wildflower_spray_mat,
            reed_mat,
            fern_mat,
            bamboo_spray_mat,
            tree_canopy_mats,
        }
    }

    #[inline]
    pub fn tree_mat(&self, kind: TreeKind) -> Handle<BotaniqWindMaterial> {
        self.tree_canopy_mats[Self::tree_index(kind)].clone()
    }

    #[inline]
    pub fn for_slot(&self, slot: WindFoliageSlot) -> Handle<BotaniqWindMaterial> {
        match slot {
            WindFoliageSlot::Tree(kind) => self.tree_mat(kind),
            WindFoliageSlot::Grass => self.grass_blade_mat.clone(),
            WindFoliageSlot::Wildflower => self.wildflower_spray_mat.clone(),
            WindFoliageSlot::Reed => self.reed_mat.clone(),
            WindFoliageSlot::Fern => self.fern_mat.clone(),
            WindFoliageSlot::Bamboo => self.bamboo_spray_mat.clone(),
        }
    }
}

/// M74 Wind-Driven Canopy Sway marker attached to hero Botaniq trees & bamboo groves
/// (rotates gently around ground root pivot with zero vertical displacement!).
#[derive(Component, Clone, Copy)]
pub struct BotaniqWindTree {
    pub base_yaw: f32,
    pub sway_amp: f32,
    pub phase: f32,
}

/// Deterministic fast hash returning `[0.0, 1.0)`.
#[inline]
fn hash01(mut x: u32) -> f32 {
    x ^= x >> 16;
    x = x.wrapping_mul(0x7feb_352d);
    x ^= x >> 15;
    x = x.wrapping_mul(0x846c_a68b);
    x ^= x >> 16;
    (x & 0x00FF_FFFF) as f32 / 16_777_216.0
}

#[derive(Clone, Copy)]
pub(crate) struct ExclusionRect {
    pub(crate) min_x: f32,
    pub(crate) max_x: f32,
    pub(crate) min_z: f32,
    pub(crate) max_z: f32,
}

impl ExclusionRect {
    pub(crate) const fn new(min_x: f32, max_x: f32, min_z: f32, max_z: f32) -> Self {
        Self {
            min_x,
            max_x,
            min_z,
            max_z,
        }
    }

    #[inline]
    pub(crate) fn contains(&self, lx: f32, lz: f32) -> bool {
        lx >= self.min_x && lx <= self.max_x && lz >= self.min_z && lz <= self.max_z
    }
}

/// Minimum horizontal margin (meters) added outside every Qinghe `BuildingDef` footprint for
/// Botaniq meadow tufts, wildflowers & low shrubs so zero foliage pokes through interior floors.
pub(crate) const QINGHE_BUILDING_TUFT_MARGIN_M: f32 = 0.8;

/// Minimum horizontal margin (meters) added outside every Qinghe `BuildingDef` footprint for
/// full-canopy Botaniq weeping willows & bamboo groves so canopies never clip into rooms or roofs.
pub(crate) const QINGHE_BUILDING_TREE_MARGIN_M: f32 = 2.5;

const QINGHE_HERO_LOTUS_REEDS: &[(f32, f32, f32, f32, f32)] = &[
    (-16.5, -0.20, 13.0, 0.95, 0.4),
    (-28.0, -0.20, 18.6, 1.02, 1.7),
    (16.5, -0.20, 13.0, 0.95, 2.5),
    (28.0, -0.20, 18.6, 1.02, 0.9),
    (-42.0, -0.20, 13.2, 1.08, 1.3),
    (42.0, -0.20, 13.2, 1.08, 2.8),
    (15.2, 0.02, 31.2, 0.82, 0.6), // Qixia Scholar Garden Lotus Pond!
    (23.2, 0.02, 36.8, 0.85, 2.1),
    (22.8, 0.02, 30.8, 0.80, 1.4),
];

pub const QINGHE_HERO_WILLOWS: &[(f32, f32, f32, f32)] = &[
    (-36.0, 10.2, 1.12, 0.5),
    (36.0, 10.2, 1.14, 2.1),
    (-46.0, 21.8, 1.18, 1.3),
    (46.0, 21.8, 1.16, 2.8),
    (-52.0, -12.0, 1.22, 0.8),
    (52.0, -12.0, 1.22, 1.9),
];

pub const QINGHE_HERO_BAMBOO_GROVES: &[(f32, f32, f32, f32)] = &[
    (32.5, 34.0, 1.14, 0.6),
    (32.5, 42.5, 1.18, 1.9),
    (-42.0, -26.0, 1.20, 2.5),
    (-48.0, -16.0, 1.18, 0.9),
    (48.0, 32.0, 1.22, 1.4),
];

/// Returns surviving Qinghe Botaniq hero weeping willows and bamboo groves `(x_m, z_m, scale, is_bamboo)`
/// after dynamic building-footprint pruning for Horizon Chase spring-arm camera occlusion (`ODY-V11`).
pub fn qinghe_botaniq_camera_occluders(
    buildings: &[jianghu_world::BuildingDef],
) -> Vec<(f32, f32, f32, bool)> {
    let mut out = Vec::with_capacity(QINGHE_HERO_WILLOWS.len() + QINGHE_HERO_BAMBOO_GROVES.len());
    for &(x, z, sc, _) in QINGHE_HERO_WILLOWS {
        if !point_inside_qinghe_building(buildings, x, z, QINGHE_BUILDING_TREE_MARGIN_M) {
            out.push((x, z, sc, false));
        }
    }
    for &(x, z, sc, _) in QINGHE_HERO_BAMBOO_GROVES {
        if !point_inside_qinghe_building(buildings, x, z, QINGHE_BUILDING_TREE_MARGIN_M) {
            out.push((x, z, sc, true));
        }
    }
    out
}

const QINGHE_HERO_PEONY_SHRUBS: &[(f32, f32, f32, f32)] = &[
    (13.5, 28.5, 0.88, 0.4),
    (25.5, 28.5, 0.88, 1.8),
    (13.5, 40.5, 0.90, 2.6),
    (25.5, 40.5, 0.90, 0.9),
];

/// Builds Qinghe Core Hub Botaniq exclusion rectangles combining Grand Canal, imperial post-road,
/// and EVERY `BuildingDef` in Qinghe (`|x| <= 120 m`, `|z| <= 120 m`) expanded by `margin_m`.
///
/// Wave-13 (`M121`): Retired the redundant legacy `-38..38, -24..44` blanket exclusion box;
/// `filter_qinghe_outer_carpets` enforces exact obstacle + paved-slab (`百工坊巷` & all 18
/// `FloorStyle`s) + `QINGHE_MANICURED_ZONES` separation dynamically!
pub(crate) fn qinghe_flora_exclusion_rects(
    buildings: &[jianghu_world::BuildingDef],
    margin_m: f32,
) -> Vec<ExclusionRect> {
    let pad = margin_m.max(0.0);
    let mut rects = Vec::with_capacity(2 + buildings.len());
    rects.push(ExclusionRect::new(-85.0, 85.0, 10.5, 21.0)); // Grand Canal shipping corridor
    rects.push(ExclusionRect::new(-8.0, 8.0, -68.0, 72.0)); // Main N-S imperial post-road
    for b in buildings {
        let min_x = b.min_x as f32 * 0.001;
        let max_x = b.max_x as f32 * 0.001;
        let min_z = b.min_z as f32 * 0.001;
        let max_z = b.max_z as f32 * 0.001;
        if max_x < -120.0 || min_x > 120.0 || max_z < -120.0 || min_z > 120.0 {
            continue;
        }
        rects.push(ExclusionRect::new(
            min_x - pad,
            max_x + pad,
            min_z - pad,
            max_z + pad,
        ));
    }
    rects
}

/// Returns `true` if world `(x_m, z_m)` falls inside or within `margin_m` of ANY Qinghe building.
#[inline]
pub(crate) fn point_inside_qinghe_building(
    buildings: &[jianghu_world::BuildingDef],
    x_m: f32,
    z_m: f32,
    margin_m: f32,
) -> bool {
    let pad = margin_m.max(0.0);
    buildings.iter().any(|b| {
        let min_x = b.min_x as f32 * 0.001 - pad;
        let max_x = b.max_x as f32 * 0.001 + pad;
        let min_z = b.min_z as f32 * 0.001 - pad;
        let max_z = b.max_z as f32 * 0.001 + pad;
        x_m >= min_x && x_m <= max_x && z_m >= min_z && z_m <= max_z
    })
}

/// Generates Qinghe Core Hub Botaniq meadow grass & wildflower carpets with dynamic exclusion
/// against every `BuildingDef` footprint in `SettlementScene::build_qinghe`.
fn generate_qinghe_botaniq_carpets(
    buildings: &[jianghu_world::BuildingDef],
) -> (Vec<TuftInstance>, Vec<TuftInstance>) {
    let excl = qinghe_flora_exclusion_rects(buildings, QINGHE_BUILDING_TUFT_MARGIN_M);
    scatter_region_meadow_and_understory(
        7300,
        0.0,
        0.0,
        0.0,
        74.0,
        980,
        360,
        &excl,
        &[[0.36, 0.62, 0.28], [0.46, 0.68, 0.30], [0.28, 0.54, 0.26]],
        &[[0.88, 0.58, 0.66], [0.90, 0.78, 0.36], [0.46, 0.74, 0.42]],
        (0.42, 0.96),
    )
}

/// `(local_x_m, local_z_m, tree_kind_u8, scale, yaw_rad)` authored broadleaf placement tuple.
#[cfg(test)]
pub(crate) type MacroTreeSpec = (f32, f32, u8, f32, f32);

/// `((center_x_m, center_z_m), local_tree_specs)` region broadleaf tree table entry.
#[cfg(test)]
pub(crate) type MacroCityTreeTable = ((f32, f32), &'static [MacroTreeSpec]);

/// Minimum horizontal clearance (meters outside outer cutaway masonry walls) between any
/// broadleaf tree, bamboo grove, or shrub and an M102 outer macro-city cutaway interior (`R14–R31`).
pub(crate) const MACRO_INTERIOR_FLORA_MARGIN_M: f32 = 3.2;

/// Minimum horizontal clearance (meters outside outer cutaway masonry walls) for low ground
/// tufts/meadow carpets around an M102 outer macro-city cutaway interior (`R14–R31`).
pub(crate) const MACRO_INTERIOR_TUFT_MARGIN_M: f32 = 1.2;

/// Returns `true` when world position `(x_m, z_m)` falls inside or within `margin_m` of the outer
/// masonry walls of any M102 cutaway room (or its enclosing exterior building footprint) in `region`.
///
/// Always returns `false` for non-macro regions (e.g. `QingheTown`) where `build_macro_city_interior`
/// returns `None`.
#[must_use]
pub(crate) fn flora_blocked_by_macro_interior(
    region: WorldRegionId,
    x_m: f32,
    z_m: f32,
    margin_m: f32,
) -> bool {
    let Some(interior) = jianghu_world::build_macro_city_interior(region) else {
        return false;
    };
    let safe_margin = margin_m.max(0.0);
    let fp_min_x = interior.footprint_min_x_mm as f32 * 0.001 - safe_margin;
    let fp_max_x = interior.footprint_max_x_mm as f32 * 0.001 + safe_margin;
    let fp_min_z = interior.footprint_min_z_mm as f32 * 0.001 - safe_margin;
    let fp_max_z = interior.footprint_max_z_mm as f32 * 0.001 + safe_margin;
    if x_m >= fp_min_x && x_m <= fp_max_x && z_m >= fp_min_z && z_m <= fp_max_z {
        return true;
    }
    let wall_pad = jianghu_world::WALL_THICKNESS_MM as f32 * 0.001 + safe_margin;
    interior.rooms.iter().any(|room| {
        let min_x = room.min_x_mm as f32 * 0.001 - wall_pad;
        let max_x = room.max_x_mm as f32 * 0.001 + wall_pad;
        let min_z = room.min_z_mm as f32 * 0.001 - wall_pad;
        let max_z = room.max_z_mm as f32 * 0.001 + wall_pad;
        x_m >= min_x && x_m <= max_x && z_m >= min_z && z_m <= max_z
    })
}

/// Hero Botaniq GLB archetype placed around outer macro-city biomes (`R14–R31`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum BotaniqGlbKind {
    WeepingWillow,
    BambooGrove,
    LingnanBanyan,
    TaishanPine,
    PeonyShrub,
    LotusReedCluster,
}

/// Deterministic world-space placement of a Botaniq flora GLB in an outer macro region.
#[derive(Clone, Copy, Debug)]
pub(crate) struct BotaniqGlbPlacement {
    pub kind: BotaniqGlbKind,
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub scale: f32,
    pub yaw: f32,
}

/// Authoritative raw Botaniq GLB placement table for all 18 outer macro cities (`R14–R31`).
#[allow(clippy::too_many_lines)]
pub(crate) fn macro_region_botaniq_glb_placements(
    target: WorldRegionId,
) -> Vec<BotaniqGlbPlacement> {
    let mut out = Vec::new();
    let mut push_local =
        |kind: BotaniqGlbKind, cx: f32, y: f32, cz: f32, specs: &[(f32, f32, f32, f32)]| {
            for &(lx, lz, scale, yaw) in specs {
                out.push(BotaniqGlbPlacement {
                    kind,
                    x: cx + lx,
                    y,
                    z: cz + lz,
                    scale,
                    yaw,
                });
            }
        };

    match target {
        WorldRegionId::LinanWestLake => {
            let (cx, cz) = (1_850.0f32, 2_200.0f32);
            use jianghu_world::linan::{
                self as lake,
                grove::{BANK, Growth},
            };
            for tree in BANK {
                let kind = match tree.growth {
                    Growth::WeepingWillow => BotaniqGlbKind::WeepingWillow,
                    Growth::Bamboo => BotaniqGlbKind::BambooGrove,
                    _ => continue,
                };
                out.push(BotaniqGlbPlacement {
                    kind,
                    x: tree.centre.0 as f32 / 1000.0,
                    y: lake::SHORE_Y as f32 / 1000.0 - 0.04,
                    z: tree.centre.1 as f32 / 1000.0,
                    scale: tree.scale_permille as f32 / 1000.0,
                    yaw: tree.yaw_mrad as f32 / 1000.0,
                });
            }
            for &(lx, lz, scale, yaw) in &[
                (-16.0, 23.7, 0.92f32, 0.4f32),
                (22.1, 19.9, 0.95, 1.9),
                (-10.65, -13.90, 0.82, 2.6),
                (10.65, -13.90, 0.80, 0.8),
            ] {
                let Some(floor) = lake::support(
                    lake::X + (lx * 1000.0) as i32,
                    lake::Z + (lz * 1000.0) as i32,
                ) else {
                    continue;
                };
                out.push(BotaniqGlbPlacement {
                    kind: BotaniqGlbKind::PeonyShrub,
                    x: cx + lx,
                    y: floor.y_mm as f32 / 1000.0,
                    z: cz + lz,
                    scale,
                    yaw,
                });
            }
        }
        WorldRegionId::ChengduBrocade => {
            let (cx, cy, cz) = (-3_200.0f32, 3.20f32, 1_650.0f32);
            push_local(
                BotaniqGlbKind::LotusReedCluster,
                cx,
                cy - 0.12,
                cz,
                &[
                    (-30.0, 23.4, 1.08, 0.5),
                    (-4.0, 23.4, 1.05, 1.7),
                    (28.0, 23.4, 1.10, 2.4),
                    (-24.0, 46.6, 1.14, 0.9),
                    (6.0, 46.6, 1.12, 2.1),
                    (34.0, 46.6, 1.15, 1.3),
                ],
            );
            push_local(
                BotaniqGlbKind::BambooGrove,
                cx,
                cy - 0.04,
                cz,
                &[
                    (-42.0, -28.0, 1.24, 0.4),
                    (-26.0, -30.0, 1.28, 1.2),
                    (-10.0, -32.0, 1.30, 2.1),
                    (10.0, -32.0, 1.30, 0.8),
                    (26.0, -30.0, 1.26, 1.9),
                    (42.0, -28.0, 1.24, 2.7),
                    (-40.0, -8.0, 1.22, 0.5),
                    (40.0, -8.0, 1.22, 1.6),
                    (-40.0, 12.0, 1.20, 2.3),
                    (40.0, 12.0, 1.20, 1.1),
                    (-34.0, 52.0, 1.24, 0.7),
                    (0.0, 54.0, 1.26, 1.8),
                    (34.0, 52.0, 1.24, 2.9),
                    (-54.0, -18.0, 1.32, 1.4),
                ],
            );
            push_local(
                BotaniqGlbKind::WeepingWillow,
                cx,
                cy - 0.04,
                cz,
                &[
                    (-38.0, -20.0, 1.18, 0.5),
                    (38.0, -20.0, 1.22, 1.9),
                    (-44.0, 18.0, 1.18, 2.4),
                    (44.0, 18.0, 1.20, 0.8),
                    (-20.0, 51.0, 1.22, 1.3),
                    (22.0, 51.0, 1.22, 2.6),
                ],
            );
            push_local(
                BotaniqGlbKind::PeonyShrub,
                cx,
                cy,
                cz,
                &[
                    (-37.5, 16.0, 0.94, 0.4),
                    (37.5, 16.0, 0.96, 1.8),
                    (-37.5, -16.0, 0.92, 2.5),
                    (37.5, -16.0, 0.90, 1.1),
                ],
            );
        }
        WorldRegionId::DunhuangMogao => {
            let (cx, cy, cz) = (-4_800.0f32, 6.40f32, -2_100.0f32);
            push_local(
                BotaniqGlbKind::LotusReedCluster,
                cx,
                cy - 0.06,
                cz,
                &[
                    (11.5, 4.5, 1.05, 0.4),
                    (14.5, -3.5, 1.08, 1.6),
                    (29.5, -3.0, 1.12, 2.4),
                    (32.0, 6.0, 1.10, 0.9),
                    (22.5, 12.5, 1.06, 2.1),
                    (14.5, 11.8, 1.04, 1.1),
                ],
            );
            push_local(
                BotaniqGlbKind::WeepingWillow,
                cx,
                cy - 0.04,
                cz,
                &[
                    (35.0, 14.0, 1.08, 0.6),
                    (38.0, -4.0, 1.12, 2.1),
                    (-36.0, 16.0, 1.04, 1.2),
                ],
            );
        }
        WorldRegionId::LuoyangLongmen => {
            let (cx, cy, cz) = (-1_450.0f32, 2.80f32, -1_600.0f32);
            push_local(
                BotaniqGlbKind::LotusReedCluster,
                cx,
                cy - 0.14,
                cz,
                &[
                    (-16.0, 5.2, 1.05, 0.5),
                    (16.0, 5.2, 1.08, 1.9),
                    (-28.0, -5.2, 1.12, 2.5),
                    (28.0, -5.2, 1.14, 0.8),
                    (-38.0, 5.4, 1.15, 1.2),
                    (38.0, 5.4, 1.16, 2.7),
                ],
            );
            push_local(
                BotaniqGlbKind::PeonyShrub,
                cx,
                cy,
                cz,
                &[
                    (35.5, 18.5, 0.96, 0.4),
                    (-35.5, 18.5, 0.96, 1.8),
                    (35.5, -13.5, 0.92, 2.6),
                    (-35.5, -13.5, 0.92, 1.0),
                    (-10.5, -10.5, 0.86, 0.7),
                    (10.5, -10.5, 0.88, 2.2),
                ],
            );
            push_local(
                BotaniqGlbKind::WeepingWillow,
                cx,
                cy - 0.04,
                cz,
                &[
                    (-32.0, 12.0, 1.18, 0.4),
                    (32.0, 12.0, 1.20, 2.1),
                    (-42.0, 24.0, 1.26, 1.3),
                    (42.0, 24.0, 1.24, 2.8),
                    (-34.0, -14.0, 1.22, 0.7),
                    (34.0, -14.0, 1.22, 1.9),
                ],
            );
            push_local(
                BotaniqGlbKind::BambooGrove,
                cx,
                cy - 0.04,
                cz,
                &[
                    (-29.0, 28.0, 1.20, 0.6),
                    (29.0, 28.0, 1.22, 1.7),
                    (-46.0, -8.0, 1.26, 2.5),
                    (46.0, -8.0, 1.26, 0.9),
                ],
            );
        }
        WorldRegionId::YangzhouCanal => {
            let (cx, cy, cz) = (2_100.0f32, 1.20f32, 650.0f32);
            push_local(
                BotaniqGlbKind::LotusReedCluster,
                cx,
                cy - 0.12,
                cz,
                &[
                    (-8.4, 12.0, 1.05, 0.4),
                    (8.4, 12.0, 1.08, 1.8),
                    (-8.4, -3.5, 1.04, 2.5),
                    (8.4, -3.5, 1.06, 0.9),
                    (-8.4, 26.5, 1.12, 1.3),
                    (8.4, 26.5, 1.10, 2.7),
                    (-8.4, -26.5, 1.12, 0.6),
                    (8.4, -26.5, 1.10, 2.0),
                ],
            );
            push_local(
                BotaniqGlbKind::WeepingWillow,
                cx,
                cy - 0.04,
                cz,
                &[
                    (-35.0, -24.0, 1.24, 0.4),
                    (-37.0, 0.0, 1.20, 1.6),
                    (-35.0, 24.0, 1.22, 2.8),
                    (35.0, -24.0, 1.22, 0.9),
                    (37.0, 0.0, 1.26, 2.1),
                    (35.0, 24.0, 1.20, 1.3),
                    (-22.0, -45.0, 1.28, 0.7),
                    (22.0, -45.0, 1.28, 2.4),
                    (-24.0, 45.0, 1.26, 1.9),
                    (24.0, 45.0, 1.26, 0.3),
                    (-54.0, -14.0, 1.34, 1.1),
                    (54.0, -14.0, 1.34, 2.6),
                    (-54.0, 16.0, 1.32, 0.5),
                    (54.0, 16.0, 1.32, 2.0),
                ],
            );
            push_local(
                BotaniqGlbKind::BambooGrove,
                cx,
                cy - 0.04,
                cz,
                &[
                    (-42.0, -34.0, 1.22, 0.5),
                    (-44.0, 12.0, 1.24, 1.8),
                    (42.0, -34.0, 1.22, 2.3),
                    (44.0, 12.0, 1.24, 0.7),
                    (-34.0, 38.0, 1.20, 1.5),
                    (34.0, 38.0, 1.20, 2.9),
                    (-44.0, -10.0, 1.18, 0.2),
                    (44.0, -10.0, 1.18, 1.6),
                ],
            );
            push_local(
                BotaniqGlbKind::PeonyShrub,
                cx,
                cy,
                cz,
                &[
                    (-29.0, 16.0, 0.92, 0.4),
                    (-29.0, -8.0, 0.90, 1.9),
                    (29.0, 16.0, 0.94, 2.5),
                    (29.0, -8.0, 0.92, 0.8),
                    (-24.0, 34.0, 0.96, 1.3),
                    (24.0, 34.0, 0.96, 2.7),
                ],
            );
        }
        WorldRegionId::YanyunPass => {
            let (cx, cy, cz) = (-650.0f32, 9.80f32, -3_900.0f32);
            push_local(
                BotaniqGlbKind::TaishanPine,
                cx,
                cy - 0.04,
                cz,
                &[
                    (-38.0, -24.0, 1.24, 0.4),
                    (38.0, -24.0, 1.26, 2.2),
                    (-46.0, -4.0, 1.20, 1.5),
                    (46.0, -4.0, 1.22, 2.8),
                    (-36.0, 30.0, 1.18, 0.8),
                    (36.0, 30.0, 1.18, 1.9),
                    (-22.0, -34.0, 1.30, 0.3),
                    (22.0, -34.0, 1.30, 2.5),
                    (-54.0, 16.0, 1.26, 1.1),
                    (54.0, 16.0, 1.26, 2.9),
                ],
            );
        }
        WorldRegionId::GuangzhouFanfang => {
            let (cx, cy, cz) = (1_600.0f32, 0.80f32, 4_600.0f32);
            push_local(
                BotaniqGlbKind::LingnanBanyan,
                cx,
                cy - 0.04,
                cz,
                &[
                    (-38.0, -14.0, 1.24, 0.4),
                    (-34.0, -28.0, 1.32, 1.7),
                    (-8.0, -32.0, 1.36, 2.5),
                    (16.0, -30.0, 1.34, 0.9),
                    (38.0, -18.0, 1.26, 2.1),
                    (42.0, -2.0, 1.20, 1.2),
                    (-46.0, -2.0, 1.22, 2.8),
                    (-22.0, -46.0, 1.42, 0.6),
                    (6.0, -48.0, 1.44, 1.8),
                    (34.0, -44.0, 1.38, 2.9),
                ],
            );
            push_local(
                BotaniqGlbKind::BambooGrove,
                cx,
                cy - 0.04,
                cz,
                &[
                    (-28.0, -25.0, 1.22, 0.5),
                    (28.0, -25.0, 1.24, 1.9),
                    (44.0, -28.0, 1.28, 2.6),
                    (-48.0, -26.0, 1.26, 1.1),
                    (2.0, -34.0, 1.22, 0.8),
                    (-16.0, -34.0, 1.20, 2.2),
                ],
            );
            push_local(
                BotaniqGlbKind::PeonyShrub,
                cx,
                cy,
                cz,
                &[
                    (-26.0, -9.0, 0.94, 0.4),
                    (27.0, -10.0, 0.96, 1.7),
                    (-10.0, -21.0, 0.92, 2.4),
                    (18.0, -21.0, 0.94, 0.9),
                    (33.0, 1.0, 0.90, 2.1),
                    (-31.0, 1.0, 0.90, 1.2),
                ],
            );
            push_local(
                BotaniqGlbKind::LotusReedCluster,
                cx,
                cy - 0.10,
                cz,
                &[
                    (-38.0, 5.2, 1.14, 0.6),
                    (-52.0, 5.5, 1.18, 2.0),
                    (38.0, 5.2, 1.14, 1.3),
                    (52.0, 5.5, 1.18, 2.7),
                ],
            );
        }
        WorldRegionId::TaishanAscent => {
            let (cx, cy, cz) = (3_400.0f32, 18.50f32, -1_500.0f32);
            push_local(
                BotaniqGlbKind::TaishanPine,
                cx,
                cy - 0.04,
                cz,
                &[
                    (-19.0, 8.0, 1.16, 0.4),
                    (19.0, 8.0, 1.16, 2.7),
                    (-34.0, -14.0, 1.28, 1.1),
                    (34.0, -14.0, 1.28, 2.1),
                    (-36.0, -34.0, 1.34, 0.6),
                    (36.0, -34.0, 1.34, 2.5),
                    (-16.0, -40.0, 1.36, 1.5),
                    (18.0, -40.0, 1.36, 2.9),
                    (-32.0, 24.0, 1.22, 0.8),
                    (32.0, 24.0, 1.22, 2.2),
                    (-48.0, 4.0, 1.30, 1.3),
                    (48.0, 4.0, 1.30, 2.8),
                ],
            );
            push_local(
                BotaniqGlbKind::PeonyShrub,
                cx,
                cy,
                cz,
                &[
                    (-29.5, 14.5, 0.92, 0.4),
                    (29.5, 14.5, 0.92, 1.9),
                    (-33.5, -20.0, 0.94, 2.4),
                    (33.5, -20.0, 0.94, 0.9),
                    (-16.0, -37.5, 0.90, 1.5),
                    (16.0, -37.5, 0.90, 2.8),
                ],
            );
            push_local(
                BotaniqGlbKind::BambooGrove,
                cx,
                cy - 0.04,
                cz,
                &[
                    (-38.0, 16.0, 1.12, 0.5),
                    (38.0, 16.0, 1.12, 2.1),
                    (-28.0, -38.0, 1.18, 1.4),
                    (28.0, -38.0, 1.18, 2.6),
                ],
            );
        }
        WorldRegionId::HengshanYuelu => {
            let (cx, cy, cz) = (-400.0f32, 11.40f32, 3_500.0f32);
            push_local(
                BotaniqGlbKind::BambooGrove,
                cx,
                cy - 0.04,
                cz,
                &[
                    (-28.0, 16.0, 1.18, 0.4),
                    (28.0, 16.0, 1.18, 2.2),
                    (-30.0, -14.0, 1.24, 1.1),
                    (30.0, -14.0, 1.24, 2.6),
                ],
            );
            push_local(
                BotaniqGlbKind::PeonyShrub,
                cx,
                cy,
                cz,
                &[
                    (-11.5, 8.2, 0.92, 0.5),
                    (11.5, 8.2, 0.92, 1.8),
                    (-12.5, -5.5, 0.96, 2.5),
                    (12.5, -5.5, 0.96, 0.9),
                ],
            );
        }
        WorldRegionId::JianmenPass => {
            let (cx, cy, cz) = (-3_600.0f32, 14.80f32, -200.0f32);
            push_local(
                BotaniqGlbKind::TaishanPine,
                cx,
                cy - 0.04,
                cz,
                &[
                    (-18.5, 12.0, 1.20, 0.6),
                    (18.5, 12.0, 1.20, 2.4),
                    (-19.0, -18.0, 1.26, 1.3),
                    (19.0, -18.0, 1.26, 2.8),
                ],
            );
        }
        WorldRegionId::BaidiThreeGorges => {
            let (cx, cy, cz) = (-1_850.0f32, 6.20f32, 2_650.0f32);
            push_local(
                BotaniqGlbKind::BambooGrove,
                cx,
                cy - 0.04,
                cz,
                &[
                    (-28.0, 4.0, 1.18, 0.5),
                    (28.0, 4.0, 1.18, 2.3),
                    (-26.0, -18.0, 1.22, 1.2),
                    (26.0, -18.0, 1.22, 2.7),
                ],
            );
            push_local(
                BotaniqGlbKind::LotusReedCluster,
                cx,
                cy + 0.06,
                cz,
                &[(-22.0, 14.0, 1.04, 0.4), (22.0, 14.0, 1.04, 2.1)],
            );
        }
        WorldRegionId::JingdezhenKiln => {
            let (cx, cy, cz) = (3_600.0f32, 4.60f32, 2_400.0f32);
            push_local(
                BotaniqGlbKind::BambooGrove,
                cx,
                cy - 0.04,
                cz,
                &[
                    (-28.0, 8.0, 1.18, 0.5),
                    (28.0, 8.0, 1.18, 2.3),
                    (-26.0, -18.0, 1.22, 1.1),
                    (26.0, -18.0, 1.22, 2.6),
                ],
            );
            push_local(
                BotaniqGlbKind::LotusReedCluster,
                cx,
                cy + 0.06,
                cz,
                &[(-24.0, 25.0, 1.04, 0.4), (24.0, 25.0, 1.04, 2.1)],
            );
        }
        WorldRegionId::WuchangYellowCrane => {
            let (cx, cy, cz) = (-400.0f32, 8.40f32, 1_750.0f32);
            push_local(
                BotaniqGlbKind::BambooGrove,
                cx,
                cy - 0.04,
                cz,
                &[
                    (-28.0, 4.0, 1.18, 0.4),
                    (28.0, 4.0, 1.18, 2.2),
                    (-24.0, -22.0, 1.24, 1.0),
                    (24.0, -22.0, 1.24, 2.5),
                ],
            );
            push_local(
                BotaniqGlbKind::LotusReedCluster,
                cx,
                cy + 0.06,
                cz,
                &[(-24.0, 17.5, 1.04, 0.6), (24.0, 17.5, 1.04, 2.0)],
            );
        }
        WorldRegionId::LushanWhiteDeer => {
            let (cx, cy, cz) = (3_400.0f32, 12.60f32, 4_200.0f32);
            push_local(
                BotaniqGlbKind::TaishanPine,
                cx,
                cy - 0.04,
                cz,
                &[
                    (-28.0, 12.0, 1.20, 0.5),
                    (28.0, 12.0, 1.20, 2.2),
                    (-28.0, -14.0, 1.24, 1.1),
                    (28.0, -14.0, 1.24, 2.6),
                ],
            );
            push_local(
                BotaniqGlbKind::PeonyShrub,
                cx,
                cy,
                cz,
                &[
                    (-12.0, 8.5, 0.92, 0.5),
                    (12.0, 8.5, 0.92, 1.8),
                    (-12.5, -6.0, 0.96, 2.5),
                    (12.5, -6.0, 0.96, 0.9),
                ],
            );
        }
        WorldRegionId::BianheCanalLock => {
            let (cx, cy, cz) = (1_450.0f32, 2.40f32, -1_600.0f32);
            push_local(
                BotaniqGlbKind::LotusReedCluster,
                cx,
                cy + 0.06,
                cz,
                &[(-24.0, -13.0, 1.06, 0.5), (24.0, -13.0, 1.06, 2.1)],
            );
            push_local(
                BotaniqGlbKind::BambooGrove,
                cx,
                cy - 0.04,
                cz,
                &[(-28.0, 14.0, 1.18, 0.4), (28.0, 14.0, 1.18, 2.2)],
            );
        }
        WorldRegionId::CangzhouSaltGranary => {
            let (cx, cy, cz) = (1_550.0f32, 3.20f32, -3_750.0f32);
            push_local(
                BotaniqGlbKind::LotusReedCluster,
                cx,
                cy + 0.06,
                cz,
                &[(-24.0, -14.0, 1.04, 0.6), (24.0, -14.0, 1.04, 2.0)],
            );
            push_local(
                BotaniqGlbKind::TaishanPine,
                cx,
                cy - 0.04,
                cz,
                &[(-28.0, 14.0, 1.20, 0.5), (28.0, 14.0, 1.20, 2.3)],
            );
        }
        WorldRegionId::LuzhouTeaPost => {
            let (cx, cy, cz) = (4_100.0f32, 5.40f32, 500.0f32);
            push_local(
                BotaniqGlbKind::TaishanPine,
                cx,
                cy - 0.04,
                cz,
                &[
                    (-28.0, 12.0, 1.20, 0.5),
                    (28.0, 12.0, 1.20, 2.2),
                    (-28.0, -14.0, 1.24, 1.1),
                    (28.0, -14.0, 1.24, 2.6),
                ],
            );
            push_local(
                BotaniqGlbKind::PeonyShrub,
                cx,
                cy,
                cz,
                &[
                    (-12.0, 8.5, 0.92, 0.5),
                    (12.0, 8.5, 0.92, 1.8),
                    (-12.5, -6.5, 0.96, 2.5),
                    (12.5, -6.5, 0.96, 0.9),
                ],
            );
        }
        WorldRegionId::ZigongSaltWell => {
            let (cx, cy, cz) = (-3_400.0f32, 7.60f32, 3_600.0f32);
            push_local(
                BotaniqGlbKind::BambooGrove,
                cx,
                cy - 0.04,
                cz,
                &[
                    (-26.0, 10.0, 1.26, 0.4),
                    (26.0, 10.0, 1.26, 2.1),
                    (-26.0, -14.0, 1.30, 1.0),
                    (26.0, -14.0, 1.30, 2.5),
                    (-16.0, -24.0, 1.24, 0.8),
                    (16.0, -24.0, 1.24, 1.9),
                ],
            );
            push_local(
                BotaniqGlbKind::PeonyShrub,
                cx,
                cy,
                cz,
                &[(-12.5, 8.5, 0.92, 0.6), (12.5, 8.5, 0.92, 1.9)],
            );
        }
        _ => {}
    }

    out
}

/// Vertical lift (m) seating bare-plaza outer-city trees, bamboo groves & shrubs cleanly inside
/// the recessed dark loam soil bed (`base + 0.26 m`) of dressed-granite tree-well planters (`M121`).
pub const TREE_WELL_ROOT_LIFT_M: f32 = 0.24;
/// Minimum soil inset margin (m) between a Botaniq GLB's scaled base radius (`y <= 0.50 m`) and
/// the inner face of a dressed-granite tree-well curb so roots/culms never clip granite curbs.
pub const TREE_WELL_INNER_INSET_M: f32 = 0.22;

/// Measured unscaled base vertex radius (m, `y <= 0.50 m`) of each Botaniq GLB archetype so
/// plaza tree-well inner half-extents strictly clear every trunk, root buttress, and bamboo culm.
#[inline]
#[must_use]
pub const fn botaniq_glb_base_radius_m(kind: BotaniqGlbKind) -> f32 {
    match kind {
        BotaniqGlbKind::WeepingWillow => 0.94,
        BotaniqGlbKind::BambooGrove => 1.01,
        BotaniqGlbKind::TaishanPine => 1.06,
        BotaniqGlbKind::PeonyShrub => 1.19,
        BotaniqGlbKind::LingnanBanyan => 2.74,
        BotaniqGlbKind::LotusReedCluster => 0.0,
    }
}

/// Dressed-granite tree-well specification for any non-aquatic outer-city Botaniq flora specimen
/// standing inside a paved stone plaza `ExclusionRect` (`M121` W13-3).
#[derive(Clone, Copy, Debug)]
pub(crate) struct PlazaTreeWellSpec {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub half_w: f32,
    pub half_d: f32,
}

/// Authoritative world-space center `(cx, cy, cz)` for each of the 18 outer macro cities (`R14–R31`).
#[must_use]
pub(crate) fn outer_macro_city_center(target: WorldRegionId) -> Option<(f32, f32, f32)> {
    match target {
        WorldRegionId::LinanWestLake => Some((1_850.0, 1.50, 2_200.0)),
        WorldRegionId::ChengduBrocade => Some((-3_200.0, 3.20, 1_650.0)),
        WorldRegionId::DunhuangMogao => Some((-4_800.0, 6.40, -2_100.0)),
        WorldRegionId::LuoyangLongmen => Some((-1_450.0, 2.80, -1_600.0)),
        WorldRegionId::YangzhouCanal => Some((2_100.0, 1.20, 650.0)),
        WorldRegionId::YanyunPass => Some((-650.0, 9.80, -3_900.0)),
        WorldRegionId::GuangzhouFanfang => Some((1_600.0, 0.80, 4_600.0)),
        WorldRegionId::TaishanAscent => Some((3_400.0, 18.50, -1_500.0)),
        WorldRegionId::HengshanYuelu => Some((-400.0, 11.40, 3_500.0)),
        WorldRegionId::JianmenPass => Some((-3_600.0, 14.80, -200.0)),
        WorldRegionId::BaidiThreeGorges => Some((-1_850.0, 6.20, 2_650.0)),
        WorldRegionId::JingdezhenKiln => Some((3_600.0, 4.60, 2_400.0)),
        WorldRegionId::WuchangYellowCrane => Some((-400.0, 8.40, 1_750.0)),
        WorldRegionId::LushanWhiteDeer => Some((3_400.0, 12.60, 4_200.0)),
        WorldRegionId::BianheCanalLock => Some((1_450.0, 2.40, -1_600.0)),
        WorldRegionId::CangzhouSaltGranary => Some((1_550.0, 3.20, -3_750.0)),
        WorldRegionId::LuzhouTeaPost => Some((4_100.0, 5.40, 500.0)),
        WorldRegionId::ZigongSaltWell => Some((-3_400.0, 7.60, 3_600.0)),
        _ => None,
    }
}

/// Authoritative hard-paved stone plaza `ExclusionRect`s (local offsets relative to
/// `outer_macro_city_center`, strictly excluding open rivers/lakes!) across ALL 18 outer macro
/// cities (`R14–R31`). Used to automatically wrap bare-plaza trees/bamboo/shrubs in flush-joint
/// dressed-granite tree-well planters (`tour_17.png`, `tour_13.png`).
#[must_use]
pub(crate) fn outer_macro_plaza_rects(target: WorldRegionId) -> &'static [ExclusionRect] {
    const LINAN: &[ExclusionRect] = &[
        ExclusionRect::new(-74.0, 74.0, 7.0, 17.0), // Paved Su Causeway
        ExclusionRect::new(-18.0, 18.0, -28.0, -10.0), // Leifeng Pagoda stone terrace
    ];
    const CHENGDU: &[ExclusionRect] = &[ExclusionRect::new(-36.5, 36.5, -23.5, 22.0)];
    const DUNHUANG: &[ExclusionRect] = &[ExclusionRect::new(-28.0, 20.0, -22.0, 26.0)];
    const LUOYANG: &[ExclusionRect] = &[
        ExclusionRect::new(-34.5, 34.5, -26.5, -5.8),
        ExclusionRect::new(-34.5, 34.5, 5.8, 31.5),
    ];
    const YANGZHOU: &[ExclusionRect] = &[
        ExclusionRect::new(-32.5, -9.2, -39.0, 39.0),
        ExclusionRect::new(9.2, 32.5, -39.0, 39.0),
    ];
    const YANYUN: &[ExclusionRect] = &[ExclusionRect::new(-30.0, 30.0, -19.0, 27.0)];
    const GUANGZHOU: &[ExclusionRect] = &[ExclusionRect::new(-32.0, 34.0, -22.0, 4.0)];
    const TAISHAN: &[ExclusionRect] = &[
        ExclusionRect::new(-32.5, 32.5, -36.5, -2.0),
        ExclusionRect::new(-28.5, 28.5, -2.0, 30.5),
    ];
    const HENGSHAN: &[ExclusionRect] = &[ExclusionRect::new(-28.0, 28.0, -30.0, 26.0)];
    const JIANMEN: &[ExclusionRect] = &[ExclusionRect::new(-22.0, 22.0, -38.0, 38.0)];
    const BAIDI: &[ExclusionRect] = &[ExclusionRect::new(-30.0, 30.0, -28.0, 10.0)];
    const JINGDEZHEN: &[ExclusionRect] = &[ExclusionRect::new(-38.0, 38.0, -30.0, 22.5)];
    const WUCHANG: &[ExclusionRect] = &[ExclusionRect::new(-39.0, 39.0, -30.0, 15.0)];
    const LUSHAN: &[ExclusionRect] = &[ExclusionRect::new(-35.0, 35.0, -32.0, 32.0)];
    const BIANHE: &[ExclusionRect] = &[ExclusionRect::new(-40.0, 40.0, -9.5, 34.0)];
    const CANGZHOU: &[ExclusionRect] = &[ExclusionRect::new(-40.0, 40.0, -10.5, 34.0)];
    const LUZHOU: &[ExclusionRect] = &[ExclusionRect::new(-38.0, 38.0, -32.0, 32.0)];
    const ZIGONG: &[ExclusionRect] = &[ExclusionRect::new(-38.0, 38.0, -32.0, 32.0)];
    match target {
        WorldRegionId::LinanWestLake => LINAN,
        WorldRegionId::ChengduBrocade => CHENGDU,
        WorldRegionId::DunhuangMogao => DUNHUANG,
        WorldRegionId::LuoyangLongmen => LUOYANG,
        WorldRegionId::YangzhouCanal => YANGZHOU,
        WorldRegionId::YanyunPass => YANYUN,
        WorldRegionId::GuangzhouFanfang => GUANGZHOU,
        WorldRegionId::TaishanAscent => TAISHAN,
        WorldRegionId::HengshanYuelu => HENGSHAN,
        WorldRegionId::JianmenPass => JIANMEN,
        WorldRegionId::BaidiThreeGorges => BAIDI,
        WorldRegionId::JingdezhenKiln => JINGDEZHEN,
        WorldRegionId::WuchangYellowCrane => WUCHANG,
        WorldRegionId::LushanWhiteDeer => LUSHAN,
        WorldRegionId::BianheCanalLock => BIANHE,
        WorldRegionId::CangzhouSaltGranary => CANGZHOU,
        WorldRegionId::LuzhouTeaPost => LUZHOU,
        WorldRegionId::ZigongSaltWell => ZIGONG,
        _ => &[],
    }
}

/// Returns `true` when world `(wx, wz)` lies inside one of `target`'s hard-paved stone plazas.
#[inline]
#[must_use]
pub(crate) fn is_on_outer_macro_plaza(target: WorldRegionId, wx: f32, wz: f32) -> bool {
    let Some((cx, _, cz)) = outer_macro_city_center(target) else {
        return false;
    };
    let lx = wx - cx;
    let lz = wz - cz;
    outer_macro_plaza_rects(target)
        .iter()
        .any(|r| r.contains(lx, lz))
}

/// Returns dressed-granite tree-well planter specs for EVERY non-aquatic Botaniq GLB placement in
/// `active_macro_region_botaniq_glb_placements(target)` that stands inside a paved stone plaza.
#[must_use]
pub(crate) fn outer_macro_plaza_tree_wells(target: WorldRegionId) -> Vec<PlazaTreeWellSpec> {
    let Some((_, cy, _)) = outer_macro_city_center(target) else {
        return Vec::new();
    };
    active_macro_region_botaniq_glb_placements(target)
        .into_iter()
        .filter(|p| {
            p.kind != BotaniqGlbKind::LotusReedCluster && is_on_outer_macro_plaza(target, p.x, p.z)
        })
        .map(|p| {
            let half_ext = botaniq_glb_base_radius_m(p.kind) * p.scale
                + crate::macro_streaming::macro_interior_render::TREE_WELL_CURB_THICKNESS_M
                + TREE_WELL_INNER_INSET_M;
            PlazaTreeWellSpec {
                x: p.x,
                y: if target == WorldRegionId::LinanWestLake {
                    p.y.max(cy)
                } else {
                    cy
                },
                z: p.z,
                half_w: half_ext,
                half_d: half_ext,
            }
        })
        .collect()
}

/// Active Botaniq GLB placements for `target` after enforcing M102 cutaway interior clearance.
pub(crate) fn active_macro_region_botaniq_glb_placements(
    target: WorldRegionId,
) -> Vec<BotaniqGlbPlacement> {
    macro_region_botaniq_glb_placements(target)
        .into_iter()
        .filter(|p| {
            !flora_blocked_by_macro_interior(target, p.x, p.z, MACRO_INTERIOR_FLORA_MARGIN_M)
        })
        .collect()
}

#[derive(Clone, Copy)]
struct TuftInstance {
    pos: Vec3,
    w: f32,
    h: f32,
    yaw: f32,
    color: [f32; 4],
}

fn filter_tufts_for_macro_interior(
    region: WorldRegionId,
    tufts: &[TuftInstance],
) -> Vec<TuftInstance> {
    tufts
        .iter()
        .copied()
        .filter(|t| {
            !flora_blocked_by_macro_interior(region, t.pos.x, t.pos.z, MACRO_INTERIOR_TUFT_MARGIN_M)
        })
        .collect()
}

fn spawn_batched_carpet(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    mat: Handle<BotaniqWindMaterial>,
    tufts: &[TuftInstance],
    scope: Option<WorldRegionId>,
) {
    let filtered_owned;
    let active_tufts = if let Some(reg) = scope {
        filtered_owned = filter_tufts_for_macro_interior(reg, tufts);
        filtered_owned.as_slice()
    } else {
        tufts
    };
    if active_tufts.is_empty() {
        return;
    }
    // Lift legacy dark-green TuftInstance RGB (`0.54 + 0.46 * c`) for pre-painted W12-A botanical
    // cards so all 18 outer macro cities stay lush sunlit green while keeping regional hue shifts.
    let lift = |c: f32| (0.54 + 0.46 * c).clamp(0.54, 1.0);
    let curved: Vec<grass_lawn::CurvedBladeTuft> = active_tufts
        .iter()
        .map(|t| {
            let tip = [lift(t.color[0]), lift(t.color[1]), lift(t.color[2])];
            grass_lawn::CurvedBladeTuft {
                pos: t.pos,
                width: t.w,
                height: t.h,
                yaw: t.yaw,
                lean: 0.17,
                tip_color: tip,
                terrain_tint: [tip[0] * 0.72, tip[1] * 0.74, tip[2] * 0.70],
            }
        })
        .collect();
    let _ = grass_lawn::spawn_curved_grass_batch(commands, meshes, mat, &curved, scope);
}

/// Generates deterministic dense non-clipping meadow grass & fern/wildflower scatter around `(cx, cy, cz)`.
/// For outer macro cities (`|cx| > 240 || |cz| > 240`), samples REAL continental terrain slope
/// height (`sample_continent_ground_height_m`) instead of flat `cy - 0.04`!
#[allow(clippy::too_many_arguments)]
fn scatter_region_meadow_and_understory(
    seed_base: u32,
    cx: f32,
    cy: f32,
    cz: f32,
    half_span_m: f32,
    grass_target: usize,
    flower_target: usize,
    exclusions: &[ExclusionRect],
    grass_palette: &[[f32; 3]],
    flower_palette: &[[f32; 3]],
    grass_h_range: (f32, f32),
) -> (Vec<TuftInstance>, Vec<TuftInstance>) {
    let mut grass = Vec::with_capacity(grass_target);
    let mut flowers = Vec::with_capacity(flower_target);
    let is_outer_macro = cx.abs() > 240.0 || cz.abs() > 240.0;
    let sample_ground_y = |wx: f32, wz: f32, default_y: f32| -> Option<f32> {
        if !is_outer_macro {
            return Some(default_y);
        }
        if jianghu_world::sample_imperial_road(wx, wz).0 < grass_lawn::HIGHWAY_SHOULDER_CLEARANCE_M
        {
            return None;
        }
        let y = jianghu_world::sample_continent_ground_height_m(42, wx, wz);
        if y <= GEO_RIVER_WATER_Y_M + 0.10 {
            return None;
        }
        let yx = jianghu_world::sample_continent_ground_height_m(42, wx + 0.9, wz);
        let yz = jianghu_world::sample_continent_ground_height_m(42, wx, wz + 0.9);
        let slope_tan = ((yx - y) / 0.9).hypot((yz - y) / 0.9);
        if slope_tan > 0.78 {
            return None;
        }
        Some(y)
    };

    let mut attempt = 0u32;
    while grass.len() < grass_target && attempt < (grass_target as u32) * 8 {
        attempt += 1;
        let h1 = hash01(seed_base.wrapping_add(attempt.wrapping_mul(3)));
        let h2 = hash01(seed_base.wrapping_add(attempt.wrapping_mul(3) + 1));
        let h3 = hash01(seed_base.wrapping_add(attempt.wrapping_mul(3) + 2));
        let lx = (h1 * 2.0 - 1.0) * half_span_m;
        let lz = (h2 * 2.0 - 1.0) * half_span_m;
        if exclusions.iter().any(|r| r.contains(lx, lz)) {
            continue;
        }
        let wx = cx + lx;
        let wz = cz + lz;
        let Some(wy) = sample_ground_y(wx, wz, cy) else {
            continue;
        };
        let pal = grass_palette[(attempt as usize) % grass_palette.len()];
        let v_var = 0.86 + h3 * 0.28;
        let w = 0.82 + hash01(seed_base ^ (attempt * 17)) * 0.76;
        let h = grass_h_range.0
            + hash01(seed_base ^ (attempt * 29)) * (grass_h_range.1 - grass_h_range.0);
        grass.push(TuftInstance {
            pos: Vec3::new(wx, wy, wz),
            w,
            h,
            yaw: h3 * TAU,
            color: [
                (pal[0] * v_var).min(1.0),
                (pal[1] * v_var).min(1.0),
                (pal[2] * v_var).min(1.0),
                1.0,
            ],
        });
    }

    let mut f_att = 0u32;
    let f_seed = seed_base ^ 0x464C_5752;
    while flowers.len() < flower_target && f_att < (flower_target as u32) * 9 {
        f_att += 1;
        let h1 = hash01(f_seed.wrapping_add(f_att.wrapping_mul(5)));
        let h2 = hash01(f_seed.wrapping_add(f_att.wrapping_mul(5) + 1));
        let h3 = hash01(f_seed.wrapping_add(f_att.wrapping_mul(5) + 2));
        let lx = (h1 * 2.0 - 1.0) * (half_span_m * 0.88);
        let lz = (h2 * 2.0 - 1.0) * (half_span_m * 0.88);
        if exclusions.iter().any(|r| r.contains(lx, lz)) {
            continue;
        }
        let wx = cx + lx;
        let wz = cz + lz;
        let Some(wy) = sample_ground_y(wx, wz, cy) else {
            continue;
        };
        let pal = flower_palette[(f_att as usize) % flower_palette.len()];
        let v_var = 0.90 + h3 * 0.22;
        flowers.push(TuftInstance {
            pos: Vec3::new(wx, wy, wz),
            w: 0.62 + h3 * 0.48,
            h: 0.44 + hash01(f_seed ^ (f_att * 31)) * 0.42,
            yaw: h3 * TAU,
            color: [
                (pal[0] * v_var).min(1.0),
                (pal[1] * v_var).min(1.0),
                (pal[2] * v_var).min(1.0),
                1.0,
            ],
        });
    }

    (grass, flowers)
}

/// Spawns a complete 5-stratum Botaniq botanical ecosystem for a dynamically streamed macro-region (`R14–R21`).
/// Called directly by `MacroRegionStreamer` when spawning a region so LRU eviction cleans every entity!
#[allow(clippy::too_many_lines)]
pub fn spawn_macro_region_botaniq_ecosystem(
    target: WorldRegionId,
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    wind_materials: &mut Assets<BotaniqWindMaterial>,
    tex: &ProceduralTextures,
) {
    let make_card_mat = |wind_materials: &mut Assets<BotaniqWindMaterial>,
                         albedo: &Handle<Image>,
                         normal: &Handle<Image>,
                         rough: f32,
                         bend_scale: f32,
                         flower_preserve: f32| {
        wind_materials.add(BotaniqWindMaterial {
            base: StandardMaterial {
                base_color: Color::WHITE,
                base_color_texture: Some(albedo.clone()),
                normal_map_texture: Some(normal.clone()),
                perceptual_roughness: rough,
                reflectance: 0.24,
                diffuse_transmission: 0.42,
                alpha_mode: AlphaMode::Mask(grass_lawn::GRASS_ALPHA_CUTOFF),
                double_sided: true,
                cull_mode: None,
                ..default()
            },
            extension: BotaniqWindExt {
                wind_cfg: BotaniqWindParams {
                    wind_params: Vec4::new(0.0, 0.30, 0.84, 0.54),
                    season_params: Vec4::new(0.0, 0.0, bend_scale, flower_preserve),
                },
            },
        })
    };

    let meadow_mat = make_card_mat(
        wind_materials,
        &tex.botaniq_grass_blades_albedo,
        &tex.botaniq_grass_blades_normal,
        0.84,
        1.00,
        0.15,
    );
    let understory_mat = make_card_mat(
        wind_materials,
        &tex.botaniq_wildflower_spray_albedo,
        &tex.botaniq_wildflower_spray_normal,
        0.78,
        0.85,
        0.92,
    );
    let reed_mat = make_card_mat(
        wind_materials,
        &tex.botaniq_grass_blades_albedo,
        &tex.botaniq_grass_blades_normal,
        0.80,
        1.42,
        0.20,
    );

    let spawn_glb = |commands: &mut Commands,
                     glb: &Handle<WorldAsset>,
                     x: f32,
                     y: f32,
                     z: f32,
                     scale: f32,
                     yaw: f32,
                     is_understory_shrub: bool| {
        if flora_blocked_by_macro_interior(target, x, z, MACRO_INTERIOR_FLORA_MARGIN_M) {
            return;
        }
        let sway_amp = if glb.id() == tex.glb_m73_botaniq_bamboo_grove.id() {
            0.036
        } else if glb.id() == tex.glb_m73_botaniq_weeping_willow.id()
            || glb.id() == tex.glb_m120_song_maple.id()
            || glb.id() == tex.glb_m120_golden_ginkgo.id()
            || glb.id() == tex.glb_m120_peach_blossom.id()
        {
            0.024
        } else if glb.id() == tex.glb_m73_botaniq_taishan_pine.id()
            || glb.id() == tex.glb_m73_botaniq_lingnan_banyan.id()
        {
            0.018
        } else {
            0.0
        };
        let mut ent = commands.spawn((
            OverworldGroundSlab,
            RegionEntityScope(target),
            WorldAssetRoot(glb.clone()),
            Transform::from_xyz(x, y, z)
                .with_rotation(Quat::from_rotation_y(yaw))
                .with_scale(Vec3::splat(scale)),
        ));
        if is_understory_shrub {
            ent.insert((NotShadowCaster, grass_lawn::shrub_visibility_range()));
        }
        if sway_amp > 0.0 {
            ent.insert(BotaniqWindTree {
                base_yaw: yaw,
                sway_amp,
                phase: x * 0.17 + z * 0.13,
            });
        }
    };

    match target {
        // =====================================================================
        // R14: `临安西湖 · 雷峰苏堤` — Jiangnan Weeping Willows, Bamboo Groves & Blooming Lotus!
        // =====================================================================
        WorldRegionId::LinanWestLake => {
            let (cx, cy, cz) = (1_850.0f32, 1.50f32, 2_200.0f32);
            let excl = [
                ExclusionRect::new(-57.0, 57.0, -44.0, 32.0), // West Lake open water + Leifeng pad
                ExclusionRect::new(-74.0, 74.0, 7.0, 17.0),   // Paved Su Causeway
                ExclusionRect::new(-96.0, -50.0, -86.0, -40.0), // west court
            ];
            let (grass, flowers) = scatter_region_meadow_and_understory(
                7314,
                cx,
                cy,
                cz,
                84.0,
                880,
                340,
                &excl,
                &[[0.36, 0.62, 0.28], [0.46, 0.68, 0.30], [0.28, 0.54, 0.26]],
                &[[0.88, 0.56, 0.68], [0.84, 0.74, 0.34], [0.48, 0.74, 0.40]],
                (0.42, 0.96),
            );
            spawn_batched_carpet(commands, meshes, meadow_mat, &grass, Some(target));
            spawn_batched_carpet(commands, meshes, understory_mat, &flowers, Some(target));

            // Dense shoreline cattail reeds & aquatic lotus pads ringing West Lake!
            let mut reeds = Vec::with_capacity(430);
            for i in 0..180usize {
                let t = i as f32 / 180.0;
                let (lx, lz) = if i < 90 {
                    (
                        -52.0 + (i as f32 / 90.0) * 104.0,
                        -41.5 + hash01(i as u32 + 9) * 3.0,
                    )
                } else {
                    let s = if i % 2 == 0 { -52.5 } else { 52.5 };
                    (
                        s + hash01(i as u32 + 19) * 2.6 - 1.3,
                        -40.0 + ((i - 90) as f32 / 90.0) * 68.0,
                    )
                };
                if (7.2..16.6).contains(&lz) {
                    continue;
                }
                reeds.push(TuftInstance {
                    pos: Vec3::new(cx + lx, cy - 0.08, cz + lz),
                    w: 1.05 + hash01(i as u32 * 13) * 0.65,
                    h: 0.85 + hash01(i as u32 * 23) * 0.78,
                    yaw: t * TAU * 7.0,
                    color: [0.32, 0.58, 0.30, 1.0],
                });
            }
            // Shallow shelves around the landings. Leave the bridge opening,
            // the pier throat, the two skiff tracks and the barge turns clear.
            for i in 0..248u32 {
                let p = hash01(i + 710);
                let v = hash01(i + 931);
                let s = if i % 2 == 0 { -1.0 } else { 1.0 };
                let (a, b) = match i {
                    0..=71 => (s * (2.9 + p * 8.6), -12.85 + v * v * 1.5),
                    72..=137 => (s * (12.2 + v * v * 1.7), -14.0 - p * 20.0),
                    138..=203 => (s * (1.0 + p * 50.0), 21.6 - v * v * 2.25),
                    _ => (s * (26.7 + p * 18.0), 7.35 - v * 1.36),
                };
                if (7.5..24.5).contains(&a) && b > 16.0 {
                    continue;
                }
                reeds.push(TuftInstance {
                    pos: Vec3::new(cx + a, cy - 0.11, cz + b),
                    w: 0.62 + 0.74 * v,
                    h: 0.42 + 0.53 * hash01(i + 1179),
                    yaw: p * TAU,
                    color: [0.26 + 0.12 * v, 0.42 + 0.13 * p, 0.22, 1.0],
                });
            }
            spawn_batched_carpet(commands, meshes, reed_mat, &reeds, Some(target));
        }

        // =====================================================================
        // R15: `成都锦官 · 交子竹坊` — Dense Sichuan Emerald Bamboo Forest (`蜀南翠竹`) & Jinjiang Reeds!
        // =====================================================================
        WorldRegionId::ChengduBrocade => {
            let (cx, cy, cz) = (-3_200.0f32, 3.20f32, 1_650.0f32);
            let excl = [
                ExclusionRect::new(-36.5, 36.5, -23.5, 24.5), // Shu-Stone Jiaozi Plaza & Silk Quarter
                ExclusionRect::new(-96.0, 96.0, 22.0, 48.0),  // Jinjiang River open water channel
            ];
            let (grass, flowers) = scatter_region_meadow_and_understory(
                7315,
                cx,
                cy,
                cz,
                84.0,
                920,
                340,
                &excl,
                &[[0.30, 0.60, 0.28], [0.40, 0.66, 0.32], [0.24, 0.52, 0.26]],
                &[[0.86, 0.52, 0.64], [0.90, 0.76, 0.36], [0.38, 0.72, 0.44]],
                (0.45, 1.05),
            );
            spawn_batched_carpet(commands, meshes, meadow_mat, &grass, Some(target));
            spawn_batched_carpet(commands, meshes, understory_mat, &flowers, Some(target));

            // Jinjiang River (`濯锦江`) shoreline cattail reeds & lotus pads (outside piers!)
            let mut reeds = Vec::with_capacity(180);
            for i in 0..180usize {
                let north = i % 2 == 0;
                let lx = -62.0 + (i as f32 / 180.0) * 124.0;
                if north && ((lx + 17.0).abs() < 5.5 || (lx - 15.0).abs() < 5.5) {
                    continue;
                }
                let lz = if north { 23.2 } else { 46.8 };
                reeds.push(TuftInstance {
                    pos: Vec3::new(
                        cx + lx,
                        cy - 0.12,
                        cz + lz + hash01(i as u32 * 11) * 0.9 - 0.45,
                    ),
                    w: 0.96 + hash01(i as u32 * 17) * 0.54,
                    h: 0.78 + hash01(i as u32 * 23) * 0.72,
                    yaw: hash01(i as u32 * 31) * TAU,
                    color: [0.30, 0.58, 0.28, 1.0],
                });
            }
            spawn_batched_carpet(commands, meshes, reed_mat, &reeds, Some(target));
        }

        // =====================================================================
        // R16: `河西敦煌 · 鸣沙石窟` — Desert Saxaul Scrub + Lush Crescent Spring Oasis Reeds & Palms!
        // =====================================================================
        WorldRegionId::DunhuangMogao => {
            let (cx, cy, cz) = (-4_800.0f32, 6.40f32, -2_100.0f32);
            let excl = [
                ExclusionRect::new(-28.0, 20.0, -22.0, 26.0), // Silk Road Caravan Plaza
                ExclusionRect::new(10.0, 36.0, -6.0, 14.0),   // Crescent Spring Water
                ExclusionRect::new(-55.0, 55.0, -45.0, -16.0), // Mogao Sandstone Cliffs
            ];
            let (scrub, oasis_flora) = scatter_region_meadow_and_understory(
                7316,
                cx,
                cy,
                cz,
                76.0,
                560,
                180,
                &excl,
                &[[0.58, 0.52, 0.32], [0.48, 0.48, 0.28], [0.64, 0.56, 0.34]],
                &[[0.74, 0.62, 0.28], [0.46, 0.58, 0.30], [0.68, 0.52, 0.30]],
                (0.34, 0.78),
            );
            spawn_batched_carpet(commands, meshes, meadow_mat, &scrub, Some(target));
            spawn_batched_carpet(commands, meshes, understory_mat, &oasis_flora, Some(target));

            // Lush Oasis Cattail Reed & Lotus Belt tightly hugging Crescent Spring (`月牙泉`)!
            let mut oasis_reeds = Vec::with_capacity(110);
            for i in 0..110usize {
                let ang = (i as f32 / 110.0) * TAU;
                let rx = 12.2 + hash01(i as u32 * 11) * 2.4;
                let rz = 9.0 + hash01(i as u32 * 17) * 2.0;
                oasis_reeds.push(TuftInstance {
                    pos: Vec3::new(
                        cx + 22.0 + ang.cos() * rx,
                        cy - 0.06,
                        cz + 4.0 + ang.sin() * rz,
                    ),
                    w: 0.92 + hash01(i as u32 * 23) * 0.52,
                    h: 0.72 + hash01(i as u32 * 29) * 0.68,
                    yaw: ang + 0.5,
                    color: [0.42, 0.62, 0.28, 1.0],
                });
            }
            spawn_batched_carpet(commands, meshes, reed_mat, &oasis_reeds, Some(target));
        }

        // =====================================================================
        // R17: `洛阳龙门 · 伊水石窟` — Imperial Peony Gardens, Riverside Willows, Bamboo & Yi River Reeds!
        // =====================================================================
        WorldRegionId::LuoyangLongmen => {
            let (cx, cy, cz) = (-1_450.0f32, 2.80f32, -1_600.0f32);
            let excl = [
                ExclusionRect::new(-34.5, 34.5, -26.5, 31.5), // Grotto plaza, Yi River & Peony court (keep flagstones spotless!)
                ExclusionRect::new(-70.0, 70.0, -5.8, 5.8),   // Yi River open water channel
            ];
            let (grass, flowers) = scatter_region_meadow_and_understory(
                7317,
                cx,
                cy,
                cz,
                82.0,
                880,
                380,
                &excl,
                &[[0.36, 0.60, 0.28], [0.46, 0.66, 0.30], [0.30, 0.54, 0.26]],
                &[[0.86, 0.36, 0.44], [0.90, 0.76, 0.36], [0.70, 0.38, 0.62]],
                (0.42, 0.96),
            );
            spawn_batched_carpet(commands, meshes, meadow_mat, &grass, Some(target));
            spawn_batched_carpet(commands, meshes, understory_mat, &flowers, Some(target));

            // Yi River shoreline cattail reeds & lotus pads (outside central bridge span!)
            let mut reeds = Vec::with_capacity(170);
            for i in 0..170usize {
                let side = if i % 2 == 0 { -5.3 } else { 5.3 };
                let lx = -58.0 + (i as f32 / 170.0) * 116.0;
                if lx.abs() < 6.5 {
                    continue;
                }
                reeds.push(TuftInstance {
                    pos: Vec3::new(
                        cx + lx,
                        cy - 0.12,
                        cz + side + hash01(i as u32 * 7) * 0.9 - 0.45,
                    ),
                    w: 0.98 + hash01(i as u32 * 13) * 0.58,
                    h: 0.78 + hash01(i as u32 * 19) * 0.74,
                    yaw: hash01(i as u32 * 31) * TAU,
                    color: [0.34, 0.58, 0.28, 1.0],
                });
            }
            spawn_batched_carpet(commands, meshes, reed_mat, &reeds, Some(target));
        }

        // =====================================================================
        // R18: `扬州二十四桥 · 漕运盐坊` — Lush Jiangnan Willow Embankments, Bamboo, Ferns & Canal Reeds!
        // =====================================================================
        WorldRegionId::YangzhouCanal => {
            let (cx, cy, cz) = (2_100.0f32, 1.20f32, 650.0f32);
            let excl = [
                ExclusionRect::new(-32.5, 32.5, -39.0, 39.0), // Grand Canal + West Promenade + East Wharf
            ];
            let (grass, flowers) = scatter_region_meadow_and_understory(
                7318,
                cx,
                cy,
                cz,
                82.0,
                940,
                380,
                &excl,
                &[[0.34, 0.62, 0.28], [0.44, 0.68, 0.30], [0.28, 0.54, 0.26]],
                &[[0.88, 0.56, 0.68], [0.88, 0.76, 0.34], [0.46, 0.74, 0.42]],
                (0.45, 1.02),
            );
            spawn_batched_carpet(commands, meshes, meadow_mat, &grass, Some(target));
            spawn_batched_carpet(commands, meshes, understory_mat, &flowers, Some(target));

            // Lush Cattail Reeds & Floating Lotus Clusters hugging Grand Canal outer banks!
            let mut reeds = Vec::with_capacity(180);
            for i in 0..180usize {
                let side = if i % 2 == 0 { -8.6 } else { 8.6 };
                let lz = -37.0 + (i as f32 / 180.0) * 74.0;
                // Keep Twenty-Four Bridge (`z+4.5`) & Pound-Lock (`z-14.5`) arches clear!
                if (lz - 4.5).abs() < 4.0 || (lz + 14.5).abs() < 4.5 {
                    continue;
                }
                reeds.push(TuftInstance {
                    pos: Vec3::new(
                        cx + side + hash01(i as u32 * 9) * 0.5 - 0.25,
                        cy - 0.12,
                        cz + lz,
                    ),
                    w: 0.92 + hash01(i as u32 * 13) * 0.48,
                    h: 0.72 + hash01(i as u32 * 17) * 0.66,
                    yaw: hash01(i as u32 * 29) * TAU,
                    color: [0.30, 0.58, 0.30, 1.0],
                });
            }
            spawn_batched_carpet(commands, meshes, reed_mat, &reeds, Some(target));
        }

        // =====================================================================
        // R19: `燕云雄关 · 居庸烽燧` — Windswept Northern Steppe Feather-Grass & Mountain Pines!
        // =====================================================================
        WorldRegionId::YanyunPass => {
            let (cx, cy, cz) = (-650.0f32, 9.80f32, -3_900.0f32);
            let excl = [
                ExclusionRect::new(-30.0, 30.0, -19.0, 27.0), // Garrison slate plaza + Great Wall
                ExclusionRect::new(-5.5, 5.5, -36.0, 36.0),   // Imperial Military Post-Road
            ];
            let (steppe, alpine_fl) = scatter_region_meadow_and_understory(
                7319,
                cx,
                cy,
                cz,
                78.0,
                840,
                260,
                &excl,
                &[[0.58, 0.54, 0.32], [0.46, 0.50, 0.28], [0.64, 0.58, 0.34]],
                &[[0.76, 0.64, 0.30], [0.48, 0.56, 0.32], [0.74, 0.46, 0.38]],
                (0.38, 0.88),
            );
            spawn_batched_carpet(commands, meshes, meadow_mat, &steppe, Some(target));
            spawn_batched_carpet(commands, meshes, understory_mat, &alpine_fl, Some(target));
        }

        // =====================================================================
        // R20: `广州番坊 · 南海波斯市` — Subtropical Aerial-Root Lingnan Banyans, Bamboo & Tropical Flora!
        // =====================================================================
        WorldRegionId::GuangzhouFanfang => {
            let (cx, cy, cz) = (1_600.0f32, 0.80f32, 4_600.0f32);
            let excl = [
                ExclusionRect::new(-32.0, 34.0, -22.0, 4.0), // Fanfang Bazaar Quay & Guangta Plaza
                ExclusionRect::new(-85.0, 85.0, 3.5, 58.0),  // Pearl River Harbor Water
            ];
            let (grass, tropical) = scatter_region_meadow_and_understory(
                7320,
                cx,
                cy,
                cz,
                82.0,
                860,
                360,
                &excl,
                &[[0.26, 0.58, 0.28], [0.34, 0.64, 0.30], [0.22, 0.50, 0.26]],
                &[[0.88, 0.32, 0.30], [0.92, 0.68, 0.26], [0.32, 0.72, 0.42]],
                (0.48, 1.12),
            );
            spawn_batched_carpet(commands, meshes, meadow_mat, &grass, Some(target));
            spawn_batched_carpet(commands, meshes, understory_mat, &tropical, Some(target));

            // Lush Subtropical Pearl River East/West Shoreline Reeds & Lotus Clusters!
            let mut shore_reeds = Vec::with_capacity(140);
            for i in 0..140usize {
                let lx = if i < 70 {
                    -72.0 + (i as f32 / 70.0) * 38.0
                } else {
                    36.0 + ((i - 70) as f32 / 70.0) * 38.0
                };
                shore_reeds.push(TuftInstance {
                    pos: Vec3::new(cx + lx, cy - 0.08, cz + 4.2 + hash01(i as u32 * 13) * 1.4),
                    w: 1.05 + hash01(i as u32 * 17) * 0.55,
                    h: 0.85 + hash01(i as u32 * 23) * 0.72,
                    yaw: hash01(i as u32 * 31) * TAU,
                    color: [0.28, 0.58, 0.30, 1.0],
                });
            }
            spawn_batched_carpet(commands, meshes, reed_mat, &shore_reeds, Some(target));
        }

        // =====================================================================
        // R21: `东岳泰山 · 十八盘南天门` — Iconic Windswept Taishan Greeting Pines (`迎客松`) & Alpine Flora!
        // =====================================================================
        WorldRegionId::TaishanAscent => {
            let (cx, cy, cz) = (3_400.0f32, 18.50f32, -1_500.0f32);
            let excl = [
                ExclusionRect::new(-32.5, 32.5, -36.5, -2.0), // Upper Tianjie Summit & Fengshan Terrace
                ExclusionRect::new(-28.5, 28.5, -2.0, 30.5), // South Pilgrim Forecourt & Eighteen Bends (spotless flagstones!)
            ];
            let (alpine_grass, alpine_flowers) = scatter_region_meadow_and_understory(
                7321,
                cx,
                cy,
                cz,
                78.0,
                840,
                320,
                &excl,
                &[[0.34, 0.52, 0.28], [0.42, 0.56, 0.30], [0.28, 0.46, 0.26]],
                &[[0.86, 0.46, 0.56], [0.88, 0.74, 0.34], [0.44, 0.64, 0.36]],
                (0.38, 0.88),
            );
            spawn_batched_carpet(commands, meshes, meadow_mat, &alpine_grass, Some(target));
            spawn_batched_carpet(
                commands,
                meshes,
                understory_mat,
                &alpine_flowers,
                Some(target),
            );
        }
        // R22: `南岳衡山 · 岳麓书院` — Hunan Bamboo Groves, Peony Courtyard Borders & Scholar Pines!
        WorldRegionId::HengshanYuelu => {
            let (cx, cy, cz) = (-400.0f32, 11.40f32, 3_500.0f32);
            let excl = [ExclusionRect::new(-28.0, 28.0, -30.0, 26.0)];
            let (grass, flowers) = scatter_region_meadow_and_understory(
                9122,
                cx,
                cy,
                cz,
                74.0,
                760,
                280,
                &excl,
                &[[0.36, 0.54, 0.28], [0.46, 0.50, 0.26], [0.30, 0.48, 0.26]],
                &[[0.84, 0.36, 0.24], [0.88, 0.64, 0.26], [0.42, 0.62, 0.34]],
                (0.40, 0.88),
            );
            spawn_batched_carpet(commands, meshes, meadow_mat, &grass, Some(target));
            spawn_batched_carpet(commands, meshes, understory_mat, &flowers, Some(target));
        }
        // R23: `剑门雄关 · 蜀道天梯` — Cliffside Shu Pines & Rocky Pass Bamboo!
        WorldRegionId::JianmenPass => {
            let (cx, cy, cz) = (-3_600.0f32, 14.80f32, -200.0f32);
            let excl = [ExclusionRect::new(-22.0, 22.0, -38.0, 38.0)];
            let (grass, flowers) = scatter_region_meadow_and_understory(
                9123,
                cx,
                cy,
                cz,
                74.0,
                680,
                220,
                &excl,
                &[[0.32, 0.48, 0.28], [0.40, 0.52, 0.28], [0.28, 0.44, 0.25]],
                &[[0.82, 0.68, 0.34], [0.74, 0.44, 0.32], [0.40, 0.58, 0.34]],
                (0.38, 0.86),
            );
            spawn_batched_carpet(commands, meshes, meadow_mat, &grass, Some(target));
            spawn_batched_carpet(commands, meshes, understory_mat, &flowers, Some(target));
        }
        // R24: `白帝孤城 · 瞿塘夔门` — Yangtze Gorge Bamboo, Willows & Riverside Reeds!
        WorldRegionId::BaidiThreeGorges => {
            let (cx, cy, cz) = (-1_850.0f32, 6.20f32, 2_650.0f32);
            let excl = [
                ExclusionRect::new(-30.0, 30.0, -28.0, 14.0), // Baidi Stone Quay & Temple
                ExclusionRect::new(-76.0, 76.0, 10.0, 72.0),  // Yangtze Qutang Gorge River Water
            ];
            let (grass, flowers) = scatter_region_meadow_and_understory(
                9124,
                cx,
                cy,
                cz,
                76.0,
                700,
                240,
                &excl,
                &[[0.34, 0.54, 0.30], [0.42, 0.58, 0.32], [0.28, 0.48, 0.28]],
                &[[0.88, 0.54, 0.58], [0.86, 0.74, 0.36], [0.40, 0.62, 0.38]],
                (0.40, 0.88),
            );
            spawn_batched_carpet(commands, meshes, meadow_mat, &grass, Some(target));
            spawn_batched_carpet(commands, meshes, understory_mat, &flowers, Some(target));
        }
        // R25: `Jingdezhen Imperial Kilns · 景德镇御窑` — Chang River Bamboo, Willows & Shoreline Reeds!
        WorldRegionId::JingdezhenKiln => {
            let (cx, cy, cz) = (3_600.0f32, 4.60f32, 2_400.0f32);
            let excl = [
                ExclusionRect::new(-38.0, 38.0, -30.0, 24.5), // Kiln courtyard & quay
                ExclusionRect::new(-80.0, 80.0, 22.5, 80.0),  // Chang River water
            ];
            let (grass, flowers) = scatter_region_meadow_and_understory(
                9425,
                cx,
                cy,
                cz,
                76.0,
                700,
                240,
                &excl,
                &[[0.34, 0.56, 0.30], [0.42, 0.60, 0.32], [0.28, 0.48, 0.28]],
                &[[0.86, 0.58, 0.62], [0.88, 0.76, 0.38], [0.42, 0.66, 0.38]],
                (0.40, 0.88),
            );
            spawn_batched_carpet(commands, meshes, meadow_mat, &grass, Some(target));
            spawn_batched_carpet(commands, meshes, understory_mat, &flowers, Some(target));
        }
        // R26: `Wuchang Yellow Crane Tower · 武昌黄鹤楼` — Snake Hill Pines, Yangtze Willows & Reeds!
        WorldRegionId::WuchangYellowCrane => {
            let (cx, cy, cz) = (-400.0f32, 8.40f32, 1_750.0f32);
            let excl = [
                ExclusionRect::new(-39.0, 39.0, -30.0, 17.0), // Yellow Crane terrace & seawall
                ExclusionRect::new(-80.0, 80.0, 15.0, 80.0),  // Yangtze-Han confluence water
            ];
            let (grass, flowers) = scatter_region_meadow_and_understory(
                9426,
                cx,
                cy,
                cz,
                76.0,
                700,
                240,
                &excl,
                &[[0.34, 0.54, 0.30], [0.44, 0.58, 0.32], [0.28, 0.48, 0.26]],
                &[[0.88, 0.64, 0.30], [0.84, 0.46, 0.52], [0.40, 0.62, 0.36]],
                (0.40, 0.88),
            );
            spawn_batched_carpet(commands, meshes, meadow_mat, &grass, Some(target));
            spawn_batched_carpet(commands, meshes, understory_mat, &flowers, Some(target));
        }
        // R27: `Lushan White Deer Academy · 庐山白鹿洞` — Cloud-Mist Pines, Bamboo Sanctuary & Peony Borders!
        WorldRegionId::LushanWhiteDeer => {
            let (cx, cy, cz) = (3_400.0f32, 12.60f32, 4_200.0f32);
            let excl = [ExclusionRect::new(-35.0, 35.0, -32.0, 32.0)];
            let (grass, flowers) = scatter_region_meadow_and_understory(
                9427,
                cx,
                cy,
                cz,
                76.0,
                760,
                280,
                &excl,
                &[[0.32, 0.52, 0.28], [0.42, 0.54, 0.28], [0.28, 0.46, 0.26]],
                &[[0.84, 0.42, 0.30], [0.88, 0.68, 0.32], [0.42, 0.64, 0.36]],
                (0.40, 0.88),
            );
            spawn_batched_carpet(commands, meshes, meadow_mat, &grass, Some(target));
            spawn_batched_carpet(commands, meshes, understory_mat, &flowers, Some(target));
        }
        // R28: `Bianhe Grand Canal Lock · 汴河运河大闸` — Canal Reeds, Bank Meadows & Willows!
        WorldRegionId::BianheCanalLock => {
            let (cx, cy, cz) = (1_450.0f32, 2.40f32, -1_600.0f32);
            let excl = [
                ExclusionRect::new(-78.0, 78.0, -78.0, -9.5),
                ExclusionRect::new(-40.0, 40.0, -12.0, 34.0),
            ];
            let (grass, flowers) = scatter_region_meadow_and_understory(
                9628,
                cx,
                cy,
                cz,
                76.0,
                680,
                220,
                &excl,
                &[[0.36, 0.54, 0.30], [0.46, 0.58, 0.32], [0.30, 0.48, 0.26]],
                &[[0.88, 0.68, 0.30], [0.82, 0.48, 0.46], [0.40, 0.62, 0.36]],
                (0.40, 0.88),
            );
            spawn_batched_carpet(commands, meshes, meadow_mat, &grass, Some(target));
            spawn_batched_carpet(commands, meshes, understory_mat, &flowers, Some(target));
        }
        // R29: `Cangzhou Imperial Salt Granary · 沧州御河盐仓` — River Reeds, Coastal Pines & Salt Meadows!
        WorldRegionId::CangzhouSaltGranary => {
            let (cx, cy, cz) = (1_550.0f32, 3.20f32, -3_750.0f32);
            let excl = [
                ExclusionRect::new(-78.0, 78.0, -78.0, -10.5),
                ExclusionRect::new(-40.0, 40.0, -12.0, 34.0),
            ];
            let (grass, flowers) = scatter_region_meadow_and_understory(
                9629,
                cx,
                cy,
                cz,
                76.0,
                680,
                220,
                &excl,
                &[[0.38, 0.54, 0.30], [0.48, 0.56, 0.32], [0.32, 0.48, 0.28]],
                &[[0.86, 0.66, 0.32], [0.80, 0.52, 0.42], [0.42, 0.60, 0.36]],
                (0.40, 0.88),
            );
            spawn_batched_carpet(commands, meshes, meadow_mat, &grass, Some(target));
            spawn_batched_carpet(commands, meshes, understory_mat, &flowers, Some(target));
        }
        // R30: `Luzhou Tea-Horse Imperial Post · 庐州茶马驿城` — Huainan Tea Hills, Pines & Peony Borders!
        WorldRegionId::LuzhouTeaPost => {
            let (cx, cy, cz) = (4_100.0f32, 5.40f32, 500.0f32);
            let excl = [ExclusionRect::new(-38.0, 38.0, -32.0, 32.0)];
            let (grass, flowers) = scatter_region_meadow_and_understory(
                9630,
                cx,
                cy,
                cz,
                76.0,
                740,
                260,
                &excl,
                &[[0.34, 0.54, 0.28], [0.44, 0.56, 0.30], [0.28, 0.48, 0.26]],
                &[[0.86, 0.44, 0.32], [0.88, 0.68, 0.30], [0.42, 0.64, 0.36]],
                (0.40, 0.88),
            );
            spawn_batched_carpet(commands, meshes, meadow_mat, &grass, Some(target));
            spawn_batched_carpet(commands, meshes, understory_mat, &flowers, Some(target));
        }
        // R31: `Zigong Zhuotong Bamboo Salt Well · 自贡卓筒盐井` — Dense Sichuan Bamboo Canyon & Valley Pines!
        WorldRegionId::ZigongSaltWell => {
            let (cx, cy, cz) = (-3_400.0f32, 7.60f32, 3_600.0f32);
            let excl = [ExclusionRect::new(-38.0, 38.0, -32.0, 32.0)];
            let (grass, flowers) = scatter_region_meadow_and_understory(
                9631,
                cx,
                cy,
                cz,
                76.0,
                760,
                260,
                &excl,
                &[[0.30, 0.52, 0.28], [0.40, 0.56, 0.30], [0.26, 0.46, 0.24]],
                &[[0.84, 0.64, 0.32], [0.78, 0.46, 0.48], [0.38, 0.62, 0.34]],
                (0.40, 0.88),
            );
            spawn_batched_carpet(commands, meshes, meadow_mat, &grass, Some(target));
            spawn_batched_carpet(commands, meshes, understory_mat, &flowers, Some(target));
        }
        _ => {}
    }

    for (idx, placement) in active_macro_region_botaniq_glb_placements(target)
        .into_iter()
        .enumerate()
    {
        // Mix Wave-12 (`M120`) seasonal Song maple / golden ginkgo / peach blossom / camellia /
        // woodland fern / wildflower sedge GLBs organically into macro-region groves while keeping
        // the exact verified clearance footprint (`active_macro_region_botaniq_glb_placements`)!
        let (glb, is_shrub) = match placement.kind {
            BotaniqGlbKind::WeepingWillow => {
                if idx % 4 == 2 {
                    (&tex.glb_m120_peach_blossom, false)
                } else {
                    (&tex.glb_m73_botaniq_weeping_willow, false)
                }
            }
            BotaniqGlbKind::BambooGrove => (&tex.glb_m73_botaniq_bamboo_grove, false),
            BotaniqGlbKind::LingnanBanyan => {
                if idx % 3 == 1 {
                    (&tex.glb_m120_song_maple, false)
                } else {
                    (&tex.glb_m73_botaniq_lingnan_banyan, false)
                }
            }
            BotaniqGlbKind::TaishanPine => {
                if idx % 4 == 3 {
                    (&tex.glb_m120_golden_ginkgo, false)
                } else {
                    (&tex.glb_m73_botaniq_taishan_pine, false)
                }
            }
            BotaniqGlbKind::PeonyShrub => match idx % 3 {
                0 => (&tex.glb_m120_camellia_shrub, true),
                1 => (&tex.glb_m120_woodland_fern, true),
                _ => (&tex.glb_m73_botaniq_peony_shrub, true),
            },
            BotaniqGlbKind::LotusReedCluster => {
                if idx % 3 == 1 {
                    (&tex.glb_m120_wildflower_sedge, true)
                } else {
                    (&tex.glb_m73_botaniq_lotus_reed_cluster, true)
                }
            }
        };
        // Wave-13 (`M121`): When a non-aquatic Botaniq tree/bamboo/shrub stands on a paved stone
        // plaza (`outer_macro_plaza_rects`), lift its root cleanly into the dressed-granite
        // tree-well's recessed dark loam soil bed (`base + 0.26 m`, curb `0.38 m`)!
        let spawn_y = if placement.kind != BotaniqGlbKind::LotusReedCluster
            && is_on_outer_macro_plaza(target, placement.x, placement.z)
        {
            let plaza_y = outer_macro_city_center(target).map_or(placement.y, |(_, cy, _)| {
                if target == WorldRegionId::LinanWestLake {
                    placement.y.max(cy)
                } else {
                    cy
                }
            });
            plaza_y + TREE_WELL_ROOT_LIFT_M
        } else {
            placement.y
        };
        spawn_glb(
            commands,
            glb,
            placement.x,
            spawn_y,
            placement.z,
            placement.scale,
            placement.yaw,
            is_shrub,
        );
    }
}

/// Filters outer Qinghe meadow & wildflower carpets against `QingheLawnExclusions` AND
/// `QINGHE_MANICURED_ZONES` so paved brick alleys (`百工坊巷`) and exterior stone/plank plazas stay
/// 100% clear while manicured courtyard lawns avoid double-density tall-blade stacking.
fn filter_qinghe_outer_carpets(
    scene: &jianghu_world::SettlementScene,
    excl: &grass_lawn::QingheLawnExclusions,
    grass: Vec<TuftInstance>,
    flowers: Vec<TuftInstance>,
) -> (Vec<TuftInstance>, Vec<TuftInstance>) {
    let keep = |t: &TuftInstance| {
        !excl.is_blocked_for_lawn(scene, t.pos.x, t.pos.z)
            && !grass_lawn::is_inside_qinghe_manicured_zone(t.pos.x, t.pos.z)
    };
    let g = grass.into_iter().filter(keep).collect();
    let f = flowers.into_iter().filter(keep).collect();
    (g, f)
}

/// Core Hub (`清河镇 · 虹桥 · 栖霞书院`) Botaniq Enrichment — inserts `SharedBotaniqWindMats`,
/// populates manicured curved multi-blade Qinghe lawns + low plinth moss skirts, outer meadow
/// carpets, canal lotus-reeds, willows, bamboo groves, and Wave-12 seasonal trees & shrubs!
pub fn spawn_core_hub_botaniq_enrichment(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    wind_materials: &mut Assets<BotaniqWindMaterial>,
    tex: &ProceduralTextures,
) {
    let shared_mats = SharedBotaniqWindMats::build(wind_materials, tex);
    commands.insert_resource(shared_mats.clone());

    let mut qinghe_rng = jianghu_core::RngService::new(42);
    let qinghe_scene = jianghu_world::SettlementScene::build_qinghe(&mut qinghe_rng);
    let qinghe_buildings = &qinghe_scene.buildings;

    // 1. Wave-12 (`M120`) Manicured Qinghe lawns (Qixia Lotus Garden, canal greenbanks, park
    //    aprons) + low plinth moss/sedge skirts (`h <= 0.16 m`, `0.22..0.48 m` outboard) in 1 draw call!
    let (manicured_grass, manicured_flowers) =
        grass_lawn::generate_qinghe_manicured_lawns_and_skirts(&qinghe_scene);
    let _ = grass_lawn::spawn_curved_grass_batch(
        commands,
        meshes,
        shared_mats.grass_blade_mat.clone(),
        &manicured_grass,
        None,
    );
    let _ = grass_lawn::spawn_curved_grass_batch(
        commands,
        meshes,
        shared_mats.wildflower_spray_mat.clone(),
        &manicured_flowers,
        None,
    );

    // 2. Outer Qinghe rolling meadow & wildflower carpets on W12-A curved blade cards, strictly
    //    filtered through `QingheLawnExclusions::is_blocked_for_lawn` so ZERO tufts ever poke
    //    through `百工坊巷` brick lanes or any exterior paved floor slab!
    let lawn_excl = grass_lawn::QingheLawnExclusions::from_scene(&qinghe_scene);
    let (raw_grass, raw_flowers) = generate_qinghe_botaniq_carpets(qinghe_buildings);
    let (grass, flowers) =
        filter_qinghe_outer_carpets(&qinghe_scene, &lawn_excl, raw_grass, raw_flowers);
    spawn_batched_carpet(
        commands,
        meshes,
        shared_mats.grass_blade_mat.clone(),
        &grass,
        None,
    );
    spawn_batched_carpet(
        commands,
        meshes,
        shared_mats.wildflower_spray_mat.clone(),
        &flowers,
        None,
    );

    // 3. Wave-12 (`M120`) Qinghe garden/park seasonal hero trees & understory shrubs (strictly
    //    checked against `QingheLawnExclusions` & `QINGHE_BUILDING_TREE_MARGIN_M`).
    let qinghe_m120_trees: &[(&Handle<WorldAsset>, f32, f32, f32, f32)] = &[
        (&tex.glb_m120_song_maple, -29.5, 29.5, 0.96, 0.7),
        (&tex.glb_m120_golden_ginkgo, 33.8, -21.5, 0.94, 2.1),
        (&tex.glb_m120_peach_blossom, 11.2, 34.5, 0.92, 1.3),
        (&tex.glb_m120_peach_blossom, 28.4, 25.8, 0.90, 2.9),
    ];
    for &(glb, x, z, sc, yaw) in qinghe_m120_trees {
        if point_inside_qinghe_building(qinghe_buildings, x, z, QINGHE_BUILDING_TREE_MARGIN_M)
            || lawn_excl.is_blocked_for_lawn(&qinghe_scene, x, z)
        {
            continue;
        }
        let y = qinghe_scene
            .terrain_height_at((x * 1000.0) as i32, (z * 1000.0) as i32, 30_000)
            .0 as f32
            * 0.001;
        commands.spawn((
            OverworldGroundSlab,
            BotaniqWindTree {
                base_yaw: yaw,
                sway_amp: 0.022,
                phase: x * 0.17 + z * 0.13,
            },
            WorldAssetRoot(glb.clone()),
            Transform::from_xyz(x, y - 0.04, z)
                .with_rotation(Quat::from_rotation_y(yaw))
                .with_scale(Vec3::splat(sc)),
        ));
    }
    let qinghe_m120_shrubs: &[(&Handle<WorldAsset>, f32, f32, f32, f32)] = &[
        (&tex.glb_m120_camellia_shrub, 12.2, 26.4, 0.84, 0.5),
        (&tex.glb_m120_camellia_shrub, 27.6, 38.2, 0.86, 2.0),
        (&tex.glb_m120_woodland_fern, -24.5, 31.2, 0.88, 1.1),
        (&tex.glb_m120_woodland_fern, 31.0, -23.2, 0.85, 2.7),
        (&tex.glb_m120_wildflower_sedge, -18.8, 22.8, 0.90, 0.9),
        (&tex.glb_m120_wildflower_sedge, 24.4, 22.5, 0.92, 1.8),
    ];
    for &(glb, x, z, sc, yaw) in qinghe_m120_shrubs {
        if lawn_excl.is_blocked_for_lawn(&qinghe_scene, x, z) {
            continue;
        }
        let y = qinghe_scene
            .terrain_height_at((x * 1000.0) as i32, (z * 1000.0) as i32, 30_000)
            .0 as f32
            * 0.001;
        commands.spawn((
            OverworldGroundSlab,
            NotShadowCaster,
            grass_lawn::shrub_visibility_range(),
            WorldAssetRoot(glb.clone()),
            Transform::from_xyz(x, y - 0.02, z)
                .with_rotation(Quat::from_rotation_y(yaw))
                .with_scale(Vec3::splat(sc)),
        ));
    }

    // Qinghe Canal & Qixia Lotus Pond Botaniq Hero Lotus-Reed Clusters!
    for &(x, y, z, sc, yaw) in QINGHE_HERO_LOTUS_REEDS {
        if point_inside_qinghe_building(qinghe_buildings, x, z, QINGHE_BUILDING_TUFT_MARGIN_M) {
            continue;
        }
        commands.spawn((
            OverworldGroundSlab,
            NotShadowCaster,
            grass_lawn::shrub_visibility_range(),
            WorldAssetRoot(tex.glb_m73_botaniq_lotus_reed_cluster.clone()),
            Transform::from_xyz(x, y, z)
                .with_rotation(Quat::from_rotation_y(yaw))
                .with_scale(Vec3::splat(sc)),
        ));
    }

    // Qinghe Canal Weeping Willows, Qixia Bamboo Groves & Sculpted Garden Peony Shrubs!
    for &(x, z, sc, yaw) in QINGHE_HERO_WILLOWS {
        if point_inside_qinghe_building(qinghe_buildings, x, z, QINGHE_BUILDING_TREE_MARGIN_M) {
            continue;
        }
        commands.spawn((
            OverworldGroundSlab,
            BotaniqWindTree {
                base_yaw: yaw,
                sway_amp: 0.026,
                phase: x * 0.17 + z * 0.13,
            },
            WorldAssetRoot(tex.glb_m73_botaniq_weeping_willow.clone()),
            Transform::from_xyz(x, -0.04, z)
                .with_rotation(Quat::from_rotation_y(yaw))
                .with_scale(Vec3::splat(sc)),
        ));
    }
    for &(x, z, sc, yaw) in QINGHE_HERO_BAMBOO_GROVES {
        if point_inside_qinghe_building(qinghe_buildings, x, z, QINGHE_BUILDING_TREE_MARGIN_M) {
            continue;
        }
        commands.spawn((
            OverworldGroundSlab,
            BotaniqWindTree {
                base_yaw: yaw,
                sway_amp: 0.036,
                phase: x * 0.19 + z * 0.11,
            },
            WorldAssetRoot(tex.glb_m73_botaniq_bamboo_grove.clone()),
            Transform::from_xyz(x, -0.04, z)
                .with_rotation(Quat::from_rotation_y(yaw))
                .with_scale(Vec3::splat(sc)),
        ));
    }
    for &(x, z, sc, yaw) in QINGHE_HERO_PEONY_SHRUBS {
        if point_inside_qinghe_building(qinghe_buildings, x, z, QINGHE_BUILDING_TUFT_MARGIN_M) {
            continue;
        }
        commands.spawn((
            OverworldGroundSlab,
            NotShadowCaster,
            grass_lawn::shrub_visibility_range(),
            WorldAssetRoot(tex.glb_m73_botaniq_peony_shrub.clone()),
            Transform::from_xyz(x, 0.0, z)
                .with_rotation(Quat::from_rotation_y(yaw))
                .with_scale(Vec3::splat(sc)),
        ));
    }
}

/// M74 / Wave-12 (`M120`) Live Wind Gust, Hero/Horse Grass Trampling & Four-Season Botanical
/// Synchronizer:
/// Updates all `BotaniqWindMaterial` GPU uniforms (wind gusts, season tint, rain sheen, live
/// hero/horse trampling sphere), binds any pending `world_render` foliage onto `SharedBotaniqWindMats`,
/// and smoothly tilts `BotaniqWindTree` canopies around their root pivot in unison with `WeatherRegime`.
pub fn sync_botaniq_wind_and_seasons(
    mut commands: Commands,
    sim_res: Res<SimRes>,
    shared_wind: Option<Res<SharedBotaniqWindMats>>,
    mut wind_materials: ResMut<Assets<BotaniqWindMaterial>>,
    mut tree_q: Query<(&BotaniqWindTree, &mut Transform)>,
    pending_q: Query<(Entity, &PendingWindFoliage)>,
) {
    if let Some(shared) = shared_wind.as_deref() {
        for (ent, pending) in &pending_q {
            commands
                .entity(ent)
                .remove::<(MeshMaterial3d<StandardMaterial>, PendingWindFoliage)>()
                .insert(MeshMaterial3d(shared.for_slot(pending.0)));
        }
    }

    let sim = &sim_res.0;
    let t = sim.tick as f32 / 60.0;
    let hero_x = sim.player.x_mm as f32 * 0.001;
    let hero_y = sim.player.elevation_mm as f32 * 0.001;
    let hero_z = sim.player.z_mm as f32 * 0.001;
    let trample_r = if sim.player.mounted_horse_idx.is_some() {
        1.35f32
    } else {
        1.05f32
    };
    set_botaniq_trample_pos_radius(Vec4::new(hero_x, hero_y, hero_z, trample_r));

    let season_u8 = if sim.festivals.manual_override_ticks > 0 {
        sim.festivals.active as u8
    } else {
        jianghu_sim::weather::SongSeason::from_day(sim.day_count) as u8
    };
    let season_f = f32::from(season_u8);
    let (wind_str, wetness, wdir_x, wdir_z) = match sim.weather.regime {
        jianghu_sim::WeatherRegime::ClearSunlit => (0.30f32, 0.0f32, 0.84f32, 0.54f32),
        jianghu_sim::WeatherRegime::GoldenAfterglow => (0.36, 0.0, 0.78, 0.62),
        jianghu_sim::WeatherRegime::MountainMist => (0.48, 0.25, 0.65, 0.76),
        jianghu_sim::WeatherRegime::AlpineSnow => (0.58, 0.18, -0.70, 0.71),
        jianghu_sim::WeatherRegime::JiangnanRain => (0.82, 0.80, 0.88, 0.47),
        jianghu_sim::WeatherRegime::MonsoonSquall => (1.32, 0.96, 0.94, -0.34),
    };

    for (_, mat) in wind_materials.iter_mut() {
        mat.extension.wind_cfg.wind_params = Vec4::new(t, wind_str, wdir_x, wdir_z);
        mat.extension.wind_cfg.season_params.x = season_f;
        mat.extension.wind_cfg.season_params.y = wetness;
    }

    // Gentle root-pivoted canopy breathing on tall Botaniq hero trees & bamboo groves!
    for (tree, mut tf) in &mut tree_q {
        let gust = (t * (1.25 + wind_str * 0.65) + tree.phase).sin() * 0.72
            + (t * 2.75 + tree.phase * 1.9).cos() * 0.28;
        let lean = (0.28 + 0.72 * gust) * tree.sway_amp * wind_str;
        let pitch = lean * wdir_z;
        let roll = -lean * wdir_x;
        tf.rotation = Quat::from_rotation_y(tree.base_yaw)
            * Quat::from_euler(EulerRot::XYZ, pitch, 0.0, roll);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL_18_OUTER_MACRO_REGIONS: [WorldRegionId; jianghu_world::OUTER_MACRO_REGION_COUNT] = [
        WorldRegionId::LinanWestLake,
        WorldRegionId::ChengduBrocade,
        WorldRegionId::DunhuangMogao,
        WorldRegionId::LuoyangLongmen,
        WorldRegionId::YangzhouCanal,
        WorldRegionId::YanyunPass,
        WorldRegionId::GuangzhouFanfang,
        WorldRegionId::TaishanAscent,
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

    fn wave_broadleaf_flora_world_coords(region: WorldRegionId) -> Vec<(f32, f32)> {
        if let Some(coords) = crate::wave1_render::macro_city_flora_world_coords(region) {
            return coords;
        }
        let table = crate::wave2_render::macro_city_tree_specs(region)
            .or_else(|| crate::wave3_render::macro_city_tree_specs(region))
            .or_else(|| crate::wave4_render::macro_city_tree_specs(region))
            .or_else(|| crate::wave5a_render::macro_city_tree_specs(region))
            .or_else(|| crate::wave5b_render::macro_city_tree_specs(region))
            .unwrap_or_else(|| panic!("expected wave1..wave5b flora table for {region:?}"));
        let ((cx, cz), specs) = table;
        specs
            .iter()
            .map(|&(tx, tz, _, _, _)| (cx + tx, cz + tz))
            .collect()
    }

    /// Independent geometric distance from `(x_m, z_m)` to the outer masonry face of a room
    /// (`room AABB` expanded by `WALL_THICKNESS_MM`). Negative/zero means inside or on the wall.
    fn min_clearance_to_macro_rooms_m(region: WorldRegionId, x_m: f32, z_m: f32) -> f32 {
        let interior = jianghu_world::build_macro_city_interior(region)
            .expect("outer macro region must have an M102 cutaway interior");
        let wall_m = jianghu_world::WALL_THICKNESS_MM as f32 * 0.001;
        let mut best = f32::INFINITY;
        for room in &interior.rooms {
            let min_x = room.min_x_mm as f32 * 0.001 - wall_m;
            let max_x = room.max_x_mm as f32 * 0.001 + wall_m;
            let min_z = room.min_z_mm as f32 * 0.001 - wall_m;
            let max_z = room.max_z_mm as f32 * 0.001 + wall_m;
            let dx = if x_m < min_x {
                min_x - x_m
            } else if x_m > max_x {
                x_m - max_x
            } else {
                0.0
            };
            let dz = if z_m < min_z {
                min_z - z_m
            } else if z_m > max_z {
                z_m - max_z
            } else {
                0.0
            };
            let dist = if dx == 0.0 && dz == 0.0 {
                0.0
            } else {
                dx.max(dz)
            };
            best = best.min(dist);
        }
        best
    }

    #[test]
    fn jingdezhen_cutaway_intruders_are_blocked_and_clear_trees_survive() {
        let reg = WorldRegionId::JingdezhenKiln;
        // Exact reported tour_13.png offenders:
        //   - wave5a_render.rs broadleaf tree at (cx + 24.0, cz - 10.0) inside Room 0
        //   - botaniq_flora.rs bamboo grove at (cx + 26.0, cz - 18.0) grazing east wall (0.8 m)
        assert!(
            flora_blocked_by_macro_interior(reg, 3_624.0, 2_390.0, MACRO_INTERIOR_FLORA_MARGIN_M),
            "Jingdezhen broadleaf intruder (3624, 2390) must be blocked"
        );
        assert!(
            flora_blocked_by_macro_interior(reg, 3_626.0, 2_382.0, MACRO_INTERIOR_FLORA_MARGIN_M),
            "Jingdezhen east-wall grazing bamboo (3626, 2382) must be blocked"
        );
        // Clear exterior scenic tree on the opposite side of the kiln plaza must survive!
        assert!(
            !flora_blocked_by_macro_interior(reg, 3_578.0, 2_411.0, MACRO_INTERIOR_FLORA_MARGIN_M),
            "Jingdezhen clear west-plaza tree (3578, 2411) must NOT be blocked"
        );
        // Non-macro core hub must never be falsely blocked.
        assert!(
            !flora_blocked_by_macro_interior(
                WorldRegionId::QingheTown,
                0.0,
                0.0,
                MACRO_INTERIOR_FLORA_MARGIN_M
            ),
            "QingheTown has no M102 outer macro interior and must not block flora"
        );

        // Anti-tautology: confirm the raw authored tables genuinely contain the Jingdezhen
        // intruders and that the active filter prunes them while keeping exterior placements.
        let raw_trees = wave_broadleaf_flora_world_coords(reg);
        assert!(
            raw_trees
                .iter()
                .any(|&(wx, wz)| (wx - 3_624.0).abs() < 1e-3 && (wz - 2_390.0).abs() < 1e-3),
            "raw Jingdezhen tree table should include (3624.0, 2390.0)"
        );
        let surviving_trees: Vec<_> = raw_trees
            .iter()
            .filter(|&&(wx, wz)| {
                !flora_blocked_by_macro_interior(reg, wx, wz, MACRO_INTERIOR_FLORA_MARGIN_M)
            })
            .collect();
        assert!(
            surviving_trees.len() < raw_trees.len() && surviving_trees.len() >= 4,
            "Jingdezhen must prune cutaway-intruding trees while preserving clear scenic trees (raw={}, surviving={})",
            raw_trees.len(),
            surviving_trees.len()
        );

        // Also explicitly confirm Wave-1 Chengdu Room-1 peach intruder & Dunhuang west-wall poplar
        // are caught and pruned by the same shared helper!
        assert!(
            flora_blocked_by_macro_interior(
                WorldRegionId::ChengduBrocade,
                -3_215.0,
                1_632.0,
                MACRO_INTERIOR_FLORA_MARGIN_M
            ),
            "Chengdu Room-1 peach intruder (-3215, 1632) must be blocked"
        );
        assert!(
            flora_blocked_by_macro_interior(
                WorldRegionId::DunhuangMogao,
                -4_825.5,
                -2_086.5,
                MACRO_INTERIOR_FLORA_MARGIN_M
            ),
            "Dunhuang west-wall poplar (-4825.5, -2086.5) must be blocked"
        );

        let raw_glbs = macro_region_botaniq_glb_placements(reg);
        let active_glbs = active_macro_region_botaniq_glb_placements(reg);
        assert!(
            raw_glbs
                .iter()
                .any(|p| (p.x - 3_626.0).abs() < 1e-3 && (p.z - 2_382.0).abs() < 1e-3),
            "raw Jingdezhen Botaniq GLB table should include (3626, 2382)"
        );
        assert!(
            !active_glbs
                .iter()
                .any(|p| (p.x - 3_626.0).abs() < 1e-3 && (p.z - 2_382.0).abs() < 1e-3),
            "active Jingdezhen Botaniq GLBs must prune (3626, 2382)"
        );
        assert!(
            active_glbs.len() >= 4,
            "Jingdezhen must retain clear outer Botaniq flora (active={})",
            active_glbs.len()
        );
    }

    #[test]
    fn all_18_outer_macro_cities_have_zero_flora_within_cutaway_clearance() {
        let mut total_trees_checked = 0usize;
        let mut total_trees_pruned = 0usize;
        let mut total_glbs_checked = 0usize;
        let mut total_glbs_pruned = 0usize;

        for region in ALL_18_OUTER_MACRO_REGIONS {
            let interior = jianghu_world::build_macro_city_interior(region)
                .unwrap_or_else(|| panic!("expected M102 interior for {region:?}"));
            assert!(
                !interior.rooms.is_empty(),
                "{region:?} M102 interior must define at least one cutaway room"
            );

            // 1. Verify all surviving wave1..wave5b broadleaf trees & bamboo culms clear every
            //    M102 cutaway room by >= 3.2 m across ALL 18 outer cities (R14–R31).
            let raw_wave_flora = wave_broadleaf_flora_world_coords(region);
            let mut surviving = 0usize;
            for &(wx, wz) in &raw_wave_flora {
                total_trees_checked += 1;
                if flora_blocked_by_macro_interior(region, wx, wz, MACRO_INTERIOR_FLORA_MARGIN_M) {
                    total_trees_pruned += 1;
                    continue;
                }
                surviving += 1;
                let clearance = min_clearance_to_macro_rooms_m(region, wx, wz);
                assert!(
                    clearance >= MACRO_INTERIOR_FLORA_MARGIN_M - 1e-3,
                    "{region:?} surviving wave flora at ({wx:.1}, {wz:.1}) violated clearance: {clearance:.2} m < {} m",
                    MACRO_INTERIOR_FLORA_MARGIN_M
                );
            }
            assert!(
                surviving > 0,
                "{region:?} must retain clear exterior broadleaf/bamboo flora after M102 gating"
            );

            // 2. Verify all surviving Botaniq GLB placements (trees, bamboo, shrubs, reeds) clear
            //    every M102 cutaway room by >= 3.2 m across ALL 18 outer cities (R14–R31).
            let raw_glbs = macro_region_botaniq_glb_placements(region);
            let active_glbs = active_macro_region_botaniq_glb_placements(region);
            total_glbs_checked += raw_glbs.len();
            total_glbs_pruned += raw_glbs.len() - active_glbs.len();

            assert!(
                !raw_glbs.is_empty(),
                "{region:?} must define Botaniq GLB placements"
            );
            assert!(
                !active_glbs.is_empty(),
                "{region:?} must retain clear Botaniq GLB flora outside its M102 cutaway interior"
            );
            for p in &active_glbs {
                let clearance = min_clearance_to_macro_rooms_m(region, p.x, p.z);
                assert!(
                    clearance >= MACRO_INTERIOR_FLORA_MARGIN_M - 1e-3,
                    "{region:?} surviving Botaniq {:?} at ({:.1}, {:.1}) violated clearance: {clearance:.2} m < {} m",
                    p.kind,
                    p.x,
                    p.z,
                    MACRO_INTERIOR_FLORA_MARGIN_M
                );
            }
        }

        assert!(
            total_trees_checked >= 150 && total_trees_pruned > 0,
            "expected wave1..5b 18-city audit to check all outer broadleaf trees/bamboo and prune real intruders (checked={total_trees_checked}, pruned={total_trees_pruned})"
        );
        assert!(
            total_glbs_checked >= 150 && total_glbs_pruned > 0,
            "expected 18-city Botaniq audit to check all outer GLBs and prune real intruders (checked={total_glbs_checked}, pruned={total_glbs_pruned})"
        );
        eprintln!(
            "[M102_FLORA_18_CITY_AUDIT] wave_flora_checked={total_trees_checked} wave_flora_pruned={total_trees_pruned} botaniq_glb_checked={total_glbs_checked} botaniq_glb_pruned={total_glbs_pruned}"
        );
    }

    #[test]
    fn batched_carpet_tuft_filter_clears_macro_cutaway_floors() {
        let reg = WorldRegionId::JingdezhenKiln;
        let interior = jianghu_world::build_macro_city_interior(reg).unwrap();
        let room0 = &interior.rooms[0];
        let room_cx = (room0.min_x_mm + room0.max_x_mm) as f32 * 0.0005;
        let room_cz = (room0.min_z_mm + room0.max_z_mm) as f32 * 0.0005;
        let sample = [
            TuftInstance {
                pos: Vec3::new(room_cx, 4.6, room_cz),
                w: 1.0,
                h: 0.6,
                yaw: 0.0,
                color: [0.4, 0.6, 0.3, 1.0],
            },
            TuftInstance {
                pos: Vec3::new(3_550.0, 4.6, 2_380.0),
                w: 1.0,
                h: 0.6,
                yaw: 0.5,
                color: [0.4, 0.6, 0.3, 1.0],
            },
        ];
        let filtered = filter_tufts_for_macro_interior(reg, &sample);
        assert_eq!(
            filtered.len(),
            1,
            "tuft inside Room 0 must be pruned while exterior meadow tuft survives"
        );
        assert!((filtered[0].pos.x - 3_550.0).abs() < 1e-3);
    }

    #[test]
    fn w7b_qinghe_botaniq_flora_excludes_all_8_w1_building_footprints() {
        let mut rng = jianghu_core::RngService::new(42);
        let scene = jianghu_world::SettlementScene::build_qinghe(&mut rng);
        let w1_names = [
            "安居坊民居甲",
            "安居坊民居乙",
            "北坊净房井台",
            "锦绣织染布庄",
            "清河水磨粮仓",
            "清河瓦舍 · 勾栏戏台",
            "清泉混堂 · 公共浴堂",
            "南岸净房井台",
        ];
        for needle in w1_names {
            assert!(
                scene.buildings.iter().any(|b| b.name_zh.contains(needle)),
                "SettlementScene::build_qinghe must include W1 building matching '{needle}'"
            );
        }

        let (grass, flowers) = generate_qinghe_botaniq_carpets(&scene.buildings);
        assert!(
            grass.len() >= 400 && flowers.len() >= 150,
            "Qinghe outer meadow must remain lush after dynamic building exclusion (grass={}, flowers={})",
            grass.len(),
            flowers.len()
        );
        for tuft in grass.iter().chain(flowers.iter()) {
            assert!(
                !point_inside_qinghe_building(
                    &scene.buildings,
                    tuft.pos.x,
                    tuft.pos.z,
                    QINGHE_BUILDING_TUFT_MARGIN_M - 1e-3,
                ),
                "Qinghe Botaniq tuft at ({:.2}, {:.2}) intruded inside a building footprint!",
                tuft.pos.x,
                tuft.pos.z
            );
        }

        // Fixed hero bamboo grove at (48.0, 32.0) sits inside `清河瓦舍` and willow at (52.0, -12.0)
        // sits 0.8 m from `锦绣织染布庄`; verify dynamic building filter catches BOTH!
        assert!(
            point_inside_qinghe_building(
                &scene.buildings,
                48.0,
                32.0,
                QINGHE_BUILDING_TREE_MARGIN_M,
            ),
            "bamboo grove (48.0, 32.0) inside Qinghe Theater must be pruned"
        );
        assert!(
            point_inside_qinghe_building(
                &scene.buildings,
                52.0,
                -12.0,
                QINGHE_BUILDING_TREE_MARGIN_M,
            ),
            "willow (52.0, -12.0) adjacent to Silk Workshop must be pruned"
        );
        let surviving_willows = QINGHE_HERO_WILLOWS
            .iter()
            .filter(|&&(x, z, _, _)| {
                !point_inside_qinghe_building(&scene.buildings, x, z, QINGHE_BUILDING_TREE_MARGIN_M)
            })
            .count();
        let surviving_bamboo = QINGHE_HERO_BAMBOO_GROVES
            .iter()
            .filter(|&&(x, z, _, _)| {
                !point_inside_qinghe_building(&scene.buildings, x, z, QINGHE_BUILDING_TREE_MARGIN_M)
            })
            .count();
        assert!(
            surviving_willows >= 3
                && surviving_willows < QINGHE_HERO_WILLOWS.len()
                && surviving_bamboo >= 3
                && surviving_bamboo < QINGHE_HERO_BAMBOO_GROVES.len(),
            "building filter must prune intruding hero trees while retaining scenic exterior willows/bamboo (willows={surviving_willows}, bamboo={surviving_bamboo})"
        );
    }

    #[test]
    fn w12_outer_macro_meadow_samples_real_terrain_slope_height() {
        // Lushan White Deer hillside (`3400, 4200`) has significant slope around the leveled pad;
        // verify tufts follow real `sample_continent_ground_height_m` instead of flat `cy - 0.04`!
        let (cx, cy, cz) = (3_400.0f32, 12.60f32, 4_200.0f32);
        let excl = [ExclusionRect::new(-32.0, 32.0, -28.0, 28.0)];
        let (grass, flowers) = scatter_region_meadow_and_understory(
            9424,
            cx,
            cy,
            cz,
            82.0,
            240,
            80,
            &excl,
            &[[0.34, 0.56, 0.28]],
            &[[0.88, 0.62, 0.68]],
            (0.36, 0.84),
        );
        assert!(
            grass.len() >= 100 && flowers.len() >= 30,
            "outer macro city sloped meadow must populate lush tufts (grass={}, flowers={})",
            grass.len(),
            flowers.len()
        );
        let mut min_y = f32::INFINITY;
        let mut max_y = f32::NEG_INFINITY;
        for t in grass.iter().chain(flowers.iter()) {
            let expected_y = jianghu_world::sample_continent_ground_height_m(42, t.pos.x, t.pos.z);
            assert!(
                (t.pos.y - expected_y).abs() < 1e-4,
                "outer macro tuft at ({:.1}, {:.1}) must sit at real terrain y={expected_y:.3}, got {:.3}",
                t.pos.x,
                t.pos.z,
                t.pos.y
            );
            min_y = min_y.min(t.pos.y);
            max_y = max_y.max(t.pos.y);
        }
        assert!(
            max_y - min_y > 0.5,
            "Lushan sloped meadow tufts must follow real hillside relief rather than flat cy (span={:.3} m)",
            max_y - min_y
        );
    }

    #[test]
    fn w12_artisan_lane_and_all_qinghe_paved_streets_have_zero_grass_or_wildflowers() {
        let mut rng = jianghu_core::RngService::new(42);
        let scene = jianghu_world::SettlementScene::build_qinghe(&mut rng);
        let excl = grass_lawn::QingheLawnExclusions::from_scene(&scene);

        // 1. Check both manicured lawns/skirts AND filtered outer Qinghe meadow carpets
        let (manicured_g, manicured_f) =
            grass_lawn::generate_qinghe_manicured_lawns_and_skirts(&scene);
        let (raw_g, raw_f) = generate_qinghe_botaniq_carpets(&scene.buildings);
        let (outer_g, outer_f) = filter_qinghe_outer_carpets(&scene, &excl, raw_g, raw_f);

        assert!(
            outer_g.len() >= 300 && outer_f.len() >= 100,
            "outer Qinghe meadow must remain lush after paved-lane filtering (g={}, f={})",
            outer_g.len(),
            outer_f.len()
        );

        let all_pts: Vec<(f32, f32)> = manicured_g
            .iter()
            .chain(manicured_f.iter())
            .map(|t| (t.pos.x, t.pos.z))
            .chain(
                outer_g
                    .iter()
                    .chain(outer_f.iter())
                    .map(|t| (t.pos.x, t.pos.z)),
            )
            .collect();

        // Confirm ZERO tufts land on ANY exterior hard-paved floor slab in Qinghe, including `百工坊巷`!
        let mut artisan_lane_slabs = 0usize;
        for f in &scene.floors {
            if f.building_id.is_some()
                || f.floor_level != 0
                || !grass_lawn::QingheLawnExclusions::is_hard_paved_floor(f.style)
            {
                continue;
            }
            let in_artisan_lane =
                f.max_x >= 23_000 && f.min_x <= 84_000 && f.max_z >= -24_000 && f.min_z <= 10_600;
            if in_artisan_lane {
                artisan_lane_slabs += 1;
            }
            for &(x, z) in &all_pts {
                let x_mm = (x * 1000.0).round() as i32;
                let z_mm = (z * 1000.0).round() as i32;
                assert!(
                    !(x_mm >= f.min_x && x_mm <= f.max_x && z_mm >= f.min_z && z_mm <= f.max_z),
                    "tuft at ({x:.2}, {z:.2}) poked through paved {:?} floor slab ({}..{}, {}..{})",
                    f.style,
                    f.min_x,
                    f.max_x,
                    f.min_z,
                    f.max_z
                );
            }
        }
        assert!(
            artisan_lane_slabs >= 1,
            "expected at least one paved floor slab inside 百工坊巷 (`x=23..84, z=-24..10.6`)"
        );
    }

    #[test]
    fn w13_plaza_botaniq_trees_get_tree_wells_and_no_legacy_qinghe_blanket_box() {
        let mut rng = jianghu_core::RngService::new(42);
        let scene = jianghu_world::SettlementScene::build_qinghe(&mut rng);
        let rects = qinghe_flora_exclusion_rects(&scene.buildings, QINGHE_BUILDING_TUFT_MARGIN_M);

        // 1. Legacy `-38..38, -24..44` blanket exclusion box MUST be retired!
        assert!(
            !rects.iter().any(|r| {
                (r.min_x - (-38.0)).abs() < 1e-3
                    && (r.max_x - 38.0).abs() < 1e-3
                    && (r.min_z - (-24.0)).abs() < 1e-3
                    && (r.max_z - 44.0).abs() < 1e-3
            }),
            "legacy blanket ExclusionRect(-38..38, -24..44) must be retired from qinghe_flora_exclusion_rects"
        );

        // 2. Outer Qinghe carpets skip QINGHE_MANICURED_ZONES AND remain 100% clear of paved slabs!
        let excl = grass_lawn::QingheLawnExclusions::from_scene(&scene);
        let (raw_g, raw_f) = generate_qinghe_botaniq_carpets(&scene.buildings);
        let (outer_g, outer_f) = filter_qinghe_outer_carpets(&scene, &excl, raw_g, raw_f);
        assert!(
            outer_g.len() >= 300 && outer_f.len() >= 100,
            "outer Qinghe meadows must remain rich after retiring blanket box (g={}, f={})",
            outer_g.len(),
            outer_f.len()
        );
        for t in outer_g.iter().chain(outer_f.iter()) {
            assert!(
                !grass_lawn::is_inside_qinghe_manicured_zone(t.pos.x, t.pos.z),
                "outer wild tuft ({:.2}, {:.2}) must skip QINGHE_MANICURED_ZONES to avoid double-stacking",
                t.pos.x,
                t.pos.z
            );
            assert!(
                !excl.is_blocked_for_lawn(&scene, t.pos.x, t.pos.z),
                "outer wild tuft ({:.2}, {:.2}) violated QingheLawnExclusions",
                t.pos.x,
                t.pos.z
            );
        }

        // 3. Jingdezhen foreground-left `tour_17.png` bamboo grove at `(-28, 8)` -> `(3572, 2408)`
        //    and all surviving plaza Botaniq specimens across outer cities receive granite tree-wells!
        let jdz_wells = outer_macro_plaza_tree_wells(WorldRegionId::JingdezhenKiln);
        assert!(
            jdz_wells
                .iter()
                .any(|w| (w.x - 3_572.0).abs() < 1e-3 && (w.z - 2_408.0).abs() < 1e-3),
            "Jingdezhen (-28, 8) bamboo grove (`tour_17.png`) must receive a dressed-granite tree-well!"
        );
        let mut total_wells = 0usize;
        let mut cities_with_wells = 0usize;
        for region in ALL_18_OUTER_MACRO_REGIONS {
            let wells = outer_macro_plaza_tree_wells(region);
            if !wells.is_empty() {
                cities_with_wells += 1;
                total_wells += wells.len();
            }
            // Verify EVERY active non-aquatic plaza placement has a matching tree-well whose inner
            // soil bed strictly clears `botaniq_glb_base_radius_m(kind) * scale + 0.15 m`!
            let curb_t = crate::macro_streaming::macro_interior_render::TREE_WELL_CURB_THICKNESS_M;
            for p in active_macro_region_botaniq_glb_placements(region) {
                if p.kind != BotaniqGlbKind::LotusReedCluster
                    && is_on_outer_macro_plaza(region, p.x, p.z)
                {
                    let well = wells
                        .iter()
                        .find(|w| (w.x - p.x).abs() < 1e-3 && (w.z - p.z).abs() < 1e-3)
                        .unwrap_or_else(|| {
                            panic!(
                                "{region:?} plaza {:?} at ({:.1}, {:.1}) missing granite tree-well!",
                                p.kind, p.x, p.z
                            )
                        });
                    let required_inner = botaniq_glb_base_radius_m(p.kind) * p.scale + 0.15;
                    let actual_inner_w = well.half_w - curb_t;
                    let actual_inner_d = well.half_d - curb_t;
                    assert!(
                        actual_inner_w >= required_inner && actual_inner_d >= required_inner,
                        "{region:?} plaza {:?} (scale={:.2}) tree-well inner ({actual_inner_w:.3}x{actual_inner_d:.3}) < required {required_inner:.3} m!",
                        p.kind,
                        p.scale
                    );
                }
            }
        }
        assert!(
            total_wells >= 50 && cities_with_wells >= 10,
            "expected >= 50 outer-city plaza Botaniq tree-wells across >= 10 cities (wells={total_wells}, cities={cities_with_wells})"
        );
    }
}
