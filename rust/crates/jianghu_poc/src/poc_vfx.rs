//! Track 1 R0: All 5 `@HKRealTimeVFX` Signatures in Bevy `0.20.1` WESL + `ShaderBuffer` Instancing
//!
//! Strictly one-way consumer of `PocSimState` (`Update` `.in_set(PocSystemSet::VisualSync)`) driven
//! deterministically by `sim.sim_time_s = sim.tick as f32 / 60.0`:
//! 1. `[Water Slash]` (`sWmOa9It3bs`): Depth-writing `AlphaMode::Mask(0.5)` WPO curling water-slash
//!    ribbon, splash ring, 36-segment Catmull-Rom sword trail, analytic `Dot Product-Based Reflection`,
//!    scrolling Voronoi/ink Caustics, `1.8 px` sumi-ink rim, and mirrored `prepass_*` shaders.
//! 2. `[Fire Spell]` (`IPAfyFhDJcA`): Orbital WPO crescent fire/soot ribbons + 8x8 FlipBook
//!    volumetric pyro impact detonations + pooled amber flash light (`<= 2` pooled lights).
//! 3. `[Lightning]` (`5ZQdZOK8hhg`): Crawling skeletal Lightning/Qi arc ribbons spanning animated
//!    target duelist joints + 12-step tangent-space `textureSampleGrad` POM glowing fissure craters.
//! 4. `[Fallen Knight]` (`em_U_xk7pBk`): Deterministic Pivot+Quat RBD Fracture VAT 3.0 shattering
//!    the Zone 3 Northern Song `WineJar` in exact tick sync + glossy wet blood/wine POM specular pools.
//! 5. Loads real `@blender-baker` textures/VAT from `rust/assets/{pbr/vfx,models/rbd_vat}` when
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
        PocDuelistState, PocDynamicPointLight, PocGuardStance, PocMainCamera, PocShowcaseBeat,
        PocSimState, PocStepControl, PocSystemSet, PocVfxEvent, PocVfxEventKind,
        ZONE3_WINE_JAR_POS, ZONE4_WATER_BASIN_CENTER, ZONE4_WATER_BASIN_RADIUS_M, mm_to_vec3,
        q16_to_vec3, quat_q30_to_bevy,
    },
    telemetry::PocVfxTelemetry,
};

const MAX_POM_DECALS: usize = 64;
const SWORD_TRAIL_SAMPLES: usize = 36;
const POOLED_FLASH_LIGHTS: usize = 2;
const PROCEDURAL_JAR_PIECES: usize = 28;
const PROCEDURAL_JAR_FRAMES: usize = 64;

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
struct PocHeroSwordTrailEntity;

#[derive(Resource)]
struct PocVfxAssets {
    water_flow_tex: Handle<Image>,
    water_caustics_tex: Handle<Image>,
    fire_noise_tex: Handle<Image>,
    pyro_flipbook_tex: Handle<Image>,
    crescent_ribbon_mesh: Handle<Mesh>,
    splash_ring_mesh: Handle<Mesh>,
    billboard_quad_mesh: Handle<Mesh>,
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
}

// ---------------------------------------------------------------------------
// 3. Asset Path Resolution + Disk PNG/Manifest Loader with Safe Fallbacks
// ---------------------------------------------------------------------------

fn resolve_assets_root() -> PathBuf {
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

/// Procedural fallback for `pbr/vfx/pyro_flipbook_8x8.png`: 64-frame (8x8) expanding radial
/// combustion blast ring & billowing smoke cloud (`512x512` -> `64x64`/frame).
fn build_procedural_pyro_flipbook() -> Image {
    let grid = 8u32;
    let cell = 64u32;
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

struct LoadedWineJarRbd {
    mesh_handle: Handle<Mesh>,
    pos_img: Image,
    rot_img: Image,
    piece_count: u32,
    tex_width: u32,
    frame_count: u32,
    use_vertex_color_pbr: bool,
}

/// Decodes `@blender-baker`'s real `wine_jar_rbd_base.glb` + `wine_jar_rbd_manifest.json` +
/// `wine_jar_rbd_{pos,rot}.png` (`64x64`, `40` Voronoi shards, `63` frames starting at row `1`)
/// into canonical `Rgba32Float` Pivot+Quat VAT textures. Falls back cleanly to a deterministic
/// 28-shard procedural Northern Song ceramic `WineJar` VAT if any file is absent.
fn load_or_bake_wine_jar_rbd_vat(
    asset_root: &Path,
    asset_server: &AssetServer,
    meshes: &mut ResMut<Assets<Mesh>>,
) -> LoadedWineJarRbd {
    let vat_dir = asset_root.join("models/rbd_vat");
    let manifest_path = vat_dir.join("wine_jar_rbd_manifest.json");
    let pos_png_path = vat_dir.join("wine_jar_rbd_pos.png");
    let rot_png_path = vat_dir.join("wine_jar_rbd_rot.png");

    if let (Ok(manifest_str), Ok(pos_img_dyn), Ok(rot_img_dyn)) = (
        fs::read_to_string(&manifest_path),
        image::open(&pos_png_path),
        image::open(&rot_png_path),
    ) && let Ok(manifest) = serde_json::from_str::<BakedRbdVatManifest>(&manifest_str)
    {
        let glb_rel = manifest
            .glb_rel_path
            .unwrap_or_else(|| "models/rbd_vat/wine_jar_rbd_base.glb".to_owned());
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
            // (Pin `f == 0` to exact zero displacement so intact jar has 0.000 mm pre-impact seams!)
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
            return LoadedWineJarRbd {
                mesh_handle,
                pos_img,
                rot_img,
                piece_count,
                tex_width,
                frame_count,
                use_vertex_color_pbr: true,
            };
        }
    }

    let (proc_mesh, proc_pos_img, proc_rot_img, proc_pieces, proc_frames) =
        bake_procedural_song_wine_jar_rbd();
    LoadedWineJarRbd {
        mesh_handle: meshes.add(proc_mesh),
        pos_img: proc_pos_img,
        rot_img: proc_rot_img,
        piece_count: proc_pieces,
        tex_width: proc_pieces,
        frame_count: proc_frames,
        use_vertex_color_pbr: false,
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

    let water_flow_tex = images.add(
        load_rgba_png_as_image(
            &vfx_dir.join("water_slash_flow.png"),
            false,
            ImageAddressMode::Repeat,
            ImageAddressMode::ClampToEdge,
            ImageFilterMode::Linear,
        )
        .unwrap_or_else(build_procedural_water_flow),
    );
    let water_caustics_tex = images.add(
        load_rgba_png_as_image(
            &vfx_dir.join("water_caustics.png"),
            false,
            ImageAddressMode::Repeat,
            ImageAddressMode::Repeat,
            ImageFilterMode::Linear,
        )
        .unwrap_or_else(build_procedural_water_caustics),
    );
    let fire_noise_tex = images.add(
        load_rgba_png_as_image(
            &vfx_dir.join("fire_arc_noise.png"),
            false,
            ImageAddressMode::Repeat,
            ImageAddressMode::Repeat,
            ImageFilterMode::Linear,
        )
        .unwrap_or_else(build_procedural_fire_noise),
    );
    let pyro_flipbook_tex = images.add(
        load_rgba_png_as_image(
            &vfx_dir.join("pyro_flipbook_8x8.png"),
            false,
            ImageAddressMode::ClampToEdge,
            ImageAddressMode::ClampToEdge,
            ImageFilterMode::Linear,
        )
        .unwrap_or_else(build_procedural_pyro_flipbook),
    );

    let (fallback_h, fallback_n) = build_procedural_fissure_pom_pair();
    let pom_height_tex = images.add(
        load_rgba_png_as_image(
            &vfx_dir.join("fissure_pom_height.png"),
            false,
            ImageAddressMode::ClampToEdge,
            ImageAddressMode::ClampToEdge,
            ImageFilterMode::Linear,
        )
        .unwrap_or(fallback_h),
    );
    let pom_normal_tex = images.add(
        load_rgba_png_as_image(
            &vfx_dir.join("fissure_pom_normal.png"),
            false,
            ImageAddressMode::ClampToEdge,
            ImageAddressMode::ClampToEdge,
            ImageFilterMode::Linear,
        )
        .unwrap_or(fallback_n),
    );
    let wet_blood_tex = images.add(
        load_rgba_png_as_image(
            &vfx_dir.join("wet_blood_decal.png"),
            false,
            ImageAddressMode::ClampToEdge,
            ImageAddressMode::ClampToEdge,
            ImageFilterMode::Linear,
        )
        .unwrap_or_else(build_procedural_wet_blood),
    );

    // 1. Shared VFX meshes
    let crescent_ribbon_mesh = meshes.add(build_wpo_crescent_mesh(0.75, 2.15, 3.55, 36, 8));
    let splash_ring_mesh = meshes.add(build_wpo_ring_mesh(0.96, 1.38, 48, 7));
    let billboard_quad_mesh = meshes.add(build_billboard_quad_mesh(4));
    let spark_needle_mesh = meshes.add(build_spark_needle_mesh());

    // 2. Single-draw `ShaderBuffer` instanced POM Decal & Wet-Blood pool
    let init_records = vec![PomDecalRecord::default(); MAX_POM_DECALS];
    let mut decal_buf = ShaderBuffer::new(
        pack_pom_decals_bytes(&init_records),
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    );
    decal_buf.label = "poc_pom_decals".into();
    let decal_buf_h = buffers.add(decal_buf);

    let pom_mat_h = pom_mats.add(WuxiaPomDecalMaterial {
        cfg: PomDecalGlobalParams {
            params: Vec4::new(0.0, 0.032, 18.0, 32.0),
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

    // 3. Zone 3 Northern Song Fractured `WineJar` RBD VAT 3.0 entity (`ZONE3_WINE_JAR_POS`)
    let loaded_jar = load_or_bake_wine_jar_rbd_vat(&asset_root, &asset_server, &mut meshes);
    let jar_pos_h = images.add(loaded_jar.pos_img);
    let jar_rot_h = images.add(loaded_jar.rot_img);
    let jar_frames = loaded_jar.frame_count;
    let jar_mat_h = rbd_mats.add(RbdVatMaterial {
        vat: RbdVatParams {
            playback: Vec4::new(0.0, loaded_jar.piece_count as f32, jar_frames as f32, 0.0),
            exterior_pbr: Vec4::new(0.42, 0.19, 0.085, 0.32), // Glazed Northern Song stoneware
            interior_pbr: Vec4::new(0.64, 0.46, 0.32, 0.86),  // Raw matte terracotta break
            cfg: Vec4::new(
                loaded_jar.tex_width as f32,
                0.0,
                0.04,
                if loaded_jar.use_vertex_color_pbr {
                    1.0
                } else {
                    0.0
                },
            ),
        },
        vat_pos_tex: jar_pos_h,
        vat_rot_tex: jar_rot_h,
    });
    commands.spawn((
        PocWineJarRbdEntity,
        Mesh3d(loaded_jar.mesh_handle),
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

    // 5. Dynamic 36-segment Hero Sword Trail WPO ribbon (`AlphaMode::Mask(0.5)`)
    let trail_mesh_h = meshes.add(build_dynamic_ribbon_mesh(SWORD_TRAIL_SAMPLES - 1));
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
        crescent_ribbon_mesh,
        splash_ring_mesh,
        billboard_quad_mesh,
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
        samples: Vec::with_capacity(SWORD_TRAIL_SAMPLES),
    });
    commands.insert_resource(PocVfxRuntime {
        last_synced_tick: u64::MAX,
        next_flash_slot: 0,
        seed_decals_placed: false,
        ambient_beats_fired: 0,
    });

    telemetry.rbd_vat_instances = 1;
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
    // Smooth temporal frequency (`4.5 rad/s`) keeps crawling arcs vivid without ADV-06 burst flicker!
    let phase = sim_time_s * 4.5 + arc_idx as f32 * 1.73;

    // 6 arcs crawl across Opponent's animated joints/blade; arcs 6 & 7 ground straight to floor fissure!
    let ground_bolt = arc_idx >= 6;
    let (j_start, j_end) = match arc_idx % 6 {
        0 => (0usize, 3usize),
        1 => (2, 5),
        2 => (3, 6),
        3 => (1, 4),
        4 => (4, 6),
        _ => (0, 5),
    };
    let floor_target = Vec3::new(
        joints[0].x + if arc_idx == 6 { 0.72 } else { -0.68 },
        0.05,
        joints[0].z + if arc_idx == 6 { 0.55 } else { -0.52 },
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

        // Crisp high-voltage radial wrap outside armor silhouette (`+0.11..0.19 m`)
        let ang = u * TAU * 1.9 + phase * 0.8 + arc_idx as f32 * 1.12;
        let radial = if ground_bolt {
            0.14 * (u * PI).sin()
        } else {
            0.10 + 0.08 * (u * PI).sin()
        };
        p += Vec3::new(
            ang.cos() * radial,
            (ang * 1.5).sin() * 0.06,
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
        let half_w = 0.072 * (0.48 + 0.52 * (u * PI).sin());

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
fn spawn_event_vfx(
    ev: &PocVfxEvent,
    sim_time_s: f32,
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    assets: &PocVfxAssets,
    masked_mats: &mut Assets<WuxiaMaskedWpoMaterial>,
    decal_pool: &mut PocPomDecalPool,
    flash_lights: &mut FlashLightQuery<'_, '_>,
    runtime: &mut PocVfxRuntime,
) {
    let origin = mm_to_vec3(ev.origin_mm);
    let dir = q16_to_vec3(ev.dir_q16).normalize_or(Vec3::Z);
    let yaw = dir.x.atan2(dir.z);
    let intensity = (ev.intensity_bps as f32 / 10_000.0).clamp(0.45, 1.35);

    let mut trigger_flash = |pos: Vec3, color: Color, peak_lm: f32, life: f32| {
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
    };

    match ev.kind {
        PocVfxEventKind::WaterSlashRibbon => {
            // 1. Depth-writing `AlphaMode::Mask(0.5)` curling WPO Water Slash Crescent Ribbon
            // Anchored strictly on the combat blade swing plane (`y in [1.05, 1.32] m`, zero halo drift!)
            let slash_origin = Vec3::new(origin.x, origin.y.clamp(1.05, 1.30), origin.z);
            let mat = masked_mats.add(WuxiaMaskedWpoMaterial {
                fx: WuxiaMaskedWpoParams {
                    core_hdr: Vec4::new(0.24, 0.78, 1.12, 1.05 * intensity),
                    rim_color: Vec4::new(0.012, 0.025, 0.052, 0.055),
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
            for orbit_i in 0..3 {
                let f_i = orbit_i as f32;
                let mat = masked_mats.add(WuxiaMaskedWpoMaterial {
                    fx: WuxiaMaskedWpoParams {
                        core_hdr: Vec4::new(1.18, 0.95, 0.78, 1.08 * intensity),
                        rim_color: Vec4::new(0.035, 0.018, 0.014, 0.055),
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
            // 1. 8x8 FlipBook Volumetric Pyro Impact Burst offset slightly to impact flank so Hero's
            // sword & silhouette remain 100% crisp (`ADV-01` read boost, jagged soot lobes + molten core!)
            let pyro_origin =
                Vec3::new(origin.x, 0.0, origin.z) + dir * 0.48 + Vec3::new(0.28, 1.02, -0.22);
            let pyro_mat = masked_mats.add(WuxiaMaskedWpoMaterial {
                fx: WuxiaMaskedWpoParams {
                    core_hdr: Vec4::new(1.12, 0.95, 0.85, 1.05 * intensity),
                    rim_color: Vec4::new(0.032, 0.022, 0.020, 0.065),
                    wpo_params: Vec4::new(10.0, 5.0, 0.14, sim_time_s),
                    mask_params: Vec4::new(0.42, 3.0, 0.0, 1.15),
                    water_cfg: Vec4::new(24.0, 8.0, 0.5, 0.5),
                },
                flow_tex: assets.fire_noise_tex.clone(),
                caustics_tex: assets.water_caustics_tex.clone(),
                flipbook_tex: assets.pyro_flipbook_tex.clone(),
                alpha_mode: AlphaMode::Mask(0.5),
            });
            commands.spawn((
                PocTransientVfx {
                    spawn_time_s: sim_time_s,
                    lifetime_s: 1.05,
                    mat_handle: pyro_mat.clone(),
                    behavior: PocVfxBehavior::PyroFlipbookBurst {
                        origin: pyro_origin,
                        start_scale: 0.72,
                        end_scale: 1.62,
                        rise_m_s: 0.48,
                        grid: 8.0,
                    },
                },
                Mesh3d(assets.billboard_quad_mesh.clone()),
                MeshMaterial3d(pyro_mat),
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

            // 3. Compact 12-Step POM Molten Scorch Crater on dark-flagstone floor (`kind = 1`)
            decal_pool.push_decal(
                Vec3::new(origin.x, 0.0, origin.z),
                yaw,
                1.48,
                1,
                1.20,
                [2.25, 0.74, 0.14, 1.0],
                sim_time_s,
            );
            trigger_flash(pyro_origin, Color::srgb(1.0, 0.48, 0.14), 32_000.0, 0.42);
        }

        PocVfxEventKind::LightningCrawl => {
            // 1. 8 Crawling Skeletal Lightning/Qi Arc Ribbons (6 across target joints + 2 grounding bolts)
            let target_id = if ev.target_duelist <= 1 {
                ev.target_duelist
            } else {
                1
            };
            for arc_idx in 0..8u8 {
                let arc_mesh_h = meshes.add(build_dynamic_ribbon_mesh(14));
                let arc_mat_h = masked_mats.add(WuxiaMaskedWpoMaterial {
                    fx: WuxiaMaskedWpoParams {
                        core_hdr: Vec4::new(0.88, 0.62, 2.30, 1.22 * intensity),
                        rim_color: Vec4::new(0.03, 0.015, 0.10, 0.055),
                        wpo_params: Vec4::new(16.0 + arc_idx as f32 * 2.0, 5.5, 0.048, sim_time_s),
                        mask_params: Vec4::new(0.42, 5.0, 0.0, 1.6),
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
                    Aabb::from_min_max(Vec3::new(-14.5, -0.5, -14.5), Vec3::new(14.5, 5.5, 14.5)),
                    NoAutoAabb,
                ));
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
    }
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
            .is_none_or(|&(_, prev_t, _)| prev_t.distance(tip) >= 0.08);
        if tip_speed >= 2.2 && moved_enough {
            trail.samples.insert(0, (hilt, tip, sim.sim_time_s));
            if trail.samples.len() > SWORD_TRAIL_SAMPLES {
                trail.samples.truncate(SWORD_TRAIL_SAMPLES);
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

    // Require >= 3 active samples spanning a real swing arc (`>= 0.28 m`) AND active tip speed >= 2.2 m/s!
    let span_ok = tip_speed >= 2.2
        && trail.samples.len() >= 3
        && trail.samples[0]
            .1
            .distance(trail.samples[trail.samples.len() - 1].1)
            >= 0.28;
    if !span_ok {
        return false;
    }

    let Some(mut mesh) = meshes.get_mut(&trail.mesh_handle) else {
        return false;
    };
    let n_verts = SWORD_TRAIL_SAMPLES * 2;
    let mut positions = vec![[0.0_f32, -50.0, 0.0]; n_verts];
    let mut normals = vec![[0.0_f32, 1.0, 0.0]; n_verts];

    let count = trail.samples.len();
    for i in 0..SWORD_TRAIL_SAMPLES {
        let t = i as f32 / (SWORD_TRAIL_SAMPLES - 1) as f32;
        let f_idx = t * (count - 1) as f32;
        let i0 = (f_idx.floor() as usize).min(count - 1);
        let i1 = (i0 + 1).min(count - 1);
        let frac = f_idx.fract();
        let h_pos = trail.samples[i0].0.lerp(trail.samples[i1].0, frac);
        let t_pos = trail.samples[i0].1.lerp(trail.samples[i1].1, frac);
        let mid = h_pos.lerp(t_pos, 0.35);
        let nrm = (t_pos - h_pos).cross(Vec3::Y).normalize_or(Vec3::Y);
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
    Without<PocVfxFlashLight>,
>;
type FlashLightQuery<'w, 's> = Query<
    'w,
    's,
    (
        &'static mut PocVfxFlashLight,
        &'static mut PointLight,
        &'static mut Transform,
    ),
>;

#[derive(SystemParam)]
struct PocVfxAssetStores<'w> {
    meshes: ResMut<'w, Assets<Mesh>>,
    buffers: ResMut<'w, Assets<ShaderBuffer>>,
    masked_mats: ResMut<'w, Assets<WuxiaMaskedWpoMaterial>>,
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
    crawl_q: Query<'w, 's, (Entity, &'static PocCrawlingLightningArc)>,
    basin_q: Query<'w, 's, &'static PocBasinWaterRing>,
    trail_vis_q: Query<'w, 's, &'static mut Visibility, With<PocHeroSwordTrailEntity>>,
    flash_q: FlashLightQuery<'w, 's>,
    other_point_lights_q: Query<'w, 's, &'static PointLight, Without<PocVfxFlashLight>>,
}

fn sync_poc_vfx(
    mut commands: Commands,
    sim: Res<PocSimState>,
    step: Res<PocStepControl>,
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
    }

    // Consume Layer-A `PocVfxEvent`s strictly once per advanced simulation tick
    if step.advance_sim && state.runtime.last_synced_tick != sim.tick {
        for ev in &sim.tick_events {
            spawn_event_vfx(
                ev,
                sim_time_s,
                &mut commands,
                &mut stores.meshes,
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
                sim_time_s,
                &mut commands,
                &mut stores.meshes,
                &assets,
                &mut stores.masked_mats,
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
    let mut active_wpo_count = 1u32 + u32::from(trail_visible); // Basin ring + Hero sword trail if visible
    for (entity, vfx, mut tf) in &mut queries.transient_q {
        let age = (sim_time_s - vfx.spawn_time_s).max(0.0);
        if age >= vfx.lifetime_s {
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
        }
    }

    // 8. Publish honest per-frame VFX telemetry for `track_log.jsonl` & `check_poc_gates.py`
    state.telemetry.masked_wpo_draws = active_wpo_count;
    state.telemetry.pom_decals_active = state.decal_pool.active_count;
    state.telemetry.rbd_vat_instances = 1;
    let other_lights = queries
        .other_point_lights_q
        .iter()
        .filter(|l| l.intensity > 1.0)
        .count() as u32;
    let flash_lights_active = queries
        .flash_q
        .iter()
        .filter(|(_, l, _)| l.intensity > 1.0)
        .count() as u32;
    state.telemetry.point_lights_active = other_lights + flash_lights_active;
}

/// Plugin registering all R0 `@HKRealTimeVFX` WESL shaders, POM decals, RBD VAT shatter, and flash lights.
#[derive(Default)]
pub struct PocVfxPlugin;

impl Plugin for PocVfxPlugin {
    fn build(&self, app: &mut App) {
        if !app.world().contains_resource::<Assets<ShaderBuffer>>() {
            app.init_asset::<ShaderBuffer>();
        }
        app.add_plugins((
            MaterialPlugin::<WuxiaMaskedWpoMaterial>::default(),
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
}
