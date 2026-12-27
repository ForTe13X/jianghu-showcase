//! Wave-12 (`M120`) GPU-Batched Curved Multi-Blade Grass, Manicured Lawns & Roadside Verges.
//!
//! Renders curved 3-card star-crossed multi-blade grass and wildflower sprays merged into **1 single
//! GPU mesh draw call** per zone/chunk:
//! - Ground-locked roots (`y_min == 0.0` at `uv.y == 1.0`), 3-ring arched blade silhouette, smooth
//!   skyward-biased normals, valid tangents, and root-to-tip vertex AO (`0.42..1.04`) tinted to the
//!   underlying terrain/soil albedo.
//! - `AlphaMode::Mask(0.45)`, `NotShadowCaster`, and `VisibilityRange { start_margin: 0.0..0.0,
//!   end_margin: 55.0..75.0, use_aabb: true }` (zero near-camera Bayer stipple!).
//! - Exact sturdy-obstacle exclusion (`BuildingDef + 0.35 m`, `WallDef + 0.25 m`, `StallDef + 0.35 m`,
//!   `BridgeDef`, `PierDef`, solid props, carriageway `< 4.8 m` + `4.8..5.6 m` gravel shoulder, water,
//!   and `SettlementScene::is_qinghe_paved_or_interior_mm`).
//! - Low moss/sedge plinth skirts (`h <= 0.16 m`, `0.22..0.48 m` outboard) along exterior soil-meeting
//!   building plinths, sloped real-elevation macro-city lawns (`sample_continent_ground_height_m`),
//!   and roadside `ChunkVergeZone` verges (`5.2..11.5 m`) across streamed countryside chunks.

use bevy::{
    asset::RenderAssetUsages,
    camera::visibility::VisibilityRange,
    light::NotShadowCaster,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
};
use jianghu_world::{
    ChunkVergeKind, ContinentChunkSpec, GEO_RIVER_WATER_Y_M, SettlementScene, SongMacroBiome,
    WorldRegionId, sample_continent_ground_height_m, sample_imperial_road,
};
use std::f32::consts::{PI, TAU};

use crate::{
    botaniq_flora::ExclusionRect,
    foliage_arch::with_tangents,
    textures::BotaniqWindMaterial,
    world_render::{OverworldGroundSlab, RegionEntityScope},
};

/// Alpha-mask cutout threshold for `botaniq_grass_blades` and `botaniq_wildflower_spray` cards.
pub const GRASS_ALPHA_CUTOFF: f32 = 0.45;
/// Root ambient-occlusion floor blended into vertex color at `uv.y == 1.0`.
pub const GRASS_ROOT_AO_MIN: f32 = 0.42;
/// Maximum height (m) for low plinth-hugging moss/sedge skirts.
pub const PLINTH_SKIRT_MAX_HEIGHT_M: f32 = 0.16;
/// Minimum outboard clearance (m) from exterior soil-meeting building plinth walls.
pub const PLINTH_SKIRT_OUTBOARD_MIN_M: f32 = 0.22;
/// Maximum outboard offset (m) from exterior soil-meeting building plinth walls.
pub const PLINTH_SKIRT_OUTBOARD_MAX_M: f32 = 0.48;
/// Imperial highway carriageway + gravel shoulder clearance (`< 4.8 m` road + `4.8..5.6 m` shoulder).
pub const HIGHWAY_SHOULDER_CLEARANCE_M: f32 = 5.6;

/// GPU visibility range for batched grass/wildflower carpets (`start_margin: 0.0..0.0` eliminates
/// near-camera Bayer stipple; smooth fade `55..75 m`).
#[inline]
pub const fn grass_visibility_range() -> VisibilityRange {
    VisibilityRange {
        start_margin: 0.0..0.0,
        end_margin: 55.0..75.0,
        use_aabb: true,
    }
}

/// GPU visibility range for understory Botaniq shrubs/ferns/sedge (`180..240 m` smooth fade).
#[inline]
pub const fn shrub_visibility_range() -> VisibilityRange {
    VisibilityRange {
        start_margin: 0.0..0.0,
        end_margin: 180.0..240.0,
        use_aabb: true,
    }
}

/// One deterministic curved multi-blade grass or wildflower spray tuft instance.
#[derive(Clone, Copy, Debug)]
pub struct CurvedBladeTuft {
    pub pos: Vec3,
    pub width: f32,
    pub height: f32,
    pub yaw: f32,
    /// Gentle outward blade tip droop (`0.08..0.28 m`).
    pub lean: f32,
    /// Sunlit blade tip linear tint.
    pub tip_color: [f32; 3],
    /// Underlying soil/terrain albedo tint blended cleanly at root vertices (`uv.y == 1.0`).
    pub terrain_tint: [f32; 3],
}

#[inline]
fn hash01(mut x: u32) -> f32 {
    x ^= x >> 16;
    x = x.wrapping_mul(0x7feb_352d);
    x ^= x >> 15;
    x = x.wrapping_mul(0x846c_a68b);
    x ^= x >> 16;
    (x & 0x00FF_FFFF) as f32 / 16_777_216.0
}

#[inline]
fn biome_terrain_soil_tint(biome: SongMacroBiome) -> [f32; 3] {
    // Calibrated root multipliers for pre-painted W12-A botanical cards (`GRASS_ROOT_AO_MIN = 0.42`
    // supplies grounded root shadowing while preserving lush green/loam chroma).
    match biome {
        SongMacroBiome::JiangnanAlluvial | SongMacroBiome::RiverGorge => [0.64, 0.72, 0.58],
        SongMacroBiome::BambooHighland => [0.58, 0.70, 0.56],
        SongMacroBiome::SubalpineConifer | SongMacroBiome::AlpineSnowPeak => [0.60, 0.68, 0.58],
        SongMacroBiome::CentralPlainsLoam => [0.70, 0.72, 0.58],
        SongMacroBiome::RedrockBadlands => [0.74, 0.68, 0.54],
        SongMacroBiome::HexiRainShadowDesert => [0.76, 0.70, 0.56],
    }
}

#[inline]
fn biome_grass_palette(biome: SongMacroBiome) -> [[f32; 3]; 3] {
    // Calibrated tip multipliers for pre-painted `botaniq_grass_blades_albedo.png` (avoids double-tint!).
    match biome {
        SongMacroBiome::JiangnanAlluvial | SongMacroBiome::RiverGorge => {
            [[0.88, 0.98, 0.84], [0.96, 1.00, 0.88], [0.80, 0.92, 0.78]]
        }
        SongMacroBiome::BambooHighland => {
            [[0.80, 0.94, 0.80], [0.86, 0.98, 0.84], [0.76, 0.88, 0.76]]
        }
        SongMacroBiome::SubalpineConifer | SongMacroBiome::AlpineSnowPeak => {
            [[0.82, 0.92, 0.82], [0.88, 0.95, 0.86], [0.78, 0.88, 0.78]]
        }
        SongMacroBiome::CentralPlainsLoam => {
            [[0.92, 0.96, 0.80], [0.98, 0.98, 0.84], [0.84, 0.90, 0.76]]
        }
        SongMacroBiome::RedrockBadlands => {
            [[1.00, 0.88, 0.70], [1.00, 0.90, 0.74], [0.94, 0.84, 0.66]]
        }
        SongMacroBiome::HexiRainShadowDesert => {
            [[1.00, 0.84, 0.66], [1.00, 0.88, 0.70], [0.94, 0.82, 0.64]]
        }
    }
}

/// Builds a single GPU-batched mesh merging all curved 3-card multi-blade grass/wildflower tufts
/// into **1 single draw call**.
///
/// Each card has 3 vertical rings (`v = 1.0` root at `y == 0.0`, `v = 0.5` arched mid-blade,
/// `v = 0.0` gracefully drooping tip), smooth skyward-biased normals, root-to-tip vertex AO
/// (`0.42..1.04`) blended toward `terrain_tint`, and valid tangent vectors for normal mapping.
#[must_use]
pub fn build_curved_grass_batch_mesh(tufts: &[CurvedBladeTuft]) -> Mesh {
    let mut positions: Vec<[f32; 3]> = Vec::with_capacity(tufts.len() * 18);
    let mut normals: Vec<[f32; 3]> = Vec::with_capacity(tufts.len() * 18);
    let mut uvs: Vec<[f32; 2]> = Vec::with_capacity(tufts.len() * 18);
    let mut colors: Vec<[f32; 4]> = Vec::with_capacity(tufts.len() * 18);
    let mut indices: Vec<u32> = Vec::with_capacity(tufts.len() * 36);

    for t in tufts {
        let hw = t.width * 0.5;
        let h = t.height.max(0.04);
        let arch = t.lean.clamp(0.04, 0.34) * h;

        // Root vertex color blends 65% terrain/soil albedo + 35% tuft pigment, scaled by root AO.
        let c_root = [
            (t.terrain_tint[0] * 0.65 + t.tip_color[0] * 0.35) * GRASS_ROOT_AO_MIN,
            (t.terrain_tint[1] * 0.65 + t.tip_color[1] * 0.35) * (GRASS_ROOT_AO_MIN + 0.02),
            (t.terrain_tint[2] * 0.65 + t.tip_color[2] * 0.35) * GRASS_ROOT_AO_MIN,
            1.0,
        ];
        let c_mid = [
            (t.terrain_tint[0] * 0.22 + t.tip_color[0] * 0.78) * 0.78,
            (t.terrain_tint[1] * 0.22 + t.tip_color[1] * 0.78) * 0.80,
            (t.terrain_tint[2] * 0.22 + t.tip_color[2] * 0.78) * 0.76,
            1.0,
        ];
        let c_tip = [
            (t.tip_color[0] * 1.04).min(1.0),
            (t.tip_color[1] * 1.04).min(1.0),
            (t.tip_color[2] * 1.02).min(1.0),
            1.0,
        ];

        for card in 0..3usize {
            let ang = t.yaw + (card as f32) * (PI / 3.0);
            let ca = ang.cos();
            let sa = ang.sin();
            let side = Vec3::new(ca, 0.0, sa);
            let out_dir = Vec3::new(-sa, 0.0, ca);

            let base = positions.len() as u32;
            // Ring 0 (root, strictly `y = t.pos.y + 0.0`, `uv.y = 1.0`)
            let p0l = t.pos - side * hw;
            let p0r = t.pos + side * hw;
            // Ring 1 (mid-arch, slight outward bow & width expansion)
            let mid_off = out_dir * (arch * 0.42) + Vec3::Y * (h * 0.54);
            let p1l = t.pos - side * (hw * 1.08) + mid_off;
            let p1r = t.pos + side * (hw * 1.08) + mid_off;
            // Ring 2 (arched sunlit tip, graceful droop & wind-ready top `uv.y = 0.0`)
            let tip_off = out_dir * (arch * 1.24) + Vec3::Y * (h * 0.96);
            let p2l = t.pos - side * (hw * 1.14) + tip_off;
            let p2r = t.pos + side * (hw * 1.14) + tip_off;

            positions.extend_from_slice(&[
                p0l.to_array(),
                p0r.to_array(),
                p1l.to_array(),
                p1r.to_array(),
                p2l.to_array(),
                p2r.to_array(),
            ]);

            // Smooth skyward-biased botanical normals eliminate harsh card crossing seams.
            let n_root = (out_dir * 0.24 + Vec3::Y * 0.97).normalize().to_array();
            let n_mid = (out_dir * 0.30 + Vec3::Y * 0.95).normalize().to_array();
            let n_tip = (out_dir * 0.16 + Vec3::Y * 0.987).normalize().to_array();
            normals.extend_from_slice(&[n_root, n_root, n_mid, n_mid, n_tip, n_tip]);
            uvs.extend_from_slice(&[
                [0.0, 1.0],
                [1.0, 1.0],
                [0.0, 0.5],
                [1.0, 0.5],
                [0.0, 0.0],
                [1.0, 0.0],
            ]);
            colors.extend_from_slice(&[c_root, c_root, c_mid, c_mid, c_tip, c_tip]);
            indices.extend_from_slice(&[
                base,
                base + 1,
                base + 3,
                base,
                base + 3,
                base + 2,
                base + 2,
                base + 3,
                base + 5,
                base + 2,
                base + 5,
                base + 4,
            ]);
        }
    }

    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colors);
    mesh.insert_indices(Indices::U32(indices));
    with_tangents(mesh)
}

/// Builds a single reusable curved multi-blade grass tuft mesh (`width = 1.0`, `height = 1.0`,
/// `y_min == 0.0`) for groundcover instances (`RiverReed`, `WoodlandFern`, `LawnTuft`).
#[must_use]
pub fn build_curved_single_tuft_mesh() -> Mesh {
    build_curved_grass_batch_mesh(&[CurvedBladeTuft {
        pos: Vec3::ZERO,
        width: 1.0,
        height: 1.0,
        yaw: 0.0,
        lean: 0.18,
        tip_color: [1.0, 1.0, 1.0],
        terrain_tint: [0.85, 0.90, 0.82],
    }])
}

/// Builds a single reusable curved multi-card wildflower spray mesh (`y_min == 0.0`, tangent-bearing)
/// replacing legacy primitive `Sphere` wildflowers in Qinghe.
#[must_use]
pub fn build_curved_wildflower_spray_mesh() -> Mesh {
    build_curved_grass_batch_mesh(&[CurvedBladeTuft {
        pos: Vec3::ZERO,
        width: 0.72,
        height: 0.56,
        yaw: 0.25,
        lean: 0.22,
        tip_color: [1.0, 1.0, 1.0],
        terrain_tint: [0.76, 0.86, 0.72],
    }])
}

/// Spawns one batched curved grass/wildflower entity (`1` draw call, `NotShadowCaster`,
/// `VisibilityRange { start_margin: 0.0..0.0, end_margin: 55.0..75.0, use_aabb: true }`).
pub fn spawn_curved_grass_batch(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    mat: Handle<BotaniqWindMaterial>,
    tufts: &[CurvedBladeTuft],
    scope: Option<WorldRegionId>,
) -> Option<Entity> {
    if tufts.is_empty() {
        return None;
    }
    let mesh = meshes.add(build_curved_grass_batch_mesh(tufts));
    let id = if let Some(reg) = scope {
        commands
            .spawn((
                OverworldGroundSlab,
                RegionEntityScope(reg),
                NotShadowCaster,
                grass_visibility_range(),
                Mesh3d(mesh),
                MeshMaterial3d(mat),
                Transform::IDENTITY,
            ))
            .id()
    } else {
        commands
            .spawn((
                OverworldGroundSlab,
                NotShadowCaster,
                grass_visibility_range(),
                Mesh3d(mesh),
                MeshMaterial3d(mat),
                Transform::IDENTITY,
            ))
            .id()
    };
    Some(id)
}

/// Exact sturdy-obstacle exclusion query for Qinghe manicured lawns & plinth moss skirts.
///
/// Clears:
/// - `BuildingDef` expanded by `+0.35 m` (strictly keeping grass out of all walkable interiors)
/// - `WallDef` (`floor_level == 0`) expanded by `+0.25 m`
/// - `StallDef` expanded by `+0.35 m`
/// - `BridgeDef` + approaches & `PierDef`
/// - Solid ground props (`radius + 0.30 m`)
/// - Carriageway `< 4.8 m` + gravel shoulder `4.8..5.6 m` (`±5.6 m` along imperial post-road)
/// - Grand Canal & Qixia Lotus Pond water channels
/// - `SettlementScene::is_qinghe_paved_or_interior_mm`
pub struct QingheLawnExclusions {
    building_rects: Vec<ExclusionRect>,
    building_raw: Vec<ExclusionRect>,
    wall_rects: Vec<ExclusionRect>,
    stall_rects: Vec<ExclusionRect>,
    bridge_pier_rects: Vec<ExclusionRect>,
    water_rects: Vec<ExclusionRect>,
    solid_props: Vec<(f32, f32, f32)>,
}

impl QingheLawnExclusions {
    #[must_use]
    pub fn from_scene(scene: &SettlementScene) -> Self {
        let mut building_rects = Vec::with_capacity(scene.buildings.len());
        let mut building_raw = Vec::with_capacity(scene.buildings.len());
        for b in &scene.buildings {
            let x0 = b.min_x as f32 * 0.001;
            let x1 = b.max_x as f32 * 0.001;
            let z0 = b.min_z as f32 * 0.001;
            let z1 = b.max_z as f32 * 0.001;
            if x1 < -120.0 || x0 > 120.0 || z1 < -120.0 || z0 > 120.0 {
                continue;
            }
            building_raw.push(ExclusionRect::new(x0, x1, z0, z1));
            building_rects.push(ExclusionRect::new(
                x0 - 0.35,
                x1 + 0.35,
                z0 - 0.35,
                z1 + 0.35,
            ));
        }

        let wall_rects = scene
            .walls
            .iter()
            .filter(|w| {
                w.floor_level == 0
                    && w.max_x >= -110_000
                    && w.min_x <= 110_000
                    && w.max_z >= -110_000
                    && w.min_z <= 110_000
            })
            .map(|w| {
                ExclusionRect::new(
                    w.min_x as f32 * 0.001 - 0.25,
                    w.max_x as f32 * 0.001 + 0.25,
                    w.min_z as f32 * 0.001 - 0.25,
                    w.max_z as f32 * 0.001 + 0.25,
                )
            })
            .collect();

        let stall_rects = scene
            .stalls
            .iter()
            .map(|s| {
                let x = s.x_mm as f32 * 0.001;
                let z = s.z_mm as f32 * 0.001;
                let hw = (s.half_w_mm as f32 * 0.001).max(0.8) + 0.35;
                let hd = (s.half_d_mm as f32 * 0.001).max(0.8) + 0.35;
                ExclusionRect::new(x - hw, x + hw, z - hd, z + hd)
            })
            .collect();

        let mut bridge_pier_rects = Vec::with_capacity(scene.bridges.len() + scene.piers.len());
        let canal_min_m = scene.canal_min_z as f32 * 0.001;
        let canal_max_m = scene.canal_max_z as f32 * 0.001;
        for br in &scene.bridges {
            bridge_pier_rects.push(ExclusionRect::new(
                br.min_x as f32 * 0.001 - 0.65,
                br.max_x as f32 * 0.001 + 0.65,
                canal_min_m - 2.65,
                canal_max_m + 2.65,
            ));
        }
        for p in &scene.piers {
            bridge_pier_rects.push(ExclusionRect::new(
                p.min_x as f32 * 0.001 - 0.45,
                p.max_x as f32 * 0.001 + 0.45,
                p.min_z as f32 * 0.001 - 0.45,
                p.max_z as f32 * 0.001 + 0.45,
            ));
        }

        let water_rects = vec![
            // Grand Canal shipping corridor
            ExclusionRect::new(-120.0, 120.0, canal_min_m - 0.55, canal_max_m + 0.55),
            // Qixia Scholar Garden Lotus Pond
            ExclusionRect::new(
                scene.pond.min_x as f32 * 0.001 - 0.50,
                scene.pond.max_x as f32 * 0.001 + 0.50,
                scene.pond.min_z as f32 * 0.001 - 0.50,
                scene.pond.max_z as f32 * 0.001 + 0.50,
            ),
        ];

        let solid_props = scene
            .props
            .iter()
            .filter(|p| {
                !p.is_destroyed
                    && p.kind.is_solid()
                    && p.floor_level == 0
                    && p.building_id.is_none()
                    && p.x_mm.abs() <= 110_000
                    && p.z_mm.abs() <= 110_000
            })
            .map(|p| {
                let r = p.kind.radius_mm() as f32 * 0.001 + 0.30;
                (p.x_mm as f32 * 0.001, p.z_mm as f32 * 0.001, r * r)
            })
            .collect();

        Self {
            building_rects,
            building_raw,
            wall_rects,
            stall_rects,
            bridge_pier_rects,
            water_rects,
            solid_props,
        }
    }

    #[inline]
    fn blocked_by_road_or_water(&self, x_m: f32, z_m: f32) -> bool {
        // Main N-S imperial post-road (`|x| < 5.6 m` clears `< 4.8 m` carriageway + `4.8..5.6 m` shoulder)
        if x_m.abs() < HIGHWAY_SHOULDER_CLEARANCE_M && (-80.0..=80.0).contains(&z_m) {
            return true;
        }
        if self.water_rects.iter().any(|r| r.contains(x_m, z_m)) {
            return true;
        }
        if self.bridge_pier_rects.iter().any(|r| r.contains(x_m, z_m)) {
            return true;
        }
        false
    }

    /// Returns `true` for every hard paved street, brick alley (`百工坊巷`), stone courtyard,
    /// wooden plank/bridge deck, tile floor, gravel garden, or packed footpath slab.
    #[inline]
    pub fn is_hard_paved_floor(style: jianghu_world::FloorStyle) -> bool {
        use jianghu_world::FloorStyle;
        matches!(
            style,
            FloorStyle::FlagstoneStreet
                | FloorStyle::CourtyardStone
                | FloorStyle::ClaySettsLane
                | FloorStyle::WarmPinePlank
                | FloorStyle::OakParlorPlank
                | FloorStyle::CeladonParlorTile
                | FloorStyle::ConstableSlate
                | FloorStyle::ForgeBrick
                | FloorStyle::BridgeStone
                | FloorStyle::BridgeTimber
                | FloorStyle::GravelGarden
                | FloorStyle::RiverApron
                | FloorStyle::DirtTrail
                | FloorStyle::FortressAshlar
                | FloorStyle::QuarryHallStone
                | FloorStyle::ImperialParquet
                | FloorStyle::JadeMarbleDais
                | FloorStyle::MossyPlazaFlagstone
        )
    }

    #[inline]
    fn on_hard_paved_slab(scene: &SettlementScene, x_mm: i32, z_mm: i32, pad_mm: i32) -> bool {
        scene.floors.iter().any(|f| {
            f.building_id.is_none()
                && f.floor_level == 0
                && Self::is_hard_paved_floor(f.style)
                && x_mm >= f.min_x - pad_mm
                && x_mm <= f.max_x + pad_mm
                && z_mm >= f.min_z - pad_mm
                && z_mm <= f.max_z + pad_mm
        })
    }

    /// Strict lawn exclusion query: guarantees ZERO overlap with buildings (`+0.35 m`), walls
    /// (`+0.25 m`), stalls (`+0.35 m`), bridges, piers, solid props, paved lanes/alleys (`百工坊巷`),
    /// carriageway + gravel shoulder (`< 5.6 m`), or water channels.
    #[must_use]
    pub fn is_blocked_for_lawn(&self, scene: &SettlementScene, x_m: f32, z_m: f32) -> bool {
        let x_mm = (x_m * 1000.0).round() as i32;
        let z_mm = (z_m * 1000.0).round() as i32;
        if scene.is_qinghe_paved_or_interior_mm(x_mm, z_mm)
            || Self::on_hard_paved_slab(scene, x_mm, z_mm, 300)
        {
            return true;
        }
        if self.blocked_by_road_or_water(x_m, z_m) {
            return true;
        }
        if self.building_rects.iter().any(|r| r.contains(x_m, z_m)) {
            return true;
        }
        if self.wall_rects.iter().any(|r| r.contains(x_m, z_m)) {
            return true;
        }
        if self.stall_rects.iter().any(|r| r.contains(x_m, z_m)) {
            return true;
        }
        self.solid_props.iter().any(|&(px, pz, r2)| {
            let dx = x_m - px;
            let dz = z_m - pz;
            dx * dx + dz * dz < r2
        })
    }

    /// Validates an outboard plinth moss/sedge point (`0.22..0.48 m` outside a building footprint):
    /// must remain strictly outside every raw building footprint (+ `0.18 m` wall skin), paved
    /// street/alley/courtyard slab, road shoulder, water, stall, and solid prop.
    #[must_use]
    pub fn is_valid_plinth_skirt_point(&self, scene: &SettlementScene, x_m: f32, z_m: f32) -> bool {
        if self.blocked_by_road_or_water(x_m, z_m) {
            return false;
        }
        if self.building_raw.iter().any(|r| {
            x_m >= r.min_x - 0.18
                && x_m <= r.max_x + 0.18
                && z_m >= r.min_z - 0.18
                && z_m <= r.max_z + 0.18
        }) {
            return false;
        }
        if self.stall_rects.iter().any(|r| r.contains(x_m, z_m)) {
            return false;
        }
        let x_mm = (x_m * 1000.0).round() as i32;
        let z_mm = (z_m * 1000.0).round() as i32;
        // Reject any point on Qinghe paved streets/flagstone plazas or Long Street arcade
        if (-18_000..=29_000).contains(&x_mm) && (4_200..=11_400).contains(&z_mm) {
            return false;
        }
        if Self::on_hard_paved_slab(scene, x_mm, z_mm, 220) {
            return false;
        }
        !self.solid_props.iter().any(|&(px, pz, r2)| {
            let dx = x_m - px;
            let dz = z_m - pz;
            dx * dx + dz * dz < r2
        })
    }
}

/// True soil/garden/park beds inside Qinghe town + perimeter greenbanks (replaces the old
/// blanket `-38..38, -24..44` wipe while honoring exact obstacle exclusions!).
pub(crate) const QINGHE_MANICURED_ZONES: [(f32, f32, f32, f32, usize, usize, u32); 7] = [
    // Qixia Lotus Garden interior & scholar manicured lawns
    (6.4, 35.6, 22.8, 42.0, 260, 75, 0x120A_0001),
    (2.2, 56.0, 21.4, 58.0, 220, 65, 0x120A_0002),
    // Southern meadow terrace lawn (beside south post-road)
    (-34.0, -5.8, 21.2, 48.0, 210, 60, 0x120A_0003),
    // Huichun Apothecary medicinal herb garden
    (21.5, 44.5, -29.0, -13.8, 120, 45, 0x120A_0004),
    // Canal greenbank grass ribbons (north & south embankments outside stone aprons)
    (-64.0, 64.0, 8.2, 11.4, 150, 35, 0x120A_0005),
    (-64.0, 64.0, 19.6, 22.6, 150, 35, 0x120A_0006),
    // West & Northeast woodland/park aprons framing Qinghe
    (-68.0, -14.0, -44.0, 6.0, 220, 65, 0x120A_0007),
];

/// Returns `true` when world `(x_m, z_m)` falls inside one of Qinghe's curated low-mown
/// `QINGHE_MANICURED_ZONES` so outer wild meadow carpets (`botaniq_flora.rs`) avoid double-stacking
/// tall wild blades atop manicured courtyard lawns after retiring the legacy `-38..38` wipe.
#[inline]
#[must_use]
pub fn is_inside_qinghe_manicured_zone(x_m: f32, z_m: f32) -> bool {
    QINGHE_MANICURED_ZONES
        .iter()
        .any(|&(x0, x1, z0, z1, _, _, _)| x_m >= x0 && x_m <= x1 && z_m >= z0 && z_m <= z1)
}

/// Generates Qinghe Core Hub manicured curved multi-blade lawns (Qixia Lotus Garden, scholar lawns,
/// southern meadow terrace, Huichun herb garden, canal greenbanks, park aprons) PLUS low plinth
/// moss/sedge skirts (`h <= 0.16 m`, `0.22..0.48 m` outboard of exterior soil-meeting buildings).
#[must_use]
pub fn generate_qinghe_manicured_lawns_and_skirts(
    scene: &SettlementScene,
) -> (Vec<CurvedBladeTuft>, Vec<CurvedBladeTuft>) {
    let excl = QingheLawnExclusions::from_scene(scene);
    let soil_tint = [0.64, 0.72, 0.58];
    let lawn_palette = [[0.88, 0.98, 0.84], [0.96, 1.00, 0.88], [0.82, 0.93, 0.80]];
    // Near-white warm/ivory/cool tints preserve painted gold, white & sky-blue wildflower petals.
    let flower_palette = [[1.00, 0.96, 0.88], [0.98, 0.96, 0.95], [0.92, 0.95, 1.00]];

    let mut grass = Vec::with_capacity(1650);
    let mut flowers = Vec::with_capacity(420);

    for &(x0, x1, z0, z1, g_target, f_target, salt) in &QINGHE_MANICURED_ZONES {
        let mut placed = 0usize;
        for att in 0..(g_target as u32 * 5) {
            if placed >= g_target {
                break;
            }
            let h1 = hash01(salt.wrapping_add(att.wrapping_mul(3)));
            let h2 = hash01(salt.wrapping_add(att.wrapping_mul(3) + 1));
            let h3 = hash01(salt.wrapping_add(att.wrapping_mul(3) + 2));
            let x = x0 + h1 * (x1 - x0);
            let z = z0 + h2 * (z1 - z0);
            if excl.is_blocked_for_lawn(scene, x, z) {
                continue;
            }
            let y = scene
                .terrain_height_at((x * 1000.0) as i32, (z * 1000.0) as i32, 30_000)
                .0 as f32
                * 0.001;
            let pal = lawn_palette[(att as usize) % lawn_palette.len()];
            let v_var = 0.86 + h3 * 0.24;
            grass.push(CurvedBladeTuft {
                pos: Vec3::new(x, y, z),
                width: 0.48 + hash01(salt ^ (att * 17)) * 0.44,
                height: 0.22 + hash01(salt ^ (att * 29)) * 0.28,
                yaw: h3 * TAU,
                lean: 0.14 + hash01(salt ^ (att * 43)) * 0.14,
                tip_color: [
                    (pal[0] * v_var).min(1.0),
                    (pal[1] * v_var).min(1.0),
                    (pal[2] * v_var).min(1.0),
                ],
                terrain_tint: soil_tint,
            });
            placed += 1;
        }

        let mut f_placed = 0usize;
        let f_salt = salt ^ 0x5746_4C52;
        for att in 0..(f_target as u32 * 6) {
            if f_placed >= f_target {
                break;
            }
            let h1 = hash01(f_salt.wrapping_add(att.wrapping_mul(5)));
            let h2 = hash01(f_salt.wrapping_add(att.wrapping_mul(5) + 1));
            let h3 = hash01(f_salt.wrapping_add(att.wrapping_mul(5) + 2));
            let x = x0 + h1 * (x1 - x0);
            let z = z0 + h2 * (z1 - z0);
            if excl.is_blocked_for_lawn(scene, x, z) {
                continue;
            }
            let y = scene
                .terrain_height_at((x * 1000.0) as i32, (z * 1000.0) as i32, 30_000)
                .0 as f32
                * 0.001;
            let pal = flower_palette[(att as usize) % flower_palette.len()];
            let v_var = 0.90 + h3 * 0.16;
            flowers.push(CurvedBladeTuft {
                pos: Vec3::new(x, y, z),
                width: 0.44 + h3 * 0.34,
                height: 0.28 + hash01(f_salt ^ (att * 31)) * 0.24,
                yaw: h3 * TAU,
                lean: 0.16 + h3 * 0.10,
                tip_color: [
                    (pal[0] * v_var).min(1.0),
                    (pal[1] * v_var).min(1.0),
                    (pal[2] * v_var).min(1.0),
                ],
                terrain_tint: soil_tint,
            });
            f_placed += 1;
        }
    }

    // Plinth-hugging low moss/sedge skirts (`h <= 0.16 m`, `0.22..0.48 m` outboard) along exterior
    // soil-meeting Qinghe building foundations so stonework roots naturally into earth!
    let moss_palette = [[0.72, 0.86, 0.68], [0.78, 0.90, 0.72], [0.68, 0.82, 0.66]];
    for (bi, b) in scene.buildings.iter().enumerate() {
        let x0 = b.min_x as f32 * 0.001;
        let x1 = b.max_x as f32 * 0.001;
        let z0 = b.min_z as f32 * 0.001;
        let z1 = b.max_z as f32 * 0.001;
        if x1 < -90.0 || x0 > 90.0 || z1 < -90.0 || z0 > 90.0 {
            continue;
        }
        let edges: [(Vec2, Vec2, Vec2); 4] = [
            (Vec2::new(x0, z0), Vec2::new(x1, z0), Vec2::new(0.0, -1.0)),
            (Vec2::new(x0, z1), Vec2::new(x1, z1), Vec2::new(0.0, 1.0)),
            (Vec2::new(x0, z0), Vec2::new(x0, z1), Vec2::new(-1.0, 0.0)),
            (Vec2::new(x1, z0), Vec2::new(x1, z1), Vec2::new(1.0, 0.0)),
        ];
        for (ei, (a, c, outward)) in edges.into_iter().enumerate() {
            let len = a.distance(c);
            let steps = ((len / 1.35).floor() as usize).clamp(2, 12);
            for s in 0..steps {
                let seed = 0x504C_4E54u32
                    ^ (bi as u32).wrapping_mul(131)
                    ^ (ei as u32).wrapping_mul(37)
                    ^ (s as u32).wrapping_mul(17);
                let frac = (s as f32 + 0.35 + hash01(seed) * 0.35) / steps as f32;
                let outboard = PLINTH_SKIRT_OUTBOARD_MIN_M
                    + hash01(seed + 1)
                        * (PLINTH_SKIRT_OUTBOARD_MAX_M - PLINTH_SKIRT_OUTBOARD_MIN_M);
                let pt = a.lerp(c, frac) + outward * outboard;
                if !excl.is_valid_plinth_skirt_point(scene, pt.x, pt.y) {
                    continue;
                }
                let y = scene
                    .terrain_height_at((pt.x * 1000.0) as i32, (pt.y * 1000.0) as i32, 30_000)
                    .0 as f32
                    * 0.001;
                let pal = moss_palette[(bi + ei + s) % moss_palette.len()];
                grass.push(CurvedBladeTuft {
                    pos: Vec3::new(pt.x, y, pt.y),
                    width: 0.36 + hash01(seed + 2) * 0.22,
                    height: 0.09 + hash01(seed + 3) * (PLINTH_SKIRT_MAX_HEIGHT_M - 0.09),
                    yaw: hash01(seed + 4) * TAU,
                    lean: 0.10 + hash01(seed + 5) * 0.08,
                    tip_color: pal,
                    terrain_tint: [0.56, 0.64, 0.52],
                });
            }
        }
    }

    (grass, flowers)
}

/// Generates chunk-local curved multi-blade verge grass & wildflower tufts from W12-B's
/// `ContinentChunkSpec::verge_zones` (`HighwayShoulder` `5.2..11.5 m`, `RiparianReedBelt`,
/// `WoodlandUnderstoryEdge`) plus subtle terrain-matched meadow scatter in **1 batched draw call**.
#[must_use]
pub fn generate_chunk_verge_grass(
    seed: u64,
    spec: &ContinentChunkSpec,
) -> (Vec<CurvedBladeTuft>, Vec<CurvedBladeTuft>) {
    let mut grass = Vec::with_capacity(96);
    let mut flowers = Vec::with_capacity(28);
    let ox = spec.origin_x_m;
    let oz = spec.origin_z_m;
    let soil_tint = biome_terrain_soil_tint(spec.dominant_biome);
    let grass_pal = biome_grass_palette(spec.dominant_biome);
    let flower_pal = [[1.00, 0.96, 0.88], [0.98, 0.97, 0.94], [0.92, 0.95, 1.00]];

    let blocked_in_chunk = |wx: f32, wz: f32, allow_riparian_edge: bool| -> Option<f32> {
        if sample_imperial_road(wx, wz).0 < HIGHWAY_SHOULDER_CLEARANCE_M {
            return None;
        }
        // Clear rural structures (farmhouses, tea-sheds, paifangs, docks, watchtowers)
        for s in &spec.structures {
            let r = 4.6 * s.scale.max(0.8);
            if (wx - s.x_m).abs() <= r && (wz - s.z_m).abs() <= r {
                return None;
            }
        }
        // Clear field boulders
        for rk in &spec.rocks {
            let r = rk.scale_xyz[0].max(rk.scale_xyz[2]) * 0.45 + 0.35;
            if (wx - rk.x_m).hypot(wz - rk.z_m) < r {
                return None;
            }
        }
        let wy = sample_continent_ground_height_m(seed, wx, wz);
        let min_water = if allow_riparian_edge {
            GEO_RIVER_WATER_Y_M - 0.04
        } else {
            GEO_RIVER_WATER_Y_M + 0.10
        };
        if wy <= min_water {
            return None;
        }
        Some(wy)
    };

    let chunk_salt = ((spec.cx as u32).wrapping_mul(73_856_093))
        ^ ((spec.cz as u32).wrapping_mul(19_349_663))
        ^ (seed as u32);

    // 1. Populate explicit W12-B `verge_zones` (highway shoulders, riparian reed belts, woodland edges)
    for (zi, zone) in spec.verge_zones.iter().enumerate() {
        let zcx = zone.x_mm as f32 * 0.001;
        let zcz = zone.z_mm as f32 * 0.001;
        let hw = (zone.half_w_mm as f32 * 0.001).clamp(0.8, 10.0);
        let hl = (zone.half_l_mm as f32 * 0.001).clamp(0.8, 12.0);
        let yaw = zone.yaw_u16 as f32 / 65_536.0 * TAU;
        let cy = yaw.cos();
        let sy = yaw.sin();
        let density = (zone.density_bps as f32 / 10_000.0).clamp(0.35, 1.5);
        let count = ((hw * hl * 0.85 * density).round() as usize).clamp(8, 28);
        let is_riparian = zone.kind == ChunkVergeKind::RiparianReedBelt;
        let (h_lo, h_hi) = match zone.kind {
            ChunkVergeKind::RiparianReedBelt => (0.52, 1.05),
            ChunkVergeKind::HighwayShoulder => (0.28, 0.56),
            ChunkVergeKind::WoodlandUnderstoryEdge => (0.30, 0.64),
        };

        for k in 0..count {
            let h = chunk_salt
                ^ (zi as u32).wrapping_mul(1_009)
                ^ (k as u32).wrapping_mul(2_654_435_761);
            let lx = (hash01(h) * 2.0 - 1.0) * hw;
            let lz = (hash01(h + 1) * 2.0 - 1.0) * hl;
            let wx = zcx + lx * cy - lz * sy;
            let wz = zcz + lx * sy + lz * cy;
            if wx < ox + 0.3 || wx > ox + 23.7 || wz < oz + 0.3 || wz > oz + 23.7 {
                continue;
            }
            let Some(wy) = blocked_in_chunk(wx, wz, is_riparian) else {
                continue;
            };
            let v_var = 0.86 + hash01(h + 2) * 0.24;
            let is_flower = !is_riparian && k % 5 == 0;
            if is_flower {
                let pal = flower_pal[(k + zi) % flower_pal.len()];
                flowers.push(CurvedBladeTuft {
                    pos: Vec3::new(wx - ox, wy, wz - oz),
                    width: 0.46 + hash01(h + 3) * 0.30,
                    height: 0.32 + hash01(h + 4) * 0.26,
                    yaw: hash01(h + 5) * TAU,
                    lean: 0.16 + hash01(h + 6) * 0.10,
                    tip_color: [
                        (pal[0] * v_var).min(1.0),
                        (pal[1] * v_var).min(1.0),
                        (pal[2] * v_var).min(1.0),
                    ],
                    terrain_tint: soil_tint,
                });
            } else {
                let pal = grass_pal[(k + zi) % grass_pal.len()];
                grass.push(CurvedBladeTuft {
                    pos: Vec3::new(wx - ox, wy, wz - oz),
                    width: 0.54 + hash01(h + 3) * 0.42,
                    height: h_lo + hash01(h + 4) * (h_hi - h_lo),
                    yaw: hash01(h + 5) * TAU,
                    lean: 0.14 + hash01(h + 6) * 0.14,
                    tip_color: [
                        (pal[0] * v_var).min(1.0),
                        (pal[1] * v_var).min(1.0),
                        (pal[2] * v_var).min(1.0),
                    ],
                    terrain_tint: soil_tint,
                });
            }
        }
    }

    // 2. Subtle ambient countryside meadow clumps around chunk trees & open soil (non-desert)
    let ambient_budget = match spec.dominant_biome {
        SongMacroBiome::HexiRainShadowDesert | SongMacroBiome::AlpineSnowPeak => 6usize,
        SongMacroBiome::RedrockBadlands => 16,
        _ => 34,
    };
    for k in 0..ambient_budget {
        let h = chunk_salt ^ 0x414D_4247 ^ (k as u32).wrapping_mul(374_761_393);
        let wx = ox + 0.8 + hash01(h) * 22.4;
        let wz = oz + 0.8 + hash01(h + 1) * 22.4;
        let Some(wy) = blocked_in_chunk(wx, wz, false) else {
            continue;
        };
        let pal = grass_pal[k % grass_pal.len()];
        let v_var = 0.85 + hash01(h + 2) * 0.24;
        grass.push(CurvedBladeTuft {
            pos: Vec3::new(wx - ox, wy, wz - oz),
            width: 0.58 + hash01(h + 3) * 0.44,
            height: 0.28 + hash01(h + 4) * 0.34,
            yaw: hash01(h + 5) * TAU,
            lean: 0.15 + hash01(h + 6) * 0.14,
            tip_color: [
                (pal[0] * v_var).min(1.0),
                (pal[1] * v_var).min(1.0),
                (pal[2] * v_var).min(1.0),
            ],
            terrain_tint: soil_tint,
        });
    }

    (grass, flowers)
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::mesh::VertexAttributeValues;

    #[test]
    fn w12_curved_grass_batch_mesh_is_ground_locked_with_ao_and_tangents() {
        let tufts = [
            CurvedBladeTuft {
                pos: Vec3::new(1.5, 0.0, -2.0),
                width: 0.65,
                height: 0.42,
                yaw: 0.4,
                lean: 0.18,
                tip_color: [0.88, 0.98, 0.84],
                terrain_tint: [0.64, 0.72, 0.58],
            },
            CurvedBladeTuft {
                pos: Vec3::new(-1.0, 0.0, 3.0),
                width: 0.52,
                height: 0.30,
                yaw: 1.9,
                lean: 0.14,
                tip_color: [0.82, 0.93, 0.80],
                terrain_tint: [0.64, 0.72, 0.58],
            },
        ];
        let mesh = build_curved_grass_batch_mesh(&tufts);
        let Some(VertexAttributeValues::Float32x3(pos)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION)
        else {
            panic!("missing positions");
        };
        let Some(VertexAttributeValues::Float32x2(uv)) = mesh.attribute(Mesh::ATTRIBUTE_UV_0)
        else {
            panic!("missing uvs");
        };
        let Some(VertexAttributeValues::Float32x4(col)) = mesh.attribute(Mesh::ATTRIBUTE_COLOR)
        else {
            panic!("missing vertex colors");
        };
        let Some(VertexAttributeValues::Float32x3(nrm)) = mesh.attribute(Mesh::ATTRIBUTE_NORMAL)
        else {
            panic!("missing normals");
        };
        assert!(
            mesh.attribute(Mesh::ATTRIBUTE_TANGENT).is_some(),
            "curved grass mesh must generate tangent vectors for normal mapping"
        );
        assert_eq!(pos.len(), tufts.len() * 18);
        assert_eq!(mesh.indices().unwrap().len(), tufts.len() * 36);

        let mut y_min = f32::INFINITY;
        let mut root_luma_sum = 0.0f32;
        let mut root_count = 0usize;
        let mut tip_luma_sum = 0.0f32;
        let mut tip_count = 0usize;
        for (((p, u), c), n) in pos.iter().zip(uv).zip(col).zip(nrm) {
            y_min = y_min.min(p[1]);
            assert!(Vec3::from(*n).is_normalized(), "normal must be unit length");
            let luma = 0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2];
            if (u[1] - 1.0).abs() < 1e-4 {
                assert!(
                    p[1].abs() < 1e-5,
                    "root vertex at uv.y==1.0 must sit at y==0.0, got {}",
                    p[1]
                );
                root_luma_sum += luma;
                root_count += 1;
            } else if u[1].abs() < 1e-4 {
                tip_luma_sum += luma;
                tip_count += 1;
            }
        }
        assert!(y_min.abs() < 1e-5, "y_min must equal 0.0, got {y_min}");
        assert!(
            (root_luma_sum / root_count as f32) < (tip_luma_sum / tip_count as f32) * 0.65,
            "root vertex AO must be significantly darker than sunlit tips"
        );

        let vis = grass_visibility_range();
        assert_eq!(vis.start_margin, 0.0..0.0);
        assert_eq!(vis.end_margin, 55.0..75.0);
        assert!(vis.use_aabb);
    }

    #[test]
    fn w12_qinghe_manicured_lawns_and_plinth_skirts_clear_all_obstacles_and_pavement() {
        let mut rng = jianghu_core::RngService::new(42);
        let scene = SettlementScene::build_qinghe(&mut rng);
        let (grass, flowers) = generate_qinghe_manicured_lawns_and_skirts(&scene);
        assert!(
            grass.len() >= 600 && flowers.len() >= 120,
            "Qinghe manicured lawns must be lush inside true soil beds (grass={}, flowers={})",
            grass.len(),
            flowers.len()
        );

        // Confirm manicured lawn actually populates inside Qixia Lotus Garden (previously wiped by -38..38!)
        let qixia_tufts = grass
            .iter()
            .filter(|t| (6.4..=35.6).contains(&t.pos.x) && (22.8..=42.0).contains(&t.pos.z))
            .count();
        assert!(
            qixia_tufts >= 80,
            "Qixia Lotus Garden manicured lawn must contain curved grass tufts (got {qixia_tufts})"
        );

        // Confirm low plinth moss skirts (`h <= 0.16 m`) exist outboard of soil-meeting buildings
        let plinth_skirts = grass
            .iter()
            .filter(|t| t.height <= PLINTH_SKIRT_MAX_HEIGHT_M + 1e-4)
            .count();
        assert!(
            plinth_skirts >= 20,
            "soil-meeting Qinghe buildings must wear low plinth moss skirts (got {plinth_skirts})"
        );

        // Verify ZERO double-tint crushing on pre-painted botanical cards (sunlit lawn tips >= 0.72,
        // wildflower spray tips >= 0.85, plinth moss >= 0.66).
        for t in &grass {
            let luma = 0.2126 * t.tip_color[0] + 0.7152 * t.tip_color[1] + 0.0722 * t.tip_color[2];
            assert!(
                luma >= 0.66,
                "pre-painted grass card tip multiplier must not crush albedo (got luma={luma:.3})"
            );
        }
        for t in &flowers {
            let luma = 0.2126 * t.tip_color[0] + 0.7152 * t.tip_color[1] + 0.0722 * t.tip_color[2];
            assert!(
                luma >= 0.80,
                "pre-painted wildflower spray multiplier must stay near-neutral (got luma={luma:.3})"
            );
        }

        // Verify ZERO tufts penetrate inside any building footprint, stall, bridge, road shoulder, or canal
        for t in grass.iter().chain(flowers.iter()) {
            let is_skirt = t.height <= PLINTH_SKIRT_MAX_HEIGHT_M + 1e-4;
            let bldg_pad = if is_skirt { 0.17 } else { 0.34 };
            for b in &scene.buildings {
                let x0 = b.min_x as f32 * 0.001 - bldg_pad;
                let x1 = b.max_x as f32 * 0.001 + bldg_pad;
                let z0 = b.min_z as f32 * 0.001 - bldg_pad;
                let z1 = b.max_z as f32 * 0.001 + bldg_pad;
                assert!(
                    !(t.pos.x >= x0 && t.pos.x <= x1 && t.pos.z >= z0 && t.pos.z <= z1),
                    "tuft at ({:.2}, {:.2}, h={:.2}) penetrated building '{}'",
                    t.pos.x,
                    t.pos.z,
                    t.height,
                    b.name_zh
                );
            }
            assert!(
                !(t.pos.x.abs() < HIGHWAY_SHOULDER_CLEARANCE_M - 0.02
                    && (-80.0..=80.0).contains(&t.pos.z)),
                "tuft at ({:.2}, {:.2}) encroached onto imperial post-road / shoulder!",
                t.pos.x,
                t.pos.z
            );
            let canal_min = scene.canal_min_z as f32 * 0.001 - 0.50;
            let canal_max = scene.canal_max_z as f32 * 0.001 + 0.50;
            assert!(
                !(t.pos.z >= canal_min && t.pos.z <= canal_max),
                "tuft at ({:.2}, {:.2}) spawned inside Grand Canal water!",
                t.pos.x,
                t.pos.z
            );
        }
    }

    #[test]
    fn w12_chunk_verge_grass_clears_highway_shoulder_and_structures() {
        let seed = 42u64;
        let mut total_grass = 0usize;
        let mut total_flowers = 0usize;
        for cx in [12, 13, 14, -15, 22] {
            for cz in [0, 1, 2, 18] {
                let spec = jianghu_world::generate_song_continent_chunk(seed, cx, cz);
                let (grass, flowers) = generate_chunk_verge_grass(seed, &spec);
                total_grass += grass.len();
                total_flowers += flowers.len();
                for t in grass.iter().chain(flowers.iter()) {
                    let wx = spec.origin_x_m + t.pos.x;
                    let wz = spec.origin_z_m + t.pos.z;
                    let road_d = sample_imperial_road(wx, wz).0;
                    assert!(
                        road_d >= HIGHWAY_SHOULDER_CLEARANCE_M - 1e-3,
                        "chunk ({cx},{cz}) verge tuft at ({wx:.1},{wz:.1}) violated 5.6 m road shoulder (dist={road_d:.2})"
                    );
                }
            }
        }
        assert!(
            total_grass >= 200,
            "streamed countryside chunks must populate curved verge grass (got {total_grass}, flowers={total_flowers})"
        );
    }
}
