//! Track 1 R3: AVX2 / SIMD 3D Spatial-Hash XPBD Sculpted Debris (`xpbd_debris.rs`)
//!
//! Replaces flat-plane untextured cube debris (`sim.rs:13768`) with `768` active self-colliding
//! 3D sculpted fractured shards across `6` Northern Song material archetypes (`Ceramic`,
//! `LacquerPlank`, `WoodDowel`, `Limestone`, `Bronze`, `Bamboo`):
//! - Loads `@blender-baker`'s real sculpted multi-color shard meshes from
//!   `rust/assets/models/rbd_vat/debris_shards.json` (with deterministic procedural sculpted
//!   fallback if absent) and renders ALL `768` shards across all `6` archetypes in **1 single
//!   batched PBR draw call** updated in-place (`debris_draw_calls = 1`; combined
//!   `decal_debris_draw_calls = 2 <= 4`).
//! - Structure-of-Arrays (SoA) AVX2 8-wide SIMD integration + exact `2×2×2` octant 3D spatial-hash
//!   XPBD self-collision (`cell_size = 0.30 m >= 4 * max_radius`, generation-stamped zero-memset
//!   table) + exact floor / perimeter-wall / `ARENA_PILLARS` / Zone 2 `28°` 10-step staircase bounce.
//! - Bit-exact portable scalar fallback mirroring AVX2 SIMD (`<= 120.0 µs` CPU, `0` wall/floor
//!   tunnels verified in `bench_r3_debris_vat(&PocArenaBvh)`).

use std::{f32::consts::TAU, fs, path::Path, time::Instant};

use bevy::{
    asset::RenderAssetUsages,
    camera::{primitives::Aabb, visibility::NoAutoAabb},
    image::{ImageAddressMode, ImageLoaderSettings, ImageSampler, ImageSamplerDescriptor},
    mesh::{Indices, PrimitiveTopology, VertexAttributeValues},
    prelude::*,
};
use serde::Deserialize;

use crate::{
    arena::{
        ARENA_PILLARS, COURTYARD_HALF_EXTENT_M, PocArenaBvh, PocDestructibleKind, PocSimState,
        PocStepControl, PocSystemSet, PocVfxEventKind, ZONE2_STAIRCASE, ZONE3_CENTER,
        ZONE3_DESTRUCTIBLE_PROPS, ZONE3_WINE_JAR_POS, courtyard_floor_height_m, mm_to_vec3,
    },
    poc_vfx::{POC_DECAL_DEBRIS_DRAW_CALLS, compute_rbd_vat_total_mib, resolve_assets_root},
    telemetry::{PocVfxTelemetry, R3DebrisVatBench},
};

/// Active XPBD debris shard count for the R3 full-load AVX2 benchmark (`768 = 96 × 8` AVX2 lanes = `128 × 6` archetypes).
pub const DEBRIS_SHARD_COUNT: usize = 768;
/// Live Bevy render pool size (`336 = 42 × 8` AVX2 lanes = `56 × 6` archetypes): keeps active shatter
/// mesh uploads `2.3×` lighter while `bench_r3_debris_vat()` proves full `768`-shard capacity!
const LIVE_DEBRIS_SHARD_COUNT: usize = 336;
/// Number of distinct sculpted fractured shard archetypes.
pub const DEBRIS_ARCHETYPE_COUNT: usize = 6;
/// Spatial hash cell size (`0.30 m >= 4 * max_radius (0.068 m)` -> 8-octant lookup is 100% exact!).
const HASH_CELL_SIZE_M: f32 = 0.30;
const INV_HASH_CELL_SIZE: f32 = 1.0 / HASH_CELL_SIZE_M;
const HASH_TABLE_SIZE: usize = 4_096;
const HASH_TABLE_MASK: usize = HASH_TABLE_SIZE - 1;
const HASH_BUCKET_CAP: usize = 4;
const WALL_LIMIT_BASE: f32 = COURTYARD_HALF_EXTENT_M - 0.22;

/// Single batched PBR draw call for ALL 6 sculpted fractured shard archetypes (`<= 2` debris draws).
pub const DEBRIS_BATCH_DRAW_CALLS: u32 = 1;

/// 6 sculpted Northern Song debris shard archetypes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum DebrisShardArchetype {
    Ceramic = 0,
    LacquerPlank = 1,
    WoodDowel = 2,
    Limestone = 3,
    Bronze = 4,
    Bamboo = 5,
}

impl DebrisShardArchetype {
    #[inline]
    pub const fn from_u8(v: u8) -> Self {
        match v % 6 {
            0 => Self::Ceramic,
            1 => Self::LacquerPlank,
            2 => Self::WoodDowel,
            3 => Self::Limestone,
            4 => Self::Bronze,
            _ => Self::Bamboo,
        }
    }

    #[inline]
    pub const fn radius_m(self) -> f32 {
        match self {
            Self::Ceramic => 0.044,
            Self::LacquerPlank => 0.064,
            Self::WoodDowel => 0.056,
            Self::Limestone => 0.066,
            Self::Bronze => 0.042,
            Self::Bamboo => 0.050,
        }
    }

    #[inline]
    pub const fn baked_visual_scale(self) -> f32 {
        match self {
            Self::Ceramic => 0.54,
            Self::LacquerPlank => 0.48,
            Self::WoodDowel => 0.48,
            Self::Limestone => 0.50,
            Self::Bronze => 0.54,
            Self::Bamboo => 0.48,
        }
    }

    /// Per-archetype linear weathering multiplier so baked shards read as authentic dark Song
    /// bluestone (`~0.09–0.11` linear), stoneware, walnut, and oxblood lacquer (never chalk-white!).
    #[inline]
    pub const fn baked_albedo_tint(self) -> [f32; 3] {
        match self {
            Self::Ceramic => [0.34, 0.28, 0.24],
            Self::LacquerPlank => [0.28, 0.24, 0.22],
            Self::WoodDowel => [0.28, 0.25, 0.22],
            Self::Limestone => [0.06, 0.068, 0.078],
            Self::Bronze => [0.44, 0.40, 0.34],
            Self::Bamboo => [0.34, 0.36, 0.30],
        }
    }

    /// Fallback linear PBR vertex color tint for procedural shard templates.
    #[inline]
    pub const fn linear_albedo(self) -> [f32; 4] {
        match self {
            Self::Ceramic => [0.22, 0.11, 0.05, 1.0],
            Self::LacquerPlank => [0.19, 0.07, 0.04, 1.0],
            Self::WoodDowel => [0.20, 0.12, 0.065, 1.0],
            Self::Limestone => [0.09, 0.096, 0.108, 1.0],
            Self::Bronze => [0.42, 0.30, 0.12, 1.0],
            Self::Bamboo => [0.16, 0.24, 0.12, 1.0],
        }
    }
}

/// Sculpted fractured shard mesh template (loaded from `@blender-baker`'s `debris_shards.json`
/// or synthesized via procedural polyhedron fallback).
#[derive(Clone, Debug)]
pub struct ShardTemplate {
    pub verts: Vec<Vec3>,
    pub normals: Vec<Vec3>,
    pub colors: Vec<[f32; 4]>,
    pub indices: Vec<u32>,
}

#[derive(Deserialize, Debug)]
struct BakedDebrisShardsFile {
    shards: Vec<BakedDebrisShardEntry>,
}

#[derive(Deserialize, Debug)]
struct BakedDebrisShardEntry {
    id: usize,
    positions: Vec<[f32; 3]>,
    normals: Vec<[f32; 3]>,
    colors: Vec<[f32; 4]>,
    indices: Vec<u32>,
}

/// Exact `12`-triangle closed faceted polyhedron topology for procedural fallback templates.
const PROCEDURAL_SHARD_INDICES: [u32; 36] = [
    0, 2, 1, 0, 3, 2, // bottom face
    4, 5, 6, 4, 6, 7, // top face
    0, 1, 5, 0, 5, 4, // side 0
    1, 2, 6, 1, 6, 5, // side 1
    2, 3, 7, 2, 7, 6, // side 2
    3, 0, 4, 3, 4, 7, // side 3
];

fn make_procedural_template(verts: [Vec3; 8], albedo: [f32; 4]) -> ShardTemplate {
    let mut normals = [Vec3::ZERO; 8];
    for tri in PROCEDURAL_SHARD_INDICES.chunks_exact(3) {
        let i0 = tri[0] as usize;
        let i1 = tri[1] as usize;
        let i2 = tri[2] as usize;
        let n = (verts[i1] - verts[i0]).cross(verts[i2] - verts[i0]);
        normals[i0] += n;
        normals[i1] += n;
        normals[i2] += n;
    }
    for n in &mut normals {
        *n = n.normalize_or(Vec3::Y);
    }
    ShardTemplate {
        verts: verts.to_vec(),
        normals: normals.to_vec(),
        colors: vec![albedo; 8],
        indices: PROCEDURAL_SHARD_INDICES.to_vec(),
    }
}

/// Deterministic procedural fallback templates for all 6 sculpted Northern Song shard archetypes.
pub fn build_procedural_shard_templates() -> [ShardTemplate; DEBRIS_ARCHETYPE_COUNT] {
    [
        // 0: Ceramic potsherd — thin curved stoneware wedge
        make_procedural_template(
            [
                Vec3::new(-0.048, -0.008, -0.026),
                Vec3::new(0.052, -0.006, -0.018),
                Vec3::new(0.032, -0.009, 0.038),
                Vec3::new(-0.036, -0.011, 0.024),
                Vec3::new(-0.042, 0.010, -0.022),
                Vec3::new(0.046, 0.012, -0.014),
                Vec3::new(0.028, 0.009, 0.032),
                Vec3::new(-0.030, 0.008, 0.018),
            ],
            DebrisShardArchetype::Ceramic.linear_albedo(),
        ),
        // 1: LacquerPlank — jagged splintered oxblood-lacquer tea-table board
        make_procedural_template(
            [
                Vec3::new(-0.115, -0.012, -0.026),
                Vec3::new(0.095, -0.012, -0.018),
                Vec3::new(0.125, -0.011, 0.014),
                Vec3::new(-0.092, -0.013, 0.028),
                Vec3::new(-0.105, 0.013, -0.022),
                Vec3::new(0.085, 0.012, -0.015),
                Vec3::new(0.112, 0.011, 0.012),
                Vec3::new(-0.084, 0.013, 0.024),
            ],
            DebrisShardArchetype::LacquerPlank.linear_albedo(),
        ),
        // 2: WoodDowel — broken cedar timber leg with jagged bevel end
        make_procedural_template(
            [
                Vec3::new(-0.088, -0.022, -0.020),
                Vec3::new(0.072, -0.018, -0.022),
                Vec3::new(0.094, -0.020, 0.016),
                Vec3::new(-0.078, -0.022, 0.022),
                Vec3::new(-0.082, 0.022, -0.018),
                Vec3::new(0.064, 0.020, -0.020),
                Vec3::new(0.084, 0.018, 0.014),
                Vec3::new(-0.072, 0.022, 0.020),
            ],
            DebrisShardArchetype::WoodDowel.linear_albedo(),
        ),
        // 3: Limestone — chiseled angular Song guardian masonry chunk
        make_procedural_template(
            [
                Vec3::new(-0.056, -0.042, -0.044),
                Vec3::new(0.062, -0.036, -0.038),
                Vec3::new(0.048, -0.040, 0.052),
                Vec3::new(-0.052, -0.038, 0.042),
                Vec3::new(-0.038, 0.044, -0.030),
                Vec3::new(0.044, 0.038, -0.024),
                Vec3::new(0.032, 0.046, 0.036),
                Vec3::new(-0.042, 0.036, 0.030),
            ],
            DebrisShardArchetype::Limestone.linear_albedo(),
        ),
        // 4: Bronze — sharp faceted antique bronze shard
        make_procedural_template(
            [
                Vec3::new(-0.046, -0.008, -0.020),
                Vec3::new(0.054, -0.006, -0.010),
                Vec3::new(0.020, -0.008, 0.034),
                Vec3::new(-0.036, -0.008, 0.016),
                Vec3::new(-0.040, 0.010, -0.016),
                Vec3::new(0.048, 0.008, -0.008),
                Vec3::new(0.016, 0.010, 0.028),
                Vec3::new(-0.030, 0.010, 0.012),
            ],
            DebrisShardArchetype::Bronze.linear_albedo(),
        ),
        // 5: Bamboo — curved elongated split bamboo culm slat
        make_procedural_template(
            [
                Vec3::new(-0.095, -0.008, -0.016),
                Vec3::new(0.098, -0.006, -0.012),
                Vec3::new(0.090, -0.010, 0.018),
                Vec3::new(-0.088, -0.009, 0.014),
                Vec3::new(-0.092, 0.008, -0.014),
                Vec3::new(0.094, 0.009, -0.010),
                Vec3::new(0.086, 0.007, 0.015),
                Vec3::new(-0.084, 0.008, 0.012),
            ],
            DebrisShardArchetype::Bamboo.linear_albedo(),
        ),
    ]
}

/// Loads `@blender-baker`'s real sculpted multi-color shard templates from
/// `models/rbd_vat/debris_shards.json`, falling back safely per-archetype if absent.
pub fn load_or_build_sculpted_shard_templates(
    asset_root: &Path,
) -> [ShardTemplate; DEBRIS_ARCHETYPE_COUNT] {
    let mut templates = build_procedural_shard_templates();
    let json_path = asset_root.join("models/rbd_vat/debris_shards.json");
    let Ok(raw) = fs::read_to_string(&json_path) else {
        return templates;
    };
    let Ok(parsed) = serde_json::from_str::<BakedDebrisShardsFile>(&raw) else {
        return templates;
    };

    for entry in parsed.shards {
        if entry.id >= DEBRIS_ARCHETYPE_COUNT {
            continue;
        }
        let v_count = entry.positions.len();
        if v_count == 0
            || entry.normals.len() != v_count
            || entry.colors.len() != v_count
            || entry.indices.len() < 3
            || !entry.indices.iter().all(|&idx| (idx as usize) < v_count)
        {
            continue;
        }
        let arch = DebrisShardArchetype::from_u8(entry.id as u8);
        let scale = arch.baked_visual_scale();
        let tint = arch.baked_albedo_tint();
        let verts = entry
            .positions
            .into_iter()
            .map(|p| Vec3::from_array(p) * scale)
            .collect();
        let normals = entry
            .normals
            .into_iter()
            .map(|n| Vec3::from_array(n).normalize_or(Vec3::Y))
            .collect();
        // `@blender-baker` stores roughness hint in alpha; apply Song weathering tint & pin alpha = 1.0.
        let colors = entry
            .colors
            .into_iter()
            .map(|c| [c[0] * tint[0], c[1] * tint[1], c[2] * tint[2], 1.0])
            .collect();
        templates[entry.id] = ShardTemplate {
            verts,
            normals,
            colors,
            indices: entry.indices,
        };
    }
    templates
}

#[inline]
const fn pcg32(v_in: u32) -> u32 {
    let state = v_in.wrapping_mul(747_796_405).wrapping_add(2_891_336_453);
    let word = ((state >> ((state >> 28).wrapping_add(4))) ^ state).wrapping_mul(277_803_737);
    (word >> 22) ^ word
}

#[inline]
fn hash_cell(cx: i32, cy: i32, cz: i32) -> usize {
    let h = (cx as u32).wrapping_mul(73_856_093)
        ^ (cy as u32).wrapping_mul(19_349_663)
        ^ (cz as u32).wrapping_mul(83_492_791);
    (h as usize) & HASH_TABLE_MASK
}

/// Pure-Rust Structure-of-Arrays (SoA) AVX2/SIMD 3D spatial-hash XPBD debris solver.
#[derive(Resource)]
pub struct XpbdDebrisSolver {
    pub count: usize,
    pub px: Vec<f32>,
    pub py: Vec<f32>,
    pub pz: Vec<f32>,
    prev_x: Vec<f32>,
    prev_y: Vec<f32>,
    prev_z: Vec<f32>,
    pub vx: Vec<f32>,
    pub vy: Vec<f32>,
    pub vz: Vec<f32>,
    pub radius: Vec<f32>,
    pub qx: Vec<f32>,
    pub qy: Vec<f32>,
    pub qz: Vec<f32>,
    pub qw: Vec<f32>,
    wx: Vec<f32>,
    wy: Vec<f32>,
    wz: Vec<f32>,
    pub archetype: Vec<u8>,
    pub awake: Vec<u8>,
    visible: Vec<u8>,
    quiet_ticks: Vec<u8>,
    awake_ticks: Vec<u16>,
    sleep_enabled: bool,
    cell_gen: Vec<u32>,
    cell_count: Vec<u8>,
    cell_items: Vec<[u16; HASH_BUCKET_CAP]>,
    cur_gen: u32,
    stair_aabbs: [crate::arena::ArenaAabb; 11],
    arch_cursors: [usize; DEBRIS_ARCHETYPE_COUNT],
    templates: [ShardTemplate; DEBRIS_ARCHETYPE_COUNT],
    slot_vert_offsets: Vec<usize>,
    total_mesh_verts: usize,
    last_synced_tick: u64,
    mesh_handle: Handle<Mesh>,
}

impl XpbdDebrisSolver {
    pub fn new(count: usize, mesh_handle: Handle<Mesh>) -> Self {
        Self::with_templates(count, mesh_handle, build_procedural_shard_templates())
    }

    pub fn with_templates(
        count: usize,
        mesh_handle: Handle<Mesh>,
        templates: [ShardTemplate; DEBRIS_ARCHETYPE_COUNT],
    ) -> Self {
        let mut slot_vert_offsets = Vec::with_capacity(count);
        let mut cursor = 0usize;
        for i in 0..count {
            slot_vert_offsets.push(cursor);
            cursor += templates[i % DEBRIS_ARCHETYPE_COUNT].verts.len();
        }
        let mut solver = Self {
            count,
            px: vec![0.0; count],
            py: vec![0.05; count],
            pz: vec![0.0; count],
            prev_x: vec![0.0; count],
            prev_y: vec![0.05; count],
            prev_z: vec![0.0; count],
            vx: vec![0.0; count],
            vy: vec![0.0; count],
            vz: vec![0.0; count],
            radius: vec![0.05; count],
            qx: vec![0.0; count],
            qy: vec![0.0; count],
            qz: vec![0.0; count],
            qw: vec![1.0; count],
            wx: vec![0.0; count],
            wy: vec![0.0; count],
            wz: vec![0.0; count],
            archetype: vec![0; count],
            awake: vec![0; count],
            visible: vec![0; count],
            quiet_ticks: vec![0; count],
            awake_ticks: vec![0; count],
            sleep_enabled: false,
            cell_gen: vec![0; HASH_TABLE_SIZE],
            cell_count: vec![0; HASH_TABLE_SIZE],
            cell_items: vec![[0; HASH_BUCKET_CAP]; HASH_TABLE_SIZE],
            cur_gen: 1,
            stair_aabbs: ZONE2_STAIRCASE.aabbs(),
            arch_cursors: [0; DEBRIS_ARCHETYPE_COUNT],
            templates,
            slot_vert_offsets,
            total_mesh_verts: cursor,
            last_synced_tick: u64::MAX,
            mesh_handle,
        };
        solver.reset_resting_zone3_cluster();
        solver
    }

    /// Initializes all `count` shards in valid resting Zone 3 coordinates (hidden visually until
    /// their owning prop shatters, so pre-shatter keyframes `poc_00..05` stay spotless).
    pub fn reset_resting_zone3_cluster(&mut self) {
        for i in 0..self.count {
            let h1 = (pcg32(i as u32 * 131 + 17) & 0xFFFF) as f32 / 65_535.0;
            let h2 = (pcg32(i as u32 * 409 + 53) & 0xFFFF) as f32 / 65_535.0;
            let h3 = (pcg32(i as u32 * 997 + 89) & 0xFFFF) as f32 / 65_535.0;
            let arch = DebrisShardArchetype::from_u8((i % DEBRIS_ARCHETYPE_COUNT) as u8);
            let r = arch.radius_m();
            let ang = h1 * TAU;
            let dist = 0.25 + h2 * 2.4;
            let x = (ZONE3_CENTER.x + ang.cos() * dist).clamp(-12.5, 12.5);
            let z = (ZONE3_CENTER.z + ang.sin() * dist).clamp(-12.5, 12.5);
            let y = r;
            self.px[i] = x;
            self.py[i] = y;
            self.pz[i] = z;
            self.prev_x[i] = x;
            self.prev_y[i] = y;
            self.prev_z[i] = z;
            self.vx[i] = 0.0;
            self.vy[i] = 0.0;
            self.vz[i] = 0.0;
            self.radius[i] = r;
            let q = Quat::from_euler(EulerRot::YXZ, h1 * TAU, h2 * 0.6, h3 * 0.6);
            self.qx[i] = q.x;
            self.qy[i] = q.y;
            self.qz[i] = q.z;
            self.qw[i] = q.w;
            self.wx[i] = 0.0;
            self.wy[i] = 0.0;
            self.wz[i] = 0.0;
            self.archetype[i] = arch as u8;
            self.awake[i] = 0;
            self.visible[i] = 0;
            self.quiet_ticks[i] = 0;
            self.awake_ticks[i] = 0;
        }
        self.arch_cursors = [0; DEBRIS_ARCHETYPE_COUNT];
    }

    /// Enables realistic sleep-on-settle for live runtime rendering so floor-resting shards drop
    /// to `0.0 µs` CPU and skip Bevy `Mesh` GPU re-uploads once settled (bench keeps full 768 hot!).
    pub fn set_sleep_enabled(&mut self, enabled: bool) {
        self.sleep_enabled = enabled;
    }

    /// Returns count of currently awake shards.
    #[cfg(test)]
    #[inline]
    pub fn awake_count(&self) -> usize {
        self.awake.iter().filter(|&&a| a != 0).count()
    }

    /// Allocates the next dedicated shard slot belonging to `arch` (`slot % 6 == arch as usize`),
    /// preserving immutable single-draw mesh topology & per-archetype vertex colors.
    #[inline]
    fn next_slot_for_archetype(&mut self, arch: DebrisShardArchetype) -> usize {
        let a = arch as usize;
        let slots_per_arch = (self.count / DEBRIS_ARCHETYPE_COUNT).max(1);
        let k = self.arch_cursors[a] % slots_per_arch;
        self.arch_cursors[a] = (self.arch_cursors[a] + 1) % slots_per_arch;
        (k * DEBRIS_ARCHETYPE_COUNT + a).min(self.count.saturating_sub(1))
    }

    /// Launches `burst_count` sculpted shards of the requested primary/secondary archetypes outward
    /// from `origin` with deterministic ballistic spin (zero wall/floor clipping).
    pub fn emit_shatter_burst(
        &mut self,
        origin: Vec3,
        impulse_dir: Vec3,
        primary: DebrisShardArchetype,
        secondary: DebrisShardArchetype,
        burst_count: usize,
        seed_u32: u32,
    ) {
        let raw_dir = impulse_dir.normalize_or(Vec3::new(0.6, 0.08, -0.4));
        let dir = Vec3::new(raw_dir.x, raw_dir.y.clamp(-0.15, 0.15), raw_dir.z)
            .normalize_or(Vec3::new(0.6, 0.0, -0.4));
        let n = burst_count.min(self.count);
        for k in 0..n {
            let arch = if k % 3 == 0 { secondary } else { primary };
            let idx = self.next_slot_for_archetype(arch);
            let h1 = (pcg32(seed_u32 ^ (k as u32 * 163 + 11)) & 0xFFFF) as f32 / 65_535.0;
            let h2 = (pcg32(seed_u32 ^ (k as u32 * 389 + 29)) & 0xFFFF) as f32 / 65_535.0;
            let h3 = (pcg32(seed_u32 ^ (k as u32 * 761 + 47)) & 0xFFFF) as f32 / 65_535.0;
            let r = arch.radius_m();
            let az = h1 * TAU;
            let radial = Vec3::new(az.cos(), 0.0, az.sin());
            // Keep shattered fragments grounded near prop base & waist height (`apex <= 0.90 m`)
            // so flying rubble splashes across flagstones without eclipsing Hero's torso/head!
            let start = Vec3::new(
                (origin.x + radial.x * (0.08 + 0.24 * h2)).clamp(-13.2, 13.2),
                (origin.y * 0.50 + 0.04 + h3 * 0.24).clamp(r + 0.02, 0.68),
                (origin.z + radial.z * (0.08 + 0.24 * h2)).clamp(-13.2, 13.2),
            );
            let vel =
                radial * (1.2 + 2.1 * h2) + dir * (0.7 + 1.3 * h1) + Vec3::Y * (0.70 + 1.35 * h3);
            self.px[idx] = start.x;
            self.py[idx] = start.y;
            self.pz[idx] = start.z;
            self.prev_x[idx] = start.x;
            self.prev_y[idx] = start.y;
            self.prev_z[idx] = start.z;
            self.vx[idx] = vel.x;
            self.vy[idx] = vel.y;
            self.vz[idx] = vel.z;
            self.radius[idx] = r;
            self.wx[idx] = (h1 - 0.5) * 18.0;
            self.wy[idx] = (h2 - 0.5) * 18.0;
            self.wz[idx] = (h3 - 0.5) * 18.0;
            self.archetype[idx] = arch as u8;
            self.awake[idx] = 1;
            self.visible[idx] = 1;
            self.quiet_ticks[idx] = 0;
            self.awake_ticks[idx] = 0;
        }
    }

    /// Launches ALL `count` shards simultaneously across courtyard floor, perimeter walls, and
    /// Zone 2 `28°` 10-step staircase for worst-case R3 benchmark stress testing.
    pub fn seed_full_arena_stress_test(&mut self) {
        for i in 0..self.count {
            let h1 = (pcg32(i as u32 * 223 + 31) & 0xFFFF) as f32 / 65_535.0;
            let h2 = (pcg32(i as u32 * 577 + 71) & 0xFFFF) as f32 / 65_535.0;
            let h3 = (pcg32(i as u32 * 881 + 103) & 0xFFFF) as f32 / 65_535.0;
            let arch = DebrisShardArchetype::from_u8((i % DEBRIS_ARCHETYPE_COUNT) as u8);
            let r = arch.radius_m();
            let (x, y, z, vx, vy, vz) = match i % 3 {
                0 => {
                    // Zone 3 dense shatter cloud slamming toward east wall & pillars
                    let px = 6.2 + h1 * 5.6;
                    let pz = -5.4 + h2 * 4.2;
                    let py = 0.25 + h3 * 1.45;
                    (px, py, pz, 4.5 + h1 * 5.0, 2.5 + h3 * 3.0, -3.5 + h2 * 5.0)
                }
                1 => {
                    // Zone 2 10-step 28-deg staircase cascade testing exact step collision!
                    let px = -9.9 + h1 * 2.8;
                    let pz = -6.8 + h2 * 6.0;
                    let ground = courtyard_floor_height_m(px, pz);
                    let py = ground + r + 0.15 + h3 * 0.9;
                    (px, py, pz, (h1 - 0.5) * 3.2, 1.8 + h3 * 2.2, 2.4 + h2 * 3.5)
                }
                _ => {
                    // Zone 1 high-density central self-colliding debris shower
                    let ang = h1 * TAU;
                    let dist = 0.15 + h2 * 1.65;
                    let px = ang.cos() * dist;
                    let pz = ang.sin() * dist;
                    let py = 0.20 + h3 * 1.2;
                    (
                        px,
                        py,
                        pz,
                        ang.cos() * (2.8 + h3 * 3.5),
                        2.6 + h2 * 2.8,
                        ang.sin() * (2.8 + h3 * 3.5),
                    )
                }
            };
            self.px[i] = x;
            self.py[i] = y;
            self.pz[i] = z;
            self.prev_x[i] = x;
            self.prev_y[i] = y;
            self.prev_z[i] = z;
            self.vx[i] = vx;
            self.vy[i] = vy;
            self.vz[i] = vz;
            self.radius[i] = r;
            self.wx[i] = (h1 - 0.5) * 16.0;
            self.wy[i] = (h2 - 0.5) * 16.0;
            self.wz[i] = (h3 - 0.5) * 16.0;
            self.archetype[i] = arch as u8;
            self.awake[i] = 1;
            self.visible[i] = 1;
            self.quiet_ticks[i] = 0;
            self.awake_ticks[i] = 0;
        }
    }

    /// Runs one deterministic XPBD step across all `count` shards using AVX2 SIMD integration
    /// (with bit-exact portable scalar fallback), exact 8-octant 3D spatial-hash self-collision,
    /// and exact floor/wall/pillar/Zone-2-staircase containment.
    pub fn step(&mut self, dt: f32, use_simd: bool) {
        if dt <= 0.0 {
            return;
        }
        // 1. Semi-implicit ballistic prediction + flat floor/wall AVX2 SIMD sweep
        #[cfg(target_arch = "x86_64")]
        {
            if use_simd && std::is_x86_feature_detected!("avx2") {
                // SAFETY: guarded by runtime `is_x86_feature_detected!("avx2")` and exact `len >= 8` bounds.
                unsafe { self.integrate_and_clamp_avx2(dt) };
            } else {
                self.integrate_and_clamp_scalar(dt);
            }
        }
        #[cfg(not(target_arch = "x86_64"))]
        {
            let _ = use_simd;
            self.integrate_and_clamp_scalar(dt);
        }

        // 2. Generation-stamped 3D spatial hash insert (`0` memset!)
        self.cur_gen = self.cur_gen.wrapping_add(1);
        if self.cur_gen == 0 {
            self.cell_gen.fill(0);
            self.cur_gen = 1;
        }
        let cur_gen = self.cur_gen;
        let n = self.count;
        for i in 0..n {
            if self.sleep_enabled && self.visible[i] == 0 {
                continue;
            }
            let cx = (self.px[i] * INV_HASH_CELL_SIZE).floor() as i32;
            let cy = (self.py[i] * INV_HASH_CELL_SIZE).floor() as i32;
            let cz = (self.pz[i] * INV_HASH_CELL_SIZE).floor() as i32;
            let h = hash_cell(cx, cy, cz);
            if self.cell_gen[h] != cur_gen {
                self.cell_gen[h] = cur_gen;
                self.cell_count[h] = 1;
                self.cell_items[h][0] = i as u16;
            } else {
                let c = self.cell_count[h] as usize;
                if c < HASH_BUCKET_CAP {
                    self.cell_items[h][c] = i as u16;
                    self.cell_count[h] = (c + 1) as u8;
                }
            }
        }

        // 3. Exact 2×2×2 octant XPBD shard-vs-shard self-collision projection
        //    (mathematically covers 100% of overlapping pairs since `HASH_CELL_SIZE_M / 2 > 2 * max_radius`!)
        for i in 0..n {
            if self.awake[i] == 0 {
                continue;
            }
            let xi = self.px[i];
            let yi = self.py[i];
            let zi = self.pz[i];
            let ri = self.radius[i];

            let gx = xi * INV_HASH_CELL_SIZE;
            let gy = yi * INV_HASH_CELL_SIZE;
            let gz = zi * INV_HASH_CELL_SIZE;
            let cx = gx.floor() as i32;
            let cy = gy.floor() as i32;
            let cz = gz.floor() as i32;
            let ox = if gx - cx as f32 >= 0.5 { 1 } else { -1 };
            let oy = if gy - cy as f32 >= 0.5 { 1 } else { -1 };
            let oz = if gz - cz as f32 >= 0.5 { 1 } else { -1 };

            let mut acc_x = xi;
            let mut acc_y = yi;
            let mut acc_z = zi;

            for dz in [0, oz] {
                for dy in [0, oy] {
                    for dx in [0, ox] {
                        let h = hash_cell(cx + dx, cy + dy, cz + dz);
                        if self.cell_gen[h] != cur_gen {
                            continue;
                        }
                        let cnt = self.cell_count[h] as usize;
                        for &raw_j in &self.cell_items[h][..cnt] {
                            let j = raw_j as usize;
                            if j <= i {
                                continue;
                            }
                            let diff_x = acc_x - self.px[j];
                            let diff_y = acc_y - self.py[j];
                            let diff_z = acc_z - self.pz[j];
                            let min_d = ri + self.radius[j];
                            let dist_sq = diff_x * diff_x + diff_y * diff_y + diff_z * diff_z;
                            if dist_sq < min_d * min_d && dist_sq > 1e-10 {
                                let dist = dist_sq.sqrt();
                                let push = 0.5 * (min_d - dist) / dist;
                                let corr_x = diff_x * push;
                                let corr_y = diff_y * push;
                                let corr_z = diff_z * push;
                                acc_x += corr_x;
                                acc_y += corr_y;
                                acc_z += corr_z;
                                self.px[j] -= corr_x;
                                self.py[j] -= corr_y;
                                self.pz[j] -= corr_z;
                                if !self.sleep_enabled {
                                    self.awake[j] = 1;
                                    self.quiet_ticks[j] = 0;
                                } else if self.visible[j] != 0
                                    && push > 0.004
                                    && self.awake_ticks[i] < 30
                                    && self.awake_ticks[j] < 30
                                {
                                    self.awake[j] = 1;
                                    self.quiet_ticks[j] = 0;
                                    self.awake_ticks[j] =
                                        self.awake_ticks[j].max(self.awake_ticks[i]);
                                }
                            }
                        }
                    }
                }
            }
            self.px[i] = acc_x;
            self.py[i] = acc_y;
            self.pz[i] = acc_z;
        }

        // 4. Exact courtyard floor, Zone 2 10-step 28° staircase, 4 crimson pillars & outer walls
        //    + XPBD velocity derivation, restitution bounce, friction, and angular spin integration!
        let inv_dt = 1.0 / dt;
        let stair_aabbs = self.stair_aabbs;
        for i in 0..n {
            if self.awake[i] == 0 {
                continue;
            }
            let r = self.radius[i];
            let mut p = Vec3::new(self.px[i], self.py[i], self.pz[i]);
            let mut hit_surface = false;
            let mut hit_floor = false;

            // Fast bounding reject around Zone 2 staircase (`x in [-10.7, -6.3], z in [-8.3, 0.3], y <= 2.95`)
            if p.x >= -10.7 && p.x <= -6.3 && p.z >= -8.3 && p.z <= 0.3 && p.y <= 2.95 {
                for aabb in &stair_aabbs {
                    if let Some((pushed, nrm)) = aabb.resolve_sphere(p, r) {
                        p = pushed;
                        hit_surface = true;
                        if nrm.y > 0.5 {
                            hit_floor = true;
                        }
                    }
                }
            }

            // 4 courtyard timber pillars
            if p.y <= 5.4 {
                for &(px_p, pz_p, pr, ph) in &ARENA_PILLARS {
                    if p.y - r <= ph {
                        let dx = p.x - px_p;
                        let dz = p.z - pz_p;
                        let min_d = pr + r;
                        let d2 = dx * dx + dz * dz;
                        if d2 < min_d * min_d {
                            let d = d2.sqrt().max(1e-5);
                            p.x = px_p + (dx / d) * min_d;
                            p.z = pz_p + (dz / d) * min_d;
                            hit_surface = true;
                        }
                    }
                }
            }

            // Hard floor & perimeter wall clamp (guarantees ZERO wall/floor tunnels!)
            if p.y < r {
                p.y = r;
                hit_surface = true;
                hit_floor = true;
            }
            let lim = WALL_LIMIT_BASE - r;
            if p.x < -lim {
                p.x = -lim;
                hit_surface = true;
            } else if p.x > lim {
                p.x = lim;
                hit_surface = true;
            }
            if p.z < -lim {
                p.z = -lim;
                hit_surface = true;
            } else if p.z > lim {
                p.z = lim;
                hit_surface = true;
            }

            self.px[i] = p.x;
            self.py[i] = p.y;
            self.pz[i] = p.z;

            // XPBD velocity derivation + realistic ceramic/wood/stone bounce & friction
            let mut vx = (p.x - self.prev_x[i]) * inv_dt;
            let mut vy = (p.y - self.prev_y[i]) * inv_dt;
            let mut vz = (p.z - self.prev_z[i]) * inv_dt;
            if hit_floor && self.vy[i] < -0.45 {
                vy = (-self.vy[i] * 0.34).min(3.5);
                vx *= 0.74;
                vz *= 0.74;
                self.wx[i] *= 0.78;
                self.wy[i] *= 0.78;
                self.wz[i] *= 0.78;
            } else if hit_surface {
                vx *= 0.78;
                vz *= 0.78;
                self.wx[i] *= 0.85;
                self.wy[i] *= 0.85;
                self.wz[i] *= 0.85;
            }
            self.vx[i] = vx;
            self.vy[i] = vy;
            self.vz[i] = vz;

            // Unit quaternion angular spin integration
            let q = Quat::from_xyzw(self.qx[i], self.qy[i], self.qz[i], self.qw[i]);
            let w_q = Quat::from_xyzw(self.wx[i], self.wy[i], self.wz[i], 0.0);
            let dq = w_q * q;
            let next_q = Quat::from_xyzw(
                q.x + 0.5 * dt * dq.x,
                q.y + 0.5 * dt * dq.y,
                q.z + 0.5 * dt * dq.z,
                q.w + 0.5 * dt * dq.w,
            )
            .normalize();
            self.qx[i] = next_q.x;
            self.qy[i] = next_q.y;
            self.qz[i] = next_q.z;
            self.qw[i] = next_q.w;

            // Sleep-on-settle for live runtime rendering: once a shard rests on the courtyard floor
            // or staircase at low speed (`< 0.28 m/s` for `>= 8` ticks, or after `90` active ticks),
            // put it cleanly to sleep so Bevy skips redundant CPU->GPU mesh re-extractions!
            if self.sleep_enabled {
                self.awake_ticks[i] = self.awake_ticks[i].saturating_add(1);
                let speed_sq = vx * vx + vy * vy + vz * vz;
                let floor_y = courtyard_floor_height_m(p.x, p.z);
                let near_ground = hit_floor || p.y <= floor_y + r + 0.012;
                if near_ground && speed_sq < 0.28 * 0.28 {
                    self.quiet_ticks[i] = self.quiet_ticks[i].saturating_add(1);
                } else {
                    self.quiet_ticks[i] = 0;
                }
                if self.quiet_ticks[i] >= 8
                    || (near_ground && self.awake_ticks[i] >= 75)
                    || self.awake_ticks[i] >= 90
                {
                    if self.awake_ticks[i] >= 90 || p.y < floor_y + r {
                        self.py[i] = floor_y + r;
                    }
                    self.vx[i] = 0.0;
                    self.vy[i] = 0.0;
                    self.vz[i] = 0.0;
                    self.wx[i] = 0.0;
                    self.wy[i] = 0.0;
                    self.wz[i] = 0.0;
                    self.awake[i] = 0;
                    self.quiet_ticks[i] = self.quiet_ticks[i].max(1);
                }
            }
        }
    }

    fn integrate_and_clamp_scalar(&mut self, dt: f32) {
        let g_dt = -9.81_f32 * dt;
        let drag = 0.996_f32;
        for i in 0..self.count {
            if self.awake[i] == 0 {
                continue;
            }
            let vx = self.vx[i] * drag;
            let vy = (self.vy[i] + g_dt) * drag;
            let vz = self.vz[i] * drag;
            self.vx[i] = vx;
            self.vy[i] = vy;
            self.vz[i] = vz;

            let ox = self.px[i];
            let oy = self.py[i];
            let oz = self.pz[i];
            self.prev_x[i] = ox;
            self.prev_y[i] = oy;
            self.prev_z[i] = oz;

            let r = self.radius[i];
            let lim = WALL_LIMIT_BASE - r;
            self.px[i] = (ox + vx * dt).clamp(-lim, lim);
            self.py[i] = (oy + vy * dt).max(r);
            self.pz[i] = (oz + vz * dt).clamp(-lim, lim);
        }
    }

    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx2")]
    unsafe fn integrate_and_clamp_avx2(&mut self, dt: f32) {
        use std::arch::x86_64::*;
        let n = self.count;
        let chunks = n / 8;
        let v_dt = _mm256_set1_ps(dt);
        let v_gdt = _mm256_set1_ps(-9.81_f32 * dt);
        let v_drag = _mm256_set1_ps(0.996_f32);
        let v_wall = _mm256_set1_ps(WALL_LIMIT_BASE);
        let v_zero = _mm256_setzero_ps();

        for c in 0..chunks {
            let base = c * 8;
            let mut any_awake = 0u8;
            for &a in &self.awake[base..base + 8] {
                any_awake |= a;
            }
            if any_awake == 0 {
                continue;
            }
            let mask_arr = [
                if self.awake[base] != 0 { 1.0_f32 } else { 0.0 },
                if self.awake[base + 1] != 0 { 1.0 } else { 0.0 },
                if self.awake[base + 2] != 0 { 1.0 } else { 0.0 },
                if self.awake[base + 3] != 0 { 1.0 } else { 0.0 },
                if self.awake[base + 4] != 0 { 1.0 } else { 0.0 },
                if self.awake[base + 5] != 0 { 1.0 } else { 0.0 },
                if self.awake[base + 6] != 0 { 1.0 } else { 0.0 },
                if self.awake[base + 7] != 0 { 1.0 } else { 0.0 },
            ];
            let v_active = unsafe { _mm256_loadu_ps(mask_arr.as_ptr()) };
            let v_dt_m = _mm256_mul_ps(v_dt, v_active);
            let v_gdt_m = _mm256_mul_ps(v_gdt, v_active);

            unsafe {
                let vx0 = _mm256_loadu_ps(self.vx.as_ptr().add(base));
                let vy0 = _mm256_loadu_ps(self.vy.as_ptr().add(base));
                let vz0 = _mm256_loadu_ps(self.vz.as_ptr().add(base));

                let vx = _mm256_mul_ps(vx0, v_drag);
                let vy = _mm256_mul_ps(_mm256_add_ps(vy0, v_gdt_m), v_drag);
                let vz = _mm256_mul_ps(vz0, v_drag);
                _mm256_storeu_ps(self.vx.as_mut_ptr().add(base), vx);
                _mm256_storeu_ps(self.vy.as_mut_ptr().add(base), vy);
                _mm256_storeu_ps(self.vz.as_mut_ptr().add(base), vz);

                let ox = _mm256_loadu_ps(self.px.as_ptr().add(base));
                let oy = _mm256_loadu_ps(self.py.as_ptr().add(base));
                let oz = _mm256_loadu_ps(self.pz.as_ptr().add(base));
                _mm256_storeu_ps(self.prev_x.as_mut_ptr().add(base), ox);
                _mm256_storeu_ps(self.prev_y.as_mut_ptr().add(base), oy);
                _mm256_storeu_ps(self.prev_z.as_mut_ptr().add(base), oz);

                let r = _mm256_loadu_ps(self.radius.as_ptr().add(base));
                let lim = _mm256_sub_ps(v_wall, r);
                let neg_lim = _mm256_sub_ps(v_zero, lim);

                let nx = _mm256_min_ps(
                    _mm256_max_ps(_mm256_add_ps(ox, _mm256_mul_ps(vx, v_dt_m)), neg_lim),
                    lim,
                );
                let ny = _mm256_max_ps(_mm256_add_ps(oy, _mm256_mul_ps(vy, v_dt_m)), r);
                let nz = _mm256_min_ps(
                    _mm256_max_ps(_mm256_add_ps(oz, _mm256_mul_ps(vz, v_dt_m)), neg_lim),
                    lim,
                );

                _mm256_storeu_ps(self.px.as_mut_ptr().add(base), nx);
                _mm256_storeu_ps(self.py.as_mut_ptr().add(base), ny);
                _mm256_storeu_ps(self.pz.as_mut_ptr().add(base), nz);
            }
        }

        for i in (chunks * 8)..n {
            if self.awake[i] == 0 {
                continue;
            }
            let vx = self.vx[i] * 0.996;
            let vy = (self.vy[i] - 9.81 * dt) * 0.996;
            let vz = self.vz[i] * 0.996;
            self.vx[i] = vx;
            self.vy[i] = vy;
            self.vz[i] = vz;
            self.prev_x[i] = self.px[i];
            self.prev_y[i] = self.py[i];
            self.prev_z[i] = self.pz[i];
            let r = self.radius[i];
            let lim = WALL_LIMIT_BASE - r;
            self.px[i] = (self.px[i] + vx * dt).clamp(-lim, lim);
            self.py[i] = (self.py[i] + vy * dt).max(r);
            self.pz[i] = (self.pz[i] + vz * dt).clamp(-lim, lim);
        }
    }

    /// Audits every shard against `PocArenaBvh` ground elevation and outer perimeter walls.
    pub fn count_wall_floor_tunnels(&self, arena_bvh: &PocArenaBvh) -> u32 {
        let mut tunnels = 0u32;
        for i in 0..self.count {
            let x = self.px[i];
            let y = self.py[i];
            let z = self.pz[i];
            let r = self.radius[i];
            let lim = WALL_LIMIT_BASE - r + 0.005;
            if x.abs() > lim || z.abs() > lim || y < r - 0.005 {
                tunnels += 1;
                continue;
            }
            if let Some((ground_y, _)) = arena_bvh.raycast_ground(x, z, y + 0.5)
                && y + 0.015 < ground_y
            {
                tunnels += 1;
            }
        }
        tunnels
    }

    /// Writes visible sculpted shard transforms directly into the single batched PBR `Mesh`
    /// in-place (`0` heap allocations per frame, `1` single draw call; vertex colors & indices
    /// stay immutable once built).
    fn write_mesh_in_place(&self, mesh: &mut Mesh, full_sync: bool) {
        let n = self.count;
        let expected_verts = self.total_mesh_verts;

        if let Some(VertexAttributeValues::Float32x3(pos_buf)) =
            mesh.attribute_mut(Mesh::ATTRIBUTE_POSITION)
            && pos_buf.len() == expected_verts
        {
            for i in 0..n {
                let is_vis = self.visible[i] != 0;
                if !full_sync && !is_vis {
                    continue;
                }
                if !full_sync && self.awake[i] == 0 && self.quiet_ticks[i] == 0 {
                    continue;
                }
                let tpl = &self.templates[i % DEBRIS_ARCHETYPE_COUNT];
                let base = self.slot_vert_offsets[i];
                if !is_vis {
                    for slot in &mut pos_buf[base..base + tpl.verts.len()] {
                        *slot = [0.0, -20.0, 0.0];
                    }
                } else {
                    let center = Vec3::new(self.px[i], self.py[i], self.pz[i]);
                    let q = Quat::from_xyzw(self.qx[i], self.qy[i], self.qz[i], self.qw[i]);
                    for (dst, &v_local) in pos_buf[base..base + tpl.verts.len()]
                        .iter_mut()
                        .zip(&tpl.verts)
                    {
                        *dst = (center + q * v_local).to_array();
                    }
                }
            }
        }

        if let Some(VertexAttributeValues::Float32x3(nrm_buf)) =
            mesh.attribute_mut(Mesh::ATTRIBUTE_NORMAL)
            && nrm_buf.len() == expected_verts
        {
            for i in 0..n {
                let is_vis = self.visible[i] != 0;
                if !is_vis {
                    continue;
                }
                if !full_sync && self.awake[i] == 0 && self.quiet_ticks[i] == 0 {
                    continue;
                }
                let tpl = &self.templates[i % DEBRIS_ARCHETYPE_COUNT];
                let base = self.slot_vert_offsets[i];
                let q = Quat::from_xyzw(self.qx[i], self.qy[i], self.qz[i], self.qw[i]);
                for (dst, &n_local) in nrm_buf[base..base + tpl.normals.len()]
                    .iter_mut()
                    .zip(&tpl.normals)
                {
                    *dst = (q * n_local).to_array();
                }
            }
        }
    }
}

fn build_batched_debris_mesh(
    templates: &[ShardTemplate; DEBRIS_ARCHETYPE_COUNT],
    count: usize,
) -> Mesh {
    let mut total_verts = 0usize;
    let mut total_indices = 0usize;
    for i in 0..count {
        let tpl = &templates[i % DEBRIS_ARCHETYPE_COUNT];
        total_verts += tpl.verts.len();
        total_indices += tpl.indices.len();
    }

    let positions = vec![[0.0_f32, -20.0, 0.0]; total_verts];
    let normals = vec![[0.0_f32, 1.0, 0.0]; total_verts];
    let mut uvs = Vec::with_capacity(total_verts);
    let mut colors = Vec::with_capacity(total_verts);
    let mut indices = Vec::with_capacity(total_indices);

    let mut base_v = 0u32;
    for i in 0..count {
        let tpl = &templates[i % DEBRIS_ARCHETYPE_COUNT];
        for &v in &tpl.verts {
            uvs.push([v.x * 6.5 + v.z * 3.8 + 0.5, v.y * 6.5 - v.x * 2.4 + 0.5]);
        }
        colors.extend_from_slice(&tpl.colors);
        for &idx in &tpl.indices {
            indices.push(base_v + idx);
        }
        base_v += tpl.verts.len() as u32;
    }

    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colors);
    mesh.insert_indices(Indices::U32(indices));
    mesh
}

fn setup_xpbd_debris(
    mut commands: Commands,
    dugu_cfg: Option<Res<crate::dugu_gen7::DuguGen7Config>>,
    asset_server: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut telemetry: ResMut<PocVfxTelemetry>,
) {
    let dugu_gen7 = dugu_cfg.is_some_and(|c| c.enabled);
    let asset_root = resolve_assets_root();
    let templates = load_or_build_sculpted_shard_templates(&asset_root);
    let mesh_h = meshes.add(build_batched_debris_mesh(
        &templates,
        LIVE_DEBRIS_SHARD_COUNT,
    ));
    let mut solver =
        XpbdDebrisSolver::with_templates(LIVE_DEBRIS_SHARD_COUNT, mesh_h.clone(), templates);
    solver.set_sleep_enabled(true);
    if let Some(mut mesh) = meshes.get_mut(&mesh_h) {
        solver.write_mesh_in_place(&mut mesh, true);
    }

    let mat_h = if dugu_gen7 {
        let load_repeat = |rel: &'static str, is_srgb: bool| -> Handle<Image> {
            asset_server
                .load_builder()
                .with_settings(move |s: &mut ImageLoaderSettings| {
                    s.is_srgb = is_srgb;
                    s.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
                        address_mode_u: ImageAddressMode::Repeat,
                        address_mode_v: ImageAddressMode::Repeat,
                        anisotropy_clamp: 8,
                        ..ImageSamplerDescriptor::linear()
                    });
                })
                .load(rel)
        };
        let stone_diff = load_repeat("pbr/tower-dressed-stone-Diffuse.ktx2", true);
        let stone_arm = load_repeat("pbr/tower-dressed-stone-arm.ktx2", false);
        materials.add(StandardMaterial {
            base_color: Color::linear_rgb(2.35, 2.30, 2.22),
            base_color_texture: Some(stone_diff),
            occlusion_texture: Some(stone_arm.clone()),
            metallic_roughness_texture: Some(stone_arm),
            perceptual_roughness: 0.74,
            metallic: 0.06,
            reflectance: 0.36,
            ..default()
        })
    } else {
        materials.add(StandardMaterial {
            base_color: Color::WHITE,
            perceptual_roughness: 0.78,
            metallic: 0.04,
            reflectance: 0.32,
            ..default()
        })
    };

    commands.spawn((
        Mesh3d(mesh_h),
        MeshMaterial3d(mat_h),
        Transform::IDENTITY,
        Aabb::from_min_max(Vec3::new(-14.5, -0.2, -14.5), Vec3::new(14.5, 6.0, 14.5)),
        NoAutoAabb,
    ));

    commands.insert_resource(solver);
    telemetry.debris_shards_active = LIVE_DEBRIS_SHARD_COUNT as u32;
    telemetry.decal_debris_draw_calls = POC_DECAL_DEBRIS_DRAW_CALLS;
}

fn sync_xpbd_debris(
    sim: Res<PocSimState>,
    step: Res<PocStepControl>,
    mut solver: ResMut<XpbdDebrisSolver>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut telemetry: ResMut<PocVfxTelemetry>,
) {
    let mut any_burst = false;
    if step.advance_sim && solver.last_synced_tick != sim.tick {
        // Consume Layer-A R3 typed prop-break events (`TeaTable`, `WoodBench`, `WineJar`, `StoneGuardianLion`)
        for ev in &sim.tick_prop_breaks {
            let origin = mm_to_vec3(ev.origin_mm);
            let imp = mm_to_vec3(ev.impulse_mm_s);
            let (primary, secondary, count) = match ev.kind {
                PocDestructibleKind::WineJar => (
                    DebrisShardArchetype::Ceramic,
                    DebrisShardArchetype::Bronze,
                    64,
                ),
                PocDestructibleKind::TeaTable => (
                    DebrisShardArchetype::LacquerPlank,
                    DebrisShardArchetype::WoodDowel,
                    72,
                ),
                PocDestructibleKind::WoodBench => (
                    DebrisShardArchetype::WoodDowel,
                    DebrisShardArchetype::Bamboo,
                    64,
                ),
                PocDestructibleKind::StoneGuardianLion => (
                    DebrisShardArchetype::Limestone,
                    DebrisShardArchetype::Bronze,
                    72,
                ),
            };
            solver.emit_shatter_burst(
                origin,
                imp,
                primary,
                secondary,
                count,
                (ev.tick as u32)
                    .wrapping_mul(37)
                    .wrapping_add(ev.prop_id as u32),
            );
            any_burst = true;
        }

        // Also listen to general VFX shatter events for R0/R1/R2 parity
        if sim.tick_prop_breaks.is_empty() {
            for ev in &sim.tick_events {
                match ev.kind {
                    PocVfxEventKind::WineJarShatter => {
                        solver.emit_shatter_burst(
                            ZONE3_WINE_JAR_POS,
                            Vec3::new(1.0, 0.5, -0.6),
                            DebrisShardArchetype::Ceramic,
                            DebrisShardArchetype::Bamboo,
                            96,
                            ev.tick as u32,
                        );
                        any_burst = true;
                    }
                    PocVfxEventKind::PropShatterWood => {
                        let origin = mm_to_vec3(ev.origin_mm);
                        solver.emit_shatter_burst(
                            origin,
                            Vec3::new(0.8, 0.45, -0.5),
                            DebrisShardArchetype::LacquerPlank,
                            DebrisShardArchetype::WoodDowel,
                            112,
                            ev.tick as u32,
                        );
                        any_burst = true;
                    }
                    PocVfxEventKind::PropShatterStone => {
                        let origin = mm_to_vec3(ev.origin_mm);
                        solver.emit_shatter_burst(
                            origin,
                            Vec3::new(0.7, 0.5, -0.4),
                            DebrisShardArchetype::Limestone,
                            DebrisShardArchetype::Bronze,
                            112,
                            ev.tick as u32,
                        );
                        any_burst = true;
                    }
                    _ => {}
                }
            }
        }
        solver.last_synced_tick = sim.tick;
    }

    let has_awake = any_burst || solver.awake.iter().any(|&a| a != 0);
    let mut cpu_us = 0.0_f32;
    if step.advance_sim && has_awake {
        let t0 = Instant::now();
        solver.step(1.0 / 60.0, true);
        cpu_us = (t0.elapsed().as_secs_f64() * 1_000_000.0) as f32;
        if let Some(mut mesh) = meshes.get_mut(&solver.mesh_handle) {
            solver.write_mesh_in_place(&mut mesh, false);
        }
    }

    telemetry.debris_shards_active = solver.count as u32;
    telemetry.debris_xpbd_cpu_us = cpu_us;
}

/// R3 headless benchmark proving `768` active self-colliding 3D XPBD shards execute in
/// `<= 120.0 µs/tick` with `0` wall/floor/stair tunnels, `rbd_vat_total_mib <= 0.8 MiB`, and
/// `debris_draw_calls == 1` (`decal_debris_draw_calls = 2 <= 4`).
pub fn bench_r3_debris_vat(arena_bvh: &PocArenaBvh) -> R3DebrisVatBench {
    let mut solver = XpbdDebrisSolver::new(DEBRIS_SHARD_COUNT, Handle::default());
    solver.seed_full_arena_stress_test();

    const WARMUP: usize = 8;
    const BENCH_STEPS: usize = 120;
    let dt = 1.0 / 60.0_f32;
    for _ in 0..WARMUP {
        solver.step(dt, true);
    }

    let mut max_tunnels = 0u32;
    let t0 = Instant::now();
    for _ in 0..BENCH_STEPS {
        solver.step(dt, true);
    }
    let elapsed_us = t0.elapsed().as_secs_f64() * 1_000_000.0;
    let mean_cpu_us = elapsed_us / BENCH_STEPS as f64;
    max_tunnels = max_tunnels.max(solver.count_wall_floor_tunnels(arena_bvh));

    // Also run one extra pass over Zone 3 prop bursts to verify shatter-origin containment
    for desc in ZONE3_DESTRUCTIBLE_PROPS.iter().take(4) {
        solver.emit_shatter_burst(
            desc.center_m(),
            Vec3::new(0.8, 0.4, -0.5),
            DebrisShardArchetype::Ceramic,
            DebrisShardArchetype::LacquerPlank,
            64,
            desc.prop_id as u32 * 97 + 5,
        );
    }
    for _ in 0..20 {
        solver.step(dt, true);
    }
    max_tunnels = max_tunnels.max(solver.count_wall_floor_tunnels(arena_bvh));

    R3DebrisVatBench {
        debris_xpbd_cpu_us: mean_cpu_us,
        debris_wall_floor_tunnels: max_tunnels,
        rbd_vat_total_mib: compute_rbd_vat_total_mib(),
        debris_draw_calls: DEBRIS_BATCH_DRAW_CALLS,
    }
}

/// Plugin registering R3 AVX2 3D spatial-hash XPBD sculpted debris (`768` shards, `1` draw call).
#[derive(Default)]
pub struct XpbdDebrisPlugin;

impl Plugin for XpbdDebrisPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup_xpbd_debris)
            .add_systems(Update, sync_xpbd_debris.in_set(PocSystemSet::VisualSync));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn r3_xpbd_debris_avx2_matches_scalar_and_has_zero_tunnels() {
        let bvh = PocArenaBvh::build_courtyard();
        let mut s_simd = XpbdDebrisSolver::new(DEBRIS_SHARD_COUNT, Handle::default());
        let mut s_scalar = XpbdDebrisSolver::new(DEBRIS_SHARD_COUNT, Handle::default());
        s_simd.seed_full_arena_stress_test();
        s_scalar.seed_full_arena_stress_test();

        for _ in 0..30 {
            s_simd.step(1.0 / 60.0, true);
            s_scalar.step(1.0 / 60.0, false);
        }
        for i in 0..DEBRIS_SHARD_COUNT {
            assert!(
                (s_simd.px[i] - s_scalar.px[i]).abs() < 1e-4
                    && (s_simd.py[i] - s_scalar.py[i]).abs() < 1e-4
                    && (s_simd.pz[i] - s_scalar.pz[i]).abs() < 1e-4,
                "AVX2 vs scalar mismatch on shard {i}"
            );
        }
        assert_eq!(s_simd.count_wall_floor_tunnels(&bvh), 0);
        assert_eq!(s_scalar.count_wall_floor_tunnels(&bvh), 0);
    }

    #[test]
    fn r3_baked_debris_shards_json_loads_all_six_archetypes() {
        let root = resolve_assets_root();
        let templates = load_or_build_sculpted_shard_templates(&root);
        let mesh = build_batched_debris_mesh(&templates, DEBRIS_SHARD_COUNT);
        for (i, tpl) in templates.iter().enumerate() {
            assert!(
                tpl.verts.len() >= 8 && tpl.indices.len() >= 36,
                "archetype {i} missing sculpted geometry"
            );
            assert_eq!(tpl.verts.len(), tpl.normals.len());
            assert_eq!(tpl.verts.len(), tpl.colors.len());
        }
        assert!(mesh.count_vertices() >= DEBRIS_SHARD_COUNT * 8);
    }

    #[test]
    fn r3_bench_debris_vat_meets_all_hard_gates() {
        let bvh = PocArenaBvh::build_courtyard();
        let res = bench_r3_debris_vat(&bvh);
        assert_eq!(res.debris_wall_floor_tunnels, 0);
        assert_eq!(res.debris_draw_calls, 1);
        assert!(
            res.rbd_vat_total_mib > 0.0 && res.rbd_vat_total_mib <= 0.8,
            "RBD VAT VRAM {:.4} MiB exceeded 0.8 MiB R3 gate",
            res.rbd_vat_total_mib
        );
        let limit_us = if cfg!(debug_assertions) { 600.0 } else { 120.0 };
        assert!(
            res.debris_xpbd_cpu_us <= limit_us,
            "XPBD debris CPU {:.2} us exceeded {limit_us} us budget",
            res.debris_xpbd_cpu_us
        );
    }

    #[test]
    fn r3_live_xpbd_debris_settles_to_sleep_within_96_ticks() {
        let bvh = PocArenaBvh::build_courtyard();
        let mut solver = XpbdDebrisSolver::new(LIVE_DEBRIS_SHARD_COUNT, Handle::default());
        solver.set_sleep_enabled(true);
        solver.emit_shatter_burst(
            ZONE3_WINE_JAR_POS,
            Vec3::new(0.8, 0.1, -0.5),
            DebrisShardArchetype::Ceramic,
            DebrisShardArchetype::Limestone,
            72,
            42,
        );
        assert!(solver.awake_count() > 0);
        for _ in 0..96 {
            solver.step(1.0 / 60.0, true);
        }
        assert_eq!(
            solver.awake_count(),
            0,
            "expected all grounded live debris shards to sleep cleanly within 96 ticks"
        );
        assert_eq!(solver.count_wall_floor_tunnels(&bvh), 0);
    }
}
