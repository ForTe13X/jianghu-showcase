//! M37 Async Ring 2 (`96 m`) & Ring 3 (`384 m`) Distant Terrain Clipmap Streaming
//!
//! Adapted directly from `bevy-survival-lab/crates/bevy_client/src/assembly_view/distant_lod.rs` (`P3.7`/`v20`):
//! - **Ring 2:** `96 m` macro-cells (`12 m` terrain step, `>= 576 m` radius) with `-14 m` outer cliff skirts
//!   and watertight Ring 2 ↔ Ring 3 T-junction border snapping.
//! - **Ring 3:** `384 m` macro-cells (`48 m` terrain step, `>= 1,920 m` radius = `3.84 km` across)
//!   sampling Jianghu's deterministic `24 km × 24 km` Northern Song Macro-PCG Continent Spine
//!   (`sample_continent_vertex`) asynchronously on `AsyncComputeTaskPool` within strict frame commit budgets.
//! - Replaces the old static `spawn_distant_karst_mountains` cones with continuous real-geology mountain
//!   chains, rain-shadow Hexi desert dunes, Jiangnan karst ridges, and snow-capped alpine horizons.

use std::collections::VecDeque;
use std::time::{Duration, Instant};

use bevy::{
    asset::RenderAssetUsages,
    light::NotShadowCaster,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
    tasks::{AsyncComputeTaskPool, Task, block_on, futures_lite::future},
};
use jianghu_world::{SongMacroBiome, sample_continent_vertex};
use rustc_hash::FxHashMap;

use crate::{
    SimRes,
    textures::{
        ProceduralTextures, SongMacroTerrainExt, SongMacroTerrainMaterial, SongMacroTerrainParams,
    },
    world_render::{CameraMode, OverworldGroundSlab},
};

pub const RING2_CELL_M: i32 = 96;
pub const RING3_CELL_M: i32 = RING2_CELL_M * 4; // 384 m
/// M75 (`survival-lab v39` Seamless Open-World Horizon):
/// Ring 3 sweeps `c3 - 8 .. c3 + 8` (`16 × 384 m = 6,144 m` = **`6.14 km` seamless horizon diameter**!)
pub const RING3_HALF_CELLS: i32 = 8;
pub const RING3_HORIZON_DIAMETER_M: i32 = RING3_CELL_M * (RING3_HALF_CELLS * 2); // 6,144 m (6.14 km)
pub const MAX_INFLIGHT_LOD_TASKS: usize = 12;
pub const MAX_LOD_COMMITS_PER_FRAME: usize = 10;
pub const LOD_COMMIT_BUDGET: Duration = Duration::from_micros(600);

const RING2_SUBDIV: usize = 8; // 12 m step
const RING3_SUBDIV: usize = 8; // 48 m step
// Wave-11 (`V8`): Lower Ring-2 terrain bias `-0.18 -> -0.55 m` so coarse 12 m chords never poke
// through concave valley floors as smooth untextured green ovals (`odyssey_05/11/14/15`, `living_15`).
const TERRAIN_Y_BIAS: f32 = -0.55;
const RING2_SKIRT_DROP_M: f32 = 14.0;
/// Hero hub inner exclusion box: skip Ring 2 cells strictly inside the `±248 m` handcrafted hub.
const HUB_EXCLUDE_HALF_M: i32 = 248;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum LodRing {
    Ring2,
    Ring3,
}

impl LodRing {
    pub const fn cell_size_m(self) -> i32 {
        match self {
            Self::Ring2 => RING2_CELL_M,
            Self::Ring3 => RING3_CELL_M,
        }
    }

    pub const fn step_m(self) -> i32 {
        match self {
            Self::Ring2 => RING2_CELL_M / RING2_SUBDIV as i32,
            Self::Ring3 => RING3_CELL_M / RING3_SUBDIV as i32,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct DistantCellKey {
    pub ring: LodRing,
    pub cell: IVec2,
    /// Bitmask of Ring 2 outer edges touching Ring 3 (`N=1, E=2, S=4, W=8`).
    pub border_mask: u8,
}

impl DistantCellKey {
    pub const fn world_origin(self) -> IVec2 {
        let size = self.ring.cell_size_m();
        IVec2::new(
            self.cell.x.saturating_mul(size),
            self.cell.y.saturating_mul(size),
        )
    }
}

mod hillside;
#[path = "horizon_landmarks.rs"]
pub(crate) mod horizon_landmarks;
#[allow(unused_imports)]
pub use horizon_landmarks::{
    ActiveHorizonBeaconTarget, BuiltHorizonLandmarkMeshes, HORIZON_PROXY_CROSSFADE_START_M,
    HORIZON_PROXY_MAX_DIST_M, HORIZON_PROXY_MIN_DIST_M, HorizonBeaconSpire, HorizonLandmarkClass,
    HorizonLandmarkProxy, HorizonLandmarkSpec, HorizonLandmarkSyncParams, HorizonLandmarksState,
    HorizonWindRibbonWisp, WUCHANG_YELLOW_CRANE_MIN_SPIRE_M, all_18_horizon_landmark_specs,
    build_horizon_landmark_meshes, compute_horizon_proxy_opacity, resolve_beacon_target_world_pos,
};

pub struct BuiltDistantCell {
    pub key: DistantCellKey,
    pub world_origin: IVec2,
    pub mesh: Mesh,
    pub triangle_count: usize,
    woodland: Option<Mesh>,
}

#[derive(Component)]
pub struct DistantLodCellEntity;

type Address = (LodRing, IVec2);
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Tile {
    key: DistantCellKey,
    entity: Entity,
    triangles: usize,
}
type VisibleCells = FxHashMap<Address, Tile>;

/// The old surface remains whole while its replacement travels through
/// queued -> building -> staged. No frame scans the desired set to
/// rediscover work that has already completed on a worker.
#[derive(Default)]
struct Shift {
    queued: VecDeque<DistantCellKey>,
    building: VecDeque<Task<BuiltDistantCell>>,
    staged: Vec<Tile>,
    retire: Vec<Address>,
}

impl Shift {
    fn plan(visible: &VisibleCells, player_m: IVec2) -> Self {
        let mut outgoing = visible.clone();
        let mut queued = VecDeque::new();
        for (ring, cell, border_mask) in desired_ring_cells(player_m) {
            let key = DistantCellKey {
                ring,
                cell,
                border_mask,
            };
            let at = (ring, cell);
            if visible.get(&at).is_some_and(|tile| tile.key == key) {
                outgoing.remove(&at);
            } else {
                queued.push_back(key);
            }
        }
        Self {
            queued,
            retire: outgoing.into_keys().collect(),
            ..default()
        }
    }

    fn launch(&mut self, seed: u64) {
        if self.queued.is_empty() {
            return;
        }
        let pool = AsyncComputeTaskPool::get();
        while self.building.len() < MAX_INFLIGHT_LOD_TASKS {
            let Some(key) = self.queued.pop_front() else {
                break;
            };
            self.building
                .push_back(pool.spawn(async move { build_distant_cell_cpu(seed, key) }));
        }
    }

    fn ready(&mut self) -> Option<BuiltDistantCell> {
        let task = self.building.front_mut()?;
        let built = block_on(future::poll_once(task))?;
        self.building.pop_front();
        Some(built)
    }
}

#[derive(Resource)]
pub struct DistantLodState {
    seed: u64,
    last_player_cell: IVec2,
    surface: Entity,
    spawned: VisibleCells,
    shift: Shift,
    material: Handle<SongMacroTerrainMaterial>,
    pub total_committed_cells: u64,
    /// Resident surface and trees. Staging or revisiting a cell adds no debt.
    pub total_triangles: usize,
}

impl DistantLodState {
    fn new(
        commands: &mut Commands,
        seed: u64,
        player_m: IVec2,
        material: Handle<SongMacroTerrainMaterial>,
    ) -> Self {
        // Underground visibility belongs only to this root. The world
        // system must never force a half-built cell visible.
        let surface = commands
            .spawn((
                OverworldGroundSlab,
                Transform::IDENTITY,
                Visibility::Inherited,
            ))
            .id();
        Self {
            seed,
            last_player_cell: player_cell(player_m),
            surface,
            spawned: default(),
            shift: default(),
            material,
            total_committed_cells: 0,
            total_triangles: 0,
        }
    }

    fn retarget(
        &mut self,
        commands: &mut Commands,
        meshes: &mut Assets<Mesh>,
        player_m: IVec2,
        jumped_macro: bool,
    ) {
        // Turning back can supersede a shift while its jobs are running.
        // Drop the old jobs, retire only their hidden output, and diff
        // against the last complete surface (including the border mask).
        for tile in self.shift.staged.drain(..) {
            commands.entity(tile.entity).despawn();
        }
        self.shift = Shift::plan(&self.spawned, player_m);
        if jumped_macro {
            // Prime startup and long fast travel in the same frame.
            while let Some(key) = self.shift.queued.pop_front() {
                let built = build_distant_cell_cpu(self.seed, key);
                self.install(commands, meshes, built);
            }
            self.publish(commands);
        }
    }

    // Initialization and asynchronous commits own the same optional
    // child. Removing or replacing the tile reclaims both handles together.
    fn install(
        &mut self,
        commands: &mut Commands,
        meshes: &mut Assets<Mesh>,
        cell: BuiltDistantCell,
    ) -> Entity {
        let origin = cell.world_origin.as_vec2();

        let root = commands
            .spawn((
                DistantLodCellEntity,
                ChildOf(self.surface),
                Visibility::Hidden,
                Mesh3d(meshes.add(cell.mesh)),
                MeshMaterial3d(self.material.clone()),
                Transform::from_xyz(origin.x, 0., origin.y),
                NotShadowCaster,
            ))
            .id();
        if let Some(stand) = cell.woodland {
            commands.spawn((
                ChildOf(root),
                Mesh3d(meshes.add(stand)),
                MeshMaterial3d(self.material.clone()),
                bevy::camera::visibility::VisibilityRange {
                    start_margin: 100.0..145.0,
                    end_margin: 390.0..480.0,
                    use_aabb: true,
                },
                NotShadowCaster,
            ));
        }
        self.shift.staged.push(Tile {
            key: cell.key,
            entity: root,
            triangles: cell.triangle_count,
        });
        root
    }

    fn publish(&mut self, commands: &mut Commands) {
        debug_assert!(self.shift.queued.is_empty() && self.shift.building.is_empty());
        for at in self.shift.retire.drain(..) {
            let outgoing = self.spawned.remove(&at).expect("outgoing terrain cell");
            self.total_triangles -= outgoing.triangles;
            commands.entity(outgoing.entity).despawn();
        }

        self.total_committed_cells += self.shift.staged.len() as u64;
        for tile in self.shift.staged.drain(..) {
            commands.entity(tile.entity).insert(Visibility::Inherited);
            self.total_triangles += tile.triangles;
            self.spawned.insert((tile.key.ring, tile.key.cell), tile);
        }
    }

    fn follow(&mut self, commands: &mut Commands, meshes: &mut Assets<Mesh>, player_m: IVec2) {
        let cell = player_cell(player_m);
        if cell != self.last_player_cell {
            let previous = std::mem::replace(&mut self.last_player_cell, cell);
            if ring_origin(player_m) != ring_origin(previous * RING2_CELL_M) {
                let jumped_macro = (previous - cell).abs().max_element() >= 6;
                self.retarget(commands, meshes, player_m, jumped_macro);
            }
        }
        if self.shift.queued.is_empty() && self.shift.building.is_empty() {
            // Give the last staged meshes a draw to upload. Then swap the
            // complete pair of rings in one deferred command flush.
            if !self.shift.staged.is_empty() || !self.shift.retire.is_empty() {
                self.publish(commands);
            }
            return;
        }
        self.shift.launch(self.seed);
        let started = Instant::now();
        for i in 0..MAX_LOD_COMMITS_PER_FRAME {
            if i > 0 && started.elapsed() >= LOD_COMMIT_BUDGET {
                break;
            }
            let Some(built) = self.shift.ready() else {
                break;
            };
            self.install(commands, meshes, built);
        }
    }

    pub fn ring_counts(&self) -> (usize, usize) {
        let mut r2 = 0;
        let mut r3 = 0;
        for &(ring, _) in self.spawned.keys() {
            match ring {
                LodRing::Ring2 => r2 += 1,
                LodRing::Ring3 => r3 += 1,
            }
        }
        (r2, r3)
    }
}

fn player_cell(p: IVec2) -> IVec2 {
    IVec2::new(p.x.div_euclid(RING2_CELL_M), p.y.div_euclid(RING2_CELL_M))
}

fn ring_origin(p: IVec2) -> IVec2 {
    let half = RING3_CELL_M / 2;
    IVec2::new(
        (p.x + half).div_euclid(RING3_CELL_M),
        (p.y + half).div_euclid(RING3_CELL_M),
    )
}

/// Computes the deterministic Ring 2 (`96 m`, `>= 576 m` radius) + Ring 3 (`384 m`, `>= 2.88 km`
/// radius / **`6.14 km` diameter** per `survival-lab v39`!) macro-cell grid aligned to `RING3_CELL_M`
/// boundaries so Ring 2 ↔ Ring 3 shared edges snap watertight with zero T-junction cracks.
pub fn desired_ring_cells(player_m: IVec2) -> Vec<(LodRing, IVec2, u8)> {
    let IVec2 { x: c3x, y: c3z } = ring_origin(player_m);

    let r2_min_x3 = c3x - 2;
    let r2_max_x3 = c3x + 2;
    let r2_min_z3 = c3z - 2;
    let r2_max_z3 = c3z + 2;

    let r3_min_x3 = c3x - RING3_HALF_CELLS;
    let r3_max_x3 = c3x + RING3_HALF_CELLS;
    let r3_min_z3 = c3z - RING3_HALF_CELLS;
    let r3_max_z3 = c3z + RING3_HALF_CELLS;

    let r2_min_x = r2_min_x3 * 4;
    let r2_max_x = r2_max_x3 * 4;
    let r2_min_z = r2_min_z3 * 4;
    let r2_max_z = r2_max_z3 * 4;

    let mut out = Vec::with_capacity(256 + 240);
    for mz in r2_min_z..r2_max_z {
        for mx in r2_min_x..r2_max_x {
            let min_x = mx * RING2_CELL_M;
            let max_x = min_x + RING2_CELL_M;
            let min_z = mz * RING2_CELL_M;
            let max_z = min_z + RING2_CELL_M;
            // Skip Ring 2 cells strictly inside the handcrafted M1–M36 Hero Hub (`±248 m`).
            if min_x >= -HUB_EXCLUDE_HALF_M
                && max_x <= HUB_EXCLUDE_HALF_M
                && min_z >= -HUB_EXCLUDE_HALF_M
                && max_z <= HUB_EXCLUDE_HALF_M
            {
                continue;
            }
            let mut border_mask = 0u8;
            if mz == r2_min_z {
                border_mask |= 1 << 0; // North
            }
            if mx == r2_max_x - 1 {
                border_mask |= 1 << 1; // East
            }
            if mz == r2_max_z - 1 {
                border_mask |= 1 << 2; // South
            }
            if mx == r2_min_x {
                border_mask |= 1 << 3; // West
            }
            out.push((LodRing::Ring2, IVec2::new(mx, mz), border_mask));
        }
    }

    for nz in r3_min_z3..r3_max_z3 {
        for nx in r3_min_x3..r3_max_x3 {
            if (r2_min_x3..r2_max_x3).contains(&nx) && (r2_min_z3..r2_max_z3).contains(&nz) {
                continue;
            }
            out.push((LodRing::Ring3, IVec2::new(nx, nz), 0));
        }
    }
    out
}

fn biome_vertex_color(biome: SongMacroBiome, elev_m: f32, slope: f32, snow_01: f32) -> [f32; 4] {
    let base = match biome {
        SongMacroBiome::AlpineSnowPeak => [0.76, 0.81, 0.88],
        SongMacroBiome::SubalpineConifer => [0.22, 0.34, 0.28],
        SongMacroBiome::BambooHighland => [0.24, 0.40, 0.27],
        SongMacroBiome::JiangnanAlluvial => [0.30, 0.44, 0.28],
        SongMacroBiome::CentralPlainsLoam => [0.40, 0.45, 0.30],
        SongMacroBiome::HexiRainShadowDesert => [0.74, 0.60, 0.40],
        SongMacroBiome::RedrockBadlands => [0.64, 0.36, 0.24],
        SongMacroBiome::RiverGorge => [0.16, 0.36, 0.38],
    };
    // Expose weathered Song mountain cliff rock on steep faces (>26°) & blend glacial snowline cleanly.
    let rock = [0.42, 0.43, 0.44];
    let rock_t = ((slope - 0.16) / 0.34).clamp(0.0, 0.82);
    let mut r = base[0] * (1.0 - rock_t) + rock[0] * rock_t;
    let mut g = base[1] * (1.0 - rock_t) + rock[1] * rock_t;
    let mut b = base[2] * (1.0 - rock_t) + rock[2] * rock_t;

    let snow_t = (snow_01 * (1.0 - slope * 0.85)).clamp(0.0, 0.92);
    r = r * (1.0 - snow_t) + 0.86 * snow_t;
    g = g * (1.0 - snow_t) + 0.89 * snow_t;
    b = b * (1.0 - snow_t) + 0.94 * snow_t;

    // Subtle *青绿山水* atmospheric mineral-blue elevation stratification
    let haze = (elev_m / 680.0).clamp(0.0, 0.25);
    [
        (r * (1.0 - haze) + 0.36 * haze).clamp(0.04, 0.96),
        (g * (1.0 - haze) + 0.46 * haze).clamp(0.04, 0.96),
        (b * (1.0 - haze) + 0.54 * haze).clamp(0.04, 0.96),
        1.0,
    ]
}

/// Pure CPU builder for one Ring 2 or Ring 3 macro-cell (`AsyncComputeTaskPool`-safe).
pub fn build_distant_cell_cpu(seed: u64, key: DistantCellKey) -> BuiltDistantCell {
    let origin = key.world_origin();
    let size = key.ring.cell_size_m();
    let step = key.ring.step_m();
    let n = (size / step) as usize; // 8
    let stride = n + 1; // 9

    let mut heights = vec![0.0_f32; stride * stride];
    let mut biomes = vec![SongMacroBiome::CentralPlainsLoam; stride * stride];
    let mut snows = vec![0.0_f32; stride * stride];

    for gz in 0..stride {
        let wz = origin.y + gz as i32 * step;
        for gx in 0..stride {
            let wx = origin.x + gx as i32 * step;
            let (s, elev) = sample_continent_vertex(seed, wx, wz);
            let idx = gz * stride + gx;
            heights[idx] = elev + TERRAIN_Y_BIAS;
            biomes[idx] = s.biome;
            snows[idx] = s.snow_01;
        }
    }

    // Watertight Ring 2 <-> Ring 3 border snapping: snap intermediate 12 m vertices to 48 m endpoints.
    if key.ring == LodRing::Ring2 && key.border_mask != 0 {
        let snap_line = |h: &mut [f32], indices: &[usize]| {
            for seg_start in [0usize, 4usize] {
                let h0 = h[indices[seg_start]];
                let h1 = h[indices[seg_start + 4]];
                for k in 1..4 {
                    let t = k as f32 * 0.25;
                    h[indices[seg_start + k]] = h0 + (h1 - h0) * t;
                }
            }
        };
        if key.border_mask & (1 << 0) != 0 {
            let row: Vec<usize> = (0..stride).collect();
            snap_line(&mut heights, &row);
        }
        if key.border_mask & (1 << 1) != 0 {
            let col: Vec<usize> = (0..stride).map(|gz| gz * stride + (stride - 1)).collect();
            snap_line(&mut heights, &col);
        }
        if key.border_mask & (1 << 2) != 0 {
            let row: Vec<usize> = (0..stride).map(|gx| (stride - 1) * stride + gx).collect();
            snap_line(&mut heights, &row);
        }
        if key.border_mask & (1 << 3) != 0 {
            let col: Vec<usize> = (0..stride).map(|gz| gz * stride).collect();
            snap_line(&mut heights, &col);
        }
    }

    let step_f = step as f32;
    let uv_scale = if key.ring == LodRing::Ring2 {
        0.085
    } else {
        0.032
    };
    let mut positions = Vec::with_capacity(stride * stride + stride * 4);
    let mut normals = Vec::with_capacity(stride * stride + stride * 4);
    let mut uvs = Vec::with_capacity(stride * stride + stride * 4);
    let mut colors = Vec::with_capacity(stride * stride + stride * 4);
    let mut indices = Vec::with_capacity(n * n * 6 + n * 4 * 6);

    for gz in 0..stride {
        for gx in 0..stride {
            let idx = gz * stride + gx;
            let lx = gx as f32 * step_f;
            let lz = gz as f32 * step_f;
            let h = heights[idx];
            let hl = heights[gz * stride + gx.saturating_sub(1)];
            let hr = heights[gz * stride + (gx + 1).min(stride - 1)];
            let hd = heights[gz.saturating_sub(1) * stride + gx];
            let hu = heights[(gz + 1).min(stride - 1) * stride + gx];
            let dx = if gx == 0 || gx == stride - 1 {
                step_f
            } else {
                step_f * 2.0
            };
            let dz = if gz == 0 || gz == stride - 1 {
                step_f
            } else {
                step_f * 2.0
            };
            let normal = Vec3::new((hl - hr) / dx, 1.0, (hd - hu) / dz).normalize();
            let slope = (1.0 - normal.y).clamp(0.0, 1.0);
            positions.push([lx, h, lz]);
            normals.push(normal.to_array());
            uvs.push([
                (origin.x as f32 + lx) * uv_scale,
                (origin.y as f32 + lz) * uv_scale,
            ]);
            colors.push(biome_vertex_color(biomes[idx], h, slope, snows[idx]));
        }
    }

    for gz in 0..n {
        for gx in 0..n {
            let a = (gz * stride + gx) as u32;
            let b = a + 1;
            let c = ((gz + 1) * stride + gx) as u32;
            let d = c + 1;
            indices.extend_from_slice(&[a, c, b, b, c, d]);
        }
    }

    // Ring 2 `-14 m` outer vertical cliff skirts preventing any sky sliver cracks on steep ridges.
    if key.ring == LodRing::Ring2 && key.border_mask != 0 {
        let mut add_skirt = |edge_indices: &[usize]| {
            let skirt_base = positions.len() as u32;
            for &vi in edge_indices {
                let p = positions[vi];
                positions.push([p[0], p[1] - RING2_SKIRT_DROP_M, p[2]]);
                normals.push(normals[vi]);
                uvs.push(uvs[vi]);
                colors.push(colors[vi]);
            }
            for i in 0..(edge_indices.len() - 1) {
                let t0 = edge_indices[i] as u32;
                let t1 = edge_indices[i + 1] as u32;
                let b0 = skirt_base + i as u32;
                let b1 = skirt_base + (i + 1) as u32;
                indices.extend_from_slice(&[t0, b0, t1, t1, b0, b1]);
            }
        };
        if key.border_mask & (1 << 0) != 0 {
            let row: Vec<usize> = (0..stride).collect();
            add_skirt(&row);
        }
        if key.border_mask & (1 << 1) != 0 {
            let col: Vec<usize> = (0..stride).map(|gz| gz * stride + (stride - 1)).collect();
            add_skirt(&col);
        }
        if key.border_mask & (1 << 2) != 0 {
            let row: Vec<usize> = (0..stride)
                .rev()
                .map(|gx| (stride - 1) * stride + gx)
                .collect();
            add_skirt(&row);
        }
        if key.border_mask & (1 << 3) != 0 {
            let col: Vec<usize> = (0..stride).rev().map(|gz| gz * stride).collect();
            add_skirt(&col);
        }
    }

    let woodland = if key.ring == LodRing::Ring2 {
        hillside::stand(origin, &heights, &biomes)
    } else {
        None
    };
    let triangle_count = indices.len() / 3 + woodland.as_ref().map_or(0, |(_, n)| *n);
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colors);
    mesh.insert_indices(Indices::U32(indices));
    // M42: Generate vertex tangents so `tex.cliff_strata` normal maps actually illuminate distant ridges!
    let _ = mesh.generate_tangents();

    BuiltDistantCell {
        key,
        world_origin: origin,
        mesh,
        triangle_count,
        woodland: woodland.map(|(mesh, _)| mesh),
    }
}

/// Initializes the shared M74 stochastic world-space Song macro-terrain material and synchronously
/// primes the initial Ring 2 (`96 m`) & Ring 3 (`384 m`) horizon around `(0, 0)` with zero pop-in.
pub fn init_distant_lod(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    macro_materials: &mut Assets<SongMacroTerrainMaterial>,
    _tex: &ProceduralTextures,
    seed: u64,
    player_m: IVec2,
) {
    let mat = macro_materials.add(SongMacroTerrainMaterial {
        base: StandardMaterial {
            base_color: Color::WHITE,
            perceptual_roughness: 0.92,
            metallic: 0.0,
            reflectance: 0.20,
            ..default()
        },
        extension: SongMacroTerrainExt {
            macro_cfg: SongMacroTerrainParams {
                season_weather: Vec4::new(0.0, 0.0, 0.22, 0.0),
                // Cool mineral-azure *Qinglv Shanshui* Rayleigh sky scatter tint (linear)
                haze_tint: Vec4::new(0.24, 0.36, 0.48, 0.62),
            },
        },
    });
    let mut state = DistantLodState::new(commands, seed, player_m, mat);
    state.retarget(commands, meshes, player_m, true);
    let (r2, r3) = state.ring_counts();
    println!(
        "[jianghu_distant_lod] primed v39 6.14km horizon: Ring2={r2} (96m) + Ring3={r3} (384m, {}m dia) ({} tris, watertight borders)",
        RING3_HORIZON_DIAMETER_M, state.total_triangles
    );
    commands.insert_resource(state);
    commands.init_resource::<ActiveHorizonBeaconTarget>();
    commands.init_resource::<HorizonLandmarksState>();
}

// Preserve the bank's short fog on people and props. Only the distant
// terrain can have a longer optical path. Fade that exception before
// the camera returns to the open-road profile at the site boundary.
fn lake_air(camera: CameraMode, indoors: bool, x: i32, z: i32) -> f32 {
    let site = jianghu_world::linan::SITE;
    if !camera.is_archviz() || indoors || !site.contains(x, z) {
        return 0.;
    }
    let edge = (x - site.left)
        .min(site.right - x)
        .min(z - site.north)
        .min(site.south - z);
    let t = (edge as f32 / 24_000.).min(1.);
    t * t * (3. - 2. * t)
}

// Avoid dirtying the shared material on every fixed tick. There is no
// time-dependent shader input in this material.
fn apply_climate(
    materials: &mut Assets<SongMacroTerrainMaterial>,
    handle: &Handle<SongMacroTerrainMaterial>,
    season_weather: Vec4,
    haze_tint: Vec4,
) -> bool {
    let Some(old) = materials.get(handle).map(|m| &m.extension.macro_cfg) else {
        return false;
    };
    if old.season_weather == season_weather && old.haze_tint == haze_tint {
        return false;
    }
    if let Some(mut m) = materials.get_mut(handle) {
        m.extension.macro_cfg = SongMacroTerrainParams {
            season_weather,
            haze_tint,
        };
        return true;
    }
    false
}

/// Stream distant cells and limit how much work can reach the scene per frame.
pub fn sync_distant_lod(
    mut commands: Commands,
    sim_res: Res<SimRes>,
    cam_mode: Res<CameraMode>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut macro_materials: ResMut<Assets<SongMacroTerrainMaterial>>,
    mut state: ResMut<DistantLodState>,
    mut horizon_params: horizon_landmarks::HorizonLandmarkSyncParams<'_, '_>,
) {
    let sim = &sim_res.0;
    if crate::tomb_render::is_subterranean_active(sim) {
        horizon_landmarks::hide_horizon_landmarks_subterranean(&mut horizon_params);
        return;
    }
    horizon_landmarks::sync_horizon_landmarks(
        &mut commands,
        sim,
        *cam_mode,
        &mut meshes,
        &mut horizon_params,
    );

    let season_u8 = if sim.festivals.manual_override_ticks > 0 {
        sim.festivals.active as u8
    } else {
        jianghu_sim::weather::SongSeason::from_day(sim.day_count) as u8
    };
    let season_f = f32::from(season_u8);
    let (wetness, mist) = match sim.weather.regime {
        jianghu_sim::WeatherRegime::ClearSunlit => (0.0, 0.24),
        jianghu_sim::WeatherRegime::GoldenAfterglow => (0.0, 0.30),
        jianghu_sim::WeatherRegime::MountainMist => (0.28, 0.72),
        jianghu_sim::WeatherRegime::JiangnanRain => (0.82, 0.62),
        jianghu_sim::WeatherRegime::AlpineSnow => (0.20, 0.52),
        jianghu_sim::WeatherRegime::MonsoonSquall => (0.95, 0.76),
    };
    let lake = lake_air(
        *cam_mode,
        sim.player.is_indoors,
        sim.player.x_mm,
        sim.player.z_mm,
    );
    let haze_tint = match sim.weather.regime {
        jianghu_sim::WeatherRegime::GoldenAfterglow => Vec4::new(0.42, 0.34, 0.28, 0.62),
        jianghu_sim::WeatherRegime::AlpineSnow => Vec4::new(0.36, 0.43, 0.52, 0.68),
        _ => Vec4::new(0.24, 0.36, 0.48, 0.62),
    };
    apply_climate(
        &mut macro_materials,
        &state.material,
        Vec4::new(season_f, wetness, mist, lake),
        haze_tint,
    );

    let player_m = IVec2::new(sim.player.x_mm / 1000, sim.player.z_mm / 1000);
    state.follow(&mut commands, &mut meshes, player_m);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn linan_hills_fade_to_regular_fog_at_every_edge_and_leave_indoors_alone() {
        use jianghu_world::linan::{SITE, X, Z};
        let arch = CameraMode::ArchVizPerspective;
        assert_eq!(lake_air(CameraMode::IsometricOrtho, false, X, Z), 0.);
        assert_eq!(lake_air(arch, true, X, Z), 0.);
        assert_eq!(lake_air(arch, false, 0, 0), 0.);
        assert_eq!(lake_air(arch, false, X, Z), 1.);
        for depth in [-1, 0, 1_000, 12_000, 24_000, 56_000] {
            let left = lake_air(arch, false, SITE.left + depth, Z);
            assert!((0.0..=1.0).contains(&left));
            assert_eq!(left, lake_air(arch, false, SITE.right - depth, Z));
            assert_eq!(left, lake_air(arch, false, X, SITE.north + depth));
            assert_eq!(left, lake_air(arch, false, X, SITE.south - depth));
            if depth <= 0 {
                assert_eq!(left, 0.);
            } else if depth == 12_000 {
                assert_eq!(left, 0.5);
            } else if depth >= 24_000 {
                assert_eq!(left, 1.);
            }
        }
    }

    #[test]
    fn linan_terrain_material_changes_only_on_new_climate_or_view() {
        let mut materials = Assets::<SongMacroTerrainMaterial>::default();
        let mut air = Vec4::new(1., 0., 0.24, 0.);
        let dusk = Vec4::new(0.42, 0.34, 0.28, 0.62);
        let handle = materials.add(SongMacroTerrainMaterial {
            base: StandardMaterial::default(),
            extension: SongMacroTerrainExt {
                macro_cfg: SongMacroTerrainParams {
                    season_weather: air,
                    haze_tint: dusk,
                },
            },
        });
        assert!(!apply_climate(&mut materials, &handle, air, dusk));
        air.w = 1.;
        assert!(apply_climate(&mut materials, &handle, air, dusk));
        assert!(!apply_climate(&mut materials, &handle, air, dusk));
        air.z = 0.76;
        assert!(apply_climate(&mut materials, &handle, air, dusk));
        let snow = Vec4::new(0.36, 0.43, 0.52, 0.68);
        assert!(apply_climate(&mut materials, &handle, air, snow));
        assert!(!apply_climate(&mut materials, &handle, air, snow));
        let result = &materials.get(&handle).unwrap().extension.macro_cfg;
        assert_eq!(result.season_weather, air);
        assert_eq!(result.haze_tint, snow);
    }

    #[test]
    fn m75_v39_seamless_horizon_exceeds_6km_diameter_with_watertight_ring_borders() {
        assert_eq!(RING3_HORIZON_DIAMETER_M, 6_144);
        const {
            assert!(RING3_HORIZON_DIAMETER_M >= 5_000);
        }
        let cells = desired_ring_cells(IVec2::new(2_100, 650)); // Yangzhou Canal macro-region
        let r2_count = cells.iter().filter(|c| c.0 == LodRing::Ring2).count();
        let r3_count = cells.iter().filter(|c| c.0 == LodRing::Ring3).count();
        assert_eq!(r2_count, 256, "full 16x16 Ring-2 macro grid outside hub");
        assert_eq!(
            r3_count, 240,
            "16x16 Ring-3 minus 4x4 Ring-2 center = 240 Ring-3 cells (6.14 km diameter)"
        );

        let mut min_x = i32::MAX;
        let mut max_x = i32::MIN;
        let mut min_z = i32::MAX;
        let mut max_z = i32::MIN;
        for &(ring, cell, _) in &cells {
            if ring == LodRing::Ring3 {
                let x0 = cell.x * RING3_CELL_M;
                let z0 = cell.y * RING3_CELL_M;
                min_x = min_x.min(x0);
                max_x = max_x.max(x0 + RING3_CELL_M);
                min_z = min_z.min(z0);
                max_z = max_z.max(z0 + RING3_CELL_M);
            }
        }
        assert_eq!(max_x - min_x, 6_144);
        assert_eq!(max_z - min_z, 6_144);
        // Verify watertight border masks exist on outer Ring-2 perimeter (16*4 - 4 corners = 60 border cells)
        let bordered = cells
            .iter()
            .filter(|c| c.0 == LodRing::Ring2 && c.2 != 0)
            .count();
        assert_eq!(bordered, 60);
    }

    #[test]
    fn village_replacement_and_turn_back_never_expose_a_partial_hillside() {
        let tea = IVec2::new(7, 315);
        let village = IVec2::new(334, 31);
        let mut world = World::new();
        let mut meshes = Assets::<Mesh>::default();
        let mut state = DistantLodState::new(&mut world.commands(), 42, tea, Handle::default());
        state.retarget(&mut world.commands(), &mut meshes, tea, true);
        world.flush();
        let visible = |s: &DistantLodState, w: &mut World, at: IVec2| {
            let target = desired_ring_cells(at);
            assert_eq!(s.spawned.len(), target.len());
            assert_eq!(
                s.total_triangles,
                s.spawned.values().map(|t| t.triangles).sum::<usize>()
            );
            let mut query = w.query_filtered::<&Visibility, With<DistantLodCellEntity>>();
            assert_eq!(
                query.iter(w).filter(|v| **v != Visibility::Hidden).count(),
                target.len()
            );
            assert_eq!(query.iter(w).count(), target.len() + s.shift.staged.len());
            for (ring, cell, mask) in target {
                let Tile { key, entity, .. } = s.spawned[&(ring, cell)];
                assert_eq!(key.border_mask, mask);
                assert_eq!(w.get::<Visibility>(entity), Some(&Visibility::Inherited));
                assert_eq!(w.get::<ChildOf>(entity).unwrap().parent(), s.surface);
            }
            assert!(w.get::<OverworldGroundSlab>(s.surface).is_some());
        };
        visible(&state, &mut world, tea);
        let initial = state.spawned.clone();
        let count = state.total_committed_cells;
        // Control the completion order here so the reversal always lands
        // in the middle, regardless of how many workers an agent has.
        for cancel in [true, false] {
            state.retarget(&mut world.commands(), &mut meshes, village, false);
            let n = state.shift.queued.len();
            assert_eq!(n, 194);
            for i in 0..if cancel { n / 2 } else { n } {
                let key = state.shift.queued.pop_front().unwrap();
                let built = build_distant_cell_cpu(42, key);
                state.install(&mut world.commands(), &mut meshes, built);
                if i % MAX_LOD_COMMITS_PER_FRAME == 0 {
                    world.flush();
                    visible(&state, &mut world, tea);
                }
            }
            world.flush();
            visible(&state, &mut world, tea);
            if cancel {
                state.retarget(&mut world.commands(), &mut meshes, tea, false);
                assert!(state.shift.queued.is_empty());
                assert_eq!(state.total_committed_cells, count);
                assert_eq!(state.spawned, initial);
                world.flush();
                visible(&state, &mut world, tea);
            } else {
                state.last_player_cell = player_cell(village);
                state.follow(&mut world.commands(), &mut meshes, village);
                world.flush();
                visible(&state, &mut world, village);
                assert_eq!(state.total_committed_cells, count + n as u64);
                assert_eq!(
                    state
                        .spawned
                        .iter()
                        .filter(|(k, v)| initial.get(*k) == Some(*v))
                        .count(),
                    initial.len() - n
                );
            }
        }
        let far = IVec2::new(-2000, 900);
        state.follow(&mut world.commands(), &mut meshes, far);
        world.flush();
        visible(&state, &mut world, far);
    }

    #[test]
    fn w12_fast_travel_install_preserves_woodland_child_entity() {
        let built = build_distant_cell_cpu(
            42,
            DistantCellKey {
                ring: LodRing::Ring2,
                cell: IVec2::new(21, 23),
                border_mask: 0,
            },
        );
        assert!(
            built.woodland.is_some(),
            "Ring-2 forested cell (21, 23) must carry woodland mesh"
        );
        let mut world = World::new();
        let mut meshes = Assets::<Mesh>::default();
        let mut state =
            DistantLodState::new(&mut world.commands(), 42, IVec2::ZERO, Handle::default());
        let root = state.install(&mut world.commands(), &mut meshes, built);
        state.publish(&mut world.commands());
        world.flush();
        let children = world
            .get::<Children>(root)
            .expect("install() must attach woodland child entity to Ring-2 cell");
        assert_eq!(
            children.len(),
            1,
            "forested Ring-2 cell installed on fast-travel must preserve its woodland child"
        );
    }
}
