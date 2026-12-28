//! Track 2 Wave `U4`: Production SOTA Wuxia VFX Pipeline (`sota_vfx.rs`)
//!
//! Graduates Track 1 (`R0–R4`) into live 31-region `jianghu_client` strictly one-way from
//! `Res<SimRes>` and `vfx.rs`:
//! 1. **Depth-Writing Masked WPO (`wuxia_masked_wpo.wesl`):** `AlphaMode::Mask(0.5)` + mirrored
//!    `prepass_*` shaders + `1.8 px` `fwidth` sumi-ink rim + `Dot Product-Based Reflection` +
//!    scrolling Voronoi Caustics + `lake_return` AgX shoulder, wired onto `BladeArc`, `Whirlwind`,
//!    `MeridianDash`, Menpai slashes, and 36-segment Catmull-Rom `HeroSwordTrailState`.
//! 2. **4 Elemental 6-Way Optical-Flow Atlases (`wuxia_pyro_6way.wesl`):** Loads `@blender-baker`'s
//!    `pyro_6way` (`8×8`), `ink_dust_6way` (`4×4`), `water_mist_6way` (`4×4`), and `frost_vapor_6way`
//!    (`4×4`) atlases (`<= 10.8 MiB` combined) with dynamic Song sun + 2-slot pooled flash lights
//!    strictly inside `MAX_ACTIVE_POINT_LIGHTS = 20`!
//! 3. **Single-Draw Instanced `ShaderBuffer` POM Decals (`wuxia_pom_decal.wesl`):** Replaces up to
//!    `220` individual flat `FloorDecal` quads with **1 single draw call** (`8–16` layer adaptive
//!    `textureSampleGrad` POM + 4-step sun self-shadowing + `30 m` LOD + bimodal wet blood/wine/ink).
//! 4. **11-Prop Pivot+Quat RBD VAT 3.0 (`rbd_vat.wesl`):** Loads all 11 baked Song destructible
//!    prop packs (`0.7364 MiB <= 1.2 MiB`) with mirrored prepass + backface culling + linear
//!    Northern Song weathering tints.
//! 5. **AVX2 8-Wide SoA 3D Spatial-Hash XPBD Sculpted Debris:** Replaces flat `DebrisSlot` cubes
//!    with 6 sculpted fractured shard archetypes rendered in **1 single batched PBR draw call**
//!    with sleep-on-settle (`decal_debris_draw_calls = 2 <= 4`, `< 0.12 ms` CPU).
//! 6. **Vector-Heat Crease-Smoothed Crawling Elemental Arcs:** Advects `256` walkers over
//!    `hm08_surface_flow.json` / `citizen_72j_surface_flow.json` (`< 0.08 ms` CPU, `0` crease stalls)
//!    rendered in **1 single batched `AlphaMode::Mask(0.5)` Mode 5 draw call**.

mod ground_fire;

use std::{
    f32::consts::{PI, TAU},
    fs,
    ops::BitXor,
    path::{Path, PathBuf},
    time::Instant,
};

use bevy::{
    asset::RenderAssetUsages,
    camera::{primitives::Aabb, visibility::NoAutoAabb},
    ecs::system::SystemParam,
    gltf::GltfAssetLabel,
    image::{ImageAddressMode, ImageFilterMode, ImageSampler, ImageSamplerDescriptor},
    light::NotShadowCaster,
    material::OpaqueRendererMethod,
    mesh::{Indices, MeshVertexBufferLayoutRef, PrimitiveTopology, VertexAttributeValues},
    pbr::{MaterialPipeline, MaterialPipelineKey, MeshPipelineKey},
    prelude::*,
    render::{
        render_resource::{
            AsBindGroup, Extent3d, Face, RenderPipelineDescriptor, ShaderType,
            SpecializedMeshPipelineError, TextureDimension, TextureFormat,
        },
        storage::ShaderBuffer,
    },
    shader::ShaderRef,
};
use jianghu_core::user_options::ArtStyleOption;
use jianghu_sim::{
    DecalKind, SimVfxKind,
    sim::{CombatVfxEventKind, DestructiblePropKind},
};
use jianghu_world::PropMaterial;
use rustc_hash::FxHashMap;
use serde::Deserialize;

use crate::{
    LaunchConfig, SimRes,
    actors::m,
    gpu_pbd_client::{GpuPbdClientPulseQueue, GpuPbdShockwaveImpulse, GpuPbdWakeImpulse},
    guoman_style::ActiveArtStyle,
    world_render::SunLight,
};

/// Maximum instanced POM ground decals rendered in 1 `ShaderBuffer` draw call.
pub const MAX_POM_DECALS: usize = 220;
/// Hard cap on concurrent transient `WuxiaMaskedWpoMaterial` ribbons/rings (`vfx_gpu_ms <= 2.2 ms`).
pub const MAX_CONCURRENT_TRANSIENT_WPO: usize = 20;
/// Hard cap on concurrent `WuxiaPyro6WayMaterial` volumetric plumes.
pub const MAX_CONCURRENT_PYRO_6WAY: usize = 10;
/// Pooled transient flash `PointLight` slots strictly honoring `MAX_ACTIVE_POINT_LIGHTS = 20`.
pub const MAX_POOLED_FLASH_LIGHTS: usize = 2;
/// Live batched AVX2 XPBD sculpted debris shard pool (`336 = 42 × 8` AVX2 lanes = `56 × 6` archetypes).
pub const LIVE_DEBRIS_SHARD_COUNT: usize = 336;
/// Number of distinct sculpted Northern Song debris shard archetypes.
pub const DEBRIS_ARCHETYPE_COUNT: usize = 6;
/// Active Vector-Heat crawling elemental arc walkers (`128` HM08 + `128` 72J).
pub const SURFACE_ARC_WALKER_COUNT: usize = 256;
/// Combined decal + debris draw call count (`1` instanced POM decal + `1` batched XPBD debris).
pub const SOTA_DECAL_DEBRIS_DRAW_CALLS: u32 = 2;

const VISIBLE_ARC_TRAILS: usize = 18;
const TRAIL_KNOTS: usize = 8;
const CREASE_SURFACE_OFFSET_M: f32 = 0.020;
const HASH_CELL_SIZE_M: f32 = 0.30;
const INV_HASH_CELL_SIZE: f32 = 1.0 / HASH_CELL_SIZE_M;
const HASH_TABLE_SIZE: usize = 4_096;
const HASH_TABLE_MASK: usize = HASH_TABLE_SIZE - 1;
const HASH_BUCKET_CAP: usize = 4;
const PROCEDURAL_VAT_PIECES: usize = 24;
const PROCEDURAL_VAT_FRAMES: usize = 64;
const MAX_ACTIVE_RBD_VAT_ENTITIES: usize = 16;

/// All 11 Northern Song destructible prop archetypes mapped 1-to-1 to `@blender-baker`'s RBD VAT pack.
pub const ALL_RBD_VAT_KINDS: [DestructiblePropKind; 11] = [
    DestructiblePropKind::WineJar,
    DestructiblePropKind::WineVat,
    DestructiblePropKind::TeaTable,
    DestructiblePropKind::WoodBench,
    DestructiblePropKind::BanquetTable,
    DestructiblePropKind::InkScreen,
    DestructiblePropKind::DoorLeaf,
    DestructiblePropKind::BambooClump,
    DestructiblePropKind::BronzeBrazier,
    DestructiblePropKind::StoneGuardianLion,
    DestructiblePropKind::BronzeBellStand,
];

#[inline]
pub const fn destructible_kind_index(kind: DestructiblePropKind) -> usize {
    match kind {
        DestructiblePropKind::WineJar => 0,
        DestructiblePropKind::WineVat => 1,
        DestructiblePropKind::TeaTable => 2,
        DestructiblePropKind::WoodBench => 3,
        DestructiblePropKind::BanquetTable => 4,
        DestructiblePropKind::InkScreen => 5,
        DestructiblePropKind::DoorLeaf => 6,
        DestructiblePropKind::BambooClump => 7,
        DestructiblePropKind::BronzeBrazier => 8,
        DestructiblePropKind::StoneGuardianLion => 9,
        DestructiblePropKind::BronzeBellStand => 10,
    }
}

#[inline]
const fn destructible_kind_stem(kind: DestructiblePropKind) -> &'static str {
    match kind {
        DestructiblePropKind::WineJar => "wine_jar",
        DestructiblePropKind::WineVat => "wine_vat",
        DestructiblePropKind::TeaTable => "tea_table",
        DestructiblePropKind::WoodBench => "wood_bench",
        DestructiblePropKind::BanquetTable => "banquet_table",
        DestructiblePropKind::InkScreen => "ink_screen",
        DestructiblePropKind::DoorLeaf => "door_leaf",
        DestructiblePropKind::BambooClump => "bamboo_clump",
        DestructiblePropKind::BronzeBrazier => "bronze_brazier",
        DestructiblePropKind::StoneGuardianLion => "stone_guardian_lion",
        DestructiblePropKind::BronzeBellStand => "bronze_bell_stand",
    }
}

// ---------------------------------------------------------------------------
// 1. Custom Bevy 0.20.1 WESL Materials (Masked WPO, 6-Way Pyro, POM Decal, RBD VAT)
// ---------------------------------------------------------------------------

#[derive(ShaderType, Clone, Copy, Debug, Default)]
pub struct WuxiaMaskedWpoParams {
    pub core_hdr: Vec4,
    pub rim_color: Vec4,
    pub wpo_params: Vec4,
    pub mask_params: Vec4,
    pub water_cfg: Vec4,
}

#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub struct WuxiaMaskedWpoMaterial {
    #[uniform(0)]
    pub fx: WuxiaMaskedWpoParams,
    #[texture(1)]
    #[sampler(2)]
    pub flow_tex: Handle<Image>,
    #[texture(3)]
    pub caustics_tex: Handle<Image>,
    #[texture(4)]
    pub flipbook_tex: Handle<Image>,
    pub alpha_mode: AlphaMode,
}

impl Material for WuxiaMaskedWpoMaterial {
    fn vertex_shader() -> ShaderRef {
        "shaders/wuxia_masked_wpo.wesl".into()
    }

    fn fragment_shader() -> ShaderRef {
        "shaders/wuxia_masked_wpo.wesl".into()
    }

    fn prepass_vertex_shader() -> ShaderRef {
        "shaders/wuxia_masked_wpo.wesl".into()
    }

    fn prepass_fragment_shader() -> ShaderRef {
        "shaders/wuxia_masked_wpo.wesl".into()
    }

    fn alpha_mode(&self) -> AlphaMode {
        self.alpha_mode
    }

    fn opaque_render_method(&self) -> OpaqueRendererMethod {
        OpaqueRendererMethod::Forward
    }

    fn specialize(
        _pipeline: &MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _layout: &MeshVertexBufferLayoutRef,
        _key: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        descriptor.primitive.cull_mode = None;
        Ok(())
    }
}

#[derive(ShaderType, Clone, Copy, Debug, Default)]
pub struct WuxiaPyro6WayParams {
    pub anim: Vec4,
    pub smoke_tint: Vec4,
    pub emissive_cfg: Vec4,
    pub volume_cfg: Vec4,
    pub local_light_0_pos: Vec4,
    pub local_light_0_col: Vec4,
    pub local_light_1_pos: Vec4,
    pub local_light_1_col: Vec4,
}

#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub struct WuxiaPyro6WayMaterial {
    #[uniform(0)]
    pub pyro: WuxiaPyro6WayParams,
    #[texture(1)]
    #[sampler(2)]
    pub lm_pos_tex: Handle<Image>,
    #[texture(3)]
    pub lm_neg_tex: Handle<Image>,
    #[texture(4)]
    pub flow_tex: Handle<Image>,
}

impl Material for WuxiaPyro6WayMaterial {
    fn vertex_shader() -> ShaderRef {
        "shaders/wuxia_pyro_6way.wesl".into()
    }

    fn fragment_shader() -> ShaderRef {
        "shaders/wuxia_pyro_6way.wesl".into()
    }

    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Blend
    }

    fn specialize(
        _pipeline: &MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _layout: &MeshVertexBufferLayoutRef,
        _key: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        descriptor.primitive.cull_mode = None;
        Ok(())
    }
}

#[derive(ShaderType, Clone, Copy, Debug, Default)]
pub struct PomDecalGlobalParams {
    pub params: Vec4,
    pub sun_and_wet: Vec4,
}

/// Exact 48-byte GPU record matching `PomDecalRecord` in `wuxia_pom_decal.wesl`.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct PomDecalRecord {
    pub world_pos: [f32; 3],
    pub yaw: f32,
    pub radius_m: f32,
    pub age_sec: f32,
    pub kind: u32,
    pub intensity: f32,
    pub glow_color: [f32; 4],
}

impl PomDecalRecord {
    #[inline]
    pub fn to_bytes(self) -> [u8; 48] {
        let mut out = [0u8; 48];
        out[0..4].copy_from_slice(&self.world_pos[0].to_le_bytes());
        out[4..8].copy_from_slice(&self.world_pos[1].to_le_bytes());
        out[8..12].copy_from_slice(&self.world_pos[2].to_le_bytes());
        out[12..16].copy_from_slice(&self.yaw.to_le_bytes());
        out[16..20].copy_from_slice(&self.radius_m.to_le_bytes());
        out[20..24].copy_from_slice(&self.age_sec.to_le_bytes());
        out[24..28].copy_from_slice(&self.kind.to_le_bytes());
        out[28..32].copy_from_slice(&self.intensity.to_le_bytes());
        for (i, c) in self.glow_color.iter().enumerate() {
            let off = 32 + i * 4;
            out[off..off + 4].copy_from_slice(&c.to_le_bytes());
        }
        out
    }
}

pub fn pack_pom_decals_bytes(records: &[PomDecalRecord]) -> Vec<u8> {
    if records.is_empty() {
        return PomDecalRecord::default().to_bytes().to_vec();
    }
    let mut bytes = Vec::with_capacity(records.len() * 48);
    for rec in records {
        bytes.extend_from_slice(&rec.to_bytes());
    }
    bytes
}

#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub struct WuxiaPomDecalMaterial {
    #[uniform(0)]
    pub cfg: PomDecalGlobalParams,
    #[texture(1)]
    #[sampler(2)]
    pub height_tex: Handle<Image>,
    #[texture(3)]
    pub normal_tex: Handle<Image>,
    #[texture(4)]
    pub blood_tex: Handle<Image>,
    #[storage(5, read_only)]
    pub decals: Handle<ShaderBuffer>,
}

impl Material for WuxiaPomDecalMaterial {
    fn vertex_shader() -> ShaderRef {
        "shaders/wuxia_pom_decal.wesl".into()
    }

    fn fragment_shader() -> ShaderRef {
        "shaders/wuxia_pom_decal.wesl".into()
    }

    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Blend
    }

    fn specialize(
        _pipeline: &MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _layout: &MeshVertexBufferLayoutRef,
        _key: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        descriptor.primitive.cull_mode = None;
        Ok(())
    }
}

#[derive(ShaderType, Clone, Copy, Debug, Default)]
pub struct RbdVatParams {
    pub playback: Vec4,
    pub exterior_pbr: Vec4,
    pub interior_pbr: Vec4,
    pub cfg: Vec4,
}

#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub struct RbdVatMaterial {
    #[uniform(0)]
    pub vat: RbdVatParams,
    #[texture(1)]
    #[sampler(3)]
    pub vat_pos_tex: Handle<Image>,
    #[texture(2)]
    pub vat_rot_tex: Handle<Image>,
}

impl Material for RbdVatMaterial {
    fn vertex_shader() -> ShaderRef {
        "shaders/rbd_vat.wesl".into()
    }

    fn fragment_shader() -> ShaderRef {
        "shaders/rbd_vat.wesl".into()
    }

    fn prepass_vertex_shader() -> ShaderRef {
        "shaders/rbd_vat.wesl".into()
    }

    fn prepass_fragment_shader() -> ShaderRef {
        "shaders/rbd_vat.wesl".into()
    }

    fn opaque_render_method(&self) -> OpaqueRendererMethod {
        OpaqueRendererMethod::Forward
    }

    fn specialize(
        _pipeline: &MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _layout: &MeshVertexBufferLayoutRef,
        key: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        descriptor.primitive.cull_mode = if key.mesh_key.contains(MeshPipelineKey::INVERT_CULLING) {
            Some(Face::Front)
        } else {
            Some(Face::Back)
        };
        Ok(())
    }
}

// ---------------------------------------------------------------------------
// 2. Public Telemetry & Bridge API (One-Way Consumer + `vfx.rs` Integration)
// ---------------------------------------------------------------------------

/// Elemental 6-way optical-flow volume archetype matching `@blender-baker`'s 4 baked atlases.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Elemental6WayKind {
    Pyro = 0,
    InkDust = 1,
    WaterMist = 2,
    FrostVapor = 3,
}

impl Elemental6WayKind {
    pub const COUNT: usize = 4;
}

/// Crawling elemental arc color & behavior style for Vector-Heat surface traversal.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum ElementalCrawlKind {
    Lightning = 0,
    Frost = 1,
    Ember = 2,
    Qi = 3,
}

/// Sculpted Northern Song debris shard archetypes matching `models/rbd_vat/debris_shards.json`.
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
    pub const fn from_prop_material(mat: PropMaterial) -> Self {
        match mat {
            PropMaterial::Ceramic => Self::Ceramic,
            PropMaterial::LacquerWood | PropMaterial::TimberDoor => Self::LacquerPlank,
            PropMaterial::TimberCrate | PropMaterial::WeaponRack => Self::WoodDowel,
            PropMaterial::IronBrazier => Self::Bronze,
            PropMaterial::Bamboo | PropMaterial::PaperScreen | PropMaterial::SilkLantern => {
                Self::Bamboo
            }
        }
    }

    #[inline]
    pub const fn from_destructible_kind(kind: DestructiblePropKind) -> Self {
        match kind {
            DestructiblePropKind::WineJar | DestructiblePropKind::WineVat => Self::Ceramic,
            DestructiblePropKind::TeaTable
            | DestructiblePropKind::BanquetTable
            | DestructiblePropKind::InkScreen
            | DestructiblePropKind::DoorLeaf => Self::LacquerPlank,
            DestructiblePropKind::WoodBench => Self::WoodDowel,
            DestructiblePropKind::StoneGuardianLion => Self::Limestone,
            DestructiblePropKind::BronzeBrazier | DestructiblePropKind::BronzeBellStand => {
                Self::Bronze
            }
            DestructiblePropKind::BambooClump => Self::Bamboo,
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

    #[inline]
    pub const fn baked_albedo_tint(self) -> [f32; 3] {
        // Dark weathered Northern Song walnut, aged clay, celadon & bluestone (`0.42-0.50x`, zero pastel Lego!)
        match self {
            Self::Ceramic => [0.16, 0.13, 0.11],
            Self::LacquerPlank => [0.14, 0.10, 0.08],
            Self::WoodDowel => [0.13, 0.11, 0.09],
            Self::Limestone => [0.045, 0.052, 0.060],
            Self::Bronze => [0.22, 0.19, 0.14],
            Self::Bamboo => [0.15, 0.17, 0.12],
        }
    }

    #[inline]
    pub const fn linear_albedo(self) -> [f32; 4] {
        match self {
            Self::Ceramic => [0.11, 0.065, 0.035, 1.0],
            Self::LacquerPlank => [0.10, 0.042, 0.024, 1.0],
            Self::WoodDowel => [0.10, 0.065, 0.038, 1.0],
            Self::Limestone => [0.055, 0.060, 0.068, 1.0],
            Self::Bronze => [0.21, 0.15, 0.065, 1.0],
            Self::Bamboo => [0.085, 0.125, 0.062, 1.0],
        }
    }
}

/// Live read-only telemetry resource for `track_log.jsonl`, HUD debug, and Wave `U4` verification.
#[derive(Resource, Clone, Debug, Default)]
pub struct SotaVfxTelemetry {
    pub masked_wpo_active: u32,
    pub pyro_6way_active: u32,
    pub pom_decals_active: u32,
    pub decal_debris_draw_calls: u32,
    pub rbd_vat_active: u32,
    pub debris_shards_active: u32,
    pub debris_xpbd_cpu_us: f32,
    pub surface_arc_cpu_us: f32,
    pub surface_arc_stalls: u32,
    pub pooled_flash_lights_active: u32,
    pub vfx_vram_mib: f32,
    pub rbd_vat_vram_mib: f32,
    pub pyro_atlases_loaded: u32,
    pub rbd_vat_archetypes_loaded: u32,
}

/// Queued high-level visual requests submitted by `vfx.rs::drain_and_spawn_vfx` for SOTA rendering.
#[derive(Clone, Copy, Debug)]
pub struct SotaVfxRequest {
    pub kind: SimVfxKind,
    pub pos: Vec3,
    pub yaw_rad: f32,
    pub radius_m: f32,
    pub hdr_rgb: [f32; 3],
    pub charge_stage: u8,
}

/// Bridge resource connecting `vfx.rs` to `SotaVfxClientPlugin` (when mounted, `vfx.rs` delegates
/// WPO slashes, 6-way elemental plumes, instanced POM decals, and sculpted XPBD debris cleanly!).
#[derive(Resource, Default)]
pub struct SotaVfxBridge {
    pub pending_requests: Vec<SotaVfxRequest>,
    pub hero_trail_wpo_mat: Option<Handle<WuxiaMaskedWpoMaterial>>,
    pub sota_decals_active: bool,
    pub sota_debris_active: bool,
}

// ---------------------------------------------------------------------------
// 3. Deterministic Procedural Helpers & Manifest Asset Loaders
// ---------------------------------------------------------------------------

#[inline]
const fn pcg32(v_in: u32) -> u32 {
    let state = v_in.wrapping_mul(747_796_405).wrapping_add(2_891_336_453);
    let word = ((state >> ((state >> 28).wrapping_add(4))) ^ state).wrapping_mul(277_803_737);
    (word >> 22) ^ word
}

#[inline]
fn hash_f01(seed: u32) -> f32 {
    (pcg32(seed) & 0x00FF_FFFF) as f32 * (1.0 / 16_777_216.0)
}

#[inline]
fn tile_hash2(ix: i32, iy: i32, period: i32, seed: u32) -> f32 {
    let px = ix.rem_euclid(period) as u32;
    let py = iy.rem_euclid(period) as u32;
    hash_f01(px ^ pcg32(py.wrapping_add(seed)))
}

fn tile_noise(u: f32, v: f32, period: i32, seed: u32) -> f32 {
    let gx = u * period as f32;
    let gy = v * period as f32;
    let ix = gx.floor() as i32;
    let iy = gy.floor() as i32;
    let fx = gx - ix as f32;
    let fy = gy - iy as f32;
    let sx = fx * fx * (3.0 - 2.0 * fx);
    let sy = fy * fy * (3.0 - 2.0 * fy);
    let a = tile_hash2(ix, iy, period, seed);
    let b = tile_hash2(ix + 1, iy, period, seed);
    let c = tile_hash2(ix, iy + 1, period, seed);
    let d = tile_hash2(ix + 1, iy + 1, period, seed);
    let ab = a + (b - a) * sx;
    let cd = c + (d - c) * sx;
    ab + (cd - ab) * sy
}

fn tile_fbm(u: f32, v: f32, base_period: i32, seed: u32) -> f32 {
    tile_noise(u, v, base_period, seed) * 0.56
        + tile_noise(u, v, base_period * 2, seed.wrapping_add(137)) * 0.29
        + tile_noise(u, v, base_period * 4, seed.wrapping_add(311)) * 0.15
}

fn make_rgba8_image(
    width: u32,
    height: u32,
    data: Vec<u8>,
    srgb: bool,
    address: ImageAddressMode,
) -> Image {
    let format = if srgb {
        TextureFormat::Rgba8UnormSrgb
    } else {
        TextureFormat::Rgba8Unorm
    };
    let mut img = Image::new(
        Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        format,
        RenderAssetUsages::default(),
    );
    img.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: address,
        address_mode_v: address,
        address_mode_w: address,
        mag_filter: ImageFilterMode::Linear,
        min_filter: ImageFilterMode::Linear,
        mipmap_filter: ImageFilterMode::Linear,
        ..default()
    });
    img
}

fn make_rgba32f_vat_image(width: u32, height: u32, pixels: &[[f32; 4]]) -> Image {
    let mut bytes = Vec::with_capacity(pixels.len() * 16);
    for p in pixels {
        for c in p {
            bytes.extend_from_slice(&c.to_le_bytes());
        }
    }
    let mut img = Image::new(
        Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        bytes,
        TextureFormat::Rgba32Float,
        RenderAssetUsages::default(),
    );
    img.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::ClampToEdge,
        address_mode_v: ImageAddressMode::ClampToEdge,
        mag_filter: ImageFilterMode::Nearest,
        min_filter: ImageFilterMode::Nearest,
        ..default()
    });
    img
}

fn resolve_assets_root(repo_root: &Path) -> PathBuf {
    let direct = repo_root.join("rust/assets");
    if direct.is_dir() {
        return direct;
    }
    PathBuf::from("assets")
}

fn load_png_rgba8_image(path: &Path, address: ImageAddressMode) -> Option<(Image, u64)> {
    let dyn_img = image::open(path).ok()?;
    let rgba = dyn_img.to_rgba8();
    let (w, h) = rgba.dimensions();
    let base_bytes = u64::from(w) * u64::from(h) * 4;
    Some((
        make_rgba8_image(w, h, rgba.into_raw(), false, address),
        base_bytes,
    ))
}

fn build_procedural_water_flow() -> Image {
    let size = 128u32;
    let mut data = vec![0u8; (size * size * 4) as usize];
    for y in 0..size {
        let v = y as f32 / size as f32;
        for x in 0..size {
            let u = x as f32 / size as f32;
            let n1 = tile_fbm(u, v, 6, 41);
            let n2 = tile_fbm(u * 2.0 + n1 * 0.20, v * 1.4, 8, 193);
            let ridge = (1.0 - (n2 * 2.0 - 1.0).abs()).powf(2.0);
            let mask = (n1 * 0.65 + ridge * 0.35).clamp(0.0, 1.0);
            let idx = ((y * size + x) * 4) as usize;
            data[idx] = (n1 * 255.0) as u8;
            data[idx + 1] = (n2 * 255.0) as u8;
            data[idx + 2] = (ridge * 255.0) as u8;
            data[idx + 3] = (mask * 255.0) as u8;
        }
    }
    make_rgba8_image(size, size, data, false, ImageAddressMode::Repeat)
}

fn build_procedural_water_caustics() -> Image {
    let size = 128u32;
    let cells = 6i32;
    let mut data = vec![0u8; (size * size * 4) as usize];
    for y in 0..size {
        let v = y as f32 / size as f32;
        for x in 0..size {
            let u = x as f32 / size as f32;
            let gx = u * cells as f32;
            let gy = v * cells as f32;
            let cx = gx.floor() as i32;
            let cy = gy.floor() as i32;
            let (mut d1, mut d2) = (9.0_f32, 9.0_f32);
            for oy in -1..=1 {
                for ox in -1..=1 {
                    let nx = cx + ox;
                    let ny = cy + oy;
                    let px = nx as f32 + 0.15 + 0.70 * tile_hash2(nx, ny, cells, 307);
                    let py = ny as f32 + 0.15 + 0.70 * tile_hash2(nx, ny, cells, 509);
                    let d = (gx - px).hypot(gy - py);
                    if d < d1 {
                        d2 = d1;
                        d1 = d;
                    } else if d < d2 {
                        d2 = d;
                    }
                }
            }
            let val = ((1.0 - ((d2 - d1) * 2.8).clamp(0.0, 1.0)).powf(2.6) * 255.0) as u8;
            let idx = ((y * size + x) * 4) as usize;
            data[idx..idx + 4].copy_from_slice(&[val, val, val, 255]);
        }
    }
    make_rgba8_image(size, size, data, false, ImageAddressMode::Repeat)
}

fn build_procedural_fire_noise() -> Image {
    let size = 128u32;
    let mut data = vec![0u8; (size * size * 4) as usize];
    for y in 0..size {
        let v = y as f32 / size as f32;
        for x in 0..size {
            let u = x as f32 / size as f32;
            let warp = tile_fbm(u, v, 4, 701);
            let flame = tile_fbm(u * 1.5 + warp * 0.25, v * 0.85, 8, 919);
            let wisp = tile_fbm(u * 2.0, v * 1.5, 10, 1103);
            let core = (flame * 0.72 + wisp * 0.28).clamp(0.0, 1.0);
            let mask = ((core - 0.14) / 0.86).clamp(0.0, 1.0);
            let idx = ((y * size + x) * 4) as usize;
            data[idx] = (core * 255.0) as u8;
            data[idx + 1] = (wisp * 255.0) as u8;
            data[idx + 2] = (warp * 255.0) as u8;
            data[idx + 3] = (mask * 255.0) as u8;
        }
    }
    make_rgba8_image(size, size, data, false, ImageAddressMode::Repeat)
}

fn build_procedural_compact_flipbook() -> Image {
    let grid = 8u32;
    let cell = 16u32;
    let size = grid * cell;
    let mut data = vec![0u8; (size * size * 4) as usize];
    for row in 0..grid {
        for col in 0..grid {
            let f_idx = row * grid + col;
            let t = f_idx as f32 / 63.0;
            let expand_r = 0.20 + t.powf(0.65) * 0.72;
            for ly in 0..cell {
                let ny = (ly as f32 + 0.5) / cell as f32 * 2.0 - 1.0;
                for lx in 0..cell {
                    let nx = (lx as f32 + 0.5) / cell as f32 * 2.0 - 1.0;
                    let r = nx.hypot(ny);
                    let n = tile_fbm(
                        (nx * 0.5 + 0.5).rem_euclid(1.0),
                        (ny * 0.5 + 0.5 - t * 0.35).rem_euclid(1.0),
                        6,
                        1453,
                    );
                    let outer =
                        1.0 - ((r + (n - 0.5) * 0.22 - expand_r * 0.65) / 0.38).clamp(0.0, 1.0);
                    let fade = (1.0 - ((t - 0.72) / 0.28).clamp(0.0, 1.0)).powf(0.8);
                    let density = (outer * (0.55 + 0.55 * n) * fade).clamp(0.0, 1.0);
                    let temp = (outer * (1.0 - t * 0.85)).clamp(0.0, 1.0);
                    let idx = (((row * cell + ly) * size + (col * cell + lx)) * 4) as usize;
                    data[idx] = (temp * 255.0) as u8;
                    data[idx + 1] = ((temp * temp) * 255.0) as u8;
                    data[idx + 2] = (n * 255.0) as u8;
                    data[idx + 3] = (density * 255.0) as u8;
                }
            }
        }
    }
    make_rgba8_image(size, size, data, false, ImageAddressMode::ClampToEdge)
}

fn build_procedural_6way_triplet(grid: u32) -> (Image, Image, Image) {
    let cell = 32u32;
    let size = grid * cell;
    let n_bytes = (size * size * 4) as usize;
    let mut pos_data = vec![0u8; n_bytes];
    let mut neg_data = vec![0u8; n_bytes];
    let mut flow_data = vec![0u8; n_bytes];
    let total = (grid * grid).saturating_sub(1).max(1) as f32;

    for row in 0..grid {
        for col in 0..grid {
            let t = (row * grid + col) as f32 / total;
            let rad = 0.32 + 0.52 * t.powf(0.55);
            let life = (1.0 - ((t - 0.78) / 0.22).clamp(0.0, 1.0)).powf(0.85);
            for ly in 0..cell {
                let v = (ly as f32 + 0.5) / cell as f32;
                let ny = (0.5 - v) * 2.0;
                for lx in 0..cell {
                    let u = (lx as f32 + 0.5) / cell as f32;
                    let nx = (u - 0.5) * 2.0;
                    let d = nx.hypot(ny);
                    let curl = tile_fbm(u, (v - t * 0.35).rem_euclid(1.0), 4, 2713);
                    let h = (1.0 - (d / rad).clamp(0.0, 1.0)).powf(0.85);
                    let alpha = (h * (0.68 + 0.42 * curl) * life).clamp(0.0, 1.0);
                    let nrm = Vec3::new(nx / rad.max(0.1), ny / rad.max(0.1), h.max(0.15))
                        .normalize_or(Vec3::Z);
                    let temp =
                        (h.powf(1.8) * (1.0 - t * 0.85) * (0.7 + 0.4 * curl)).clamp(0.0, 1.0);
                    let idx = (((row * cell + ly) * size + (col * cell + lx)) * 4) as usize;
                    pos_data[idx] = ((0.2 + 0.8 * (nrm.x * 0.5 + 0.5)) * alpha * 255.0) as u8;
                    pos_data[idx + 1] = ((0.2 + 0.8 * (nrm.y * 0.5 + 0.5)) * alpha * 255.0) as u8;
                    pos_data[idx + 2] = ((0.2 + 0.8 * (nrm.z * 0.5 + 0.5)) * alpha * 255.0) as u8;
                    pos_data[idx + 3] = (alpha * 255.0) as u8;
                    neg_data[idx] = ((0.2 + 0.8 * (-nrm.x * 0.5 + 0.5)) * alpha * 255.0) as u8;
                    neg_data[idx + 1] = ((0.2 + 0.8 * (-nrm.y * 0.5 + 0.5)) * alpha * 255.0) as u8;
                    neg_data[idx + 2] = ((0.2 + 0.6 * (1.0 - alpha * 0.5)) * 255.0) as u8;
                    neg_data[idx + 3] = (temp * 255.0) as u8;
                    flow_data[idx] = ((0.5 + 0.35 * nx).clamp(0.0, 1.0) * 255.0) as u8;
                    flow_data[idx + 1] = ((0.42 - 0.25 * ny).clamp(0.0, 1.0) * 255.0) as u8;
                    flow_data[idx + 2] = (curl * 255.0) as u8;
                    flow_data[idx + 3] = 255;
                }
            }
        }
    }
    (
        make_rgba8_image(size, size, pos_data, false, ImageAddressMode::ClampToEdge),
        make_rgba8_image(size, size, neg_data, false, ImageAddressMode::ClampToEdge),
        make_rgba8_image(size, size, flow_data, false, ImageAddressMode::ClampToEdge),
    )
}

fn build_procedural_fissure_pom_pair() -> (Image, Image) {
    let size = 128u32;
    let mut height_f = vec![1.0_f32; (size * size) as usize];
    for y in 0..size {
        let ny = (y as f32 + 0.5) / size as f32 * 2.0 - 1.0;
        for x in 0..size {
            let nx = (x as f32 + 0.5) / size as f32 * 2.0 - 1.0;
            let r = nx.hypot(ny);
            let ang = ny.atan2(nx);
            let warp = tile_fbm(nx * 0.5 + 0.5, ny * 0.5 + 0.5, 6, 1777) - 0.5;
            let spoke = ((ang + warp * 0.6) * 3.5).sin().abs();
            let crack = (1.0 - (spoke / (0.05 + 0.12 * (1.0 - r.min(1.0)))).min(1.0))
                * (1.0 - ((r - 0.05) / 0.85).clamp(0.0, 1.0));
            let bowl = (1.0 - (r / 0.34).min(1.0)).powf(1.6) * 0.72;
            height_f[(y * size + x) as usize] = 1.0 - bowl.max(crack * 0.94).clamp(0.0, 0.96);
        }
    }
    let mut h_bytes = vec![0u8; (size * size * 4) as usize];
    let mut n_bytes = vec![0u8; (size * size * 4) as usize];
    let sample_h = |ix: i32, iy: i32| -> f32 {
        height_f[iy.clamp(0, size as i32 - 1) as usize * size as usize
            + ix.clamp(0, size as i32 - 1) as usize]
    };
    for y in 0..size as i32 {
        let ny = (y as f32 + 0.5) / size as f32 * 2.0 - 1.0;
        for x in 0..size as i32 {
            let nx = (x as f32 + 0.5) / size as f32 * 2.0 - 1.0;
            let r = nx.hypot(ny);
            let h = sample_h(x, y);
            let d = (1.0 - h).clamp(0.0, 1.0);
            let idx = ((y as u32 * size + x as u32) * 4) as usize;
            h_bytes[idx] = (h * 255.0) as u8;
            h_bytes[idx + 1] = (((d - 0.52) / 0.42).clamp(0.0, 1.0) * 255.0) as u8;
            h_bytes[idx + 2] = ((d * 1.25).clamp(0.0, 1.0) * 255.0) as u8;
            h_bytes[idx + 3] = ((1.0 - ((r - 0.68) / 0.30).clamp(0.0, 1.0)) * 255.0) as u8;
            let dx = sample_h(x + 1, y) - sample_h(x - 1, y);
            let dy = sample_h(x, y + 1) - sample_h(x, y - 1);
            let nrm = Vec3::new(-dx * 6.0, -dy * 6.0, 1.0).normalize();
            n_bytes[idx] = ((nrm.x * 0.5 + 0.5) * 255.0) as u8;
            n_bytes[idx + 1] = ((nrm.y * 0.5 + 0.5) * 255.0) as u8;
            n_bytes[idx + 2] = ((nrm.z * 0.5 + 0.5) * 255.0) as u8;
            n_bytes[idx + 3] = 255;
        }
    }
    (
        make_rgba8_image(size, size, h_bytes, false, ImageAddressMode::ClampToEdge),
        make_rgba8_image(size, size, n_bytes, false, ImageAddressMode::ClampToEdge),
    )
}

fn build_procedural_wet_blood() -> Image {
    let size = 128u32;
    let mut data = vec![0u8; (size * size * 4) as usize];
    let drops: [(f32, f32, f32); 6] = [
        (0.0, 0.0, 0.44),
        (0.32, 0.14, 0.20),
        (-0.26, 0.22, 0.18),
        (0.16, -0.34, 0.16),
        (-0.34, -0.18, 0.14),
        (0.52, -0.12, 0.085),
    ];
    for y in 0..size {
        let ny = (y as f32 + 0.5) / size as f32 * 2.0 - 1.0;
        for x in 0..size {
            let nx = (x as f32 + 0.5) / size as f32 * 2.0 - 1.0;
            let n = tile_fbm(nx * 0.5 + 0.5, ny * 0.5 + 0.5, 6, 2237);
            let mut field = 0.0_f32;
            for &(dx, dy, rad) in &drops {
                let d = (nx - dx).hypot(ny - dy) + (n - 0.5) * 0.14;
                field = field.max((1.0 - (d / rad).min(1.0)).powf(0.65));
            }
            let alpha = ((field - 0.12) / 0.55).clamp(0.0, 1.0);
            let wet = ((field - 0.28) / 0.44).clamp(0.0, 1.0);
            let idx = ((y * size + x) * 4) as usize;
            data[idx] = ((0.45 + 0.55 * field).min(1.0) * 255.0) as u8;
            data[idx + 1] = (wet * 255.0) as u8;
            data[idx + 2] = ((0.5 + 0.5 * (field * 14.0).sin()) * 255.0) as u8;
            data[idx + 3] = (alpha * 255.0) as u8;
        }
    }
    make_rgba8_image(size, size, data, false, ImageAddressMode::ClampToEdge)
}

// ---------------------------------------------------------------------------
// 4. Procedural Meshes (WPO Crescent, Splash Crown, Billboard, 220-Slot Decal Pool)
// ---------------------------------------------------------------------------

fn build_wpo_crescent_mesh(
    inner_r: f32,
    outer_r: f32,
    arc_rad: f32,
    u_segs: usize,
    v_segs: usize,
) -> Mesh {
    let mut positions = Vec::with_capacity((u_segs + 1) * (v_segs + 1));
    let mut normals = Vec::with_capacity((u_segs + 1) * (v_segs + 1));
    let mut uvs = Vec::with_capacity((u_segs + 1) * (v_segs + 1));
    let mut indices = Vec::with_capacity(u_segs * v_segs * 6);
    for iu in 0..=u_segs {
        let u = iu as f32 / u_segs as f32;
        let angle = -arc_rad * 0.5 + u * arc_rad;
        let taper = (u * PI).sin().powf(0.45);
        let r0 = inner_r + (outer_r - inner_r) * (1.0 - taper) * 0.34;
        let r1 = inner_r + (outer_r - inner_r) * (0.30 + 0.70 * taper);
        let (sa, ca) = angle.sin_cos();
        for iv in 0..=v_segs {
            let v = iv as f32 / v_segs as f32;
            let r = r0 + (r1 - r0) * v;
            // Sweeping 3D wave trough rising into an upward-curling breaking crest lip along `v -> 1.0`
            let curl_lip = ((v - 0.52).max(0.0) / 0.48).powf(1.6) * 0.24 * taper;
            let arch_y = (v * PI * 0.88).sin() * 0.26 * taper + curl_lip + (u - 0.5) * 0.16;
            let r_hook = r - ((v - 0.78).max(0.0) / 0.22).powf(1.5) * 0.08 * taper;
            positions.push([ca * r_hook, arch_y, sa * r_hook]);
            let tilt_r = (v * 0.65 - 0.15) * taper;
            normals.push(
                Vec3::new(-ca * tilt_r, 1.0, -sa * tilt_r)
                    .normalize_or(Vec3::Y)
                    .to_array(),
            );
            uvs.push([u, v]);
        }
    }
    let stride = (v_segs + 1) as u32;
    for iu in 0..u_segs as u32 {
        for iv in 0..v_segs as u32 {
            let a = iu * stride + iv;
            let b = (iu + 1) * stride + iv;
            let c = (iu + 1) * stride + iv + 1;
            let d = iu * stride + iv + 1;
            indices.extend_from_slice(&[a, b, c, a, c, d]);
        }
    }
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_indices(Indices::U32(indices));
    mesh
}

fn build_wpo_ring_mesh(inner_r: f32, outer_r: f32, segs: usize, v_segs: usize) -> Mesh {
    let mut positions = Vec::with_capacity((segs + 1) * (v_segs + 1));
    let mut normals = Vec::with_capacity((segs + 1) * (v_segs + 1));
    let mut uvs = Vec::with_capacity((segs + 1) * (v_segs + 1));
    let mut indices = Vec::with_capacity(segs * v_segs * 6);
    for iu in 0..=segs {
        let u = iu as f32 / segs as f32;
        let angle = u * TAU;
        let (sa, ca) = angle.sin_cos();
        for iv in 0..=v_segs {
            let v = iv as f32 / v_segs as f32;
            let r = inner_r + (outer_r - inner_r) * (0.28 + 0.72 * v);
            let y = 0.04 + (v * PI * 0.74).sin() * 0.78;
            positions.push([ca * r, y, sa * r]);
            normals.push([ca * 0.55, 0.835, sa * 0.55]);
            uvs.push([u, v]);
        }
    }
    let stride = (v_segs + 1) as u32;
    for iu in 0..segs as u32 {
        for iv in 0..v_segs as u32 {
            let a = iu * stride + iv;
            let b = (iu + 1) * stride + iv;
            let c = (iu + 1) * stride + iv + 1;
            let d = iu * stride + iv + 1;
            indices.extend_from_slice(&[a, b, c, a, c, d]);
        }
    }
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_indices(Indices::U32(indices));
    mesh
}

fn build_billboard_grid_mesh(subdiv: usize) -> Mesh {
    let mut positions = Vec::with_capacity((subdiv + 1) * (subdiv + 1));
    let mut normals = Vec::with_capacity((subdiv + 1) * (subdiv + 1));
    let mut uvs = Vec::with_capacity((subdiv + 1) * (subdiv + 1));
    let mut indices = Vec::with_capacity(subdiv * subdiv * 6);
    for iy in 0..=subdiv {
        let v = iy as f32 / subdiv as f32;
        for ix in 0..=subdiv {
            let u = ix as f32 / subdiv as f32;
            positions.push([(u - 0.5) * 2.0, (0.5 - v) * 2.0, 0.0]);
            normals.push([0.0, 0.0, 1.0]);
            uvs.push([u, v]);
        }
    }
    let stride = (subdiv + 1) as u32;
    for iy in 0..subdiv as u32 {
        for ix in 0..subdiv as u32 {
            let a = iy * stride + ix;
            let b = a + 1;
            let c = (iy + 1) * stride + ix + 1;
            let d = (iy + 1) * stride + ix;
            indices.extend_from_slice(&[a, d, c, a, c, b]);
        }
    }
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_indices(Indices::U32(indices));
    mesh
}

/// Single-draw batched mesh containing `MAX_POM_DECALS` quads tagged with `uv_b.x = slot_idx`.
fn build_pom_decal_batch_mesh(slot_count: usize) -> Mesh {
    let mut positions = Vec::with_capacity(slot_count * 4);
    let mut normals = Vec::with_capacity(slot_count * 4);
    let mut uvs = Vec::with_capacity(slot_count * 4);
    let mut uvs_b = Vec::with_capacity(slot_count * 4);
    let mut indices = Vec::with_capacity(slot_count * 6);
    for slot in 0..slot_count {
        let base = (slot * 4) as u32;
        let s = slot as f32;
        for &(u, v) in &[(0.0_f32, 0.0_f32), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)] {
            positions.push([u * 2.0 - 1.0, 0.0, v * 2.0 - 1.0]);
            normals.push([0.0, 1.0, 0.0]);
            uvs.push([u, v]);
            uvs_b.push([s, 0.0]);
        }
        indices.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
    }
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_1, uvs_b);
    mesh.insert_indices(Indices::U32(indices));
    mesh
}

// ---------------------------------------------------------------------------
// 5. 11-Prop Pivot+Quat RBD VAT 3.0 Loader + Procedural Fallback
// ---------------------------------------------------------------------------

#[derive(Deserialize, Debug)]
struct BakedRbdVatManifest {
    piece_count: usize,
    frame_count: usize,
    tex_width: usize,
    pivot_min: [f32; 3],
    pivot_max: [f32; 3],
    pos_min: [f32; 3],
    pos_max: [f32; 3],
}

#[derive(Clone)]
struct RbdVatArchetype {
    mesh: Handle<Mesh>,
    pos_tex: Handle<Image>,
    rot_tex: Handle<Image>,
    piece_count: u32,
    frame_count: u32,
    tex_width: u32,
    uses_vertex_color: bool,
    vram_bytes: u64,
    from_disk: bool,
}

fn rbd_vat_weathering_tint(kind: DestructiblePropKind) -> Vec4 {
    // Rich dark Northern Song walnut, aged stoneware, iron-bronze & bluestone (`0.42-0.50x`, zero pastel blocks!)
    match kind {
        DestructiblePropKind::WineJar | DestructiblePropKind::WineVat => {
            Vec4::new(0.22, 0.16, 0.12, 0.44)
        }
        DestructiblePropKind::TeaTable
        | DestructiblePropKind::BanquetTable
        | DestructiblePropKind::DoorLeaf => Vec4::new(0.19, 0.13, 0.10, 0.56),
        DestructiblePropKind::WoodBench | DestructiblePropKind::InkScreen => {
            Vec4::new(0.17, 0.13, 0.10, 0.72)
        }
        DestructiblePropKind::BambooClump => Vec4::new(0.16, 0.20, 0.12, 0.66),
        DestructiblePropKind::BronzeBrazier | DestructiblePropKind::BronzeBellStand => {
            Vec4::new(0.24, 0.19, 0.12, 0.48)
        }
        DestructiblePropKind::StoneGuardianLion => Vec4::new(0.025, 0.028, 0.034, 0.90),
    }
}

fn build_procedural_debris_grain() -> Image {
    let size = 128u32;
    let mut data = vec![0u8; (size * size * 4) as usize];
    for y in 0..size {
        let v = (y as f32 + 0.5) / size as f32;
        for x in 0..size {
            let u = (x as f32 + 0.5) / size as f32;
            let fiber = tile_fbm(u, (v * 3.0).rem_euclid(1.0), 8, 5107);
            let ring = (v * 14.0 * TAU + fiber * 3.2).sin() * 0.5 + 0.5;
            let grit = tile_noise(u, v, 32, 6211);
            let tone =
                (0.58 + 0.28 * fiber + 0.14 * ring * 0.7 + (grit - 0.5) * 0.18).clamp(0.25, 1.0);
            let idx = ((y * size + x) * 4) as usize;
            data[idx] = (tone * 242.0) as u8;
            data[idx + 1] = (tone * 232.0) as u8;
            data[idx + 2] = (tone * 218.0) as u8;
            data[idx + 3] = 255;
        }
    }
    make_rgba8_image(size, size, data, true, ImageAddressMode::Repeat)
}

fn build_procedural_rbd_vat_archetype(
    kind: DestructiblePropKind,
    meshes: &mut Assets<Mesh>,
    images: &mut Assets<Image>,
) -> RbdVatArchetype {
    let pieces = PROCEDURAL_VAT_PIECES;
    let frames = PROCEDURAL_VAT_FRAMES;
    let mut positions = Vec::with_capacity(pieces * 8);
    let mut normals = Vec::with_capacity(pieces * 8);
    let mut uvs = Vec::with_capacity(pieces * 8);
    let mut uvs_b = Vec::with_capacity(pieces * 8);
    let mut indices = Vec::with_capacity(pieces * 36);
    let mut pos_pixels = vec![[0.0_f32; 4]; pieces * (frames + 1)];
    let mut rot_pixels = vec![[0.0_f32, 0.0, 0.0, 1.0]; pieces * frames];

    let half_ext = match kind {
        DestructiblePropKind::TeaTable | DestructiblePropKind::BanquetTable => {
            Vec3::new(0.55, 0.36, 0.36)
        }
        DestructiblePropKind::StoneGuardianLion => Vec3::new(0.28, 0.52, 0.32),
        _ => Vec3::new(0.26, 0.34, 0.26),
    };

    for p in 0..pieces {
        let ang = (p as f32 / pieces as f32) * TAU;
        let ring_y = ((p % 4) as f32 + 0.5) / 4.0 * (half_ext.y * 2.0);
        let pivot = Vec3::new(
            ang.cos() * half_ext.x * 0.65,
            ring_y,
            ang.sin() * half_ext.z * 0.65,
        );
        pos_pixels[p] = [pivot.x, pivot.y, pivot.z, 1.0];

        let base_v = (p * 8) as u32;
        let s = 0.085_f32;
        let offsets = [
            Vec3::new(-s, -s * 0.5, -s),
            Vec3::new(s, -s * 0.5, -s),
            Vec3::new(s, -s * 0.5, s),
            Vec3::new(-s, -s * 0.5, s),
            Vec3::new(-s * 0.9, s * 0.5, -s * 0.9),
            Vec3::new(s * 0.9, s * 0.5, -s * 0.9),
            Vec3::new(s * 0.9, s * 0.5, s * 0.9),
            Vec3::new(-s * 0.9, s * 0.5, s * 0.9),
        ];
        let piece_u = (p as f32 + 0.5) / pieces as f32;
        for (vi, off) in offsets.iter().enumerate() {
            let vpos = pivot + *off;
            positions.push(vpos.to_array());
            normals.push(off.normalize_or(Vec3::Y).to_array());
            uvs.push([((vi & 1) as f32), (vi as f32 / 7.0)]);
            uvs_b.push([piece_u, if vi < 4 { 1.0 } else { 0.0 }]);
        }
        for &idx in &PROCEDURAL_SHARD_INDICES {
            indices.push(base_v + idx);
        }

        let dir = Vec3::new(
            ang.cos(),
            0.55 + hash_f01(p as u32 * 97 + 3) * 0.65,
            ang.sin(),
        )
        .normalize();
        let speed = 1.45 + hash_f01(p as u32 * 211 + 7) * 1.4;
        let axis = Vec3::new(
            hash_f01(p as u32 * 53 + 11) - 0.5,
            hash_f01(p as u32 * 89 + 19) - 0.5,
            hash_f01(p as u32 * 127 + 29) - 0.5,
        )
        .normalize_or(Vec3::X);
        let spin = 5.5 + hash_f01(p as u32 * 173 + 31) * 6.5;

        for f in 0..frames {
            let t = f as f32 / 60.0;
            let mut dp = dir * speed * t + Vec3::new(0.0, -4.9 * t * t, 0.0);
            if pivot.y + dp.y < 0.04 {
                dp.y = 0.04 - pivot.y;
                dp.x *= 0.84;
                dp.z *= 0.84;
            }
            pos_pixels[(f + 1) * pieces + p] = [dp.x, dp.y, dp.z, 1.0];
            let q = Quat::from_axis_angle(axis, spin * t * (1.0 - t * 0.35).max(0.2));
            rot_pixels[f * pieces + p] = [q.x, q.y, q.z, q.w];
        }
    }

    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_1, uvs_b);
    mesh.insert_indices(Indices::U32(indices));

    let pos_tex = images.add(make_rgba32f_vat_image(
        pieces as u32,
        (frames + 1) as u32,
        &pos_pixels,
    ));
    let rot_tex = images.add(make_rgba32f_vat_image(
        pieces as u32,
        frames as u32,
        &rot_pixels,
    ));
    let vram_bytes = (pieces * (2 * frames + 1) * 16) as u64;
    RbdVatArchetype {
        mesh: meshes.add(mesh),
        pos_tex,
        rot_tex,
        piece_count: pieces as u32,
        frame_count: frames as u32,
        tex_width: pieces as u32,
        uses_vertex_color: false,
        vram_bytes,
        from_disk: false,
    }
}

fn try_load_baked_rbd_vat_archetype(
    assets_root: &Path,
    stem: &str,
    asset_server: &AssetServer,
    images: &mut Assets<Image>,
) -> Option<RbdVatArchetype> {
    let manifest_path = assets_root.join(format!("models/rbd_vat/{stem}_rbd_manifest.json"));
    let pos_path = assets_root.join(format!("models/rbd_vat/{stem}_rbd_pos.png"));
    let rot_path = assets_root.join(format!("models/rbd_vat/{stem}_rbd_rot.png"));
    let glb_path = assets_root.join(format!("models/rbd_vat/{stem}_rbd_base.glb"));
    if !manifest_path.is_file() || !pos_path.is_file() || !rot_path.is_file() || !glb_path.is_file()
    {
        return None;
    }

    let raw = fs::read_to_string(&manifest_path).ok()?;
    let manifest: BakedRbdVatManifest = serde_json::from_str(&raw).ok()?;
    let pieces = manifest.piece_count;
    let frames = manifest.frame_count;
    if pieces == 0 || frames == 0 {
        return None;
    }

    let pos_rgba = image::open(&pos_path).ok()?.to_rgba8();
    let rot_rgba = image::open(&rot_path).ok()?.to_rgba8();
    let (pw, ph) = pos_rgba.dimensions();
    let (rw, rh) = rot_rgba.dimensions();
    if (pw as usize) < pieces
        || (ph as usize) < frames + 1
        || (rw as usize) < pieces
        || (rh as usize) < frames
    {
        return None;
    }

    let mut pos_pixels = vec![[0.0_f32; 4]; pieces * (frames + 1)];
    for p in 0..pieces {
        let px = pos_rgba.get_pixel(p as u32, 0).0;
        let piv = [
            manifest.pivot_min[0]
                + (px[0] as f32 / 255.0) * (manifest.pivot_max[0] - manifest.pivot_min[0]),
            manifest.pivot_min[1]
                + (px[1] as f32 / 255.0) * (manifest.pivot_max[1] - manifest.pivot_min[1]),
            manifest.pivot_min[2]
                + (px[2] as f32 / 255.0) * (manifest.pivot_max[2] - manifest.pivot_min[2]),
            1.0,
        ];
        pos_pixels[p] = piv;
        for f in 0..frames {
            let dp = pos_rgba.get_pixel(p as u32, (f + 1) as u32).0;
            pos_pixels[(f + 1) * pieces + p] = [
                manifest.pos_min[0]
                    + (dp[0] as f32 / 255.0) * (manifest.pos_max[0] - manifest.pos_min[0]),
                manifest.pos_min[1]
                    + (dp[1] as f32 / 255.0) * (manifest.pos_max[1] - manifest.pos_min[1]),
                manifest.pos_min[2]
                    + (dp[2] as f32 / 255.0) * (manifest.pos_max[2] - manifest.pos_min[2]),
                1.0,
            ];
        }
    }

    let mut rot_pixels = vec![[0.0_f32, 0.0, 0.0, 1.0]; pieces * frames];
    for f in 0..frames {
        for p in 0..pieces {
            let rq = rot_rgba.get_pixel(p as u32, f as u32).0;
            let qx = (rq[0] as f32 / 255.0) * 2.0 - 1.0;
            let qy = (rq[1] as f32 / 255.0) * 2.0 - 1.0;
            let qz = (rq[2] as f32 / 255.0) * 2.0 - 1.0;
            let qw = (rq[3] as f32 / 255.0) * 2.0 - 1.0;
            let q = Quat::from_xyzw(qx, qy, qz, qw).normalize();
            rot_pixels[f * pieces + p] = [q.x, q.y, q.z, q.w];
        }
    }

    let mesh_handle: Handle<Mesh> = asset_server.load(
        GltfAssetLabel::Primitive {
            mesh: 0,
            primitive: 0,
        }
        .from_asset(format!("models/rbd_vat/{stem}_rbd_base.glb")),
    );
    let pos_tex = images.add(make_rgba32f_vat_image(
        pieces as u32,
        (frames + 1) as u32,
        &pos_pixels,
    ));
    let rot_tex = images.add(make_rgba32f_vat_image(
        pieces as u32,
        frames as u32,
        &rot_pixels,
    ));
    let vram_bytes = (pieces * (2 * frames + 1) * 16) as u64;

    Some(RbdVatArchetype {
        mesh: mesh_handle,
        pos_tex,
        rot_tex,
        piece_count: pieces as u32,
        frame_count: frames as u32,
        tex_width: manifest.tex_width.max(pieces) as u32,
        uses_vertex_color: true,
        vram_bytes,
        from_disk: true,
    })
}

// ---------------------------------------------------------------------------
// 6. AVX2 8-Wide SoA 3D Spatial-Hash XPBD Sculpted Debris Solver
// ---------------------------------------------------------------------------

#[derive(Clone, Debug)]
struct ShardTemplate {
    verts: Vec<Vec3>,
    normals: Vec<Vec3>,
    colors: Vec<[f32; 4]>,
    indices: Vec<u32>,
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

const PROCEDURAL_SHARD_INDICES: [u32; 36] = [
    0, 2, 1, 0, 3, 2, 4, 5, 6, 4, 6, 7, 0, 1, 5, 0, 5, 4, 1, 2, 6, 1, 6, 5, 2, 3, 7, 2, 7, 6, 3, 0,
    4, 3, 4, 7,
];

fn make_procedural_shard_template(verts: [Vec3; 8], albedo: [f32; 4]) -> ShardTemplate {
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

fn build_procedural_shard_templates() -> [ShardTemplate; DEBRIS_ARCHETYPE_COUNT] {
    let mk = |sx: f32, sy: f32, sz: f32, arch: DebrisShardArchetype| {
        make_procedural_shard_template(
            [
                Vec3::new(-sx, -sy, -sz),
                Vec3::new(sx, -sy * 0.9, -sz * 0.8),
                Vec3::new(sx * 0.85, -sy, sz),
                Vec3::new(-sx * 0.9, -sy * 1.1, sz * 0.85),
                Vec3::new(-sx * 0.88, sy, -sz * 0.82),
                Vec3::new(sx * 0.92, sy * 1.1, -sz * 0.72),
                Vec3::new(sx * 0.78, sy * 0.9, sz * 0.88),
                Vec3::new(-sx * 0.82, sy * 0.85, sz * 0.75),
            ],
            arch.linear_albedo(),
        )
    };
    [
        mk(0.050, 0.010, 0.032, DebrisShardArchetype::Ceramic),
        mk(0.110, 0.012, 0.026, DebrisShardArchetype::LacquerPlank),
        mk(0.088, 0.022, 0.022, DebrisShardArchetype::WoodDowel),
        mk(0.058, 0.042, 0.046, DebrisShardArchetype::Limestone),
        mk(0.046, 0.008, 0.022, DebrisShardArchetype::Bronze),
        mk(0.095, 0.012, 0.018, DebrisShardArchetype::Bamboo),
    ]
}

fn load_shard_templates(assets_root: &Path) -> [ShardTemplate; DEBRIS_ARCHETYPE_COUNT] {
    let mut out = build_procedural_shard_templates();
    let path = assets_root.join("models/rbd_vat/debris_shards.json");
    let Ok(raw) = fs::read_to_string(&path) else {
        return out;
    };
    let Ok(parsed) = serde_json::from_str::<BakedDebrisShardsFile>(&raw) else {
        return out;
    };
    for entry in parsed.shards {
        if entry.id < DEBRIS_ARCHETYPE_COUNT
            && !entry.positions.is_empty()
            && entry.positions.len() == entry.normals.len()
            && entry.positions.len() == entry.colors.len()
            && !entry.indices.is_empty()
        {
            let arch = DebrisShardArchetype::from_u8(entry.id as u8);
            let sc = arch.baked_visual_scale();
            let tint = arch.baked_albedo_tint();
            out[entry.id] = ShardTemplate {
                verts: entry
                    .positions
                    .iter()
                    .map(|p| Vec3::new(p[0] * sc, p[1] * sc, p[2] * sc))
                    .collect(),
                normals: entry
                    .normals
                    .iter()
                    .map(|n| Vec3::from_array(*n).normalize_or(Vec3::Y))
                    .collect(),
                colors: entry
                    .colors
                    .iter()
                    .map(|c| [c[0] * tint[0], c[1] * tint[1], c[2] * tint[2], c[3]])
                    .collect(),
                indices: entry.indices,
            };
        }
    }
    out
}

struct ClientXpbdDebrisSolver {
    count: usize,
    px: Vec<f32>,
    py: Vec<f32>,
    pz: Vec<f32>,
    vx: Vec<f32>,
    vy: Vec<f32>,
    vz: Vec<f32>,
    floor_y: Vec<f32>,
    radius: Vec<f32>,
    scale: Vec<f32>,
    rot: Vec<Quat>,
    omega: Vec<Vec3>,
    archetype: Vec<u8>,
    visible: Vec<u8>,
    awake: Vec<u8>,
    awake_ticks: Vec<u16>,
    age_ticks: Vec<u16>,
    max_age_ticks: Vec<u16>,
    hash_gen: Vec<u32>,
    hash_len: Vec<u8>,
    hash_entries: Vec<u16>,
    cur_gen: u32,
    cursor: usize,
    floor_tunnels: u32,
}

impl ClientXpbdDebrisSolver {
    fn new(count: usize) -> Self {
        let mut archetype = Vec::with_capacity(count);
        let mut radius = Vec::with_capacity(count);
        for i in 0..count {
            let a = DebrisShardArchetype::from_u8((i % DEBRIS_ARCHETYPE_COUNT) as u8);
            archetype.push(a as u8);
            radius.push(a.radius_m());
        }
        Self {
            count,
            px: vec![0.0; count],
            py: vec![-200.0; count],
            pz: vec![0.0; count],
            vx: vec![0.0; count],
            vy: vec![0.0; count],
            vz: vec![0.0; count],
            floor_y: vec![0.0; count],
            radius,
            scale: vec![1.0; count],
            rot: vec![Quat::IDENTITY; count],
            omega: vec![Vec3::ZERO; count],
            archetype,
            visible: vec![0; count],
            awake: vec![0; count],
            awake_ticks: vec![0; count],
            age_ticks: vec![0; count],
            max_age_ticks: vec![360; count],
            hash_gen: vec![0; HASH_TABLE_SIZE],
            hash_len: vec![0; HASH_TABLE_SIZE],
            hash_entries: vec![0; HASH_TABLE_SIZE * HASH_BUCKET_CAP],
            cur_gen: 1,
            cursor: 0,
            floor_tunnels: 0,
        }
    }

    #[cfg(test)]
    fn emit_burst(
        &mut self,
        origin: Vec3,
        dir: Vec3,
        ground_y: f32,
        arch: DebrisShardArchetype,
        shard_count: usize,
        seed_base: u32,
    ) {
        self.emit_burst_scaled(
            origin,
            dir,
            ground_y,
            arch,
            shard_count,
            seed_base,
            1.0,
            360,
        );
    }

    #[allow(clippy::too_many_arguments)]
    fn emit_burst_scaled(
        &mut self,
        origin: Vec3,
        dir: Vec3,
        ground_y: f32,
        arch: DebrisShardArchetype,
        shard_count: usize,
        seed_base: u32,
        shard_scale: f32,
        max_age_ticks: u16,
    ) {
        let fwd = dir.normalize_or(Vec3::X);
        let mut spawned = 0usize;
        let arch_u8 = arch as u8;
        let n = self.count;
        let clamped_scale = shard_scale.clamp(0.32, 1.0);
        for step in 0..n {
            if spawned >= shard_count {
                break;
            }
            let idx = (self.cursor + step) % n;
            if self.archetype[idx] != arch_u8 {
                continue;
            }
            let s = seed_base.wrapping_add(spawned as u32 * 389 + idx as u32 * 17);
            let ang = hash_f01(s) * TAU;
            let rad_off = 0.06 + hash_f01(s ^ 0x55AA) * 0.28;
            let spd = (1.1 + hash_f01(s ^ 0x9931) * 2.1) * (0.65 + 0.35 * clamped_scale);
            let r = self.radius[idx] * clamped_scale;
            self.px[idx] = origin.x + ang.cos() * rad_off;
            self.py[idx] = (origin.y + 0.14 + hash_f01(s ^ 0x1122) * 0.36).max(ground_y + r);
            self.pz[idx] = origin.z + ang.sin() * rad_off;
            self.vx[idx] = fwd.x * (spd * 0.65) + ang.cos() * (spd * 0.72);
            self.vy[idx] = 0.75 + hash_f01(s ^ 0x4488) * 1.25;
            self.vz[idx] = fwd.z * (spd * 0.65) + ang.sin() * (spd * 0.72);
            self.floor_y[idx] = ground_y;
            self.scale[idx] = clamped_scale;
            self.rot[idx] = Quat::from_euler(
                EulerRot::YXZ,
                hash_f01(s ^ 0x7711) * TAU,
                hash_f01(s ^ 0x2244) * PI,
                0.0,
            );
            self.omega[idx] = Vec3::new(
                (hash_f01(s ^ 0x3311) - 0.5) * 12.0,
                (hash_f01(s ^ 0x6622) - 0.5) * 12.0,
                (hash_f01(s ^ 0x8844) - 0.5) * 12.0,
            );
            self.visible[idx] = 1;
            self.awake[idx] = 1;
            self.awake_ticks[idx] = 0;
            self.age_ticks[idx] = 0;
            self.max_age_ticks[idx] = max_age_ticks.max(60);
            spawned += 1;
            self.cursor = (idx + 1) % n;
        }
    }

    fn tick_settled_expiration(&mut self) -> bool {
        let mut any_expired = false;
        for i in 0..self.count {
            if self.visible[i] == 0 || self.awake[i] != 0 {
                continue;
            }
            self.age_ticks[i] = self.age_ticks[i].saturating_add(1);
            if self.age_ticks[i] > self.max_age_ticks[i] {
                self.visible[i] = 0;
                self.py[i] = -200.0;
                any_expired = true;
            }
        }
        any_expired
    }

    fn has_awake(&self) -> bool {
        self.awake.iter().any(|&a| a != 0)
    }

    fn active_visible_count(&self) -> u32 {
        self.visible.iter().map(|&v| u32::from(v != 0)).sum()
    }

    #[inline]
    fn hash_cell(cx: i32, cy: i32, cz: i32) -> usize {
        let h = (cx as u32)
            .wrapping_mul(73_856_093)
            .bitxor((cy as u32).wrapping_mul(19_349_663))
            .bitxor((cz as u32).wrapping_mul(83_492_791));
        (h as usize) & HASH_TABLE_MASK
    }

    fn step(&mut self, dt: f32) {
        if dt <= 0.0 || !self.has_awake() {
            return;
        }
        let n = self.count;
        let damp = (-0.55 * dt).exp();

        // 1. AVX2 8-wide SoA integration (bit-exact portable scalar fallback on non-AVX2 CPUs)
        #[cfg(target_arch = "x86_64")]
        if std::is_x86_feature_detected!("avx2") {
            // SAFETY: CPU feature verified via `is_x86_feature_detected!("avx2")`; arrays all have len `n`.
            unsafe {
                integrate_soa_avx2(
                    &mut self.px,
                    &mut self.py,
                    &mut self.pz,
                    &mut self.vx,
                    &mut self.vy,
                    &mut self.vz,
                    &self.awake,
                    dt,
                    damp,
                );
            }
        } else {
            integrate_soa_scalar(
                &mut self.px,
                &mut self.py,
                &mut self.pz,
                &mut self.vx,
                &mut self.vy,
                &mut self.vz,
                &self.awake,
                dt,
                damp,
            );
        }
        #[cfg(not(target_arch = "x86_64"))]
        integrate_soa_scalar(
            &mut self.px,
            &mut self.py,
            &mut self.pz,
            &mut self.vx,
            &mut self.vy,
            &mut self.vz,
            &self.awake,
            dt,
            damp,
        );

        // 2. Generation-stamped 3D spatial hash insert (visible shards only -> zero idle waste)
        self.cur_gen = self.cur_gen.wrapping_add(1).max(1);
        let stamp = self.cur_gen;
        for i in 0..n {
            if self.visible[i] == 0 {
                continue;
            }
            let cx = (self.px[i] * INV_HASH_CELL_SIZE).floor() as i32;
            let cy = (self.py[i] * INV_HASH_CELL_SIZE).floor() as i32;
            let cz = (self.pz[i] * INV_HASH_CELL_SIZE).floor() as i32;
            let bucket = Self::hash_cell(cx, cy, cz);
            if self.hash_gen[bucket] != stamp {
                self.hash_gen[bucket] = stamp;
                self.hash_len[bucket] = 0;
            }
            let len = self.hash_len[bucket] as usize;
            if len < HASH_BUCKET_CAP {
                self.hash_entries[bucket * HASH_BUCKET_CAP + len] = i as u16;
                self.hash_len[bucket] = (len + 1) as u8;
            }
        }

        // 3. 2x2x2 octant XPBD shard-shard projection + exact ground floor bounce + sleep-on-settle
        for i in 0..n {
            if self.visible[i] == 0 {
                continue;
            }
            self.age_ticks[i] = self.age_ticks[i].saturating_add(1);
            if self.age_ticks[i] > self.max_age_ticks[i] {
                self.visible[i] = 0;
                self.awake[i] = 0;
                self.py[i] = -200.0;
                continue;
            }
            if self.awake[i] == 0 {
                continue;
            }
            let r_i = self.radius[i];
            let gx = self.px[i] * INV_HASH_CELL_SIZE;
            let gy = self.py[i] * INV_HASH_CELL_SIZE;
            let gz = self.pz[i] * INV_HASH_CELL_SIZE;
            let cx0 = gx.floor() as i32;
            let cy0 = gy.floor() as i32;
            let cz0 = gz.floor() as i32;
            let dx_o = if gx - cx0 as f32 >= 0.5 { 1 } else { -1 };
            let dy_o = if gy - cy0 as f32 >= 0.5 { 1 } else { -1 };
            let dz_o = if gz - cz0 as f32 >= 0.5 { 1 } else { -1 };

            for oz in [0, dz_o] {
                for oy in [0, dy_o] {
                    for ox in [0, dx_o] {
                        let bucket = Self::hash_cell(cx0 + ox, cy0 + oy, cz0 + oz);
                        if self.hash_gen[bucket] != stamp {
                            continue;
                        }
                        let len = self.hash_len[bucket] as usize;
                        let base = bucket * HASH_BUCKET_CAP;
                        for s in 0..len {
                            let j = self.hash_entries[base + s] as usize;
                            if j <= i || self.visible[j] == 0 {
                                continue;
                            }
                            let dx = self.px[i] - self.px[j];
                            let dy = self.py[i] - self.py[j];
                            let dz = self.pz[i] - self.pz[j];
                            let min_d = r_i + self.radius[j];
                            let d2 = dx * dx + dy * dy + dz * dz;
                            if d2 < min_d * min_d && d2 > 1e-8 {
                                let d = d2.sqrt();
                                let corr = (min_d - d) * 0.45 / d;
                                self.px[i] += dx * corr;
                                self.py[i] += dy * corr;
                                self.pz[i] += dz * corr;
                                self.px[j] -= dx * corr;
                                self.py[j] -= dy * corr;
                                self.pz[j] -= dz * corr;
                            }
                        }
                    }
                }
            }

            let min_y = self.floor_y[i] + r_i;
            if self.py[i] < min_y {
                self.py[i] = min_y;
                if self.vy[i] < -0.55 {
                    self.vy[i] = -self.vy[i] * 0.34;
                } else {
                    self.vy[i] = 0.0;
                }
                self.vx[i] *= 0.72;
                self.vz[i] *= 0.72;
                self.omega[i] *= 0.68;
            }
            if self.py[i] < min_y - 0.01 {
                self.floor_tunnels += 1;
            }

            let w = self.omega[i];
            let w_len = w.length();
            if w_len > 1e-3 {
                self.rot[i] =
                    (Quat::from_axis_angle(w / w_len, w_len * dt) * self.rot[i]).normalize();
            }

            self.awake_ticks[i] = self.awake_ticks[i].saturating_add(1);
            let spd_sq =
                self.vx[i] * self.vx[i] + self.vy[i] * self.vy[i] + self.vz[i] * self.vz[i];
            if (self.py[i] <= min_y + 0.008 && spd_sq < 0.015) || self.awake_ticks[i] >= 90 {
                self.vx[i] = 0.0;
                self.vy[i] = 0.0;
                self.vz[i] = 0.0;
                self.omega[i] = Vec3::ZERO;
                self.awake[i] = 0;
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn integrate_soa_scalar(
    px: &mut [f32],
    py: &mut [f32],
    pz: &mut [f32],
    vx: &mut [f32],
    vy: &mut [f32],
    vz: &mut [f32],
    awake: &[u8],
    dt: f32,
    damp: f32,
) {
    let g_dt = -9.81 * dt;
    for i in 0..px.len() {
        if awake[i] == 0 {
            continue;
        }
        vx[i] *= damp;
        vy[i] = (vy[i] + g_dt) * damp;
        vz[i] *= damp;
        px[i] += vx[i] * dt;
        py[i] += vy[i] * dt;
        pz[i] += vz[i] * dt;
    }
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
#[allow(clippy::too_many_arguments)]
unsafe fn integrate_soa_avx2(
    px: &mut [f32],
    py: &mut [f32],
    pz: &mut [f32],
    vx: &mut [f32],
    vy: &mut [f32],
    vz: &mut [f32],
    awake: &[u8],
    dt: f32,
    damp: f32,
) {
    use std::arch::x86_64::{
        _mm256_add_ps, _mm256_loadu_ps, _mm256_mul_ps, _mm256_set1_ps, _mm256_storeu_ps,
    };
    let n = px.len();
    let v_dt = _mm256_set1_ps(dt);
    let v_damp = _mm256_set1_ps(damp);
    let v_gdt = _mm256_set1_ps(-9.81 * dt);
    let mut i = 0usize;
    while i + 8 <= n {
        let mut any_awake = false;
        let mut all_awake = true;
        for &a in &awake[i..i + 8] {
            if a != 0 {
                any_awake = true;
            } else {
                all_awake = false;
            }
        }
        if !any_awake {
            i += 8;
            continue;
        }
        if all_awake {
            unsafe {
                let nvx = _mm256_mul_ps(_mm256_loadu_ps(vx.as_ptr().add(i)), v_damp);
                let nvy = _mm256_mul_ps(
                    _mm256_add_ps(_mm256_loadu_ps(vy.as_ptr().add(i)), v_gdt),
                    v_damp,
                );
                let nvz = _mm256_mul_ps(_mm256_loadu_ps(vz.as_ptr().add(i)), v_damp);
                _mm256_storeu_ps(vx.as_mut_ptr().add(i), nvx);
                _mm256_storeu_ps(vy.as_mut_ptr().add(i), nvy);
                _mm256_storeu_ps(vz.as_mut_ptr().add(i), nvz);
                _mm256_storeu_ps(
                    px.as_mut_ptr().add(i),
                    _mm256_add_ps(
                        _mm256_loadu_ps(px.as_ptr().add(i)),
                        _mm256_mul_ps(nvx, v_dt),
                    ),
                );
                _mm256_storeu_ps(
                    py.as_mut_ptr().add(i),
                    _mm256_add_ps(
                        _mm256_loadu_ps(py.as_ptr().add(i)),
                        _mm256_mul_ps(nvy, v_dt),
                    ),
                );
                _mm256_storeu_ps(
                    pz.as_mut_ptr().add(i),
                    _mm256_add_ps(
                        _mm256_loadu_ps(pz.as_ptr().add(i)),
                        _mm256_mul_ps(nvz, v_dt),
                    ),
                );
            }
        } else {
            integrate_soa_scalar(
                &mut px[i..i + 8],
                &mut py[i..i + 8],
                &mut pz[i..i + 8],
                &mut vx[i..i + 8],
                &mut vy[i..i + 8],
                &mut vz[i..i + 8],
                &awake[i..i + 8],
                dt,
                damp,
            );
        }
        i += 8;
    }
    if i < n {
        integrate_soa_scalar(
            &mut px[i..],
            &mut py[i..],
            &mut pz[i..],
            &mut vx[i..],
            &mut vy[i..],
            &mut vz[i..],
            &awake[i..],
            dt,
            damp,
        );
    }
}

fn build_batched_debris_mesh(
    solver: &ClientXpbdDebrisSolver,
    templates: &[ShardTemplate; DEBRIS_ARCHETYPE_COUNT],
) -> Mesh {
    let mut total_verts = 0usize;
    let mut total_indices = 0usize;
    for &arch in &solver.archetype {
        let tpl = &templates[arch as usize];
        total_verts += tpl.verts.len();
        total_indices += tpl.indices.len();
    }
    let positions = vec![[0.0_f32, -200.0, 0.0]; total_verts];
    let normals = vec![[0.0_f32, 1.0, 0.0]; total_verts];
    let mut uvs = Vec::with_capacity(total_verts);
    let mut colors = Vec::with_capacity(total_verts);
    let mut indices = Vec::with_capacity(total_indices);
    let mut v_off = 0u32;
    for &arch in &solver.archetype {
        let tpl = &templates[arch as usize];
        for v in &tpl.verts {
            uvs.push([v.x * 5.0 + 0.5, v.z * 5.0 + v.y * 3.0 + 0.5]);
        }
        colors.extend_from_slice(&tpl.colors);
        for &idx in &tpl.indices {
            indices.push(v_off + idx);
        }
        v_off += tpl.verts.len() as u32;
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

fn update_batched_debris_mesh(
    mesh: &mut Mesh,
    solver: &ClientXpbdDebrisSolver,
    templates: &[ShardTemplate; DEBRIS_ARCHETYPE_COUNT],
    cam_pos: Vec3,
    min_cam_dist_m: f32,
) {
    let total_verts: usize = solver
        .archetype
        .iter()
        .map(|&a| templates[a as usize].verts.len())
        .sum();
    let mut pos_buf = Vec::with_capacity(total_verts);
    let mut nrm_buf = Vec::with_capacity(total_verts);
    let min_cam_sq = min_cam_dist_m * min_cam_dist_m;
    for i in 0..solver.count {
        let tpl = &templates[solver.archetype[i] as usize];
        let p = Vec3::new(solver.px[i], solver.py[i], solver.pz[i]);
        let too_close = min_cam_sq > 0.0 && p.distance_squared(cam_pos) < min_cam_sq;
        if solver.visible[i] == 0 || too_close {
            for _ in 0..tpl.verts.len() {
                pos_buf.push([0.0_f32, -200.0, 0.0]);
                nrm_buf.push([0.0_f32, 1.0, 0.0]);
            }
        } else {
            let q = solver.rot[i];
            let sc = solver.scale[i];
            for (&v, &n) in tpl.verts.iter().zip(tpl.normals.iter()) {
                pos_buf.push((p + q * (v * sc)).to_array());
                nrm_buf.push((q * n).to_array());
            }
        }
    }
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, pos_buf);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, nrm_buf);
}

// ---------------------------------------------------------------------------
// 7. Vector-Heat Crease-Smoothed Surface-Traversal Elemental Arcs
// ---------------------------------------------------------------------------

#[derive(Deserialize, Debug)]
struct BakedSurfaceFlowFile {
    vertex_count: usize,
    rest_pos_mm: Vec<[i32; 3]>,
    smooth_nrm_q1000: Vec<[i32; 3]>,
    flow_tan_q1000: Vec<[i32; 3]>,
    neighbors: Vec<[u16; 6]>,
    edge_mm: Vec<[u16; 6]>,
    transport_mrad: Vec<[i16; 6]>,
}

#[derive(Clone, Copy, Debug)]
struct SurfaceFlowNode {
    rest_pos: Vec3,
    smooth_nrm: Vec3,
    neighbors: [u16; 6],
    inv_edge_len: [f32; 6],
    edge_dir_2d: [[f32; 2]; 6],
    transport_cs: [[f32; 2]; 6],
}

#[derive(Clone, Debug)]
struct SurfaceFlowGraph {
    nodes: Vec<SurfaceFlowNode>,
}

#[derive(Clone, Copy, Debug)]
struct SurfaceArcWalker {
    actor_slot: u8,
    node_idx: u16,
    edge_slot: u8,
    edge_t: f32,
    dir_2d: [f32; 2],
    speed_m_s: f32,
    seed: u32,
    world_pos: Vec3,
    frames_since_hop: u32,
    stalled: bool,
}

fn build_procedural_surface_flow_graph() -> SurfaceFlowGraph {
    let rings = 12usize;
    let segs = 12usize;
    let n = rings * segs;
    let mut rest_pos = Vec::with_capacity(n);
    let mut smooth_nrm = Vec::with_capacity(n);
    for r in 0..rings {
        let y = 0.22 + (r as f32 / (rings - 1) as f32) * 1.48;
        let rad = 0.24 - 0.06 * ((r as f32 / rings as f32 - 0.5).abs());
        for s in 0..segs {
            let a = (s as f32 / segs as f32) * TAU;
            rest_pos.push(Vec3::new(a.cos() * rad, y, a.sin() * rad));
            smooth_nrm.push(Vec3::new(a.cos(), 0.08, a.sin()).normalize());
        }
    }
    let mut nodes = Vec::with_capacity(n);
    for r in 0..rings {
        for s in 0..segs {
            let i = r * segs + s;
            let r_up = (r + 1).min(rings - 1);
            let r_dn = r.saturating_sub(1);
            let s_l = (s + segs - 1) % segs;
            let s_r = (s + 1) % segs;
            let raw_nb = [
                r_up * segs + s,
                r_up * segs + s_r,
                r * segs + s_r,
                r_dn * segs + s,
                r_dn * segs + s_l,
                r * segs + s_l,
            ];
            let mut neighbors = [0u16; 6];
            let mut inv_edge_len = [6.0_f32; 6];
            let mut edge_dir_2d = [[1.0_f32, 0.0]; 6];
            for k in 0..6 {
                let nb = if raw_nb[k] == i {
                    (i + k + 1) % n
                } else {
                    raw_nb[k]
                };
                neighbors[k] = nb as u16;
                let len = (rest_pos[nb] - rest_pos[i]).length().clamp(0.04, 0.45);
                inv_edge_len[k] = 1.0 / len;
                let ang = (k as f32 / 6.0) * TAU;
                edge_dir_2d[k] = [ang.cos(), ang.sin()];
            }
            nodes.push(SurfaceFlowNode {
                rest_pos: rest_pos[i],
                smooth_nrm: smooth_nrm[i],
                neighbors,
                inv_edge_len,
                edge_dir_2d,
                transport_cs: [[1.0, 0.0]; 6],
            });
        }
    }
    SurfaceFlowGraph { nodes }
}

fn load_surface_flow_graph(assets_root: &Path, filename: &str) -> SurfaceFlowGraph {
    let path = assets_root.join("rigs/flow").join(filename);
    let Ok(raw) = fs::read_to_string(&path) else {
        return build_procedural_surface_flow_graph();
    };
    let Ok(file) = serde_json::from_str::<BakedSurfaceFlowFile>(&raw) else {
        return build_procedural_surface_flow_graph();
    };
    let n = file.vertex_count;
    if n < 8
        || file.rest_pos_mm.len() != n
        || file.smooth_nrm_q1000.len() != n
        || file.flow_tan_q1000.len() != n
        || file.neighbors.len() != n
        || file.edge_mm.len() != n
        || file.transport_mrad.len() != n
    {
        return build_procedural_surface_flow_graph();
    }
    let mut rps = Vec::with_capacity(n);
    let mut sns = Vec::with_capacity(n);
    let mut us = Vec::with_capacity(n);
    let mut vs = Vec::with_capacity(n);
    for i in 0..n {
        let rp = Vec3::new(
            file.rest_pos_mm[i][0] as f32 * 0.001,
            file.rest_pos_mm[i][1] as f32 * 0.001,
            file.rest_pos_mm[i][2] as f32 * 0.001,
        );
        let sn = Vec3::new(
            file.smooth_nrm_q1000[i][0] as f32 * 0.001,
            file.smooth_nrm_q1000[i][1] as f32 * 0.001,
            file.smooth_nrm_q1000[i][2] as f32 * 0.001,
        )
        .normalize_or(Vec3::Y);
        let raw_u = Vec3::new(
            file.flow_tan_q1000[i][0] as f32 * 0.001,
            file.flow_tan_q1000[i][1] as f32 * 0.001,
            file.flow_tan_q1000[i][2] as f32 * 0.001,
        );
        let u = (raw_u - sn * raw_u.dot(sn)).normalize_or(if sn.y.abs() < 0.9 {
            sn.cross(Vec3::Y).normalize_or(Vec3::X)
        } else {
            sn.cross(Vec3::X).normalize_or(Vec3::Z)
        });
        let v = sn.cross(u).normalize_or(Vec3::Z);
        rps.push(rp);
        sns.push(sn);
        us.push(u);
        vs.push(v);
    }
    let mut nodes = Vec::with_capacity(n);
    for i in 0..n {
        let mut neighbors = [0u16; 6];
        let mut inv_edge_len = [8.0_f32; 6];
        let mut edge_dir_2d = [[1.0_f32, 0.0]; 6];
        let mut transport_cs = [[1.0_f32, 0.0]; 6];
        for k in 0..6 {
            let mut nb = file.neighbors[i][k] as usize;
            if nb >= n || nb == i {
                nb = (i + k + 1) % n;
            }
            neighbors[k] = nb as u16;
            inv_edge_len[k] = 1.0 / (file.edge_mm[i][k] as f32 * 0.001).clamp(0.015, 0.45);
            let d3 = rps[nb] - rps[i];
            let dx = d3.dot(us[i]);
            let dy = d3.dot(vs[i]);
            let dl = dx.hypot(dy);
            if dl > 1e-5 {
                edge_dir_2d[k] = [dx / dl, dy / dl];
            } else {
                let ang = k as f32 * (TAU / 6.0);
                edge_dir_2d[k] = [ang.cos(), ang.sin()];
            }
            let tr = file.transport_mrad[i][k] as f32 * 0.001;
            transport_cs[k] = [tr.cos(), tr.sin()];
        }
        nodes.push(SurfaceFlowNode {
            rest_pos: rps[i],
            smooth_nrm: sns[i],
            neighbors,
            inv_edge_len,
            edge_dir_2d,
            transport_cs,
        });
    }
    SurfaceFlowGraph { nodes }
}

fn spawn_surface_walkers(hm08_n: usize, c72_n: usize) -> Vec<SurfaceArcWalker> {
    let mut out = Vec::with_capacity(SURFACE_ARC_WALKER_COUNT);
    for i in 0..SURFACE_ARC_WALKER_COUNT {
        let slot = if i < SURFACE_ARC_WALKER_COUNT / 2 {
            0u8
        } else {
            1u8
        };
        let g_len = if slot == 0 { hm08_n } else { c72_n }.max(1);
        let seed = pcg32((i as u32).wrapping_mul(2_654_435_761).wrapping_add(97));
        let node = (seed as usize) % g_len;
        let ang = hash_f01(seed ^ 0xA5A5) * TAU;
        out.push(SurfaceArcWalker {
            actor_slot: slot,
            node_idx: node as u16,
            edge_slot: (seed % 6) as u8,
            edge_t: hash_f01(seed ^ 0x1357),
            dir_2d: [ang.cos(), ang.sin()],
            speed_m_s: 1.55 + hash_f01(seed ^ 0x4242) * 1.45,
            seed,
            world_pos: Vec3::ZERO,
            frames_since_hop: 0,
            stalled: false,
        });
    }
    out
}

fn step_surface_walker(
    w: &mut SurfaceArcWalker,
    graph: &SurfaceFlowGraph,
    actor_pos: Vec3,
    actor_yaw: f32,
    dt: f32,
) {
    let nodes = &graph.nodes;
    let n = nodes.len();
    if n < 2 {
        return;
    }
    let mut cur = (w.node_idx as usize) % n;
    let mut slot = (w.edge_slot as usize) % 6;
    let mut rem_dist = w.speed_m_s * dt;
    let mut hopped = false;

    for _ in 0..4 {
        let node = &nodes[cur];
        let inv_len = node.inv_edge_len[slot];
        let edge_len = 1.0 / inv_len;
        let step_t = rem_dist * inv_len;
        if w.edge_t + step_t < 1.0 {
            w.edge_t += step_t;
            break;
        }
        rem_dist -= (1.0 - w.edge_t) * edge_len;
        w.edge_t = 0.0;
        hopped = true;

        // Levi-Civita parallel transport across the geodesic edge (`0` crease stalling!)
        let [tc, ts] = node.transport_cs[slot];
        let [dx, dy] = w.dir_2d;
        let ndx = dx * tc - dy * ts;
        let ndy = dx * ts + dy * tc;
        // Blend slightly with canonical Vector-Heat tangent `(1, 0)` + micro-jitter
        w.seed = pcg32(w.seed);
        let j = (hash_f01(w.seed) - 0.5) * 0.24;
        let bx = ndx * 0.86 + 0.14 - ndy * j;
        let by = ndy * 0.86 + ndx * j;
        let bl = bx.hypot(by).max(1e-4);
        w.dir_2d = [bx / bl, by / bl];

        let prev = cur;
        cur = (node.neighbors[slot] as usize) % n;
        w.node_idx = cur as u16;

        let next_node = &nodes[cur];
        let mut best_k = 0usize;
        let mut best_score = f32::NEG_INFINITY;
        for k in 0..6 {
            let nb = next_node.neighbors[k] as usize;
            let [ex, ey] = next_node.edge_dir_2d[k];
            let mut score = ex * w.dir_2d[0] + ey * w.dir_2d[1];
            if nb == prev {
                score -= 2.25;
            }
            if score > best_score {
                best_score = score;
                best_k = k;
            }
        }
        slot = best_k;
        w.edge_slot = best_k as u8;
    }

    if hopped {
        w.frames_since_hop = 0;
        w.stalled = false;
    } else {
        w.frames_since_hop = w.frames_since_hop.saturating_add(1);
        if w.frames_since_hop > 45 {
            w.stalled = true;
        }
    }

    let a = &nodes[cur];
    let b = &nodes[(a.neighbors[slot] as usize) % n];
    let local_p = a.rest_pos.lerp(b.rest_pos, w.edge_t);
    let local_n = a
        .smooth_nrm
        .lerp(b.smooth_nrm, w.edge_t)
        .normalize_or(Vec3::Y);
    let rot = Quat::from_rotation_y(actor_yaw);
    w.world_pos = actor_pos + rot * (local_p + local_n * CREASE_SURFACE_OFFSET_M);
}

fn build_arc_ribbon_batch_mesh() -> Mesh {
    let verts_per_trail = TRAIL_KNOTS * 2;
    let total_verts = VISIBLE_ARC_TRAILS * verts_per_trail;
    let total_idx = VISIBLE_ARC_TRAILS * (TRAIL_KNOTS - 1) * 6;
    let mut uvs = Vec::with_capacity(total_verts);
    let mut indices = Vec::with_capacity(total_idx);
    for t in 0..VISIBLE_ARC_TRAILS {
        let base = (t * verts_per_trail) as u32;
        for k in 0..TRAIL_KNOTS {
            let u = k as f32 / (TRAIL_KNOTS - 1) as f32;
            uvs.push([u, 0.0]);
            uvs.push([u, 1.0]);
        }
        for k in 0..(TRAIL_KNOTS - 1) as u32 {
            let a = base + k * 2;
            indices.extend_from_slice(&[a, a + 2, a + 3, a, a + 3, a + 1]);
        }
    }
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    );
    mesh.insert_attribute(
        Mesh::ATTRIBUTE_POSITION,
        vec![[0.0_f32, -200.0, 0.0]; total_verts],
    );
    mesh.insert_attribute(
        Mesh::ATTRIBUTE_NORMAL,
        vec![[0.0_f32, 1.0, 0.0]; total_verts],
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_indices(Indices::U32(indices));
    mesh
}

// ---------------------------------------------------------------------------
// 8. Runtime Components, Assets & Central State
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug)]
enum SotaTransientBehavior {
    WaterSlashSweep {
        origin: Vec3,
        yaw: f32,
        tilt: f32,
        spin_rad_s: f32,
        base_scale: f32,
    },
    WaterSplashRing {
        origin: Vec3,
        start_scale: f32,
        end_scale: f32,
    },
    FireOrbitalArc {
        center: Vec3,
        orbit_yaw: f32,
        tilt_x: f32,
        tilt_z: f32,
        spin_rad_s: f32,
        radius_scale: f32,
    },
    BindSparkStreak {
        origin: Vec3,
        dir: Vec3,
        speed: f32,
    },
}

#[derive(Component)]
struct SotaTransientWpo {
    spawn_time_s: f32,
    lifetime_s: f32,
    mat_handle: Handle<WuxiaMaskedWpoMaterial>,
    behavior: SotaTransientBehavior,
}

#[derive(Component)]
struct SotaPyro6WayBurst {
    spawn_time_s: f32,
    lifetime_s: f32,
    origin: Vec3,
    start_scale: f32,
    end_scale: f32,
    rise_m_s: f32,
    frame_count: f32,
    is_indoors: bool,
    mat_handle: Handle<WuxiaPyro6WayMaterial>,
}

#[derive(Component)]
struct SotaPooledFlashLight {
    slot_idx: usize,
    spawn_time_s: f32,
    lifetime_s: f32,
    peak_intensity: f32,
    active: bool,
}

#[derive(Component)]
struct SotaSpawnedRbdVat {
    break_tick: u64,
    frame_count: u32,
    origin: Vec3,
    is_indoors: bool,
    mat_handle: Handle<RbdVatMaterial>,
}

#[derive(Clone)]
struct Elemental6WayAtlas {
    pos_tex: Handle<Image>,
    neg_tex: Handle<Image>,
    flow_tex: Handle<Image>,
    grid: f32,
    frame_count: f32,
    flow_strength: f32,
}

#[derive(Resource)]
struct SotaVfxState {
    crescent_mesh: Handle<Mesh>,
    ring_mesh: Handle<Mesh>,
    billboard_mesh: Handle<Mesh>,
    water_flow_tex: Handle<Image>,
    water_caustics_tex: Handle<Image>,
    fire_noise_tex: Handle<Image>,
    compact_flipbook_tex: Handle<Image>,
    pyro_atlases: [Elemental6WayAtlas; Elemental6WayKind::COUNT],
    rbd_archetypes: [RbdVatArchetype; ALL_RBD_VAT_KINDS.len()],
    pom_decal_buffer: Handle<ShaderBuffer>,
    pom_decal_mat: Handle<WuxiaPomDecalMaterial>,
    pom_records: Vec<PomDecalRecord>,
    pom_sim_id_to_slot: FxHashMap<u32, usize>,
    pom_ring_cursor: usize,
    pom_dirty: bool,
    debris_templates: [ShardTemplate; DEBRIS_ARCHETYPE_COUNT],
    debris_solver: ClientXpbdDebrisSolver,
    debris_mesh: Handle<Mesh>,
    debris_mat: Handle<StandardMaterial>,
    debris_tex_upgraded: bool,
    debris_needs_upload: bool,
    hm08_flow: SurfaceFlowGraph,
    citizen72_flow: SurfaceFlowGraph,
    arc_walkers: Vec<SurfaceArcWalker>,
    arc_trails: Vec<[Vec3; TRAIL_KNOTS]>,
    arc_seeded: [bool; VISIBLE_ARC_TRAILS],
    arc_mesh: Handle<Mesh>,
    arc_mat: Handle<WuxiaMaskedWpoMaterial>,
    arc_burst_until_s: f32,
    arc_burst_kind: ElementalCrawlKind,
    flash_cursor: usize,
    spawned_vat_prop_ids: FxHashMap<u16, Entity>,
    last_consumed_vfx_tick: Option<u64>,
    last_consumed_debris_tick: Option<u64>,
    last_sim_debris_active: Vec<bool>,
    vfx_vram_mib: f32,
    rbd_vat_vram_mib: f32,
    pyro_atlases_loaded: u32,
    rbd_vat_archetypes_loaded: u32,
}

type PooledFlashData = (
    &'static mut SotaPooledFlashLight,
    &'static mut PointLight,
    &'static mut Transform,
);
type PooledFlashFilter = (Without<SotaTransientWpo>, Without<SotaPyro6WayBurst>);

#[derive(SystemParam)]
struct SotaSyncParams<'w, 's> {
    commands: Commands<'w, 's>,
    sim_res: Res<'w, SimRes>,
    art_style: Option<Res<'w, ActiveArtStyle>>,
    textures: Option<Res<'w, crate::textures::ProceduralTextures>>,
    bridge: ResMut<'w, SotaVfxBridge>,
    pbd_pulses: Option<ResMut<'w, GpuPbdClientPulseQueue>>,
    state: ResMut<'w, SotaVfxState>,
    telemetry: ResMut<'w, SotaVfxTelemetry>,
    meshes: ResMut<'w, Assets<Mesh>>,
    buffers: ResMut<'w, Assets<ShaderBuffer>>,
    std_mats: ResMut<'w, Assets<StandardMaterial>>,
    wpo_mats: ResMut<'w, Assets<WuxiaMaskedWpoMaterial>>,
    pyro_mats: ResMut<'w, Assets<WuxiaPyro6WayMaterial>>,
    pom_mats: ResMut<'w, Assets<WuxiaPomDecalMaterial>>,
    vat_mats: ResMut<'w, Assets<RbdVatMaterial>>,
    cam_q: Query<'w, 's, &'static GlobalTransform, (With<Camera3d>, With<IsDefaultUiCamera>)>,
    sun_q: Query<'w, 's, &'static GlobalTransform, With<SunLight>>,
    wpo_q: Query<'w, 's, (Entity, &'static SotaTransientWpo, &'static mut Transform)>,
    pyro_q: Query<
        'w,
        's,
        (Entity, &'static SotaPyro6WayBurst, &'static mut Transform),
        Without<SotaTransientWpo>,
    >,
    flash_q: Query<'w, 's, PooledFlashData, PooledFlashFilter>,
    vat_q: Query<'w, 's, (Entity, &'static SotaSpawnedRbdVat)>,
}

// ---------------------------------------------------------------------------
// 9. Startup Initialization & Live Per-Tick Update Systems
// ---------------------------------------------------------------------------

#[allow(clippy::too_many_arguments)]
fn setup_sota_vfx(
    mut commands: Commands,
    cfg: Option<Res<LaunchConfig>>,
    asset_server: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut images: ResMut<Assets<Image>>,
    mut buffers: ResMut<Assets<ShaderBuffer>>,
    mut std_mats: ResMut<Assets<StandardMaterial>>,
    mut wpo_mats: ResMut<Assets<WuxiaMaskedWpoMaterial>>,
    mut pom_mats: ResMut<Assets<WuxiaPomDecalMaterial>>,
    mut bridge: ResMut<SotaVfxBridge>,
    mut telemetry: ResMut<SotaVfxTelemetry>,
) {
    let repo_root = cfg
        .as_deref()
        .map(|c| c.repo_root.clone())
        .unwrap_or_else(|| PathBuf::from("."));
    let assets_root = resolve_assets_root(&repo_root);
    let mut vfx_vram_bytes = 0u64;

    let mut load_or =
        |rel: &str, addr: ImageAddressMode, fallback: fn() -> Image| -> Handle<Image> {
            let p = assets_root.join(rel);
            if let Some((img, bytes)) = load_png_rgba8_image(&p, addr) {
                vfx_vram_bytes += bytes;
                images.add(img)
            } else {
                let img = fallback();
                vfx_vram_bytes += u64::from(img.texture_descriptor.size.width)
                    * u64::from(img.texture_descriptor.size.height)
                    * 4;
                images.add(img)
            }
        };

    let water_flow_tex = load_or(
        "pbr/vfx/water_slash_flow.png",
        ImageAddressMode::Repeat,
        build_procedural_water_flow,
    );
    let water_caustics_tex = load_or(
        "pbr/vfx/water_caustics.png",
        ImageAddressMode::Repeat,
        build_procedural_water_caustics,
    );
    let fire_noise_tex = load_or(
        "pbr/vfx/fire_arc_noise.png",
        ImageAddressMode::Repeat,
        build_procedural_fire_noise,
    );
    commands.insert_resource(ground_fire::FireNoise(fire_noise_tex.clone()));
    let fissure_h_tex = load_or(
        "pbr/vfx/fissure_pom_height.png",
        ImageAddressMode::ClampToEdge,
        || build_procedural_fissure_pom_pair().0,
    );
    let fissure_n_tex = load_or(
        "pbr/vfx/fissure_pom_normal.png",
        ImageAddressMode::ClampToEdge,
        || build_procedural_fissure_pom_pair().1,
    );
    let blood_tex = load_or(
        "pbr/vfx/wet_blood_decal.png",
        ImageAddressMode::ClampToEdge,
        build_procedural_wet_blood,
    );
    let compact_flipbook_img = build_procedural_compact_flipbook();
    vfx_vram_bytes += 128 * 128 * 4;
    let compact_flipbook_tex = images.add(compact_flipbook_img);

    // Load all 4 elemental 6-way optical-flow atlases (`pyro`, `ink_dust`, `water_mist`, `frost_vapor`)
    let atlas_specs: [(&str, u32, f32); Elemental6WayKind::COUNT] = [
        ("pyro_6way", 8, 0.14),
        ("ink_dust_6way", 4, 0.16),
        ("water_mist_6way", 4, 0.18),
        ("frost_vapor_6way", 4, 0.14),
    ];
    let mut pyro_atlases_loaded = 0u32;
    let pyro_atlases: [Elemental6WayAtlas; Elemental6WayKind::COUNT] = std::array::from_fn(|i| {
        let (prefix, grid, flow_str) = atlas_specs[i];
        let p_pos = assets_root.join(format!("pbr/vfx/{prefix}_pos.png"));
        let p_neg = assets_root.join(format!("pbr/vfx/{prefix}_neg.png"));
        let p_flow = assets_root.join(format!("pbr/vfx/{prefix}_flow.png"));
        if let (Some((ip, bp)), Some((in_, bn)), Some((if_, bf))) = (
            load_png_rgba8_image(&p_pos, ImageAddressMode::ClampToEdge),
            load_png_rgba8_image(&p_neg, ImageAddressMode::ClampToEdge),
            load_png_rgba8_image(&p_flow, ImageAddressMode::ClampToEdge),
        ) {
            vfx_vram_bytes += bp + bn + bf;
            pyro_atlases_loaded += 1;
            Elemental6WayAtlas {
                pos_tex: images.add(ip),
                neg_tex: images.add(in_),
                flow_tex: images.add(if_),
                grid: grid as f32,
                frame_count: (grid * grid) as f32,
                flow_strength: flow_str,
            }
        } else {
            let (ip, in_, if_) = build_procedural_6way_triplet(grid);
            vfx_vram_bytes += u64::from(grid * 32) * u64::from(grid * 32) * 12;
            Elemental6WayAtlas {
                pos_tex: images.add(ip),
                neg_tex: images.add(in_),
                flow_tex: images.add(if_),
                grid: grid as f32,
                frame_count: (grid * grid) as f32,
                flow_strength: flow_str,
            }
        }
    });

    // Load all 11 Pivot+Quat RBD VAT 3.0 destructible prop packs (`0.7364 MiB <= 1.2 MiB`)
    let mut rbd_vat_vram_bytes = 0u64;
    let mut rbd_vat_archetypes_loaded = 0u32;
    let rbd_archetypes: [RbdVatArchetype; ALL_RBD_VAT_KINDS.len()] = std::array::from_fn(|i| {
        let kind = ALL_RBD_VAT_KINDS[i];
        let stem = destructible_kind_stem(kind);
        let arch = try_load_baked_rbd_vat_archetype(&assets_root, stem, &asset_server, &mut images)
            .unwrap_or_else(|| build_procedural_rbd_vat_archetype(kind, &mut meshes, &mut images));
        rbd_vat_vram_bytes += arch.vram_bytes;
        if arch.from_disk {
            rbd_vat_archetypes_loaded += 1;
        }
        arch
    });

    // Spawn single-draw 220-slot `ShaderBuffer` instanced POM decal batch (`1` draw call!)
    let pom_records = vec![PomDecalRecord::default(); MAX_POM_DECALS];
    let mut pom_buf = ShaderBuffer::new(
        pack_pom_decals_bytes(&pom_records),
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    );
    pom_buf.label = "jianghu_sota_pom_decals".into();
    let pom_decal_buffer = buffers.add(pom_buf);
    let pom_decal_mat = pom_mats.add(WuxiaPomDecalMaterial {
        cfg: PomDecalGlobalParams {
            params: Vec4::new(0.0, 0.075, 18.0, 30.0),
            sun_and_wet: Vec4::new(-0.42, 0.78, 0.46, 1.0),
        },
        height_tex: fissure_h_tex,
        normal_tex: fissure_n_tex,
        blood_tex,
        decals: pom_decal_buffer.clone(),
    });
    let pom_mesh = meshes.add(build_pom_decal_batch_mesh(MAX_POM_DECALS));
    commands.spawn((
        Mesh3d(pom_mesh),
        MeshMaterial3d(pom_decal_mat.clone()),
        NotShadowCaster,
        Transform::IDENTITY,
        Visibility::Visible,
        Aabb::from_min_max(Vec3::splat(-12_000.0), Vec3::splat(12_000.0)),
        NoAutoAabb,
    ));

    // Spawn single-draw batched AVX2 XPBD 6-archetype sculpted debris mesh (`1` draw call!)
    let debris_templates = load_shard_templates(&assets_root);
    let debris_solver = ClientXpbdDebrisSolver::new(LIVE_DEBRIS_SHARD_COUNT);
    let debris_mesh = meshes.add(build_batched_debris_mesh(&debris_solver, &debris_templates));
    let debris_grain_tex = images.add(build_procedural_debris_grain());
    let debris_mat = std_mats.add(StandardMaterial {
        base_color: Color::WHITE,
        base_color_texture: Some(debris_grain_tex),
        perceptual_roughness: 0.84,
        metallic: 0.04,
        ..default()
    });
    commands.spawn((
        Mesh3d(debris_mesh.clone()),
        MeshMaterial3d(debris_mat.clone()),
        NotShadowCaster,
        Transform::IDENTITY,
        Visibility::Visible,
        Aabb::from_min_max(Vec3::splat(-12_000.0), Vec3::splat(12_000.0)),
        NoAutoAabb,
    ));

    // Spawn single-draw Vector-Heat crawling elemental arc batch (`AlphaMode::Mask(0.5)` Mode 5)
    let hm08_flow = load_surface_flow_graph(&assets_root, "hm08_surface_flow.json");
    let citizen72_flow = load_surface_flow_graph(&assets_root, "citizen_72j_surface_flow.json");
    let arc_walkers = spawn_surface_walkers(hm08_flow.nodes.len(), citizen72_flow.nodes.len());
    let arc_mesh = meshes.add(build_arc_ribbon_batch_mesh());
    let arc_mat = wpo_mats.add(WuxiaMaskedWpoMaterial {
        fx: WuxiaMaskedWpoParams {
            core_hdr: Vec4::new(0.42, 0.96, 2.35, 1.0),
            rim_color: Vec4::new(0.02, 0.03, 0.08, 0.08),
            wpo_params: Vec4::new(11.0, 6.5, 0.018, 0.0),
            mask_params: Vec4::new(0.5, 5.0, 0.95, 2.2),
            water_cfg: Vec4::new(0.0, 1.0, 0.0, 0.0),
        },
        flow_tex: water_flow_tex.clone(),
        caustics_tex: water_caustics_tex.clone(),
        flipbook_tex: compact_flipbook_tex.clone(),
        alpha_mode: AlphaMode::Mask(0.5),
    });
    commands.spawn((
        Mesh3d(arc_mesh.clone()),
        MeshMaterial3d(arc_mat.clone()),
        NotShadowCaster,
        Transform::IDENTITY,
        Visibility::Visible,
        Aabb::from_min_max(Vec3::splat(-12_000.0), Vec3::splat(12_000.0)),
        NoAutoAabb,
    ));

    // Pre-allocate strictly 2 pooled flash `PointLight` slots (`<= 20` active scene light cap!)
    for slot_idx in 0..MAX_POOLED_FLASH_LIGHTS {
        commands.spawn((
            PointLight {
                color: Color::srgb(1.0, 0.85, 0.55),
                intensity: 0.0,
                range: 10.0,
                shadow_maps_enabled: false,
                ..default()
            },
            Transform::from_xyz(0.0, -200.0, 0.0),
            SotaPooledFlashLight {
                slot_idx,
                spawn_time_s: 0.0,
                lifetime_s: 0.25,
                peak_intensity: 0.0,
                active: false,
            },
        ));
    }

    // Create shared Masked WPO material for 36-segment Catmull-Rom `HeroSwordTrailState`
    let hero_trail_wpo_mat = wpo_mats.add(WuxiaMaskedWpoMaterial {
        fx: WuxiaMaskedWpoParams {
            core_hdr: Vec4::new(0.24, 1.02, 0.96, 1.0),
            rim_color: Vec4::new(0.014, 0.018, 0.024, 0.14),
            wpo_params: Vec4::new(6.8, 7.2, 0.025, 0.0),
            mask_params: Vec4::new(0.5, 0.0, 0.08, 2.4),
            water_cfg: Vec4::new(0.55, 3.2, 0.65, 0.72),
        },
        flow_tex: water_flow_tex.clone(),
        caustics_tex: water_caustics_tex.clone(),
        flipbook_tex: compact_flipbook_tex.clone(),
        alpha_mode: AlphaMode::Mask(0.5),
    });
    bridge.hero_trail_wpo_mat = Some(hero_trail_wpo_mat);
    bridge.sota_decals_active = true;
    bridge.sota_debris_active = true;

    let vfx_vram_mib = (vfx_vram_bytes + rbd_vat_vram_bytes) as f32 / (1024.0 * 1024.0);
    let rbd_vat_vram_mib = rbd_vat_vram_bytes as f32 / (1024.0 * 1024.0);

    telemetry.decal_debris_draw_calls = SOTA_DECAL_DEBRIS_DRAW_CALLS;
    telemetry.vfx_vram_mib = vfx_vram_mib;
    telemetry.rbd_vat_vram_mib = rbd_vat_vram_mib;
    telemetry.pyro_atlases_loaded = pyro_atlases_loaded;
    telemetry.rbd_vat_archetypes_loaded = rbd_vat_archetypes_loaded;

    commands.insert_resource(SotaVfxState {
        crescent_mesh: meshes.add(build_wpo_crescent_mesh(0.42, 1.48, 2.85, 44, 10)),
        ring_mesh: meshes.add(build_wpo_ring_mesh(0.58, 1.15, 48, 8)),
        billboard_mesh: meshes.add(build_billboard_grid_mesh(6)),
        water_flow_tex,
        water_caustics_tex,
        fire_noise_tex,
        compact_flipbook_tex,
        pyro_atlases,
        rbd_archetypes,
        pom_decal_buffer,
        pom_decal_mat,
        pom_records,
        pom_sim_id_to_slot: FxHashMap::default(),
        pom_ring_cursor: 0,
        pom_dirty: false,
        debris_templates,
        debris_solver,
        debris_mesh,
        debris_mat,
        debris_tex_upgraded: false,
        debris_needs_upload: false,
        hm08_flow,
        citizen72_flow,
        arc_walkers,
        arc_trails: vec![[Vec3::ZERO; TRAIL_KNOTS]; VISIBLE_ARC_TRAILS],
        arc_seeded: [false; VISIBLE_ARC_TRAILS],
        arc_mesh,
        arc_mat,
        arc_burst_until_s: 0.0,
        arc_burst_kind: ElementalCrawlKind::Lightning,
        flash_cursor: 0,
        spawned_vat_prop_ids: FxHashMap::default(),
        last_consumed_vfx_tick: None,
        last_consumed_debris_tick: None,
        last_sim_debris_active: Vec::new(),
        vfx_vram_mib,
        rbd_vat_vram_mib,
        pyro_atlases_loaded,
        rbd_vat_archetypes_loaded,
    });
}

fn push_pom_decal(state: &mut SotaVfxState, sim_id: Option<u32>, rec: PomDecalRecord) {
    if let Some(id) = sim_id
        && let Some(&slot) = state.pom_sim_id_to_slot.get(&id)
    {
        state.pom_records[slot] = rec;
        state.pom_dirty = true;
        return;
    }
    let slot = state.pom_ring_cursor % MAX_POM_DECALS;
    state.pom_ring_cursor = state.pom_ring_cursor.wrapping_add(1);
    if let Some(id) = sim_id {
        state.pom_sim_id_to_slot.retain(|_, v| *v != slot);
        state.pom_sim_id_to_slot.insert(id, slot);
    }
    state.pom_records[slot] = rec;
    state.pom_dirty = true;
}

#[allow(clippy::too_many_arguments)]
fn trigger_pooled_flash(
    state: &mut SotaVfxState,
    flash_q: &mut Query<'_, '_, PooledFlashData, PooledFlashFilter>,
    pos: Vec3,
    rgb: [f32; 3],
    lumens: f32,
    range: f32,
    lifetime_s: f32,
    sim_time: f32,
) {
    let target_slot = state.flash_cursor % MAX_POOLED_FLASH_LIGHTS;
    state.flash_cursor = state.flash_cursor.wrapping_add(1);
    let capped = lumens.clamp(12_000.0, 95_000.0);
    for (mut fl, mut light, mut tf) in flash_q.iter_mut() {
        if fl.slot_idx == target_slot {
            fl.spawn_time_s = sim_time;
            fl.lifetime_s = lifetime_s.clamp(0.10, 0.42);
            fl.peak_intensity = capped;
            fl.active = true;
            light.color = Color::srgb(rgb[0], rgb[1], rgb[2]);
            light.intensity = capped;
            light.range = range.clamp(4.0, 14.0);
            tf.translation = pos;
            break;
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn spawn_masked_wpo(
    commands: &mut Commands,
    wpo_mats: &mut Assets<WuxiaMaskedWpoMaterial>,
    state: &SotaVfxState,
    mesh: Handle<Mesh>,
    use_fire_noise: bool,
    fx: WuxiaMaskedWpoParams,
    transform: Transform,
    behavior: SotaTransientBehavior,
    spawn_time_s: f32,
    lifetime_s: f32,
) {
    let mat_handle = wpo_mats.add(WuxiaMaskedWpoMaterial {
        fx,
        flow_tex: if use_fire_noise {
            state.fire_noise_tex.clone()
        } else {
            state.water_flow_tex.clone()
        },
        caustics_tex: state.water_caustics_tex.clone(),
        flipbook_tex: state.compact_flipbook_tex.clone(),
        alpha_mode: AlphaMode::Mask(0.5),
    });
    commands.spawn((
        Mesh3d(mesh),
        MeshMaterial3d(mat_handle.clone()),
        NotShadowCaster,
        transform,
        Visibility::Visible,
        SotaTransientWpo {
            spawn_time_s,
            lifetime_s,
            mat_handle,
            behavior,
        },
    ));
}

#[allow(clippy::too_many_arguments)]
fn spawn_6way_volume(
    commands: &mut Commands,
    pyro_mats: &mut Assets<WuxiaPyro6WayMaterial>,
    state: &SotaVfxState,
    kind: Elemental6WayKind,
    is_guoman: bool,
    is_indoors: bool,
    cam_pos: Vec3,
    origin: Vec3,
    start_scale: f32,
    end_scale: f32,
    rise_m_s: f32,
    spawn_time_s: f32,
    lifetime_s: f32,
) {
    // Indoors: never spawn a 6-way smoke/mist billboard close enough to trigger `NEAR_CAMERA_OCCLUSION`!
    if is_indoors && origin.distance(cam_pos) < 2.85 {
        return;
    }
    let atlas = &state.pyro_atlases[kind as usize];
    let max_start = if is_indoors { 0.44 } else { 0.60 };
    let start_scale = start_scale.clamp(0.24, max_start);
    let max_end_scale = if is_indoors {
        0.85
    } else {
        match kind {
            Elemental6WayKind::Pyro | Elemental6WayKind::FrostVapor => 1.18,
            Elemental6WayKind::InkDust => 0.85,
            Elemental6WayKind::WaterMist => 0.90,
        }
    };
    let end_scale = end_scale.clamp(start_scale.max(0.40), max_end_scale);
    let (mut smoke_tint, emissive_cfg, temp_pow) = match kind {
        Elemental6WayKind::Pyro => (
            if is_guoman {
                Vec4::new(0.12, 0.10, 0.09, 0.42)
            } else {
                Vec4::new(0.11, 0.095, 0.088, 0.38)
            },
            Vec4::new(1.22, 0.86, 0.50, 1.30),
            1.15,
        ),
        Elemental6WayKind::InkDust => (
            if is_guoman {
                Vec4::new(0.08, 0.09, 0.11, 0.28)
            } else {
                Vec4::new(0.18, 0.16, 0.13, 0.26)
            },
            Vec4::new(0.0, 0.0, 0.0, 0.0),
            1.20,
        ),
        Elemental6WayKind::WaterMist => (
            if is_guoman {
                Vec4::new(0.10, 0.34, 0.44, 0.32)
            } else {
                Vec4::new(0.14, 0.32, 0.40, 0.30)
            },
            Vec4::new(0.10, 0.42, 0.56, 0.12),
            1.25,
        ),
        Elemental6WayKind::FrostVapor => (
            if is_guoman {
                Vec4::new(0.12, 0.28, 0.48, 0.46)
            } else {
                Vec4::new(0.16, 0.30, 0.48, 0.42)
            },
            Vec4::new(0.20, 0.62, 1.08, 0.34),
            1.20,
        ),
    };
    // Cap indoor 6-way smoke opacity strictly `<= 0.22` (`0.20` guoman / `0.22` photoreal) so tavern
    // calligraphy scrolls & red lacquer pillars stay razor-sharp!
    if is_indoors {
        let cap = if is_guoman { 0.20 } else { 0.22 };
        smoke_tint.w = smoke_tint.w.min(cap);
    }
    let mat_handle = pyro_mats.add(WuxiaPyro6WayMaterial {
        pyro: WuxiaPyro6WayParams {
            anim: Vec4::new(0.0, atlas.grid, atlas.flow_strength, spawn_time_s),
            smoke_tint,
            emissive_cfg,
            volume_cfg: Vec4::new(0.45, temp_pow, 0.0, 0.06),
            local_light_0_pos: Vec4::ZERO,
            local_light_0_col: Vec4::new(0.0, 0.0, 0.0, 1.0),
            local_light_1_pos: Vec4::ZERO,
            local_light_1_col: Vec4::new(0.0, 0.0, 0.0, 1.0),
        },
        lm_pos_tex: atlas.pos_tex.clone(),
        lm_neg_tex: atlas.neg_tex.clone(),
        flow_tex: atlas.flow_tex.clone(),
    });
    commands.spawn((
        Mesh3d(state.billboard_mesh.clone()),
        MeshMaterial3d(mat_handle.clone()),
        NotShadowCaster,
        Transform::from_translation(origin).with_scale(Vec3::splat(start_scale)),
        Visibility::Visible,
        SotaPyro6WayBurst {
            spawn_time_s,
            lifetime_s,
            origin,
            start_scale,
            end_scale,
            rise_m_s,
            frame_count: atlas.frame_count,
            is_indoors,
            mat_handle,
        },
    ));
}

#[allow(clippy::too_many_lines)]
fn sync_sota_vfx_and_combat(mut p: SotaSyncParams) {
    let sim = &p.sim_res.0;
    let sim_time = sim.tick as f32 / 60.0;
    let is_guoman = p
        .art_style
        .as_deref()
        .is_some_and(|s| s.style == ArtStyleOption::GuomanHuijuan);
    let is_indoors = sim.player.is_indoors;
    let cam_pos = p
        .cam_q
        .iter()
        .next()
        .map(|gt| gt.translation())
        .unwrap_or(Vec3::new(0.0, 12.0, 14.0));

    // Upgrade XPBD debris material once `ProceduralTextures::aged_wood` is ready (real wood PBR grain!)
    if !p.state.debris_tex_upgraded
        && let Some(tex) = p.textures.as_deref()
        && let Some(mut mat) = p.std_mats.get_mut(&p.state.debris_mat)
    {
        mat.base_color_texture = Some(tex.aged_wood.diffuse.clone());
        mat.normal_map_texture = Some(tex.aged_wood.normal.clone());
        mat.metallic_roughness_texture = Some(tex.aged_wood.arm.clone());
        mat.perceptual_roughness = 0.88;
        p.state.debris_tex_upgraded = true;
    }

    // 1. Drain `vfx.rs` requests -> Masked WPO ribbons/rings + 4-atlas 6-way volumes + POM craters
    let requests: Vec<SotaVfxRequest> = p.bridge.pending_requests.drain(..).collect();
    for req in requests {
        let dir = Vec3::new(req.yaw_rad.cos(), 0.0, -req.yaw_rad.sin());
        let stage_mul = 1.0 + f32::from(req.charge_stage) * 0.08;
        let scaled_r = (req.radius_m * stage_mul).clamp(0.75, 1.65);
        match req.kind {
            SimVfxKind::BladeArcWave
            | SimVfxKind::WhirlwindVortex
            | SimVfxKind::LiumaiWaveCast
            | SimVfxKind::SwordRainUltimate
            | SimVfxKind::LingboMirageRing
            | SimVfxKind::QinggongLeapRing => {
                let (core, rim) = if is_guoman {
                    (
                        Vec4::new(0.10, 0.62, 0.82, 1.0),
                        Vec4::new(0.008, 0.012, 0.018, 0.24),
                    )
                } else {
                    (
                        Vec4::new(
                            (req.hdr_rgb[0] * 0.34).clamp(0.06, 0.95),
                            (req.hdr_rgb[1] * 0.48).clamp(0.24, 1.12),
                            (req.hdr_rgb[2] * 0.52).clamp(0.28, 1.22),
                            1.0,
                        ),
                        Vec4::new(0.010, 0.016, 0.022, 0.18),
                    )
                };
                let is_whirl = req.kind == SimVfxKind::WhirlwindVortex;
                let slash_scale = scaled_r.clamp(0.78, 1.55);
                // Primary curling `@HKRealTimeVFX` deep indigo-jade water wave crest
                spawn_masked_wpo(
                    &mut p.commands,
                    &mut p.wpo_mats,
                    &p.state,
                    p.state.crescent_mesh.clone(),
                    false,
                    WuxiaMaskedWpoParams {
                        core_hdr: core,
                        rim_color: rim,
                        wpo_params: Vec4::new(8.6, 8.8, 0.20, sim_time),
                        mask_params: Vec4::new(0.5, 0.0, 0.12, 2.8),
                        water_cfg: Vec4::new(0.72, 3.4, 0.85, 0.92),
                    },
                    Transform::from_translation(req.pos + Vec3::Y * 0.95)
                        .with_rotation(Quat::from_rotation_y(req.yaw_rad))
                        .with_scale(Vec3::splat(slash_scale)),
                    SotaTransientBehavior::WaterSlashSweep {
                        origin: req.pos + Vec3::Y * 0.95,
                        yaw: req.yaw_rad,
                        tilt: if is_whirl { 0.18 } else { 0.30 },
                        spin_rad_s: if is_whirl { 8.5 } else { 4.4 },
                        base_scale: slash_scale,
                    },
                    sim_time,
                    if is_whirl { 0.42 } else { 0.32 },
                );
                // Secondary offset lacy ink-water spray wake ribbon trailing behind primary wave
                spawn_masked_wpo(
                    &mut p.commands,
                    &mut p.wpo_mats,
                    &p.state,
                    p.state.crescent_mesh.clone(),
                    false,
                    WuxiaMaskedWpoParams {
                        core_hdr: Vec4::new(core.x * 0.72, core.y * 0.86, core.z * 0.95, 1.0),
                        rim_color: Vec4::new(0.008, 0.012, 0.018, 0.26),
                        wpo_params: Vec4::new(10.4, 10.2, 0.24, sim_time + 0.07),
                        mask_params: Vec4::new(0.5, 0.0, 0.26, 3.4),
                        water_cfg: Vec4::new(0.85, 3.6, 0.92, 0.96),
                    },
                    Transform::from_translation(req.pos + Vec3::Y * 1.04)
                        .with_rotation(Quat::from_rotation_y(req.yaw_rad - 0.26))
                        .with_scale(Vec3::splat(slash_scale * 1.12)),
                    SotaTransientBehavior::WaterSlashSweep {
                        origin: req.pos + Vec3::Y * 1.04,
                        yaw: req.yaw_rad - 0.26,
                        tilt: if is_whirl { -0.14 } else { -0.16 },
                        spin_rad_s: if is_whirl { 7.4 } else { 3.8 },
                        base_scale: slash_scale * 1.12,
                    },
                    sim_time,
                    if is_whirl { 0.36 } else { 0.28 },
                );
                if is_whirl {
                    spawn_6way_volume(
                        &mut p.commands,
                        &mut p.pyro_mats,
                        &p.state,
                        Elemental6WayKind::WaterMist,
                        is_guoman,
                        is_indoors,
                        cam_pos,
                        req.pos + Vec3::Y * 0.46,
                        0.34,
                        slash_scale.clamp(0.62, 0.78),
                        0.32,
                        sim_time,
                        0.42,
                    );
                }
                let spark_origin = req.pos + dir * 0.65 + Vec3::Y * 1.08;
                if (req.charge_stage >= 1 || is_whirl) && spark_origin.distance(cam_pos) > 2.40 {
                    // Diegetic forged-steel strike-apex specular highlight cue (cool metallic sheen, zero yellow UI!)
                    spawn_masked_wpo(
                        &mut p.commands,
                        &mut p.wpo_mats,
                        &p.state,
                        p.state.crescent_mesh.clone(),
                        false,
                        WuxiaMaskedWpoParams {
                            core_hdr: Vec4::new(1.36, 1.52, 1.72, 1.0),
                            rim_color: Vec4::new(0.015, 0.020, 0.028, 0.12),
                            wpo_params: Vec4::new(9.2, 9.6, 0.025, sim_time),
                            mask_params: Vec4::new(0.5, 0.0, 0.22, 3.4),
                            water_cfg: Vec4::new(0.95, 3.6, 0.45, 0.35),
                        },
                        Transform::from_translation(spark_origin)
                            .with_rotation(Quat::from_rotation_y(req.yaw_rad))
                            .with_scale(Vec3::splat(0.24)),
                        SotaTransientBehavior::BindSparkStreak {
                            origin: spark_origin,
                            dir,
                            speed: 1.9,
                        },
                        sim_time,
                        0.15,
                    );
                }
                if let Some(pulses) = p.pbd_pulses.as_deref_mut() {
                    pulses.wakes.push(GpuPbdWakeImpulse {
                        origin: req.pos + Vec3::Y * 0.35,
                        dir,
                        radius_m: slash_scale.clamp(0.95, 1.8),
                        strength: 1.35,
                    });
                }
            }
            SimVfxKind::FireMeteorLotus
            | SimVfxKind::MagmaCalderaUltimate
            | SimVfxKind::GaibangDragonAoE
            | SimVfxKind::FeilongOrbitBurst => {
                spawn_6way_volume(
                    &mut p.commands,
                    &mut p.pyro_mats,
                    &p.state,
                    Elemental6WayKind::Pyro,
                    is_guoman,
                    is_indoors,
                    cam_pos,
                    req.pos + Vec3::Y * 0.85,
                    0.68,
                    scaled_r.clamp(1.15, 1.95),
                    0.75,
                    sim_time,
                    0.78,
                );
                spawn_masked_wpo(
                    &mut p.commands,
                    &mut p.wpo_mats,
                    &p.state,
                    p.state.crescent_mesh.clone(),
                    true,
                    WuxiaMaskedWpoParams {
                        core_hdr: if is_guoman {
                            Vec4::new(1.38, 0.52, 0.18, 0.92)
                        } else {
                            Vec4::new(1.32, 0.56, 0.22, 0.92)
                        },
                        rim_color: Vec4::new(0.03, 0.015, 0.012, 0.18),
                        wpo_params: Vec4::new(8.2, 9.0, 0.09, sim_time),
                        mask_params: Vec4::new(0.5, 2.0, 0.14, 2.6),
                        water_cfg: Vec4::new(0.4, 2.5, 0.5, 0.0),
                    },
                    Transform::from_translation(req.pos + Vec3::Y * 0.90),
                    SotaTransientBehavior::FireOrbitalArc {
                        center: req.pos + Vec3::Y * 0.90,
                        orbit_yaw: req.yaw_rad,
                        tilt_x: 0.24,
                        tilt_z: -0.18,
                        spin_rad_s: 6.2,
                        radius_scale: scaled_r.clamp(0.95, 1.62),
                    },
                    sim_time,
                    0.54,
                );
                push_pom_decal(
                    &mut p.state,
                    None,
                    PomDecalRecord {
                        world_pos: [req.pos.x, req.pos.y, req.pos.z],
                        yaw: req.yaw_rad,
                        radius_m: req.radius_m.clamp(0.75, 1.38),
                        age_sec: 0.0,
                        kind: 1, // Fire Scorch POM crater
                        intensity: 0.84,
                        glow_color: [1.28, 0.44, 0.15, 0.82],
                    },
                );
                trigger_pooled_flash(
                    &mut p.state,
                    &mut p.flash_q,
                    req.pos + Vec3::Y * 1.4,
                    [1.0, 0.48, 0.14],
                    88_000.0,
                    12.5,
                    0.34,
                    sim_time,
                );
                if let Some(pulses) = p.pbd_pulses.as_deref_mut() {
                    pulses.shockwaves.push(GpuPbdShockwaveImpulse {
                        origin: req.pos,
                        strength: 1.65,
                    });
                }
                p.state.arc_burst_until_s = sim_time + 1.05;
                p.state.arc_burst_kind = ElementalCrawlKind::Ember;
            }
            SimVfxKind::FrostSpikeFan | SimVfxKind::FrostLotusEruption => {
                spawn_6way_volume(
                    &mut p.commands,
                    &mut p.pyro_mats,
                    &p.state,
                    Elemental6WayKind::FrostVapor,
                    is_guoman,
                    is_indoors,
                    cam_pos,
                    req.pos + dir * 1.1 + Vec3::Y * 0.65,
                    0.48,
                    scaled_r.clamp(0.90, 1.45),
                    0.22,
                    sim_time,
                    0.72,
                );
                push_pom_decal(
                    &mut p.state,
                    None,
                    PomDecalRecord {
                        world_pos: [req.pos.x + dir.x * 1.2, req.pos.y, req.pos.z + dir.z * 1.2],
                        yaw: req.yaw_rad,
                        radius_m: req.radius_m.clamp(1.1, 2.2),
                        age_sec: 0.0,
                        kind: 4, // Frost Rime POM ridge
                        intensity: 0.92,
                        glow_color: [0.30, 0.72, 1.25, 0.92],
                    },
                );
                p.state.arc_burst_until_s = sim_time + 1.15;
                p.state.arc_burst_kind = ElementalCrawlKind::Frost;
            }
            SimVfxKind::ThunderSkyBolt
            | SimVfxKind::StormJudgementUltimate
            | SimVfxKind::StarChartMythicArray => {
                spawn_6way_volume(
                    &mut p.commands,
                    &mut p.pyro_mats,
                    &p.state,
                    Elemental6WayKind::InkDust,
                    is_guoman,
                    is_indoors,
                    cam_pos,
                    req.pos + Vec3::Y * 0.55,
                    0.42,
                    scaled_r.clamp(0.85, 1.15),
                    0.48,
                    sim_time,
                    0.58,
                );
                push_pom_decal(
                    &mut p.state,
                    None,
                    PomDecalRecord {
                        world_pos: [req.pos.x, req.pos.y, req.pos.z],
                        yaw: req.yaw_rad,
                        radius_m: if is_indoors {
                            req.radius_m.clamp(0.75, 1.18)
                        } else {
                            req.radius_m.clamp(1.15, 2.05)
                        },
                        age_sec: 0.0,
                        kind: 0, // Lightning POM Fissure
                        intensity: 1.0,
                        glow_color: [0.42, 0.88, 2.15, 1.05],
                    },
                );
                trigger_pooled_flash(
                    &mut p.state,
                    &mut p.flash_q,
                    req.pos + Vec3::Y * 1.8,
                    [0.64, 0.74, 1.0],
                    92_000.0,
                    13.5,
                    0.30,
                    sim_time,
                );
                p.state.arc_burst_until_s = sim_time + 1.35;
                p.state.arc_burst_kind = ElementalCrawlKind::Lightning;
            }
            SimVfxKind::MeridianPierceCone
            | SimVfxKind::ZhongchongBazooka
            | SimVfxKind::GoldenPalmBellDome
            | SimVfxKind::ShaoshangControlPulse => {
                let pierce_scale = scaled_r.clamp(0.82, 1.55);
                spawn_masked_wpo(
                    &mut p.commands,
                    &mut p.wpo_mats,
                    &p.state,
                    p.state.crescent_mesh.clone(),
                    false,
                    WuxiaMaskedWpoParams {
                        core_hdr: Vec4::new(0.22, 0.96, 0.84, 1.0),
                        rim_color: Vec4::new(0.012, 0.018, 0.024, 0.20),
                        wpo_params: Vec4::new(8.0, 9.0, 0.08, sim_time),
                        mask_params: Vec4::new(0.5, 0.0, 0.14, 3.0),
                        water_cfg: Vec4::new(0.55, 3.2, 0.68, 0.78),
                    },
                    Transform::from_translation(req.pos + Vec3::Y * 0.95)
                        .with_rotation(Quat::from_rotation_y(req.yaw_rad))
                        .with_scale(Vec3::new(pierce_scale, 0.72, 0.92)),
                    SotaTransientBehavior::WaterSlashSweep {
                        origin: req.pos + Vec3::Y * 0.95,
                        yaw: req.yaw_rad,
                        tilt: 0.08,
                        spin_rad_s: 2.2,
                        base_scale: pierce_scale,
                    },
                    sim_time,
                    0.30,
                );
                p.state.arc_burst_until_s = sim_time + 0.85;
                p.state.arc_burst_kind = ElementalCrawlKind::Qi;
            }
            SimVfxKind::DeflectRing
            | SimVfxKind::HitSpark
            | SimVfxKind::CancelFlash
            | SimVfxKind::SeeThroughCounterFlash
            | SimVfxKind::DeathblowExecution => {
                // Compact diegetic forged-steel specular glint flash (cool metallic sheen — zero arcade yellow UI!)
                let is_steel_clash = matches!(
                    req.kind,
                    SimVfxKind::DeflectRing | SimVfxKind::SeeThroughCounterFlash
                );
                let spark_origin = req.pos + Vec3::Y * 0.95;
                if spark_origin.distance(cam_pos) > 2.40 {
                    spawn_masked_wpo(
                        &mut p.commands,
                        &mut p.wpo_mats,
                        &p.state,
                        p.state.crescent_mesh.clone(),
                        !is_steel_clash,
                        WuxiaMaskedWpoParams {
                            core_hdr: if is_steel_clash {
                                Vec4::new(1.56, 1.64, 1.78, 1.0)
                            } else {
                                Vec4::new(1.48, 1.38, 1.18, 1.0)
                            },
                            rim_color: Vec4::new(0.018, 0.020, 0.024, 0.14),
                            wpo_params: Vec4::new(9.0, 9.5, 0.03, sim_time),
                            mask_params: Vec4::new(
                                0.5,
                                if is_steel_clash { 0.0 } else { 2.0 },
                                0.18,
                                3.0,
                            ),
                            water_cfg: Vec4::new(0.95, 3.4, 0.4, 0.0),
                        },
                        Transform::from_translation(spark_origin)
                            .with_rotation(Quat::from_rotation_y(req.yaw_rad))
                            .with_scale(Vec3::splat(0.24)),
                        SotaTransientBehavior::BindSparkStreak {
                            origin: spark_origin,
                            dir,
                            speed: 1.8,
                        },
                        sim_time,
                        0.18,
                    );
                }
            }
            SimVfxKind::SnareNetBurst
            | SimVfxKind::QiEmpowerDome
            | SimVfxKind::SuperconductChain
            | SimVfxKind::SubstanceReactionBurst => {
                // Ground-hugging POM shock fissure + Vector-Heat crawling Qi/Lightning arcs
                // (zero white cube-grid nets or opaque dome spheres!).
                let is_elec = matches!(req.kind, SimVfxKind::SuperconductChain);
                push_pom_decal(
                    &mut p.state,
                    None,
                    PomDecalRecord {
                        world_pos: [req.pos.x, req.pos.y, req.pos.z],
                        yaw: req.yaw_rad,
                        radius_m: if is_indoors {
                            req.radius_m.clamp(0.68, 1.10)
                        } else {
                            req.radius_m.clamp(0.85, 1.45)
                        },
                        age_sec: 0.0,
                        kind: 0,
                        intensity: 0.88,
                        glow_color: if is_elec {
                            [0.42, 0.88, 2.05, 1.0]
                        } else {
                            [0.24, 0.96, 0.86, 0.92]
                        },
                    },
                );
                p.state.arc_burst_until_s = sim_time + 0.78;
                p.state.arc_burst_kind = if is_elec {
                    ElementalCrawlKind::Lightning
                } else {
                    ElementalCrawlKind::Qi
                };
            }
            SimVfxKind::MeltReactionBurst => {
                spawn_6way_volume(
                    &mut p.commands,
                    &mut p.pyro_mats,
                    &p.state,
                    Elemental6WayKind::FrostVapor,
                    is_guoman,
                    is_indoors,
                    cam_pos,
                    req.pos + Vec3::Y * 0.65,
                    0.38,
                    scaled_r.clamp(0.75, 1.10),
                    0.35,
                    sim_time,
                    0.52,
                );
                push_pom_decal(
                    &mut p.state,
                    None,
                    PomDecalRecord {
                        world_pos: [req.pos.x, req.pos.y, req.pos.z],
                        yaw: req.yaw_rad,
                        radius_m: req.radius_m.clamp(0.95, 1.45),
                        age_sec: 0.0,
                        kind: 1,
                        intensity: 0.92,
                        glow_color: [1.82, 0.58, 0.14, 1.0],
                    },
                );
                p.state.arc_burst_until_s = sim_time + 0.85;
                p.state.arc_burst_kind = ElementalCrawlKind::Ember;
            }
            _ => {}
        }
    }

    // 2. Consume Wave `U2` Layer-A `SimCombatVfxEvent`s & `SimDestructibleBreakEvent`s one-way!
    if p.state
        .last_consumed_vfx_tick
        .is_none_or(|prev| sim.tick > prev)
    {
        let prev_tick = p.state.last_consumed_vfx_tick;
        p.state.last_consumed_vfx_tick = Some(sim.tick);

        for ev in sim.combat_vfx_events() {
            if prev_tick.is_some_and(|prev| ev.tick <= prev) {
                continue;
            }
            let pos = Vec3::new(m(ev.pos_mm[0]), m(ev.pos_mm[1]), m(ev.pos_mm[2]));
            let dir = Vec3::new(
                ev.dir_q16[0] as f32 / 65_536.0,
                ev.dir_q16[1] as f32 / 65_536.0,
                ev.dir_q16[2] as f32 / 65_536.0,
            )
            .normalize_or(Vec3::X);
            let yaw = (-dir.z).atan2(dir.x);
            let radius = m(ev.radius_mm).clamp(0.65, 1.62);
            let ground_y = m(sim
                .scene
                .terrain_height_at(ev.pos_mm[0], ev.pos_mm[2], ev.pos_mm[1] + 1_200)
                .0);

            match ev.kind {
                CombatVfxEventKind::BladeBindSpark
                | CombatVfxEventKind::WallClankSpark
                | CombatVfxEventKind::BindLeveragePush
                | CombatVfxEventKind::FlatSlapBounce => {
                    let is_clank = matches!(ev.kind, CombatVfxEventKind::WallClankSpark);
                    let is_steel = matches!(
                        ev.kind,
                        CombatVfxEventKind::BladeBindSpark | CombatVfxEventKind::BindLeveragePush
                    );
                    if pos.distance(cam_pos) > 2.40 {
                        spawn_masked_wpo(
                            &mut p.commands,
                            &mut p.wpo_mats,
                            &p.state,
                            p.state.crescent_mesh.clone(),
                            !is_steel,
                            WuxiaMaskedWpoParams {
                                core_hdr: if is_steel {
                                    // Diegetic forged-steel blade clash sheen (cool metallic silver-white, zero yellow UI!)
                                    Vec4::new(1.56, 1.66, 1.82, 1.0)
                                } else if is_clank {
                                    Vec4::new(1.75, 1.48, 0.95, 1.0)
                                } else {
                                    Vec4::new(1.55, 1.26, 0.72, 1.0)
                                },
                                rim_color: Vec4::new(0.018, 0.020, 0.026, 0.14),
                                wpo_params: Vec4::new(9.5, 10.0, 0.04, sim_time),
                                mask_params: Vec4::new(
                                    0.5,
                                    if is_steel { 0.0 } else { 2.0 },
                                    0.12,
                                    3.2,
                                ),
                                water_cfg: Vec4::new(0.95, 3.4, 0.4, 0.0),
                            },
                            Transform::from_translation(pos)
                                .with_rotation(Quat::from_rotation_y(yaw))
                                .with_scale(Vec3::splat(0.24)),
                            SotaTransientBehavior::BindSparkStreak {
                                origin: pos,
                                dir,
                                speed: 1.9,
                            },
                            sim_time,
                            0.20,
                        );
                    }
                    if is_clank {
                        push_pom_decal(
                            &mut p.state,
                            None,
                            PomDecalRecord {
                                world_pos: [pos.x, ground_y, pos.z],
                                yaw,
                                radius_m: 0.62,
                                age_sec: 0.0,
                                kind: 5, // Blade Gouge Scar
                                intensity: 0.85,
                                glow_color: [0.35, 0.35, 0.38, 0.72],
                            },
                        );
                    }
                    trigger_pooled_flash(
                        &mut p.state,
                        &mut p.flash_q,
                        pos,
                        [1.0, 0.82, 0.42],
                        44_000.0,
                        7.5,
                        0.16,
                        sim_time,
                    );
                }
                CombatVfxEventKind::WaterSlashRibbon => {
                    let core = if is_guoman {
                        Vec4::new(0.12, 0.72, 0.90, 1.0)
                    } else {
                        Vec4::new(0.20, 0.84, 0.96, 1.0)
                    };
                    spawn_masked_wpo(
                        &mut p.commands,
                        &mut p.wpo_mats,
                        &p.state,
                        p.state.crescent_mesh.clone(),
                        false,
                        WuxiaMaskedWpoParams {
                            core_hdr: core,
                            rim_color: Vec4::new(0.010, 0.016, 0.022, 0.22),
                            wpo_params: Vec4::new(8.6, 8.8, 0.21, sim_time),
                            mask_params: Vec4::new(0.5, 0.0, 0.10, 2.8),
                            water_cfg: Vec4::new(0.78, 3.4, 0.88, 0.94),
                        },
                        Transform::from_translation(pos)
                            .with_rotation(Quat::from_rotation_y(yaw))
                            .with_scale(Vec3::splat(radius)),
                        SotaTransientBehavior::WaterSlashSweep {
                            origin: pos,
                            yaw,
                            tilt: 0.26,
                            spin_rad_s: 4.6,
                            base_scale: radius,
                        },
                        sim_time,
                        0.38,
                    );
                    spawn_masked_wpo(
                        &mut p.commands,
                        &mut p.wpo_mats,
                        &p.state,
                        p.state.crescent_mesh.clone(),
                        false,
                        WuxiaMaskedWpoParams {
                            core_hdr: Vec4::new(core.x * 0.72, core.y * 0.86, core.z * 0.96, 1.0),
                            rim_color: Vec4::new(0.008, 0.012, 0.018, 0.26),
                            wpo_params: Vec4::new(10.6, 10.2, 0.24, sim_time + 0.06),
                            mask_params: Vec4::new(0.5, 0.0, 0.24, 3.4),
                            water_cfg: Vec4::new(0.86, 3.6, 0.92, 0.96),
                        },
                        Transform::from_translation(pos + Vec3::Y * 0.08)
                            .with_rotation(Quat::from_rotation_y(yaw - 0.24))
                            .with_scale(Vec3::splat(radius * 1.12)),
                        SotaTransientBehavior::WaterSlashSweep {
                            origin: pos + Vec3::Y * 0.08,
                            yaw: yaw - 0.24,
                            tilt: -0.15,
                            spin_rad_s: 4.0,
                            base_scale: radius * 1.12,
                        },
                        sim_time,
                        0.32,
                    );
                    spawn_masked_wpo(
                        &mut p.commands,
                        &mut p.wpo_mats,
                        &p.state,
                        p.state.ring_mesh.clone(),
                        false,
                        WuxiaMaskedWpoParams {
                            core_hdr: if is_guoman {
                                Vec4::new(0.12, 0.68, 0.86, 1.0)
                            } else {
                                Vec4::new(0.20, 0.80, 0.88, 1.0)
                            },
                            rim_color: Vec4::new(0.012, 0.018, 0.024, 0.18),
                            wpo_params: Vec4::new(8.2, 6.2, 0.08, sim_time),
                            mask_params: Vec4::new(0.5, 1.0, 0.08, 1.8),
                            water_cfg: Vec4::new(0.75, 3.0, 0.70, 0.74),
                        },
                        Transform::from_translation(Vec3::new(pos.x, ground_y, pos.z)),
                        SotaTransientBehavior::WaterSplashRing {
                            origin: Vec3::new(pos.x, ground_y, pos.z),
                            start_scale: 0.55,
                            end_scale: radius.clamp(1.2, 2.2),
                        },
                        sim_time,
                        0.42,
                    );
                    let apex_origin = pos + dir * 0.55;
                    if apex_origin.distance(cam_pos) > 2.40 {
                        spawn_masked_wpo(
                            &mut p.commands,
                            &mut p.wpo_mats,
                            &p.state,
                            p.state.crescent_mesh.clone(),
                            false,
                            WuxiaMaskedWpoParams {
                                core_hdr: Vec4::new(1.36, 1.52, 1.72, 1.0),
                                rim_color: Vec4::new(0.014, 0.020, 0.028, 0.12),
                                wpo_params: Vec4::new(9.2, 9.6, 0.025, sim_time),
                                mask_params: Vec4::new(0.5, 0.0, 0.20, 3.4),
                                water_cfg: Vec4::new(0.95, 3.6, 0.45, 0.35),
                            },
                            Transform::from_translation(apex_origin)
                                .with_rotation(Quat::from_rotation_y(yaw))
                                .with_scale(Vec3::splat(0.24)),
                            SotaTransientBehavior::BindSparkStreak {
                                origin: apex_origin,
                                dir,
                                speed: 1.85,
                            },
                            sim_time,
                            0.15,
                        );
                    }
                    if let Some(pulses) = p.pbd_pulses.as_deref_mut() {
                        pulses.wakes.push(GpuPbdWakeImpulse {
                            origin: pos,
                            dir,
                            radius_m: radius.clamp(1.1, 2.4),
                            strength: 1.45,
                        });
                    }
                }
                CombatVfxEventKind::FireSpellArc => {
                    spawn_masked_wpo(
                        &mut p.commands,
                        &mut p.wpo_mats,
                        &p.state,
                        p.state.crescent_mesh.clone(),
                        true,
                        WuxiaMaskedWpoParams {
                            core_hdr: if is_guoman {
                                Vec4::new(1.78, 0.44, 0.08, 1.0)
                            } else {
                                Vec4::new(1.58, 0.54, 0.14, 1.0)
                            },
                            rim_color: Vec4::new(0.03, 0.014, 0.010, 0.16),
                            wpo_params: Vec4::new(8.0, 8.6, 0.10, sim_time),
                            mask_params: Vec4::new(0.5, 2.0, 0.08, 2.6),
                            water_cfg: Vec4::new(0.4, 2.4, 0.5, 0.0),
                        },
                        Transform::from_translation(pos),
                        SotaTransientBehavior::FireOrbitalArc {
                            center: pos,
                            orbit_yaw: yaw,
                            tilt_x: 0.22,
                            tilt_z: -0.16,
                            spin_rad_s: 6.4,
                            radius_scale: radius.clamp(1.0, 2.2),
                        },
                        sim_time,
                        0.52,
                    );
                }
                CombatVfxEventKind::PyroDetonation => {
                    spawn_6way_volume(
                        &mut p.commands,
                        &mut p.pyro_mats,
                        &p.state,
                        Elemental6WayKind::Pyro,
                        is_guoman,
                        is_indoors,
                        cam_pos,
                        pos + Vec3::Y * 0.75,
                        0.90,
                        radius.clamp(1.6, 2.8),
                        0.85,
                        sim_time,
                        0.82,
                    );
                    push_pom_decal(
                        &mut p.state,
                        None,
                        PomDecalRecord {
                            world_pos: [pos.x, ground_y, pos.z],
                            yaw,
                            radius_m: radius.clamp(0.75, 1.38),
                            age_sec: 0.0,
                            kind: 1,
                            intensity: 0.84,
                            glow_color: [1.28, 0.44, 0.15, 0.82],
                        },
                    );
                    trigger_pooled_flash(
                        &mut p.state,
                        &mut p.flash_q,
                        pos + Vec3::Y * 1.2,
                        [1.0, 0.48, 0.14],
                        88_000.0,
                        12.0,
                        0.34,
                        sim_time,
                    );
                    if let Some(pulses) = p.pbd_pulses.as_deref_mut() {
                        pulses.shockwaves.push(GpuPbdShockwaveImpulse {
                            origin: pos,
                            strength: 1.7,
                        });
                    }
                    p.state.arc_burst_until_s = sim_time + 1.05;
                    p.state.arc_burst_kind = ElementalCrawlKind::Ember;
                }
                CombatVfxEventKind::LightningCrawl | CombatVfxEventKind::VectorHeatArcBurst => {
                    p.state.arc_burst_until_s = sim_time + 1.35;
                    p.state.arc_burst_kind = ElementalCrawlKind::Lightning;
                    push_pom_decal(
                        &mut p.state,
                        None,
                        PomDecalRecord {
                            world_pos: [pos.x, ground_y, pos.z],
                            yaw,
                            radius_m: if is_indoors {
                                radius.clamp(0.75, 1.18)
                            } else {
                                radius.clamp(1.0, 1.90)
                            },
                            age_sec: 0.0,
                            kind: 0,
                            intensity: 0.98,
                            glow_color: [0.42, 0.88, 2.15, 1.05],
                        },
                    );
                }
                CombatVfxEventKind::FrostCrawl => {
                    p.state.arc_burst_until_s = sim_time + 1.25;
                    p.state.arc_burst_kind = ElementalCrawlKind::Frost;
                    spawn_6way_volume(
                        &mut p.commands,
                        &mut p.pyro_mats,
                        &p.state,
                        Elemental6WayKind::FrostVapor,
                        is_guoman,
                        is_indoors,
                        cam_pos,
                        pos + Vec3::Y * 0.55,
                        0.75,
                        radius.clamp(1.2, 2.2),
                        0.22,
                        sim_time,
                        0.72,
                    );
                }
                CombatVfxEventKind::WetBloodSplatter => {
                    push_pom_decal(
                        &mut p.state,
                        None,
                        PomDecalRecord {
                            world_pos: [pos.x, ground_y, pos.z],
                            yaw,
                            radius_m: radius.clamp(0.75, 1.45),
                            age_sec: 0.0,
                            kind: 2, // Coagulated glossy wet arterial blood
                            intensity: 0.94,
                            glow_color: [0.16, 0.01, 0.01, 0.85],
                        },
                    );
                }
                CombatVfxEventKind::InkSplashDecal | CombatVfxEventKind::DecalBatchImpact => {
                    push_pom_decal(
                        &mut p.state,
                        None,
                        PomDecalRecord {
                            world_pos: [pos.x, ground_y, pos.z],
                            yaw,
                            radius_m: radius.clamp(0.85, 1.75),
                            age_sec: 0.0,
                            kind: 5,
                            intensity: 0.88,
                            glow_color: [0.22, 0.24, 0.28, 0.85],
                        },
                    );
                }
                CombatVfxEventKind::WineJarShatter
                | CombatVfxEventKind::PropShatterWood
                | CombatVfxEventKind::PropShatterCeramic
                | CombatVfxEventKind::PropShatterStone
                | CombatVfxEventKind::PropShatterMetal
                | CombatVfxEventKind::PropShatterBamboo => {
                    // Indoors: keep banquet/tea dish tables intact visually so static bowls never hover!
                    if is_indoors
                        && matches!(
                            ev.prop_kind,
                            DestructiblePropKind::BanquetTable | DestructiblePropKind::TeaTable
                        )
                    {
                        continue;
                    }
                    let arch = DebrisShardArchetype::from_destructible_kind(ev.prop_kind);
                    let (shard_cnt, shard_sc, shard_life) = if is_indoors {
                        (6usize, 0.48_f32, 150u16)
                    } else {
                        (14usize, 0.78_f32, 320u16)
                    };
                    p.state.debris_solver.emit_burst_scaled(
                        pos,
                        dir,
                        ground_y,
                        arch,
                        shard_cnt,
                        (ev.tick as u32).wrapping_mul(131),
                        shard_sc,
                        shard_life,
                    );
                    p.state.debris_needs_upload = true;
                    spawn_6way_volume(
                        &mut p.commands,
                        &mut p.pyro_mats,
                        &p.state,
                        Elemental6WayKind::InkDust,
                        is_guoman,
                        is_indoors,
                        cam_pos,
                        pos + Vec3::Y * 0.42,
                        0.38,
                        0.96,
                        0.38,
                        sim_time,
                        0.46,
                    );
                    if matches!(
                        ev.prop_kind,
                        DestructiblePropKind::WineJar | DestructiblePropKind::WineVat
                    ) {
                        push_pom_decal(
                            &mut p.state,
                            None,
                            PomDecalRecord {
                                world_pos: [pos.x, ground_y, pos.z],
                                yaw,
                                radius_m: 1.25,
                                age_sec: 0.0,
                                kind: 3, // Spilled Northern Song wine pool
                                intensity: 0.92,
                                glow_color: [0.18, 0.06, 0.01, 0.85],
                            },
                        );
                    }
                }
                CombatVfxEventKind::ClothWakeGust => {
                    if let Some(pulses) = p.pbd_pulses.as_deref_mut() {
                        pulses.wakes.push(GpuPbdWakeImpulse {
                            origin: pos,
                            dir,
                            radius_m: radius.clamp(1.1, 2.4),
                            strength: 1.25,
                        });
                    }
                }
                CombatVfxEventKind::ChladniResonancePulse => {
                    if let Some(pulses) = p.pbd_pulses.as_deref_mut() {
                        pulses.chladni_pulse = pulses.chladni_pulse.max(1.45);
                    }
                }
                CombatVfxEventKind::GpuPbdShockwave | CombatVfxEventKind::StairShoveImpact => {
                    if let Some(pulses) = p.pbd_pulses.as_deref_mut() {
                        pulses.shockwaves.push(GpuPbdShockwaveImpulse {
                            origin: pos,
                            strength: 1.55,
                        });
                    }
                }
            }
        }

        // Spawn Pivot+Quat RBD VAT 3.0 shatter entities for Wave `U2` `SimDestructibleBreakEvent`s
        let max_vat_live = if is_indoors {
            1usize
        } else {
            MAX_ACTIVE_RBD_VAT_ENTITIES.min(3)
        };
        for brk in sim.destructible_break_events() {
            if prev_tick.is_some_and(|prev| brk.tick <= prev)
                || p.state.spawned_vat_prop_ids.contains_key(&brk.prop_id)
            {
                continue;
            }
            // Indoors: restrict RBD VAT shatters to wine jars, wooden stools/benches, screens & doors
            // (never shatter banquet/tea dish tables so static food bowls never float over broken legs!).
            if is_indoors
                && matches!(
                    brk.kind,
                    DestructiblePropKind::BanquetTable | DestructiblePropKind::TeaTable
                )
            {
                continue;
            }
            if p.state.spawned_vat_prop_ids.len() >= max_vat_live {
                continue;
            }
            let pos = Vec3::new(m(brk.pos_mm[0]), m(brk.pos_mm[1]), m(brk.pos_mm[2]));
            if pos.distance(cam_pos) < 2.85 {
                continue;
            }
            let arch = &p.state.rbd_archetypes[destructible_kind_index(brk.kind)];
            let dir = Vec3::new(
                brk.shatter_dir_q16[0] as f32 / 65_536.0,
                brk.shatter_dir_q16[1] as f32 / 65_536.0,
                brk.shatter_dir_q16[2] as f32 / 65_536.0,
            )
            .normalize_or(Vec3::X);
            let yaw = (-dir.z).atan2(dir.x);
            let mat_handle = p.vat_mats.add(RbdVatMaterial {
                vat: RbdVatParams {
                    playback: Vec4::new(
                        0.0,
                        arch.piece_count as f32,
                        arch.frame_count as f32,
                        sim_time,
                    ),
                    exterior_pbr: rbd_vat_weathering_tint(brk.kind),
                    interior_pbr: Vec4::new(0.11, 0.068, 0.042, 0.90),
                    cfg: Vec4::new(
                        arch.tex_width as f32,
                        0.0,
                        if matches!(
                            brk.kind,
                            DestructiblePropKind::BronzeBrazier
                                | DestructiblePropKind::BronzeBellStand
                        ) {
                            0.62
                        } else {
                            0.04
                        },
                        if arch.uses_vertex_color { 1.0 } else { 0.0 },
                    ),
                },
                vat_pos_tex: arch.pos_tex.clone(),
                vat_rot_tex: arch.rot_tex.clone(),
            });
            let vat_scale = if is_indoors { 0.58 } else { 0.74 };
            let ent = p
                .commands
                .spawn((
                    Mesh3d(arch.mesh.clone()),
                    MeshMaterial3d(mat_handle.clone()),
                    Transform::from_translation(pos)
                        .with_rotation(Quat::from_rotation_y(yaw))
                        .with_scale(Vec3::splat(vat_scale)),
                    Visibility::Visible,
                    SotaSpawnedRbdVat {
                        break_tick: brk.tick,
                        frame_count: arch.frame_count,
                        origin: pos,
                        is_indoors,
                        mat_handle,
                    },
                ))
                .id();
            p.state.spawned_vat_prop_ids.insert(brk.prop_id, ent);

            let ground_y = m(sim
                .scene
                .terrain_height_at(brk.pos_mm[0], brk.pos_mm[2], brk.pos_mm[1] + 1_200)
                .0);
            let (shard_cnt, shard_sc, shard_life) = if is_indoors {
                (6usize, 0.48_f32, 150u16)
            } else {
                (14usize, 0.78_f32, 320u16)
            };
            p.state.debris_solver.emit_burst_scaled(
                pos,
                dir,
                ground_y,
                DebrisShardArchetype::from_destructible_kind(brk.kind),
                shard_cnt,
                (brk.tick as u32).wrapping_add(u32::from(brk.prop_id) * 53),
                shard_sc,
                shard_life,
            );
            p.state.debris_needs_upload = true;
        }
    }

    // 3. Mirror `sim.decals` & active `sim.substance_pools` into the 1-draw `ShaderBuffer` POM decal batch
    for dec in &sim.decals {
        if p.state.pom_sim_id_to_slot.contains_key(&dec.id) {
            continue;
        }
        let (kind, glow) = match dec.kind {
            DecalKind::ThunderSeal => (0u32, [0.42, 0.88, 2.15, 1.0]),
            DecalKind::ScorchMark => (1u32, [1.28, 0.44, 0.15, 0.82]),
            DecalKind::WineSpill => (3u32, [0.18, 0.06, 0.01, 0.85]),
            DecalKind::FrostCrust => (4u32, [0.28, 0.68, 1.18, 0.90]),
            DecalKind::InkSlash | DecalKind::SnareWeb | DecalKind::WoodDust => {
                (5u32, [0.24, 0.26, 0.30, 0.78])
            }
        };
        let yaw = -(f32::from(dec.yaw_u16) / 65_536.0) * TAU;
        push_pom_decal(
            &mut p.state,
            Some(dec.id),
            PomDecalRecord {
                world_pos: [m(dec.x_mm), m(dec.y_mm), m(dec.z_mm)],
                yaw,
                radius_m: if is_indoors {
                    m(dec.radius_mm).clamp(0.42, 1.18)
                } else {
                    m(dec.radius_mm).clamp(0.45, 1.90)
                },
                age_sec: 0.0,
                kind,
                intensity: 0.94,
                glow_color: glow,
            },
        );
    }
    if sim.combat_physics_v2_enabled {
        for pool in &sim.substance_pools {
            let pool_key = 0x8000_0000u32 | (pool.id & 0x7FFF_FFFFu32);
            if p.state.pom_sim_id_to_slot.contains_key(&pool_key) {
                continue;
            }
            let (kind, glow) = match pool.kind {
                jianghu_sim::SubstancePoolKind::FireSea
                | jianghu_sim::SubstancePoolKind::CharcoalEmbers => {
                    (1u32, [1.22, 0.42, 0.14, 0.78])
                }
                jianghu_sim::SubstancePoolKind::IceSheet => (4u32, [0.28, 0.70, 1.22, 0.88]),
                jianghu_sim::SubstancePoolKind::ElectrifiedWater => {
                    (0u32, [0.42, 0.88, 2.15, 0.95])
                }
                jianghu_sim::SubstancePoolKind::Alcohol
                | jianghu_sim::SubstancePoolKind::Water
                | jianghu_sim::SubstancePoolKind::LampOil => (3u32, [0.18, 0.06, 0.01, 0.80]),
                jianghu_sim::SubstancePoolKind::HerbalMist
                | jianghu_sim::SubstancePoolKind::SteamCloud => continue,
            };
            push_pom_decal(
                &mut p.state,
                Some(pool_key),
                PomDecalRecord {
                    world_pos: [m(pool.x_mm), m(pool.y_mm.max(0)), m(pool.z_mm)],
                    yaw: (pool.id as f32) * 1.17,
                    radius_m: if is_indoors {
                        m(pool.radius_mm).clamp(0.58, 1.12)
                    } else {
                        m(pool.radius_mm).clamp(0.65, 1.30)
                    },
                    age_sec: 0.0,
                    kind,
                    intensity: 0.82,
                    glow_color: glow,
                },
            );
        }
    }

    // Mirror newly activated legacy `sim.debris` into AVX2 XPBD sculpted shards (replaces cube `DebrisSlot`!)
    if p.state
        .last_consumed_debris_tick
        .is_none_or(|prev| sim.tick > prev)
    {
        p.state.last_consumed_debris_tick = Some(sim.tick);
        if p.state.last_sim_debris_active.len() != sim.debris.len() {
            p.state
                .last_sim_debris_active
                .resize(sim.debris.len(), false);
        }
        let mut emitted = 0usize;
        let max_emit = if is_indoors { 4usize } else { 14usize };
        let (shard_sc, shard_life) = if is_indoors {
            (0.48_f32, 150u16)
        } else {
            (0.76_f32, 300u16)
        };
        for (i, d) in sim.debris.iter().enumerate() {
            let was_active = p.state.last_sim_debris_active[i];
            p.state.last_sim_debris_active[i] = d.active;
            if d.active && !was_active && emitted < max_emit {
                let ground_y = m(sim
                    .scene
                    .terrain_height_at(d.x_mm, d.z_mm, d.y_mm + 1_200)
                    .0);
                let origin = Vec3::new(m(d.x_mm), m(d.y_mm), m(d.z_mm));
                let vel = Vec3::new(m(d.vx_mm), m(d.vy_mm), m(d.vz_mm));
                p.state.debris_solver.emit_burst_scaled(
                    origin,
                    vel,
                    ground_y,
                    DebrisShardArchetype::from_prop_material(d.material),
                    if is_indoors { 1 } else { 2 },
                    (sim.tick as u32).wrapping_add(i as u32 * 37),
                    shard_sc,
                    shard_life,
                );
                p.state.debris_needs_upload = true;
                emitted += 1;
            }
        }
    }

    // 4. Tick & prune transient Masked WPO entities (enforcing `MAX_CONCURRENT_TRANSIENT_WPO = 20`)
    let mut active_wpo: Vec<(f32, Entity)> = Vec::new();
    for (ent, wpo, mut tf) in &mut p.wpo_q {
        let age = sim_time - wpo.spawn_time_s;
        if age < 0.0 || age >= wpo.lifetime_s {
            p.commands.entity(ent).try_despawn();
            continue;
        }
        active_wpo.push((wpo.spawn_time_s, ent));
        let u = (age / wpo.lifetime_s).clamp(0.0, 1.0);
        if let Some(mut mat) = p.wpo_mats.get_mut(&wpo.mat_handle) {
            mat.fx.wpo_params.w = sim_time;
            mat.fx.mask_params.z = (u * u * 0.90).clamp(0.04, 0.94);
        }
        match wpo.behavior {
            SotaTransientBehavior::WaterSlashSweep {
                origin,
                yaw,
                tilt,
                spin_rad_s,
                base_scale,
            } => {
                let s = base_scale * (0.78 + 0.42 * (1.0 - (1.0 - u).powi(3)));
                tf.translation = origin;
                tf.rotation =
                    Quat::from_rotation_y(yaw + age * spin_rad_s) * Quat::from_rotation_z(tilt);
                tf.scale = Vec3::new(s, s * (1.0 - u * 0.35), s);
            }
            SotaTransientBehavior::WaterSplashRing {
                origin,
                start_scale,
                end_scale,
            } => {
                let s = start_scale + (end_scale - start_scale) * (1.0 - (1.0 - u).powi(2));
                tf.translation = origin;
                tf.scale = Vec3::new(s, (1.0 - u * 0.45).max(0.25), s);
            }
            SotaTransientBehavior::FireOrbitalArc {
                center,
                orbit_yaw,
                tilt_x,
                tilt_z,
                spin_rad_s,
                radius_scale,
            } => {
                tf.translation = center + Vec3::Y * (u * 0.35);
                tf.rotation = Quat::from_rotation_y(orbit_yaw + age * spin_rad_s)
                    * Quat::from_euler(EulerRot::XYZ, tilt_x, 0.0, tilt_z);
                tf.scale = Vec3::splat(radius_scale * (0.85 + 0.35 * u));
            }
            SotaTransientBehavior::BindSparkStreak { origin, dir, speed } => {
                let world_pos = origin + dir * (age * speed.min(2.0));
                tf.translation = world_pos;
                // Smoothly scale/cull near-camera spark streaks (`<= 2.4 m` -> `0.0`) so zero arcs clip the lens indoors!
                let cam_dist = world_pos.distance(cam_pos);
                let cam_atten = ((cam_dist - 2.40) / 0.45).clamp(0.0, 1.0);
                let base_s = (0.26 - u * 0.16).max(0.08) * cam_atten;
                tf.scale = if base_s <= 0.001 {
                    Vec3::ZERO
                } else {
                    Vec3::splat(base_s)
                };
            }
        }
    }
    if active_wpo.len() > MAX_CONCURRENT_TRANSIENT_WPO {
        active_wpo.sort_by(|a, b| a.0.total_cmp(&b.0));
        let excess = active_wpo.len() - MAX_CONCURRENT_TRANSIENT_WPO;
        for &(_, ent) in &active_wpo[..excess] {
            p.commands.entity(ent).try_despawn();
        }
    }

    // 5. Tick 4-atlas 6-way optical-flow volumes + face camera + feed 2 pooled flash lights
    let mut active_lights: [(Vec3, Vec3, f32); MAX_POOLED_FLASH_LIGHTS] =
        [(Vec3::ZERO, Vec3::ZERO, 0.0); MAX_POOLED_FLASH_LIGHTS];
    let mut pooled_flash_active = 0u32;
    for (mut fl, mut light, mut tf) in &mut p.flash_q {
        if !fl.active {
            continue;
        }
        let age = sim_time - fl.spawn_time_s;
        if age < 0.0 || age >= fl.lifetime_s {
            fl.active = false;
            light.intensity = 0.0;
            tf.translation = Vec3::new(0.0, -200.0, 0.0);
        } else {
            let env = (1.0 - age / fl.lifetime_s).powi(2);
            light.intensity = fl.peak_intensity * env;
            let lin = light.color.to_linear();
            active_lights[fl.slot_idx % MAX_POOLED_FLASH_LIGHTS] = (
                tf.translation,
                Vec3::new(lin.red, lin.green, lin.blue) * (1.8 * env),
                1.0 / light.range.max(1.0),
            );
            pooled_flash_active += 1;
        }
    }

    let mut active_pyro: Vec<(f32, Entity)> = Vec::new();
    for (ent, burst, mut tf) in &mut p.pyro_q {
        let age = sim_time - burst.spawn_time_s;
        if age < 0.0 || age >= burst.lifetime_s {
            p.commands.entity(ent).try_despawn();
            continue;
        }
        active_pyro.push((burst.spawn_time_s, ent));
        let u = (age / burst.lifetime_s).clamp(0.0, 1.0);
        let s =
            burst.start_scale + (burst.end_scale - burst.start_scale) * (1.0 - (1.0 - u).powi(2));
        tf.translation = burst.origin + Vec3::Y * (age * burst.rise_m_s);
        tf.look_at(cam_pos, Vec3::Y);
        let cam_dist = tf.translation.distance(cam_pos);
        let indoor_now = burst.is_indoors || is_indoors;
        let near_cam_fade = if indoor_now {
            // Indoors: smoothly dissolve `cam_dist < 3.0 m` all the way to `0.0` (zero `NEAR_CAMERA_OCCLUSION`!)
            ((3.00 - cam_dist) / 0.75).clamp(0.0, 1.0)
        } else {
            ((2.25 - cam_dist) / 1.15).clamp(0.0, 1.0) * 0.85
        };
        tf.scale = if indoor_now && cam_dist <= 2.35 {
            Vec3::ZERO
        } else {
            Vec3::splat(s)
        };
        let age_fade = ((u - 0.66) / 0.34).clamp(0.0, 1.0);
        if let Some(mut mat) = p.pyro_mats.get_mut(&burst.mat_handle) {
            mat.pyro.anim.x = (u * (burst.frame_count - 1.0)).clamp(0.0, burst.frame_count - 1.0);
            mat.pyro.anim.w = sim_time;
            mat.pyro.volume_cfg.z = age_fade.max(near_cam_fade);
            let (l0p, l0c, l0r) = active_lights[0];
            let (l1p, l1c, l1r) = active_lights[1];
            mat.pyro.local_light_0_pos = l0p.extend(l0r);
            mat.pyro.local_light_0_col = l0c.extend(1.0);
            mat.pyro.local_light_1_pos = l1p.extend(l1r);
            mat.pyro.local_light_1_col = l1c.extend(1.0);
        }
    }
    if active_pyro.len() > MAX_CONCURRENT_PYRO_6WAY {
        active_pyro.sort_by(|a, b| a.0.total_cmp(&b.0));
        let excess = active_pyro.len() - MAX_CONCURRENT_PYRO_6WAY;
        for &(_, ent) in &active_pyro[..excess] {
            p.commands.entity(ent).try_despawn();
        }
    }

    // 6. Advance RBD VAT 3.0 playback strictly on `sim.tick` (tight indoor cap + near-camera cull!)
    let mut rbd_vat_active = 0u32;
    for (ent, vat) in &p.vat_q {
        let elapsed_ticks = sim.tick.saturating_sub(vat.break_tick);
        let indoor_vat = vat.is_indoors || is_indoors;
        let max_hold = if indoor_vat { 48u64 } else { 150u64 };
        let stale_across_room = is_indoors && !vat.is_indoors;
        let too_close_indoor = indoor_vat && vat.origin.distance(cam_pos) < 2.80;
        if elapsed_ticks > u64::from(vat.frame_count) + max_hold
            || stale_across_room
            || too_close_indoor
        {
            p.commands.entity(ent).try_despawn();
            p.state.spawned_vat_prop_ids.retain(|_, v| *v != ent);
            continue;
        }
        rbd_vat_active += 1;
        let frame_f = (elapsed_ticks as f32).min((vat.frame_count.saturating_sub(1)) as f32);
        let prog = (frame_f / (vat.frame_count.max(1) as f32)).clamp(0.0, 1.0);
        if let Some(mut mat) = p.vat_mats.get_mut(&vat.mat_handle) {
            mat.vat.playback.x = frame_f;
            mat.vat.playback.w = sim_time;
            mat.vat.cfg.y = prog;
        }
    }

    // 7. Upload POM Decal `ShaderBuffer` only when mutated + sync sun direction
    let sun_dir = p
        .sun_q
        .iter()
        .next()
        .map(|gt| (-gt.forward().as_vec3()).normalize_or(Vec3::new(-0.42, 0.78, 0.46)))
        .unwrap_or_else(|| Vec3::new(-0.42, 0.78, 0.46).normalize());
    if let Some(mut mat) = p.pom_mats.get_mut(&p.state.pom_decal_mat) {
        mat.cfg.params.x = sim_time;
        mat.cfg.sun_and_wet = sun_dir.extend(1.0);
    }
    if p.state.pom_dirty {
        if let Some(mut buf) = p.buffers.get_mut(&p.state.pom_decal_buffer) {
            let bytes = pack_pom_decals_bytes(&p.state.pom_records);
            buf.clear();
            buf.extend_from_slice(&bytes);
        }
        p.state.pom_dirty = false;
    }

    // 8. Step AVX2 XPBD sculpted debris (`0.0 us` upload when settled; near-camera `< 2.8 m` shard cull!)
    let t0_debris = Instant::now();
    if p.state.debris_solver.tick_settled_expiration() {
        p.state.debris_needs_upload = true;
    }
    if p.state.debris_solver.has_awake() {
        p.state.debris_solver.step(1.0 / 60.0);
        p.state.debris_needs_upload = true;
    }
    if is_indoors && p.state.debris_solver.active_visible_count() > 0 {
        p.state.debris_needs_upload = true;
    }
    if p.state.debris_needs_upload {
        if let Some(mut mesh) = p.meshes.get_mut(&p.state.debris_mesh) {
            update_batched_debris_mesh(
                &mut mesh,
                &p.state.debris_solver,
                &p.state.debris_templates,
                cam_pos,
                2.80,
            );
        }
        p.state.debris_needs_upload = false;
    }
    let debris_us = t0_debris.elapsed().as_secs_f32() * 1_000_000.0;

    // 9. Step Vector-Heat crawling elemental arcs (`< 0.08 ms` CPU, `0` crease stalls)
    let t0_arcs = Instant::now();
    let hero_pos = Vec3::new(
        m(sim.player.x_mm),
        m(sim.player.elevation_mm),
        m(sim.player.z_mm),
    );
    let hero_yaw = -(f32::from(sim.player.yaw_u16) / 65_536.0) * TAU;
    let phys_snap = sim.combat_physics_snapshot();
    let second_pos = phys_snap
        .duelists
        .iter()
        .find(|d| d.active && d.agent_idx != -1)
        .map(|d| Vec3::new(m(d.pos_mm[0]), m(d.pos_mm[1]), m(d.pos_mm[2])))
        .unwrap_or(hero_pos);
    let second_yaw = phys_snap
        .duelists
        .iter()
        .find(|d| d.active && d.agent_idx != -1)
        .map(|d| d.facing_yaw_mrad as f32 * 0.001)
        .unwrap_or(hero_yaw);

    let arcs_visible = sim_time <= p.state.arc_burst_until_s
        || sim.player.ultimate_iframe_ticks > 0
        || phys_snap.bind_active;

    let mut stalls = 0u32;
    {
        let st = &mut *p.state;
        for w in &mut st.arc_walkers {
            let (graph, apos, ayaw) = if w.actor_slot == 0 {
                (&st.hm08_flow, hero_pos, hero_yaw)
            } else {
                (&st.citizen72_flow, second_pos, second_yaw)
            };
            step_surface_walker(w, graph, apos, ayaw, 1.0 / 60.0);
            if w.stalled {
                stalls += 1;
            }
        }
        if arcs_visible {
            for t in 0..VISIBLE_ARC_TRAILS {
                let w_pos =
                    st.arc_walkers[t * (SURFACE_ARC_WALKER_COUNT / VISIBLE_ARC_TRAILS)].world_pos;
                if !st.arc_seeded[t] || st.arc_trails[t][0].distance_squared(w_pos) > 4.0 {
                    st.arc_trails[t] = [w_pos; TRAIL_KNOTS];
                    st.arc_seeded[t] = true;
                } else {
                    for k in (1..TRAIL_KNOTS).rev() {
                        st.arc_trails[t][k] = st.arc_trails[t][k - 1];
                    }
                    st.arc_trails[t][0] = w_pos;
                }
            }
        }
    }
    if let Some(mut mat) = p.wpo_mats.get_mut(&p.state.arc_mat) {
        mat.fx.wpo_params.w = sim_time;
        // Smooth 0.35 s temporal decay prevents abrupt single-frame arc pop inside moving burst triples
        let rem_s = p.state.arc_burst_until_s - sim_time;
        let arc_erosion =
            if sim.player.ultimate_iframe_ticks > 0 || phys_snap.bind_active || rem_s > 0.35 {
                0.14
            } else if rem_s > 0.0 {
                0.14 + (1.0 - rem_s / 0.35) * 0.85
            } else {
                0.99
            };
        mat.fx.mask_params.z = arc_erosion;
        mat.fx.core_hdr = match p.state.arc_burst_kind {
            ElementalCrawlKind::Lightning => Vec4::new(0.42, 0.96, 2.35, 1.0),
            ElementalCrawlKind::Frost => Vec4::new(0.32, 0.92, 1.85, 1.0),
            ElementalCrawlKind::Ember => Vec4::new(1.85, 0.56, 0.14, 1.0),
            ElementalCrawlKind::Qi => Vec4::new(0.24, 1.45, 1.15, 1.0),
        };
    }
    if arcs_visible && let Some(mut mesh) = p.meshes.get_mut(&p.state.arc_mesh) {
        let mut pos_buf = Vec::with_capacity(VISIBLE_ARC_TRAILS * TRAIL_KNOTS * 2);
        for t in 0..VISIBLE_ARC_TRAILS {
            let knots = &p.state.arc_trails[t];
            for k in 0..TRAIL_KNOTS {
                let cur = knots[k];
                let next = knots[(k + 1).min(TRAIL_KNOTS - 1)];
                let prev = knots[k.saturating_sub(1)];
                let tangent = (next - prev).normalize_or(Vec3::Y);
                let to_cam = (cam_pos - cur).normalize_or(Vec3::Z);
                let side = tangent.cross(to_cam).normalize_or(Vec3::X);
                let u = k as f32 / (TRAIL_KNOTS - 1) as f32;
                let half_w = 0.022 * (1.0 - u * 0.65);
                pos_buf.push((cur - side * half_w).to_array());
                pos_buf.push((cur + side * half_w).to_array());
            }
        }
        if let Some(VertexAttributeValues::Float32x3(dst)) =
            mesh.attribute_mut(Mesh::ATTRIBUTE_POSITION)
            && dst.len() == pos_buf.len()
        {
            dst.copy_from_slice(&pos_buf);
        }
    }
    let arc_us = t0_arcs.elapsed().as_secs_f32() * 1_000_000.0;

    // 10. Publish live Wave `U4` telemetry
    let pom_active = p
        .state
        .pom_records
        .iter()
        .filter(|r| r.radius_m > 0.001)
        .count() as u32;
    p.telemetry.masked_wpo_active = active_wpo.len().min(MAX_CONCURRENT_TRANSIENT_WPO) as u32;
    p.telemetry.pyro_6way_active = active_pyro.len().min(MAX_CONCURRENT_PYRO_6WAY) as u32;
    p.telemetry.pom_decals_active = pom_active;
    p.telemetry.decal_debris_draw_calls = SOTA_DECAL_DEBRIS_DRAW_CALLS;
    p.telemetry.rbd_vat_active = rbd_vat_active;
    p.telemetry.debris_shards_active = p.state.debris_solver.active_visible_count();
    p.telemetry.debris_xpbd_cpu_us = debris_us;
    p.telemetry.surface_arc_cpu_us = arc_us;
    p.telemetry.surface_arc_stalls = stalls;
    p.telemetry.pooled_flash_lights_active = pooled_flash_active;
    p.telemetry.vfx_vram_mib = p.state.vfx_vram_mib;
    p.telemetry.rbd_vat_vram_mib = p.state.rbd_vat_vram_mib;
    p.telemetry.pyro_atlases_loaded = p.state.pyro_atlases_loaded;
    p.telemetry.rbd_vat_archetypes_loaded = p.state.rbd_vat_archetypes_loaded;
}

/// Production Wave `U4` VFX plugin mounting Masked WPO, 4-atlas 6-way optical-flow Pyro,
/// single-draw `ShaderBuffer` POM decals, 11-prop RBD VAT 3.0, AVX2 XPBD sculpted debris,
/// and Vector-Heat crawling elemental arcs.
#[derive(Default)]
pub struct SotaVfxClientPlugin;

impl Plugin for SotaVfxClientPlugin {
    fn build(&self, app: &mut App) {
        if !app.world().contains_resource::<Assets<ShaderBuffer>>() {
            app.init_asset::<ShaderBuffer>();
        }
        app.init_resource::<SotaVfxTelemetry>()
            .init_resource::<SotaVfxBridge>()
            .add_plugins((
                MaterialPlugin::<WuxiaMaskedWpoMaterial>::default(),
                MaterialPlugin::<WuxiaPyro6WayMaterial>::default(),
                MaterialPlugin::<ground_fire::GroundFire>::default(),
                MaterialPlugin::<WuxiaPomDecalMaterial>::default(),
                MaterialPlugin::<RbdVatMaterial>::default(),
            ))
            .add_systems(Startup, setup_sota_vfx)
            .add_systems(
                Update,
                (
                    sync_sota_vfx_and_combat.before(crate::gpu_pbd_client::ApplyGrainImpulses),
                    ground_fire::sync,
                )
                    .after(crate::vfx::drain_and_spawn_vfx),
            );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn u4_pom_decal_buffer_packs_220_slots_cleanly() {
        let mut records = vec![PomDecalRecord::default(); MAX_POM_DECALS];
        records[0] = PomDecalRecord {
            world_pos: [1.5, 0.02, -2.5],
            yaw: 0.75,
            radius_m: 1.4,
            age_sec: 0.2,
            kind: 2,
            intensity: 0.95,
            glow_color: [0.15, 0.01, 0.01, 1.0],
        };
        let bytes = pack_pom_decals_bytes(&records);
        assert_eq!(bytes.len(), MAX_POM_DECALS * 48);
        assert_eq!(SOTA_DECAL_DEBRIS_DRAW_CALLS, 2);
    }

    #[test]
    fn u4_avx2_xpbd_debris_steps_deterministically_with_zero_floor_tunnels() {
        let mut s1 = ClientXpbdDebrisSolver::new(LIVE_DEBRIS_SHARD_COUNT);
        let mut s2 = ClientXpbdDebrisSolver::new(LIVE_DEBRIS_SHARD_COUNT);
        for s in [&mut s1, &mut s2] {
            for a in 0..DEBRIS_ARCHETYPE_COUNT {
                s.emit_burst(
                    Vec3::new(0.0, 0.85, 0.0),
                    Vec3::new(1.0, 0.4, 0.2),
                    0.0,
                    DebrisShardArchetype::from_u8(a as u8),
                    16,
                    100 + a as u32 * 17,
                );
            }
        }
        for _ in 0..120 {
            s1.step(1.0 / 60.0);
            s2.step(1.0 / 60.0);
        }
        assert_eq!(s1.px, s2.px);
        assert_eq!(s1.py, s2.py);
        assert_eq!(s1.pz, s2.pz);
        assert_eq!(s1.floor_tunnels, 0);
        assert!(
            !s1.has_awake(),
            "all XPBD debris shards must sleep cleanly after 120 ticks"
        );
    }

    #[test]
    fn u4_vector_heat_crawling_arcs_zero_stalls_over_1000_frames() {
        let graph = build_procedural_surface_flow_graph();
        let mut walkers = spawn_surface_walkers(graph.nodes.len(), graph.nodes.len());
        let mut max_stalls = 0u32;
        for _ in 0..1_000 {
            let mut stalls = 0u32;
            for w in &mut walkers {
                step_surface_walker(w, &graph, Vec3::ZERO, 0.0, 1.0 / 60.0);
                if w.stalled {
                    stalls += 1;
                }
            }
            max_stalls = max_stalls.max(stalls);
        }
        assert_eq!(max_stalls, 0, "Vector-Heat arcs must have 0 crease stalls");
    }

    #[test]
    fn u4_rbd_vat_covers_all_11_destructible_prop_kinds() {
        assert_eq!(ALL_RBD_VAT_KINDS.len(), 11);
        for (idx, &kind) in ALL_RBD_VAT_KINDS.iter().enumerate() {
            assert_eq!(destructible_kind_index(kind), idx);
            assert!(!destructible_kind_stem(kind).is_empty());
        }
    }
}
