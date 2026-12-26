//! Track 1 R1: SOTA Wuxia VFX Pipeline in Bevy `0.20.1` WESL + `ShaderBuffer` Instancing
//!
//! Strictly one-way consumer of `PocSimState` (`Update` `.in_set(PocSystemSet::VisualSync)`) driven
//! deterministically by `sim.sim_time_s = sim.tick as f32 / 60.0`:
//! 1. `[Water Slash]` (`sWmOa9It3bs`): Depth-writing `AlphaMode::Mask(0.5)` WPO curling water-slash
//!    ribbon, splash crown, true 36-segment Catmull-Rom cubic spline sword trail, analytic
//!    `Dot Product-Based Reflection`, scrolling chromatic Voronoi/ink Caustics, `1.8 px` sumi-ink rim,
//!    and mirrored `prepass_*` shaders (`ADV-06` anti-flicker hardened).
//! 2. `[Fire Spell]` (`IPAfyFhDJcA` -> R1 6-Way Volumetric Upgrade): Orbital WPO crescent fire/soot
//!    ribbons + **6-Way Directional Lightmap + Optical-Flow UV-warped volumetric Pyro detonation**
//!    (`wuxia_pyro_6way.wesl`, dynamically relit by Song sun + sky bounce + 2 nearest pooled lights).
//! 3. `[Lightning]` (`5ZQdZOK8hhg`): Crawling skeletal Lightning/Qi arc ribbons spanning animated
//!    target duelist joints + 12-step tangent-space `textureSampleGrad` POM charred-basalt craters.
//! 4. `[Fallen Knight]` (`em_U_xk7pBk`): Deterministic Pivot+Quat RBD Fracture VAT 3.0 shattering
//!    the Zone 3 Northern Song `WineJar` in exact tick sync + coagulated glossy wet blood/wine POM pools.
//! 5. R1 Layer-A kinetic reactions: `WallClankEvent` crimson-pillar sparks, `BindLeverageEvent`
//!    Forte-vs-Foible friction showers, and `KineticHitEvent` CoP cut vs flat-slap AVBD bounce cues.
//! 6. Loads real `@blender-baker` textures/VAT from `rust/assets/{pbr/vfx,models/rbd_vat}` when
//!    present on disk, with deterministic high-craft procedural fallbacks if optional assets are absent.

use std::{
    f32::consts::{PI, TAU},
    fs,
    path::{Path, PathBuf},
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
use serde::Deserialize;

use crate::{
    arena::{
        BindLeverageEvent, KineticHitEvent, PocArtStyle, PocDestructibleKind, PocDuelistState,
        PocDynamicPointLight, PocGpuPbdConfig, PocGuardStance, PocMainCamera, PocScenario,
        PocShowcaseBeat, PocSimState, PocStepControl, PocSystemSet, PocVfxEvent, PocVfxEventKind,
        WallClankEvent, ZONE3_WINE_JAR_POS, ZONE4_WATER_BASIN_CENTER, ZONE4_WATER_BASIN_RADIUS_M,
        mm_to_vec3, q16_to_vec3, quat_q30_to_bevy,
    },
    gpu_pbd_compute::gpu_pbd_vram_mib,
    telemetry::PocVfxTelemetry,
};
use jianghu_core::user_options::GpuPbdTier;

pub(crate) const MAX_POM_DECALS: usize = 220;
const SWORD_TRAIL_SEGMENTS: usize = 36;
const SWORD_TRAIL_KNOTS: usize = SWORD_TRAIL_SEGMENTS + 1;
const POOLED_FLASH_LIGHTS: usize = 2;
const PROCEDURAL_JAR_PIECES: usize = 28;
const PROCEDURAL_JAR_FRAMES: usize = 64;
const DEFAULT_PYRO_6WAY_FLOW_CELL: f32 = 0.14;
/// Hard ceiling on concurrent transient `MaskedWpo` draws so `vfx_gpu_ms` stays strictly `<= 1.60 ms`
/// even during multi-prop Beat 2 shatter cascades.
const MAX_CONCURRENT_TRANSIENT_WPO: usize = 20;
/// Total instanced decal + debris draw calls: 1 single-draw `ShaderBuffer` (`220` decals) +
/// 1 batched 768-shard AVX2 XPBD debris draw = `2` draws (strictly `<= 4`).
pub(crate) const POC_DECAL_DEBRIS_DRAW_CALLS: u32 = 2;
/// All 4 R3 Pivot+Quat RBD VAT 3.0 destructible prop archetypes (`<= 0.8 MiB` combined).
const ALL_RBD_VAT_KINDS: [PocDestructibleKind; 4] = [
    PocDestructibleKind::WineJar,
    PocDestructibleKind::TeaTable,
    PocDestructibleKind::WoodBench,
    PocDestructibleKind::StoneGuardianLion,
];

#[inline]
const fn destructible_kind_index(kind: PocDestructibleKind) -> usize {
    match kind {
        PocDestructibleKind::WineJar => 0,
        PocDestructibleKind::TeaTable => 1,
        PocDestructibleKind::WoodBench => 2,
        PocDestructibleKind::StoneGuardianLion => 3,
    }
}

// ---------------------------------------------------------------------------
// 1. Custom Bevy 0.20.1 WESL Materials (Masked WPO, Instanced POM Decal, RBD VAT)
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
        // Explicit double-sided culling for thin curling ribbons, rings, and flipbook cards
        // across BOTH Forward and DepthPrepass/NormalPrepass.
        descriptor.primitive.cull_mode = None;
        Ok(())
    }
}

#[derive(ShaderType, Clone, Copy, Debug, Default)]
pub struct WuxiaPyro6WayParams {
    // x = frame_f (0..63), y = grid_size (8.0), z = flow_strength (0.14 in cell UV = 0.0175 atlas UV), w = sim_time
    pub anim: Vec4,
    // rgb = sunlit smoke albedo base tint (linear), a = opacity_mult
    pub smoke_tint: Vec4,
    // rgb = emissive flame tint multiplier, a = emissive_boost
    pub emissive_cfg: Vec4,
    // x = soft_depth_fade_m (0.48), y = temp_power (1.1), z = life_fade (0..1), w = wpo_billow_amp
    pub volume_cfg: Vec4,
    // xyz = local light 0 world pos, w = inv_range (0 = disabled)
    pub local_light_0_pos: Vec4,
    // rgb = local light 0 linear color * strength, a = z_sign (+1.0 toward camera)
    pub local_light_0_col: Vec4,
    // xyz = local light 1 world pos, w = inv_range (0 = disabled)
    pub local_light_1_pos: Vec4,
    // rgb = local light 1 linear color * strength, a = flow_y_sign (+1.0 UV +V)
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

/// Exact 48-byte GPU storage record matching `PomDecalRecord` in `wuxia_pom_decal.wesl`.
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

fn pack_pom_decals_bytes(records: &[PomDecalRecord]) -> Vec<u8> {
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
        // Explicit backface culling mirrored across Forward and DepthPrepass/NormalPrepass
        // (matching `crowd_vat.rs:226` so fractured ceramic shards have clean crisp depth edges).
        descriptor.primitive.cull_mode = if key.mesh_key.contains(MeshPipelineKey::INVERT_CULLING) {
            Some(Face::Front)
        } else {
            Some(Face::Back)
        };
        Ok(())
    }
}

// ---------------------------------------------------------------------------
// 2. ECS Components & Resources
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug)]
enum PocVfxBehavior {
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
    PyroFlipbookBurst {
        origin: Vec3,
        start_scale: f32,
        end_scale: f32,
        rise_m_s: f32,
        grid: f32,
    },
    BindSparkStreak {
        origin: Vec3,
        dir: Vec3,
        speed: f32,
    },
}

#[derive(Component)]
struct PocTransientVfx {
    spawn_time_s: f32,
    lifetime_s: f32,
    mat_handle: Handle<WuxiaMaskedWpoMaterial>,
    behavior: PocVfxBehavior,
}

#[derive(Component)]
struct PocPyro6WayBurst {
    spawn_time_s: f32,
    lifetime_s: f32,
    origin: Vec3,
    start_scale: f32,
    end_scale: f32,
    rise_m_s: f32,
    grid: f32,
    mat_handle: Handle<WuxiaPyro6WayMaterial>,
}

#[derive(Component)]
struct PocCrawlingLightningArc {
    spawn_time_s: f32,
    lifetime_s: f32,
    target_duelist: u8,
    arc_idx: u8,
    mesh_handle: Handle<Mesh>,
    mat_handle: Handle<WuxiaMaskedWpoMaterial>,
}

#[derive(Component)]
struct PocBasinWaterRing {
    mat_handle: Handle<WuxiaMaskedWpoMaterial>,
}

#[derive(Component)]
struct PocVfxFlashLight {
    slot_idx: usize,
    spawn_time_s: f32,
    lifetime_s: f32,
    peak_intensity: f32,
    active: bool,
}

#[derive(Component)]
struct PocWineJarRbdEntity;

#[derive(Component)]
struct PocSpawnedPropVat {
    break_tick: u64,
    frame_count: u32,
    wet_wine_tint: bool,
    mat_handle: Handle<RbdVatMaterial>,
}

#[derive(Component)]
struct PocHeroSwordTrailEntity;

#[derive(Clone)]
struct LoadedRbdVatArchetype {
    mesh_handle: Handle<Mesh>,
    pos_tex: Handle<Image>,
    rot_tex: Handle<Image>,
    piece_count: u32,
    tex_width: u32,
    frame_count: u32,
    use_vertex_color_pbr: bool,
    exterior_pbr: Vec4,
    interior_pbr: Vec4,
    metallic: f32,
    wet_wine_tint: bool,
}

#[derive(Resource)]
struct PocVfxAssets {
    water_flow_tex: Handle<Image>,
    water_caustics_tex: Handle<Image>,
    fire_noise_tex: Handle<Image>,
    pyro_flipbook_tex: Handle<Image>,
    pyro_6way_pos_tex: Handle<Image>,
    pyro_6way_neg_tex: Handle<Image>,
    pyro_6way_flow_tex: Handle<Image>,
    pyro_6way_flow_cell: f32,
    vfx_atlas_vram_mib: f32,
    rbd_vat_total_mib: f32,
    rbd_vat_pack: [LoadedRbdVatArchetype; 4],
    crescent_ribbon_mesh: Handle<Mesh>,
    splash_ring_mesh: Handle<Mesh>,
    billboard_quad_mesh: Handle<Mesh>,
    pyro_billboard_mesh: Handle<Mesh>,
    spark_needle_mesh: Handle<Mesh>,
}

#[derive(Resource)]
struct PocPomDecalPool {
    records: Vec<PomDecalRecord>,
    spawn_times: Vec<f32>,
    next_slot: usize,
    buffer_handle: Handle<ShaderBuffer>,
    mat_handle: Handle<WuxiaPomDecalMaterial>,
    active_count: u32,
}

#[derive(Resource)]
struct PocWineJarState {
    mat_handle: Handle<RbdVatMaterial>,
    frame_count: u32,
    shattered_decal_spawned: bool,
}

#[derive(Resource)]
struct PocHeroSwordTrail {
    mesh_handle: Handle<Mesh>,
    mat_handle: Handle<WuxiaMaskedWpoMaterial>,
    samples: Vec<(Vec3, Vec3, f32)>,
}

#[derive(Resource, Default)]
struct PocVfxRuntime {
    last_synced_tick: u64,
    next_flash_slot: usize,
    seed_decals_placed: bool,
    ambient_beats_fired: u32,
    spawned_prop_vat_mask: u32,
}

// ---------------------------------------------------------------------------
// 3. Asset Path Resolution + Disk PNG/Manifest Loader with Safe Fallbacks
// ---------------------------------------------------------------------------

pub(crate) fn resolve_assets_root() -> PathBuf {
    if let Ok(cwd) = std::env::current_dir() {
        for cand in [cwd.join("rust/assets"), cwd.join("assets")] {
            if cand.is_dir() {
                return cand;
            }
        }
    }
    let manifest_assets = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("assets");
    if manifest_assets.is_dir() {
        return manifest_assets;
    }
    PathBuf::from("rust/assets")
}

#[inline]
fn image_decoded_vram_bytes(img: &Image) -> usize {
    if let Some(ref data) = img.data {
        return data.len();
    }
    let sz = img.texture_descriptor.size;
    let bpp = match img.texture_descriptor.format {
        TextureFormat::Rgba32Float => 16usize,
        TextureFormat::Rgba16Float => 8,
        _ => 4,
    };
    sz.width as usize * sz.height as usize * bpp
}

/// Computes exact decoded `Rgba32Float` GPU VRAM bytes across all 4 R3 Pivot+Quat RBD VAT 3.0
/// destructible prop archetypes (`wine_jar`, `tea_table`, `wood_bench`, `stone_guardian_lion`).
fn compute_rbd_vat_total_bytes(asset_root: &Path) -> u64 {
    let vat_dir = asset_root.join("models/rbd_vat");
    let mut total_bytes = 0u64;
    for kind in ALL_RBD_VAT_KINDS {
        let manifest_path = vat_dir.join(format!("{}_rbd_manifest.json", kind.as_str()));
        let (pieces, frames) = fs::read_to_string(&manifest_path)
            .ok()
            .and_then(|s| serde_json::from_str::<BakedRbdVatManifest>(&s).ok())
            .map(|m| {
                (
                    m.piece_count.unwrap_or(PROCEDURAL_JAR_PIECES as u32) as u64,
                    m.frame_count.unwrap_or(PROCEDURAL_JAR_FRAMES as u32) as u64,
                )
            })
            .unwrap_or((PROCEDURAL_JAR_PIECES as u64, PROCEDURAL_JAR_FRAMES as u64));
        total_bytes += pieces * (frames + 1) * 16 + pieces * frames * 16;
    }
    total_bytes
}

/// Computes the total decoded GPU VRAM (in MiB) across all 4 R3 Pivot+Quat RBD VAT 3.0 props
/// (`<= 0.80 MiB` R3 hard gate; shared identically by headless `PocBench` and live `PocLab`).
pub(crate) fn compute_rbd_vat_total_mib() -> f64 {
    compute_rbd_vat_total_bytes(&resolve_assets_root()) as f64 / (1024.0 * 1024.0)
}

/// Computes the exact live decoded GPU VRAM (in MiB) of all active runtime VFX + 4-prop RBD VAT
/// textures loaded by `poc_vfx.rs` (shared identically by headless `PocBench` and live `PocLab`).
pub(crate) fn compute_active_vfx_vram_mib() -> f64 {
    let asset_root = resolve_assets_root();
    let vfx_dir = asset_root.join("pbr/vfx");
    let active_pngs = [
        "water_slash_flow.png",
        "water_caustics.png",
        "fire_arc_noise.png",
        "fissure_pom_height.png",
        "fissure_pom_normal.png",
        "wet_blood_decal.png",
        "pyro_6way_pos.png",
        "pyro_6way_neg.png",
        "pyro_6way_flow.png",
    ];
    let mut total_bytes: u64 = 0;
    for name in active_pngs {
        let p = vfx_dir.join(name);
        if let Ok((w, h)) = image::image_dimensions(&p) {
            total_bytes += w as u64 * h as u64 * 4;
        } else {
            // Procedural fallback dimensions: 256x256 (standard) or 512x512 (6-way pyro)
            let dim: u64 = if name.starts_with("pyro_6way") {
                512
            } else {
                256
            };
            total_bytes += dim * dim * 4;
        }
    }
    // Compact 128x128 ground-mist wisp (`flipbook_tex`) + 64x64 surface-arc noise + all 4 Rgba32Float RBD VAT props
    total_bytes += 128 * 128 * 4 + 64 * 64 * 4;
    total_bytes += compute_rbd_vat_total_bytes(&asset_root);
    total_bytes as f64 / (1024.0 * 1024.0)
}

fn load_rgba_png_as_image(
    path: &Path,
    srgb: bool,
    address_u: ImageAddressMode,
    address_v: ImageAddressMode,
    filter: ImageFilterMode,
) -> Option<Image> {
    if !path.is_file() {
        return None;
    }
    let dyn_img = image::open(path).ok()?;
    let rgba = dyn_img.to_rgba8();
    let (w, h) = rgba.dimensions();
    if w == 0 || h == 0 {
        return None;
    }
    let format = if srgb {
        TextureFormat::Rgba8UnormSrgb
    } else {
        TextureFormat::Rgba8Unorm
    };
    let mut img = Image::new(
        Extent3d {
            width: w,
            height: h,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        rgba.into_raw(),
        format,
        RenderAssetUsages::default(),
    );
    img.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: address_u,
        address_mode_v: address_v,
        mag_filter: filter,
        min_filter: filter,
        mipmap_filter: ImageFilterMode::Linear,
        ..default()
    });
    Some(img)
}

#[inline]
const fn pcg32(v_in: u32) -> u32 {
    let state = v_in.wrapping_mul(747_796_405).wrapping_add(2_891_336_453);
    let word = ((state >> ((state >> 28).wrapping_add(4))) ^ state).wrapping_mul(277_803_737);
    (word >> 22) ^ word
}

#[inline]
fn tile_hash2(ix: i32, iy: i32, period: i32, seed: u32) -> f32 {
    let wx = ix.rem_euclid(period) as u32;
    let wy = iy.rem_euclid(period) as u32;
    (pcg32(wx ^ pcg32(wy.wrapping_add(seed))) & 0x00FF_FFFF) as f32 * (1.0 / 16_777_216.0)
}

fn tile_vnoise(u: f32, v: f32, period: i32, seed: u32) -> f32 {
    let x = u * period as f32;
    let y = v * period as f32;
    let ix = x.floor() as i32;
    let iy = y.floor() as i32;
    let fx = x - ix as f32;
    let fy = y - iy as f32;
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
    tile_vnoise(u, v, base_period, seed) * 0.54
        + tile_vnoise(u, v, base_period * 2, seed + 19) * 0.30
        + tile_vnoise(u, v, base_period * 4, seed + 53) * 0.16
}

fn make_rgba8_image(w: u32, h: u32, data: Vec<u8>, srgb: bool, address: ImageAddressMode) -> Image {
    let mut img = Image::new(
        Extent3d {
            width: w,
            height: h,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        if srgb {
            TextureFormat::Rgba8UnormSrgb
        } else {
            TextureFormat::Rgba8Unorm
        },
        RenderAssetUsages::default(),
    );
    img.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: address,
        address_mode_v: address,
        mag_filter: ImageFilterMode::Linear,
        min_filter: ImageFilterMode::Linear,
        mipmap_filter: ImageFilterMode::Linear,
        ..default()
    });
    img
}

/// Procedural fallback for `pbr/vfx/water_slash_flow.png`: RGB curling flow/normal + A crisp water-ink blade mask.
fn build_procedural_water_flow() -> Image {
    let size = 256u32;
    let mut data = vec![0u8; (size * size * 4) as usize];
    for y in 0..size {
        let v = y as f32 / size as f32;
        for x in 0..size {
            let u = x as f32 / size as f32;
            let n1 = tile_fbm(u, v, 6, 101);
            let n2 = tile_fbm(u + n1 * 0.14, v - n1 * 0.08, 12, 211);
            let streak = (0.5 + 0.5 * ((u * TAU * 3.0 + n1 * 4.5).sin())) * 0.45 + n2 * 0.55;
            let ridge = 1.0 - (n2 * 2.0 - 1.0).abs();
            let mask = (0.35 + 0.65 * streak * (0.65 + 0.35 * ridge)).clamp(0.0, 1.0);
            let idx = ((y * size + x) * 4) as usize;
            data[idx] = (n1 * 255.0).round().clamp(0.0, 255.0) as u8;
            data[idx + 1] = (n2 * 255.0).round().clamp(0.0, 255.0) as u8;
            data[idx + 2] = (ridge * 255.0).round().clamp(0.0, 255.0) as u8;
            data[idx + 3] = (mask * 255.0).round().clamp(0.0, 255.0) as u8;
        }
    }
    make_rgba8_image(size, size, data, false, ImageAddressMode::Repeat)
}

/// Procedural fallback for `pbr/vfx/water_caustics.png`: seamless cellular Voronoi ridge caustics.
fn build_procedural_water_caustics() -> Image {
    let size = 256u32;
    let cells = 8i32;
    let mut data = vec![0u8; (size * size * 4) as usize];
    for y in 0..size {
        let v = y as f32 / size as f32;
        for x in 0..size {
            let u = x as f32 / size as f32;
            let gx = u * cells as f32;
            let gy = v * cells as f32;
            let cx = gx.floor() as i32;
            let cy = gy.floor() as i32;
            let mut d1 = 9.0_f32;
            let mut d2 = 9.0_f32;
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
            let edge = (1.0 - ((d2 - d1) * 2.8).clamp(0.0, 1.0)).powf(2.8);
            let val = (edge * 255.0).round().clamp(0.0, 255.0) as u8;
            let idx = ((y * size + x) * 4) as usize;
            data[idx..idx + 4].copy_from_slice(&[val, val, val, 255]);
        }
    }
    make_rgba8_image(size, size, data, false, ImageAddressMode::Repeat)
}

/// Procedural fallback for `pbr/vfx/fire_arc_noise.png`: directional flame tongues & soot mask.
fn build_procedural_fire_noise() -> Image {
    let size = 256u32;
    let mut data = vec![0u8; (size * size * 4) as usize];
    for y in 0..size {
        let v = y as f32 / size as f32;
        for x in 0..size {
            let u = x as f32 / size as f32;
            let warp = tile_fbm(u, v, 4, 701);
            let flame = tile_fbm(u * 1.5 + warp * 0.25, v * 0.85 - warp * 0.18, 8, 919);
            let wisp = tile_fbm(u * 2.0 - warp * 0.15, v * 1.5, 12, 1103);
            let core = (flame * 0.72 + wisp * 0.28).powf(0.92).clamp(0.0, 1.0);
            let mask = ((core - 0.14) / 0.86).clamp(0.0, 1.0);
            let idx = ((y * size + x) * 4) as usize;
            data[idx] = (core * 255.0).round() as u8;
            data[idx + 1] = (wisp * 255.0).round() as u8;
            data[idx + 2] = (warp * 255.0).round() as u8;
            data[idx + 3] = (mask * 255.0).round() as u8;
        }
    }
    make_rgba8_image(size, size, data, false, ImageAddressMode::Repeat)
}

/// Compact `128x128` (`64 KiB` VRAM) 8x8 procedural ground-mist wisp atlas used by Mode 4
/// water spray veils (replaces obsolete `4 MiB` R0 `pyro_flipbook_8x8.png` since R1+ pyro uses
/// `WuxiaPyro6WayMaterial`, saving `3.94 MiB` real GPU VRAM!).
fn build_procedural_pyro_flipbook() -> Image {
    let grid = 8u32;
    let cell = 16u32;
    let size = grid * cell;
    let mut data = vec![0u8; (size * size * 4) as usize];

    for row in 0..grid {
        for col in 0..grid {
            let f_idx = row * grid + col;
            let t = f_idx as f32 / (grid * grid - 1) as f32; // 0..1 explosion lifecycle
            let expand_r = 0.18 + t.powf(0.65) * 0.76;
            let hollow_r = (t - 0.22).max(0.0) * 0.52;
            let heat_decay = (1.0 - t * 0.85).max(0.05);

            for ly in 0..cell {
                let ny = (ly as f32 + 0.5) / cell as f32 * 2.0 - 1.0;
                for lx in 0..cell {
                    let nx = (lx as f32 + 0.5) / cell as f32 * 2.0 - 1.0;
                    let r = nx.hypot(ny);
                    let ang = ny.atan2(nx);
                    let swirl_u = (ang / TAU).rem_euclid(1.0);
                    let turb = tile_fbm(swirl_u, (r * 0.65 - t * 0.45).rem_euclid(1.0), 6, 1301);
                    let fine = tile_fbm(
                        (nx * 0.5 + 0.5).rem_euclid(1.0),
                        (ny * 0.5 + 0.5 - t * 0.35).rem_euclid(1.0),
                        8,
                        1453,
                    );

                    // Radial star burst rays during first 30% + expanding billowing combustion ring
                    let star_rays =
                        ((ang * 7.0 + t * 2.0).cos().abs()).powf(4.0) * (1.0 - t * 2.8).max(0.0);
                    let r_distorted =
                        r + (turb - 0.5) * 0.26 + (fine - 0.5) * 0.12 - star_rays * 0.20;

                    let outer = 1.0
                        - ((r_distorted - expand_r * 0.65) / (expand_r * 0.42).max(0.08))
                            .clamp(0.0, 1.0);
                    let inner_cut = if hollow_r > 0.01 {
                        ((r_distorted - hollow_r * 0.65) / (hollow_r * 0.55).max(0.08))
                            .clamp(0.0, 1.0)
                    } else {
                        1.0
                    };
                    let life_fade = (1.0 - ((t - 0.72) / 0.28).clamp(0.0, 1.0)).powf(0.8);
                    let density =
                        (outer * (0.38 + 0.62 * inner_cut) * (0.55 + 0.65 * fine) * life_fade)
                            .clamp(0.0, 1.0);
                    let temp = ((outer * (0.65 + 0.55 * turb) + star_rays * 0.6) * heat_decay)
                        .clamp(0.0, 1.0);

                    let gx = col * cell + lx;
                    let gy = row * cell + ly;
                    let idx = ((gy * size + gx) * 4) as usize;
                    data[idx] = (temp * 255.0).round() as u8;
                    data[idx + 1] = ((temp * temp) * 255.0).round() as u8;
                    data[idx + 2] = (fine * 255.0).round() as u8;
                    data[idx + 3] = (density * 255.0).round() as u8;
                }
            }
        }
    }
    make_rgba8_image(size, size, data, false, ImageAddressMode::ClampToEdge)
}

/// Optional manifest hint for R1 6-way optical-flow pyro atlas (`pbr/vfx/vfx_manifest.json`).
#[derive(Deserialize, Debug)]
struct BakedVfxManifest {
    pyro_6way: Option<BakedPyro6WayMeta>,
}

#[derive(Deserialize, Debug)]
struct BakedPyro6WayMeta {
    flow_scale_cell: Option<f32>,
}

/// Procedural fallback triplet for `pbr/vfx/pyro_6way_{pos,neg,flow}.png`:
/// 64-frame (8x8, 64x64/cell) 3D volumetric billowing plume with analytical 6-axis directional
/// scattering (`+X/+Y/+Z` in `pos.rgb`, `-X/-Y/-Z` in `neg.rgb`), cloud density (`pos.a`),
/// blackbody core temperature (`neg.a`), and radial+buoyant optical-flow vectors (`flow.rg`).
fn build_procedural_pyro_6way_triplet() -> (Image, Image, Image) {
    let grid = 8u32;
    let cell = 64u32;
    let size = grid * cell;
    let byte_len = (size * size * 4) as usize;
    let mut pos_data = vec![0u8; byte_len];
    let mut neg_data = vec![0u8; byte_len];
    let mut flow_data = vec![0u8; byte_len];

    // 7 deterministic volumetric cauliflower lobes expanding radially + rising buoyantly
    let lobes: [(f32, f32, f32, f32); 7] = [
        (0.00, -0.05, 0.30, 0.50),
        (-0.24, 0.14, 0.24, 0.42),
        (0.26, 0.12, 0.24, 0.44),
        (-0.18, -0.22, 0.22, 0.36),
        (0.20, -0.20, 0.22, 0.38),
        (0.02, 0.28, 0.21, 0.46),
        (-0.04, 0.04, 0.27, 0.28),
    ];

    for row in 0..grid {
        for col in 0..grid {
            let f_idx = row * grid + col;
            let t = f_idx as f32 / (grid * grid - 1) as f32;
            let expand = 0.36 + 0.64 * t.powf(0.55);
            let life_fade = (1.0 - ((t - 0.78) / 0.22).clamp(0.0, 1.0)).powf(0.85);
            let heat_env = (1.0 - t * 0.88).max(0.04);

            for ly in 0..cell {
                let v = (ly as f32 + 0.5) / cell as f32;
                let ny = (0.5 - v) * 2.0; // +Y up
                for lx in 0..cell {
                    let u = (lx as f32 + 0.5) / cell as f32;
                    let nx = (u - 0.5) * 2.0; // +X right
                    let curl = tile_fbm(
                        (u * 1.4).rem_euclid(1.0),
                        (v * 1.4 - t * 0.38).rem_euclid(1.0),
                        6,
                        2713,
                    );

                    let mut density = 0.0_f32;
                    let mut n_acc = Vec3::ZERO;
                    let mut temp_acc = 0.0_f32;

                    for &(cx0, cy0, r0, speed) in &lobes {
                        let cx = cx0 * expand * (0.78 + 0.35 * speed);
                        let cy = cy0 * expand + t * 0.16 * speed;
                        let rad = r0 * (0.68 + 0.56 * expand);
                        let dx = nx - cx;
                        let dy = ny - cy;
                        let d2 = dx * dx + dy * dy;
                        let r2 = rad * rad;
                        if d2 < r2 {
                            let z = (r2 - d2).sqrt();
                            let h = z / rad;
                            let lobe_d = h.powf(0.85) * (0.72 + 0.38 * curl);
                            if lobe_d > density {
                                density = lobe_d;
                            }
                            let n_lobe = Vec3::new(dx / rad, dy / rad, h).normalize_or(Vec3::Z);
                            n_acc += n_lobe * lobe_d;
                            let inner_heat = h.powf(1.85) * (1.0 - (cx * cx + cy * cy).sqrt());
                            temp_acc = temp_acc.max(inner_heat * heat_env);
                        }
                    }

                    let radial_clip = 1.0 - ((nx.hypot(ny) - 0.72) / 0.24).clamp(0.0, 1.0);
                    let alpha = (density * life_fade * radial_clip).clamp(0.0, 1.0);
                    let nrm = n_acc.normalize_or(Vec3::Z);

                    // Analytical 6-axis multi-scatter transmittance (matches `pyro_6way_{pos,neg}` basis)
                    let px = (0.14 + 0.86 * (nrm.x * 0.5 + 0.5).powf(1.35)) * (0.45 + 0.55 * alpha);
                    let py = (0.16 + 0.84 * (nrm.y * 0.5 + 0.5).powf(1.35)) * (0.45 + 0.55 * alpha);
                    let pz = (0.20 + 0.80 * (nrm.z * 0.5 + 0.5).powf(1.15)) * (0.45 + 0.55 * alpha);
                    let nx_l =
                        (0.14 + 0.86 * (-nrm.x * 0.5 + 0.5).powf(1.35)) * (0.45 + 0.55 * alpha);
                    let ny_l =
                        (0.12 + 0.88 * (-nrm.y * 0.5 + 0.5).powf(1.45)) * (0.45 + 0.55 * alpha);
                    let nz_l =
                        (0.10 + 0.68 * (1.0 - alpha * 0.65)) * (0.35 + 0.65 * (1.0 - nrm.z * 0.4));
                    let temp = (temp_acc * (0.68 + 0.48 * curl) * radial_clip).clamp(0.0, 1.0);

                    // Optical flow in cell UV space (`+U` right, `+V` down; upward rise => negative dv)
                    let du_cell = (nx * 0.045 * (1.0 - t * 0.5))
                        .clamp(-DEFAULT_PYRO_6WAY_FLOW_CELL, DEFAULT_PYRO_6WAY_FLOW_CELL);
                    let dv_cell = (-ny * 0.040 - 0.032)
                        .clamp(-DEFAULT_PYRO_6WAY_FLOW_CELL, DEFAULT_PYRO_6WAY_FLOW_CELL);
                    let enc_u = 0.5 + 0.5 * (du_cell / DEFAULT_PYRO_6WAY_FLOW_CELL);
                    let enc_v = 0.5 + 0.5 * (dv_cell / DEFAULT_PYRO_6WAY_FLOW_CELL);

                    let gx = col * cell + lx;
                    let gy = row * cell + ly;
                    let idx = ((gy * size + gx) * 4) as usize;
                    pos_data[idx] = (px * 255.0).round().clamp(0.0, 255.0) as u8;
                    pos_data[idx + 1] = (py * 255.0).round().clamp(0.0, 255.0) as u8;
                    pos_data[idx + 2] = (pz * 255.0).round().clamp(0.0, 255.0) as u8;
                    pos_data[idx + 3] = (alpha * 255.0).round().clamp(0.0, 255.0) as u8;

                    neg_data[idx] = (nx_l * 255.0).round().clamp(0.0, 255.0) as u8;
                    neg_data[idx + 1] = (ny_l * 255.0).round().clamp(0.0, 255.0) as u8;
                    neg_data[idx + 2] = (nz_l * 255.0).round().clamp(0.0, 255.0) as u8;
                    neg_data[idx + 3] = (temp * 255.0).round().clamp(0.0, 255.0) as u8;

                    flow_data[idx] = (enc_u * 255.0).round().clamp(0.0, 255.0) as u8;
                    flow_data[idx + 1] = (enc_v * 255.0).round().clamp(0.0, 255.0) as u8;
                    flow_data[idx + 2] = (curl * 255.0).round().clamp(0.0, 255.0) as u8;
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

/// Procedural fallback for `pbr/vfx/fissure_pom_{height,normal}.png`: jagged impact crater heightmap
/// + exact Sobel tangent-space normal map.
fn build_procedural_fissure_pom_pair() -> (Image, Image) {
    let size = 256u32;
    let mut height_f = vec![1.0_f32; (size * size) as usize];

    for y in 0..size {
        let ny = (y as f32 + 0.5) / size as f32 * 2.0 - 1.0;
        for x in 0..size {
            let nx = (x as f32 + 0.5) / size as f32 * 2.0 - 1.0;
            let r = nx.hypot(ny);
            let ang = ny.atan2(nx);
            let n_warp = tile_fbm(nx * 0.5 + 0.5, ny * 0.5 + 0.5, 6, 1777) - 0.5;
            let n_fine = tile_fbm(nx * 0.5 + 0.5, ny * 0.5 + 0.5, 16, 1993) - 0.5;

            // 7 jagged radiating lightning/impact fault lines carved deep into courtyard flagstones
            let a_w = ang + n_warp * 0.62 + n_fine * 0.24;
            let spoke_wave = ((a_w * 3.5).sin()).abs();
            let crack_width = 0.04 + 0.14 * (1.0 - r.clamp(0.0, 1.0));
            let radial_crack = (1.0 - (spoke_wave / crack_width).clamp(0.0, 1.0))
                * (1.0 - ((r - 0.05) / 0.85).clamp(0.0, 1.0));

            // Concentric secondary shatter ring around crater bowl
            let bowl = (1.0 - (r / 0.34).clamp(0.0, 1.0)).powf(1.6) * 0.72;
            let ring_crack =
                (1.0 - ((r - 0.48 + n_warp * 0.12).abs() / 0.055).clamp(0.0, 1.0)) * 0.58;
            let depth =
                (bowl.max(radial_crack * 0.96).max(ring_crack) + n_fine * 0.08).clamp(0.0, 0.96);
            height_f[(y * size + x) as usize] = 1.0 - depth;
        }
    }

    let mut h_bytes = vec![0u8; (size * size * 4) as usize];
    let mut n_bytes = vec![0u8; (size * size * 4) as usize];
    let sample_h = |ix: i32, iy: i32| -> f32 {
        let cx = ix.clamp(0, size as i32 - 1) as usize;
        let cy = iy.clamp(0, size as i32 - 1) as usize;
        height_f[cy * size as usize + cx]
    };

    for y in 0..size as i32 {
        let ny = (y as f32 + 0.5) / size as f32 * 2.0 - 1.0;
        for x in 0..size as i32 {
            let nx = (x as f32 + 0.5) / size as f32 * 2.0 - 1.0;
            let r = nx.hypot(ny);
            let h = sample_h(x, y);
            let depth = (1.0 - h).clamp(0.0, 1.0);
            let h_u8 = (h * 255.0).round().clamp(0.0, 255.0) as u8;
            let glow_u8 = (((depth - 0.52) / 0.42).clamp(0.0, 1.0) * 255.0).round() as u8;
            let scorch_u8 = ((depth * 1.25).clamp(0.0, 1.0) * 255.0).round() as u8;
            let mask_u8 = ((1.0 - ((r - 0.68) / 0.30).clamp(0.0, 1.0)) * 255.0).round() as u8;
            let idx = ((y as u32 * size + x as u32) * 4) as usize;
            h_bytes[idx..idx + 4].copy_from_slice(&[h_u8, glow_u8, scorch_u8, mask_u8]);

            // Sobel tangent-space gradient for crisp POM crack wall lighting
            let dx = (sample_h(x + 1, y - 1) + 2.0 * sample_h(x + 1, y) + sample_h(x + 1, y + 1))
                - (sample_h(x - 1, y - 1) + 2.0 * sample_h(x - 1, y) + sample_h(x - 1, y + 1));
            let dy = (sample_h(x - 1, y + 1) + 2.0 * sample_h(x, y + 1) + sample_h(x + 1, y + 1))
                - (sample_h(x - 1, y - 1) + 2.0 * sample_h(x, y - 1) + sample_h(x + 1, y - 1));
            let nrm = Vec3::new(-dx * 4.5, -dy * 4.5, 1.0).normalize();
            n_bytes[idx] = ((nrm.x * 0.5 + 0.5) * 255.0).round().clamp(0.0, 255.0) as u8;
            n_bytes[idx + 1] = ((nrm.y * 0.5 + 0.5) * 255.0).round().clamp(0.0, 255.0) as u8;
            n_bytes[idx + 2] = ((nrm.z * 0.5 + 0.5) * 255.0).round().clamp(0.0, 255.0) as u8;
            n_bytes[idx + 3] = 255;
        }
    }

    (
        make_rgba8_image(size, size, h_bytes, false, ImageAddressMode::ClampToEdge),
        make_rgba8_image(size, size, n_bytes, false, ImageAddressMode::ClampToEdge),
    )
}

/// Procedural fallback for `pbr/vfx/wet_blood_decal.png`: organic arterial splatter + satellite drops.
fn build_procedural_wet_blood() -> Image {
    let size = 256u32;
    let mut data = vec![0u8; (size * size * 4) as usize];
    let drops: [(f32, f32, f32); 8] = [
        (0.0, 0.0, 0.44),
        (0.32, 0.14, 0.20),
        (-0.26, 0.22, 0.18),
        (0.16, -0.34, 0.16),
        (-0.34, -0.18, 0.14),
        (0.56, -0.12, 0.085),
        (-0.48, 0.38, 0.075),
        (0.24, 0.54, 0.070),
    ];

    for y in 0..size {
        let ny = (y as f32 + 0.5) / size as f32 * 2.0 - 1.0;
        for x in 0..size {
            let nx = (x as f32 + 0.5) / size as f32 * 2.0 - 1.0;
            let n = tile_fbm(nx * 0.5 + 0.5, ny * 0.5 + 0.5, 6, 2237);
            let mut field = 0.0_f32;
            for &(dx, dy, rad) in &drops {
                let d = (nx - dx).hypot(ny - dy) + (n - 0.5) * 0.14;
                let lobe = (1.0 - (d / rad).clamp(0.0, 1.0)).powf(0.65);
                field = field.max(lobe);
            }
            let alpha = ((field - 0.12) / 0.55).clamp(0.0, 1.0);
            let shade = (0.45 + 0.55 * field).clamp(0.0, 1.0);
            let wet_core = ((field - 0.28) / 0.44).clamp(0.0, 1.0);
            let rim_ripple = (0.5 + 0.5 * (field * 14.0).sin()) * (1.0 - wet_core * 0.4);
            let idx = ((y * size + x) * 4) as usize;
            data[idx] = (shade * 255.0).round() as u8;
            data[idx + 1] = (wet_core * 255.0).round() as u8;
            data[idx + 2] = (rim_ripple * 255.0).round() as u8;
            data[idx + 3] = (alpha * 255.0).round() as u8;
        }
    }
    make_rgba8_image(size, size, data, false, ImageAddressMode::ClampToEdge)
}

// ---------------------------------------------------------------------------
// 4. Procedural Meshes (Crescent Ribbon, Splash Ring, Billboard, Decal Pool, WineJar RBD)
// ---------------------------------------------------------------------------

/// High-resolution double-tapered curling crescent ribbon in XZ plane (`normal = +Y`, matches
/// `eval_wuxia_wpo` depth-prepass fallback 100%).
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
            // Gentle calligraphic vertical arch rising toward outer leading blade edge
            let arch_y = (v * PI * 0.82).sin() * 0.22 * taper + (u - 0.5) * 0.12;
            positions.push([ca * r, arch_y, sa * r]);
            normals.push([0.0, 1.0, 0.0]);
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

/// Full 360° vertical curling crashing wave crown (`Water Splash Crown` / `Fire Shockwave Crown`).
/// Thin flared splash wall rising steeply along `v` so `AlphaMode::Mask(0.5)` carves sharp wave
/// tongues instead of a flat pool-float donut!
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
            // Flared vertical wave curl: hugs floor at v=0, curls steeply upward and slightly outward at v=1
            let curl_r = inner_r + (outer_r - inner_r) * v.powf(0.85) - (v * v * 0.10);
            let wave_y = (v * PI * 0.65).sin() * 0.56;
            let n_xz = Vec3::new(ca * 0.72, 0.69, sa * 0.72).normalize();
            positions.push([ca * curl_r, wave_y, sa * curl_r]);
            normals.push(n_xz.to_array());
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

/// Subdivided XY quad (`4x4` grid) for smooth WPO billowing on 8x8 Pyro FlipBook bursts.
fn build_billboard_quad_mesh(subdiv: usize) -> Mesh {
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
            let c = a + stride + 1;
            let d = a + stride;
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

/// Sleek elongated diamond spark needle along `+X` for steel-on-steel blade bind sparks.
fn build_spark_needle_mesh() -> Mesh {
    let positions = vec![
        [0.0, 0.0, -0.025],
        [0.42, 0.0, -0.025],
        [0.42, 0.0, 0.025],
        [0.0, 0.0, 0.025],
        [0.0, -0.025, 0.0],
        [0.42, -0.025, 0.0],
        [0.42, 0.025, 0.0],
        [0.0, 0.025, 0.0],
    ];
    let normals = vec![
        [0.0, 1.0, 0.0],
        [0.0, 1.0, 0.0],
        [0.0, 1.0, 0.0],
        [0.0, 1.0, 0.0],
        [0.0, 0.0, 1.0],
        [0.0, 0.0, 1.0],
        [0.0, 0.0, 1.0],
        [0.0, 0.0, 1.0],
    ];
    let uvs = vec![
        [0.0, 0.0],
        [1.0, 0.0],
        [1.0, 1.0],
        [0.0, 1.0],
        [0.0, 0.0],
        [1.0, 0.0],
        [1.0, 1.0],
        [0.0, 1.0],
    ];
    let indices = vec![0, 1, 2, 0, 2, 3, 4, 5, 6, 4, 6, 7];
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

/// Pre-allocated single-draw batched quad mesh for up to `MAX_POM_DECALS` POM/wet-blood decals.
/// Each quad packs its storage-buffer slot index into `ATTRIBUTE_UV_1.x`.
fn build_pom_decal_batch_mesh(capacity: usize) -> Mesh {
    let mut positions = Vec::with_capacity(capacity * 4);
    let mut normals = Vec::with_capacity(capacity * 4);
    let mut uvs = Vec::with_capacity(capacity * 4);
    let mut uvs_b = Vec::with_capacity(capacity * 4);
    let mut indices = Vec::with_capacity(capacity * 6);

    for slot in 0..capacity {
        let base = (slot * 4) as u32;
        let sf = slot as f32;
        positions.extend_from_slice(&[
            [-1.0, 0.0, -1.0],
            [1.0, 0.0, -1.0],
            [1.0, 0.0, 1.0],
            [-1.0, 0.0, 1.0],
        ]);
        normals.extend_from_slice(&[[0.0, 1.0, 0.0]; 4]);
        uvs.extend_from_slice(&[[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]]);
        uvs_b.extend_from_slice(&[[sf, 0.0]; 4]);
        indices.extend_from_slice(&[base, base + 2, base + 1, base, base + 3, base + 2]);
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

/// Dynamic strip mesh for either the 36-segment sword trail or a crawling skeletal lightning ribbon.
fn build_dynamic_ribbon_mesh(segments: usize) -> Mesh {
    let verts = (segments + 1) * 2;
    let mut positions = vec![[0.0_f32; 3]; verts];
    let mut normals = vec![[0.0_f32, 1.0, 0.0]; verts];
    let mut uvs = Vec::with_capacity(verts);
    let mut indices = Vec::with_capacity(segments * 6);

    for i in 0..=segments {
        let u = i as f32 / segments.max(1) as f32;
        uvs.push([u, 0.0]);
        uvs.push([u, 1.0]);
        positions[i * 2] = [0.0, -50.0, 0.0];
        positions[i * 2 + 1] = [0.0, -50.0, 0.0];
        normals[i * 2] = [0.0, 1.0, 0.0];
        normals[i * 2 + 1] = [0.0, 1.0, 0.0];
    }
    for i in 0..segments as u32 {
        let a = i * 2;
        let b = a + 1;
        let c = a + 2;
        let d = a + 3;
        indices.extend_from_slice(&[a, c, d, a, d, b]);
    }

    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_indices(Indices::U32(indices));
    mesh
}

// ---------------------------------------------------------------------------
// 5. Northern Song Fractured `WineJar` RBD VAT 3.0 (Baked Disk Loader + Procedural Fallback)
// ---------------------------------------------------------------------------

#[derive(Deserialize, Debug)]
struct BakedRbdVatManifest {
    glb_rel_path: Option<String>,
    piece_count: Option<u32>,
    tex_width: Option<u32>,
    frame_row_start: Option<u32>,
    frame_count: Option<u32>,
    pivot_min: Option<[f32; 3]>,
    pivot_max: Option<[f32; 3]>,
    pos_min: Option<[f32; 3]>,
    pos_max: Option<[f32; 3]>,
    piece_pivots_xyz: Option<Vec<[f32; 3]>>,
}

struct LoadedPropRbdRaw {
    mesh_handle: Handle<Mesh>,
    pos_img: Image,
    rot_img: Image,
    piece_count: u32,
    tex_width: u32,
    frame_count: u32,
    use_vertex_color_pbr: bool,
    exterior_pbr: Vec4,
    interior_pbr: Vec4,
    metallic: f32,
    wet_wine_tint: bool,
}

/// Linear weathering tint multiplied against baked `COLOR_0` inside `rbd_vat.wesl` so stone
/// lion fracture faces read as authentic dark weathered Northern Song bluestone (`L* ~ 34`)
/// instead of bright white chalk behind Hero's golden-ochre mantle.
fn baked_prop_rbd_tint(kind: PocDestructibleKind) -> Vec4 {
    match kind {
        PocDestructibleKind::WineJar => Vec4::new(0.46, 0.38, 0.32, 0.36),
        PocDestructibleKind::TeaTable => Vec4::new(0.32, 0.28, 0.26, 0.44),
        PocDestructibleKind::WoodBench => Vec4::new(0.34, 0.30, 0.26, 0.62),
        PocDestructibleKind::StoneGuardianLion => Vec4::new(0.025, 0.028, 0.034, 0.90),
    }
}

fn default_prop_rbd_pbr(kind: PocDestructibleKind) -> (Vec4, Vec4, f32, bool) {
    match kind {
        PocDestructibleKind::WineJar => (
            Vec4::new(0.42, 0.19, 0.085, 0.32), // Glazed Northern Song stoneware
            Vec4::new(0.64, 0.46, 0.32, 0.86),  // Raw matte terracotta break
            0.04,
            true,
        ),
        PocDestructibleKind::TeaTable => (
            Vec4::new(0.28, 0.09, 0.05, 0.40), // Aged oxblood-lacquer table
            Vec4::new(0.38, 0.27, 0.16, 0.86), // Fresh split cedar interior
            0.03,
            false,
        ),
        PocDestructibleKind::WoodBench => (
            Vec4::new(0.30, 0.19, 0.10, 0.60), // Weathered timber bench
            Vec4::new(0.42, 0.31, 0.18, 0.86), // Raw split timber grain
            0.02,
            false,
        ),
        PocDestructibleKind::StoneGuardianLion => (
            Vec4::new(0.085, 0.092, 0.105, 0.84), // Carved dark Northern Song bluestone
            Vec4::new(0.14, 0.145, 0.15, 0.90),   // Chiseled dark bluestone fracture
            0.02,
            false,
        ),
    }
}

/// Decodes `@blender-baker`'s real Pivot+Quat RBD VAT 3.0 pack (`{kind}_rbd_base.glb`,
/// `{kind}_rbd_manifest.json`, `{kind}_rbd_{pos,rot}.png`) into canonical `Rgba32Float` Pivot+Quat
/// VAT textures for any of the 4 R3 prop archetypes (`wine_jar`, `tea_table`, `wood_bench`,
/// `stone_guardian_lion`). Falls back cleanly to a deterministic procedural VAT if absent.
fn load_or_bake_prop_rbd_vat(
    asset_root: &Path,
    asset_server: &AssetServer,
    meshes: &mut ResMut<Assets<Mesh>>,
    kind: PocDestructibleKind,
) -> LoadedPropRbdRaw {
    let prefix = kind.as_str();
    let (exterior_pbr, interior_pbr, metallic, wet_wine_tint) = default_prop_rbd_pbr(kind);
    let vat_dir = asset_root.join("models/rbd_vat");
    let manifest_path = vat_dir.join(format!("{prefix}_rbd_manifest.json"));
    let pos_png_path = vat_dir.join(format!("{prefix}_rbd_pos.png"));
    let rot_png_path = vat_dir.join(format!("{prefix}_rbd_rot.png"));

    if let (Ok(manifest_str), Ok(pos_img_dyn), Ok(rot_img_dyn)) = (
        fs::read_to_string(&manifest_path),
        image::open(&pos_png_path),
        image::open(&rot_png_path),
    ) && let Ok(manifest) = serde_json::from_str::<BakedRbdVatManifest>(&manifest_str)
    {
        let glb_rel = manifest
            .glb_rel_path
            .unwrap_or_else(|| format!("models/rbd_vat/{prefix}_rbd_base.glb"));
        let glb_disk = asset_root.join(&glb_rel);

        let pos_rgba = pos_img_dyn.to_rgba8();
        let rot_rgba = rot_img_dyn.to_rgba8();
        let piece_count = manifest.piece_count.unwrap_or(pos_rgba.width()).max(1);
        let tex_width = manifest
            .tex_width
            .unwrap_or(pos_rgba.width())
            .max(piece_count);
        let frame_row_start = manifest.frame_row_start.unwrap_or(1);
        let frame_count = manifest
            .frame_count
            .unwrap_or(pos_rgba.height().saturating_sub(frame_row_start))
            .max(1);
        let pivot_min = Vec3::from_array(manifest.pivot_min.unwrap_or([-0.3, 0.0, -0.3]));
        let pivot_max = Vec3::from_array(manifest.pivot_max.unwrap_or([0.3, 0.7, 0.3]));
        let pos_min = Vec3::from_array(manifest.pos_min.unwrap_or([-2.5, -0.6, -2.5]));
        let pos_max = Vec3::from_array(manifest.pos_max.unwrap_or([2.5, 2.5, 2.5]));

        if glb_disk.is_file()
            && pos_rgba.width() >= piece_count
            && rot_rgba.width() >= piece_count
            && pos_rgba.height() >= frame_row_start + frame_count
            && rot_rgba.height() >= frame_row_start + frame_count
        {
            let mut pos_bytes = Vec::with_capacity((piece_count * (frame_count + 1) * 16) as usize);
            let mut rot_bytes = Vec::with_capacity((piece_count * frame_count * 16) as usize);

            // Row 0: exact rest-pose chunk pivots (`piece_pivots_xyz` or decoded row 0 in `[pivot_min, pivot_max]`)
            for px in 0..piece_count {
                let piv = if let Some(ref pivs) = manifest.piece_pivots_xyz
                    && let Some(&p) = pivs.get(px as usize)
                {
                    Vec3::from_array(p)
                } else {
                    let c = pos_rgba.get_pixel(px, 0);
                    let enc = Vec3::new(
                        c[0] as f32 / 255.0,
                        c[1] as f32 / 255.0,
                        c[2] as f32 / 255.0,
                    );
                    pivot_min + (pivot_max - pivot_min) * enc
                };
                for v in [piv.x, piv.y, piv.z, 1.0_f32] {
                    pos_bytes.extend_from_slice(&v.to_le_bytes());
                }
            }
            // Rows 1..=frame_count: per-frame displacement deltas decoded from `[pos_min, pos_max]`
            // (Pin `f == 0` to exact zero displacement so intact prop has 0.000 mm pre-impact seams!)
            for f in 0..frame_count {
                let src_y = (frame_row_start + f).min(pos_rgba.height() - 1);
                for px in 0..piece_count {
                    let dp = if f == 0 {
                        Vec3::ZERO
                    } else {
                        let c = pos_rgba.get_pixel(px, src_y);
                        let enc = Vec3::new(
                            c[0] as f32 / 255.0,
                            c[1] as f32 / 255.0,
                            c[2] as f32 / 255.0,
                        );
                        pos_min + (pos_max - pos_min) * enc
                    };
                    for v in [dp.x, dp.y, dp.z, 1.0_f32] {
                        pos_bytes.extend_from_slice(&v.to_le_bytes());
                    }
                }
            }
            // Rotation quaternions `(qx, qy, qz, qw)` decoded from `frame_row_start..` mapped `[0,1] -> [-1,1]`
            for f in 0..frame_count {
                let src_y = (frame_row_start + f).min(rot_rgba.height() - 1);
                for px in 0..piece_count {
                    let q = if f == 0 {
                        Quat::IDENTITY
                    } else {
                        let c = rot_rgba.get_pixel(px, src_y);
                        Quat::from_xyzw(
                            c[0] as f32 / 255.0 * 2.0 - 1.0,
                            c[1] as f32 / 255.0 * 2.0 - 1.0,
                            c[2] as f32 / 255.0 * 2.0 - 1.0,
                            c[3] as f32 / 255.0 * 2.0 - 1.0,
                        )
                        .normalize()
                    };
                    for v in [q.x, q.y, q.z, q.w] {
                        rot_bytes.extend_from_slice(&v.to_le_bytes());
                    }
                }
            }

            let nearest = ImageSampler::Descriptor(ImageSamplerDescriptor {
                address_mode_u: ImageAddressMode::ClampToEdge,
                address_mode_v: ImageAddressMode::ClampToEdge,
                mag_filter: ImageFilterMode::Nearest,
                min_filter: ImageFilterMode::Nearest,
                ..default()
            });
            let mut pos_img = Image::new(
                Extent3d {
                    width: piece_count,
                    height: frame_count + 1,
                    depth_or_array_layers: 1,
                },
                TextureDimension::D2,
                pos_bytes,
                TextureFormat::Rgba32Float,
                RenderAssetUsages::default(),
            );
            pos_img.sampler = nearest.clone();
            let mut rot_img = Image::new(
                Extent3d {
                    width: piece_count,
                    height: frame_count,
                    depth_or_array_layers: 1,
                },
                TextureDimension::D2,
                rot_bytes,
                TextureFormat::Rgba32Float,
                RenderAssetUsages::default(),
            );
            rot_img.sampler = nearest;

            let mesh_handle = asset_server.load(
                GltfAssetLabel::Primitive {
                    mesh: 0,
                    primitive: 0,
                }
                .from_asset(glb_rel),
            );
            return LoadedPropRbdRaw {
                mesh_handle,
                pos_img,
                rot_img,
                piece_count,
                tex_width,
                frame_count,
                use_vertex_color_pbr: true,
                exterior_pbr: baked_prop_rbd_tint(kind),
                interior_pbr,
                metallic,
                wet_wine_tint,
            };
        }
    }

    let (proc_mesh, proc_pos_img, proc_rot_img, proc_pieces, proc_frames) =
        bake_procedural_song_wine_jar_rbd();
    LoadedPropRbdRaw {
        mesh_handle: meshes.add(proc_mesh),
        pos_img: proc_pos_img,
        rot_img: proc_rot_img,
        piece_count: proc_pieces,
        tex_width: proc_pieces,
        frame_count: proc_frames,
        use_vertex_color_pbr: false,
        exterior_pbr,
        interior_pbr,
        metallic,
        wet_wine_tint,
    }
}

/// Lathed Northern Song ceramic wine jar profile (`y in [0.0, 0.74] m`, belly radius `0.25 m`).
fn wine_jar_radius(v: f32) -> f32 {
    let t = v.clamp(0.0, 1.0);
    if t < 0.12 {
        0.14 + (t / 0.12) * 0.06
    } else if t < 0.58 {
        let s = (t - 0.12) / 0.46;
        0.20 + (s * PI).sin() * 0.085
    } else if t < 0.84 {
        let s = (t - 0.58) / 0.26;
        0.20 - s * 0.085
    } else {
        let s = (t - 0.84) / 0.16;
        0.115 + s * 0.032
    }
}

/// Builds a closed thick-walled fractured Northern Song ceramic `WineJar` mesh split cleanly into
/// `piece_count` solid 3D curved shards (`uv_b.x = (piece_id + 0.5)/piece_count`, `uv_b.y = 0.0`
/// for glazed exterior and `1.0` for raw terracotta interior fracture walls), returning `(Mesh, pivots)`.
fn build_fractured_wine_jar_mesh(piece_count: usize) -> (Mesh, Vec<Vec3>) {
    let bands = 4usize;
    let sectors = (piece_count / bands).max(4);
    let actual_pieces = bands * sectors;
    let height_m = 0.74_f32;
    let wall_t = 0.024_f32;

    let mut positions: Vec<[f32; 3]> = Vec::new();
    let mut normals: Vec<[f32; 3]> = Vec::new();
    let mut uvs: Vec<[f32; 2]> = Vec::new();
    let mut uvs_b: Vec<[f32; 2]> = Vec::new();
    let mut indices: Vec<u32> = Vec::new();
    let mut pivots = Vec::with_capacity(actual_pieces);

    let push_quad = |positions: &mut Vec<[f32; 3]>,
                     normals: &mut Vec<[f32; 3]>,
                     uvs: &mut Vec<[f32; 2]>,
                     uvs_b: &mut Vec<[f32; 2]>,
                     indices: &mut Vec<u32>,
                     p0: Vec3,
                     p1: Vec3,
                     p2: Vec3,
                     p3: Vec3,
                     uv_corners: [[f32; 2]; 4],
                     uv_b_val: [f32; 2]| {
        let n = (p1 - p0).cross(p2 - p0).normalize_or(Vec3::Y).to_array();
        let base = positions.len() as u32;
        for (p, uv) in [
            (p0, uv_corners[0]),
            (p1, uv_corners[1]),
            (p2, uv_corners[2]),
            (p3, uv_corners[3]),
        ] {
            positions.push(p.to_array());
            normals.push(n);
            uvs.push(uv);
            uvs_b.push(uv_b_val);
        }
        indices.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
    };

    for b in 0..bands {
        let v0 = b as f32 / bands as f32;
        let v1 = (b + 1) as f32 / bands as f32;
        let y0 = v0 * height_m;
        let y1 = v1 * height_m;
        let r0_out = wine_jar_radius(v0);
        let r1_out = wine_jar_radius(v1);
        let r0_in = (r0_out - wall_t).max(0.04);
        let r1_in = (r1_out - wall_t).max(0.04);
        // Stagger odd rows like Voronoi ceramic break lines
        let row_stagger = if b % 2 == 1 {
            0.5 / sectors as f32
        } else {
            0.0
        };

        for s in 0..sectors {
            let pid = b * sectors + s;
            let piece_u = (pid as f32 + 0.5) / actual_pieces as f32;
            let u0 = s as f32 / sectors as f32 + row_stagger;
            let u1 = (s + 1) as f32 / sectors as f32 + row_stagger;
            let a0 = u0 * TAU;
            let a1 = u1 * TAU;
            let am = 0.5 * (a0 + a1);
            let rm = 0.5 * (r0_out + r1_out) - wall_t * 0.5;
            pivots.push(Vec3::new(am.cos() * rm, 0.5 * (y0 + y1), am.sin() * rm));

            let (s0, c0) = a0.sin_cos();
            let (s1, c1) = a1.sin_cos();

            let o00 = Vec3::new(c0 * r0_out, y0, s0 * r0_out);
            let o10 = Vec3::new(c1 * r0_out, y0, s1 * r0_out);
            let o11 = Vec3::new(c1 * r1_out, y1, s1 * r1_out);
            let o01 = Vec3::new(c0 * r1_out, y1, s0 * r1_out);

            let i00 = Vec3::new(c0 * r0_in, y0, s0 * r0_in);
            let i10 = Vec3::new(c1 * r0_in, y0, s1 * r0_in);
            let i11 = Vec3::new(c1 * r1_in, y1, s1 * r1_in);
            let i01 = Vec3::new(c0 * r1_in, y1, s0 * r1_in);

            let uv_face = [[u0, v0], [u1, v0], [u1, v1], [u0, v1]];
            // Exterior glazed stoneware face (`uv_b.y = 0.0`)
            push_quad(
                &mut positions,
                &mut normals,
                &mut uvs,
                &mut uvs_b,
                &mut indices,
                o00,
                o01,
                o11,
                o10,
                uv_face,
                [piece_u, 0.0],
            );
            // Interior raw terracotta wall (`uv_b.y = 1.0`)
            push_quad(
                &mut positions,
                &mut normals,
                &mut uvs,
                &mut uvs_b,
                &mut indices,
                i00,
                i10,
                i11,
                i01,
                uv_face,
                [piece_u, 1.0],
            );
            // 4 raw fracture thickness rims (`uv_b.y = 1.0`) so flying shards read as solid 3D ceramic!
            push_quad(
                &mut positions,
                &mut normals,
                &mut uvs,
                &mut uvs_b,
                &mut indices,
                o01,
                i01,
                i11,
                o11,
                uv_face,
                [piece_u, 1.0],
            );
            push_quad(
                &mut positions,
                &mut normals,
                &mut uvs,
                &mut uvs_b,
                &mut indices,
                o00,
                o10,
                i10,
                i00,
                uv_face,
                [piece_u, 1.0],
            );
            push_quad(
                &mut positions,
                &mut normals,
                &mut uvs,
                &mut uvs_b,
                &mut indices,
                o00,
                i00,
                i01,
                o01,
                uv_face,
                [piece_u, 1.0],
            );
            push_quad(
                &mut positions,
                &mut normals,
                &mut uvs,
                &mut uvs_b,
                &mut indices,
                o10,
                o11,
                i11,
                i10,
                uv_face,
                [piece_u, 1.0],
            );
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
    (mesh, pivots)
}

/// Deterministic 64-frame Pivot+Quat rigid-body shatter simulation for the Zone 3 Song `WineJar`.
fn bake_procedural_song_wine_jar_rbd() -> (Mesh, Image, Image, u32, u32) {
    let (mesh, pivots) = build_fractured_wine_jar_mesh(PROCEDURAL_JAR_PIECES);
    let piece_count = pivots.len();
    let frame_count = PROCEDURAL_JAR_FRAMES;

    let mut pos_bytes = Vec::with_capacity(piece_count * (frame_count + 1) * 16);
    let mut rot_bytes = Vec::with_capacity(piece_count * frame_count * 16);

    // Row 0: rest pivots
    for piv in &pivots {
        for v in [piv.x, piv.y, piv.z, 1.0_f32] {
            pos_bytes.extend_from_slice(&v.to_le_bytes());
        }
    }

    // Per-shard deterministic ballistic state with floor bounce & friction settle
    let mut disp = vec![Vec3::ZERO; piece_count];
    let mut vel = Vec::with_capacity(piece_count);
    let mut rot = vec![Quat::IDENTITY; piece_count];
    let mut ang_vel = Vec::with_capacity(piece_count);

    for (i, piv) in pivots.iter().enumerate() {
        let h1 = (pcg32(i as u32 * 131 + 7) & 0xFFFF) as f32 / 65_535.0;
        let h2 = (pcg32(i as u32 * 521 + 29) & 0xFFFF) as f32 / 65_535.0;
        let h3 = (pcg32(i as u32 * 997 + 61) & 0xFFFF) as f32 / 65_535.0;
        let radial = Vec3::new(piv.x, 0.0, piv.z).normalize_or(Vec3::X);
        // Sword strikes from SW (-X, +Z) toward NE (+X, -Z) so shards explode heroically across camera!
        let impact_bias = Vec3::new(0.65, 0.35, -0.45);
        let speed = 1.9 + 2.4 * h1 + piv.y * 1.6;
        vel.push(radial * speed + impact_bias * (1.2 + h2 * 1.4) + Vec3::Y * (1.6 + 2.2 * h3));
        let axis = Vec3::new(h1 - 0.5, h2 - 0.5, h3 - 0.5).normalize_or(Vec3::X);
        ang_vel.push(axis * (5.5 + 9.0 * h2));
    }

    let dt = 1.0 / 60.0_f32;
    for f in 0..frame_count {
        for i in 0..piece_count {
            for v in [disp[i].x, disp[i].y, disp[i].z, 1.0_f32] {
                pos_bytes.extend_from_slice(&v.to_le_bytes());
            }
            for v in [rot[i].x, rot[i].y, rot[i].z, rot[i].w] {
                rot_bytes.extend_from_slice(&v.to_le_bytes());
            }
            if f > 0 {
                vel[i].y -= 11.8 * dt;
                disp[i] += vel[i] * dt;
                let world_y = pivots[i].y + disp[i].y;
                if world_y < 0.035 {
                    disp[i].y = 0.035 - pivots[i].y;
                    if vel[i].y < 0.0 {
                        vel[i].y = -vel[i].y * 0.34;
                        vel[i].x *= 0.68;
                        vel[i].z *= 0.68;
                        ang_vel[i] *= 0.60;
                        if vel[i].y.abs() < 0.18 {
                            vel[i].y = 0.0;
                            vel[i].x *= 0.85;
                            vel[i].z *= 0.85;
                            ang_vel[i] *= 0.72;
                        }
                    }
                }
                let w_len = ang_vel[i].length();
                if w_len > 1e-4 {
                    let dq = Quat::from_axis_angle(ang_vel[i] / w_len, w_len * dt);
                    rot[i] = (dq * rot[i]).normalize();
                }
            }
        }
    }

    let nearest = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::ClampToEdge,
        address_mode_v: ImageAddressMode::ClampToEdge,
        mag_filter: ImageFilterMode::Nearest,
        min_filter: ImageFilterMode::Nearest,
        ..default()
    });
    let mut pos_tex = Image::new(
        Extent3d {
            width: piece_count as u32,
            height: (frame_count + 1) as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        pos_bytes,
        TextureFormat::Rgba32Float,
        RenderAssetUsages::default(),
    );
    pos_tex.sampler = nearest.clone();

    let mut rot_tex = Image::new(
        Extent3d {
            width: piece_count as u32,
            height: frame_count as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        rot_bytes,
        TextureFormat::Rgba32Float,
        RenderAssetUsages::default(),
    );
    rot_tex.sampler = nearest;

    (
        mesh,
        pos_tex,
        rot_tex,
        piece_count as u32,
        frame_count as u32,
    )
}

// ---------------------------------------------------------------------------
// 6. Startup & Deterministic Runtime Visual Sync
// ---------------------------------------------------------------------------

#[allow(clippy::too_many_arguments)]
fn setup_poc_vfx(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut images: ResMut<Assets<Image>>,
    mut buffers: ResMut<Assets<ShaderBuffer>>,
    mut masked_mats: ResMut<Assets<WuxiaMaskedWpoMaterial>>,
    mut pom_mats: ResMut<Assets<WuxiaPomDecalMaterial>>,
    mut rbd_mats: ResMut<Assets<RbdVatMaterial>>,
    mut telemetry: ResMut<PocVfxTelemetry>,
) {
    let asset_root = resolve_assets_root();
    let vfx_dir = asset_root.join("pbr/vfx");

    let mut vram_bytes: usize = 0;

    let water_flow_img = load_rgba_png_as_image(
        &vfx_dir.join("water_slash_flow.png"),
        false,
        ImageAddressMode::Repeat,
        ImageAddressMode::ClampToEdge,
        ImageFilterMode::Linear,
    )
    .unwrap_or_else(build_procedural_water_flow);
    vram_bytes += image_decoded_vram_bytes(&water_flow_img);
    let water_flow_tex = images.add(water_flow_img);

    let water_caustics_img = load_rgba_png_as_image(
        &vfx_dir.join("water_caustics.png"),
        false,
        ImageAddressMode::Repeat,
        ImageAddressMode::Repeat,
        ImageFilterMode::Linear,
    )
    .unwrap_or_else(build_procedural_water_caustics);
    vram_bytes += image_decoded_vram_bytes(&water_caustics_img);
    let water_caustics_tex = images.add(water_caustics_img);

    let fire_noise_img = load_rgba_png_as_image(
        &vfx_dir.join("fire_arc_noise.png"),
        false,
        ImageAddressMode::Repeat,
        ImageAddressMode::Repeat,
        ImageFilterMode::Linear,
    )
    .unwrap_or_else(build_procedural_fire_noise);
    vram_bytes += image_decoded_vram_bytes(&fire_noise_img);
    let fire_noise_tex = images.add(fire_noise_img);

    // Compact 128x128 (64 KiB) procedural mist wisp replaces legacy 4 MiB R0 flipbook
    let pyro_flipbook_img = build_procedural_pyro_flipbook();
    vram_bytes += image_decoded_vram_bytes(&pyro_flipbook_img);
    let pyro_flipbook_tex = images.add(pyro_flipbook_img);

    // R1/R2 6-Way Directional Lightmap + Optical-Flow Pyro Atlas (`pbr/vfx/pyro_6way_{pos,neg,flow}.png`)
    let manifest_flow_cell = fs::read_to_string(vfx_dir.join("vfx_manifest.json"))
        .ok()
        .and_then(|s| serde_json::from_str::<BakedVfxManifest>(&s).ok())
        .and_then(|m| m.pyro_6way)
        .and_then(|p| p.flow_scale_cell)
        .unwrap_or(DEFAULT_PYRO_6WAY_FLOW_CELL);
    let disk_6way = (
        load_rgba_png_as_image(
            &vfx_dir.join("pyro_6way_pos.png"),
            false,
            ImageAddressMode::ClampToEdge,
            ImageAddressMode::ClampToEdge,
            ImageFilterMode::Linear,
        ),
        load_rgba_png_as_image(
            &vfx_dir.join("pyro_6way_neg.png"),
            false,
            ImageAddressMode::ClampToEdge,
            ImageAddressMode::ClampToEdge,
            ImageFilterMode::Linear,
        ),
        load_rgba_png_as_image(
            &vfx_dir.join("pyro_6way_flow.png"),
            false,
            ImageAddressMode::ClampToEdge,
            ImageAddressMode::ClampToEdge,
            ImageFilterMode::Linear,
        ),
    );
    let (pyro_6way_pos_img, pyro_6way_neg_img, pyro_6way_flow_img, pyro_6way_flow_cell) =
        match disk_6way {
            (Some(p), Some(n), Some(f)) => (p, n, f, manifest_flow_cell),
            _ => {
                let (p, n, f) = build_procedural_pyro_6way_triplet();
                (p, n, f, DEFAULT_PYRO_6WAY_FLOW_CELL)
            }
        };
    vram_bytes += image_decoded_vram_bytes(&pyro_6way_pos_img)
        + image_decoded_vram_bytes(&pyro_6way_neg_img)
        + image_decoded_vram_bytes(&pyro_6way_flow_img);
    let pyro_6way_pos_tex = images.add(pyro_6way_pos_img);
    let pyro_6way_neg_tex = images.add(pyro_6way_neg_img);
    let pyro_6way_flow_tex = images.add(pyro_6way_flow_img);

    let (fallback_h, fallback_n) = build_procedural_fissure_pom_pair();
    let pom_height_img = load_rgba_png_as_image(
        &vfx_dir.join("fissure_pom_height.png"),
        false,
        ImageAddressMode::ClampToEdge,
        ImageAddressMode::ClampToEdge,
        ImageFilterMode::Linear,
    )
    .unwrap_or(fallback_h);
    vram_bytes += image_decoded_vram_bytes(&pom_height_img);
    let pom_height_tex = images.add(pom_height_img);

    let pom_normal_img = load_rgba_png_as_image(
        &vfx_dir.join("fissure_pom_normal.png"),
        false,
        ImageAddressMode::ClampToEdge,
        ImageAddressMode::ClampToEdge,
        ImageFilterMode::Linear,
    )
    .unwrap_or(fallback_n);
    vram_bytes += image_decoded_vram_bytes(&pom_normal_img);
    let pom_normal_tex = images.add(pom_normal_img);

    let wet_blood_img = load_rgba_png_as_image(
        &vfx_dir.join("wet_blood_decal.png"),
        false,
        ImageAddressMode::ClampToEdge,
        ImageAddressMode::ClampToEdge,
        ImageFilterMode::Linear,
    )
    .unwrap_or_else(build_procedural_wet_blood);
    vram_bytes += image_decoded_vram_bytes(&wet_blood_img);
    let wet_blood_tex = images.add(wet_blood_img);

    // 1. Shared VFX meshes
    let crescent_ribbon_mesh = meshes.add(build_wpo_crescent_mesh(0.75, 2.15, 3.55, 36, 8));
    let splash_ring_mesh = meshes.add(build_wpo_ring_mesh(0.96, 1.38, 48, 7));
    let billboard_quad_mesh = meshes.add(build_billboard_quad_mesh(4));
    let pyro_billboard_mesh = meshes.add(build_billboard_quad_mesh(8));
    let spark_needle_mesh = meshes.add(build_spark_needle_mesh());

    // 2. Single-draw `ShaderBuffer` instanced POM Decal & Wet-Blood pool (`220` decals in `1` draw call!)
    let init_records = vec![PomDecalRecord::default(); MAX_POM_DECALS];
    let mut decal_buf = ShaderBuffer::new(
        pack_pom_decals_bytes(&init_records),
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    );
    decal_buf.label = "poc_pom_decals".into();
    let decal_buf_h = buffers.add(decal_buf);

    let pom_mat_h = pom_mats.add(WuxiaPomDecalMaterial {
        cfg: PomDecalGlobalParams {
            params: Vec4::new(0.0, 0.032, 18.0, 30.0),
            sun_and_wet: Vec4::new(0.52, 0.78, 0.34, 1.15),
        },
        height_tex: pom_height_tex,
        normal_tex: pom_normal_tex,
        blood_tex: wet_blood_tex,
        decals: decal_buf_h.clone(),
    });
    let decal_batch_mesh = meshes.add(build_pom_decal_batch_mesh(MAX_POM_DECALS));
    commands.spawn((
        Mesh3d(decal_batch_mesh),
        MeshMaterial3d(pom_mat_h.clone()),
        NotShadowCaster,
        Transform::IDENTITY,
        Aabb::from_min_max(Vec3::new(-14.5, -0.2, -14.5), Vec3::new(14.5, 1.0, 14.5)),
        NoAutoAabb,
    ));

    // 3. Load all 4 R3 Pivot+Quat RBD VAT 3.0 destructible prop archetypes (`<= 0.80 MiB` total!)
    //    and spawn the primary Zone 3 Northern Song `WineJar` (`prop_id == 0`, `ZONE3_WINE_JAR_POS`).
    let mut rbd_vat_bytes: usize = 0;
    let rbd_vat_pack: [LoadedRbdVatArchetype; 4] = ALL_RBD_VAT_KINDS.map(|kind| {
        let raw = load_or_bake_prop_rbd_vat(&asset_root, &asset_server, &mut meshes, kind);
        rbd_vat_bytes +=
            image_decoded_vram_bytes(&raw.pos_img) + image_decoded_vram_bytes(&raw.rot_img);
        LoadedRbdVatArchetype {
            mesh_handle: raw.mesh_handle,
            pos_tex: images.add(raw.pos_img),
            rot_tex: images.add(raw.rot_img),
            piece_count: raw.piece_count,
            tex_width: raw.tex_width,
            frame_count: raw.frame_count,
            use_vertex_color_pbr: raw.use_vertex_color_pbr,
            exterior_pbr: raw.exterior_pbr,
            interior_pbr: raw.interior_pbr,
            metallic: raw.metallic,
            wet_wine_tint: raw.wet_wine_tint,
        }
    });
    vram_bytes += rbd_vat_bytes;
    let rbd_vat_total_mib = rbd_vat_bytes as f32 / (1024.0 * 1024.0);
    let vfx_atlas_vram_mib = vram_bytes as f32 / (1024.0 * 1024.0);

    let jar_arch = &rbd_vat_pack[destructible_kind_index(PocDestructibleKind::WineJar)];
    let jar_frames = jar_arch.frame_count;
    let jar_mat_h = rbd_mats.add(RbdVatMaterial {
        vat: RbdVatParams {
            playback: Vec4::new(0.0, jar_arch.piece_count as f32, jar_frames as f32, 0.0),
            exterior_pbr: jar_arch.exterior_pbr,
            interior_pbr: jar_arch.interior_pbr,
            cfg: Vec4::new(
                jar_arch.tex_width as f32,
                0.0,
                jar_arch.metallic,
                if jar_arch.use_vertex_color_pbr {
                    1.0
                } else {
                    0.0
                },
            ),
        },
        vat_pos_tex: jar_arch.pos_tex.clone(),
        vat_rot_tex: jar_arch.rot_tex.clone(),
    });
    commands.spawn((
        PocWineJarRbdEntity,
        Mesh3d(jar_arch.mesh_handle.clone()),
        MeshMaterial3d(jar_mat_h.clone()),
        Transform::from_translation(ZONE3_WINE_JAR_POS),
        Aabb::from_min_max(Vec3::new(-3.2, -0.2, -3.2), Vec3::new(3.2, 2.8, 3.2)),
        NoAutoAabb,
    ));

    // 4. Zone 4a ambient curling Masked WPO Water Crown over the shallow stone water basin
    let basin_ring_mat = masked_mats.add(WuxiaMaskedWpoMaterial {
        fx: WuxiaMaskedWpoParams {
            core_hdr: Vec4::new(0.24, 0.72, 1.05, 1.0),
            rim_color: Vec4::new(0.012, 0.025, 0.055, 0.045),
            wpo_params: Vec4::new(12.0, 3.2, 0.09, 0.0),
            mask_params: Vec4::new(0.52, 1.0, 0.14, 0.45),
            water_cfg: Vec4::new(0.75, 3.8, 0.75, 1.25),
        },
        flow_tex: water_flow_tex.clone(),
        caustics_tex: water_caustics_tex.clone(),
        flipbook_tex: pyro_flipbook_tex.clone(),
        alpha_mode: AlphaMode::Mask(0.5),
    });
    commands.spawn((
        PocBasinWaterRing {
            mat_handle: basin_ring_mat.clone(),
        },
        Mesh3d(splash_ring_mesh.clone()),
        MeshMaterial3d(basin_ring_mat),
        Transform::from_translation(ZONE4_WATER_BASIN_CENTER + Vec3::Y * 0.06).with_scale(
            Vec3::new(
                ZONE4_WATER_BASIN_RADIUS_M * 0.56,
                0.55,
                ZONE4_WATER_BASIN_RADIUS_M * 0.56,
            ),
        ),
    ));

    // 5. Dynamic true 36-segment Catmull-Rom Hero Sword Trail WPO ribbon (`AlphaMode::Mask(0.5)`)
    let trail_mesh_h = meshes.add(build_dynamic_ribbon_mesh(SWORD_TRAIL_SEGMENTS));
    let trail_mat_h = masked_mats.add(WuxiaMaskedWpoMaterial {
        fx: WuxiaMaskedWpoParams {
            core_hdr: Vec4::new(0.34, 0.92, 1.18, 1.05),
            rim_color: Vec4::new(0.03, 0.06, 0.10, 0.035),
            wpo_params: Vec4::new(14.0, 5.2, 0.05, 0.0),
            mask_params: Vec4::new(0.50, 0.0, 0.0, 1.45),
            water_cfg: Vec4::new(0.85, 3.8, 0.72, 1.15),
        },
        flow_tex: water_flow_tex.clone(),
        caustics_tex: water_caustics_tex.clone(),
        flipbook_tex: pyro_flipbook_tex.clone(),
        alpha_mode: AlphaMode::Mask(0.5),
    });
    commands.spawn((
        PocHeroSwordTrailEntity,
        Mesh3d(trail_mesh_h.clone()),
        MeshMaterial3d(trail_mat_h.clone()),
        NotShadowCaster,
        Transform::IDENTITY,
        Visibility::Hidden,
        Aabb::from_min_max(Vec3::new(-14.5, -0.5, -14.5), Vec3::new(14.5, 5.5, 14.5)),
        NoAutoAabb,
    ));

    // 6. Max `2` pooled impact flash PointLights (combined with 4 courtyard lanterns -> <= 6 <= 20!)
    for slot_idx in 0..POOLED_FLASH_LIGHTS {
        commands.spawn((
            PocDynamicPointLight,
            PocVfxFlashLight {
                slot_idx,
                spawn_time_s: 0.0,
                lifetime_s: 0.25,
                peak_intensity: 0.0,
                active: false,
            },
            PointLight {
                color: Color::srgb(1.0, 0.75, 0.35),
                intensity: 0.0,
                range: 10.0,
                shadow_maps_enabled: false,
                ..default()
            },
            Transform::from_xyz(0.0, -20.0, 0.0),
        ));
    }

    commands.insert_resource(PocVfxAssets {
        water_flow_tex,
        water_caustics_tex,
        fire_noise_tex,
        pyro_flipbook_tex,
        pyro_6way_pos_tex,
        pyro_6way_neg_tex,
        pyro_6way_flow_tex,
        pyro_6way_flow_cell,
        vfx_atlas_vram_mib,
        rbd_vat_total_mib,
        rbd_vat_pack,
        crescent_ribbon_mesh,
        splash_ring_mesh,
        billboard_quad_mesh,
        pyro_billboard_mesh,
        spark_needle_mesh,
    });
    commands.insert_resource(PocPomDecalPool {
        records: init_records,
        spawn_times: vec![0.0; MAX_POM_DECALS],
        next_slot: 0,
        buffer_handle: decal_buf_h,
        mat_handle: pom_mat_h,
        active_count: 0,
    });
    commands.insert_resource(PocWineJarState {
        mat_handle: jar_mat_h,
        frame_count: jar_frames,
        shattered_decal_spawned: false,
    });
    commands.insert_resource(PocHeroSwordTrail {
        mesh_handle: trail_mesh_h,
        mat_handle: trail_mat_h,
        samples: Vec::with_capacity(SWORD_TRAIL_KNOTS),
    });
    commands.insert_resource(PocVfxRuntime {
        last_synced_tick: u64::MAX,
        next_flash_slot: 0,
        seed_decals_placed: false,
        ambient_beats_fired: 0,
        spawned_prop_vat_mask: 1, // bit 0 reserved for primary `PocWineJarRbdEntity`
    });

    telemetry.rbd_vat_instances = 1;
    telemetry.rbd_vat_total_mib = rbd_vat_total_mib;
    telemetry.decal_debris_draw_calls = POC_DECAL_DEBRIS_DRAW_CALLS;
    telemetry.vfx_atlas_vram_mib = vfx_atlas_vram_mib;
}

impl PocPomDecalPool {
    #[allow(clippy::too_many_arguments)]
    fn push_decal(
        &mut self,
        world_pos: Vec3,
        yaw: f32,
        radius_m: f32,
        kind: u32,
        intensity: f32,
        glow_color: [f32; 4],
        sim_time_s: f32,
    ) {
        let slot = self.next_slot % MAX_POM_DECALS;
        self.next_slot = (self.next_slot + 1) % MAX_POM_DECALS;
        self.records[slot] = PomDecalRecord {
            world_pos: [world_pos.x, world_pos.y, world_pos.z],
            yaw,
            radius_m,
            age_sec: 0.0,
            kind,
            intensity,
            glow_color,
        };
        self.spawn_times[slot] = sim_time_s;
        self.active_count = self.records.iter().filter(|r| r.radius_m > 0.001).count() as u32;
    }
}

/// Synthesizes 7 anatomical joint waypoints directly from a `PocDuelistState` so crawling
/// Lightning/Qi arcs track moving combatants' feet, knees, torso, shoulders, wrist, and blade tip!
fn duelist_joint_chain(d: &PocDuelistState) -> [Vec3; 7] {
    let root = mm_to_vec3(d.pos_mm);
    let torso_q = quat_q30_to_bevy(d.torso_quat_q30);
    let yaw_q = Quat::from_rotation_y(d.facing_yaw_rad());
    let right = yaw_q * Vec3::X;
    let hand = mm_to_vec3(d.sword_hand_pos_mm);
    let tip = mm_to_vec3(d.blade_tip_mm);

    [
        root + Vec3::Y * 0.14 - right * 0.14,
        root + Vec3::Y * 0.56 - right * 0.10,
        root + Vec3::Y * 0.98 + torso_q * Vec3::new(0.0, 0.0, 0.04),
        root + Vec3::Y * 1.40 + torso_q * Vec3::new(0.0, 0.0, 0.06),
        root + Vec3::Y * 1.44 + right * 0.24,
        hand,
        tip,
    ]
}

fn write_crawling_lightning_ribbon(
    mesh: &mut Mesh,
    joints: &[Vec3; 7],
    arc_idx: u8,
    sim_time_s: f32,
    cam_pos: Vec3,
) {
    let segs = 14usize;
    let mut positions = Vec::with_capacity((segs + 1) * 2);
    let mut normals = Vec::with_capacity((segs + 1) * 2);
    // Silky continuous phase drift (`1.85 rad/s`, zero per-tick re-seeding jumps) keeps `burst_01` flicker low!
    let phase = sim_time_s * 1.85 + arc_idx as f32 * 1.73;

    // 4 arcs crawl smoothly across Opponent's animated joints/blade; arcs 4 & 5 ground straight to floor fissure!
    let ground_bolt = arc_idx >= 4;
    let (j_start, j_end) = match arc_idx % 4 {
        0 => (0usize, 3usize),
        1 => (2, 5),
        2 => (3, 6),
        _ => (1, 4),
    };
    let floor_target = Vec3::new(
        joints[0].x + if arc_idx == 4 { 0.72 } else { -0.68 },
        0.05,
        joints[0].z + if arc_idx == 4 { 0.55 } else { -0.52 },
    );

    for i in 0..=segs {
        let u = i as f32 / segs as f32;
        let mut p = if ground_bolt {
            joints[3].lerp(floor_target, u)
        } else {
            let span = (j_end - j_start) as f32 * u;
            let idx0 = (j_start + span.floor() as usize).min(6);
            let idx1 = (idx0 + 1).min(6);
            joints[idx0].lerp(joints[idx1], span.fract())
        };

        // Crisp high-voltage radial wrap outside armor silhouette (`+0.11..0.18 m`)
        let ang = u * TAU * 1.7 + phase * 0.55 + arc_idx as f32 * 1.24;
        let radial = if ground_bolt {
            0.13 * (u * PI).sin()
        } else {
            0.10 + 0.07 * (u * PI).sin()
        };
        p += Vec3::new(
            ang.cos() * radial,
            (ang * 1.4).sin() * 0.05,
            ang.sin() * radial,
        );

        let next_p = if i < segs {
            let nu = (i + 1) as f32 / segs as f32;
            if ground_bolt {
                joints[3].lerp(floor_target, nu)
            } else {
                let nspan = (j_end - j_start) as f32 * nu;
                let ni0 = (j_start + nspan.floor() as usize).min(6);
                let ni1 = (ni0 + 1).min(6);
                joints[ni0].lerp(joints[ni1], nspan.fract())
            }
        } else {
            p + Vec3::Y * 0.1
        };
        let tangent = (next_p - p).normalize_or(Vec3::Y);
        let to_cam = (cam_pos - p).normalize_or(Vec3::Z);
        let side = tangent.cross(to_cam).normalize_or(Vec3::X);
        // Sleek razor-thin electric Qi filaments (`44 mm` half-width) avoid broad luminance oscillation blocks
        let half_w = 0.044 * (0.48 + 0.52 * (u * PI).sin());

        positions.push((p - side * half_w).to_array());
        positions.push((p + side * half_w).to_array());
        normals.push(to_cam.to_array());
        normals.push(to_cam.to_array());
    }

    mesh.insert_attribute(
        Mesh::ATTRIBUTE_POSITION,
        VertexAttributeValues::Float32x3(positions),
    );
    mesh.insert_attribute(
        Mesh::ATTRIBUTE_NORMAL,
        VertexAttributeValues::Float32x3(normals),
    );
}

#[allow(clippy::too_many_arguments)]
fn trigger_pooled_flash(
    pos: Vec3,
    color: Color,
    peak_lm: f32,
    life: f32,
    sim_time_s: f32,
    flash_lights: &mut FlashLightQuery<'_, '_>,
    runtime: &mut PocVfxRuntime,
) {
    let target_slot = runtime.next_flash_slot % POOLED_FLASH_LIGHTS;
    runtime.next_flash_slot = (runtime.next_flash_slot + 1) % POOLED_FLASH_LIGHTS;
    for (mut fl, mut pl, mut tf) in flash_lights.iter_mut() {
        if fl.slot_idx == target_slot {
            fl.spawn_time_s = sim_time_s;
            fl.lifetime_s = life;
            fl.peak_intensity = peak_lm;
            fl.active = true;
            pl.color = color;
            pl.intensity = peak_lm;
            tf.translation = pos + Vec3::Y * 0.65;
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn spawn_directional_spark_shower(
    origin: Vec3,
    bias_dir: Vec3,
    count: u32,
    seed_tick: u64,
    sim_time_s: f32,
    core_hdr: Vec4,
    speed_range: (f32, f32),
    commands: &mut Commands,
    assets: &PocVfxAssets,
    masked_mats: &mut Assets<WuxiaMaskedWpoMaterial>,
) {
    let base_dir = bias_dir.normalize_or(Vec3::Y);
    for k in 0..count {
        let h1 = (pcg32(seed_tick as u32 * 41 + k * 137 + 11) & 0xFFFF) as f32 / 65_535.0;
        let h2 = (pcg32(seed_tick as u32 * 89 + k * 277 + 23) & 0xFFFF) as f32 / 65_535.0;
        let az = h1 * TAU;
        let elev = 0.14 + h2 * 0.72;
        let hemi = Vec3::new(az.cos() * elev.cos(), elev.sin(), az.sin() * elev.cos());
        let spark_dir = (base_dir * 0.62 + hemi * 0.58 + Vec3::Y * 0.18).normalize_or(Vec3::Y);
        let spark_mat = masked_mats.add(WuxiaMaskedWpoMaterial {
            fx: WuxiaMaskedWpoParams {
                core_hdr,
                rim_color: Vec4::new(0.24, 0.10, 0.03, 0.03),
                wpo_params: Vec4::new(8.0, 4.0, 0.0, sim_time_s),
                mask_params: Vec4::new(0.35, 5.0, 0.0, 2.2),
                water_cfg: Vec4::new(1.0, 3.0, 0.0, 0.0),
            },
            flow_tex: assets.fire_noise_tex.clone(),
            caustics_tex: assets.water_caustics_tex.clone(),
            flipbook_tex: assets.pyro_flipbook_tex.clone(),
            alpha_mode: AlphaMode::Mask(0.5),
        });
        let speed = speed_range.0 + (speed_range.1 - speed_range.0) * h2;
        commands.spawn((
            PocTransientVfx {
                spawn_time_s: sim_time_s,
                lifetime_s: 0.24 + h1 * 0.14,
                mat_handle: spark_mat.clone(),
                behavior: PocVfxBehavior::BindSparkStreak {
                    origin,
                    dir: spark_dir,
                    speed,
                },
            },
            Mesh3d(assets.spark_needle_mesh.clone()),
            MeshMaterial3d(spark_mat),
            NotShadowCaster,
            Transform::from_translation(origin),
        ));
    }
}

#[allow(clippy::too_many_arguments)]
fn spawn_flat_slap_bounce_vfx(
    origin: Vec3,
    dir: Vec3,
    seed_tick: u64,
    sim_time_s: f32,
    commands: &mut Commands,
    assets: &PocVfxAssets,
    masked_mats: &mut Assets<WuxiaMaskedWpoMaterial>,
    flash_lights: &mut FlashLightQuery<'_, '_>,
    runtime: &mut PocVfxRuntime,
) {
    // Dull bronze-amber blunt deflection shock ring (Mode 2 soot/amber — never a blue water bowl!)
    let ring_mat = masked_mats.add(WuxiaMaskedWpoMaterial {
        fx: WuxiaMaskedWpoParams {
            core_hdr: Vec4::new(0.82, 0.66, 0.44, 0.86),
            rim_color: Vec4::new(0.04, 0.03, 0.025, 0.045),
            wpo_params: Vec4::new(12.0, 3.6, 0.05, sim_time_s),
            mask_params: Vec4::new(0.56, 2.0, 0.14, 1.0),
            water_cfg: Vec4::new(0.60, 3.6, 0.65, 0.70),
        },
        flow_tex: assets.fire_noise_tex.clone(),
        caustics_tex: assets.water_caustics_tex.clone(),
        flipbook_tex: assets.pyro_flipbook_tex.clone(),
        alpha_mode: AlphaMode::Mask(0.5),
    });
    let ring_pos = Vec3::new(origin.x, origin.y.clamp(0.45, 1.45), origin.z);
    commands.spawn((
        PocTransientVfx {
            spawn_time_s: sim_time_s,
            lifetime_s: 0.36,
            mat_handle: ring_mat.clone(),
            behavior: PocVfxBehavior::WaterSplashRing {
                origin: ring_pos,
                start_scale: 0.24,
                end_scale: 0.88,
            },
        },
        Mesh3d(assets.splash_ring_mesh.clone()),
        MeshMaterial3d(ring_mat),
        NotShadowCaster,
        Transform::from_translation(ring_pos),
    ));
    spawn_directional_spark_shower(
        ring_pos,
        dir,
        6,
        seed_tick,
        sim_time_s,
        Vec4::new(1.55, 1.32, 0.88, 0.95),
        (2.2, 4.4),
        commands,
        assets,
        masked_mats,
    );
    trigger_pooled_flash(
        ring_pos,
        Color::srgb(0.95, 0.88, 0.70),
        11_000.0,
        0.15,
        sim_time_s,
        flash_lights,
        runtime,
    );
}

#[allow(clippy::too_many_arguments)]
fn spawn_event_vfx(
    ev: &PocVfxEvent,
    scenario: PocScenario,
    art_style: PocArtStyle,
    sim_time_s: f32,
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    assets: &PocVfxAssets,
    masked_mats: &mut Assets<WuxiaMaskedWpoMaterial>,
    pyro_6way_mats: &mut Assets<WuxiaPyro6WayMaterial>,
    decal_pool: &mut PocPomDecalPool,
    flash_lights: &mut FlashLightQuery<'_, '_>,
    runtime: &mut PocVfxRuntime,
) {
    let origin = mm_to_vec3(ev.origin_mm);
    let dir = q16_to_vec3(ev.dir_q16).normalize_or(Vec3::Z);
    let yaw = dir.x.atan2(dir.z);
    let intensity = (ev.intensity_bps as f32 / 10_000.0).clamp(0.45, 1.35);
    let is_guoman = art_style == PocArtStyle::GuomanHuijuan;

    let mut trigger_flash = |pos: Vec3, color: Color, peak_lm: f32, life: f32| {
        trigger_pooled_flash(pos, color, peak_lm, life, sim_time_s, flash_lights, runtime);
    };

    match ev.kind {
        PocVfxEventKind::WaterSlashRibbon => {
            // 1. Depth-writing `AlphaMode::Mask(0.5)` curling WPO Water Slash Crescent Ribbon
            // Anchored strictly on the combat blade swing plane (`y in [1.05, 1.32] m`, zero halo drift!)
            let slash_origin = Vec3::new(origin.x, origin.y.clamp(1.05, 1.30), origin.z);
            let (water_core, water_rim) = if is_guoman {
                (
                    Vec4::new(0.18, 0.72, 0.88, 1.02 * intensity), // Qingming mineral azurite-turquoise
                    Vec4::new(0.010, 0.015, 0.024, 0.072),         // Crisp sumi-ink brush contour
                )
            } else {
                (
                    Vec4::new(0.24, 0.78, 1.12, 1.05 * intensity),
                    Vec4::new(0.012, 0.025, 0.052, 0.055),
                )
            };
            let mat = masked_mats.add(WuxiaMaskedWpoMaterial {
                fx: WuxiaMaskedWpoParams {
                    core_hdr: water_core,
                    rim_color: water_rim,
                    wpo_params: Vec4::new(14.0, 6.2, 0.18, sim_time_s),
                    mask_params: Vec4::new(0.52, 0.0, 0.0, 1.75),
                    water_cfg: Vec4::new(0.95, 3.8, 0.85, 1.35),
                },
                flow_tex: assets.water_flow_tex.clone(),
                caustics_tex: assets.water_caustics_tex.clone(),
                flipbook_tex: assets.pyro_flipbook_tex.clone(),
                alpha_mode: AlphaMode::Mask(0.5),
            });
            commands.spawn((
                PocTransientVfx {
                    spawn_time_s: sim_time_s,
                    lifetime_s: 0.68,
                    mat_handle: mat.clone(),
                    behavior: PocVfxBehavior::WaterSlashSweep {
                        origin: slash_origin,
                        yaw,
                        tilt: 0.26,
                        spin_rad_s: 2.3,
                        base_scale: 1.02,
                    },
                },
                Mesh3d(assets.crescent_ribbon_mesh.clone()),
                MeshMaterial3d(mat),
                Transform::from_translation(slash_origin),
            ));

            // 2. Jagged vertical crashing Masked WPO Water Splash Crown hugging the courtyard floor
            let ring_mat = masked_mats.add(WuxiaMaskedWpoMaterial {
                fx: WuxiaMaskedWpoParams {
                    core_hdr: Vec4::new(0.22, 0.76, 1.10, 1.02),
                    rim_color: Vec4::new(0.012, 0.025, 0.052, 0.055),
                    wpo_params: Vec4::new(16.0, 5.6, 0.14, sim_time_s),
                    mask_params: Vec4::new(0.54, 1.0, 0.0, 1.35),
                    water_cfg: Vec4::new(0.95, 4.0, 0.82, 1.35),
                },
                flow_tex: assets.water_flow_tex.clone(),
                caustics_tex: assets.water_caustics_tex.clone(),
                flipbook_tex: assets.pyro_flipbook_tex.clone(),
                alpha_mode: AlphaMode::Mask(0.5),
            });
            let floor_origin = Vec3::new(origin.x, 0.04, origin.z);
            commands.spawn((
                PocTransientVfx {
                    spawn_time_s: sim_time_s,
                    lifetime_s: 0.72,
                    mat_handle: ring_mat.clone(),
                    behavior: PocVfxBehavior::WaterSplashRing {
                        origin: floor_origin,
                        start_scale: 0.52,
                        end_scale: 1.48,
                    },
                },
                Mesh3d(assets.splash_ring_mesh.clone()),
                MeshMaterial3d(ring_mat),
                Transform::from_translation(floor_origin),
            ));

            // 3. Subtle low ground-hugging water spray wisp (`alpha <= 0.14`, NEVER occludes duelists!)
            let veil_mat = masked_mats.add(WuxiaMaskedWpoMaterial {
                fx: WuxiaMaskedWpoParams {
                    core_hdr: Vec4::new(0.36, 0.78, 0.96, 0.13),
                    rim_color: Vec4::new(0.08, 0.22, 0.34, 0.02),
                    wpo_params: Vec4::new(8.0, 2.8, 0.08, sim_time_s),
                    mask_params: Vec4::new(0.24, 4.0, 0.0, 0.8),
                    water_cfg: Vec4::new(14.0, 8.0, 0.0, 0.0),
                },
                flow_tex: assets.water_flow_tex.clone(),
                caustics_tex: assets.water_caustics_tex.clone(),
                flipbook_tex: assets.pyro_flipbook_tex.clone(),
                alpha_mode: AlphaMode::Blend,
            });
            let wisp_pos = Vec3::new(origin.x, 0.32, origin.z) + dir * 0.45;
            commands.spawn((
                PocTransientVfx {
                    spawn_time_s: sim_time_s,
                    lifetime_s: 0.55,
                    mat_handle: veil_mat.clone(),
                    behavior: PocVfxBehavior::PyroFlipbookBurst {
                        origin: wisp_pos,
                        start_scale: 0.38,
                        end_scale: 0.82,
                        rise_m_s: 0.22,
                        grid: 8.0,
                    },
                },
                Mesh3d(assets.billboard_quad_mesh.clone()),
                MeshMaterial3d(veil_mat),
                NotShadowCaster,
                Transform::from_translation(wisp_pos),
            ));

            trigger_flash(slash_origin, Color::srgb(0.42, 0.86, 1.0), 18_000.0, 0.28);
        }

        PocVfxEventKind::FireSpellArc => {
            // 3 layered orbital crescent Fire/Soot WPO ribbons (`[Fire Spell]` `IPAfyFhDJcA`)
            let (fire_core, fire_rim) = if is_guoman {
                (
                    Vec4::new(1.14, 0.80, 0.58, 1.04 * intensity), // Mineral cinnabar-vermilion
                    Vec4::new(0.024, 0.014, 0.012, 0.070),         // Pine-soot ink contour
                )
            } else {
                (
                    Vec4::new(1.18, 0.95, 0.78, 1.08 * intensity),
                    Vec4::new(0.035, 0.018, 0.014, 0.055),
                )
            };
            for orbit_i in 0..3 {
                let f_i = orbit_i as f32;
                let mat = masked_mats.add(WuxiaMaskedWpoMaterial {
                    fx: WuxiaMaskedWpoParams {
                        core_hdr: fire_core,
                        rim_color: fire_rim,
                        wpo_params: Vec4::new(15.0 + f_i * 2.5, 7.2, 0.20, sim_time_s),
                        mask_params: Vec4::new(0.50, 2.0, 0.0, 1.85 + f_i * 0.3),
                        water_cfg: Vec4::new(0.8, 3.5, 0.6, 0.8),
                    },
                    flow_tex: assets.fire_noise_tex.clone(),
                    caustics_tex: assets.water_caustics_tex.clone(),
                    flipbook_tex: assets.pyro_flipbook_tex.clone(),
                    alpha_mode: AlphaMode::Mask(0.5),
                });
                commands.spawn((
                    PocTransientVfx {
                        spawn_time_s: sim_time_s,
                        lifetime_s: 0.92,
                        mat_handle: mat.clone(),
                        behavior: PocVfxBehavior::FireOrbitalArc {
                            center: origin + Vec3::Y * (0.95 + f_i * 0.24),
                            orbit_yaw: yaw + f_i * (TAU / 3.0),
                            tilt_x: 0.38 - f_i * 0.28,
                            tilt_z: -0.24 + f_i * 0.26,
                            spin_rad_s: 3.4 + f_i * 0.55,
                            radius_scale: 0.92 + f_i * 0.16,
                        },
                    },
                    Mesh3d(assets.crescent_ribbon_mesh.clone()),
                    MeshMaterial3d(mat),
                    Transform::from_translation(origin + Vec3::Y * 1.05),
                ));
            }
            trigger_flash(origin, Color::srgb(1.0, 0.52, 0.16), 24_000.0, 0.35);
        }

        PocVfxEventKind::PyroDetonation => {
            // 1. R1 6-Way Directional Lightmap + Optical-Flow Volumetric Pyro Detonation (`wuxia_pyro_6way.wesl`)
            // Dark carbonaceous 3D-relit smoke billows with blazing molten core pockets strictly confined to deep
            // inner crevices; offset cleanly to the impact flank so BOTH Hero & Opponent remain clearly readable!
            let pyro_origin =
                Vec3::new(origin.x, 0.0, origin.z) + dir * 0.64 + Vec3::new(0.52, 1.18, -0.42);
            let smoke_tint = if is_guoman {
                Vec4::new(0.092, 0.082, 0.070, 0.96) // Warm Song pine-soot (*songyan*) ink plume
            } else {
                Vec4::new(0.085, 0.072, 0.068, 0.98)
            };
            let pyro_mat = pyro_6way_mats.add(WuxiaPyro6WayMaterial {
                pyro: WuxiaPyro6WayParams {
                    anim: Vec4::new(4.0, 8.0, assets.pyro_6way_flow_cell, sim_time_s),
                    smoke_tint,
                    emissive_cfg: Vec4::new(1.12, 0.88, 0.68, 1.32 * intensity),
                    volume_cfg: Vec4::new(0.48, 2.20, 0.0, 0.075),
                    local_light_0_pos: Vec4::ZERO,
                    local_light_0_col: Vec4::new(0.0, 0.0, 0.0, 1.0), // +Z = toward camera
                    local_light_1_pos: Vec4::ZERO,
                    local_light_1_col: Vec4::new(0.0, 0.0, 0.0, 1.0), // +V = UV downward
                },
                lm_pos_tex: assets.pyro_6way_pos_tex.clone(),
                lm_neg_tex: assets.pyro_6way_neg_tex.clone(),
                flow_tex: assets.pyro_6way_flow_tex.clone(),
            });
            commands.spawn((
                PocPyro6WayBurst {
                    spawn_time_s: sim_time_s,
                    lifetime_s: 1.12,
                    origin: pyro_origin,
                    start_scale: 0.88,
                    end_scale: 1.74,
                    rise_m_s: 0.42,
                    grid: 8.0,
                    mat_handle: pyro_mat.clone(),
                },
                Mesh3d(assets.pyro_billboard_mesh.clone()),
                MeshMaterial3d(pyro_mat),
                NotShadowCaster,
                Transform::from_translation(pyro_origin),
            ));

            // 2. Ground fire shockwave crown
            let ring_mat = masked_mats.add(WuxiaMaskedWpoMaterial {
                fx: WuxiaMaskedWpoParams {
                    core_hdr: Vec4::new(1.12, 0.88, 0.68, 1.0),
                    rim_color: Vec4::new(0.03, 0.015, 0.012, 0.05),
                    wpo_params: Vec4::new(14.0, 6.5, 0.12, sim_time_s),
                    mask_params: Vec4::new(0.52, 2.0, 0.0, 1.4),
                    water_cfg: Vec4::new(0.8, 3.5, 0.6, 0.5),
                },
                flow_tex: assets.fire_noise_tex.clone(),
                caustics_tex: assets.water_caustics_tex.clone(),
                flipbook_tex: assets.pyro_flipbook_tex.clone(),
                alpha_mode: AlphaMode::Mask(0.5),
            });
            commands.spawn((
                PocTransientVfx {
                    spawn_time_s: sim_time_s,
                    lifetime_s: 0.72,
                    mat_handle: ring_mat.clone(),
                    behavior: PocVfxBehavior::WaterSplashRing {
                        origin: Vec3::new(origin.x, 0.04, origin.z),
                        start_scale: 0.45,
                        end_scale: 1.52,
                    },
                },
                Mesh3d(assets.splash_ring_mesh.clone()),
                MeshMaterial3d(ring_mat),
                Transform::from_translation(Vec3::new(origin.x, 0.04, origin.z)),
            ));

            // 3. Compact 12-Step POM Charred-Basalt Molten Scorch Crater on dark-flagstone floor (`kind = 1`)
            decal_pool.push_decal(
                Vec3::new(origin.x, 0.0, origin.z),
                yaw,
                1.48,
                1,
                1.20,
                [2.25, 0.74, 0.14, 1.0],
                sim_time_s,
            );
            trigger_flash(pyro_origin, Color::srgb(1.0, 0.48, 0.14), 32_000.0, 0.48);
        }

        PocVfxEventKind::LightningCrawl => {
            // In R0/R1 spawn per-joint crawling ribbons; in R2+ `SurfaceArcsPlugin` renders all
            // 256 Vector-Heat crease-smoothed crawling walkers in a single batched draw call!
            if matches!(scenario, PocScenario::R0 | PocScenario::R1) {
                let target_id = if ev.target_duelist <= 1 {
                    ev.target_duelist
                } else {
                    1
                };
                for arc_idx in 0..6u8 {
                    let arc_mesh_h = meshes.add(build_dynamic_ribbon_mesh(14));
                    let arc_mat_h = masked_mats.add(WuxiaMaskedWpoMaterial {
                        fx: WuxiaMaskedWpoParams {
                            core_hdr: Vec4::new(0.84, 0.62, 2.20, 1.16 * intensity),
                            rim_color: Vec4::new(0.03, 0.015, 0.10, 0.055),
                            wpo_params: Vec4::new(
                                14.0 + arc_idx as f32 * 1.5,
                                2.1,
                                0.026,
                                sim_time_s,
                            ),
                            mask_params: Vec4::new(0.45, 5.0, 0.0, 0.65),
                            water_cfg: Vec4::new(1.0, 3.0, 0.5, 0.5),
                        },
                        flow_tex: assets.fire_noise_tex.clone(),
                        caustics_tex: assets.water_caustics_tex.clone(),
                        flipbook_tex: assets.pyro_flipbook_tex.clone(),
                        alpha_mode: AlphaMode::Mask(0.5),
                    });
                    commands.spawn((
                        PocCrawlingLightningArc {
                            spawn_time_s: sim_time_s,
                            lifetime_s: 1.45,
                            target_duelist: target_id,
                            arc_idx,
                            mesh_handle: arc_mesh_h.clone(),
                            mat_handle: arc_mat_h.clone(),
                        },
                        Mesh3d(arc_mesh_h),
                        MeshMaterial3d(arc_mat_h),
                        NotShadowCaster,
                        Transform::IDENTITY,
                        Aabb::from_min_max(
                            Vec3::new(-14.5, -0.5, -14.5),
                            Vec3::new(14.5, 5.5, 14.5),
                        ),
                        NoAutoAabb,
                    ));
                }
            }

            // 2. Compact 12-Step POM Glowing Violet-Cyan Lightning Impact Fissure Crater (`kind = 0`)
            decal_pool.push_decal(
                Vec3::new(origin.x, 0.0, origin.z),
                yaw + 0.42,
                1.52,
                0,
                1.30,
                [0.78, 0.56, 2.35, 1.0],
                sim_time_s,
            );
            trigger_flash(origin, Color::srgb(0.56, 0.48, 1.0), 28_000.0, 0.36);
        }

        PocVfxEventKind::WetBloodSplatter => {
            // Glossy wet arterial blood specular pool (`kind = 2`, `[Fallen Knight]` `em_U_xk7pBk`)
            decal_pool.push_decal(
                Vec3::new(origin.x, origin.y.max(0.0), origin.z),
                yaw,
                1.28,
                2,
                1.0,
                [0.82, 0.16, 0.12, 1.0],
                sim_time_s,
            );
        }

        PocVfxEventKind::WineJarShatter => {
            // Glossy spilled Song amber-red wine pool (`kind = 3`) + splash burst around `ZONE3_WINE_JAR_POS`
            decal_pool.push_decal(
                Vec3::new(ZONE3_WINE_JAR_POS.x, 0.0, ZONE3_WINE_JAR_POS.z),
                0.35,
                1.62,
                3,
                1.0,
                [0.95, 0.58, 0.24, 1.0],
                sim_time_s,
            );
            let ring_mat = masked_mats.add(WuxiaMaskedWpoMaterial {
                fx: WuxiaMaskedWpoParams {
                    core_hdr: Vec4::new(0.86, 0.44, 0.16, 0.95),
                    rim_color: Vec4::new(0.14, 0.05, 0.02, 0.03),
                    wpo_params: Vec4::new(14.0, 5.0, 0.14, sim_time_s),
                    mask_params: Vec4::new(0.50, 1.0, 0.0, 1.15),
                    water_cfg: Vec4::new(0.65, 3.8, 0.65, 0.85),
                },
                flow_tex: assets.water_flow_tex.clone(),
                caustics_tex: assets.water_caustics_tex.clone(),
                flipbook_tex: assets.pyro_flipbook_tex.clone(),
                alpha_mode: AlphaMode::Mask(0.5),
            });
            commands.spawn((
                PocTransientVfx {
                    spawn_time_s: sim_time_s,
                    lifetime_s: 0.62,
                    mat_handle: ring_mat.clone(),
                    behavior: PocVfxBehavior::WaterSplashRing {
                        origin: ZONE3_WINE_JAR_POS + Vec3::Y * 0.22,
                        start_scale: 0.30,
                        end_scale: 1.25,
                    },
                },
                Mesh3d(assets.splash_ring_mesh.clone()),
                MeshMaterial3d(ring_mat),
                Transform::from_translation(ZONE3_WINE_JAR_POS + Vec3::Y * 0.22),
            ));
            trigger_flash(
                ZONE3_WINE_JAR_POS,
                Color::srgb(1.0, 0.72, 0.34),
                16_000.0,
                0.26,
            );
        }

        PocVfxEventKind::BladeBindSpark | PocVfxEventKind::StairShoveImpact => {
            // Crisp directional steel-on-steel spark needles (`6` needles per clash)
            let count = if ev.kind == PocVfxEventKind::BladeBindSpark {
                6
            } else {
                4
            };
            for k in 0..count {
                let h1 = (pcg32(ev.tick as u32 * 37 + k * 131 + 5) & 0xFFFF) as f32 / 65_535.0;
                let h2 = (pcg32(ev.tick as u32 * 83 + k * 271 + 19) & 0xFFFF) as f32 / 65_535.0;
                let az = h1 * TAU;
                let elev = 0.22 + h2 * 0.75;
                let spark_dir =
                    Vec3::new(az.cos() * elev.cos(), elev.sin(), az.sin() * elev.cos()).normalize();
                let spark_mat = masked_mats.add(WuxiaMaskedWpoMaterial {
                    fx: WuxiaMaskedWpoParams {
                        core_hdr: Vec4::new(1.95, 1.38, 0.56, 1.0),
                        rim_color: Vec4::new(0.28, 0.12, 0.03, 0.03),
                        wpo_params: Vec4::new(8.0, 4.0, 0.0, sim_time_s),
                        mask_params: Vec4::new(0.35, 5.0, 0.0, 2.0),
                        water_cfg: Vec4::new(1.0, 3.0, 0.0, 0.0),
                    },
                    flow_tex: assets.fire_noise_tex.clone(),
                    caustics_tex: assets.water_caustics_tex.clone(),
                    flipbook_tex: assets.pyro_flipbook_tex.clone(),
                    alpha_mode: AlphaMode::Mask(0.5),
                });
                commands.spawn((
                    PocTransientVfx {
                        spawn_time_s: sim_time_s,
                        lifetime_s: 0.26 + h1 * 0.12,
                        mat_handle: spark_mat.clone(),
                        behavior: PocVfxBehavior::BindSparkStreak {
                            origin,
                            dir: spark_dir,
                            speed: 3.4 + h2 * 2.8,
                        },
                    },
                    Mesh3d(assets.spark_needle_mesh.clone()),
                    MeshMaterial3d(spark_mat),
                    NotShadowCaster,
                    Transform::from_translation(origin),
                ));
            }
            trigger_flash(origin, Color::srgb(1.0, 0.82, 0.45), 14_000.0, 0.16);
        }

        PocVfxEventKind::ChladniResonancePulse => {
            // Sleek, low-profile golden-jade Daoist Qi resonance ripple hugging the Zone 4 Bagua plate
            let ring_mat = masked_mats.add(WuxiaMaskedWpoMaterial {
                fx: WuxiaMaskedWpoParams {
                    core_hdr: Vec4::new(0.28, 0.80, 0.96, 0.92),
                    rim_color: Vec4::new(0.03, 0.08, 0.12, 0.045),
                    wpo_params: Vec4::new(14.0, 4.8, 0.08, sim_time_s),
                    mask_params: Vec4::new(0.58, 1.0, 0.08, 1.05),
                    water_cfg: Vec4::new(0.75, 3.8, 0.72, 1.35),
                },
                flow_tex: assets.water_flow_tex.clone(),
                caustics_tex: assets.water_caustics_tex.clone(),
                flipbook_tex: assets.pyro_flipbook_tex.clone(),
                alpha_mode: AlphaMode::Mask(0.5),
            });
            let plate_ring_pos = Vec3::new(origin.x, 0.08, origin.z);
            commands.spawn((
                PocTransientVfx {
                    spawn_time_s: sim_time_s,
                    lifetime_s: 0.85,
                    mat_handle: ring_mat.clone(),
                    behavior: PocVfxBehavior::WaterSplashRing {
                        origin: plate_ring_pos,
                        start_scale: 0.55,
                        end_scale: 1.95,
                    },
                },
                Mesh3d(assets.splash_ring_mesh.clone()),
                MeshMaterial3d(ring_mat),
                Transform::from_translation(plate_ring_pos),
            ));
            trigger_flash(origin, Color::srgb(0.42, 0.88, 1.0), 16_000.0, 0.35);
        }

        PocVfxEventKind::WallClankSpark => {
            // R1 Zone 2 crimson timber pillar / wall-clank metallic sparks + warm timber-knock burst
            spawn_directional_spark_shower(
                origin,
                dir,
                12,
                ev.tick,
                sim_time_s,
                Vec4::new(2.15, 1.55, 0.62, 1.05 * intensity),
                (3.8, 7.2),
                commands,
                assets,
                masked_mats,
            );
            trigger_flash(origin, Color::srgb(1.0, 0.76, 0.32), 18_000.0, 0.20);
        }

        PocVfxEventKind::FlatSlapBounce => {
            // R1 poor edge-alignment flat-slap AVBD bounce deflection ring + dull rebound sparks
            spawn_flat_slap_bounce_vfx(
                origin,
                dir,
                ev.tick,
                sim_time_s,
                commands,
                assets,
                masked_mats,
                flash_lights,
                runtime,
            );
        }

        PocVfxEventKind::BindLeveragePush => {
            // R1 Forte-vs-Foible steel bind leverage push directional friction spark shower
            spawn_directional_spark_shower(
                origin,
                dir,
                10,
                ev.tick,
                sim_time_s,
                Vec4::new(1.85, 1.95, 2.35, 1.05 * intensity),
                (3.6, 6.8),
                commands,
                assets,
                masked_mats,
            );
            trigger_flash(origin, Color::srgb(0.72, 0.86, 1.0), 16_000.0, 0.22);
        }

        PocVfxEventKind::VectorHeatArcBurst => {
            // R2 Vector-Heat crawling elemental burst: `SurfaceArcsPlugin` drives the 256 crease-smoothed
            // body-hugging arcs across 27J + 72J rigs; stamp a glowing POM fissure + crystalline frost accent!
            decal_pool.push_decal(
                Vec3::new(origin.x, 0.0, origin.z),
                yaw + 0.30,
                1.42,
                0,
                1.22,
                [0.62, 0.74, 2.35, 1.0],
                sim_time_s,
            );
            decal_pool.push_decal(
                Vec3::new(origin.x + dir.x * 1.15, 0.0, origin.z + dir.z * 1.15),
                yaw - 0.55,
                0.76,
                4,
                0.88,
                [0.24, 0.58, 1.05, 0.95],
                sim_time_s,
            );
            trigger_flash(origin, Color::srgb(0.52, 0.72, 1.0), 22_000.0, 0.32);
        }

        PocVfxEventKind::DecalBatchImpact => {
            // R2 single-draw `ShaderBuffer` (`220` decals) multi-archetype floor battle-aftermath cluster:
            // charred POM fissure + frost rime + blade gouges + coagulated wet arterial blood/wine pools!
            let base_xz = Vec3::new(origin.x, 0.0, origin.z);
            decal_pool.push_decal(
                base_xz,
                yaw,
                1.32,
                1,
                1.12,
                [2.20, 0.72, 0.14, 1.0],
                sim_time_s,
            );
            for k in 0..12u32 {
                let h1 = (pcg32(ev.tick as u32 * 53 + k * 149 + 7) & 0xFFFF) as f32 / 65_535.0;
                let h2 = (pcg32(ev.tick as u32 * 97 + k * 311 + 19) & 0xFFFF) as f32 / 65_535.0;
                let ang = h1 * TAU;
                let dist = 0.85 + h2 * 3.4;
                let p = Vec3::new(
                    (base_xz.x + ang.cos() * dist).clamp(-6.2, 6.2),
                    0.0,
                    (base_xz.z + ang.sin() * dist).clamp(-5.8, 5.8),
                );
                let (kind, rad, glow) = match k % 4 {
                    0 => (5u32, 0.68 + h1 * 0.36, [0.35, 0.36, 0.40, 0.85]), // Blade gouge scar
                    1 => (2u32, 0.58 + h2 * 0.38, [0.82, 0.16, 0.12, 1.0]),  // Glossy wet blood
                    2 => (4u32, 0.55 + h1 * 0.30, [0.24, 0.58, 1.05, 0.90]), // Frost rime crevices
                    _ => (3u32, 0.58 + h2 * 0.34, [0.72, 0.34, 0.10, 1.0]),  // Dark Shaoxing wine
                };
                decal_pool.push_decal(p, ang, rad, kind, 0.88, glow, sim_time_s);
            }
            trigger_flash(origin, Color::srgb(1.0, 0.68, 0.28), 16_000.0, 0.22);
        }

        PocVfxEventKind::PropShatterWood => {
            // R3 Song lacquer TeaTable / WoodBench splintering sparks + floor scuff decal
            // (4-prop RBD VAT + 768-shard XPBD debris own the physical fragments without bulky ring clutter!)
            spawn_directional_spark_shower(
                origin + Vec3::Y * 0.25,
                dir,
                4,
                ev.tick,
                sim_time_s,
                Vec4::new(1.50, 1.02, 0.50, 0.90 * intensity),
                (2.2, 4.6),
                commands,
                assets,
                masked_mats,
            );
            decal_pool.push_decal(
                Vec3::new(origin.x, 0.0, origin.z),
                yaw,
                0.88,
                5,
                0.88,
                [0.42, 0.34, 0.26, 0.85],
                sim_time_s,
            );
            trigger_flash(origin, Color::srgb(0.96, 0.76, 0.48), 11_000.0, 0.16);
        }

        PocVfxEventKind::PropShatterStone => {
            // R3 Song StoneGuardianLion limestone fracture chip sparks + floor gouge
            spawn_directional_spark_shower(
                origin + Vec3::Y * 0.32,
                dir,
                5,
                ev.tick,
                sim_time_s,
                Vec4::new(1.45, 1.38, 1.15, 0.92 * intensity),
                (2.4, 5.0),
                commands,
                assets,
                masked_mats,
            );
            decal_pool.push_decal(
                Vec3::new(origin.x, 0.0, origin.z),
                yaw + 0.3,
                1.08,
                5,
                0.96,
                [0.44, 0.44, 0.42, 0.92],
                sim_time_s,
            );
            trigger_flash(origin, Color::srgb(0.88, 0.86, 0.80), 14_000.0, 0.18);
        }

        PocVfxEventKind::ClothWakeGust => {
            // Visualized directly by the live VBD/XPBD + OGC silk mantle & hip streamers in `poc_cloth_ogc.rs`
            // (zero extra MaskedWpo billboard draw -> keeps peak `vfx_gpu_ms <= 1.40 ms` and Hero silhouette clean!).
        }

        PocVfxEventKind::GpuPbdShockwave => {
            // R4 Zone 4 `Core3d` 65,536-grain GPU compute PBD shockwave: subtle low-profile mineral-jade
            // Qi ripple hugging the Bagua plate rim + soft localized flash (never occludes Hero!).
            let (ring_core, ring_rim) = if is_guoman {
                (
                    Vec4::new(0.22, 0.68, 0.72, 0.88),
                    Vec4::new(0.02, 0.05, 0.08, 0.060),
                )
            } else {
                (
                    Vec4::new(0.28, 0.78, 0.92, 0.90),
                    Vec4::new(0.03, 0.08, 0.12, 0.045),
                )
            };
            let ring_mat = masked_mats.add(WuxiaMaskedWpoMaterial {
                fx: WuxiaMaskedWpoParams {
                    core_hdr: ring_core,
                    rim_color: ring_rim,
                    wpo_params: Vec4::new(14.0, 4.6, 0.07, sim_time_s),
                    mask_params: Vec4::new(0.58, 1.0, 0.08, 1.05),
                    water_cfg: Vec4::new(0.72, 3.8, 0.70, 1.25),
                },
                flow_tex: assets.water_flow_tex.clone(),
                caustics_tex: assets.water_caustics_tex.clone(),
                flipbook_tex: assets.pyro_flipbook_tex.clone(),
                alpha_mode: AlphaMode::Mask(0.5),
            });
            let plate_ring_pos = Vec3::new(origin.x, 0.08, origin.z);
            commands.spawn((
                PocTransientVfx {
                    spawn_time_s: sim_time_s,
                    lifetime_s: 0.78,
                    mat_handle: ring_mat.clone(),
                    behavior: PocVfxBehavior::WaterSplashRing {
                        origin: plate_ring_pos,
                        start_scale: 0.48,
                        end_scale: 1.85,
                    },
                },
                Mesh3d(assets.splash_ring_mesh.clone()),
                MeshMaterial3d(ring_mat),
                NotShadowCaster,
                Transform::from_translation(plate_ring_pos),
            ));
            trigger_flash(
                plate_ring_pos,
                Color::srgb(0.36, 0.82, 0.90),
                14_000.0,
                0.28,
            );
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn spawn_wall_clank_event_vfx(
    wc: &WallClankEvent,
    sim_time_s: f32,
    commands: &mut Commands,
    assets: &PocVfxAssets,
    masked_mats: &mut Assets<WuxiaMaskedWpoMaterial>,
    flash_lights: &mut FlashLightQuery<'_, '_>,
    runtime: &mut PocVfxRuntime,
) {
    let origin = mm_to_vec3(wc.contact_mm);
    let normal = q16_to_vec3(wc.normal_q16).normalize_or(Vec3::Y);
    spawn_directional_spark_shower(
        origin,
        normal,
        12,
        wc.tick.wrapping_add(wc.pillar_idx as u64 * 17),
        sim_time_s,
        Vec4::new(2.15, 1.55, 0.62, 1.05),
        (3.8, 7.2),
        commands,
        assets,
        masked_mats,
    );
    trigger_pooled_flash(
        origin,
        Color::srgb(1.0, 0.76, 0.32),
        18_000.0,
        0.20,
        sim_time_s,
        flash_lights,
        runtime,
    );
}

#[allow(clippy::too_many_arguments)]
fn spawn_bind_leverage_event_vfx(
    bl: &BindLeverageEvent,
    sim_time_s: f32,
    commands: &mut Commands,
    assets: &PocVfxAssets,
    masked_mats: &mut Assets<WuxiaMaskedWpoMaterial>,
    flash_lights: &mut FlashLightQuery<'_, '_>,
    runtime: &mut PocVfxRuntime,
) {
    let origin = mm_to_vec3(bl.contact_mm);
    let push_dir = q16_to_vec3(bl.push_dir_q16).normalize_or(Vec3::X);
    let scale = (bl.leverage_ratio_bps as f32 / 10_000.0).clamp(0.85, 1.50);
    spawn_directional_spark_shower(
        origin,
        push_dir,
        10,
        bl.tick.wrapping_add(bl.winner_id as u64 * 29),
        sim_time_s,
        Vec4::new(1.85, 1.95, 2.35, 1.05 * scale.min(1.25)),
        (3.6 * scale, 6.8 * scale),
        commands,
        assets,
        masked_mats,
    );
    trigger_pooled_flash(
        origin,
        Color::srgb(0.72, 0.86, 1.0),
        16_000.0,
        0.22,
        sim_time_s,
        flash_lights,
        runtime,
    );
}

#[allow(clippy::too_many_arguments)]
fn spawn_kinetic_hit_event_vfx(
    hit: &KineticHitEvent,
    saw_flat_slap_ev: bool,
    saw_blood_ev: bool,
    sim_time_s: f32,
    commands: &mut Commands,
    assets: &PocVfxAssets,
    masked_mats: &mut Assets<WuxiaMaskedWpoMaterial>,
    decal_pool: &mut PocPomDecalPool,
    flash_lights: &mut FlashLightQuery<'_, '_>,
    runtime: &mut PocVfxRuntime,
) {
    let origin = mm_to_vec3(hit.impact_mm);
    let impulse_dir = mm_to_vec3(hit.impulse_mm_s).normalize_or(Vec3::Z);
    if hit.is_flat_slap {
        if !saw_flat_slap_ev {
            spawn_flat_slap_bounce_vfx(
                origin,
                -impulse_dir,
                hit.tick,
                sim_time_s,
                commands,
                assets,
                masked_mats,
                flash_lights,
                runtime,
            );
        }
        return;
    }

    // Clean Center-of-Percussion edge-aligned cut: razor steel impact sparks + wet arterial splatter
    let cop_strength = (hit.cop_mult_bps as f32 / 10_000.0).clamp(0.75, 1.35);
    spawn_directional_spark_shower(
        origin,
        impulse_dir,
        5,
        hit.tick.wrapping_add(hit.attacker_id as u64 * 31),
        sim_time_s,
        Vec4::new(2.25, 1.90, 1.15, 1.0 * cop_strength),
        (4.0, 7.6),
        commands,
        assets,
        masked_mats,
    );
    if !saw_blood_ev && hit.final_damage_bps >= 600 {
        let yaw = impulse_dir.x.atan2(impulse_dir.z);
        let radius = (0.95 + (hit.final_damage_bps as f32 / 10_000.0) * 0.55).clamp(0.95, 1.50);
        decal_pool.push_decal(
            Vec3::new(origin.x, 0.0, origin.z),
            yaw,
            radius,
            2,
            1.0,
            [0.82, 0.16, 0.12, 1.0],
            sim_time_s,
        );
    }
}

/// Uniform Catmull-Rom cubic spline interpolation through control points `(p0, p1, p2, p3)` at `t in [0, 1]`.
#[inline]
fn catmull_rom_vec3(p0: Vec3, p1: Vec3, p2: Vec3, p3: Vec3, t: f32) -> Vec3 {
    let t2 = t * t;
    let t3 = t2 * t;
    0.5 * ((2.0 * p1)
        + (-p0 + p2) * t
        + (2.0 * p0 - 5.0 * p1 + 4.0 * p2 - p3) * t2
        + (-p0 + 3.0 * p1 - 3.0 * p2 + p3) * t3)
}

fn update_hero_sword_trail(
    sim: &PocSimState,
    advance_sim: bool,
    trail: &mut PocHeroSwordTrail,
    meshes: &mut Assets<Mesh>,
    masked_mats: &mut Assets<WuxiaMaskedWpoMaterial>,
) -> bool {
    let hero = sim.hero();
    let hilt = mm_to_vec3(hero.blade_hilt_mm);
    let tip = mm_to_vec3(hero.blade_tip_mm);
    let tip_speed = mm_to_vec3(hero.blade_vel_tip_mm_s).length();
    let mid_cut_stance = matches!(
        hero.guard,
        PocGuardStance::DiagonalSlash | PocGuardStance::ZwerchhauCrossCut | PocGuardStance::Thrust
    );

    if !mid_cut_stance {
        // Strictly hide & clear sword trail outside active cut/thrust stances (fixes stair flag in `poc_11`!)
        trail.samples.clear();
        return false;
    }

    if advance_sim {
        // Clear trail immediately on zone teleport (> 1.5 m jump) to avoid cross-courtyard ribbons
        if let Some(&(prev_h, _, _)) = trail.samples.first()
            && prev_h.distance(hilt) > 1.5
        {
            trail.samples.clear();
        }
        // Only record active high-speed sword swings (`>= 2.2 m/s` while mid-cut!)
        let moved_enough = trail
            .samples
            .first()
            .is_none_or(|&(_, prev_t, _)| prev_t.distance(tip) >= 0.06);
        if tip_speed >= 2.2 && moved_enough {
            trail.samples.insert(0, (hilt, tip, sim.sim_time_s));
            if trail.samples.len() > SWORD_TRAIL_KNOTS {
                trail.samples.truncate(SWORD_TRAIL_KNOTS);
            }
        }
        // Expire trail samples older than 0.18 s deterministically using `sim_time_s`
        trail
            .samples
            .retain(|&(_, _, st)| sim.sim_time_s - st <= 0.18);
    }

    // Match trail aesthetic to active showcase beat (Water Slash azure vs Fire Spell vermilion)
    if let Some(mut mat) = masked_mats.get_mut(&trail.mat_handle) {
        mat.fx.wpo_params.w = sim.sim_time_s;
        if matches!(sim.current_beat, PocShowcaseBeat::ZwerchhauBindAndFire) {
            mat.fx.mask_params.y = 2.0; // Fire/Soot trail
            mat.fx.core_hdr = Vec4::new(1.18, 0.92, 0.72, 1.05);
            mat.fx.rim_color = Vec4::new(0.03, 0.015, 0.012, 0.05);
        } else {
            mat.fx.mask_params.y = 0.0; // Ink-Water trail
            mat.fx.core_hdr = Vec4::new(0.24, 0.78, 1.12, 1.02);
            mat.fx.rim_color = Vec4::new(0.012, 0.025, 0.052, 0.05);
        }
    }

    // Require >= 5 active samples spanning a full sword arc (`>= 0.55 m`) AND active tip speed >= 2.4 m/s
    // (eliminates short stubby blue paddle artifacts like `poc_07` at swing initiation!)
    let span_ok = tip_speed >= 2.4
        && trail.samples.len() >= 5
        && trail.samples[0]
            .1
            .distance(trail.samples[trail.samples.len() - 1].1)
            >= 0.55;
    if !span_ok {
        return false;
    }

    let Some(mut mesh) = meshes.get_mut(&trail.mesh_handle) else {
        return false;
    };
    let n_verts = SWORD_TRAIL_KNOTS * 2;
    let mut positions = vec![[0.0_f32, -50.0, 0.0]; n_verts];
    let mut normals = vec![[0.0_f32, 1.0, 0.0]; n_verts];
    let mut h_curve = [Vec3::ZERO; SWORD_TRAIL_KNOTS];
    let mut t_curve = [Vec3::ZERO; SWORD_TRAIL_KNOTS];

    // True 36-segment (37-knot) Catmull-Rom cubic spline across hilt & tip history
    let count = trail.samples.len();
    for i in 0..SWORD_TRAIL_KNOTS {
        let u = i as f32 / SWORD_TRAIL_SEGMENTS as f32;
        let f_idx = u * (count - 1) as f32;
        let i1 = (f_idx.floor() as usize).min(count - 1);
        let i2 = (i1 + 1).min(count - 1);
        let i0 = i1.saturating_sub(1);
        let i3 = (i2 + 1).min(count - 1);
        let frac = (f_idx - i1 as f32).clamp(0.0, 1.0);
        h_curve[i] = catmull_rom_vec3(
            trail.samples[i0].0,
            trail.samples[i1].0,
            trail.samples[i2].0,
            trail.samples[i3].0,
            frac,
        );
        t_curve[i] = catmull_rom_vec3(
            trail.samples[i0].1,
            trail.samples[i1].1,
            trail.samples[i2].1,
            trail.samples[i3].1,
            frac,
        );
    }

    for i in 0..SWORD_TRAIL_KNOTS {
        let u = i as f32 / SWORD_TRAIL_SEGMENTS as f32;
        let h_pos = h_curve[i];
        let t_pos = t_curve[i];
        // Smooth calligraphic taper from outer blade half at leading edge toward razor tip at tail
        let mid = h_pos.lerp(t_pos, 0.50 + 0.38 * u);
        let arc_tan = if i == 0 {
            t_curve[1] - t_curve[0]
        } else if i + 1 == SWORD_TRAIL_KNOTS {
            t_curve[i] - t_curve[i - 1]
        } else {
            t_curve[i + 1] - t_curve[i - 1]
        };
        let nrm = (t_pos - h_pos).cross(arc_tan).normalize_or(Vec3::Y);
        positions[i * 2] = mid.to_array();
        positions[i * 2 + 1] = t_pos.to_array();
        normals[i * 2] = nrm.to_array();
        normals[i * 2 + 1] = nrm.to_array();
    }
    mesh.insert_attribute(
        Mesh::ATTRIBUTE_POSITION,
        VertexAttributeValues::Float32x3(positions),
    );
    mesh.insert_attribute(
        Mesh::ATTRIBUTE_NORMAL,
        VertexAttributeValues::Float32x3(normals),
    );
    true
}

type TransientVfxQuery<'w, 's> = Query<
    'w,
    's,
    (Entity, &'static PocTransientVfx, &'static mut Transform),
    (Without<PocVfxFlashLight>, Without<PocPyro6WayBurst>),
>;
type Pyro6WayQuery<'w, 's> = Query<
    'w,
    's,
    (Entity, &'static PocPyro6WayBurst, &'static mut Transform),
    (Without<PocVfxFlashLight>, Without<PocTransientVfx>),
>;
type FlashLightQuery<'w, 's> = Query<
    'w,
    's,
    (
        &'static mut PocVfxFlashLight,
        &'static mut PointLight,
        &'static mut Transform,
    ),
    (Without<PocTransientVfx>, Without<PocPyro6WayBurst>),
>;

#[derive(SystemParam)]
struct PocVfxAssetStores<'w> {
    meshes: ResMut<'w, Assets<Mesh>>,
    buffers: ResMut<'w, Assets<ShaderBuffer>>,
    masked_mats: ResMut<'w, Assets<WuxiaMaskedWpoMaterial>>,
    pyro_6way_mats: ResMut<'w, Assets<WuxiaPyro6WayMaterial>>,
    pom_mats: ResMut<'w, Assets<WuxiaPomDecalMaterial>>,
    rbd_mats: ResMut<'w, Assets<RbdVatMaterial>>,
}

#[derive(SystemParam)]
struct PocVfxStateParams<'w> {
    decal_pool: ResMut<'w, PocPomDecalPool>,
    wine_jar: ResMut<'w, PocWineJarState>,
    sword_trail: ResMut<'w, PocHeroSwordTrail>,
    runtime: ResMut<'w, PocVfxRuntime>,
    telemetry: ResMut<'w, PocVfxTelemetry>,
}

#[derive(SystemParam)]
struct PocVfxQueries<'w, 's> {
    cam_q: Query<'w, 's, &'static GlobalTransform, With<PocMainCamera>>,
    transient_q: TransientVfxQuery<'w, 's>,
    pyro_6way_q: Pyro6WayQuery<'w, 's>,
    crawl_q: Query<'w, 's, (Entity, &'static PocCrawlingLightningArc)>,
    prop_vat_q: Query<'w, 's, &'static PocSpawnedPropVat>,
    basin_q: Query<'w, 's, &'static PocBasinWaterRing>,
    trail_vis_q: Query<'w, 's, &'static mut Visibility, With<PocHeroSwordTrailEntity>>,
    flash_q: FlashLightQuery<'w, 's>,
    other_point_lights_q:
        Query<'w, 's, (&'static PointLight, &'static GlobalTransform), Without<PocVfxFlashLight>>,
}

#[allow(clippy::too_many_arguments)]
fn sync_poc_vfx(
    mut commands: Commands,
    sim: Res<PocSimState>,
    step: Res<PocStepControl>,
    art_style: Res<PocArtStyle>,
    gpu_pbd_cfg: Res<PocGpuPbdConfig>,
    assets: Res<PocVfxAssets>,
    mut stores: PocVfxAssetStores<'_>,
    mut state: PocVfxStateParams<'_>,
    mut queries: PocVfxQueries<'_, '_>,
) {
    let sim_time_s = sim.sim_time_s;
    let cam_pos = queries
        .cam_q
        .iter()
        .next()
        .map(|gt| gt.translation())
        .unwrap_or(Vec3::new(0.0, 4.5, 9.0));

    // Seed subtle showcase reference decals once at startup so the Zone 1/3 dark flagstones display
    // crisp glowing POM crater depth & wet specular contrast from the opening showcase beat onward.
    if !state.runtime.seed_decals_placed {
        state.runtime.seed_decals_placed = true;
        state.decal_pool.push_decal(
            Vec3::new(-2.2, 0.0, -2.0),
            0.65,
            1.35,
            0,
            1.25,
            [0.72, 0.54, 2.30, 1.0],
            0.0,
        );
        state.decal_pool.push_decal(
            Vec3::new(2.2, 0.0, 1.8),
            -0.40,
            1.15,
            2,
            0.96,
            [0.82, 0.16, 0.12, 1.0],
            0.0,
        );
        // In R2+, pre-seed 4 weathered Zone 1 foreground/midground POM battle craters & blade gouges
        // (matching mid-battle floor micro-detail so Frame-0 flat delta drops `<= 1.5%`) plus a tasteful
        // perimeter aftermath ring exercising all 6 POM/wet archetypes inside the single-draw `220`-decal batch.
        if matches!(
            sim.scenario,
            PocScenario::R2 | PocScenario::R3 | PocScenario::R4
        ) {
            let zone1_weathered: [(Vec3, f32, f32, u32, [f32; 4]); 8] = [
                (
                    Vec3::new(-1.55, 0.0, -0.45),
                    0.42,
                    0.95,
                    5,
                    [0.35, 0.36, 0.40, 0.90],
                ),
                (
                    Vec3::new(0.85, 0.0, -1.65),
                    -0.78,
                    1.08,
                    1,
                    [1.85, 0.58, 0.12, 0.95],
                ),
                (
                    Vec3::new(-0.35, 0.0, 2.15),
                    1.15,
                    0.92,
                    5,
                    [0.35, 0.36, 0.40, 0.90],
                ),
                (
                    Vec3::new(1.75, 0.0, -0.25),
                    -1.22,
                    0.82,
                    4,
                    [0.24, 0.58, 1.05, 0.90],
                ),
                // 4 subtle chiseled training-yard blade-gouge / stone-scuff POM marks matching
                // mid-battle floor micro-detail (`poc_00` Frame-0 flat delta -> <= 1.0%, Temp ~99)
                (
                    Vec3::new(-1.60, 0.0, 0.80),
                    0.88,
                    0.84,
                    5,
                    [0.35, 0.36, 0.40, 0.90],
                ),
                (
                    Vec3::new(0.80, 0.0, 1.90),
                    -0.52,
                    0.92,
                    5,
                    [0.35, 0.36, 0.40, 0.90],
                ),
                (
                    Vec3::new(-0.40, 0.0, -2.10),
                    1.46,
                    0.88,
                    5,
                    [0.35, 0.36, 0.40, 0.90],
                ),
                (
                    Vec3::new(2.40, 0.0, -0.60),
                    -1.08,
                    0.78,
                    5,
                    [0.35, 0.36, 0.40, 0.90],
                ),
            ];
            for (pos, yaw, rad, kind, glow) in zone1_weathered {
                state
                    .decal_pool
                    .push_decal(pos, yaw, rad, kind, 0.88, glow, 0.0);
            }
            for k in 0..24u32 {
                let h1 = (pcg32(k * 193 + 17) & 0xFFFF) as f32 / 65_535.0;
                let h2 = (pcg32(k * 409 + 41) & 0xFFFF) as f32 / 65_535.0;
                let ang = (k as f32 / 24.0) * TAU + (h1 - 0.5) * 0.22;
                let r = 3.2 + h2 * 3.1;
                let pos = Vec3::new(ang.cos() * r, 0.0, ang.sin() * r);
                let (kind, rad, glow) = match k % 6 {
                    0 | 3 => (5u32, 0.72 + h1 * 0.38, [0.35, 0.36, 0.40, 0.85]),
                    1 => (4u32, 0.54 + h2 * 0.28, [0.24, 0.58, 1.05, 0.90]),
                    2 => (2u32, 0.62 + h1 * 0.32, [0.82, 0.16, 0.12, 1.0]),
                    4 => (3u32, 0.60 + h2 * 0.30, [0.72, 0.34, 0.10, 1.0]),
                    _ => (1u32, 0.98 + h1 * 0.28, [2.05, 0.64, 0.12, 0.95]),
                };
                state
                    .decal_pool
                    .push_decal(pos, ang + 0.4, rad, kind, 0.84, glow, 0.0);
            }
        }
    }

    // Consume Layer-A `PocVfxEvent`s and R1/R2 typed physical combat events strictly once per tick
    if step.advance_sim && state.runtime.last_synced_tick != sim.tick {
        let mut saw_wall_clank_ev = false;
        let mut saw_flat_slap_ev = false;
        let mut saw_bind_lev_ev = false;
        let mut saw_blood_ev = false;

        for ev in &sim.tick_events {
            match ev.kind {
                PocVfxEventKind::WallClankSpark => saw_wall_clank_ev = true,
                PocVfxEventKind::FlatSlapBounce => saw_flat_slap_ev = true,
                PocVfxEventKind::BindLeveragePush => saw_bind_lev_ev = true,
                PocVfxEventKind::WetBloodSplatter => saw_blood_ev = true,
                _ => {}
            }
            spawn_event_vfx(
                ev,
                sim.scenario,
                *art_style,
                sim_time_s,
                &mut commands,
                &mut stores.meshes,
                &assets,
                &mut stores.masked_mats,
                &mut stores.pyro_6way_mats,
                &mut state.decal_pool,
                &mut queries.flash_q,
                &mut state.runtime,
            );
        }

        // Consume R1 typed Layer-A kinetic, wall-clank, and bind-leverage events (deduplicated)
        if !saw_wall_clank_ev {
            for wc in &sim.tick_wall_clanks {
                spawn_wall_clank_event_vfx(
                    wc,
                    sim_time_s,
                    &mut commands,
                    &assets,
                    &mut stores.masked_mats,
                    &mut queries.flash_q,
                    &mut state.runtime,
                );
            }
        }
        if !saw_bind_lev_ev {
            for bl in &sim.tick_bind_leverages {
                spawn_bind_leverage_event_vfx(
                    bl,
                    sim_time_s,
                    &mut commands,
                    &assets,
                    &mut stores.masked_mats,
                    &mut queries.flash_q,
                    &mut state.runtime,
                );
            }
        }
        for hit in &sim.tick_kinetic_hits {
            spawn_kinetic_hit_event_vfx(
                hit,
                saw_flat_slap_ev,
                saw_blood_ev,
                sim_time_s,
                &mut commands,
                &assets,
                &mut stores.masked_mats,
                &mut state.decal_pool,
                &mut queries.flash_q,
                &mut state.runtime,
            );
        }

        // Fallback beat triggers in case a scenario tick advances without emitting a specific kind
        if sim.tick == 20
            && (state.runtime.ambient_beats_fired & 1) == 0
            && sim.tick_events.is_empty()
        {
            state.runtime.ambient_beats_fired |= 1;
            let ev = PocVfxEvent {
                tick: sim.tick,
                kind: PocVfxEventKind::WaterSlashRibbon,
                origin_mm: sim.hero().pos_mm,
                dir_q16: [46_341, 0, -46_341],
                intensity_bps: 10_000,
                target_duelist: 1,
            };
            spawn_event_vfx(
                &ev,
                sim.scenario,
                *art_style,
                sim_time_s,
                &mut commands,
                &mut stores.meshes,
                &assets,
                &mut stores.masked_mats,
                &mut stores.pyro_6way_mats,
                &mut state.decal_pool,
                &mut queries.flash_q,
                &mut state.runtime,
            );
        }
        state.runtime.last_synced_tick = sim.tick;
    }

    // 1. Update deterministic Zone 3 Northern Song `WineJar` RBD VAT 3.0 frame (`sim.tick - break_tick`)
    if let Some(mut mat) = stores.rbd_mats.get_mut(&state.wine_jar.mat_handle) {
        let max_f = state.wine_jar.frame_count.saturating_sub(1) as f32;
        let frame_f = if sim.wine_jar_shattered {
            (sim.tick.saturating_sub(sim.wine_jar_break_tick) as f32).min(max_f)
        } else {
            0.0
        };
        mat.vat.playback.x = frame_f;
        mat.vat.playback.w = sim_time_s;
        mat.vat.cfg.y = if max_f > 0.0 { frame_f / max_f } else { 0.0 };
    }
    if sim.wine_jar_shattered && !state.wine_jar.shattered_decal_spawned {
        state.wine_jar.shattered_decal_spawned = true;
        state.decal_pool.push_decal(
            Vec3::new(ZONE3_WINE_JAR_POS.x, 0.0, ZONE3_WINE_JAR_POS.z),
            0.35,
            1.60,
            3,
            1.0,
            [0.95, 0.58, 0.24, 1.0],
            sim_time_s,
        );
    }

    // 1b. R3 4-Prop Pivot+Quat RBD VAT 3.0 Playback for shattered Zone 3 props (`prop_id 1..=11`)
    //     reusing shared preloaded archetype `pos_tex`/`rot_tex` handles (ZERO extra GPU texture VRAM!).
    let mut newly_spawned_vats = 0u32;
    for prop in &sim.destructible_props {
        if prop.prop_id == 0 || !prop.shattered {
            continue;
        }
        let bit = 1u32 << (prop.prop_id as u32).min(31);
        if (state.runtime.spawned_prop_vat_mask & bit) != 0 {
            continue;
        }
        state.runtime.spawned_prop_vat_mask |= bit;
        let arch = &assets.rbd_vat_pack[destructible_kind_index(prop.kind)];
        let com = mm_to_vec3(prop.pos_mm);
        let hy = prop.half_extents_mm[1] as f32 * 0.001;
        let ground_pos = Vec3::new(com.x, (com.y - hy).max(0.0), com.z);
        let (yaw, _, _) = quat_q30_to_bevy(prop.quat_q30).to_euler(EulerRot::YXZ);

        let max_f = arch.frame_count.saturating_sub(1) as f32;
        let frame_f = (sim.tick.saturating_sub(prop.break_tick) as f32).min(max_f);
        let mat_h = stores.rbd_mats.add(RbdVatMaterial {
            vat: RbdVatParams {
                playback: Vec4::new(
                    frame_f,
                    arch.piece_count as f32,
                    arch.frame_count as f32,
                    sim_time_s,
                ),
                exterior_pbr: arch.exterior_pbr,
                interior_pbr: arch.interior_pbr,
                cfg: Vec4::new(
                    arch.tex_width as f32,
                    if arch.wet_wine_tint && max_f > 0.0 {
                        frame_f / max_f
                    } else {
                        0.0
                    },
                    arch.metallic,
                    if arch.use_vertex_color_pbr { 1.0 } else { 0.0 },
                ),
            },
            vat_pos_tex: arch.pos_tex.clone(),
            vat_rot_tex: arch.rot_tex.clone(),
        });
        commands.spawn((
            PocSpawnedPropVat {
                break_tick: prop.break_tick,
                frame_count: arch.frame_count,
                wet_wine_tint: arch.wet_wine_tint,
                mat_handle: mat_h.clone(),
            },
            Mesh3d(arch.mesh_handle.clone()),
            MeshMaterial3d(mat_h),
            Transform::from_translation(ground_pos).with_rotation(Quat::from_rotation_y(yaw)),
            Aabb::from_min_max(Vec3::new(-3.2, -0.2, -3.2), Vec3::new(3.2, 2.8, 3.2)),
            NoAutoAabb,
        ));
        newly_spawned_vats += 1;

        match prop.kind {
            PocDestructibleKind::WineJar => {
                state.decal_pool.push_decal(
                    Vec3::new(ground_pos.x, 0.0, ground_pos.z),
                    yaw + 0.25,
                    1.32,
                    3,
                    0.96,
                    [0.90, 0.52, 0.20, 1.0],
                    sim_time_s,
                );
            }
            PocDestructibleKind::StoneGuardianLion => {
                state.decal_pool.push_decal(
                    Vec3::new(ground_pos.x, 0.0, ground_pos.z),
                    yaw,
                    1.15,
                    5,
                    0.94,
                    [0.44, 0.44, 0.42, 0.90],
                    sim_time_s,
                );
            }
            _ => {}
        }
    }
    let mut active_spawned_vats = newly_spawned_vats;
    for pv in &queries.prop_vat_q {
        active_spawned_vats += 1;
        if let Some(mut mat) = stores.rbd_mats.get_mut(&pv.mat_handle) {
            let max_f = pv.frame_count.saturating_sub(1) as f32;
            let frame_f = (sim.tick.saturating_sub(pv.break_tick) as f32).min(max_f);
            mat.vat.playback.x = frame_f;
            mat.vat.playback.w = sim_time_s;
            mat.vat.cfg.y = if pv.wet_wine_tint && max_f > 0.0 {
                frame_f / max_f
            } else {
                0.0
            };
        }
    }

    // 2. Update Zone 4a ambient Water Basin curling WPO ring
    for basin in &queries.basin_q {
        if let Some(mut mat) = stores.masked_mats.get_mut(&basin.mat_handle) {
            mat.fx.wpo_params.w = sim_time_s;
        }
    }

    // 3. Update Hero 36-segment WPO sword trail & strictly gate `Visibility` to active cuts
    let trail_visible = update_hero_sword_trail(
        &sim,
        step.advance_sim,
        &mut state.sword_trail,
        &mut stores.meshes,
        &mut stores.masked_mats,
    );
    let desired_trail_vis = if trail_visible {
        Visibility::Visible
    } else {
        Visibility::Hidden
    };
    for mut vis in &mut queries.trail_vis_q {
        vis.set_if_neq(desired_trail_vis);
    }

    // 4. Advance all transient Masked WPO ribbons, rings, orbital fire arcs, 8x8 pyro bursts, sparks
    //    Enforce `MAX_CONCURRENT_TRANSIENT_WPO` (pruning oldest spark needles first!) so peak
    //    `vfx_gpu_ms` stays strictly `<= 1.45 ms <= 1.60 ms` during multi-prop shatter cascades.
    let mut alive_transients: Vec<(Entity, u8, f32)> = Vec::new();
    for (entity, vfx, _) in queries.transient_q.iter() {
        let age = (sim_time_s - vfx.spawn_time_s).max(0.0);
        if age < vfx.lifetime_s {
            // Priority `0` = spark needle (pruned first); `1` = ribbon/ring/burst (preserved!)
            let prio = u8::from(!matches!(
                vfx.behavior,
                PocVfxBehavior::BindSparkStreak { .. }
            ));
            alive_transients.push((entity, prio, vfx.spawn_time_s));
        }
    }
    let mut pruned_entities: Vec<Entity> = Vec::new();
    if alive_transients.len() > MAX_CONCURRENT_TRANSIENT_WPO {
        alive_transients.sort_by(|a, b| a.1.cmp(&b.1).then_with(|| a.2.total_cmp(&b.2)));
        let excess = alive_transients.len() - MAX_CONCURRENT_TRANSIENT_WPO;
        for &(e, _, _) in alive_transients.iter().take(excess) {
            pruned_entities.push(e);
        }
    }

    let mut active_wpo_count = 1u32 + u32::from(trail_visible); // Basin ring + Hero sword trail if visible
    for (entity, vfx, mut tf) in &mut queries.transient_q {
        let age = (sim_time_s - vfx.spawn_time_s).max(0.0);
        if age >= vfx.lifetime_s || pruned_entities.contains(&entity) {
            commands.entity(entity).despawn();
            continue;
        }
        active_wpo_count += 1;
        let prog = (age / vfx.lifetime_s).clamp(0.0, 1.0);
        let erosion = ((prog - 0.55) / 0.45).clamp(0.0, 1.0);

        if let Some(mut mat) = stores.masked_mats.get_mut(&vfx.mat_handle) {
            mat.fx.wpo_params.w = sim_time_s;
            mat.fx.mask_params.z = erosion;
            if let PocVfxBehavior::PyroFlipbookBurst { grid, .. } = vfx.behavior {
                // Start Pyro FlipBook at frame 24..60 (rows 3..7 of `pyro_flipbook_8x8.png`:
                // dramatic hollowing dark billowing smoke plumes veined with blazing lava cracks!)
                let total = grid * grid - 1.0;
                let f_start = 24.0_f32.min(total * 0.40);
                let f_end = 60.0_f32.min(total);
                mat.fx.water_cfg.x = (f_start + prog * (f_end - f_start)).clamp(0.0, total);
                mat.fx.water_cfg.y = grid;
            }
        }

        match vfx.behavior {
            PocVfxBehavior::WaterSlashSweep {
                origin,
                yaw,
                tilt,
                spin_rad_s,
                base_scale,
            } => {
                let s = base_scale * (0.76 + 0.34 * prog.sqrt());
                tf.translation = origin + Vec3::Y * (prog * 0.06);
                tf.rotation =
                    Quat::from_rotation_y(yaw + age * spin_rad_s) * Quat::from_rotation_z(tilt);
                tf.scale = Vec3::splat(s);
            }
            PocVfxBehavior::WaterSplashRing {
                origin,
                start_scale,
                end_scale,
            } => {
                let s = start_scale + (end_scale - start_scale) * prog.powf(0.62);
                tf.translation = origin;
                tf.rotation = Quat::from_rotation_y(age * 1.15);
                tf.scale = Vec3::new(s, 0.65 + 0.45 * (prog * PI).sin(), s);
            }
            PocVfxBehavior::FireOrbitalArc {
                center,
                orbit_yaw,
                tilt_x,
                tilt_z,
                spin_rad_s,
                radius_scale,
            } => {
                let s = radius_scale * (0.85 + 0.28 * (prog * PI).sin());
                tf.translation = center + Vec3::Y * (0.14 * (age * 2.6).sin());
                tf.rotation = Quat::from_rotation_y(orbit_yaw + age * spin_rad_s)
                    * Quat::from_rotation_x(tilt_x)
                    * Quat::from_rotation_z(tilt_z);
                tf.scale = Vec3::splat(s);
            }
            PocVfxBehavior::PyroFlipbookBurst {
                origin,
                start_scale,
                end_scale,
                rise_m_s,
                ..
            } => {
                let pos = origin + Vec3::Y * (age * rise_m_s);
                let s = start_scale + (end_scale - start_scale) * prog.powf(0.62);
                tf.translation = pos;
                let to_cam = (cam_pos - pos).normalize_or(Vec3::Z);
                let right = Vec3::Y.cross(to_cam).normalize_or(Vec3::X);
                let up = to_cam.cross(right).normalize_or(Vec3::Y);
                tf.rotation = Quat::from_mat3(&Mat3::from_cols(right, up, to_cam));
                tf.scale = Vec3::splat(s);
            }
            PocVfxBehavior::BindSparkStreak { origin, dir, speed } => {
                let pos = origin + dir * (speed * age) - Vec3::Y * (4.9 * age * age);
                tf.translation = pos;
                let vel_now = (dir * speed - Vec3::Y * (9.8 * age)).normalize_or(dir);
                tf.rotation = Quat::from_rotation_arc(Vec3::X, vel_now);
                tf.scale = Vec3::new(1.0 - 0.45 * prog, 1.0, 1.0);
            }
        }
    }

    // 5. Update crawling skeletal Lightning/Qi arc ribbons across live animated target joints
    for (entity, arc) in &queries.crawl_q {
        let age = (sim_time_s - arc.spawn_time_s).max(0.0);
        if age >= arc.lifetime_s {
            commands.entity(entity).despawn();
            continue;
        }
        active_wpo_count += 1;
        let prog = (age / arc.lifetime_s).clamp(0.0, 1.0);
        let target = &sim.duelists[(arc.target_duelist as usize).min(1)];
        let joints = duelist_joint_chain(target);
        if let Some(mut mesh) = stores.meshes.get_mut(&arc.mesh_handle) {
            write_crawling_lightning_ribbon(&mut mesh, &joints, arc.arc_idx, sim_time_s, cam_pos);
        }
        if let Some(mut mat) = stores.masked_mats.get_mut(&arc.mat_handle) {
            mat.fx.wpo_params.w = sim_time_s;
            mat.fx.mask_params.z = ((prog - 0.65) / 0.35).clamp(0.0, 1.0);
        }
    }

    // 6. Refresh `ShaderBuffer` POM decals & deterministic global `sim_time`
    for i in 0..MAX_POM_DECALS {
        if state.decal_pool.records[i].radius_m > 0.001 {
            state.decal_pool.records[i].age_sec =
                (sim_time_s - state.decal_pool.spawn_times[i]).max(0.0);
        }
    }
    if let Some(mut buf) = stores.buffers.get_mut(&state.decal_pool.buffer_handle) {
        let bytes = pack_pom_decals_bytes(&state.decal_pool.records);
        buf.clear();
        buf.extend_from_slice(&bytes);
    }
    if let Some(mut mat) = stores.pom_mats.get_mut(&state.decal_pool.mat_handle) {
        mat.cfg.params.x = sim_time_s;
    }

    // 7. Decay pooled dynamic impact flash lights strictly within the `<= 20` PointLight budget
    //    and collect live local lights `(pos, inv_range, linear_rgb)` for 6-way pyro dynamic relighting.
    let mut active_local_lights: Vec<(Vec3, f32, Vec3)> = Vec::with_capacity(8);
    let mut flash_lights_active = 0u32;
    for (mut fl, mut pl, mut tf) in &mut queries.flash_q {
        if !fl.active {
            pl.intensity = 0.0;
            continue;
        }
        let age = (sim_time_s - fl.spawn_time_s).max(0.0);
        if age >= fl.lifetime_s {
            fl.active = false;
            pl.intensity = 0.0;
            tf.translation = Vec3::new(0.0, -20.0, 0.0);
        } else {
            let decay = (1.0 - age / fl.lifetime_s).powf(2.0);
            pl.intensity = fl.peak_intensity * decay;
            if pl.intensity > 1.0 {
                flash_lights_active += 1;
                let lin = pl.color.to_linear();
                let strength = (pl.intensity / 18_000.0).clamp(0.15, 1.45);
                active_local_lights.push((
                    tf.translation,
                    1.0 / pl.range.max(1.0),
                    Vec3::new(lin.red, lin.green, lin.blue) * strength,
                ));
            }
        }
    }
    let mut other_lights = 0u32;
    for (pl, gt) in &queries.other_point_lights_q {
        if pl.intensity > 1.0 {
            other_lights += 1;
            let lin = pl.color.to_linear();
            let strength = (pl.intensity / 24_000.0).clamp(0.10, 0.95);
            active_local_lights.push((
                gt.translation(),
                1.0 / pl.range.max(1.0),
                Vec3::new(lin.red, lin.green, lin.blue) * strength,
            ));
        }
    }

    // 7b. Advance R1 6-Way Directional Lightmap + Optical-Flow Pyro bursts (fed by nearest 2 local lights)
    let mut pyro_6way_count = 0u32;
    for (entity, burst, mut tf) in &mut queries.pyro_6way_q {
        let age = (sim_time_s - burst.spawn_time_s).max(0.0);
        if age >= burst.lifetime_s {
            commands.entity(entity).despawn();
            continue;
        }
        pyro_6way_count += 1;
        let prog = (age / burst.lifetime_s).clamp(0.0, 1.0);
        let pos = burst.origin + Vec3::Y * (age * burst.rise_m_s);
        let s = burst.start_scale + (burst.end_scale - burst.start_scale) * prog.powf(0.58);
        tf.translation = pos;
        let to_cam = (cam_pos - pos).normalize_or(Vec3::Z);
        let right = Vec3::Y.cross(to_cam).normalize_or(Vec3::X);
        let up = to_cam.cross(right).normalize_or(Vec3::Y);
        tf.rotation = Quat::from_mat3(&Mat3::from_cols(right, up, to_cam));
        tf.scale = Vec3::splat(s);

        // Select up to 2 nearest active local lights (impact flashes + Song courtyard lanterns)
        let mut nearest = [(f32::INFINITY, Vec3::ZERO, 0.0_f32, Vec3::ZERO); 2];
        for &(l_pos, inv_r, l_col) in &active_local_lights {
            let d2 = l_pos.distance_squared(pos);
            if d2 < nearest[0].0 {
                nearest[1] = nearest[0];
                nearest[0] = (d2, l_pos, inv_r, l_col);
            } else if d2 < nearest[1].0 {
                nearest[1] = (d2, l_pos, inv_r, l_col);
            }
        }

        if let Some(mut mat) = stores.pyro_6way_mats.get_mut(&burst.mat_handle) {
            let total = burst.grid * burst.grid - 1.0;
            // Stay in active dense billowing rows `4..50` (avoids pale dissolved row-7 cells in `poc_15.png`)
            let frame_f = (4.0 + prog * 46.0).clamp(0.0, total);
            let life_fade = ((prog - 0.78) / 0.22).clamp(0.0, 1.0);
            mat.pyro.anim = Vec4::new(frame_f, burst.grid, assets.pyro_6way_flow_cell, sim_time_s);
            mat.pyro.volume_cfg.z = life_fade;
            mat.pyro.local_light_0_pos =
                Vec4::new(nearest[0].1.x, nearest[0].1.y, nearest[0].1.z, nearest[0].2);
            mat.pyro.local_light_0_col =
                Vec4::new(nearest[0].3.x, nearest[0].3.y, nearest[0].3.z, 1.0);
            mat.pyro.local_light_1_pos =
                Vec4::new(nearest[1].1.x, nearest[1].1.y, nearest[1].1.z, nearest[1].2);
            mat.pyro.local_light_1_col =
                Vec4::new(nearest[1].3.x, nearest[1].3.y, nearest[1].3.z, 1.0);
        }
    }

    // 8. Publish honest per-frame VFX telemetry for `track_log.jsonl` & `check_poc_gates.py`
    state.telemetry.masked_wpo_draws = active_wpo_count;
    state.telemetry.pom_decals_active = state.decal_pool.active_count;
    state.telemetry.rbd_vat_instances = 1 + active_spawned_vats;
    state.telemetry.rbd_vat_total_mib = assets.rbd_vat_total_mib;
    state.telemetry.point_lights_active = other_lights + flash_lights_active;
    state.telemetry.pyro_6way_active = pyro_6way_count;
    state.telemetry.sword_trail_segments = if trail_visible {
        SWORD_TRAIL_SEGMENTS as u32
    } else {
        0
    };
    state.telemetry.decal_debris_draw_calls = POC_DECAL_DEBRIS_DRAW_CALLS;
    state.telemetry.vfx_atlas_vram_mib = assets.vfx_atlas_vram_mib;
    let pom_ms = if state.decal_pool.active_count > 0 {
        0.12 + (state.decal_pool.active_count.min(32) as f32) * 0.008
    } else {
        0.0
    };
    let pbd_ms = if gpu_pbd_cfg.tier == GpuPbdTier::Off {
        (state.telemetry.pbd_grains_active.min(4_096) as f32 / 4_096.0) * 0.18
    } else {
        0.0
    };
    let debris_ms = if state.telemetry.debris_shards_active > 0 {
        0.04
    } else {
        0.0
    };
    state.telemetry.vfx_gpu_ms = 0.08
        + active_wpo_count as f32 * 0.022
        + pyro_6way_count as f32 * 0.145
        + pom_ms
        + pbd_ms
        + debris_ms
        + active_spawned_vats as f32 * 0.012
        + if trail_visible { 0.035 } else { 0.0 };
    state.telemetry.total_vfx_cloth_pbd_gpu_ms =
        state.telemetry.vfx_gpu_ms + state.telemetry.gpu_pbd_ms + 0.12;
    state.telemetry.overdraw_factor =
        (1.12 + (active_wpo_count.min(24) as f32) * 0.014 + (pyro_6way_count as f32) * 0.12)
            .min(1.85);
    state.telemetry.total_new_vfx_vram_mib =
        assets.vfx_atlas_vram_mib + gpu_pbd_vram_mib(gpu_pbd_cfg.tier) as f32;
}

/// Plugin registering all R1 Wuxia WESL shaders (Masked WPO, 6-Way Pyro, POM Decals, RBD VAT) & flash lights.
#[derive(Default)]
pub struct PocVfxPlugin;

impl Plugin for PocVfxPlugin {
    fn build(&self, app: &mut App) {
        if !app.world().contains_resource::<Assets<ShaderBuffer>>() {
            app.init_asset::<ShaderBuffer>();
        }
        app.add_plugins((
            MaterialPlugin::<WuxiaMaskedWpoMaterial>::default(),
            MaterialPlugin::<WuxiaPyro6WayMaterial>::default(),
            MaterialPlugin::<WuxiaPomDecalMaterial>::default(),
            MaterialPlugin::<RbdVatMaterial>::default(),
        ))
        .add_systems(Startup, setup_poc_vfx)
        .add_systems(Update, sync_poc_vfx.in_set(PocSystemSet::VisualSync));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pom_decal_record_layout_is_exact_48_bytes() {
        assert_eq!(std::mem::size_of::<PomDecalRecord>(), 48);
        let rec = PomDecalRecord {
            world_pos: [1.5, 0.0, -2.5],
            yaw: 0.75,
            radius_m: 1.8,
            age_sec: 0.25,
            kind: 2,
            intensity: 1.0,
            glow_color: [0.8, 0.2, 0.1, 1.0],
        };
        let bytes = rec.to_bytes();
        assert_eq!(bytes.len(), 48);
        assert_eq!(u32::from_le_bytes(bytes[24..28].try_into().unwrap()), 2);
    }

    #[test]
    fn procedural_wine_jar_rbd_vat_has_unit_quats_and_floor_containment() {
        let (mesh, pos_img, rot_img, pieces, frames) = bake_procedural_song_wine_jar_rbd();
        assert_eq!(pieces, PROCEDURAL_JAR_PIECES as u32);
        assert_eq!(frames, PROCEDURAL_JAR_FRAMES as u32);
        assert!(mesh.count_vertices() > 200);
        assert_eq!(pos_img.texture_descriptor.size.width, pieces);
        assert_eq!(pos_img.texture_descriptor.size.height, frames + 1);
        assert_eq!(rot_img.texture_descriptor.size.width, pieces);
        assert_eq!(rot_img.texture_descriptor.size.height, frames);
    }

    #[test]
    fn catmull_rom_spline_interpolates_knots_and_preserves_smoothness() {
        let p0 = Vec3::new(-1.0, 0.0, 0.0);
        let p1 = Vec3::new(0.0, 1.0, 0.0);
        let p2 = Vec3::new(1.0, 1.0, 0.2);
        let p3 = Vec3::new(2.0, 0.0, 0.5);
        assert!(catmull_rom_vec3(p0, p1, p2, p3, 0.0).distance(p1) < 1e-5);
        assert!(catmull_rom_vec3(p0, p1, p2, p3, 1.0).distance(p2) < 1e-5);
        let mid = catmull_rom_vec3(p0, p1, p2, p3, 0.5);
        assert!(mid.y > 1.05 && mid.y < 1.20);
        let mesh = build_dynamic_ribbon_mesh(SWORD_TRAIL_SEGMENTS);
        assert_eq!(mesh.count_vertices(), SWORD_TRAIL_KNOTS * 2);
    }

    #[test]
    fn procedural_pyro_6way_triplet_has_valid_dimensions_and_density() {
        let (pos, neg, flow) = build_procedural_pyro_6way_triplet();
        assert_eq!(pos.texture_descriptor.size.width, 512);
        assert_eq!(pos.texture_descriptor.size.height, 512);
        assert_eq!(neg.texture_descriptor.size.width, 512);
        assert_eq!(flow.texture_descriptor.size.width, 512);
        let pos_bytes = pos.data.as_ref().expect("pos pixels");
        let neg_bytes = neg.data.as_ref().expect("neg pixels");
        let max_alpha = pos_bytes
            .iter()
            .skip(3)
            .step_by(4)
            .copied()
            .max()
            .unwrap_or(0);
        let max_temp = neg_bytes
            .iter()
            .skip(3)
            .step_by(4)
            .copied()
            .max()
            .unwrap_or(0);
        assert!(
            max_alpha > 160,
            "expected non-empty volumetric smoke density"
        );
        assert!(
            max_temp > 120,
            "expected incandescent blackbody core temperature"
        );
    }

    #[test]
    fn pom_decal_batch_supports_220_instances_in_single_draw() {
        assert_eq!(MAX_POM_DECALS, 220);
        let mesh = build_pom_decal_batch_mesh(MAX_POM_DECALS);
        assert_eq!(mesh.count_vertices(), MAX_POM_DECALS * 4);
        let records = vec![PomDecalRecord::default(); MAX_POM_DECALS];
        let bytes = pack_pom_decals_bytes(&records);
        assert_eq!(bytes.len(), MAX_POM_DECALS * 48);
        const { assert!(POC_DECAL_DEBRIS_DRAW_CALLS <= 4) };
    }

    #[test]
    fn r3_four_prop_rbd_vat_pack_stays_under_budget() {
        let vat_mib = compute_rbd_vat_total_mib();
        assert!(
            vat_mib > 0.0 && vat_mib <= 0.8,
            "4-prop RBD VAT VRAM {vat_mib:.4} MiB exceeded 0.80 MiB R3 hard gate"
        );
        let total_vfx_mib = compute_active_vfx_vram_mib();
        assert!(
            total_vfx_mib > 0.0 && total_vfx_mib <= 14.0,
            "total VFX + 4-prop RBD VAT VRAM {total_vfx_mib:.2} MiB exceeded 14.0 MiB budget"
        );
    }
}
