//! Wave-16 (`M124`, Track `W16-6`): Zero-Churn Houdini 22.0.508 Indie Battle VFX Pools.
//!
//! Pre-allocates four fixed-capacity, `NotShadowCaster`, zero-entity-churn GPU VFX pools once
//! during `setup_sota_vfx`, driven strictly read-only by `SimWorld::battle_cues` (`BattleCueRing`,
//! onset latency `<= 2` frames) and `LocomotionStepVfxFrame` (`180°` `PivotScuff` dust kicks):
//! 1. **`ShockwaveRefractPool`** (`<= 8` slots): `WuxiaShockwaveRefractMaterial` + Houdini 22
//!    `qi_shockwave_refract.png` (chromatic air-lensing ring on `ParryDeflect`, `BladeHitImpact`,
//!    heavy weapon peaks, and elemental detonations).
//! 2. **`EvadeWindPool`** (`<= 8` slots): Pre-allocated unlit textured `StandardMaterial`
//!    (`AlphaMode::Blend`, `double_sided: true`, `cull_mode: None`) stepping Houdini 22's 4×4
//!    `evade_wind_shear_atlas.png` cleanly in-place via `uv_transform: Affine2` (full 0..0.85
//!    visibility, zero shader alpha clamp, zero `ClampToEdge` border smear).
//! 3. **`ParrySparkPool`** (`<= 12` slots): Pre-allocated unlit textured `StandardMaterial`
//!    (`AlphaMode::Add`, `double_sided: true`, `cull_mode: None`) stepping Houdini 22's 4×4
//!    `parry_clash_sparks_atlas.png` cleanly in-place via `uv_transform: Affine2` (crisp HDR
//!    forged-steel/azure clash sparks with zero black card borders).
//! 4. **`BattlePyroDustPool`** (`<= 24` slots: `12` ember wake + `12` dust kick): `PyroMaterial`
//!    backed by Houdini 22 6-way `battle_ember_wake_6way{,_neg,_flow}.png` and
//!    `battle_dust_kick_6way{,_neg,_flow}.png` on heavy strikes, `EvadeLaunch`/`EvadeBrake`,
//!    `180°` `PivotScuff` turns, `CollapseFall`, and RBD prop shatters.
//!
//! Verifies all 12 Houdini 22 catalog PNGs' SHA-256 while uploading only the pool-bound linear
//! `TextureFormat::Rgba8Unorm` textures (`is_srgb = false`) once into `Assets<Image>` (avoiding
//! duplicate GPU upload of `blade_slash_*` already owned by `BattleShaderTextures` in `vfx.rs`).

use std::{
    f32::consts::{FRAC_PI_2, TAU},
    path::Path,
};

use bevy::{
    asset::RenderAssetUsages,
    image::{ImageAddressMode, ImageFilterMode, ImageSampler, ImageSamplerDescriptor},
    light::NotShadowCaster,
    math::Affine2,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};
use jianghu_sim::{
    BattleCueEvent, BattleCueKind, CombatBeatKind, SimWorld, WeaponFamily as SimWeaponFamily,
    WeatherRegime,
};
use jianghu_vfx::{
    battle_catalog::{
        BattleVfxAssetId, BattleVfxCatalog, WeaponFamily as VfxWeaponFamily, WeaponSpectralProfile,
    },
    pyro::render::{PyroAtlas, PyroLook, PyroMaterial},
};

use super::{
    MAX_POOLED_FLASH_LIGHTS, SotaPooledFlashLight, build_procedural_6way_triplet, make_rgba8_image,
};
use crate::{
    SimRes,
    actors::m,
    framing::PlayView,
    loco_sota::{FootSurface, StepEventKind},
    vfx::{
        BattleShaderTextures, BattleTelemetryBus, ComboBeatVfxScale, FormaWeaponPalette,
        WuxiaShockwaveRefractMaterial, WuxiaShockwaveRefractParams,
    },
};

/// Hard pre-allocated slot cap for chromatic air-refraction shockwaves (`#932` / `#935`).
pub const MAX_SHOCKWAVE_REFRACT_SLOTS: usize = 8;
/// Hard pre-allocated slot cap for directional Qinggong evade wind-shear cards (`#932` / `#935`).
pub const MAX_EVADE_WIND_SLOTS: usize = 8;
/// Hard pre-allocated slot cap for forged-steel parry/clash spark flipbooks (`#932` / `#935`).
pub const MAX_PARRY_SPARK_SLOTS: usize = 12;
/// Hard pre-allocated slot cap for Houdini 22 6-way ember wakes (`0..12`) + dust kicks (`12..24`).
pub const MAX_BATTLE_PYRO_DUST_SLOTS: usize = 24;
/// Ember-wake sub-pool capacity inside [`BattlePyroDustPool`].
pub const BATTLE_EMBER_SLOTS: usize = 12;
/// Dust-kick sub-pool capacity inside [`BattlePyroDustPool`].
pub const BATTLE_DUST_SLOTS: usize = MAX_BATTLE_PYRO_DUST_SLOTS - BATTLE_EMBER_SLOTS;

/// Total pre-allocated zero-churn battle VFX pool entities spawned once at startup (`52`).
#[allow(dead_code)]
pub const TOTAL_PREALLOCATED_BATTLE_POOL_ENTITIES: usize = MAX_SHOCKWAVE_REFRACT_SLOTS
    + MAX_EVADE_WIND_SLOTS
    + MAX_PARRY_SPARK_SLOTS
    + MAX_BATTLE_PYRO_DUST_SLOTS;

/// Warm forged-steel pale-gold HDR tint for crisp radiating spark needles (`#958 P0-2`, `W21-2`).
pub const FORGED_STEEL_GOLD_HDR: Vec3 = Vec3::new(1.88, 1.44, 0.72);
/// Flipbook start offset skipping ALL 4 dandelion starburst frames `0..3` in `parry_clash_sparks_atlas.png`
/// (`tile 5` = row 1, col 1 -> strictly crisp radiating forged-steel spark needles!).
pub const PARRY_SPARK_UV_START: f32 = 0.34;
/// Refined Northern Song celadon-jade / silver-mist tint for directional Qinggong evade wind (`#963`).
pub const CELADON_JADE_WIND_RGB: Vec3 = Vec3::new(0.58, 0.88, 0.82);
/// Soft pale silver-mist settle tint for evade braking slipstreams.
pub const SILVER_MIST_WIND_RGB: Vec3 = Vec3::new(0.72, 0.86, 0.82);

/// Returns `true` strictly for fire/ember martial attacks allowed to emit `BattlePyroDustKind::EmberWake`.
#[inline]
#[must_use]
pub const fn is_fire_ember_strike(weapon: SimWeaponFamily, beat: CombatBeatKind) -> bool {
    matches!(beat, CombatBeatKind::Ultimate)
        || (matches!(weapon, SimWeaponFamily::Dadao)
            && matches!(beat, CombatBeatKind::Heavy | CombatBeatKind::Riposte))
}

/// Returns `true` strictly for finisher / high-impact combat beats allowed to spawn a Mach
/// shockwave ring or detached FORMA `剑气` convex-front sword wave (`Light1` & `Light2` stay crisp!).
#[inline]
#[must_use]
pub const fn is_shockwave_beat(beat: CombatBeatKind) -> bool {
    matches!(
        beat,
        CombatBeatKind::Light3
            | CombatBeatKind::Heavy
            | CombatBeatKind::Ultimate
            | CombatBeatKind::Riposte
    )
}

/// Maps authoritative simulation [`SimWeaponFamily`] 1-to-1 to [`VfxWeaponFamily`].
#[inline]
#[must_use]
pub const fn sim_weapon_to_vfx_family(weapon: SimWeaponFamily) -> VfxWeaponFamily {
    match weapon {
        SimWeaponFamily::Jian => VfxWeaponFamily::Jian,
        SimWeaponFamily::Dadao => VfxWeaponFamily::Dadao,
        SimWeaponFamily::Qiang => VfxWeaponFamily::Qiang,
        SimWeaponFamily::Tieshan => VfxWeaponFamily::Tieshan,
        SimWeaponFamily::Tiegon => VfxWeaponFamily::Tiegon,
        SimWeaponFamily::Shuangbi => VfxWeaponFamily::Shuangbi,
        SimWeaponFamily::Unarmed => VfxWeaponFamily::Unarmed,
    }
}

/// Returns the AgX-safe Houdini 22 [`WeaponSpectralProfile`] for the hero's currently equipped weapon.
#[inline]
#[must_use]
pub fn hero_weapon_spectral_profile(sim: &SimWorld) -> WeaponSpectralProfile {
    sim_weapon_to_vfx_family(sim.player.combat_style_state.weapon).spectral_profile()
}

/// Computes the exact 4×4 flipbook sub-tile UV `Affine2` transform for frame `0..16`.
#[inline]
#[must_use]
pub fn flipbook_4x4_uv_transform(progress_01: f32) -> Affine2 {
    let idx = ((progress_01.clamp(0.0, 0.999) * 16.0).floor() as u32).min(15);
    let col = (idx % 4) as f32;
    let row = (idx / 4) as f32;
    Affine2::from_scale_angle_translation(Vec2::splat(0.25), 0.0, Vec2::new(col * 0.25, row * 0.25))
}

/// Shared single-handle linear (`TextureFormat::Rgba8Unorm`, `is_srgb = false`) texture bank
/// for the Houdini 22.0.508 Indie battle VFX pools (`<= 12 MiB` combined budget with `vfx.rs`).
pub struct BattleVfxTextureBank {
    pub evade_wind_shear_atlas: Handle<Image>,
    pub parry_clash_sparks_atlas: Handle<Image>,
    pub qi_shockwave_refract: Handle<Image>,
    pub ember_wake_atlas: PyroAtlas,
    pub dust_kick_atlas: PyroAtlas,
    #[allow(dead_code)]
    pub disk_assets_verified: u32,
    pub total_vram_bytes: u64,
}

fn rgba_image_to_linear_bevy(rgba: image::RgbaImage) -> (Image, u64) {
    let width = rgba.width();
    let height = rgba.height();
    let bytes = u64::from(width) * u64::from(height) * 4;
    let mut img = Image::new(
        Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        rgba.into_raw(),
        TextureFormat::Rgba8Unorm,
        RenderAssetUsages::default(),
    );
    img.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::ClampToEdge,
        address_mode_v: ImageAddressMode::ClampToEdge,
        address_mode_w: ImageAddressMode::ClampToEdge,
        mag_filter: ImageFilterMode::Linear,
        min_filter: ImageFilterMode::Linear,
        mipmap_filter: ImageFilterMode::Linear,
        ..default()
    });
    (img, bytes)
}

/// Bilinearly resamples a `grid×grid` optical-flow atlas (`256×256` -> `512×512`) strictly inside
/// each cell so `PyroAtlas::procedural` receives equal square dimensions with zero cell bleed.
fn upsample_flow_atlas_per_cell(
    src: &image::RgbaImage,
    target_dim: u32,
    grid: u32,
) -> image::RgbaImage {
    let sw = src.width();
    let sh = src.height();
    if sw == target_dim && sh == target_dim {
        return src.clone();
    }
    let src_cell = (sw / grid).max(1);
    let dst_cell = (target_dim / grid).max(1);
    let mut out = image::RgbaImage::new(target_dim, target_dim);
    for row in 0..grid {
        for col in 0..grid {
            let sx0 = col * src_cell;
            let sy0 = row * src_cell;
            let dx0 = col * dst_cell;
            let dy0 = row * dst_cell;
            for ly in 0..dst_cell {
                let fy = ((ly as f32 + 0.5) * (src_cell as f32 / dst_cell as f32) - 0.5)
                    .clamp(0.0, (src_cell - 1) as f32);
                let y0 = fy.floor() as u32;
                let y1 = (y0 + 1).min(src_cell - 1);
                let wy = fy - y0 as f32;
                for lx in 0..dst_cell {
                    let fx = ((lx as f32 + 0.5) * (src_cell as f32 / dst_cell as f32) - 0.5)
                        .clamp(0.0, (src_cell - 1) as f32);
                    let x0 = fx.floor() as u32;
                    let x1 = (x0 + 1).min(src_cell - 1);
                    let wx = fx - x0 as f32;
                    let p00 = src.get_pixel(sx0 + x0, sy0 + y0).0;
                    let p10 = src.get_pixel(sx0 + x1, sy0 + y0).0;
                    let p01 = src.get_pixel(sx0 + x0, sy0 + y1).0;
                    let p11 = src.get_pixel(sx0 + x1, sy0 + y1).0;
                    let mut px = [0u8; 4];
                    for ch in 0..4 {
                        let top = f32::from(p00[ch]) * (1.0 - wx) + f32::from(p10[ch]) * wx;
                        let bot = f32::from(p01[ch]) * (1.0 - wx) + f32::from(p11[ch]) * wx;
                        px[ch] = (top * (1.0 - wy) + bot * wy).round().clamp(0.0, 255.0) as u8;
                    }
                    out.put_pixel(dx0 + lx, dy0 + ly, image::Rgba(px));
                }
            }
        }
    }
    out
}

fn build_fallback_atlas_4x4(sparks: bool) -> Image {
    let size = 128u32;
    let cell = size / 4;
    let mut data = vec![0u8; (size * size * 4) as usize];
    for row in 0..4 {
        for col in 0..4 {
            let f = (row * 4 + col) as f32 / 15.0;
            let env = (1.0 - f).powf(0.75);
            for ly in 0..cell {
                let v = (ly as f32 + 0.5) / cell as f32 - 0.5;
                for lx in 0..cell {
                    let u = (lx as f32 + 0.5) / cell as f32 - 0.5;
                    let r = (u * u + v * v).sqrt() * 2.0;
                    let ang = v.atan2(u);
                    let pattern = if sparks {
                        let rays = (ang * 9.0 + f * 3.0).cos().abs().powf(4.0);
                        let ring = (1.0 - ((r - (0.15 + f * 0.65)).abs() / 0.24)).clamp(0.0, 1.0);
                        (rays * ring * env).clamp(0.0, 1.0)
                    } else {
                        let swirl = (ang * 3.0 - r * 7.0 + f * 4.5).sin() * 0.5 + 0.5;
                        let band = (1.0 - (r - 0.55).abs() * 2.2).clamp(0.0, 1.0);
                        (swirl * band * env).clamp(0.0, 1.0)
                    };
                    let idx = (((row * cell + ly) * size + (col * cell + lx)) * 4) as usize;
                    data[idx] = (pattern * 255.0) as u8;
                    data[idx + 1] = (pattern * 210.0) as u8;
                    data[idx + 2] = (pattern * 175.0) as u8;
                    data[idx + 3] = (pattern * 255.0) as u8;
                }
            }
        }
    }
    make_rgba8_image(size, size, data, false, ImageAddressMode::ClampToEdge)
}

fn build_fallback_shockwave_refract() -> Image {
    let size = 128u32;
    let mut data = vec![0u8; (size * size * 4) as usize];
    for y in 0..size {
        let dy = ((y as f32 + 0.5) / size as f32 - 0.5) * 2.0;
        for x in 0..size {
            let dx = ((x as f32 + 0.5) / size as f32 - 0.5) * 2.0;
            let r = (dx * dx + dy * dy).sqrt();
            let ring = (-(r - 0.62).powi(2) / 0.032).exp();
            let inv = if r > 1e-4 { 1.0 / r } else { 0.0 };
            let nx = (0.5 + dx * inv * ring * 0.42).clamp(0.0, 1.0);
            let ny = (0.5 + dy * inv * ring * 0.42).clamp(0.0, 1.0);
            let idx = ((y * size + x) * 4) as usize;
            data[idx] = (nx * 255.0) as u8;
            data[idx + 1] = (ny * 255.0) as u8;
            data[idx + 2] = (ring * 245.0) as u8;
            data[idx + 3] = (ring * 255.0) as u8;
        }
    }
    make_rgba8_image(size, size, data, false, ImageAddressMode::ClampToEdge)
}

impl BattleVfxTextureBank {
    /// Verifies all 12 Houdini 22.0.508 Indie battle VFX PNGs via [`BattleVfxCatalog`] while
    /// uploading only the 9 pool-bound linear `Rgba8Unorm` handles (`is_srgb = false`) into
    /// `Assets<Image>` — avoiding duplicate `2.5 MiB` GPU copies of `blade_slash_*` (already
    /// loaded by `BattleShaderTextures` in `vfx.rs`) and unused flow maps.
    pub fn load(assets_root: &Path, images: &mut Assets<Image>) -> Self {
        let battle_dir = assets_root.join("vfx/battle");
        let catalog = BattleVfxCatalog::open(&battle_dir).ok();
        let mut disk_assets_verified = 0u32;
        let mut total_vram_bytes = 0u64;

        // Verify SHA-256 of catalog textures owned by sibling shaders (`vfx/trail.rs`) or auxiliary
        // flow channels without duplicating them in `Assets<Image>`.
        if let Some(ref cat) = catalog {
            for id in [
                BattleVfxAssetId::BladeSlashInkFlow,
                BattleVfxAssetId::BladeSlashFlowUv,
                BattleVfxAssetId::EvadeWindShearFlow,
            ] {
                if cat.load_verified(id).is_ok() {
                    disk_assets_verified += 1;
                }
            }
        }

        let mut load_single = |id: BattleVfxAssetId, fallback: fn() -> Image| -> Handle<Image> {
            if let Some(ref cat) = catalog
                && let Ok(rgba) = cat.load_verified(id)
            {
                let (img, bytes) = rgba_image_to_linear_bevy(rgba);
                disk_assets_verified += 1;
                total_vram_bytes += bytes;
                return images.add(img);
            }
            let img = fallback();
            total_vram_bytes += u64::from(img.texture_descriptor.size.width)
                * u64::from(img.texture_descriptor.size.height)
                * 4;
            images.add(img)
        };

        let evade_wind_shear_atlas = load_single(BattleVfxAssetId::EvadeWindShearAtlas, || {
            build_fallback_atlas_4x4(false)
        });
        let parry_clash_sparks_atlas = load_single(BattleVfxAssetId::ParryClashSparksAtlas, || {
            build_fallback_atlas_4x4(true)
        });
        let qi_shockwave_refract = load_single(
            BattleVfxAssetId::QiShockwaveRefract,
            build_fallback_shockwave_refract,
        );

        let mut load_pyro_triplet = |pos_id: BattleVfxAssetId,
                                     neg_id: BattleVfxAssetId,
                                     flow_id: BattleVfxAssetId,
                                     default_flow_scale: f32|
         -> PyroAtlas {
            if let Some(ref cat) = catalog
                && let (Ok(pos_rgba), Ok(neg_rgba), Ok(flow_rgba)) = (
                    cat.load_verified(pos_id),
                    cat.load_verified(neg_id),
                    cat.load_verified(flow_id),
                )
            {
                let grid = cat.entry(pos_id).map_or(4u32, |e| e.cols.max(1));
                let flow_scale = cat
                    .entry(pos_id)
                    .map_or(default_flow_scale, |e| e.flow_scale_cell.clamp(0.01, 0.5));
                let dim = pos_rgba.width();
                let flow_matched = upsample_flow_atlas_per_cell(&flow_rgba, dim, grid);
                let (pos_img, _) = rgba_image_to_linear_bevy(pos_rgba);
                let (neg_img, _) = rgba_image_to_linear_bevy(neg_rgba);
                let (flow_img, _) = rgba_image_to_linear_bevy(flow_matched);
                let atlas =
                    PyroAtlas::procedural(images, grid, flow_scale, (pos_img, neg_img, flow_img));
                disk_assets_verified += 3;
                total_vram_bytes += atlas.upload_bytes();
                return atlas;
            }
            let atlas = PyroAtlas::procedural(
                images,
                4,
                default_flow_scale,
                build_procedural_6way_triplet(4),
            );
            total_vram_bytes += atlas.upload_bytes();
            atlas
        };

        let ember_wake_atlas = load_pyro_triplet(
            BattleVfxAssetId::BattleEmberWake6Way,
            BattleVfxAssetId::BattleEmberWake6WayNeg,
            BattleVfxAssetId::BattleEmberWakeFlow,
            0.065,
        );
        let dust_kick_atlas = load_pyro_triplet(
            BattleVfxAssetId::BattleDustKick6Way,
            BattleVfxAssetId::BattleDustKick6WayNeg,
            BattleVfxAssetId::BattleDustKickFlow,
            0.042,
        );

        Self {
            evade_wind_shear_atlas,
            parry_clash_sparks_atlas,
            qi_shockwave_refract,
            ember_wake_atlas,
            dust_kick_atlas,
            disk_assets_verified,
            total_vram_bytes,
        }
    }
}

// ---------------------------------------------------------------------------
// Pre-Allocated Zero-Churn Pool Slot Components & State
// ---------------------------------------------------------------------------

#[derive(Component, Clone, Copy, Debug)]
pub struct ShockwaveRefractSlot(pub usize);

#[derive(Component, Clone, Copy, Debug)]
pub struct EvadeWindSlot(pub usize);

#[derive(Component, Clone, Copy, Debug)]
pub struct ParrySparkSlot(pub usize);

#[derive(Component, Clone, Copy, Debug)]
pub struct BattlePyroDustSlot(pub usize);

#[derive(Clone)]
struct ShockwaveSlotState {
    active: bool,
    spawn_time_s: f32,
    lifetime_s: f32,
    origin: Vec3,
    yaw_rad: f32,
    flat_ground: bool,
    arc_mode: bool,
    drift_mps: f32,
    slash_tilt: f32,
    tendril_weight: f32,
    start_scale: f32,
    end_scale: f32,
    rim_hdr: Vec3,
    chroma_hdr: Vec3,
    refract_strength: f32,
    base_opacity: f32,
    mat: Handle<WuxiaShockwaveRefractMaterial>,
}

#[derive(Clone)]
struct EvadeWindSlotState {
    active: bool,
    spawn_time_s: f32,
    lifetime_s: f32,
    origin: Vec3,
    dir: Vec3,
    drift_mps: f32,
    start_scale: Vec3,
    end_scale: Vec3,
    tint_rgb: Vec3,
    mat: Handle<StandardMaterial>,
}

#[derive(Clone)]
struct ParrySparkSlotState {
    active: bool,
    spawn_time_s: f32,
    lifetime_s: f32,
    origin: Vec3,
    dir: Vec3,
    drift_mps: f32,
    roll_rad: f32,
    start_scale: f32,
    end_scale: f32,
    core_hdr: Vec3,
    mat: Handle<StandardMaterial>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BattlePyroDustKind {
    EmberWake,
    DustKick,
}

#[derive(Clone)]
struct PyroDustSlotState {
    kind: BattlePyroDustKind,
    active: bool,
    spawn_time_s: f32,
    lifetime_s: f32,
    origin: Vec3,
    vel: Vec3,
    start_scale: f32,
    end_scale: f32,
    smoke_tint: Vec4,
    emissive_cfg: Vec4,
    is_indoors: bool,
    frame_count: f32,
    mat: Handle<PyroMaterial>,
}

/// Zero-churn Houdini 22.0.508 Indie battle VFX pool resource owning all 4 fixed-capacity pools
/// (`8 + 8 + 12 + 24 = 52` pre-allocated entities, ZERO per-strike spawn/despawn/material churn).
#[derive(Resource)]
pub struct BattleVfxPools {
    pub textures: BattleVfxTextureBank,
    shockwaves: Vec<ShockwaveSlotState>,
    shockwave_cursor: usize,
    evade_winds: Vec<EvadeWindSlotState>,
    evade_wind_cursor: usize,
    parry_sparks: Vec<ParrySparkSlotState>,
    parry_spark_cursor: usize,
    pyro_dust: Vec<PyroDustSlotState>,
    ember_cursor: usize,
    dust_cursor: usize,
    forma_textures_bound: bool,
    pub last_battle_cue_seq: u64,
    pub last_step_vfx_frame_seq: u64,
    pub total_battle_cues_triggered: u64,
    pub total_pivot_dust_triggered: u64,
}

impl BattleVfxPools {
    /// Pre-allocates all 4 Houdini 22 battle VFX pools once during `setup_sota_vfx`.
    pub fn setup(
        commands: &mut Commands,
        assets_root: &Path,
        quad_mesh: &Handle<Mesh>,
        images: &mut Assets<Image>,
        shock_mats: &mut Assets<WuxiaShockwaveRefractMaterial>,
        std_mats: &mut Assets<StandardMaterial>,
        pyro_mats: &mut Assets<PyroMaterial>,
    ) -> Self {
        let textures = BattleVfxTextureBank::load(assets_root, images);

        // 1. ShockwaveRefractPool (<= 8 slots, NotShadowCaster, shared qi_shockwave_refract.png;
        //    upgraded in-place to FORMA edge-streak & qi-tendril maps once BattleShaderTextures loads!)
        let mut shockwaves = Vec::with_capacity(MAX_SHOCKWAVE_REFRACT_SLOTS);
        for idx in 0..MAX_SHOCKWAVE_REFRACT_SLOTS {
            let mat = shock_mats.add(WuxiaShockwaveRefractMaterial {
                shock: WuxiaShockwaveRefractParams::default(),
                refract_tex: textures.qi_shockwave_refract.clone(),
                arc_erosion_tex: textures.qi_shockwave_refract.clone(),
                arc_tendrils_tex: textures.qi_shockwave_refract.clone(),
            });
            commands.spawn((
                ShockwaveRefractSlot(idx),
                Mesh3d(quad_mesh.clone()),
                MeshMaterial3d(mat.clone()),
                NotShadowCaster,
                Transform::from_xyz(0.0, -200.0, 0.0),
                Visibility::Hidden,
            ));
            shockwaves.push(ShockwaveSlotState {
                active: false,
                spawn_time_s: 0.0,
                lifetime_s: 0.20,
                origin: Vec3::ZERO,
                yaw_rad: 0.0,
                flat_ground: false,
                arc_mode: false,
                drift_mps: 0.0,
                slash_tilt: 0.0,
                tendril_weight: 0.0,
                start_scale: 0.28,
                end_scale: 1.15,
                rim_hdr: Vec3::new(1.15, 1.32, 1.48),
                chroma_hdr: Vec3::new(1.30, 0.88, 0.46),
                refract_strength: 0.55,
                base_opacity: 0.32,
                mat,
            });
        }

        // 2. EvadeWindPool (<= 8 slots, NotShadowCaster, unlit AlphaMode::Blend StandardMaterial
        //    stepping 4x4 Houdini `evade_wind_shear_atlas.png` cleanly via `uv_transform: Affine2`).
        let mut evade_winds = Vec::with_capacity(MAX_EVADE_WIND_SLOTS);
        for idx in 0..MAX_EVADE_WIND_SLOTS {
            let mat = std_mats.add(StandardMaterial {
                base_color: Color::linear_rgba(
                    CELADON_JADE_WIND_RGB.x,
                    CELADON_JADE_WIND_RGB.y,
                    CELADON_JADE_WIND_RGB.z,
                    0.65,
                ),
                base_color_texture: Some(textures.evade_wind_shear_atlas.clone()),
                uv_transform: flipbook_4x4_uv_transform(0.0),
                alpha_mode: AlphaMode::Blend,
                unlit: true,
                double_sided: true,
                cull_mode: None,
                depth_bias: 2.0,
                ..default()
            });
            commands.spawn((
                EvadeWindSlot(idx),
                Mesh3d(quad_mesh.clone()),
                MeshMaterial3d(mat.clone()),
                NotShadowCaster,
                Transform::from_xyz(0.0, -200.0, 0.0),
                Visibility::Hidden,
            ));
            evade_winds.push(EvadeWindSlotState {
                active: false,
                spawn_time_s: 0.0,
                lifetime_s: 0.32,
                origin: Vec3::ZERO,
                dir: Vec3::X,
                drift_mps: 2.2,
                start_scale: Vec3::new(0.68, 0.48, 1.0),
                end_scale: Vec3::new(1.65, 1.05, 1.0),
                tint_rgb: CELADON_JADE_WIND_RGB,
                mat,
            });
        }

        // 3. ParrySparkPool (<= 12 slots, NotShadowCaster, unlit AlphaMode::Add StandardMaterial
        //    stepping 4x4 Houdini `parry_clash_sparks_atlas.png` cleanly from tile 2..15 via `Affine2`).
        let mut parry_sparks = Vec::with_capacity(MAX_PARRY_SPARK_SLOTS);
        for idx in 0..MAX_PARRY_SPARK_SLOTS {
            let mat = std_mats.add(StandardMaterial {
                base_color: Color::linear_rgba(
                    FORGED_STEEL_GOLD_HDR.x,
                    FORGED_STEEL_GOLD_HDR.y,
                    FORGED_STEEL_GOLD_HDR.z,
                    1.0,
                ),
                base_color_texture: Some(textures.parry_clash_sparks_atlas.clone()),
                uv_transform: flipbook_4x4_uv_transform(PARRY_SPARK_UV_START),
                alpha_mode: AlphaMode::Add,
                unlit: true,
                double_sided: true,
                cull_mode: None,
                depth_bias: 2.5,
                ..default()
            });
            commands.spawn((
                ParrySparkSlot(idx),
                Mesh3d(quad_mesh.clone()),
                MeshMaterial3d(mat.clone()),
                NotShadowCaster,
                Transform::from_xyz(0.0, -200.0, 0.0),
                Visibility::Hidden,
            ));
            parry_sparks.push(ParrySparkSlotState {
                active: false,
                spawn_time_s: 0.0,
                lifetime_s: 0.20,
                origin: Vec3::ZERO,
                dir: Vec3::Y,
                drift_mps: 0.65,
                roll_rad: 0.0,
                start_scale: 0.26,
                end_scale: 0.84,
                core_hdr: FORGED_STEEL_GOLD_HDR,
                mat,
            });
        }

        // 4. BattlePyroDustPool (<= 24 slots: 12 ember wake + 12 dust kick, NotShadowCaster)
        let mut pyro_dust = Vec::with_capacity(MAX_BATTLE_PYRO_DUST_SLOTS);
        let ember_frames = textures.ember_wake_atlas.frame_count();
        let dust_frames = textures.dust_kick_atlas.frame_count();
        for idx in 0..MAX_BATTLE_PYRO_DUST_SLOTS {
            let kind = if idx < BATTLE_EMBER_SLOTS {
                BattlePyroDustKind::EmberWake
            } else {
                BattlePyroDustKind::DustKick
            };
            let atlas = match kind {
                BattlePyroDustKind::EmberWake => &textures.ember_wake_atlas,
                BattlePyroDustKind::DustKick => &textures.dust_kick_atlas,
            };
            let mat = pyro_mats.add(atlas.material(0.0, 0.0, PyroLook::default()));
            commands.spawn((
                BattlePyroDustSlot(idx),
                Mesh3d(quad_mesh.clone()),
                MeshMaterial3d(mat.clone()),
                NotShadowCaster,
                Transform::from_xyz(0.0, -200.0, 0.0),
                Visibility::Hidden,
            ));
            pyro_dust.push(PyroDustSlotState {
                kind,
                active: false,
                spawn_time_s: 0.0,
                lifetime_s: 0.55,
                origin: Vec3::ZERO,
                vel: Vec3::Y * 0.45,
                start_scale: 0.45,
                end_scale: 1.35,
                smoke_tint: Vec4::new(0.24, 0.21, 0.17, 0.42),
                emissive_cfg: Vec4::ZERO,
                is_indoors: false,
                frame_count: match kind {
                    BattlePyroDustKind::EmberWake => ember_frames,
                    BattlePyroDustKind::DustKick => dust_frames,
                },
                mat,
            });
        }

        Self {
            textures,
            shockwaves,
            shockwave_cursor: 0,
            evade_winds,
            evade_wind_cursor: 0,
            parry_sparks,
            parry_spark_cursor: 0,
            pyro_dust,
            ember_cursor: 0,
            dust_cursor: 0,
            forma_textures_bound: false,
            last_battle_cue_seq: 0,
            last_step_vfx_frame_seq: 0,
            total_battle_cues_triggered: 0,
            total_pivot_dust_triggered: 0,
        }
    }

    pub fn reset(&mut self) {
        for s in &mut self.shockwaves {
            s.active = false;
        }
        for s in &mut self.evade_winds {
            s.active = false;
        }
        for s in &mut self.parry_sparks {
            s.active = false;
        }
        for s in &mut self.pyro_dust {
            s.active = false;
        }
        self.last_battle_cue_seq = 0;
        self.last_step_vfx_frame_seq = 0;
    }

    #[allow(clippy::too_many_arguments)]
    pub fn trigger_shockwave(
        &mut self,
        origin: Vec3,
        yaw_rad: f32,
        flat_ground: bool,
        start_scale: f32,
        end_scale: f32,
        rim_hdr: Vec3,
        chroma_hdr: Vec3,
        refract_strength: f32,
        base_opacity: f32,
        spawn_time_s: f32,
        lifetime_s: f32,
    ) {
        let idx = self.shockwave_cursor % MAX_SHOCKWAVE_REFRACT_SLOTS;
        self.shockwave_cursor = self.shockwave_cursor.wrapping_add(1);
        let slot = &mut self.shockwaves[idx];
        slot.active = true;
        slot.spawn_time_s = spawn_time_s;
        // Crisp razor-thin Mach shockwave cadence (`0.18..0.22 s`, `end_scale <= 1.35 m`, `alpha <= 0.36`, `#958 P0-2`).
        slot.lifetime_s = lifetime_s.clamp(0.16, 0.24);
        slot.origin = origin;
        slot.yaw_rad = yaw_rad;
        slot.flat_ground = flat_ground;
        slot.arc_mode = false;
        slot.drift_mps = 0.0;
        slot.slash_tilt = 0.0;
        slot.tendril_weight = 0.0;
        slot.start_scale = start_scale.clamp(0.24, 0.52);
        slot.end_scale = end_scale.clamp((slot.start_scale + 0.28).max(0.85), 1.35);
        slot.rim_hdr = rim_hdr.clamp(Vec3::splat(0.20), Vec3::splat(1.75));
        slot.chroma_hdr = chroma_hdr.clamp(Vec3::splat(0.15), Vec3::splat(1.45));
        slot.refract_strength = refract_strength.clamp(0.18, 0.85);
        slot.base_opacity = base_opacity.clamp(0.14, 0.36);
    }

    /// Launches a detached FORMA **"Tight Convex Front, Eroding Wispy Wake"** `剑气` crescent
    /// shock-wave arc on `Light3` / `Heavy` / `Riposte` / `Ultimate` finishers (`W21-2`).
    #[allow(clippy::too_many_arguments)]
    pub fn trigger_sword_wave_arc(
        &mut self,
        origin: Vec3,
        yaw_rad: f32,
        slash_tilt: f32,
        drift_mps: f32,
        start_scale: f32,
        end_scale: f32,
        core_hdr: Vec3,
        mid_hue: Vec3,
        tendril_weight: f32,
        spawn_time_s: f32,
        lifetime_s: f32,
    ) {
        let idx = self.shockwave_cursor % MAX_SHOCKWAVE_REFRACT_SLOTS;
        self.shockwave_cursor = self.shockwave_cursor.wrapping_add(1);
        let slot = &mut self.shockwaves[idx];
        slot.active = true;
        slot.spawn_time_s = spawn_time_s;
        slot.lifetime_s = lifetime_s.clamp(0.18, 0.24);
        slot.origin = origin;
        slot.yaw_rad = yaw_rad;
        slot.flat_ground = true;
        slot.arc_mode = true;
        slot.drift_mps = drift_mps.clamp(1.6, 5.2);
        slot.slash_tilt = slash_tilt.clamp(-0.65, 0.65);
        slot.tendril_weight = tendril_weight.clamp(0.0, 1.0);
        slot.start_scale = start_scale.clamp(0.42, 0.68);
        slot.end_scale = end_scale.clamp((slot.start_scale + 0.32).max(0.95), 1.35);
        slot.rim_hdr = core_hdr.clamp(Vec3::splat(0.35), Vec3::splat(2.05));
        slot.chroma_hdr = mid_hue.clamp(Vec3::splat(0.12), Vec3::splat(1.40));
        slot.refract_strength = 0.58;
        slot.base_opacity = 0.34;
    }

    #[allow(clippy::too_many_arguments)]
    pub fn trigger_evade_wind(
        &mut self,
        origin: Vec3,
        dir: Vec3,
        drift_mps: f32,
        start_scale: Vec3,
        end_scale: Vec3,
        core_hdr: Vec3,
        ink_rgb: Vec3,
        spawn_time_s: f32,
        lifetime_s: f32,
    ) {
        let idx = self.evade_wind_cursor % MAX_EVADE_WIND_SLOTS;
        self.evade_wind_cursor = self.evade_wind_cursor.wrapping_add(1);
        let slot = &mut self.evade_winds[idx];
        slot.active = true;
        slot.spawn_time_s = spawn_time_s;
        slot.lifetime_s = lifetime_s.clamp(0.16, 0.42);
        slot.origin = origin;
        slot.dir = dir.normalize_or(Vec3::X);
        slot.drift_mps = drift_mps.clamp(0.0, 4.2);
        slot.start_scale = start_scale;
        slot.end_scale = end_scale;
        // Anchor EvadeWind strictly in Song celadon-jade / silver-mist (`G > B > R`), neutralizing
        // the baked atlas's native blue/violet bias so zero arcade purple-lavender appears (`#963`).
        let subtle = (core_hdr * 0.14 + ink_rgb * 0.08).clamp(Vec3::ZERO, Vec3::splat(0.22));
        let mut jade = (CELADON_JADE_WIND_RGB * 0.86 + subtle)
            .clamp(Vec3::new(0.42, 0.72, 0.66), Vec3::new(0.74, 0.96, 0.90));
        jade.x = jade.x.min(jade.y * 0.76);
        jade.z = jade.z.min(jade.y * 0.96);
        slot.tint_rgb = jade;
    }

    #[allow(clippy::too_many_arguments)]
    pub fn trigger_parry_sparks(
        &mut self,
        origin: Vec3,
        dir: Vec3,
        roll_rad: f32,
        start_scale: f32,
        end_scale: f32,
        core_hdr: Vec3,
        _rim_color: Vec3,
        spawn_time_s: f32,
        lifetime_s: f32,
    ) {
        let idx = self.parry_spark_cursor % MAX_PARRY_SPARK_SLOTS;
        self.parry_spark_cursor = self.parry_spark_cursor.wrapping_add(1);
        let slot = &mut self.parry_sparks[idx];
        slot.active = true;
        slot.spawn_time_s = spawn_time_s;
        slot.lifetime_s = lifetime_s.clamp(0.12, 0.30);
        slot.origin = origin;
        slot.dir = dir.normalize_or(Vec3::Y);
        slot.drift_mps = 0.72;
        slot.roll_rad = roll_rad;
        // Tight directional forged-steel spark needle scale (`0.20 -> 0.78 m`, zero orange dandelion puffs, `W21-2`).
        slot.start_scale = start_scale.clamp(0.18, 0.34);
        slot.end_scale = end_scale.clamp(slot.start_scale + 0.14, 0.78);
        slot.core_hdr = core_hdr.clamp(Vec3::splat(0.25), Vec3::splat(2.15));
    }

    #[allow(clippy::too_many_arguments)]
    pub fn trigger_ember_wake(
        &mut self,
        origin: Vec3,
        vel: Vec3,
        start_scale: f32,
        end_scale: f32,
        is_guoman: bool,
        is_indoors: bool,
        spawn_time_s: f32,
        lifetime_s: f32,
    ) {
        let idx = self.ember_cursor % BATTLE_EMBER_SLOTS;
        self.ember_cursor = self.ember_cursor.wrapping_add(1);
        let slot = &mut self.pyro_dust[idx];
        slot.active = true;
        slot.spawn_time_s = spawn_time_s;
        slot.lifetime_s = lifetime_s.clamp(0.22, 0.65);
        slot.origin = origin;
        slot.vel = vel;
        // Compact volumetric ember wake (`0.32 -> 0.88 m`, zero head-height campfire blobs, `#958 P0-2`).
        let max_end = if is_indoors { 0.70 } else { 0.88 };
        slot.start_scale = start_scale.clamp(0.26, 0.44);
        slot.end_scale = end_scale.clamp(slot.start_scale + 0.14, max_end);
        let alpha = if is_indoors {
            0.20
        } else if is_guoman {
            0.52
        } else {
            0.48
        };
        slot.smoke_tint = Vec4::new(0.11, 0.095, 0.088, alpha);
        slot.emissive_cfg = Vec4::new(1.52, 0.90, 0.40, if is_indoors { 1.10 } else { 1.72 });
        slot.is_indoors = is_indoors;
    }

    #[allow(clippy::too_many_arguments)]
    pub fn trigger_dust_kick(
        &mut self,
        origin: Vec3,
        vel: Vec3,
        start_scale: f32,
        end_scale: f32,
        is_guoman: bool,
        is_indoors: bool,
        spawn_time_s: f32,
        lifetime_s: f32,
    ) {
        let idx = BATTLE_EMBER_SLOTS + (self.dust_cursor % BATTLE_DUST_SLOTS);
        self.dust_cursor = self.dust_cursor.wrapping_add(1);
        let slot = &mut self.pyro_dust[idx];
        slot.active = true;
        slot.spawn_time_s = spawn_time_s;
        slot.lifetime_s = lifetime_s.clamp(0.22, 0.78);
        slot.origin = origin;
        slot.vel = vel;
        let max_end = if is_indoors { 0.72 } else { 1.28 };
        slot.start_scale = start_scale.clamp(0.24, max_end * 0.62);
        slot.end_scale = end_scale.clamp(slot.start_scale + 0.16, max_end);
        let alpha = if is_indoors {
            0.18
        } else if is_guoman {
            0.40
        } else {
            0.36
        };
        // Sunlit Song courtyard sandstone / warm parchment dust (zero magenta/mud blotch!).
        slot.smoke_tint = Vec4::new(0.46, 0.40, 0.31, alpha);
        slot.emissive_cfg = Vec4::ZERO;
        slot.is_indoors = is_indoors;
    }

    /// Zero-alloc 12-Style Boss Pantheon signature burst helper wiring every `BossMartialStyleId`'s
    /// non-magenta FORMA 3-swatch palette cleanly into the pre-allocated Houdini 22 pools.
    #[allow(dead_code)]
    pub fn trigger_boss_style_burst(
        &mut self,
        style: jianghu_sim::wuxia_boss_gauntlet::BossMartialStyleId,
        origin: Vec3,
        fwd: Vec3,
        sim_time: f32,
        is_guoman: bool,
        is_indoors: bool,
    ) {
        let prof = style.profile();
        let core = Vec3::from_array(crate::vfx::calibrate_vfx_hdr_rgb(
            prof.palette.core_hdr,
            2.10,
        ));
        let mid = Vec3::from_array(prof.palette.mid_hue);
        let wisp = Vec3::from_array(prof.palette.outer_wisp);
        let dir = fwd.normalize_or(Vec3::X);
        let yaw_rad = (-dir.z).atan2(dir.x);

        self.trigger_parry_sparks(
            origin + Vec3::Y * 1.12,
            dir,
            (style as u8 as f32) * 0.57,
            0.24,
            0.82,
            core,
            mid,
            sim_time,
            0.22,
        );
        self.trigger_evade_wind(
            origin + Vec3::Y * 0.88,
            dir,
            1.65,
            Vec3::new(0.58, 0.42, 1.0),
            Vec3::new(1.48, 0.92, 1.0),
            mid,
            wisp,
            sim_time,
            0.28,
        );
        self.trigger_shockwave(
            origin + Vec3::Y * 1.04,
            yaw_rad,
            false,
            0.30,
            1.12,
            core,
            mid,
            0.52,
            0.24,
            sim_time,
            0.20,
        );
        if matches!(
            style,
            jianghu_sim::wuxia_boss_gauntlet::BossMartialStyleId::BawangKuangdao
                | jianghu_sim::wuxia_boss_gauntlet::BossMartialStyleId::BainiaoChaofengQiang
                | jianghu_sim::wuxia_boss_gauntlet::BossMartialStyleId::ChilianRuanbian
        ) {
            self.trigger_ember_wake(
                origin + Vec3::Y * 0.62,
                dir * 0.72 + Vec3::Y * 0.40,
                0.34,
                0.92,
                is_guoman,
                is_indoors,
                sim_time,
                0.40,
            );
        } else {
            self.trigger_dust_kick(
                origin + Vec3::Y * 0.22,
                dir * 0.58 + Vec3::Y * 0.34,
                0.32,
                0.88,
                is_guoman,
                is_indoors,
                sim_time,
                0.38,
            );
        }
    }

    /// Active slot counts `(shockwaves, evade_winds, parry_sparks, ember_wakes, dust_kicks)`.
    #[allow(dead_code)]
    #[must_use]
    pub fn active_counts(&self) -> (usize, usize, usize, usize, usize) {
        let sw = self.shockwaves.iter().filter(|s| s.active).count();
        let ew = self.evade_winds.iter().filter(|s| s.active).count();
        let ps = self.parry_sparks.iter().filter(|s| s.active).count();
        let em = self.pyro_dust[..BATTLE_EMBER_SLOTS]
            .iter()
            .filter(|s| s.active)
            .count();
        let dk = self.pyro_dust[BATTLE_EMBER_SLOTS..]
            .iter()
            .filter(|s| s.active)
            .count();
        (sw, ew, ps, em, dk)
    }

    /// Consumes newly emitted `SimWorld::battle_cues` strictly read-only plus `180°` `PivotScuff`
    /// locomotion turns, activating the pre-allocated Houdini 22 pools and reporting onset latency
    /// to [`BattleTelemetryBus`].
    #[allow(clippy::too_many_arguments)]
    pub fn ingest_battle_cues_and_steps(
        &mut self,
        sim: &SimWorld,
        step_vfx_opt: Option<&crate::acoustics_3d::LocomotionStepVfxFrame>,
        mut telemetry_bus: Option<&mut BattleTelemetryBus>,
        is_guoman: bool,
        is_indoors: bool,
        sim_time: f32,
        on_flash: &mut impl FnMut(Vec3, [f32; 3], f32, f32, f32),
    ) -> usize {
        let mut emitted = 0usize;
        let latest = sim.battle_cues.latest_seq();
        if latest < self.last_battle_cue_seq {
            self.last_battle_cue_seq = 0;
        }
        for ev in sim.battle_cues.events_since(self.last_battle_cue_seq) {
            self.last_battle_cue_seq = self.last_battle_cue_seq.max(ev.seq);
            let slots_triggered =
                self.dispatch_single_battle_cue(sim, ev, is_guoman, is_indoors, sim_time, on_flash);
            if slots_triggered > 0 {
                emitted += 1;
                self.total_battle_cues_triggered =
                    self.total_battle_cues_triggered.saturating_add(1);
                if let Some(bus) = telemetry_bus.as_deref_mut() {
                    let onset_latency = sim.tick.saturating_sub(u64::from(ev.tick)) as u32;
                    for _ in 0..slots_triggered {
                        bus.record_vfx_emission(onset_latency);
                    }
                }
            }
        }
        self.last_battle_cue_seq = self.last_battle_cue_seq.max(latest);

        // Ground-hugging Houdini 22 `battle_dust_kick_6way` on sharp `180°` locomotion `PivotScuff` turns!
        let is_rain_wet = matches!(
            sim.weather.regime,
            WeatherRegime::JiangnanRain | WeatherRegime::MonsoonSquall
        ) && !is_indoors;
        if let Some(step_frame) = step_vfx_opt
            && step_frame.frame_seq != self.last_step_vfx_frame_seq
        {
            self.last_step_vfx_frame_seq = step_frame.frame_seq;
            if !is_rain_wet {
                for step in &step_frame.events {
                    if step.kind == StepEventKind::PivotScuff
                        && matches!(
                            step.surface,
                            FootSurface::Dirt | FootSurface::Stone | FootSurface::Grass
                        )
                    {
                        self.trigger_dust_kick(
                            step.world_pos + Vec3::Y * 0.20,
                            Vec3::new(0.0, 0.34, 0.0),
                            0.28,
                            0.74,
                            is_guoman,
                            is_indoors,
                            sim_time,
                            0.42,
                        );
                        self.total_pivot_dust_triggered =
                            self.total_pivot_dust_triggered.saturating_add(1);
                    }
                }
            }
        }
        emitted
    }

    fn dispatch_single_battle_cue(
        &mut self,
        sim: &SimWorld,
        ev: BattleCueEvent,
        is_guoman: bool,
        is_indoors: bool,
        sim_time: f32,
        on_flash: &mut impl FnMut(Vec3, [f32; 3], f32, f32, f32),
    ) -> usize {
        let pos = Vec3::new(m(ev.x_mm), m(ev.y_mm), m(ev.z_mm));
        let ground_y = m(sim
            .scene
            .terrain_height_at(ev.x_mm, ev.z_mm, ev.y_mm + 1_200)
            .0);
        let yaw_rad = -(f32::from(ev.yaw_u16) / 65_536.0) * TAU;
        // Note: For `EvadeLaunch` / `EvadeBrake`, `sim.rs` already emits the authoritative
        // travel heading (`dash_yaw`) in `ev.yaw_u16`, so `fwd` IS the travel vector!
        let fwd = Vec3::new(yaw_rad.cos(), 0.0, -yaw_rad.sin()).normalize_or(Vec3::X);
        let intensity = (f32::from(ev.intensity_bps) / 10_000.0).clamp(0.35, 1.35);
        let profile = sim_weapon_to_vfx_family(ev.weapon).spectral_profile();
        let rim_hdr = Vec3::from_array(profile.core_rgb) * profile.emissive_gain.min(1.85);
        let ink_hdr = Vec3::from_array(profile.ink_rgb) * 1.25;
        let edge_rgb = Vec3::from_array(profile.edge_rgb);
        let cue_time = (u64::from(ev.tick) as f32 / 60.0).min(sim_time);

        match ev.kind {
            BattleCueKind::StrikeStart => {
                if matches!(
                    ev.beat,
                    CombatBeatKind::Light3 | CombatBeatKind::Heavy | CombatBeatKind::Ultimate
                ) {
                    self.trigger_dust_kick(
                        Vec3::new(pos.x, ground_y + 0.16, pos.z),
                        -fwd * 0.55 + Vec3::Y * 0.30,
                        0.28,
                        0.72,
                        is_guoman,
                        is_indoors,
                        cue_time,
                        0.36,
                    );
                    1
                } else {
                    0
                }
            }
            BattleCueKind::ActiveSwingPeak => {
                let shock_beat = is_shockwave_beat(ev.beat);
                let fire_strike = is_fire_ember_strike(ev.weapon, ev.beat);
                let swing_pos = pos + fwd * 0.85 + Vec3::Y * 1.02;
                let mut slots = 0usize;
                if fire_strike {
                    self.trigger_ember_wake(
                        swing_pos,
                        fwd * 0.65 + Vec3::Y * 0.36,
                        0.32,
                        0.84 * intensity.min(1.05),
                        is_guoman,
                        is_indoors,
                        cue_time,
                        0.38,
                    );
                    slots += 1;
                } else if shock_beat || matches!(ev.weapon, SimWeaponFamily::Tiegon) {
                    self.trigger_dust_kick(
                        Vec3::new(pos.x + fwd.x * 0.55, ground_y + 0.22, pos.z + fwd.z * 0.55),
                        fwd * 0.85 + Vec3::Y * 0.34,
                        0.32,
                        0.86,
                        is_guoman,
                        is_indoors,
                        cue_time,
                        0.38,
                    );
                    slots += 1;
                }
                if shock_beat {
                    let pal = FormaWeaponPalette::for_weapon_family(ev.weapon);
                    let beat_sc = ComboBeatVfxScale::for_beat(ev.beat);
                    let tilt = if matches!(ev.beat, CombatBeatKind::Heavy) {
                        0.32
                    } else {
                        0.18
                    };
                    self.trigger_sword_wave_arc(
                        swing_pos,
                        yaw_rad,
                        tilt,
                        3.6 + 0.6 * beat_sc.core_hdr_mul,
                        0.50,
                        (1.14 * intensity.min(1.18)).clamp(0.96, 1.35),
                        Vec3::from_array(pal.core_hdr),
                        Vec3::from_array(pal.mid_hue),
                        beat_sc.tendril_weight,
                        cue_time,
                        0.22,
                    );
                    slots += 1;
                } else {
                    self.trigger_evade_wind(
                        swing_pos,
                        fwd,
                        1.35,
                        Vec3::new(0.46, 0.32, 1.0),
                        Vec3::new(1.08, 0.68, 1.0),
                        CELADON_JADE_WIND_RGB,
                        SILVER_MIST_WIND_RGB,
                        cue_time,
                        0.20,
                    );
                    slots += 1;
                }
                slots
            }
            BattleCueKind::BladeHitImpact => {
                let impact_pos = pos + Vec3::Y * 1.02;
                let shock_beat = is_shockwave_beat(ev.beat);
                let fire_strike = is_fire_ember_strike(ev.weapon, ev.beat);
                let heavy_hit = ev.hitstop_ticks > 0 || shock_beat;
                let mut slots = 1usize;
                self.trigger_parry_sparks(
                    impact_pos,
                    fwd,
                    (ev.seq as f32) * 1.13,
                    0.26,
                    if heavy_hit { 0.84 } else { 0.68 },
                    FORGED_STEEL_GOLD_HDR,
                    edge_rgb,
                    cue_time,
                    0.20,
                );
                if shock_beat {
                    self.trigger_shockwave(
                        impact_pos,
                        yaw_rad,
                        false,
                        0.28,
                        1.18,
                        rim_hdr,
                        ink_hdr,
                        profile.refract_strength * 0.85,
                        0.34,
                        cue_time,
                        0.20,
                    );
                    slots += 1;
                }
                if fire_strike {
                    self.trigger_ember_wake(
                        impact_pos + Vec3::Y * 0.06,
                        fwd * 0.40 + Vec3::Y * 0.46,
                        0.32,
                        0.88,
                        is_guoman,
                        is_indoors,
                        cue_time,
                        0.40,
                    );
                    slots += 1;
                    on_flash(impact_pos, [1.0, 0.62, 0.24], 52_000.0, 8.5, 0.16);
                } else {
                    self.trigger_dust_kick(
                        Vec3::new(pos.x, ground_y + 0.20, pos.z),
                        fwd * 0.48 + Vec3::Y * 0.34,
                        0.30,
                        0.82,
                        is_guoman,
                        is_indoors,
                        cue_time,
                        0.36,
                    );
                    slots += 1;
                    if heavy_hit {
                        on_flash(impact_pos, [1.0, 0.84, 0.56], 44_000.0, 8.0, 0.15);
                    }
                }
                slots
            }
            BattleCueKind::ParryDeflect => {
                let clash_pos = pos + fwd * 0.48 + Vec3::Y * 1.12;
                let warm_steel = Vec3::new(1.88, 1.44, 0.72);
                let steel_rim = Vec3::new(1.18, 1.24, 1.32);
                self.trigger_parry_sparks(
                    clash_pos,
                    fwd,
                    0.35,
                    0.22,
                    0.72,
                    FORGED_STEEL_GOLD_HDR,
                    Vec3::new(0.03, 0.03, 0.04),
                    cue_time,
                    0.20,
                );
                self.trigger_parry_sparks(
                    clash_pos + Vec3::Y * 0.04,
                    -fwd,
                    1.92,
                    0.20,
                    0.62,
                    warm_steel,
                    Vec3::new(0.04, 0.025, 0.015),
                    cue_time,
                    0.16,
                );
                // Wave-22 (`#1308`): Tight vertical diegetic steel glint + subdued refractive
                // shimmer at blade contact (`end_scale = 0.88`, `opacity = 0.19`, `flat_ground = false`)
                // — NEVER a wide flat white concentric ground ring under hero feet!
                self.trigger_shockwave(
                    clash_pos,
                    yaw_rad,
                    false,
                    0.24,
                    0.88,
                    steel_rim,
                    warm_steel * 0.65,
                    (profile.refract_strength * 0.92).clamp(0.36, 0.70),
                    0.19,
                    cue_time,
                    0.18,
                );
                on_flash(clash_pos, [1.0, 0.88, 0.62], 54_000.0, 8.5, 0.15);
                3
            }
            BattleCueKind::EvadeLaunch => {
                // `ev.yaw_u16` already encodes the travel direction (`dash_yaw`) in `sim.rs`.
                let escape_dir = fwd;
                self.trigger_evade_wind(
                    pos + Vec3::Y * 0.82,
                    escape_dir,
                    2.3,
                    Vec3::new(0.66, 0.48, 1.0),
                    Vec3::new(1.68, 1.06, 1.0),
                    CELADON_JADE_WIND_RGB,
                    SILVER_MIST_WIND_RGB,
                    cue_time,
                    0.32,
                );
                self.trigger_dust_kick(
                    Vec3::new(pos.x, ground_y + 0.18, pos.z),
                    -escape_dir * 0.85 + Vec3::Y * 0.35,
                    0.34,
                    0.94,
                    is_guoman,
                    is_indoors,
                    cue_time,
                    0.42,
                );
                2
            }
            BattleCueKind::EvadeBrake => {
                let escape_dir = fwd;
                self.trigger_dust_kick(
                    Vec3::new(pos.x, ground_y + 0.16, pos.z),
                    escape_dir * 0.72 + Vec3::Y * 0.30,
                    0.34,
                    1.00,
                    is_guoman,
                    is_indoors,
                    cue_time,
                    0.44,
                );
                self.trigger_evade_wind(
                    pos + Vec3::Y * 0.52,
                    escape_dir,
                    0.85,
                    Vec3::new(0.56, 0.34, 1.0),
                    Vec3::new(1.26, 0.66, 1.0),
                    SILVER_MIST_WIND_RGB,
                    CELADON_JADE_WIND_RGB,
                    cue_time,
                    0.22,
                );
                2
            }
            BattleCueKind::HitStagger => {
                self.trigger_parry_sparks(
                    pos + Vec3::Y * 0.96,
                    -fwd,
                    (ev.seq as f32) * 0.77,
                    0.22,
                    0.58,
                    FORGED_STEEL_GOLD_HDR,
                    edge_rgb,
                    cue_time,
                    0.16,
                );
                self.trigger_dust_kick(
                    Vec3::new(pos.x, ground_y + 0.18, pos.z),
                    -fwd * 0.45 + Vec3::Y * 0.28,
                    0.28,
                    0.76,
                    is_guoman,
                    is_indoors,
                    cue_time,
                    0.38,
                );
                2
            }
            BattleCueKind::CollapseFall => {
                self.trigger_dust_kick(
                    Vec3::new(pos.x, ground_y + 0.20, pos.z),
                    Vec3::new(0.0, 0.36, 0.0),
                    0.44,
                    1.22,
                    is_guoman,
                    is_indoors,
                    cue_time,
                    0.56,
                );
                1
            }
        }
    }
}

/// Zero-churn animation system updating all 52 pre-allocated Houdini 22 battle VFX slots in-place
/// (zero `commands.spawn()` / `despawn()`, zero `materials.add()`, strict near-lens fade guard).
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(super) fn animate_pools(
    sim: Res<SimRes>,
    view: Res<PlayView>,
    battle_tex: Option<Res<BattleShaderTextures>>,
    mut pools: ResMut<BattleVfxPools>,
    mut shock_mats: ResMut<Assets<WuxiaShockwaveRefractMaterial>>,
    mut std_mats: ResMut<Assets<StandardMaterial>>,
    mut pyro_mats: ResMut<Assets<PyroMaterial>>,
    flashes: Query<(&SotaPooledFlashLight, &PointLight, &Transform)>,
    mut shock_q: Query<
        (&ShockwaveRefractSlot, &mut Transform, &mut Visibility),
        (
            Without<SotaPooledFlashLight>,
            Without<EvadeWindSlot>,
            Without<ParrySparkSlot>,
            Without<BattlePyroDustSlot>,
        ),
    >,
    mut wind_q: Query<
        (&EvadeWindSlot, &mut Transform, &mut Visibility),
        (
            Without<SotaPooledFlashLight>,
            Without<ShockwaveRefractSlot>,
            Without<ParrySparkSlot>,
            Without<BattlePyroDustSlot>,
        ),
    >,
    mut spark_q: Query<
        (&ParrySparkSlot, &mut Transform, &mut Visibility),
        (
            Without<SotaPooledFlashLight>,
            Without<ShockwaveRefractSlot>,
            Without<EvadeWindSlot>,
            Without<BattlePyroDustSlot>,
        ),
    >,
    mut pyro_q: Query<
        (&BattlePyroDustSlot, &mut Transform, &mut Visibility),
        (
            Without<SotaPooledFlashLight>,
            Without<ShockwaveRefractSlot>,
            Without<EvadeWindSlot>,
            Without<ParrySparkSlot>,
        ),
    >,
) {
    let sim_time = sim.0.tick as f32 / 60.0;
    let cam_pos = view.camera_position();
    let is_indoors = sim.0.player.is_indoors;

    let mut active_lights: [(Vec3, Vec3, f32); MAX_POOLED_FLASH_LIGHTS] =
        [(Vec3::ZERO, Vec3::ZERO, 0.0); MAX_POOLED_FLASH_LIGHTS];
    for (fl, light, tf) in &flashes {
        if let Some(env) = fl.envelope(sim_time) {
            let lin = light.color.to_linear();
            active_lights[fl.slot_idx % MAX_POOLED_FLASH_LIGHTS] = (
                tf.translation,
                Vec3::new(lin.red, lin.green, lin.blue) * (1.8 * env),
                1.0 / light.range.max(1.0),
            );
        }
    }

    // Once `BattleShaderTextures` initializes at `PostStartup`, bind shared FORMA edge-streak &
    // qi-tendril handles onto the 8 pre-allocated `ShockwaveRefractPool` slots in-place (0 allocs!).
    if !pools.forma_textures_bound
        && let Some(btex) = battle_tex.as_deref()
    {
        for slot in &pools.shockwaves {
            if let Some(mut mat) = shock_mats.get_mut(&slot.mat) {
                mat.arc_erosion_tex = btex.forma_edge_streak_erosion.clone();
                mat.arc_tendrils_tex = btex.forma_qi_tendrils_alpha.clone();
            }
        }
        pools.forma_textures_bound = true;
    }

    // 1. ShockwaveRefractPool (<= 8: radial refractive shock-ripples + detached FORMA `剑气` arcs)
    for (tag, mut tf, mut vis) in &mut shock_q {
        let slot = &mut pools.shockwaves[tag.0];
        if !slot.active {
            *vis = Visibility::Hidden;
            continue;
        }
        let age = sim_time - slot.spawn_time_s;
        if age < 0.0 || age >= slot.lifetime_s {
            slot.active = false;
            *vis = Visibility::Hidden;
            continue;
        }
        let fwd = Vec3::new(slot.yaw_rad.cos(), 0.0, -slot.yaw_rad.sin()).normalize_or(Vec3::X);
        let world_pos = if slot.arc_mode {
            slot.origin + fwd * (age * slot.drift_mps)
        } else {
            slot.origin
        };
        let cam_dist = world_pos.distance(cam_pos);
        let min_dist = if is_indoors { 1.85 } else { 1.45 };
        if cam_dist <= min_dist {
            *vis = Visibility::Hidden;
            continue;
        }
        let u = (age / slot.lifetime_s).clamp(0.0, 1.0);
        let ease = 1.0 - (1.0 - u).powi(2);
        let sc = slot.start_scale + (slot.end_scale - slot.start_scale) * ease;
        let opacity = (slot.base_opacity.min(0.36) * (1.0 - u).powf(1.35)).clamp(0.0, 0.36);
        *vis = Visibility::Visible;
        tf.translation = world_pos;
        if slot.arc_mode {
            // Detached FORMA convex-front sword wave slices forward along `fwd` (+local X)
            tf.rotation = Quat::from_rotation_y(slot.yaw_rad)
                * Quat::from_rotation_x(-FRAC_PI_2 + slot.slash_tilt);
        } else if slot.flat_ground {
            tf.rotation = Quat::from_rotation_y(slot.yaw_rad) * Quat::from_rotation_x(-FRAC_PI_2);
        } else {
            tf.look_at(cam_pos, Vec3::Y);
        }
        tf.scale = Vec3::splat(sc);
        if let Some(mut mat) = shock_mats.get_mut(&slot.mat) {
            mat.shock.rim_hdr = slot.rim_hdr.extend(opacity);
            mat.shock.chroma_hdr = slot.chroma_hdr.extend(0.010 + 0.012 * (1.0 - u));
            // Razor-thin Mach ring thickness `0.045..0.075` matching `wuxia_shockwave_refract.wesl` (`#958 P0-2`).
            mat.shock.wave_cfg = Vec4::new(
                (0.18 + u * 0.80).clamp(0.0, 1.0),
                (0.072 - u * 0.027).clamp(0.045, 0.075),
                slot.refract_strength * (1.0 - u * 0.45),
                sim_time,
            );
            mat.shock.fade_cfg = Vec4::new(0.35, 2.2, 14.0, 1.28);
            mat.shock.forma_arc_cfg = if slot.arc_mode {
                Vec4::new(1.0, 1.20, slot.tendril_weight, 0.72)
            } else {
                Vec4::new(0.0, 1.18, 0.0, 0.55)
            };
        }
    }

    // 2. EvadeWindPool (<= 8, unlit AlphaMode::Blend StandardMaterial + 4x4 Affine2 flipbook)
    for (tag, mut tf, mut vis) in &mut wind_q {
        let slot = &mut pools.evade_winds[tag.0];
        if !slot.active {
            *vis = Visibility::Hidden;
            continue;
        }
        let age = sim_time - slot.spawn_time_s;
        if age < 0.0 || age >= slot.lifetime_s {
            slot.active = false;
            *vis = Visibility::Hidden;
            continue;
        }
        let world_pos = slot.origin + slot.dir * (age * slot.drift_mps);
        let cam_dist = world_pos.distance(cam_pos);
        if cam_dist <= if is_indoors { 1.85 } else { 1.45 } {
            *vis = Visibility::Hidden;
            continue;
        }
        let u = (age / slot.lifetime_s).clamp(0.0, 1.0);
        let ease = 1.0 - (1.0 - u).powi(2);
        let pop = (u / 0.14).min(1.0);
        let alpha = (pop * (1.0 - u * 0.84) * 0.68).clamp(0.0, 0.68);
        *vis = Visibility::Visible;
        tf.translation = world_pos;
        tf.look_at(cam_pos, Vec3::Y);
        tf.scale = slot.start_scale.lerp(slot.end_scale, ease);
        if let Some(mut mat) = std_mats.get_mut(&slot.mat) {
            mat.base_color =
                Color::linear_rgba(slot.tint_rgb.x, slot.tint_rgb.y, slot.tint_rgb.z, alpha);
            mat.uv_transform = flipbook_4x4_uv_transform(u);
        }
    }

    // 3. ParrySparkPool (<= 12, unlit AlphaMode::Add StandardMaterial + 4x4 Affine2 flipbook
    //    starting at `u = 0.16 + 0.84 * prog` to skip frames 0..1 white disk -> crisp spark needles!)
    for (tag, mut tf, mut vis) in &mut spark_q {
        let slot = &mut pools.parry_sparks[tag.0];
        if !slot.active {
            *vis = Visibility::Hidden;
            continue;
        }
        let age = sim_time - slot.spawn_time_s;
        if age < 0.0 || age >= slot.lifetime_s {
            slot.active = false;
            *vis = Visibility::Hidden;
            continue;
        }
        let world_pos = slot.origin + slot.dir * (age * slot.drift_mps);
        let cam_dist = world_pos.distance(cam_pos);
        if cam_dist <= if is_indoors { 1.75 } else { 1.35 } {
            *vis = Visibility::Hidden;
            continue;
        }
        let u = (age / slot.lifetime_s).clamp(0.0, 1.0);
        let ease = 1.0 - (1.0 - u).powi(3);
        let sc = slot.start_scale + (slot.end_scale - slot.start_scale) * ease;
        let energy = (1.0 - u).powf(1.25).clamp(0.0, 1.0);
        let c = slot.core_hdr * energy;
        let spark_u = PARRY_SPARK_UV_START + (1.0 - PARRY_SPARK_UV_START) * u;
        *vis = Visibility::Visible;
        tf.translation = world_pos;
        tf.look_at(cam_pos, Vec3::Y);
        tf.rotate_local_z(slot.roll_rad);
        tf.scale = Vec3::splat(sc);
        if let Some(mut mat) = std_mats.get_mut(&slot.mat) {
            mat.base_color = Color::linear_rgba(c.x, c.y, c.z, energy);
            mat.uv_transform = flipbook_4x4_uv_transform(spark_u);
        }
    }

    // 4. BattlePyroDustPool (<= 24: 12 ember wake + 12 dust kick)
    for (tag, mut tf, mut vis) in &mut pyro_q {
        let slot = &mut pools.pyro_dust[tag.0];
        if !slot.active {
            *vis = Visibility::Hidden;
            continue;
        }
        let age = sim_time - slot.spawn_time_s;
        if age < 0.0 || age >= slot.lifetime_s {
            slot.active = false;
            *vis = Visibility::Hidden;
            continue;
        }
        let u = (age / slot.lifetime_s).clamp(0.0, 1.0);
        let s = slot.start_scale + (slot.end_scale - slot.start_scale) * (1.0 - (1.0 - u).powi(2));
        let world_pos = slot.origin + slot.vel * age;
        let cam_dist = world_pos.distance(cam_pos);
        let indoor_now = slot.is_indoors || is_indoors;
        let near_min = if indoor_now { 2.20 } else { 1.40 };
        if cam_dist <= near_min {
            *vis = Visibility::Hidden;
            continue;
        }
        let near_cam_fade = if indoor_now {
            ((2.90 - cam_dist) / 0.70).clamp(0.0, 1.0)
        } else {
            ((2.10 - cam_dist) / 0.70).clamp(0.0, 1.0) * 0.80
        };
        let age_fade = ((u - 0.64) / 0.36)
            .clamp(0.0, 1.0)
            .max(view.hero.smoke_fade(world_pos, s));
        *vis = Visibility::Visible;
        tf.translation = world_pos;
        tf.look_at(cam_pos, Vec3::Y);
        tf.scale = Vec3::splat(s);
        if let Some(mut mat) = pyro_mats.get_mut(&slot.mat) {
            mat.seek(u * (slot.frame_count - 1.0), sim_time);
            let look = mat.look_mut();
            look.smoke_tint = slot.smoke_tint;
            look.emissive_cfg = slot.emissive_cfg;
            look.volume_cfg = Vec4::new(
                0.45,
                match slot.kind {
                    BattlePyroDustKind::EmberWake => 1.10,
                    BattlePyroDustKind::DustKick => 1.25,
                },
                age_fade.max(near_cam_fade),
                0.05,
            );
            let (l0p, l0c, l0r) = active_lights[0];
            let (l1p, l1c, l1r) = active_lights[1];
            look.local_light_0_pos = l0p.extend(l0r);
            look.local_light_0_col = l0c.extend(1.0);
            look.local_light_1_pos = l1p.extend(l1r);
            look.local_light_1_col = l1c.extend(1.0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use jianghu_core::ContentRegistry;
    use jianghu_sim::{BattleCueEvent, EvadeDirection};

    fn test_assets_root() -> std::path::PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets")
    }

    fn setup_test_world() -> (World, BattleVfxPools) {
        let mut world = World::new();
        world.init_resource::<Assets<Mesh>>();
        world.init_resource::<Assets<Image>>();
        world.init_resource::<Assets<WuxiaShockwaveRefractMaterial>>();
        world.init_resource::<Assets<StandardMaterial>>();
        world.init_resource::<Assets<PyroMaterial>>();
        world.init_resource::<PlayView>();
        world.insert_resource(BattleTelemetryBus::default());

        let quad = world
            .resource_mut::<Assets<Mesh>>()
            .add(super::super::build_billboard_grid_mesh(2));
        let assets_root = test_assets_root();
        let pools = world.resource_scope(|world, mut images: Mut<Assets<Image>>| {
            world.resource_scope(
                |world, mut shock_mats: Mut<Assets<WuxiaShockwaveRefractMaterial>>| {
                    world.resource_scope(|world, mut std_mats: Mut<Assets<StandardMaterial>>| {
                        world.resource_scope(|world, mut pyro_mats: Mut<Assets<PyroMaterial>>| {
                            let mut commands = world.commands();
                            let p = BattleVfxPools::setup(
                                &mut commands,
                                &assets_root,
                                &quad,
                                &mut images,
                                &mut shock_mats,
                                &mut std_mats,
                                &mut pyro_mats,
                            );
                            world.flush();
                            p
                        })
                    })
                },
            )
        });
        (world, pools)
    }

    #[test]
    fn w16_houdini22_battle_texture_bank_loads_all_12_linear_rgba8_and_shares_single_handles() {
        let (mut world, pools) = setup_test_world();

        assert_eq!(
            pools.textures.disk_assets_verified, 12,
            "all 12 Houdini 22.0.508 Indie battle VFX PNGs must pass SHA-256 verification"
        );
        // Pool-bound GPU upload stays lean (<= 9.5 MiB, zero duplicate blade_slash_* upload!).
        let vram_mib = pools.textures.total_vram_bytes as f64 / (1024.0 * 1024.0);
        assert!(
            vram_mib <= 9.5,
            "BattleVfxTextureBank VRAM ({vram_mib:.2} MiB) exceeded 9.5 MiB lean budget"
        );

        // Verify linear non-sRGB Rgba8Unorm format on every uploaded battle texture handle.
        let images = world.resource::<Assets<Image>>();
        assert_eq!(
            images.len(),
            9,
            "must upload strictly the 9 pool-bound textures (3 atlases + 2x3 6-way pyro, 0 duplicates)"
        );
        for handle in [
            &pools.textures.evade_wind_shear_atlas,
            &pools.textures.parry_clash_sparks_atlas,
            &pools.textures.qi_shockwave_refract,
        ] {
            let img = images.get(handle).expect("loaded battle texture");
            assert_eq!(img.texture_descriptor.format, TextureFormat::Rgba8Unorm);
            assert!(img.width() >= 256 && img.height() >= 256);
        }

        // Verify exact pre-allocated entity count (`52`), NotShadowCaster on EVERY slot, and
        // single shared Handle<Image> across every slot in all 4 pools!
        assert_eq!(pools.shockwaves.len(), MAX_SHOCKWAVE_REFRACT_SLOTS);
        assert_eq!(pools.evade_winds.len(), MAX_EVADE_WIND_SLOTS);
        assert_eq!(pools.parry_sparks.len(), MAX_PARRY_SPARK_SLOTS);
        assert_eq!(pools.pyro_dust.len(), MAX_BATTLE_PYRO_DUST_SLOTS);
        assert_eq!(
            world.query::<&NotShadowCaster>().iter(&world).count(),
            TOTAL_PREALLOCATED_BATTLE_POOL_ENTITIES
        );

        let shock_mats = world.resource::<Assets<WuxiaShockwaveRefractMaterial>>();
        for slot in &pools.shockwaves {
            let m = shock_mats.get(&slot.mat).expect("shockwave mat");
            assert_eq!(m.refract_tex, pools.textures.qi_shockwave_refract);
        }
        let std_mats = world.resource::<Assets<StandardMaterial>>();
        for slot in &pools.evade_winds {
            let m = std_mats.get(&slot.mat).expect("evade wind mat");
            assert!(m.unlit && m.double_sided && m.cull_mode.is_none());
            assert_eq!(m.alpha_mode, AlphaMode::Blend);
            assert_eq!(
                m.base_color_texture.as_ref(),
                Some(&pools.textures.evade_wind_shear_atlas)
            );
        }
        for slot in &pools.parry_sparks {
            let m = std_mats.get(&slot.mat).expect("parry spark mat");
            assert!(m.unlit && m.double_sided && m.cull_mode.is_none());
            assert_eq!(m.alpha_mode, AlphaMode::Add);
            assert_eq!(
                m.base_color_texture.as_ref(),
                Some(&pools.textures.parry_clash_sparks_atlas)
            );
        }
        let pyro_mats = world.resource::<Assets<PyroMaterial>>();
        for slot in &pools.pyro_dust[..BATTLE_EMBER_SLOTS] {
            let m = pyro_mats.get(&slot.mat).expect("ember wake mat");
            assert!(pools.textures.ember_wake_atlas.matches(m));
        }
        for slot in &pools.pyro_dust[BATTLE_EMBER_SLOTS..] {
            let m = pyro_mats.get(&slot.mat).expect("dust kick mat");
            assert!(pools.textures.dust_kick_atlas.matches(m));
        }
    }

    #[test]
    fn w16_evade_vfx_uses_authoritative_dash_yaw_without_double_rotation_across_all_4_dirs() {
        let mut sim = SimWorld::new(42, 128, 16, &ContentRegistry::default());
        sim.tick = 60;
        let (_world, mut pools) = setup_test_world();

        // Test all 4 travel directions encoded directly in `ev.yaw_u16` (matching `sim.rs:4864-4865`:
        // `vx = cos_bps(dash_yaw)`, `vz = sin_bps(dash_yaw)` -> 0 (+X), 16384 (+Z), 32768 (-X), 49152 (-Z)):
        let cases: [(u16, EvadeDirection, Vec3); 4] = [
            (0, EvadeDirection::Forward, Vec3::X),
            (16_384, EvadeDirection::Right, Vec3::Z),
            (32_768, EvadeDirection::Backward, Vec3::NEG_X),
            (49_152, EvadeDirection::Left, Vec3::NEG_Z),
        ];
        for (idx, &(dash_yaw_u16, evade_dir, expected_travel)) in cases.iter().enumerate() {
            sim.battle_cues.push(BattleCueEvent {
                seq: 0,
                tick: 60,
                kind: BattleCueKind::EvadeLaunch,
                weapon: SimWeaponFamily::Jian,
                beat: CombatBeatKind::Light1,
                evade_dir,
                actor_id: -1,
                target_id: -1,
                x_mm: 0,
                y_mm: 0,
                z_mm: -4_500,
                yaw_u16: dash_yaw_u16,
                intensity_bps: 9_000,
                hitstop_ticks: 0,
            });
            let n = pools.ingest_battle_cues_and_steps(
                &sim,
                None,
                None,
                true,
                false,
                1.0,
                &mut |_, _, _, _, _| {},
            );
            assert_eq!(n, 1);

            let wind_slot = &pools.evade_winds[idx];
            assert!(wind_slot.active);
            assert!(
                wind_slot.dir.dot(expected_travel) > 0.99,
                "EvadeLaunch {evade_dir:?} (yaw={dash_yaw_u16}) wind dir {:?} must align with travel {:?}",
                wind_slot.dir,
                expected_travel
            );
            let dust_slot = &pools.pyro_dust[BATTLE_EMBER_SLOTS + idx];
            assert!(dust_slot.active);
            let dust_horiz = Vec3::new(dust_slot.vel.x, 0.0, dust_slot.vel.z).normalize_or_zero();
            assert!(
                dust_horiz.dot(-expected_travel) > 0.99,
                "EvadeLaunch {evade_dir:?} dust kick {:?} must eject opposite travel {:?}",
                dust_horiz,
                expected_travel
            );
        }
    }

    #[test]
    fn w16_battle_pools_zero_churn_on_40_cues_and_records_telemetry_latency_le_1() {
        let mut sim = SimWorld::new(42, 128, 16, &ContentRegistry::default());
        sim.tick = 120;
        let sim_hash_before = sim.state_hash();

        let (mut world, pools) = setup_test_world();
        world.insert_resource(pools);

        // Push 40 rapid battle cues across ALL 7 weapon families and ALL 8 BattleCueKinds!
        let kinds = [
            BattleCueKind::StrikeStart,
            BattleCueKind::ActiveSwingPeak,
            BattleCueKind::BladeHitImpact,
            BattleCueKind::ParryDeflect,
            BattleCueKind::EvadeLaunch,
            BattleCueKind::EvadeBrake,
            BattleCueKind::HitStagger,
            BattleCueKind::CollapseFall,
        ];
        for i in 0..40u32 {
            let weapon = SimWeaponFamily::ALL[(i as usize) % SimWeaponFamily::COUNT];
            let kind = kinds[(i as usize) % kinds.len()];
            sim.battle_cues.push(BattleCueEvent {
                seq: 0,
                tick: 120,
                kind,
                weapon,
                beat: if i % 5 == 0 {
                    CombatBeatKind::Ultimate
                } else if i % 3 == 0 {
                    CombatBeatKind::Heavy
                } else {
                    CombatBeatKind::Light1
                },
                evade_dir: EvadeDirection::from_u8((i % 4) as u8),
                actor_id: -1,
                target_id: 2,
                x_mm: (i as i32) * 150,
                y_mm: 0,
                z_mm: -4_500,
                yaw_u16: (i as u16).wrapping_mul(4_096),
                intensity_bps: 9_000,
                hitstop_ticks: if kind == BattleCueKind::BladeHitImpact {
                    3
                } else {
                    0
                },
            });
        }
        let hash_after_push = sim.state_hash();
        assert_ne!(hash_after_push, sim_hash_before);

        world.insert_resource(SimRes(sim));
        let entities_before = world.entities().len();
        let shock_mats_before = world
            .resource::<Assets<WuxiaShockwaveRefractMaterial>>()
            .len();
        let std_mats_before = world.resource::<Assets<StandardMaterial>>().len();
        let pyro_mats_before = world.resource::<Assets<PyroMaterial>>().len();

        // Ingest all 40 cues read-only and animate all 4 pools.
        {
            let mut flash_calls = 0usize;
            let mut bus = world.remove_resource::<BattleTelemetryBus>().unwrap();
            let mut pools = world.remove_resource::<BattleVfxPools>().unwrap();
            let sim_ref = &world.resource::<SimRes>().0;
            let triggered = pools.ingest_battle_cues_and_steps(
                sim_ref,
                None,
                Some(&mut bus),
                true,
                false,
                2.0,
                &mut |_, _, _, _, _| flash_calls += 1,
            );
            assert!(
                triggered >= 35,
                "expected >=35 triggered cues, got {triggered}"
            );
            assert!(flash_calls > 0);
            let (sw, ew, ps, em, dk) = pools.active_counts();
            assert!(sw > 0 && sw <= MAX_SHOCKWAVE_REFRACT_SLOTS);
            assert!(ew > 0 && ew <= MAX_EVADE_WIND_SLOTS);
            assert!(ps > 0 && ps <= MAX_PARRY_SPARK_SLOTS);
            assert!(em > 0 && em <= BATTLE_EMBER_SLOTS);
            assert!(dk > 0 && dk <= BATTLE_DUST_SLOTS);
            world.insert_resource(bus);
            world.insert_resource(pools);
        }

        // Advance slightly (`tick = 126`, age = 0.10 s) so flipbook UV stepping and HDR opacity activate!
        world.resource_mut::<SimRes>().0.tick = 126;
        let hash_at_126 = world.resource::<SimRes>().0.state_hash();
        let mut sched = Schedule::default();
        sched.add_systems(animate_pools);
        sched.initialize(&mut world).expect("animate_pools 0 B0001");
        sched.run(&mut world);

        // Verify flipbook UV stepped beyond tile (0,0) and EvadeWindPool opacity stays crisp & celadon-jade!
        let pools_ref = world.resource::<BattleVfxPools>();
        let std_mats = world.resource::<Assets<StandardMaterial>>();
        let wind_mat = std_mats.get(&pools_ref.evade_winds[0].mat).unwrap();
        assert!(
            wind_mat.uv_transform.translation != Vec2::ZERO,
            "EvadeWindPool 4x4 flipbook must step uv_transform across frames"
        );
        let wind_col = wind_mat.base_color.to_linear();
        assert!(
            wind_col.alpha > 0.25 && wind_col.alpha <= 0.68,
            "EvadeWindPool opacity ({:.2}) must sit crisply in (0.25, 0.68]",
            wind_col.alpha
        );
        assert!(
            wind_col.green > wind_col.blue && wind_col.blue > wind_col.red,
            "EvadeWindPool must stay Song celadon-jade (rgb=({:.2},{:.2},{:.2}), zero purple/lavender)",
            wind_col.red,
            wind_col.green,
            wind_col.blue
        );
        let spark_mat = std_mats.get(&pools_ref.parry_sparks[0].mat).unwrap();
        assert_eq!(spark_mat.alpha_mode, AlphaMode::Add);
        assert!(
            spark_mat.uv_transform.translation != Vec2::ZERO,
            "ParrySparkPool 4x4 flipbook must step uv_transform across frames"
        );

        // ZERO entity churn & ZERO material churn!
        assert_eq!(world.entities().len(), entities_before);
        assert_eq!(
            world
                .resource::<Assets<WuxiaShockwaveRefractMaterial>>()
                .len(),
            shock_mats_before
        );
        assert_eq!(
            world.resource::<Assets<StandardMaterial>>().len(),
            std_mats_before
        );
        assert_eq!(
            world.resource::<Assets<PyroMaterial>>().len(),
            pyro_mats_before
        );
        // SimWorld remained strictly read-only!
        assert_eq!(world.resource::<SimRes>().0.state_hash(), hash_at_126);

        // BattleTelemetryBus recorded Houdini VFX emissions with <= 1 frame latency!
        let bus = world.resource::<BattleTelemetryBus>();
        assert!(bus.vfx_events_emitted >= 35);
        assert!(bus.max_vfx_onset_latency_frames <= 1);
    }

    #[test]
    fn w16_r2_vfx_pools_gate_shockwaves_sparks_fire_embers_and_celadon_evade_wind() {
        let mut sim = SimWorld::new(42, 128, 16, &ContentRegistry::default());
        sim.tick = 60;
        let (mut world, mut pools) = setup_test_world();

        // 1. Light steel strikes (Jian/Qiang/Tieshan/Tiegon Light1) emit ZERO shockwaves and ZERO ember wakes!
        for weapon in [
            SimWeaponFamily::Jian,
            SimWeaponFamily::Qiang,
            SimWeaponFamily::Tieshan,
            SimWeaponFamily::Tiegon,
        ] {
            sim.battle_cues.push(BattleCueEvent {
                seq: 0,
                tick: 60,
                kind: BattleCueKind::ActiveSwingPeak,
                weapon,
                beat: CombatBeatKind::Light1,
                evade_dir: EvadeDirection::Forward,
                actor_id: -1,
                target_id: 2,
                x_mm: 0,
                y_mm: 0,
                z_mm: -4_500,
                yaw_u16: 0,
                intensity_bps: 8_500,
                hitstop_ticks: 0,
            });
            sim.battle_cues.push(BattleCueEvent {
                seq: 0,
                tick: 60,
                kind: BattleCueKind::BladeHitImpact,
                weapon,
                beat: CombatBeatKind::Light1,
                evade_dir: EvadeDirection::Forward,
                actor_id: -1,
                target_id: 2,
                x_mm: 0,
                y_mm: 0,
                z_mm: -4_500,
                yaw_u16: 0,
                intensity_bps: 9_000,
                hitstop_ticks: 3, // Even hitstop on steel Jian/Qiang/Tiegon must NOT spawn orange fireballs!
            });
        }
        pools.ingest_battle_cues_and_steps(
            &sim,
            None,
            None,
            true,
            false,
            1.0,
            &mut |_, _, _, _, _| {},
        );
        let (sw, _ew, ps, em, dk) = pools.active_counts();
        assert_eq!(sw, 0, "light steel slashes must NOT spawn shockwave rings");
        assert_eq!(
            em, 0,
            "steel/staff hits must NOT spawn orange campfire ember wakes"
        );
        assert!(
            ps > 0 && dk > 0,
            "steel hits must still emit crisp sparks + ground dust"
        );

        // 2. ParryDeflect + Dadao Heavy impact spawn crisp bounded shockwave (<= 1.35 m, alpha <= 0.36,
        //    lifetime <= 0.24 s), warm gold spark needles (<= 0.88 m, u >= 0.16), and compact ember wake (<= 0.88 m).
        sim.battle_cues.push(BattleCueEvent {
            seq: 0,
            tick: 60,
            kind: BattleCueKind::ParryDeflect,
            weapon: SimWeaponFamily::Jian,
            beat: CombatBeatKind::Riposte,
            evade_dir: EvadeDirection::Forward,
            actor_id: -1,
            target_id: 2,
            x_mm: 0,
            y_mm: 0,
            z_mm: -4_500,
            yaw_u16: 0,
            intensity_bps: 9_500,
            hitstop_ticks: 3,
        });
        sim.battle_cues.push(BattleCueEvent {
            seq: 0,
            tick: 60,
            kind: BattleCueKind::BladeHitImpact,
            weapon: SimWeaponFamily::Dadao,
            beat: CombatBeatKind::Heavy,
            evade_dir: EvadeDirection::Forward,
            actor_id: -1,
            target_id: 2,
            x_mm: 0,
            y_mm: 0,
            z_mm: -4_500,
            yaw_u16: 0,
            intensity_bps: 9_500,
            hitstop_ticks: 3,
        });
        sim.battle_cues.push(BattleCueEvent {
            seq: 0,
            tick: 60,
            kind: BattleCueKind::EvadeLaunch,
            weapon: SimWeaponFamily::Shuangbi, // Even crimson Shuangbi evade must stay refined celadon-jade!
            beat: CombatBeatKind::Light1,
            evade_dir: EvadeDirection::Left,
            actor_id: -1,
            target_id: -1,
            x_mm: 0,
            y_mm: 0,
            z_mm: -4_500,
            yaw_u16: 49_152,
            intensity_bps: 8_800,
            hitstop_ticks: 0,
        });
        pools.ingest_battle_cues_and_steps(
            &sim,
            None,
            None,
            true,
            false,
            1.0,
            &mut |_, _, _, _, _| {},
        );
        let (sw2, ew2, _ps2, em2, _dk2) = pools.active_counts();
        assert_eq!(
            sw2, 2,
            "ParryDeflect + Dadao Heavy must spawn crisp shockwave rings"
        );
        assert_eq!(
            em2, 1,
            "only Dadao Heavy / Ultimate fire strikes may emit ember wake"
        );
        assert!(ew2 > 0);

        for slot in pools.shockwaves.iter().filter(|s| s.active) {
            assert!(slot.end_scale <= 1.35 && slot.end_scale >= 0.85);
            assert!(slot.base_opacity <= 0.36);
            assert!(slot.lifetime_s <= 0.24);
        }
        for slot in pools.parry_sparks.iter().filter(|s| s.active) {
            assert!(slot.end_scale <= 0.88 && slot.start_scale <= 0.40);
            assert!(
                slot.core_hdr.x > slot.core_hdr.y && slot.core_hdr.y > slot.core_hdr.z,
                "ParrySparkPool must use warm forged-steel gold/amber HDR (got {:?})",
                slot.core_hdr
            );
        }
        for slot in pools.pyro_dust[..BATTLE_EMBER_SLOTS]
            .iter()
            .filter(|s| s.active)
        {
            assert!(slot.end_scale <= 0.88 && slot.start_scale >= 0.26);
        }
        for slot in pools.evade_winds.iter().filter(|s| s.active) {
            assert!(
                slot.tint_rgb.y > slot.tint_rgb.z && slot.tint_rgb.z > slot.tint_rgb.x,
                "EvadeWindPool must stay Song celadon-jade (got {:?})",
                slot.tint_rgb
            );
        }

        // Animate at exact birth tick (`age = 0.0`) to verify ParrySparkPool skips frames 0..1 immediately
        // and ShockwaveRefractPool writes razor-thin ring thickness [0.045..0.075] + alpha <= 0.36!
        world.insert_resource(SimRes(sim));
        world.insert_resource(pools);
        let mut sched = Schedule::default();
        sched.add_systems(animate_pools);
        sched.initialize(&mut world).expect("animate_pools 0 B0001");
        sched.run(&mut world);

        let pools_ref = world.resource::<BattleVfxPools>();
        let shock_mats = world.resource::<Assets<WuxiaShockwaveRefractMaterial>>();
        let shock_mat = shock_mats.get(&pools_ref.shockwaves[0].mat).unwrap();
        assert!(shock_mat.shock.rim_hdr.w <= 0.36 + 1e-5);
        assert!(
            (0.045..=0.075).contains(&shock_mat.shock.wave_cfg.y),
            "shockwave ring_thick {} must stay razor-thin in [0.045, 0.075]",
            shock_mat.shock.wave_cfg.y
        );
        let std_mats = world.resource::<Assets<StandardMaterial>>();
        let spark_mat = std_mats.get(&pools_ref.parry_sparks[0].mat).unwrap();
        assert!(
            spark_mat.uv_transform.translation.x >= 0.50
                || spark_mat.uv_transform.translation.y >= 0.25,
            "ParrySparkPool at age=0 must skip dense white frames 0..1 (uv_offset={:?})",
            spark_mat.uv_transform.translation
        );
    }

    #[test]
    fn w21_forma_vfx_pools_launch_detached_sword_wave_arc_on_light3_heavy_and_skip_starburst_row() {
        let mut sim = SimWorld::new(42, 128, 16, &ContentRegistry::default());
        sim.tick = 60;
        let (mut world, mut pools) = setup_test_world();

        // Bind BattleShaderTextures to verify zero-alloc in-place upgrade in `animate_pools`!
        let btex = {
            let mut imgs = world.resource_mut::<Assets<Image>>();
            BattleShaderTextures::load_or_fallback(None, &mut imgs)
        };
        world.insert_resource(btex.clone());

        // Light1 & Light2 ActiveSwingPeak must NOT launch detached shock-wave arcs (`sw == 0`).
        for beat in [CombatBeatKind::Light1, CombatBeatKind::Light2] {
            sim.battle_cues.push(BattleCueEvent {
                seq: 0,
                tick: 60,
                kind: BattleCueKind::ActiveSwingPeak,
                weapon: SimWeaponFamily::Jian,
                beat,
                evade_dir: EvadeDirection::Forward,
                actor_id: -1,
                target_id: 2,
                x_mm: 0,
                y_mm: 0,
                z_mm: -4_500,
                yaw_u16: 0,
                intensity_bps: 8_800,
                hitstop_ticks: 0,
            });
        }
        pools.ingest_battle_cues_and_steps(
            &sim,
            None,
            None,
            true,
            false,
            1.0,
            &mut |_, _, _, _, _| {},
        );
        assert_eq!(
            pools.active_counts().0,
            0,
            "Light1/Light2 swings must stay crisp blade-edge qi without detached shock waves"
        );

        // Light3 finisher + Heavy strike MUST launch detached `arc_mode == true` FORMA `剑气` arcs!
        for beat in [CombatBeatKind::Light3, CombatBeatKind::Heavy] {
            sim.battle_cues.push(BattleCueEvent {
                seq: 0,
                tick: 60,
                kind: BattleCueKind::ActiveSwingPeak,
                weapon: SimWeaponFamily::Jian,
                beat,
                evade_dir: EvadeDirection::Forward,
                actor_id: -1,
                target_id: 2,
                x_mm: 0,
                y_mm: 0,
                z_mm: -4_500,
                yaw_u16: 0,
                intensity_bps: 9_600,
                hitstop_ticks: 0,
            });
        }
        // ParryDeflect spawns crisp forged-steel spark needles starting at row >= 1 (skipping all 4 starburst frames!)
        sim.battle_cues.push(BattleCueEvent {
            seq: 0,
            tick: 60,
            kind: BattleCueKind::ParryDeflect,
            weapon: SimWeaponFamily::Jian,
            beat: CombatBeatKind::Riposte,
            evade_dir: EvadeDirection::Forward,
            actor_id: -1,
            target_id: 2,
            x_mm: 0,
            y_mm: 0,
            z_mm: -4_500,
            yaw_u16: 0,
            intensity_bps: 9_500,
            hitstop_ticks: 3,
        });
        pools.ingest_battle_cues_and_steps(
            &sim,
            None,
            None,
            true,
            false,
            1.0,
            &mut |_, _, _, _, _| {},
        );
        assert_eq!(pools.active_counts().0, 3);
        assert!(
            pools.shockwaves[0].arc_mode,
            "Light3 must launch arc_mode=true sword wave"
        );
        assert!(
            pools.shockwaves[1].arc_mode,
            "Heavy must launch arc_mode=true sword wave"
        );
        assert!(
            !pools.shockwaves[2].arc_mode,
            "ParryDeflect stays subtle radial shock-ripple"
        );

        world.insert_resource(SimRes(sim));
        world.insert_resource(pools);
        let mut sched = Schedule::default();
        sched.add_systems(animate_pools);
        sched.initialize(&mut world).expect("animate_pools 0 B0001");
        sched.run(&mut world);

        let pools_ref = world.resource::<BattleVfxPools>();
        assert!(pools_ref.forma_textures_bound);
        let shock_mats = world.resource::<Assets<WuxiaShockwaveRefractMaterial>>();
        let arc_mat = shock_mats.get(&pools_ref.shockwaves[0].mat).unwrap();
        assert_eq!(arc_mat.arc_erosion_tex, btex.forma_edge_streak_erosion);
        assert_eq!(arc_mat.arc_tendrils_tex, btex.forma_qi_tendrils_alpha);
        assert!(
            arc_mat.shock.forma_arc_cfg.x > 0.5 && arc_mat.shock.forma_arc_cfg.z >= 0.85,
            "detached Light3 sword wave must enable arc_mode & outer qi tendrils ({:?})",
            arc_mat.shock.forma_arc_cfg
        );
        let parry_mat = shock_mats.get(&pools_ref.shockwaves[2].mat).unwrap();
        assert_eq!(parry_mat.shock.forma_arc_cfg.x, 0.0);

        let std_mats = world.resource::<Assets<StandardMaterial>>();
        let spark_mat = std_mats.get(&pools_ref.parry_sparks[0].mat).unwrap();
        assert!(
            spark_mat.uv_transform.translation.y >= 0.25,
            "ParrySparkPool must skip entire starburst top row 0..3 (uv_offset={:?})",
            spark_mat.uv_transform.translation
        );
    }

    #[test]
    fn w22_boss_vfx_battle_pools_12_styles_and_subdued_parry_glint() {
        let (_world, mut pools) = setup_test_world();
        // 1. All 12 boss martial styles fire cleanly through zero-alloc pools with 0 magenta.
        for (i, style) in jianghu_sim::wuxia_boss_gauntlet::BossMartialStyleId::ALL
            .iter()
            .enumerate()
        {
            let t = 1.0 + (i as f32) * 0.05;
            pools.trigger_boss_style_burst(*style, Vec3::ZERO, Vec3::X, t, true, false);
            assert!(
                style.profile().palette.is_valid_non_magenta(),
                "style {:?} palette must be strictly non-magenta",
                style
            );
        }
        let (sw, ew, ps, em, dk) = pools.active_counts();
        assert!(sw > 0 && ew > 0 && ps > 0 && em > 0 && dk > 0);

        // 2. ParryDeflect uses tight vertical blade shimmer (`flat_ground == false`, `opacity <= 0.22`),
        //    never a bright flat white ground ring under feet (`#1308`).
        pools.reset();
        let mut sim = SimWorld::new(42, 64, 8, &ContentRegistry::default());
        sim.tick = 120;
        sim.battle_cues.push(BattleCueEvent {
            seq: 0,
            tick: 120,
            kind: BattleCueKind::ParryDeflect,
            weapon: SimWeaponFamily::Jian,
            beat: CombatBeatKind::Light1,
            evade_dir: EvadeDirection::Forward,
            actor_id: -1,
            target_id: 1,
            x_mm: 0,
            y_mm: 0,
            z_mm: 0,
            yaw_u16: 0,
            intensity_bps: 9_000,
            hitstop_ticks: 3,
        });
        pools.ingest_battle_cues_and_steps(
            &sim,
            None,
            None,
            true,
            false,
            2.0,
            &mut |_, _, _, _, _| {},
        );
        let parry_sw = pools
            .shockwaves
            .iter()
            .find(|s| s.active)
            .expect("ParryDeflect must activate one pooled shockwave slot");
        assert!(
            !parry_sw.flat_ground,
            "ParryDeflect must never project flat ground ring"
        );
        assert!(
            parry_sw.base_opacity <= 0.22 && parry_sw.end_scale <= 0.92,
            "ParryDeflect shimmer must stay tight and subdued (opacity={}, end_scale={})",
            parry_sw.base_opacity,
            parry_sw.end_scale
        );
    }
}
