//! Scanned KTX2 PBR triple loader (CC0 Poly Haven & sibling `survival-lab` original kit) paired
//! with procedural Song lattice window, shan-shui ink screen, and calligraphic decal RGBA maps.

use bevy::{
    asset::RenderAssetUsages,
    image::{
        ImageAddressMode, ImageFilterMode, ImageLoaderSettings, ImageSampler,
        ImageSamplerDescriptor,
    },
    pbr::{ExtendedMaterial, MaterialExtension},
    prelude::*,
    render::render_resource::{AsBindGroup, Extent3d, ShaderType, TextureDimension, TextureFormat},
    shader::ShaderRef,
};

#[derive(ShaderType, Clone, Debug, Default)]
pub struct SongWaterParams {
    pub deep_color: Vec4,
    pub shallow_color: Vec4,
    pub flow_params: Vec4,
    pub bounds_z: Vec4,
    /// World centre XZ, unit heading XZ for the passenger and eastern skiffs.
    pub hull_a: Vec4,
    pub hull_b: Vec4,
    /// XY are metres per second, W enables the two West Lake wakes.
    pub speed_mps: Vec4,
    /// Port XZ, starboard XZ in the unrolled frame of each skiff.
    pub edges: [Vec4; 22],
}

#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub struct SongWaterExt {
    #[uniform(100)]
    pub water: SongWaterParams,
    #[texture(101)]
    #[sampler(102)]
    pub water_normal_map: Handle<Image>,
}

impl MaterialExtension for SongWaterExt {
    fn fragment_shader() -> ShaderRef {
        "shaders/song_water.wesl".into()
    }
}

pub type SongWaterMaterial = ExtendedMaterial<StandardMaterial, SongWaterExt>;

#[derive(ShaderType, Clone, Debug)]
pub struct GeoTerrainParams {
    /// `x = river_water_y, y = oasis_water_y, z = macro_scale, w = strata_strength`
    pub hydrology: Vec4,
    /// `xy = prevailing desert wind dir, z = ripple_strength, w = snow_sparkle`
    pub aeolian: Vec4,
    /// M62 Dynamic weather wetness: `x = wetness (0..1), y = rain_rate (0..1), z = time_sec, w = night_glow`
    pub weather: Vec4,
}

#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub struct GeoTerrainExt {
    #[uniform(100)]
    pub geo: GeoTerrainParams,
    #[texture(101)]
    #[sampler(102)]
    pub rock_diff: Handle<Image>,
    #[texture(103)]
    pub rock_norm: Handle<Image>,
    #[texture(104)]
    pub sand_diff: Handle<Image>,
    #[texture(105)]
    pub sand_norm: Handle<Image>,
    #[texture(106)]
    pub forest_diff: Handle<Image>,
    #[texture(107)]
    pub forest_norm: Handle<Image>,
    #[texture(108)]
    pub grass_diff: Handle<Image>,
    #[texture(109)]
    pub grass_norm: Handle<Image>,
}

impl MaterialExtension for GeoTerrainExt {
    fn fragment_shader() -> ShaderRef {
        "shaders/terrain_geo.wesl".into()
    }
}

pub type GeoTerrainMaterial = ExtendedMaterial<StandardMaterial, GeoTerrainExt>;

#[derive(ShaderType, Clone, Debug)]
pub struct SongWindowParams {
    /// `x = room_depth, y = night_glow, z = lit_share, w = lattice_opacity`
    pub interior_params: Vec4,
    /// `xyz = sky reflection tint (linear), w = fresnel_strength`
    pub reflection_params: Vec4,
}

#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub struct SongLatticeWindowExt {
    #[uniform(100)]
    pub win_cfg: SongWindowParams,
}

impl MaterialExtension for SongLatticeWindowExt {
    fn fragment_shader() -> ShaderRef {
        "shaders/song_lattice_window.wesl".into()
    }
}

pub type SongLatticeWindowMaterial = ExtendedMaterial<StandardMaterial, SongLatticeWindowExt>;

/// M62 Real-Time Bimodal Patchy Rain Puddles & Animated Raindrop Ripples parameters
/// (adapted from `survival-lab-audit` Report 48 Layer 3 & §5.1).
#[derive(ShaderType, Clone, Debug)]
pub struct SongWetPavementParams {
    /// `x = wetness (0..1), y = rain_rate (0..1), z = time_sec, w = night_glow (0..1)`
    pub weather_params: Vec4,
    /// `xyz = sky/lantern Fresnel bounce tint (linear), w = puddle_scale`
    pub puddle_tint: Vec4,
}

#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub struct SongWetPavementExt {
    #[uniform(100)]
    pub wet_cfg: SongWetPavementParams,
}

impl MaterialExtension for SongWetPavementExt {
    fn fragment_shader() -> ShaderRef {
        "shaders/song_wet_pavement.wesl".into()
    }
}

pub type SongWetPavementMaterial = ExtendedMaterial<StandardMaterial, SongWetPavementExt>;

/// M64 World-Space Architectural Facade, Pillar, Roof & Mountain-Cliff Weathering parameters
/// (rising capillary plinth damp/moss, vertical rainwater runoff & eave soot streaks, macro aging).
#[derive(ShaderType, Clone, Debug)]
pub struct SongWeatheredFacadeParams {
    /// `x = wetness (0..1), y = grime_strength, z = moss_strength, w = soot_drip_strength`
    pub weather_params: Vec4,
    /// `x = macro_scale, y = patina_warmth, z = plinth_height_m, w = roof_moss_boost`
    pub aging_params: Vec4,
    /// M87 `AFTERLIGHT` 6-lobe indirect bounce tint (`xyz`, linear) & `2K` micro-grain/contact-AO (`w`)
    pub gi_bounce_params: Vec4,
}

#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub struct SongWeatheredFacadeExt {
    #[uniform(100)]
    pub facade_cfg: SongWeatheredFacadeParams,
}

impl MaterialExtension for SongWeatheredFacadeExt {
    fn fragment_shader() -> ShaderRef {
        "shaders/song_weathered_facade.wesl".into()
    }
}

pub type SongWeatheredFacadeMaterial = ExtendedMaterial<StandardMaterial, SongWeatheredFacadeExt>;

/// M74 Stochastic World-Space Song Macro-Terrain Material (`千里江山 · 远黛重峦`):
/// Eliminates elevation contour-line banding on Ring 2/3 clipmaps with domain-warped
/// woodland canopy grain, organic steep crag rock, four-season ridges & Rayleigh aerial haze.
#[derive(ShaderType, Clone, Debug)]
pub struct SongMacroTerrainParams {
    /// `x = season_f (0..3), y = wetness (0..1), z = mist_density (0..1), w = lake_air (0..1)`
    pub season_weather: Vec4,
    /// `rgb = linear Rayleigh aerial scatter horizon tint, w = haze_strength`
    pub haze_tint: Vec4,
}

#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub struct SongMacroTerrainExt {
    #[uniform(100)]
    pub macro_cfg: SongMacroTerrainParams,
}

impl MaterialExtension for SongMacroTerrainExt {
    fn fragment_shader() -> ShaderRef {
        "shaders/song_macro_terrain.wesl".into()
    }
}

pub type SongMacroTerrainMaterial = ExtendedMaterial<StandardMaterial, SongMacroTerrainExt>;

/// M74 / Wave-12 (`M120`) Dynamic Wind-Driven Botaniq Vegetation Sway, Hero/Horse Trampling &
/// Four-Season Foliage Material:
/// Root-locked dual-octave world-space wind gusts + radial footstep trampling + seasonal coupling.
#[derive(ShaderType, Clone, Debug)]
pub struct BotaniqWindParams {
    /// `x = time_sec, y = wind_strength (0.2..1.35), z = wind_dir_x, w = wind_dir_z`
    pub wind_params: Vec4,
    /// `x = season_f (0..3), y = wetness (0..1), z = bend_scale, w = flower_preserve (0..1)`
    pub season_params: Vec4,
}

/// Packed GPU uniform uploaded at `@binding(100)` for `botaniq_wind.wesl` (extends
/// `BotaniqWindParams` with live hero/horse `trample_pos_radius` without breaking callers).
#[derive(ShaderType, Clone, Copy, Debug, PartialEq)]
pub struct BotaniqWindGpuUniform {
    pub wind_params: Vec4,
    pub season_params: Vec4,
    pub trample_pos_radius: Vec4,
}

static BOTANIQ_TRAMPLE_X: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
static BOTANIQ_TRAMPLE_Y: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
static BOTANIQ_TRAMPLE_Z: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
static BOTANIQ_TRAMPLE_R: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

/// Updates the shared world-space hero/horse grass trampling sphere `(x, y, z, radius_m)` read by
/// `BotaniqWindGpuUniform::from(&BotaniqWindExt)` every frame.
#[inline]
pub fn set_botaniq_trample_pos_radius(v: Vec4) {
    use std::sync::atomic::Ordering;
    BOTANIQ_TRAMPLE_X.store(v.x.to_bits(), Ordering::Relaxed);
    BOTANIQ_TRAMPLE_Y.store(v.y.to_bits(), Ordering::Relaxed);
    BOTANIQ_TRAMPLE_Z.store(v.z.to_bits(), Ordering::Relaxed);
    BOTANIQ_TRAMPLE_R.store(v.w.to_bits(), Ordering::Relaxed);
}

/// Reads the current world-space hero/horse grass trampling sphere `(x, y, z, radius_m)`.
#[inline]
pub fn current_botaniq_trample_pos_radius() -> Vec4 {
    use std::sync::atomic::Ordering;
    Vec4::new(
        f32::from_bits(BOTANIQ_TRAMPLE_X.load(Ordering::Relaxed)),
        f32::from_bits(BOTANIQ_TRAMPLE_Y.load(Ordering::Relaxed)),
        f32::from_bits(BOTANIQ_TRAMPLE_Z.load(Ordering::Relaxed)),
        f32::from_bits(BOTANIQ_TRAMPLE_R.load(Ordering::Relaxed)),
    )
}

#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
#[uniform(100, BotaniqWindGpuUniform)]
pub struct BotaniqWindExt {
    pub wind_cfg: BotaniqWindParams,
}

impl From<&BotaniqWindExt> for BotaniqWindGpuUniform {
    fn from(ext: &BotaniqWindExt) -> Self {
        Self {
            wind_params: ext.wind_cfg.wind_params,
            season_params: ext.wind_cfg.season_params,
            trample_pos_radius: current_botaniq_trample_pos_radius(),
        }
    }
}

impl MaterialExtension for BotaniqWindExt {
    fn vertex_shader() -> ShaderRef {
        "shaders/botaniq_wind.wesl".into()
    }

    fn fragment_shader() -> ShaderRef {
        "shaders/botaniq_wind.wesl".into()
    }

    fn prepass_vertex_shader() -> ShaderRef {
        "shaders/botaniq_wind.wesl".into()
    }
}

pub type BotaniqWindMaterial = ExtendedMaterial<StandardMaterial, BotaniqWindExt>;

use std::path::Path;

use crate::ktx2_runtime::{PbrDiskResolution, active_asset_root, resolve_pbr_asset_path};

/// Startup PBR & prop inventory logged as `[jianghu_pbr]` (`unavailable` must always be `0`).
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize)]
pub struct PbrStartupInventory {
    pub disk_files: usize,
    pub portable_files: usize,
    pub procedural_fallbacks: usize,
    pub unavailable: usize,
}

#[derive(Clone)]
pub struct PbrTriple {
    pub diffuse: Handle<Image>,
    pub normal: Handle<Image>,
    pub arm: Handle<Image>,
    diffuse_from_server: bool,
    normal_from_server: bool,
    arm_from_server: bool,
}

impl PbrTriple {
    fn load(
        asset_server: &AssetServer,
        images: &mut Assets<Image>,
        asset_root: &Path,
        inventory: &mut PbrStartupInventory,
        stem: &str,
        diff_suffix: &str,
    ) -> Self {
        Self::load_mode(
            asset_server,
            images,
            asset_root,
            inventory,
            stem,
            diff_suffix,
            ImageAddressMode::Repeat,
        )
    }

    fn load_clamped(
        asset_server: &AssetServer,
        images: &mut Assets<Image>,
        asset_root: &Path,
        inventory: &mut PbrStartupInventory,
        stem: &str,
        diff_suffix: &str,
    ) -> Self {
        Self::load_mode(
            asset_server,
            images,
            asset_root,
            inventory,
            stem,
            diff_suffix,
            ImageAddressMode::ClampToEdge,
        )
    }

    fn load_mode(
        asset_server: &AssetServer,
        images: &mut Assets<Image>,
        asset_root: &Path,
        inventory: &mut PbrStartupInventory,
        stem: &str,
        diff_suffix: &str,
        mode: ImageAddressMode,
    ) -> Self {
        let diff_rel = if diff_suffix.is_empty() {
            format!("{stem}.ktx2")
        } else {
            format!("{stem}-{diff_suffix}.ktx2")
        };
        let norm_rel = format!("{stem}-nor_gl.ktx2");
        let arm_rel = format!("{stem}-arm.ktx2");
        Self::load_resolved(
            asset_server,
            images,
            asset_root,
            inventory,
            stem,
            &diff_rel,
            &norm_rel,
            &arm_rel,
            mode,
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn load_custom(
        asset_server: &AssetServer,
        images: &mut Assets<Image>,
        asset_root: &Path,
        inventory: &mut PbrStartupInventory,
        diff: &str,
        norm: &str,
        arm: &str,
        mode: ImageAddressMode,
    ) -> Self {
        Self::load_resolved(
            asset_server,
            images,
            asset_root,
            inventory,
            diff,
            &format!("{diff}.ktx2"),
            &format!("{norm}.ktx2"),
            &format!("{arm}.ktx2"),
            mode,
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn load_resolved(
        asset_server: &AssetServer,
        images: &mut Assets<Image>,
        asset_root: &Path,
        inventory: &mut PbrStartupInventory,
        stem: &str,
        diff_rel: &str,
        norm_rel: &str,
        arm_rel: &str,
        mode: ImageAddressMode,
    ) -> Self {
        let diff_res = resolve_pbr_asset_path(asset_root, diff_rel);
        let norm_res = resolve_pbr_asset_path(asset_root, norm_rel);
        let arm_res = resolve_pbr_asset_path(asset_root, arm_rel);

        let needs_fallback = matches!(diff_res, PbrDiskResolution::Missing)
            || matches!(norm_res, PbrDiskResolution::Missing)
            || matches!(arm_res, PbrDiskResolution::Missing);
        let mut fallback = needs_fallback.then(|| pbr_fallback::synthesize_pbr_triple(stem, mode));

        let (diffuse, diffuse_from_server) = match diff_res {
            PbrDiskResolution::NativeDisk(rel) => {
                inventory.disk_files += 1;
                (load_ktx2(asset_server, rel, true, mode), true)
            }
            PbrDiskResolution::PortableDropIn(rel) => {
                inventory.portable_files += 1;
                (load_ktx2(asset_server, rel, true, mode), true)
            }
            PbrDiskResolution::Missing => {
                inventory.procedural_fallbacks += 1;
                let img = fallback
                    .as_mut()
                    .map(|fb| fb.diffuse.clone())
                    .unwrap_or_else(|| pbr_fallback::synthesize_pbr_triple(stem, mode).diffuse);
                (images.add(img), false)
            }
        };
        let (normal, normal_from_server) = match norm_res {
            PbrDiskResolution::NativeDisk(rel) => {
                inventory.disk_files += 1;
                (load_ktx2(asset_server, rel, false, mode), true)
            }
            PbrDiskResolution::PortableDropIn(rel) => {
                inventory.portable_files += 1;
                (load_ktx2(asset_server, rel, false, mode), true)
            }
            PbrDiskResolution::Missing => {
                inventory.procedural_fallbacks += 1;
                let img = fallback
                    .as_mut()
                    .map(|fb| fb.normal.clone())
                    .unwrap_or_else(|| pbr_fallback::synthesize_pbr_triple(stem, mode).normal);
                (images.add(img), false)
            }
        };
        let (arm, arm_from_server) = match arm_res {
            PbrDiskResolution::NativeDisk(rel) => {
                inventory.disk_files += 1;
                (load_ktx2(asset_server, rel, false, mode), true)
            }
            PbrDiskResolution::PortableDropIn(rel) => {
                inventory.portable_files += 1;
                (load_ktx2(asset_server, rel, false, mode), true)
            }
            PbrDiskResolution::Missing => {
                inventory.procedural_fallbacks += 1;
                let img = fallback
                    .take()
                    .map(|fb| fb.arm)
                    .unwrap_or_else(|| pbr_fallback::synthesize_pbr_triple(stem, mode).arm);
                (images.add(img), false)
            }
        };
        Self {
            diffuse,
            normal,
            arm,
            diffuse_from_server,
            normal_from_server,
            arm_from_server,
        }
    }

    pub fn is_loaded(&self, asset_server: &AssetServer) -> bool {
        (!self.diffuse_from_server || asset_server.is_loaded_with_dependencies(self.diffuse.id()))
            && (!self.normal_from_server
                || asset_server.is_loaded_with_dependencies(self.normal.id()))
            && (!self.arm_from_server || asset_server.is_loaded_with_dependencies(self.arm.id()))
    }

    /// Wave-19 (`W19-3`, `#1121 §1.1`): Prevents double-roughness collapse when an ARM
    /// (`metallic_roughness_texture`) already encodes physical roughness in channel `G`.
    /// Bevy computes `effective_roughness = perceptual_roughness * arm.g`, so passing `0.46–0.82`
    /// crushed calibrated `0.75–0.88` ARM maps down into `0.30–0.50` shiny rubber/vinyl.
    /// - Dry matte dielectrics (`requested >= 0.70`): `1.0` (100% ARM-driven, zero collapse).
    /// - Semi-matte wood/lacquer/silk (`0.45..0.70`): `0.94..=1.0` (preserves ARM dry floor).
    /// - Stoneware / celadon glaze (`< 0.45`): `0.74..=0.94` (refined ceramic sheen, never mirror).
    /// - True metals (`metallic >= 0.35`): `0.74..=1.0` (brushed bronze/steel without chrome crush).
    #[inline]
    #[must_use]
    pub(crate) fn calibrate_arm_roughness_scale(requested_roughness: f32, metallic: f32) -> f32 {
        let r = if requested_roughness.is_finite() {
            requested_roughness.clamp(0.08, 1.0)
        } else {
            1.0
        };
        if metallic >= 0.35 {
            return (0.74 + (r - 0.25).clamp(0.0, 0.75) * (0.26 / 0.75)).clamp(0.74, 1.0);
        }
        if r >= 0.70 {
            1.0
        } else if r >= 0.45 {
            (0.94 + ((r - 0.45) / 0.25) * 0.06).clamp(0.94, 1.0)
        } else {
            (0.74 + ((r - 0.18).max(0.0) / 0.27) * 0.20).clamp(0.74, 0.94)
        }
    }

    /// Wave-19 (`W19-3`, `#1121 §1.1`): Zeroes accidental non-metal dielectric metallic smears
    /// (`0.02..0.18` on timber, plaster, roof tiles, ceramics, stone, cloth) while keeping true
    /// forged metals (`>= 0.35`: brass, bronze, iron, steel) 100% intact.
    #[inline]
    #[must_use]
    pub(crate) fn calibrate_dielectric_metallic(metallic: f32) -> f32 {
        if !metallic.is_finite() || metallic < 0.35 {
            0.0
        } else {
            metallic.clamp(0.35, 1.0)
        }
    }

    /// Wave-19 (`W19-3`, `#1121 §1.1`): Calibrates physical dielectric `reflectance` out of Bevy's
    /// default `0.50` (`F0 = 4%` plastic Fresnel rim) into authentic matte mineral/timber/cloth
    /// (`0.18..=0.28`) and stoneware glaze (`0.34`), leaving true metals at standard `0.50`.
    #[inline]
    #[must_use]
    pub(crate) fn calibrate_dielectric_reflectance(requested_roughness: f32, metallic: f32) -> f32 {
        if metallic >= 0.35 {
            return 0.50;
        }
        let r = if requested_roughness.is_finite() {
            requested_roughness.clamp(0.08, 1.0)
        } else {
            0.85
        };
        if r >= 0.84 {
            0.18
        } else if r >= 0.72 {
            0.22
        } else if r >= 0.52 {
            0.28
        } else {
            0.34
        }
    }

    pub fn to_material(
        &self,
        materials: &mut Assets<StandardMaterial>,
        tint: Color,
        roughness: f32,
        metallic: f32,
    ) -> Handle<StandardMaterial> {
        let cal_metallic = Self::calibrate_dielectric_metallic(metallic);
        let cal_roughness = Self::calibrate_arm_roughness_scale(roughness, cal_metallic);
        let cal_reflectance = Self::calibrate_dielectric_reflectance(roughness, cal_metallic);
        materials.add(StandardMaterial {
            base_color: tint,
            base_color_texture: Some(self.diffuse.clone()),
            normal_map_texture: Some(self.normal.clone()),
            occlusion_texture: Some(self.arm.clone()),
            metallic_roughness_texture: Some(self.arm.clone()),
            perceptual_roughness: cal_roughness,
            reflectance: cal_reflectance,
            metallic: cal_metallic,
            ..default()
        })
    }

    /// Mints a `StandardMaterial` backed by this `PbrTriple` with explicit calibrated roughness
    /// scale and dielectric reflectance (zero accidental dielectric metallic).
    pub fn to_material_calibrated(
        &self,
        materials: &mut Assets<StandardMaterial>,
        tint: Color,
        roughness_scale: f32,
        metallic: f32,
        reflectance: f32,
    ) -> Handle<StandardMaterial> {
        let cal_metallic = Self::calibrate_dielectric_metallic(metallic);
        materials.add(StandardMaterial {
            base_color: tint,
            base_color_texture: Some(self.diffuse.clone()),
            normal_map_texture: Some(self.normal.clone()),
            occlusion_texture: Some(self.arm.clone()),
            metallic_roughness_texture: Some(self.arm.clone()),
            perceptual_roughness: roughness_scale.clamp(0.20, 1.0),
            reflectance: reflectance.clamp(0.16, 0.50),
            metallic: cal_metallic,
            ..default()
        })
    }

    pub fn to_wet_pavement_material(
        &self,
        materials: &mut Assets<SongWetPavementMaterial>,
        tint: Color,
        roughness: f32,
        metallic: f32,
        puddle_scale: f32,
    ) -> Handle<SongWetPavementMaterial> {
        let cal_metallic = Self::calibrate_dielectric_metallic(metallic);
        let cal_roughness = Self::calibrate_arm_roughness_scale(roughness, cal_metallic);
        let cal_reflectance = Self::calibrate_dielectric_reflectance(roughness, cal_metallic);
        materials.add(ExtendedMaterial {
            base: StandardMaterial {
                base_color: tint,
                base_color_texture: Some(self.diffuse.clone()),
                normal_map_texture: Some(self.normal.clone()),
                occlusion_texture: Some(self.arm.clone()),
                metallic_roughness_texture: Some(self.arm.clone()),
                perceptual_roughness: cal_roughness,
                reflectance: cal_reflectance,
                metallic: cal_metallic,
                ..default()
            },
            extension: SongWetPavementExt {
                wet_cfg: SongWetPavementParams {
                    weather_params: Vec4::new(0.0, 0.0, 0.0, 0.0),
                    puddle_tint: Vec4::new(0.76, 0.84, 0.94, puddle_scale),
                },
            },
        })
    }

    #[allow(clippy::too_many_arguments)]
    pub fn to_weathered_facade_material(
        &self,
        materials: &mut Assets<SongWeatheredFacadeMaterial>,
        tint: Color,
        roughness: f32,
        metallic: f32,
        grime: f32,
        moss: f32,
        soot_drip: f32,
        macro_scale: f32,
        patina_warmth: f32,
        plinth_height_m: f32,
        roof_moss_boost: f32,
    ) -> Handle<SongWeatheredFacadeMaterial> {
        let cal_metallic = Self::calibrate_dielectric_metallic(metallic);
        let cal_roughness = Self::calibrate_arm_roughness_scale(roughness, cal_metallic);
        let cal_reflectance = Self::calibrate_dielectric_reflectance(roughness, cal_metallic);
        materials.add(ExtendedMaterial {
            base: StandardMaterial {
                base_color: tint,
                base_color_texture: Some(self.diffuse.clone()),
                normal_map_texture: Some(self.normal.clone()),
                occlusion_texture: Some(self.arm.clone()),
                metallic_roughness_texture: Some(self.arm.clone()),
                perceptual_roughness: cal_roughness,
                reflectance: cal_reflectance,
                metallic: cal_metallic,
                ..default()
            },
            extension: SongWeatheredFacadeExt {
                facade_cfg: SongWeatheredFacadeParams {
                    weather_params: Vec4::new(0.0, grime, moss, soot_drip),
                    aging_params: Vec4::new(
                        macro_scale,
                        patina_warmth,
                        plinth_height_m,
                        roof_moss_boost,
                    ),
                    gi_bounce_params: Vec4::new(0.28, 0.25, 0.20, 1.0),
                },
            },
        })
    }

    pub fn to_decal_material(
        &self,
        materials: &mut Assets<StandardMaterial>,
        tint: Color,
        roughness: f32,
        reflectance: f32,
    ) -> Handle<StandardMaterial> {
        let is_wet_puddle = roughness < 0.25;
        let cal_roughness = if is_wet_puddle {
            roughness.clamp(0.12, 0.25)
        } else {
            Self::calibrate_arm_roughness_scale(roughness, 0.0)
        };
        let cal_reflectance = if is_wet_puddle {
            reflectance.clamp(0.30, 0.72)
        } else {
            reflectance.clamp(0.16, 0.34)
        };
        materials.add(StandardMaterial {
            base_color: tint,
            base_color_texture: Some(self.diffuse.clone()),
            normal_map_texture: Some(self.normal.clone()),
            occlusion_texture: Some(self.arm.clone()),
            metallic_roughness_texture: Some(self.arm.clone()),
            perceptual_roughness: cal_roughness,
            reflectance: cal_reflectance,
            metallic: 0.0,
            alpha_mode: AlphaMode::Blend,
            depth_bias: 2.0,
            ..default()
        })
    }
}

/// Wave-11 (`M119` RC-1) shared Northern Song PBR material factory (`pub(crate)` so world,
/// interior, road, landmark, crypt, and character renderers share calibrated KTX2/disk albedo +
/// normal + ARM maps with zero flat untextured `StandardMaterial`s and zero exterior mold bands).
#[derive(Clone, Debug)]
#[allow(dead_code)]
pub(crate) struct SongMaterialFactory {
    pub timber: Handle<StandardMaterial>,
    pub warm_interior_plaster: Handle<StandardMaterial>,
    pub dark_wainscoting: Handle<StandardMaterial>,
    pub granite_stone: Handle<StandardMaterial>,
    pub celadon_ceramic: Handle<StandardMaterial>,
    pub silk_brocade: Handle<StandardMaterial>,
    pub lacquer_wood: Handle<StandardMaterial>,
    pub aged_bronze_iron: Handle<StandardMaterial>,
    pub compacted_road_earth: Handle<StandardMaterial>,
    pub shanshui_ink_silk: Handle<StandardMaterial>,
    pub brushed_steel: Handle<StandardMaterial>,
}

#[allow(dead_code)]
impl SongMaterialFactory {
    /// Builds all 11 canonical Northern Song PBR surface materials bound directly to scanned
    /// KTX2 / clean-clone procedural PBR triples (albedo + tangent normal + ARM).
    pub(crate) fn from_textures(
        tex: &ProceduralTextures,
        materials: &mut Assets<StandardMaterial>,
    ) -> Self {
        Self {
            timber: Self::tinted(
                &tex.oak_timber,
                materials,
                Color::srgb(0.54, 0.37, 0.24),
                0.90,
                0.0,
            ),
            // Clean Song warm limewash interior plaster (`plaster_wall` / `auditorium-plaster` —
            // strictly free of exterior `song_weathered_plaster` green mold bands & barcode streaks!)
            warm_interior_plaster: Self::tinted(
                &tex.plaster_wall,
                materials,
                Color::srgb(0.87, 0.84, 0.77),
                1.0,
                0.0,
            ),
            dark_wainscoting: Self::tinted(
                &tex.aged_wood,
                materials,
                Color::srgb(0.36, 0.25, 0.17),
                0.88,
                0.0,
            ),
            granite_stone: Self::tinted(
                &tex.limestone,
                materials,
                Color::srgb(0.62, 0.61, 0.58),
                1.0,
                0.0,
            ),
            celadon_ceramic: Self::tinted(
                &tex.celadon_glaze,
                materials,
                Color::srgb(0.68, 0.78, 0.74),
                0.50,
                0.0,
            ),
            silk_brocade: Self::tinted(
                &tex.char_song_brocade,
                materials,
                Color::srgb(0.76, 0.72, 0.66),
                0.86,
                0.0,
            ),
            lacquer_wood: Self::tinted(
                &tex.door_timber,
                materials,
                Color::srgb(0.42, 0.21, 0.13),
                0.72,
                0.0,
            ),
            aged_bronze_iron: Self::tinted(
                &tex.brass,
                materials,
                Color::srgb(0.62, 0.49, 0.28),
                0.38,
                0.76,
            ),
            compacted_road_earth: Self::tinted(
                &tex.dirt,
                materials,
                Color::srgb(0.68, 0.61, 0.51),
                1.0,
                0.0,
            ),
            shanshui_ink_silk: materials.add(StandardMaterial {
                base_color: Color::srgb(0.92, 0.89, 0.82),
                base_color_texture: Some(tex.ink_screen.clone()),
                normal_map_texture: Some(tex.linen_fabric.normal.clone()),
                occlusion_texture: Some(tex.linen_fabric.arm.clone()),
                metallic_roughness_texture: Some(tex.linen_fabric.arm.clone()),
                perceptual_roughness: 1.0,
                reflectance: 0.22,
                metallic: 0.0,
                ..default()
            }),
            brushed_steel: Self::tinted(
                &tex.bare_steel,
                materials,
                Color::srgb(0.76, 0.79, 0.84),
                0.28,
                0.86,
            ),
        }
    }

    /// Mints a full PBR `StandardMaterial` (albedo + tangent normal + AO/roughness/metallic)
    /// from any `PbrTriple` with calibrated tint, roughness, and metallic response.
    #[inline]
    pub(crate) fn tinted(
        triple: &PbrTriple,
        materials: &mut Assets<StandardMaterial>,
        tint: Color,
        roughness: f32,
        metallic: f32,
    ) -> Handle<StandardMaterial> {
        triple.to_material(materials, tint, roughness, metallic)
    }

    /// Returns all 11 canonical factory material handles for automated PBR-binding audits.
    pub(crate) fn all_handles(&self) -> [(&'static str, &Handle<StandardMaterial>); 11] {
        [
            ("timber", &self.timber),
            ("warm_interior_plaster", &self.warm_interior_plaster),
            ("dark_wainscoting", &self.dark_wainscoting),
            ("granite_stone", &self.granite_stone),
            ("celadon_ceramic", &self.celadon_ceramic),
            ("silk_brocade", &self.silk_brocade),
            ("lacquer_wood", &self.lacquer_wood),
            ("aged_bronze_iron", &self.aged_bronze_iron),
            ("compacted_road_earth", &self.compacted_road_earth),
            ("shanshui_ink_silk", &self.shanshui_ink_silk),
            ("brushed_steel", &self.brushed_steel),
        ]
    }
}

pub(crate) fn load_ktx2(
    asset_server: &AssetServer,
    path: String,
    is_srgb: bool,
    mode: ImageAddressMode,
) -> Handle<Image> {
    asset_server
        .load_builder()
        .with_settings(move |s: &mut ImageLoaderSettings| {
            s.is_srgb = is_srgb;
            s.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
                address_mode_u: mode,
                address_mode_v: mode,
                anisotropy_clamp: 16,
                ..ImageSamplerDescriptor::linear()
            });
        })
        .load(path)
}

/// Wave-12 (`M120`): Loads a `512×512` PoT RGBA cutout botanical card PNG (`pbr/<file>`) with
/// clean-clone disk check and deterministic procedural grass-blade / wildflower fallback.
fn load_botaniq_card_png(
    asset_server: &AssetServer,
    images: &mut Assets<Image>,
    asset_root: &Path,
    inventory: &mut PbrStartupInventory,
    filename: &str,
    is_srgb: bool,
    is_wildflower: bool,
) -> (Handle<Image>, bool) {
    let rel_disk = format!("pbr/{filename}");
    if asset_root.join(&rel_disk).is_file() {
        inventory.disk_files += 1;
        return (
            load_ktx2(
                asset_server,
                rel_disk,
                is_srgb,
                ImageAddressMode::ClampToEdge,
            ),
            true,
        );
    }
    inventory.procedural_fallbacks += 1;
    let img = if !is_srgb {
        make_image(256, ImageAddressMode::ClampToEdge, |x, y, s| {
            let u = x as f32 / s as f32;
            let v = y as f32 / s as f32;
            let nx = ((u * 22.0).sin() * 0.14).clamp(-0.5, 0.5);
            let ny = (0.08 + (1.0 - v) * 0.12).clamp(-0.5, 0.5);
            let nz = (1.0 - nx * nx - ny * ny).max(0.25).sqrt();
            [
                ((nx * 0.5 + 0.5) * 255.0) as u8,
                ((ny * 0.5 + 0.5) * 255.0) as u8,
                ((nz * 0.5 + 0.5) * 255.0) as u8,
                255,
            ]
        })
    } else if is_wildflower {
        make_image(256, ImageAddressMode::ClampToEdge, |x, y, s| {
            let u = x as f32 / s as f32;
            let v = y as f32 / s as f32;
            let rise = 1.0 - v;
            let mut alpha = 0.0f32;
            let mut rgb = [78u8, 122, 62];
            for i in 0..7usize {
                let fi = i as f32;
                let cx = 0.16 + fi * 0.11 + (rise * 2.2 + fi).sin() * 0.04 * rise;
                let half_w = 0.022 * (1.0 - rise * 0.65);
                if (u - cx).abs() < half_w && rise < 0.84 {
                    alpha = 1.0;
                    rgb = [66, (108.0 + rise * 48.0) as u8, 54];
                }
                let bx = 0.16 + fi * 0.11 + (1.7 + fi).sin() * 0.04;
                let by = 0.20 + (fi * 0.17).sin().abs() * 0.24;
                let d = (u - bx).hypot(v - by);
                if d < 0.052 {
                    alpha = 1.0;
                    rgb = match i % 3 {
                        0 => [232, 198, 92],
                        1 => [238, 232, 214],
                        _ => [138, 152, 214],
                    };
                }
            }
            [rgb[0], rgb[1], rgb[2], if alpha > 0.5 { 255 } else { 0 }]
        })
    } else {
        make_image(256, ImageAddressMode::ClampToEdge, |x, y, s| {
            let u = x as f32 / s as f32;
            let v = y as f32 / s as f32;
            let rise = 1.0 - v;
            let mut hit = false;
            let mut g_shade = 0.0f32;
            for i in 0..11usize {
                let fi = i as f32;
                let base_x = 0.10 + fi * 0.08;
                let arch = (fi - 5.0) * 0.014 * rise * rise;
                let tip_h = 0.68 + ((fi * 1.7).sin() * 0.5 + 0.5) * 0.26;
                let half_w = 0.028 * (1.0 - (rise / tip_h).clamp(0.0, 1.0)).powf(0.75);
                if rise <= tip_h && (u - (base_x + arch)).abs() < half_w {
                    hit = true;
                    g_shade = 0.55 + 0.45 * rise;
                }
            }
            let r = (74.0 * g_shade + 22.0) as u8;
            let g = (132.0 * g_shade + 32.0) as u8;
            let b = (56.0 * g_shade + 18.0) as u8;
            [r, g, b, if hit { 255 } else { 0 }]
        })
    };
    (images.add(img), false)
}

#[derive(Resource)]
#[allow(dead_code)]
pub struct ProceduralTextures {
    // Scanned 1024×1024..2048×2048 Zstd KTX2 full PBR triples (Diffuse + normal + AO/roughness/metal)
    pub grass: PbrTriple,
    pub pasture: PbrTriple,
    pub lawn: PbrTriple,
    pub woodland: PbrTriple,
    pub forest_floor: PbrTriple,
    pub forest_litter: PbrTriple,
    pub dry_loam: PbrTriple,
    pub alluvial_silt: PbrTriple,
    pub field_loam: PbrTriple,
    pub garden_mulch: PbrTriple,
    pub dirt: PbrTriple,
    pub gravel: PbrTriple,
    pub cliff_strata: PbrTriple,
    pub fortress_ashlar: PbrTriple,
    pub running_bond_stone: PbrTriple,
    pub quarry_tile: PbrTriple,
    pub terrazzo_marble: PbrTriple,
    pub celadon_glaze: PbrTriple,
    pub flagstone: PbrTriple,
    pub park_setts: PbrTriple,
    pub yard_drain_stone: PbrTriple,
    pub clay_setts: PbrTriple,
    pub slate_yard: PbrTriple,
    pub limestone: PbrTriple,
    pub wood_floor: PbrTriple,
    pub weathered_plank: PbrTriple,
    pub oak_plank: PbrTriple,
    pub reading_oak: PbrTriple,
    pub grand_parquet: PbrTriple,
    pub inlaid_parquet: PbrTriple,
    pub plaster_wall: PbrTriple,
    pub limewash: PbrTriple,
    pub roof_tile: PbrTriple,
    pub roof_slate: PbrTriple,
    pub red_brick: PbrTriple,
    pub aged_wood: PbrTriple,
    pub deep_bark: PbrTriple,
    pub oak_timber: PbrTriple,
    pub door_timber: PbrTriple,
    pub linen_fabric: PbrTriple,
    pub woven_twill: PbrTriple,
    pub leather: PbrTriple,
    pub bare_steel: PbrTriple,
    pub brass: PbrTriple,
    // M32 Fab-inspired 1024px weathered architectural PBR triples
    pub weathered_plaster: PbrTriple,
    pub mossy_flagstone: PbrTriple,
    pub kawara_tile: PbrTriple,
    pub brocade_parasol: PbrTriple,
    // M33 Fab-inspired 1024px character & creature PBR triples
    pub char_song_brocade: PbrTriple,
    pub char_shanwen_armor: PbrTriple,
    pub char_worn_leather: PbrTriple,
    pub creature_fur_scales: PbrTriple,
    // M63 Cinematic V2.0 1024px Isotropic-FFT Retinex + 3-Octave Scharr + Cavity-AO Song Hero PBR triples
    pub cinema_flagstone: PbrTriple,
    pub cinema_courtyard: PbrTriple,
    pub cinema_ashlar_wall: PbrTriple,
    pub cinema_cliff_granite: PbrTriple,
    pub cinema_glazed_tile: PbrTriple,
    pub cinema_harbor_timber: PbrTriple,
    // Botanical bark + clamped alpha-cutout foliage leaf-spray & understory triples
    pub oak_bark_pbr: PbrTriple,
    pub birch_bark_pbr: PbrTriple,
    pub oak_spray: PbrTriple,
    pub birch_spray: PbrTriple,
    pub woodland_bough: PbrTriple,
    pub prairie_understory: PbrTriple,
    // Scanned 256×256 BC7 weathering decals (clamped)
    pub curb_dirt_a: PbrTriple,
    pub curb_dirt_b: PbrTriple,
    pub leaf_scatter_a: PbrTriple,
    pub leaf_scatter_b: PbrTriple,
    pub plinth_moss_a: PbrTriple,
    pub plinth_damp_a: PbrTriple,
    pub mud_track_a: PbrTriple,
    pub puddle_a: PbrTriple,
    pub water_normal: Handle<Image>,
    water_normal_from_server: bool,
    pub pbr_inventory: PbrStartupInventory,
    // Procedural specialty textures & calligraphic alpha masks
    pub celadon_tile: Handle<Image>,
    pub lattice_window: Handle<Image>,
    pub ink_screen: Handle<Image>,
    pub lantern_paper: Handle<Image>,
    pub foliage_leaf: Handle<Image>,
    pub decal_wine: Handle<Image>,
    pub decal_scorch: Handle<Image>,
    pub decal_frost: Handle<Image>,
    pub decal_ink: Handle<Image>,
    pub decal_thunder: Handle<Image>,
    pub decal_snare: Handle<Image>,
    pub decal_dust: Handle<Image>,
    pub decal_molten_crack: Handle<Image>,
    pub plaza_medallion: Handle<Image>,
    // High-detail painted procedural VFX sprites & Daoist `八卦剑阵` formation rune map
    pub vfx_bagua_array: Handle<Image>,
    pub vfx_flame_plume: Handle<Image>,
    pub vfx_smoke_wisp: Handle<Image>,
    pub vfx_spark_streak: Handle<Image>,
    pub vfx_frost_shard: Handle<Image>,
    pub vfx_aura_flare: Handle<Image>,
    // Blender-baked Song Dynasty PBR-textured/UV/tangent/AO GLB scenes (22 models)
    pub glb_wine_jar: Handle<WorldAsset>,
    pub glb_wine_vat: Handle<WorldAsset>,
    pub glb_tea_table: Handle<WorldAsset>,
    pub glb_song_lantern: Handle<WorldAsset>,
    pub glb_bronze_ding: Handle<WorldAsset>,
    pub glb_sampan_boat: Handle<WorldAsset>,
    pub glb_taihu_rock: Handle<WorldAsset>,
    pub glb_stone_lantern: Handle<WorldAsset>,
    pub glb_war_drum: Handle<WorldAsset>,
    pub glb_apothecary_cabinet: Handle<WorldAsset>,
    pub glb_gourd_douli: Handle<WorldAsset>,
    pub glb_linan_douli: Handle<WorldAsset>,
    pub glb_stone_paifang: Handle<WorldAsset>,
    pub glb_hongqiao_bridge: Handle<WorldAsset>,
    pub glb_grain_barge: Handle<WorldAsset>,
    pub glb_promenade_lamp: Handle<WorldAsset>,
    pub glb_oxcart: Handle<WorldAsset>,
    pub glb_song_hero_coat: Handle<WorldAsset>,
    pub glb_rig_humanoid_song: Handle<WorldAsset>,
    /// Exported alphabetically from `rig_humanoid_song.glb`:
    /// `[0]=cast_ultimate, [1]=dash, [2]=idle, [3]=run, [4]=slash`.
    pub rig_humanoid_anims: [Handle<AnimationClip>; 5],
    pub glb_sika_deer: Handle<WorldAsset>,
    pub glb_mountain_wolf: Handle<WorldAsset>,
    pub glb_wild_boar: Handle<WorldAsset>,
    // M28/M30 Blender 5.3 sculpted Song Dynasty fortress & interior PBR GLBs (8 new models)
    pub glb_imperial_throne: Handle<WorldAsset>,
    pub glb_scroll_bookshelf: Handle<WorldAsset>,
    pub glb_stone_stupa_brazier: Handle<WorldAsset>,
    pub glb_siege_ballista: Handle<WorldAsset>,
    pub glb_alchemy_furnace: Handle<WorldAsset>,
    pub glb_banquet_table: Handle<WorldAsset>,
    pub glb_guqin_stand: Handle<WorldAsset>,
    pub glb_hanging_bell: Handle<WorldAsset>,
    // M32 Fab-grade Suzhou plaza props & 6 martial weapon archetypes (12 new Blender 5.3 GLBs)
    pub glb_stone_guardian_lion: Handle<WorldAsset>,
    pub glb_market_parasol: Handle<WorldAsset>,
    pub glb_storyteller_stage: Handle<WorldAsset>,
    pub glb_fruit_orchard_tree: Handle<WorldAsset>,
    pub glb_amphora_cluster: Handle<WorldAsset>,
    pub glb_catenary_lantern: Handle<WorldAsset>,
    pub glb_weapon_jian: Handle<WorldAsset>,
    pub glb_weapon_dadao: Handle<WorldAsset>,
    pub glb_weapon_qiang: Handle<WorldAsset>,
    pub glb_weapon_tiegon: Handle<WorldAsset>,
    pub glb_weapon_tieshan: Handle<WorldAsset>,
    pub glb_weapon_shuangbi: Handle<WorldAsset>,
    // M33 Fab-grade layered hero armor modules, sculpted creatures & 10 interactive substance objects
    pub glb_hero_cuirass: Handle<WorldAsset>,
    pub glb_hero_pauldron_l: Handle<WorldAsset>,
    pub glb_hero_pauldron_r: Handle<WorldAsset>,
    pub glb_hero_tassets: Handle<WorldAsset>,
    pub glb_hero_jade_crown: Handle<WorldAsset>,
    pub glb_song_warhorse: Handle<WorldAsset>,
    pub glb_mountain_tiger: Handle<WorldAsset>,
    pub glb_red_crowned_crane: Handle<WorldAsset>,
    pub glb_spirit_dragon: Handle<WorldAsset>,
    pub glb_stone_well: Handle<WorldAsset>,
    pub glb_water_cistern: Handle<WorldAsset>,
    pub glb_oil_press_vat: Handle<WorldAsset>,
    pub glb_incense_censer: Handle<WorldAsset>,
    pub glb_herb_drying_rack: Handle<WorldAsset>,
    pub glb_silk_loom: Handle<WorldAsset>,
    pub glb_tea_kettle_stove: Handle<WorldAsset>,
    pub glb_horse_hitching_post: Handle<WorldAsset>,
    pub glb_jade_display_pedestal: Handle<WorldAsset>,
    pub glb_firewood_stack: Handle<WorldAsset>,
    // M34 Subterranean PCG Tomb-City & Unique Boss GLBs
    pub glb_tomb_portal_arch: Handle<WorldAsset>,
    pub glb_tomb_sarcophagus: Handle<WorldAsset>,
    pub glb_tomb_boss_crest: Handle<WorldAsset>,
    // M38/M75 CC0 MakeHuman HM08 27-Joint + 10-FACS Northern Song Dynasty Character Suite (6 Somatotypes, 6 v38 Clips!)
    pub glb_m38_hero_xingzhe: Handle<WorldAsset>,
    pub m38_hero_anims: [Handle<AnimationClip>; 6],
    pub m38_companion_runs: [Handle<AnimationClip>; 2],
    pub glb_m38_heroine_linwan: Handle<WorldAsset>,
    pub m38_heroine_anims: [Handle<AnimationClip>; 6],
    pub glb_m38_scholar_su: Handle<WorldAsset>,
    pub m38_scholar_anims: [Handle<AnimationClip>; 6],
    pub glb_m38_merchant_zhang: Handle<WorldAsset>,
    pub m38_merchant_anims: [Handle<AnimationClip>; 6],
    pub glb_m38_constable_zhan: Handle<WorldAsset>,
    pub m38_constable_anims: [Handle<AnimationClip>; 6],
    pub glb_m38_warlord_hu: Handle<WorldAsset>,
    pub m38_warlord_anims: [Handle<AnimationClip>; 6],
    // M39 Northern Song Photorealistic Culinary & Gastronomy 3D Hero Assets (Blender 5.3)
    pub glb_m39_banquet_feast: Handle<WorldAsset>,
    pub glb_m39_diancha_tea: Handle<WorldAsset>,
    pub glb_m39_night_market_stall: Handle<WorldAsset>,
    pub glb_m39_lacquer_foodbox: Handle<WorldAsset>,
    // M44 Continuous High-Fidelity Asset Refinement Hero PBR GLBs (Blender 5.3)
    pub glb_m44_wok_hearth: Handle<WorldAsset>,
    pub glb_m44_viceroy_vault: Handle<WorldAsset>,
    pub glb_m44_archway_lantern: Handle<WorldAsset>,
    pub glb_m44_produce_cart: Handle<WorldAsset>,
    pub glb_m44_stone_lion: Handle<WorldAsset>,
    pub glb_m44_incense_brazier: Handle<WorldAsset>,
    // M47 Diegetic Enrichment & Tasteful Guofeng Pop-Wuxia Couture Hero PBR GLBs (Blender 5.3)
    pub glb_m47_pibo_crest: Handle<WorldAsset>,
    pub glb_m47_rouge_atelier: Handle<WorldAsset>,
    pub glb_m47_guzheng_stage: Handle<WorldAsset>,
    pub glb_m47_parasol_stand: Handle<WorldAsset>,
    pub glb_m47_silk_banner: Handle<WorldAsset>,
    pub glb_m47_lantern_arch: Handle<WorldAsset>,
    // M48 Parallel Asset Pipeline Ontology Craft-Station Hero PBR GLBs (Blender 5.3 + manifest.json)
    pub glb_m48_silk_loom: Handle<WorldAsset>,
    pub glb_m48_dragon_kiln_rack: Handle<WorldAsset>,
    pub glb_m48_jade_lathe: Handle<WorldAsset>,
    pub glb_m48_tea_roaster: Handle<WorldAsset>,
    pub glb_m48_herb_cabinet: Handle<WorldAsset>,
    pub glb_m48_dye_vats: Handle<WorldAsset>,
    // M54 Sacred Mountains (Mt. Huashan & Mt. Emei) Hero PBR GLBs (Blender 5.3 + manifest.json)
    pub glb_m54_cliff_pine: Handle<WorldAsset>,
    pub glb_m54_iron_chain: Handle<WorldAsset>,
    pub glb_m54_rest_pavilion: Handle<WorldAsset>,
    pub glb_m54_sword_stele: Handle<WorldAsset>,
    pub glb_m54_emei_golden_hall: Handle<WorldAsset>,
    pub glb_m54_incense_pagoda: Handle<WorldAsset>,
    // M56 Maritime Silk Road Port (Region 12: Quanzhou Port `泉州刺桐港`) Hero PBR GLBs (Blender 5.3)
    pub glb_m56_fuchuan_junk: Handle<WorldAsset>,
    pub glb_m56_stone_pagoda: Handle<WorldAsset>,
    pub glb_m56_shibosi_hall: Handle<WorldAsset>,
    pub glb_m56_harbor_crane: Handle<WorldAsset>,
    // M59 Songshan Shaolin Monastery (Region 13: `嵩山少林 · 达摩石窟`) Hero PBR GLBs (Blender 5.3)
    pub glb_m59_daxiong_hall: Handle<WorldAsset>,
    pub glb_m59_pagoda_forest: Handle<WorldAsset>,
    pub glb_m59_dharma_cave: Handle<WorldAsset>,
    pub glb_m59_training_stakes: Handle<WorldAsset>,
    // M69 Big Regional Expansion Wave 1 (`临安西湖`, `成都锦官`, `河西敦煌`) Hero PBR GLBs (Blender 5.3)
    pub glb_m69_leifeng_pagoda: Handle<WorldAsset>,
    pub glb_m69_westlake_huafang: Handle<WorldAsset>,
    pub glb_m69_santan_lantern: Handle<WorldAsset>,
    pub glb_m69_jiaozi_bureau: Handle<WorldAsset>,
    pub glb_m69_mogao_grotto: Handle<WorldAsset>,
    pub glb_m69_silkroad_camel: Handle<WorldAsset>,
    // M70 Big Regional Expansion Wave 2 (`洛阳龙门`, `扬州二十四桥`, `燕云雄关`) Hero PBR GLBs (Blender 5.3)
    pub glb_m70_longmen_buddha_niche: Handle<WorldAsset>,
    pub glb_m70_peony_garden_pavilion: Handle<WorldAsset>,
    pub glb_m70_yangzhou_24bridge: Handle<WorldAsset>,
    pub glb_m70_canal_lock_gate: Handle<WorldAsset>,
    pub glb_m70_yanyun_fortress_gate: Handle<WorldAsset>,
    pub glb_m70_frontier_beacon_tower: Handle<WorldAsset>,
    // M71 Big Regional Expansion Wave 3 Capstone (`广州番坊`, `东岳泰山`) Hero PBR GLBs (Blender 5.3)
    pub glb_m71_guangzhou_guangta: Handle<WorldAsset>,
    pub glb_m71_fanfang_bazaar_hall: Handle<WorldAsset>,
    pub glb_m71_arab_dhow_ship: Handle<WorldAsset>,
    pub glb_m71_taishan_nantianmen: Handle<WorldAsset>,
    pub glb_m71_taishan_fengshan_altar: Handle<WorldAsset>,
    // M72 Imperial 21-Region Caravan, Grand Canal Barge & Logistics Hero PBR GLBs (Blender 5.3)
    pub glb_m72_grand_canal_grain_barge: Handle<WorldAsset>,
    pub glb_m72_silk_road_camel_caravan: Handle<WorldAsset>,
    pub glb_m72_imperial_ox_cart: Handle<WorldAsset>,
    // M73 Botaniq-Grade Multi-Stratum Northern Song Vegetation & Flora Hero GLBs (Blender 5.3)
    pub glb_m73_botaniq_weeping_willow: Handle<WorldAsset>,
    pub glb_m73_botaniq_taishan_pine: Handle<WorldAsset>,
    pub glb_m73_botaniq_lingnan_banyan: Handle<WorldAsset>,
    pub glb_m73_botaniq_bamboo_grove: Handle<WorldAsset>,
    pub glb_m73_botaniq_peony_shrub: Handle<WorldAsset>,
    pub glb_m73_botaniq_lotus_reed_cluster: Handle<WorldAsset>,
    // Wave-12 (`M120`) Botaniq Seasonal Tree, Understory Shrub & Wildflower Hero GLBs (6 GLBs)
    pub glb_m120_song_maple: Handle<WorldAsset>,
    pub glb_m120_golden_ginkgo: Handle<WorldAsset>,
    pub glb_m120_peach_blossom: Handle<WorldAsset>,
    pub glb_m120_camellia_shrub: Handle<WorldAsset>,
    pub glb_m120_woodland_fern: Handle<WorldAsset>,
    pub glb_m120_wildflower_sedge: Handle<WorldAsset>,
    // Wave-12 (`M120`) 512×512 PoT RGBA Cutout Grass Blade & Wildflower Spray PBR Cards
    pub botaniq_grass_blades_albedo: Handle<Image>,
    pub botaniq_grass_blades_normal: Handle<Image>,
    pub botaniq_wildflower_spray_albedo: Handle<Image>,
    pub botaniq_wildflower_spray_normal: Handle<Image>,
    botaniq_cards_from_server: [bool; 4],
    // M76 Sculpted Celestial Jade-Gold Dragon VFX + Ambient Song Red-Crowned Crane & Pond Koi GLBs
    pub glb_m76_celestial_jade_dragon: Handle<WorldAsset>,
    pub glb_m76_jiangnan_white_crane: Handle<WorldAsset>,
    pub glb_m76_pond_koi_carp: Handle<WorldAsset>,
    // M77 Sculpted Wuxia Ultimates (`天下无狗` Earth Dragon & `北斗神兽` Astral Guardian) + Floating Song Lotus
    pub glb_m77_tianxia_earth_dragon: Handle<WorldAsset>,
    pub glb_m77_beidou_mythic_guardian: Handle<WorldAsset>,
    pub glb_m77_floating_lotus_bloom: Handle<WorldAsset>,
    // M79 Sculpted Wuxia Ultimates Wave 2 (`达摩金钟掌` Buddha Bell, `冰魄广寒莲` Frost Lotus, `万剑归宗` Jade Sword)
    pub glb_m79_golden_buddha_bell: Handle<WorldAsset>,
    pub glb_m79_frost_crystal_lotus: Handle<WorldAsset>,
    pub glb_m79_jade_flying_sword: Handle<WorldAsset>,
    // M80 Tiered Wuxia Boss Legends & Sekiro/Wukong ACT VFX (`三分归元气` Sphere, `危` Perilous Seal, Sovereign Back Halo)
    pub glb_m80_xiongba_sanfen_sphere: Handle<WorldAsset>,
    pub glb_m80_perilous_kanji_seal: Handle<WorldAsset>,
    pub glb_m80_boss_legend_crown_aura: Handle<WorldAsset>,
    // M81 Open-World Boss Lair Destructible Cover & War-Banner GLBs (`雕龙石柱 / 玄铁战鼎 / 秘境战旗`)
    pub glb_m81_song_dragon_pillar: Handle<WorldAsset>,
    pub glb_m81_iron_war_brazier: Handle<WorldAsset>,
    pub glb_m81_lair_war_banner: Handle<WorldAsset>,
    // M82 Living Song Festival Night Spectacles (`西湖河灯 / 画舫灯船 / 茶百戏斗茶台` — AR7 50/50!)
    pub glb_m82_song_river_lotus_lantern: Handle<WorldAsset>,
    pub glb_m82_festival_lantern_boat: Handle<WorldAsset>,
    pub glb_m82_diancha_tea_contest_stall: Handle<WorldAsset>,
    // M83 Stormveil Multi-Storey Citadel Raid & Iron Pagoda Tomb Boss (`敌楼木栈 / 镇岳战箱 / 铁浮屠战尊`)
    pub glb_m83_timber_war_balcony: Handle<WorldAsset>,
    pub glb_m83_imperial_set_vault_chest: Handle<WorldAsset>,
    pub glb_m83_iron_pagoda_boss_statue: Handle<WorldAsset>,
    // M84 Interactive Festival Gameplay (`皇家祈福莲灯 / 茶百戏点茶案 / 画舫登船牌坊` — AR7 56/56!)
    pub glb_m84_imperial_wishing_lantern: Handle<WorldAsset>,
    pub glb_m84_diancha_whisk_table: Handle<WorldAsset>,
    pub glb_m84_lantern_pier_boarding_arch: Handle<WorldAsset>,
    pub linan_boarding_arch: Handle<WorldAsset>,
    // M85 SOTA v11/v12 Song Action-Grounded Bone-Socketed Hand Props (8 GLBs — AR7 64/64!)
    pub glb_m85_hand_props: [Handle<WorldAsset>; 8],
    pub glb_hero_lantern: Handle<WorldAsset>,
    // M87 `AFTERLIGHT` Song Bronze Interior GI Light Fixtures (2 GLBs — AR7 66/66!)
    pub glb_m87_bronze_incense_censer: Handle<WorldAsset>,
    pub glb_m87_palace_floor_brazier: Handle<WorldAsset>,
    // M88 Subterranean Tomb-City Bronze-Mirror & Jade Sun-Seal Optical Puzzle GLBs (2 GLBs — AR7 68/68!)
    pub glb_m88_bronze_mirror_stand: Handle<WorldAsset>,
    pub glb_m88_jade_sun_seal_pedestal: Handle<WorldAsset>,
    pub glb_m89_guqin_zither_prop: Handle<WorldAsset>,
    pub glb_m89_iron_chain_hook_weapon: Handle<WorldAsset>,
    pub glb_m90_celadon_banquet_tureen: Handle<WorldAsset>,
    pub glb_m90_bronze_wok_ladle_stand: Handle<WorldAsset>,
    // M91 Wave 4 Frontier Landmark Centerpiece GLBs (3 GLBs — AR7 75/75!)
    pub glb_m91_yuelu_academy_stele_arch: Handle<WorldAsset>,
    pub glb_m91_jianmen_cliff_beacon_braziers: Handle<WorldAsset>,
    pub glb_m91_baidi_river_iron_chain_capstan: Handle<WorldAsset>,
    // M92 Seasonal Song Banquet Tournament Hero GLBs (2 GLBs — AR7 77/77!)
    pub glb_m92_imperial_banquet_judge_dais: Handle<WorldAsset>,
    pub glb_m92_heirloom_spice_treasure_chest: Handle<WorldAsset>,
    // M94 Wave 5A Corridor City Graduation Hero GLBs (3 GLBs — AR7 80/80!)
    pub glb_m94_jingdezhen_dragon_kiln_chimney: Handle<WorldAsset>,
    pub glb_m94_yellow_crane_bronze_bell_tower: Handle<WorldAsset>,
    pub glb_m94_lushan_white_deer_stone_gate: Handle<WorldAsset>,
    // M95 Dynamic Imperial Bounty & Merchant Guild Commission Board Hero GLBs (2 GLBs — AR7 82/82!)
    pub glb_m95_imperial_bounty_notice_board: Handle<WorldAsset>,
    pub glb_m95_guild_commission_scale_desk: Handle<WorldAsset>,
    // M96 Wave 5B Final Graduation Hero GLBs (4 GLBs — AR7 86/86, 18/18 Sculpted Packs, 100.0% 23/23 Empire!)
    pub glb_m96_bianhe_double_sluice_winch: Handle<WorldAsset>,
    pub glb_m96_cangzhou_salt_granary_tower: Handle<WorldAsset>,
    pub glb_m96_luzhou_tea_horse_relay_arch: Handle<WorldAsset>,
    pub glb_m96_zigong_zhuotong_salt_derrick: Handle<WorldAsset>,
    // M39 Northern Song Indoor & Outdoor Calligraphic Signage (`匾额 / 酒旗 / 楹联 / 水牌 / 中堂立轴`)
    pub m39_signage: [Handle<Image>; 14],
    // Single-primitive meshes for GPU-instanced 1,600+ crowd citizens
    pub mesh_song_robe: Handle<Mesh>,
    pub mesh_song_head: Handle<Mesh>,
    // Curated classical textured CC0/original GLBs (`rust/assets/pbr/props/`)
    pub prop_market_crates: Handle<WorldAsset>,
    pub prop_stoneware: Handle<WorldAsset>,
    pub prop_marsh_rug: Handle<WorldAsset>,
    pub prop_river_print: Handle<WorldAsset>,
    props_from_server: [bool; 4],
}

mod loading;
pub(crate) mod pbr_fallback;

/// The geometry survey reads scene zero of the same assets as the
/// streamed settlement. Keep the local stem and root together here.
pub(crate) fn lake_asset(kind: jianghu_world::linan::fittings::Fixture) -> &'static str {
    use jianghu_world::linan::fittings::Fixture::*;
    match kind {
        NightStall => "models/m39_gastronomy/song_night_market_stall.glb",
        Parasols => "models/m47_couture/song_westlake_parasol_stand.glb",
        Roaster => "models/m48_ontology/song_tea_roasting_pan.glb",
        Pavilion => "models/m54_mountains/cliff_rest_pavilion.glb",
        TeaBooth => "models/m82_song_festivals/m82_diancha_tea_contest_stall.glb",
        JudgingTable => "models/m84_interactive_festivals/m84_diancha_whisk_table.glb",
        Pagoda => "models/m69_wave1/m69_leifeng_pagoda.glb",
        Lion => "models/m44_refinement/song_stone_lion_pedestal.glb",
        Lantern => "models/m44_refinement/song_street_archway_lantern.glb",
        Incense => "models/m44_refinement/song_gilded_incense_brazier.glb",
        Crates => "pbr/props/market-crates.glb",
    }
}

impl ProceduralTextures {
    pub fn build(
        asset_server: &AssetServer,
        images: &mut Assets<Image>,
        offscreen: bool,
    ) -> (Self, Result<(), String>) {
        use jianghu_world::linan::fittings::Fixture;
        let asset_root = active_asset_root();
        let mut inventory = PbrStartupInventory::default();
        let models = loading::Models::new(asset_server, offscreen);
        let site = |kind| models.load(GltfAssetLabel::Scene(0).from_asset(lake_asset(kind)));
        let glb = |name: &str| {
            models.load(GltfAssetLabel::Scene(0).from_asset(format!("models/{name}.glb")))
        };
        let load_prop_glb =
            |name: &str, inventory: &mut PbrStartupInventory| -> (Handle<WorldAsset>, bool) {
                match resolve_pbr_asset_path(&asset_root, &format!("props/{name}.glb")) {
                    PbrDiskResolution::NativeDisk(rel) => {
                        inventory.disk_files += 1;
                        (models.load(GltfAssetLabel::Scene(0).from_asset(rel)), true)
                    }
                    PbrDiskResolution::PortableDropIn(rel) => {
                        inventory.portable_files += 1;
                        (models.load(GltfAssetLabel::Scene(0).from_asset(rel)), true)
                    }
                    PbrDiskResolution::Missing => {
                        inventory.procedural_fallbacks += 1;
                        (
                            pbr_fallback::synthesize_fallback_prop_world(name, asset_server),
                            false,
                        )
                    }
                }
            };
        let (water_normal, water_normal_from_server) =
            match resolve_pbr_asset_path(&asset_root, "water-nor_gl.ktx2") {
                PbrDiskResolution::NativeDisk(rel) => {
                    inventory.disk_files += 1;
                    (
                        load_ktx2(asset_server, rel, false, ImageAddressMode::Repeat),
                        true,
                    )
                }
                PbrDiskResolution::PortableDropIn(rel) => {
                    inventory.portable_files += 1;
                    (
                        load_ktx2(asset_server, rel, false, ImageAddressMode::Repeat),
                        true,
                    )
                }
                PbrDiskResolution::Missing => {
                    inventory.procedural_fallbacks += 1;
                    (
                        images.add(pbr_fallback::synthesize_water_normal_image()),
                        false,
                    )
                }
            };
        let grass = PbrTriple::load(
            asset_server,
            images,
            &asset_root,
            &mut inventory,
            "grass_ground",
            "Diffuse",
        );
        let pasture = PbrTriple::load(
            asset_server,
            images,
            &asset_root,
            &mut inventory,
            "regional-pasture",
            "Diffuse",
        );
        let lawn = PbrTriple::load(
            asset_server,
            images,
            &asset_root,
            &mut inventory,
            "regional-cut-turf",
            "Diffuse",
        );
        let woodland = PbrTriple::load(
            asset_server,
            images,
            &asset_root,
            &mut inventory,
            "woodland211-floor",
            "Diffuse",
        );
        let forest_floor = PbrTriple::load(
            asset_server,
            images,
            &asset_root,
            &mut inventory,
            "forest_floor",
            "Diffuse",
        );
        let forest_litter = PbrTriple::load(
            asset_server,
            images,
            &asset_root,
            &mut inventory,
            "natural-forest-litter",
            "Diffuse",
        );
        let dry_loam = PbrTriple::load(
            asset_server,
            images,
            &asset_root,
            &mut inventory,
            "natural-dry-loam",
            "Diffuse",
        );
        let alluvial_silt = PbrTriple::load(
            asset_server,
            images,
            &asset_root,
            &mut inventory,
            "natural-alluvial-silt",
            "Diffuse",
        );
        let field_loam = PbrTriple::load(
            asset_server,
            images,
            &asset_root,
            &mut inventory,
            "field-loam",
            "Diffuse",
        );
        let garden_mulch = PbrTriple::load(
            asset_server,
            images,
            &asset_root,
            &mut inventory,
            "garden-mulch",
            "Diffuse",
        );
        let dirt = PbrTriple::load(
            asset_server,
            images,
            &asset_root,
            &mut inventory,
            "brown_mud_dry",
            "Diffuse",
        );
        let gravel = PbrTriple::load(
            asset_server,
            images,
            &asset_root,
            &mut inventory,
            "sandy_gravel",
            "Diffuse",
        );
        let cliff_strata = PbrTriple::load(
            asset_server,
            images,
            &asset_root,
            &mut inventory,
            "song_cliff_strata",
            "Diffuse",
        );
        let fortress_ashlar = PbrTriple::load(
            asset_server,
            images,
            &asset_root,
            &mut inventory,
            "exterior_wall_cladding_02",
            "Diffuse",
        );
        let running_bond_stone = PbrTriple::load(
            asset_server,
            images,
            &asset_root,
            &mut inventory,
            "mill-running-bond",
            "Diffuse",
        );
        let quarry_tile = PbrTriple::load(
            asset_server,
            images,
            &asset_root,
            &mut inventory,
            "kitchen129-quarry",
            "Diffuse",
        );
        let terrazzo_marble = PbrTriple::load(
            asset_server,
            images,
            &asset_root,
            &mut inventory,
            "terrazzo_tiles",
            "Diffuse",
        );
        let celadon_glaze = PbrTriple::load(
            asset_server,
            images,
            &asset_root,
            &mut inventory,
            "song_celadon_glaze",
            "Diffuse",
        );
        let flagstone = PbrTriple::load(
            asset_server,
            images,
            &asset_root,
            &mut inventory,
            "tower-dressed-stone",
            "Diffuse",
        );
        let park_setts = PbrTriple::load(
            asset_server,
            images,
            &asset_root,
            &mut inventory,
            "park-setts",
            "Diffuse",
        );
        let yard_drain_stone = PbrTriple::load(
            asset_server,
            images,
            &asset_root,
            &mut inventory,
            "yard-drain-stone",
            "Diffuse",
        );
        let clay_setts = PbrTriple::load(
            asset_server,
            images,
            &asset_root,
            &mut inventory,
            "corner-clay-setts",
            "Diffuse",
        );
        let slate_yard = PbrTriple::load(
            asset_server,
            images,
            &asset_root,
            &mut inventory,
            "yard-graded-stone",
            "Diffuse",
        );
        let limestone = PbrTriple::load(
            asset_server,
            images,
            &asset_root,
            &mut inventory,
            "residential-limestone",
            "Diffuse",
        );
        let wood_floor = PbrTriple::load(
            asset_server,
            images,
            &asset_root,
            &mut inventory,
            "wood_floor",
            "Diffuse",
        );
        let weathered_plank = PbrTriple::load(
            asset_server,
            images,
            &asset_root,
            &mut inventory,
            "weathered_plank_siding",
            "Diffuse",
        );
        let oak_plank = PbrTriple::load(
            asset_server,
            images,
            &asset_root,
            &mut inventory,
            "upper-strip-oak",
            "Diffuse",
        );
        let reading_oak = PbrTriple::load(
            asset_server,
            images,
            &asset_root,
            &mut inventory,
            "library138-reading-oak",
            "Diffuse",
        );
        let grand_parquet = PbrTriple::load(
            asset_server,
            images,
            &asset_root,
            &mut inventory,
            "cinema150-block-parquet",
            "Diffuse",
        );
        let inlaid_parquet = PbrTriple::load(
            asset_server,
            images,
            &asset_root,
            &mut inventory,
            "living128-parquet",
            "Diffuse",
        );
        let plaster_wall = PbrTriple::load(
            asset_server,
            images,
            &asset_root,
            &mut inventory,
            "auditorium-plaster",
            "Diffuse",
        );
        let limewash = PbrTriple::load(
            asset_server,
            images,
            &asset_root,
            &mut inventory,
            "upper-limewash",
            "Diffuse",
        );
        let roof_tile = PbrTriple::load(
            asset_server,
            images,
            &asset_root,
            &mut inventory,
            "roof_tiles",
            "Diffuse",
        );
        let roof_slate = PbrTriple::load(
            asset_server,
            images,
            &asset_root,
            &mut inventory,
            "roof_slates_02",
            "Diffuse",
        );
        let red_brick = PbrTriple::load(
            asset_server,
            images,
            &asset_root,
            &mut inventory,
            "red_brick_03",
            "Diffuse",
        );
        let aged_wood = PbrTriple::load(
            asset_server,
            images,
            &asset_root,
            &mut inventory,
            "song_lacquer_timber",
            "Diffuse",
        );
        let deep_bark = PbrTriple::load(
            asset_server,
            images,
            &asset_root,
            &mut inventory,
            "grounded-bark",
            "Diffuse",
        );
        let oak_timber = PbrTriple::load(
            asset_server,
            images,
            &asset_root,
            &mut inventory,
            "door-timber",
            "Diffuse",
        );
        let door_timber = oak_timber.clone();
        let linen_fabric = PbrTriple::load(
            asset_server,
            images,
            &asset_root,
            &mut inventory,
            "person-everyday-knit",
            "Diffuse",
        );
        let woven_twill = PbrTriple::load(
            asset_server,
            images,
            &asset_root,
            &mut inventory,
            "bank-tobacco-twill",
            "Diffuse",
        );
        let leather = PbrTriple::load(
            asset_server,
            images,
            &asset_root,
            &mut inventory,
            "person-boot-leather",
            "Diffuse",
        );
        let bare_steel = PbrTriple::load(
            asset_server,
            images,
            &asset_root,
            &mut inventory,
            "song_forged_steel",
            "Diffuse",
        );
        let brass = PbrTriple::load(
            asset_server,
            images,
            &asset_root,
            &mut inventory,
            "song_verdigris_bronze",
            "Diffuse",
        );
        let weathered_plaster = PbrTriple::load(
            asset_server,
            images,
            &asset_root,
            &mut inventory,
            "song_weathered_plaster",
            "Diffuse",
        );
        let mossy_flagstone = PbrTriple::load(
            asset_server,
            images,
            &asset_root,
            &mut inventory,
            "song_mossy_flagstone",
            "Diffuse",
        );
        let kawara_tile = PbrTriple::load(
            asset_server,
            images,
            &asset_root,
            &mut inventory,
            "song_kawara_tile",
            "Diffuse",
        );
        let brocade_parasol = PbrTriple::load(
            asset_server,
            images,
            &asset_root,
            &mut inventory,
            "song_brocade_parasol",
            "Diffuse",
        );
        let char_song_brocade = PbrTriple::load(
            asset_server,
            images,
            &asset_root,
            &mut inventory,
            "char_song_brocade",
            "Diffuse",
        );
        let char_shanwen_armor = PbrTriple::load(
            asset_server,
            images,
            &asset_root,
            &mut inventory,
            "char_shanwen_armor",
            "Diffuse",
        );
        let char_worn_leather = PbrTriple::load(
            asset_server,
            images,
            &asset_root,
            &mut inventory,
            "char_worn_leather",
            "Diffuse",
        );
        let creature_fur_scales = PbrTriple::load(
            asset_server,
            images,
            &asset_root,
            &mut inventory,
            "creature_fur_scales",
            "Diffuse",
        );
        let cinema_flagstone = PbrTriple::load(
            asset_server,
            images,
            &asset_root,
            &mut inventory,
            "song-cinema-flagstone",
            "Diffuse",
        );
        let cinema_courtyard = PbrTriple::load(
            asset_server,
            images,
            &asset_root,
            &mut inventory,
            "song-cinema-courtyard",
            "Diffuse",
        );
        let cinema_ashlar_wall = PbrTriple::load(
            asset_server,
            images,
            &asset_root,
            &mut inventory,
            "song-cinema-ashlar-wall",
            "Diffuse",
        );
        let cinema_cliff_granite = PbrTriple::load(
            asset_server,
            images,
            &asset_root,
            &mut inventory,
            "song-cinema-cliff-granite",
            "Diffuse",
        );
        let cinema_glazed_tile = PbrTriple::load(
            asset_server,
            images,
            &asset_root,
            &mut inventory,
            "song-cinema-glazed-tile",
            "Diffuse",
        );
        let cinema_harbor_timber = PbrTriple::load(
            asset_server,
            images,
            &asset_root,
            &mut inventory,
            "song-cinema-harbor-timber",
            "Diffuse",
        );
        let oak_bark_pbr = PbrTriple::load_custom(
            asset_server,
            images,
            &asset_root,
            &mut inventory,
            "oak-bark",
            "oak-normal",
            "oak-arm",
            ImageAddressMode::Repeat,
        );
        let birch_bark_pbr = PbrTriple::load_custom(
            asset_server,
            images,
            &asset_root,
            &mut inventory,
            "birch-bark",
            "birch-normal",
            "birch-arm",
            ImageAddressMode::Repeat,
        );
        let oak_spray = PbrTriple::load_clamped(
            asset_server,
            images,
            &asset_root,
            &mut inventory,
            "oak-spray",
            "",
        );
        let birch_spray = PbrTriple::load_clamped(
            asset_server,
            images,
            &asset_root,
            &mut inventory,
            "birch-spray",
            "",
        );
        let woodland_bough = PbrTriple::load_clamped(
            asset_server,
            images,
            &asset_root,
            &mut inventory,
            "woodland-bough",
            "Diffuse",
        );
        let prairie_understory = PbrTriple::load_clamped(
            asset_server,
            images,
            &asset_root,
            &mut inventory,
            "prairie-understory",
            "Diffuse",
        );
        let curb_dirt_a = PbrTriple::load_clamped(
            asset_server,
            images,
            &asset_root,
            &mut inventory,
            "curb-gutter-dirt-01",
            "Diffuse",
        );
        let curb_dirt_b = PbrTriple::load_clamped(
            asset_server,
            images,
            &asset_root,
            &mut inventory,
            "curb-gutter-dirt-02",
            "Diffuse",
        );
        let leaf_scatter_a = PbrTriple::load_clamped(
            asset_server,
            images,
            &asset_root,
            &mut inventory,
            "leaf-scatter-01",
            "Diffuse",
        );
        let leaf_scatter_b = PbrTriple::load_clamped(
            asset_server,
            images,
            &asset_root,
            &mut inventory,
            "leaf-scatter-02",
            "Diffuse",
        );
        let plinth_moss_a = PbrTriple::load_clamped(
            asset_server,
            images,
            &asset_root,
            &mut inventory,
            "plinth-moss-01",
            "Diffuse",
        );
        let plinth_damp_a = PbrTriple::load_clamped(
            asset_server,
            images,
            &asset_root,
            &mut inventory,
            "plinth-damp-01",
            "Diffuse",
        );
        let mud_track_a = PbrTriple::load_clamped(
            asset_server,
            images,
            &asset_root,
            &mut inventory,
            "mud-track-01",
            "Diffuse",
        );
        let puddle_a = PbrTriple::load_clamped(
            asset_server,
            images,
            &asset_root,
            &mut inventory,
            "puddle-01",
            "Diffuse",
        );
        let (botaniq_grass_blades_albedo, grass_alb_srv) = load_botaniq_card_png(
            asset_server,
            images,
            &asset_root,
            &mut inventory,
            "botaniq_grass_blades_albedo.png",
            true,
            false,
        );
        let (botaniq_grass_blades_normal, grass_nrm_srv) = load_botaniq_card_png(
            asset_server,
            images,
            &asset_root,
            &mut inventory,
            "botaniq_grass_blades_normal.png",
            false,
            false,
        );
        let (botaniq_wildflower_spray_albedo, wf_alb_srv) = load_botaniq_card_png(
            asset_server,
            images,
            &asset_root,
            &mut inventory,
            "botaniq_wildflower_spray_albedo.png",
            true,
            true,
        );
        let (botaniq_wildflower_spray_normal, wf_nrm_srv) = load_botaniq_card_png(
            asset_server,
            images,
            &asset_root,
            &mut inventory,
            "botaniq_wildflower_spray_normal.png",
            false,
            true,
        );
        let botaniq_cards_from_server = [grass_alb_srv, grass_nrm_srv, wf_alb_srv, wf_nrm_srv];
        let (prop_market_crates, prop_crates_srv) = load_prop_glb("market-crates", &mut inventory);
        let (prop_stoneware, prop_stoneware_srv) =
            load_prop_glb("gallery-stoneware", &mut inventory);
        let (prop_marsh_rug, prop_rug_srv) = load_prop_glb("marsh-rug", &mut inventory);
        let (prop_river_print, prop_print_srv) = load_prop_glb("river-print", &mut inventory);
        let props_from_server = [
            prop_crates_srv,
            prop_stoneware_srv,
            prop_rug_srv,
            prop_print_srv,
        ];
        println!(
            "[jianghu_pbr] root={} disk_files={} portable_files={} procedural_fallbacks={} unavailable={}",
            asset_root.display(),
            inventory.disk_files,
            inventory.portable_files,
            inventory.procedural_fallbacks,
            inventory.unavailable,
        );
        let textures = Self {
            grass,
            pasture,
            lawn,
            woodland,
            forest_floor,
            forest_litter,
            dry_loam,
            alluvial_silt,
            field_loam,
            garden_mulch,
            dirt,
            gravel,
            cliff_strata,
            fortress_ashlar,
            running_bond_stone,
            quarry_tile,
            terrazzo_marble,
            celadon_glaze,
            flagstone,
            park_setts,
            yard_drain_stone,
            clay_setts,
            slate_yard,
            limestone,
            wood_floor,
            weathered_plank,
            oak_plank,
            reading_oak,
            grand_parquet,
            inlaid_parquet,
            plaster_wall,
            limewash,
            roof_tile,
            roof_slate,
            red_brick,
            aged_wood,
            deep_bark,
            oak_timber,
            door_timber,
            linen_fabric,
            woven_twill,
            leather,
            bare_steel,
            brass,
            weathered_plaster,
            mossy_flagstone,
            kawara_tile,
            brocade_parasol,
            char_song_brocade,
            char_shanwen_armor,
            char_worn_leather,
            creature_fur_scales,
            cinema_flagstone,
            cinema_courtyard,
            cinema_ashlar_wall,
            cinema_cliff_granite,
            cinema_glazed_tile,
            cinema_harbor_timber,
            oak_bark_pbr,
            birch_bark_pbr,
            oak_spray,
            birch_spray,
            woodland_bough,
            prairie_understory,
            curb_dirt_a,
            curb_dirt_b,
            leaf_scatter_a,
            leaf_scatter_b,
            plinth_moss_a,
            plinth_damp_a,
            mud_track_a,
            puddle_a,
            water_normal,
            water_normal_from_server,
            pbr_inventory: inventory,
            celadon_tile: images.add(make_tiled(PROC_TEX_CELADON_TILE_SIZE, celadon_tile_px)),
            lattice_window: images.add(make_clamped(PROC_TEX_LATTICE_WINDOW_SIZE, lattice_px)),
            ink_screen: images.add(make_clamped(PROC_TEX_INK_SCREEN_SIZE, ink_screen_px)),
            lantern_paper: images.add(make_clamped(PROC_TEX_LANTERN_PAPER_SIZE, lantern_paper_px)),
            foliage_leaf: images.add(make_tiled(PROC_TEX_FOLIAGE_LEAF_SIZE, foliage_px)),
            decal_wine: images.add(make_clamped(PROC_TEX_DECAL_SIZE, decal_wine_px)),
            decal_scorch: images.add(make_clamped(PROC_TEX_DECAL_SIZE, decal_scorch_px)),
            decal_frost: images.add(make_clamped(PROC_TEX_DECAL_SIZE, decal_frost_px)),
            decal_ink: images.add(make_clamped(PROC_TEX_DECAL_SIZE, decal_ink_px)),
            decal_thunder: images.add(make_clamped(PROC_TEX_DECAL_SIZE, decal_thunder_px)),
            decal_snare: images.add(make_clamped(PROC_TEX_DECAL_SIZE, decal_snare_px)),
            decal_dust: images.add(make_clamped(PROC_TEX_DECAL_SIZE, decal_dust_px)),
            decal_molten_crack: images
                .add(make_clamped(PROC_TEX_DECAL_SIZE, decal_molten_crack_px)),
            plaza_medallion: images.add(make_clamped(
                PROC_TEX_PLAZA_MEDALLION_SIZE,
                plaza_medallion_px,
            )),
            vfx_bagua_array: images.add(make_clamped(PROC_TEX_VFX_BAGUA_SIZE, vfx_bagua_array_px)),
            vfx_flame_plume: images.add(make_clamped(PROC_TEX_VFX_SPRITE_SIZE, vfx_flame_plume_px)),
            vfx_smoke_wisp: images.add(make_clamped(PROC_TEX_VFX_SPRITE_SIZE, vfx_smoke_wisp_px)),
            vfx_spark_streak: images
                .add(make_clamped(PROC_TEX_VFX_SPARK_SIZE, vfx_spark_streak_px)),
            vfx_frost_shard: images.add(make_clamped(PROC_TEX_VFX_SPRITE_SIZE, vfx_frost_shard_px)),
            vfx_aura_flare: images.add(make_clamped(PROC_TEX_VFX_SPRITE_SIZE, vfx_aura_flare_px)),
            glb_wine_jar: glb("song_light/wine_jar"),
            glb_wine_vat: glb("song_light/wine_vat"),
            glb_tea_table: glb("song_light/tea_table"),
            glb_song_lantern: glb("song_light/song_lantern"),
            glb_bronze_ding: glb("song_light/bronze_ding"),
            glb_sampan_boat: glb("song_light/sampan_boat"),
            glb_taihu_rock: glb("song_light/taihu_rock"),
            glb_stone_lantern: glb("song_light/stone_lantern"),
            glb_war_drum: glb("song_light/war_drum"),
            glb_apothecary_cabinet: glb("song_light/apothecary_cabinet"),
            glb_gourd_douli: glb("song_light/gourd_douli"),
            glb_linan_douli: glb("m38_chars/linan_douli"),
            glb_stone_paifang: glb("stone_paifang"),
            glb_hongqiao_bridge: glb("song_light/hongqiao_bridge"),
            glb_grain_barge: glb("song_light/grain_barge"),
            glb_promenade_lamp: glb("song_light/promenade_lamp"),
            glb_oxcart: glb("song_light/oxcart"),
            glb_song_hero_coat: glb("song_light/song_hero_coat"),
            glb_rig_humanoid_song: glb("rig_humanoid_song"),
            rig_humanoid_anims: std::array::from_fn(|i| {
                asset_server
                    .load(GltfAssetLabel::Animation(i).from_asset("models/rig_humanoid_song.glb"))
            }),
            glb_sika_deer: glb("sika_deer"),
            glb_mountain_wolf: glb("mountain_wolf"),
            glb_wild_boar: glb("song_light/wild_boar"),
            glb_imperial_throne: glb("imperial_throne"),
            glb_scroll_bookshelf: glb("scroll_bookshelf"),
            glb_stone_stupa_brazier: glb("stone_stupa_brazier"),
            glb_siege_ballista: glb("siege_ballista"),
            glb_alchemy_furnace: glb("alchemy_furnace"),
            glb_banquet_table: glb("carved_banquet_table"),
            glb_guqin_stand: glb("guqin_stand"),
            glb_hanging_bell: glb("hanging_bell_stand"),
            glb_stone_guardian_lion: glb("stone_guardian_lion"),
            glb_market_parasol: glb("market_parasol"),
            glb_storyteller_stage: glb("storyteller_stage"),
            glb_fruit_orchard_tree: glb("fruit_orchard_tree"),
            glb_amphora_cluster: glb("amphora_barrel_cluster"),
            glb_catenary_lantern: glb("catenary_lantern_cluster"),
            glb_weapon_jian: glb("weapon_jian"),
            glb_weapon_dadao: glb("weapon_dadao"),
            glb_weapon_qiang: glb("weapon_qiang"),
            glb_weapon_tiegon: glb("weapon_tiegon"),
            glb_weapon_tieshan: glb("weapon_tieshan"),
            glb_weapon_shuangbi: glb("weapon_shuangbi"),
            glb_hero_cuirass: glb("hero_shanwen_cuirass"),
            glb_hero_pauldron_l: glb("hero_pauldron_l"),
            glb_hero_pauldron_r: glb("hero_pauldron_r"),
            glb_hero_tassets: glb("hero_waist_tassets"),
            glb_hero_jade_crown: glb("hero_jade_crown_coiffure"),
            glb_song_warhorse: glb("song_warhorse"),
            glb_mountain_tiger: glb("mountain_tiger"),
            glb_red_crowned_crane: glb("red_crowned_crane"),
            glb_spirit_dragon: glb("spirit_dragon_boss"),
            glb_stone_well: glb("stone_well"),
            glb_water_cistern: glb("water_cistern"),
            glb_oil_press_vat: glb("oil_press_vat"),
            glb_incense_censer: glb("incense_censer"),
            glb_herb_drying_rack: glb("herb_drying_rack"),
            glb_silk_loom: glb("silk_loom"),
            glb_tea_kettle_stove: glb("tea_kettle_stove"),
            glb_horse_hitching_post: glb("horse_hitching_post"),
            glb_jade_display_pedestal: glb("jade_display_pedestal"),
            glb_firewood_stack: glb("firewood_stack"),
            glb_tomb_portal_arch: glb("tomb_portal_arch"),
            glb_tomb_sarcophagus: glb("tomb_sarcophagus"),
            glb_tomb_boss_crest: glb("tomb_boss_crest"),
            glb_m38_hero_xingzhe: glb("m38_chars/song_hero_xingzhe_27j_fit"),
            m38_hero_anims: std::array::from_fn(|i| {
                models.load(
                    GltfAssetLabel::Animation(i)
                        .from_asset("models/m38_chars/song_hero_xingzhe_27j_fit.glb"),
                )
            }),
            m38_companion_runs: std::array::from_fn(|i| {
                models.load(
                    GltfAssetLabel::Animation(i).from_asset("models/m38_chars/companion_runs.glb"),
                )
            }),
            glb_m38_heroine_linwan: glb("m38_chars/song_heroine_linwan_27j_fit"),
            m38_heroine_anims: std::array::from_fn(|i| {
                models.load(
                    GltfAssetLabel::Animation(i)
                        .from_asset("models/m38_chars/song_heroine_linwan_27j_fit.glb"),
                )
            }),
            glb_m38_scholar_su: glb("m38_chars/song_scholar_su_27j_fit"),
            m38_scholar_anims: std::array::from_fn(|i| {
                models.load(
                    GltfAssetLabel::Animation(i)
                        .from_asset("models/m38_chars/song_scholar_su_27j_fit.glb"),
                )
            }),
            glb_m38_merchant_zhang: glb("m38_chars/song_merchant_zhang_27j_fit"),
            m38_merchant_anims: std::array::from_fn(|i| {
                models.load(
                    GltfAssetLabel::Animation(i)
                        .from_asset("models/m38_chars/song_merchant_zhang_27j_fit.glb"),
                )
            }),
            glb_m38_constable_zhan: glb("m38_chars/song_constable_zhan_27j_fit"),
            m38_constable_anims: std::array::from_fn(|i| {
                models.load(
                    GltfAssetLabel::Animation(i)
                        .from_asset("models/m38_chars/song_constable_zhan_27j_fit.glb"),
                )
            }),
            glb_m38_warlord_hu: glb("m38_chars/song_warlord_hu_27j_fit"),
            m38_warlord_anims: std::array::from_fn(|i| {
                models.load(
                    GltfAssetLabel::Animation(i)
                        .from_asset("models/m38_chars/song_warlord_hu_27j_fit.glb"),
                )
            }),
            glb_m39_banquet_feast: glb("m39_gastronomy/song_banquet_feast_set"),
            glb_m39_diancha_tea: glb("m39_gastronomy/song_diancha_tea_set"),
            glb_m39_night_market_stall: site(Fixture::NightStall),
            glb_m39_lacquer_foodbox: glb("m39_gastronomy/song_lacquer_foodbox"),
            glb_m44_wok_hearth: glb("m44_refinement/song_imperial_wok_hearth"),
            glb_m44_viceroy_vault: glb("m44_refinement/song_viceroy_treasure_vault"),
            glb_m44_archway_lantern: site(Fixture::Lantern),
            glb_m44_produce_cart: glb("m44_refinement/song_market_produce_cart"),
            glb_m44_stone_lion: site(Fixture::Lion),
            glb_m44_incense_brazier: site(Fixture::Incense),
            glb_m47_pibo_crest: glb("m47_couture/song_guofeng_pibo_crest"),
            glb_m47_rouge_atelier: glb("m47_couture/song_rouge_incense_atelier"),
            glb_m47_guzheng_stage: glb("m47_couture/song_guzheng_music_stage"),
            glb_m47_parasol_stand: site(Fixture::Parasols),
            glb_m47_silk_banner: glb("m47_couture/song_embroidered_silk_banner"),
            glb_m47_lantern_arch: glb("m47_couture/song_lantern_flower_arch"),
            glb_m48_silk_loom: glb("m48_ontology/song_silk_brocade_loom"),
            glb_m48_dragon_kiln_rack: glb("m48_ontology/song_dragon_kiln_rack"),
            glb_m48_jade_lathe: glb("m48_ontology/song_jade_carving_lathe"),
            glb_m48_tea_roaster: site(Fixture::Roaster),
            glb_m48_herb_cabinet: glb("m48_ontology/song_apothecary_herb_cabinet"),
            glb_m48_dye_vats: glb("m48_ontology/song_lacquer_dye_vats"),
            glb_m54_cliff_pine: glb("m54_mountains/huashan_cliff_pine"),
            glb_m54_iron_chain: glb("m54_mountains/mountain_iron_chain_post"),
            glb_m54_rest_pavilion: site(Fixture::Pavilion),
            glb_m54_sword_stele: glb("m54_mountains/huashan_sword_stele"),
            glb_m54_emei_golden_hall: glb("m54_mountains/emei_golden_summit_hall"),
            glb_m54_incense_pagoda: glb("m54_mountains/mountain_incense_pagoda"),
            glb_m56_fuchuan_junk: glb("m56_maritime/song_fuchuan_junk"),
            glb_m56_stone_pagoda: glb("m56_maritime/quanzhou_stone_pagoda"),
            glb_m56_shibosi_hall: glb("m56_maritime/shibosi_customs_hall"),
            glb_m56_harbor_crane: glb("m56_maritime/harbor_crane_and_cargo"),
            glb_m59_daxiong_hall: glb("m59_shaolin/shaolin_daxiong_hall"),
            glb_m59_pagoda_forest: glb("m59_shaolin/shaolin_pagoda_forest"),
            glb_m59_dharma_cave: glb("m59_shaolin/shaolin_dharma_cave_arch"),
            glb_m59_training_stakes: glb("m59_shaolin/shaolin_training_stakes"),
            glb_m69_leifeng_pagoda: site(Fixture::Pagoda),
            glb_m69_westlake_huafang: glb("m69_wave1/m69_westlake_huafang"),
            glb_m69_santan_lantern: glb("m69_wave1/m69_santan_lantern"),
            glb_m69_jiaozi_bureau: glb("m69_wave1/m69_jiaozi_bureau_hall"),
            glb_m69_mogao_grotto: glb("m69_wave1/m69_mogao_cliff_grotto"),
            glb_m69_silkroad_camel: glb("m69_wave1/m69_silkroad_camel"),
            glb_m70_longmen_buddha_niche: glb("m70_wave2/m70_longmen_buddha_niche"),
            glb_m70_peony_garden_pavilion: glb("m70_wave2/m70_peony_garden_pavilion"),
            glb_m70_yangzhou_24bridge: glb("m70_wave2/m70_yangzhou_24bridge"),
            glb_m70_canal_lock_gate: glb("m70_wave2/m70_canal_lock_gate"),
            glb_m70_yanyun_fortress_gate: glb("m70_wave2/m70_yanyun_fortress_gate"),
            glb_m70_frontier_beacon_tower: glb("m70_wave2/m70_frontier_beacon_tower"),
            glb_m71_guangzhou_guangta: glb("m71_wave3/m71_guangzhou_guangta"),
            glb_m71_fanfang_bazaar_hall: glb("m71_wave3/m71_fanfang_bazaar_hall"),
            glb_m71_arab_dhow_ship: glb("m71_wave3/m71_arab_dhow_ship"),
            glb_m71_taishan_nantianmen: glb("m71_wave3/m71_taishan_nantianmen"),
            glb_m71_taishan_fengshan_altar: glb("m71_wave3/m71_taishan_fengshan_altar"),
            glb_m72_grand_canal_grain_barge: glb("m72_transit/m72_grand_canal_grain_barge"),
            glb_m72_silk_road_camel_caravan: glb("m72_transit/m72_silk_road_camel_caravan"),
            glb_m72_imperial_ox_cart: glb("m72_transit/m72_imperial_ox_cart"),
            glb_m73_botaniq_weeping_willow: glb("m73_botaniq/m73_botaniq_weeping_willow"),
            glb_m73_botaniq_taishan_pine: glb("m73_botaniq/m73_botaniq_taishan_pine"),
            glb_m73_botaniq_lingnan_banyan: glb("m73_botaniq/m73_botaniq_lingnan_banyan"),
            glb_m73_botaniq_bamboo_grove: glb("m73_botaniq/m73_botaniq_bamboo_grove"),
            glb_m73_botaniq_peony_shrub: glb("m73_botaniq/m73_botaniq_peony_shrub"),
            glb_m73_botaniq_lotus_reed_cluster: glb("m73_botaniq/m73_botaniq_lotus_reed_cluster"),
            glb_m120_song_maple: glb("m120_botaniq/song_maple_tree"),
            glb_m120_golden_ginkgo: glb("m120_botaniq/golden_ginkgo_tree"),
            glb_m120_peach_blossom: glb("m120_botaniq/peach_blossom_tree"),
            glb_m120_camellia_shrub: glb("m120_botaniq/camellia_tea_shrub"),
            glb_m120_woodland_fern: glb("m120_botaniq/woodland_fern_azalea"),
            glb_m120_wildflower_sedge: glb("m120_botaniq/wildflower_sedge_cluster"),
            botaniq_grass_blades_albedo,
            botaniq_grass_blades_normal,
            botaniq_wildflower_spray_albedo,
            botaniq_wildflower_spray_normal,
            botaniq_cards_from_server,
            glb_m76_celestial_jade_dragon: glb("m76_celestial_wildlife/m76_celestial_jade_dragon"),
            glb_m76_jiangnan_white_crane: glb("m76_celestial_wildlife/m76_jiangnan_white_crane"),
            glb_m76_pond_koi_carp: glb("m76_celestial_wildlife/m76_pond_koi_carp"),
            glb_m77_tianxia_earth_dragon: glb("m77_wuxia_lotus/m77_tianxia_earth_dragon"),
            glb_m77_beidou_mythic_guardian: glb("m77_wuxia_lotus/m77_beidou_mythic_guardian"),
            glb_m77_floating_lotus_bloom: glb("m77_wuxia_lotus/m77_floating_lotus_bloom"),
            glb_m79_golden_buddha_bell: glb("m79_wuxia_wave2/m79_golden_buddha_bell"),
            glb_m79_frost_crystal_lotus: glb("m79_wuxia_wave2/m79_frost_crystal_lotus"),
            glb_m79_jade_flying_sword: glb("m79_wuxia_wave2/m79_jade_flying_sword"),
            glb_m80_xiongba_sanfen_sphere: glb("m80_boss_legends/m80_xiongba_sanfen_sphere"),
            glb_m80_perilous_kanji_seal: glb("m80_boss_legends/m80_perilous_kanji_seal"),
            glb_m80_boss_legend_crown_aura: glb("m80_boss_legends/m80_boss_legend_crown_aura"),
            glb_m81_song_dragon_pillar: glb("m81_boss_lairs/m81_song_dragon_pillar"),
            glb_m81_iron_war_brazier: glb("m81_boss_lairs/m81_iron_war_brazier"),
            glb_m81_lair_war_banner: glb("m81_boss_lairs/m81_lair_war_banner"),
            glb_m82_song_river_lotus_lantern: glb(
                "m82_song_festivals/m82_song_river_lotus_lantern",
            ),
            glb_m82_festival_lantern_boat: glb("m82_song_festivals/m82_festival_lantern_boat"),
            glb_m82_diancha_tea_contest_stall: site(Fixture::TeaBooth),
            glb_m83_timber_war_balcony: glb("m83_citadel_raid/m83_timber_war_balcony"),
            glb_m83_imperial_set_vault_chest: glb("m83_citadel_raid/m83_imperial_set_vault_chest"),
            glb_m83_iron_pagoda_boss_statue: glb("m83_citadel_raid/m83_iron_pagoda_boss_statue"),
            glb_m84_imperial_wishing_lantern: glb(
                "m84_interactive_festivals/m84_imperial_wishing_lantern",
            ),
            glb_m84_diancha_whisk_table: site(Fixture::JudgingTable),
            linan_boarding_arch: glb("song_light/linan_pier"),
            glb_m84_lantern_pier_boarding_arch: glb(
                "m84_interactive_festivals/m84_lantern_pier_boarding_arch",
            ),
            glb_hero_lantern: glb("m85_song_hand_props/m85_silk_lotus_hand_lantern_fit"),
            glb_m85_hand_props: [
                glb("m85_song_hand_props/m85_bamboo_tea_whisk"),
                glb("m85_song_hand_props/m85_silk_lotus_hand_lantern"),
                glb("m85_song_hand_props/m85_folding_silk_fan"),
                glb("m85_song_hand_props/m85_calligraphy_scroll_brush"),
                glb("m85_song_hand_props/m85_song_iron_wok_cleaver"),
                glb("m85_song_hand_props/m85_lacquer_wine_gourd"),
                glb("m85_song_hand_props/m85_oiled_paper_umbrella"),
                glb("m85_song_hand_props/m85_song_pipa_lute"),
            ],
            glb_m87_bronze_incense_censer: glb("m87_gi_fixtures/m87_bronze_incense_censer"),
            glb_m87_palace_floor_brazier: glb("m87_gi_fixtures/m87_palace_floor_brazier"),
            glb_m88_bronze_mirror_stand: glb("m88_tomb_puzzle/m88_song_bronze_mirror_stand"),
            glb_m88_jade_sun_seal_pedestal: glb("m88_tomb_puzzle/m88_jade_sun_seal_pedestal"),
            glb_m89_guqin_zither_prop: glb("m89_companion_relics/m89_guqin_zither_prop"),
            glb_m89_iron_chain_hook_weapon: glb("m89_companion_relics/m89_iron_chain_hook_weapon"),
            glb_m90_celadon_banquet_tureen: glb(
                "m90_culinary_mastery/m90_song_celadon_banquet_tureen",
            ),
            glb_m90_bronze_wok_ladle_stand: glb("m90_culinary_mastery/m90_bronze_wok_ladle_stand"),
            glb_m91_yuelu_academy_stele_arch: glb(
                "m91_wave4_frontiers/m91_yuelu_academy_stele_arch",
            ),
            glb_m91_jianmen_cliff_beacon_braziers: glb(
                "m91_wave4_frontiers/m91_jianmen_cliff_beacon_braziers",
            ),
            glb_m91_baidi_river_iron_chain_capstan: glb(
                "m91_wave4_frontiers/m91_baidi_river_iron_chain_capstan",
            ),
            glb_m92_imperial_banquet_judge_dais: glb(
                "m92_banquet_tournament/m92_imperial_banquet_judge_dais",
            ),
            glb_m92_heirloom_spice_treasure_chest: glb(
                "m92_banquet_tournament/m92_heirloom_spice_treasure_chest",
            ),
            glb_m94_jingdezhen_dragon_kiln_chimney: glb(
                "m94_wave5a_cities/m94_jingdezhen_dragon_kiln_chimney",
            ),
            glb_m94_yellow_crane_bronze_bell_tower: glb(
                "m94_wave5a_cities/m94_yellow_crane_bronze_bell_tower",
            ),
            glb_m94_lushan_white_deer_stone_gate: glb(
                "m94_wave5a_cities/m94_lushan_white_deer_stone_gate",
            ),
            glb_m95_imperial_bounty_notice_board: glb(
                "m95_bounty_board/m95_imperial_bounty_notice_board",
            ),
            glb_m95_guild_commission_scale_desk: glb(
                "m95_bounty_board/m95_guild_commission_scale_desk",
            ),
            glb_m96_bianhe_double_sluice_winch: glb(
                "m96_wave5b_empire/m96_bianhe_double_sluice_winch",
            ),
            glb_m96_cangzhou_salt_granary_tower: glb(
                "m96_wave5b_empire/m96_cangzhou_salt_granary_tower",
            ),
            glb_m96_luzhou_tea_horse_relay_arch: glb(
                "m96_wave5b_empire/m96_luzhou_tea_horse_relay_arch",
            ),
            glb_m96_zigong_zhuotong_salt_derrick: glb(
                "m96_wave5b_empire/m96_zigong_zhuotong_salt_derrick",
            ),
            m39_signage: [
                asset_server.load("textures/m39_signage/plaque_qinghe_winehouse.png"),
                asset_server.load("textures/m39_signage/plaque_jianzhan_teahouse.png"),
                asset_server.load("textures/m39_signage/plaque_huichuntang.png"),
                asset_server.load("textures/m39_signage/plaque_smithy.png"),
                asset_server.load("textures/m39_signage/plaque_qixia_academy.png"),
                asset_server.load("textures/m39_signage/plaque_night_market.png"),
                asset_server.load("textures/m39_signage/banner_chuibing.png"),
                asset_server.load("textures/m39_signage/banner_wine_flag.png"),
                asset_server.load("textures/m39_signage/banner_diancha.png"),
                asset_server.load("textures/m39_signage/banner_ice_drinks.png"),
                asset_server.load("textures/m39_signage/couplet_winehouse_l.png"),
                asset_server.load("textures/m39_signage/couplet_winehouse_r.png"),
                asset_server.load("textures/m39_signage/indoor_tavern_menu_board.png"),
                asset_server.load("textures/m39_signage/indoor_scholar_scroll.png"),
            ],
            mesh_song_robe: models.load(
                GltfAssetLabel::Primitive {
                    mesh: 0,
                    primitive: 0,
                }
                .from_asset("models/song_light/song_robe_male.glb"),
            ),
            mesh_song_head: models.load(
                GltfAssetLabel::Primitive {
                    mesh: 0,
                    primitive: 0,
                }
                .from_asset("models/song_light/song_head.glb"),
            ),
            prop_market_crates,
            prop_stoneware,
            prop_marsh_rug,
            prop_river_print,
            props_from_server,
        };
        (textures, models.finish())
    }

    pub fn all_critical_loaded(&self, asset_server: &AssetServer) -> bool {
        // M51: Verify EVERY PbrTriple (diffuse + normal + ARM channels) so frame-0 capture NEVER
        // exhibits gray untextured meshes (e.g. oak_timber/weathered_plank/plaster_wall/flagstone)!
        let triples = [
            &self.grass,
            &self.pasture,
            &self.lawn,
            &self.woodland,
            &self.forest_floor,
            &self.forest_litter,
            &self.dry_loam,
            &self.alluvial_silt,
            &self.field_loam,
            &self.garden_mulch,
            &self.dirt,
            &self.gravel,
            &self.cliff_strata,
            &self.fortress_ashlar,
            &self.running_bond_stone,
            &self.quarry_tile,
            &self.terrazzo_marble,
            &self.celadon_glaze,
            &self.flagstone,
            &self.park_setts,
            &self.yard_drain_stone,
            &self.clay_setts,
            &self.slate_yard,
            &self.limestone,
            &self.wood_floor,
            &self.weathered_plank,
            &self.oak_plank,
            &self.reading_oak,
            &self.grand_parquet,
            &self.inlaid_parquet,
            &self.plaster_wall,
            &self.limewash,
            &self.roof_tile,
            &self.roof_slate,
            &self.red_brick,
            &self.aged_wood,
            &self.deep_bark,
            &self.oak_timber,
            &self.door_timber,
            &self.linen_fabric,
            &self.woven_twill,
            &self.leather,
            &self.bare_steel,
            &self.brass,
            &self.weathered_plaster,
            &self.mossy_flagstone,
            &self.kawara_tile,
            &self.brocade_parasol,
            &self.char_song_brocade,
            &self.char_shanwen_armor,
            &self.char_worn_leather,
            &self.creature_fur_scales,
            &self.cinema_flagstone,
            &self.cinema_courtyard,
            &self.cinema_ashlar_wall,
            &self.cinema_cliff_granite,
            &self.cinema_glazed_tile,
            &self.cinema_harbor_timber,
            &self.oak_bark_pbr,
            &self.birch_bark_pbr,
            &self.oak_spray,
            &self.birch_spray,
            &self.woodland_bough,
            &self.prairie_understory,
            &self.curb_dirt_a,
            &self.curb_dirt_b,
            &self.leaf_scatter_a,
            &self.leaf_scatter_b,
            &self.plinth_moss_a,
            &self.plinth_damp_a,
            &self.mud_track_a,
            &self.puddle_a,
        ];
        if triples.iter().any(|t| !t.is_loaded(asset_server))
            || (self.water_normal_from_server
                && !asset_server.is_loaded_with_dependencies(self.water_normal.id()))
            || self
                .m39_signage
                .iter()
                .any(|h| !asset_server.is_loaded_with_dependencies(h.id()))
        {
            return false;
        }
        if !asset_server.is_loaded_with_dependencies(self.mesh_song_robe.id())
            || !asset_server.is_loaded_with_dependencies(self.mesh_song_head.id())
        {
            return false;
        }
        let scenes = [
            &self.glb_wine_jar,
            &self.glb_wine_vat,
            &self.glb_tea_table,
            &self.glb_song_lantern,
            &self.glb_bronze_ding,
            &self.glb_sampan_boat,
            &self.glb_taihu_rock,
            &self.glb_stone_lantern,
            &self.glb_war_drum,
            &self.glb_apothecary_cabinet,
            &self.glb_gourd_douli,
            &self.glb_linan_douli,
            &self.glb_stone_paifang,
            &self.glb_hongqiao_bridge,
            &self.glb_grain_barge,
            &self.glb_promenade_lamp,
            &self.glb_oxcart,
            &self.glb_song_hero_coat,
            &self.glb_rig_humanoid_song,
            &self.glb_sika_deer,
            &self.glb_mountain_wolf,
            &self.glb_wild_boar,
            &self.glb_imperial_throne,
            &self.glb_scroll_bookshelf,
            &self.glb_stone_stupa_brazier,
            &self.glb_siege_ballista,
            &self.glb_alchemy_furnace,
            &self.glb_banquet_table,
            &self.glb_guqin_stand,
            &self.glb_hanging_bell,
            &self.glb_stone_guardian_lion,
            &self.glb_market_parasol,
            &self.glb_storyteller_stage,
            &self.glb_fruit_orchard_tree,
            &self.glb_amphora_cluster,
            &self.glb_catenary_lantern,
            &self.glb_weapon_jian,
            &self.glb_weapon_dadao,
            &self.glb_weapon_qiang,
            &self.glb_weapon_tiegon,
            &self.glb_weapon_tieshan,
            &self.glb_weapon_shuangbi,
            &self.glb_hero_cuirass,
            &self.glb_hero_pauldron_l,
            &self.glb_hero_pauldron_r,
            &self.glb_hero_tassets,
            &self.glb_hero_jade_crown,
            &self.glb_song_warhorse,
            &self.glb_mountain_tiger,
            &self.glb_red_crowned_crane,
            &self.glb_spirit_dragon,
            &self.glb_stone_well,
            &self.glb_water_cistern,
            &self.glb_oil_press_vat,
            &self.glb_incense_censer,
            &self.glb_herb_drying_rack,
            &self.glb_silk_loom,
            &self.glb_tea_kettle_stove,
            &self.glb_horse_hitching_post,
            &self.glb_jade_display_pedestal,
            &self.glb_firewood_stack,
            &self.glb_tomb_portal_arch,
            &self.glb_tomb_sarcophagus,
            &self.glb_tomb_boss_crest,
            &self.glb_m38_hero_xingzhe,
            &self.glb_m38_heroine_linwan,
            &self.glb_m38_scholar_su,
            &self.glb_m38_merchant_zhang,
            &self.glb_m38_constable_zhan,
            &self.glb_m38_warlord_hu,
            &self.glb_m39_banquet_feast,
            &self.glb_m39_diancha_tea,
            &self.glb_m39_night_market_stall,
            &self.glb_m39_lacquer_foodbox,
            &self.glb_m44_wok_hearth,
            &self.glb_m44_viceroy_vault,
            &self.glb_m44_archway_lantern,
            &self.glb_m44_produce_cart,
            &self.glb_m44_stone_lion,
            &self.glb_m44_incense_brazier,
            &self.glb_m47_pibo_crest,
            &self.glb_m47_rouge_atelier,
            &self.glb_m47_guzheng_stage,
            &self.glb_m47_parasol_stand,
            &self.glb_m47_silk_banner,
            &self.glb_m47_lantern_arch,
            &self.glb_m48_silk_loom,
            &self.glb_m48_dragon_kiln_rack,
            &self.glb_m48_jade_lathe,
            &self.glb_m48_tea_roaster,
            &self.glb_m48_herb_cabinet,
            &self.glb_m48_dye_vats,
            &self.glb_m54_cliff_pine,
            &self.glb_m54_iron_chain,
            &self.glb_m54_rest_pavilion,
            &self.glb_m54_sword_stele,
            &self.glb_m54_emei_golden_hall,
            &self.glb_m54_incense_pagoda,
            &self.glb_m56_fuchuan_junk,
            &self.glb_m56_stone_pagoda,
            &self.glb_m56_shibosi_hall,
            &self.glb_m56_harbor_crane,
            &self.glb_m59_daxiong_hall,
            &self.glb_m59_pagoda_forest,
            &self.glb_m59_dharma_cave,
            &self.glb_m59_training_stakes,
            &self.glb_m69_leifeng_pagoda,
            &self.glb_m69_westlake_huafang,
            &self.glb_m69_santan_lantern,
            &self.glb_m69_jiaozi_bureau,
            &self.glb_m69_mogao_grotto,
            &self.glb_m69_silkroad_camel,
            &self.glb_m70_longmen_buddha_niche,
            &self.glb_m70_peony_garden_pavilion,
            &self.glb_m70_yangzhou_24bridge,
            &self.glb_m70_canal_lock_gate,
            &self.glb_m70_yanyun_fortress_gate,
            &self.glb_m70_frontier_beacon_tower,
            &self.glb_m71_guangzhou_guangta,
            &self.glb_m71_fanfang_bazaar_hall,
            &self.glb_m71_arab_dhow_ship,
            &self.glb_m71_taishan_nantianmen,
            &self.glb_m71_taishan_fengshan_altar,
            &self.glb_m72_grand_canal_grain_barge,
            &self.glb_m72_silk_road_camel_caravan,
            &self.glb_m72_imperial_ox_cart,
            &self.glb_m73_botaniq_weeping_willow,
            &self.glb_m73_botaniq_taishan_pine,
            &self.glb_m73_botaniq_lingnan_banyan,
            &self.glb_m73_botaniq_bamboo_grove,
            &self.glb_m73_botaniq_peony_shrub,
            &self.glb_m73_botaniq_lotus_reed_cluster,
            &self.glb_m120_song_maple,
            &self.glb_m120_golden_ginkgo,
            &self.glb_m120_peach_blossom,
            &self.glb_m120_camellia_shrub,
            &self.glb_m120_woodland_fern,
            &self.glb_m120_wildflower_sedge,
            &self.glb_m76_celestial_jade_dragon,
            &self.glb_m76_jiangnan_white_crane,
            &self.glb_m76_pond_koi_carp,
            &self.glb_m77_tianxia_earth_dragon,
            &self.glb_m77_beidou_mythic_guardian,
            &self.glb_m77_floating_lotus_bloom,
            &self.glb_m79_golden_buddha_bell,
            &self.glb_m79_frost_crystal_lotus,
            &self.glb_m79_jade_flying_sword,
            &self.glb_m80_xiongba_sanfen_sphere,
            &self.glb_m80_perilous_kanji_seal,
            &self.glb_m80_boss_legend_crown_aura,
            &self.glb_m81_song_dragon_pillar,
            &self.glb_m81_iron_war_brazier,
            &self.glb_m81_lair_war_banner,
            &self.glb_m82_song_river_lotus_lantern,
            &self.glb_m82_festival_lantern_boat,
            &self.glb_m82_diancha_tea_contest_stall,
            &self.glb_m83_timber_war_balcony,
            &self.glb_m83_imperial_set_vault_chest,
            &self.glb_m83_iron_pagoda_boss_statue,
            &self.glb_m84_imperial_wishing_lantern,
            &self.glb_m84_diancha_whisk_table,
            &self.glb_m84_lantern_pier_boarding_arch,
            &self.linan_boarding_arch,
            &self.glb_hero_lantern,
            &self.glb_m85_hand_props[0],
            &self.glb_m85_hand_props[1],
            &self.glb_m85_hand_props[2],
            &self.glb_m85_hand_props[3],
            &self.glb_m85_hand_props[4],
            &self.glb_m85_hand_props[5],
            &self.glb_m85_hand_props[6],
            &self.glb_m85_hand_props[7],
            &self.glb_m88_bronze_mirror_stand,
            &self.glb_m88_jade_sun_seal_pedestal,
            &self.glb_m89_guqin_zither_prop,
            &self.glb_m89_iron_chain_hook_weapon,
            &self.glb_m90_celadon_banquet_tureen,
            &self.glb_m90_bronze_wok_ladle_stand,
            &self.glb_m91_yuelu_academy_stele_arch,
            &self.glb_m91_jianmen_cliff_beacon_braziers,
            &self.glb_m91_baidi_river_iron_chain_capstan,
            &self.glb_m92_imperial_banquet_judge_dais,
            &self.glb_m92_heirloom_spice_treasure_chest,
            &self.glb_m94_jingdezhen_dragon_kiln_chimney,
            &self.glb_m94_yellow_crane_bronze_bell_tower,
            &self.glb_m94_lushan_white_deer_stone_gate,
            &self.glb_m95_imperial_bounty_notice_board,
            &self.glb_m95_guild_commission_scale_desk,
            &self.glb_m96_bianhe_double_sluice_winch,
            &self.glb_m96_cangzhou_salt_granary_tower,
            &self.glb_m96_luzhou_tea_horse_relay_arch,
            &self.glb_m96_zigong_zhuotong_salt_derrick,
        ];
        let props = [
            (&self.prop_market_crates, self.props_from_server[0]),
            (&self.prop_stoneware, self.props_from_server[1]),
            (&self.prop_marsh_rug, self.props_from_server[2]),
            (&self.prop_river_print, self.props_from_server[3]),
        ];
        if props
            .iter()
            .any(|(h, from_srv)| *from_srv && !asset_server.is_loaded_with_dependencies(h.id()))
        {
            return false;
        }
        let botaniq_cards = [
            (
                &self.botaniq_grass_blades_albedo,
                self.botaniq_cards_from_server[0],
            ),
            (
                &self.botaniq_grass_blades_normal,
                self.botaniq_cards_from_server[1],
            ),
            (
                &self.botaniq_wildflower_spray_albedo,
                self.botaniq_cards_from_server[2],
            ),
            (
                &self.botaniq_wildflower_spray_normal,
                self.botaniq_cards_from_server[3],
            ),
        ];
        if botaniq_cards
            .iter()
            .any(|(h, from_srv)| *from_srv && !asset_server.is_loaded_with_dependencies(h.id()))
        {
            return false;
        }
        scenes
            .iter()
            .all(|h| asset_server.is_loaded_with_dependencies(h.id()))
            && self
                .rig_humanoid_anims
                .iter()
                .all(|h| asset_server.is_loaded_with_dependencies(h.id()))
            && self
                .m38_hero_anims
                .iter()
                .chain(&self.m38_companion_runs)
                .all(|h| asset_server.is_loaded_with_dependencies(h.id()))
    }
}

/// Canonical Power-of-Two procedural texture dimensions (`A6` GPU mipmap & BCn hygiene).
const PROC_TEX_CELADON_TILE_SIZE: u32 = 512;
const PROC_TEX_LATTICE_WINDOW_SIZE: u32 = 512;
const PROC_TEX_INK_SCREEN_SIZE: u32 = 512;
const PROC_TEX_LANTERN_PAPER_SIZE: u32 = 256;
const PROC_TEX_FOLIAGE_LEAF_SIZE: u32 = 512;
const PROC_TEX_DECAL_SIZE: u32 = 512;
const PROC_TEX_PLAZA_MEDALLION_SIZE: u32 = 1024;
const PROC_TEX_VFX_BAGUA_SIZE: u32 = 1024;
const PROC_TEX_VFX_SPRITE_SIZE: u32 = 512;
const PROC_TEX_VFX_SPARK_SIZE: u32 = 256;

fn make_image(size: u32, mode: ImageAddressMode, f: fn(u32, u32, u32) -> [u8; 4]) -> Image {
    debug_assert!(
        size.is_power_of_two(),
        "procedural texture dimension {size} must be a power of two"
    );
    let mut data = Vec::with_capacity((size * size * 4) as usize);
    for y in 0..size {
        for x in 0..size {
            data.extend_from_slice(&f(x, y, size));
        }
    }
    let mut img = Image::new(
        Extent3d {
            width: size,
            height: size,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    );
    img.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: mode,
        address_mode_v: mode,
        mag_filter: ImageFilterMode::Linear,
        min_filter: ImageFilterMode::Linear,
        mipmap_filter: ImageFilterMode::Linear,
        anisotropy_clamp: 8,
        ..default()
    });
    img
}

fn make_tiled(size: u32, f: fn(u32, u32, u32) -> [u8; 4]) -> Image {
    make_image(size, ImageAddressMode::Repeat, f)
}

fn make_clamped(size: u32, f: fn(u32, u32, u32) -> [u8; 4]) -> Image {
    make_image(size, ImageAddressMode::ClampToEdge, f)
}

#[inline]
fn hash2(x: i32, y: i32) -> f32 {
    let mut n = (x as u32).wrapping_mul(374_761_393) ^ (y as u32).wrapping_mul(668_265_263);
    n = (n ^ (n >> 13)).wrapping_mul(1_274_126_177);
    ((n ^ (n >> 16)) & 0xFFFF) as f32 / 65_535.0
}

// A thin shade transmits most at wick height. Leave the rib and
// glued seam visible in the glow as well as in reflected light.
fn lantern_paper_px(x: u32, y: u32, size: u32) -> [u8; 4] {
    let u = x as f32 / (size - 1) as f32;
    let v = y as f32 / (size - 1) as f32;
    let rib = ((u * 10.).fract() - 0.5).abs();
    let frame = (1. - (rib / 0.065).min(1.)).powi(2);
    let scatter = 1. - (1.83 * (v - 0.445)).powi(2).min(1.);
    let fibre = 0.55 * tile_noise(u, v * 3., 26) + 0.45 * tile_noise(u, v, 8);
    let light = (0.56 + 0.36 * scatter + 0.16 * (fibre - 0.5) - 0.13 * frame).clamp(0., 1.);
    [
        (255. * light) as u8,
        (247. * light.powf(1.35)) as u8,
        (219. * light.powi(2)) as u8,
        255,
    ]
}

fn tile_noise(u: f32, v: f32, period: i32) -> f32 {
    let x = u * period as f32;
    let y = v * period as f32;
    let ix = x.floor() as i32;
    let iy = y.floor() as i32;
    let fx = x - ix as f32;
    let fy = y - iy as f32;
    let sx = fx * fx * (3.0 - 2.0 * fx);
    let sy = fy * fy * (3.0 - 2.0 * fy);
    let a = hash2(ix.rem_euclid(period), iy.rem_euclid(period));
    let b = hash2((ix + 1).rem_euclid(period), iy.rem_euclid(period));
    let c = hash2(ix.rem_euclid(period), (iy + 1).rem_euclid(period));
    let d = hash2((ix + 1).rem_euclid(period), (iy + 1).rem_euclid(period));
    (a + (b - a) * sx) + ((c + (d - c) * sx) - (a + (b - a) * sx)) * sy
}

fn fbm_tile(u: f32, v: f32, base: i32) -> f32 {
    tile_noise(u, v, base) * 0.55
        + tile_noise(u, v, base * 2) * 0.30
        + tile_noise(u, v, base * 4) * 0.15
}

#[inline]
fn rgba(r: f32, g: f32, b: f32, a: f32) -> [u8; 4] {
    [
        (r.clamp(0.0, 1.0) * 255.0) as u8,
        (g.clamp(0.0, 1.0) * 255.0) as u8,
        (b.clamp(0.0, 1.0) * 255.0) as u8,
        (a.clamp(0.0, 1.0) * 255.0) as u8,
    ]
}

fn foliage_px(x: u32, y: u32, s: u32) -> [u8; 4] {
    let u = x as f32 / s as f32;
    let v = y as f32 / s as f32;
    let clump = fbm_tile(u, v, 10);
    let leaf = tile_noise(u, v, 36);
    let fleck = tile_noise(u + 0.43, v + 0.29, 72);
    let cavity = if leaf < 0.30 {
        0.56
    } else if leaf > 0.72 {
        1.18
    } else {
        0.90
    };
    let tone = (0.58 + clump * 0.42) * cavity + (fleck - 0.5) * 0.14;
    rgba(tone * 0.92, tone, tone * 0.86, 1.0)
}

fn celadon_tile_px(x: u32, y: u32, s: u32) -> [u8; 4] {
    let step = s / 4;
    let lx = x % step;
    let ly = y % step;
    let n = (fbm_tile(x as f32 / s as f32, y as f32 / s as f32, 12) - 0.5) * 0.05;
    if lx < 2 || ly < 2 {
        return rgba(0.27, 0.35, 0.33, 1.0);
    }
    if lx == 5 || ly == 5 || lx == step - 4 || ly == step - 4 {
        return rgba(0.41 + n, 0.53 + n, 0.49 + n, 1.0);
    }
    rgba(0.67 + n, 0.69 + n, 0.63 + n, 1.0)
}

fn lattice_px(x: u32, y: u32, s: u32) -> [u8; 4] {
    let u = x as f32 / s as f32;
    let v = y as f32 / s as f32;
    let border = !(0.07..=0.93).contains(&u) || !(0.07..=0.93).contains(&v);
    let gx = (u * 6.0).fract();
    let gy = (v * 8.0).fract();
    if border || gx < 0.14 || gy < 0.13 {
        return rgba(0.30, 0.14, 0.08, 1.0);
    }
    let glow = 1.0 - ((u - 0.5).powi(2) + (v - 0.5).powi(2)).sqrt() * 0.42;
    rgba(0.96 * glow, 0.80 * glow, 0.52 * glow, 1.0)
}

/// Wave-11 (`M119` P4.2) authentic Northern Song 4-panel *shanshui* silk ink-wash folding screen
/// (`青绿水墨四扇围屏`): carved rosewood borders, organic Xuan-silk fiber grain, soft atmospheric
/// misty karst peaks (`fbm_tile` ridges + valley mist + pine accents + calm river reflection), and
/// a small carved vermilion chop seal with delicate ink calligraphy — replacing the crude 3-sine-wave
/// + giant red circle clipart.
fn ink_screen_px(x: u32, y: u32, s: u32) -> [u8; 4] {
    let u = x as f32 / s as f32;
    let v = y as f32 / s as f32;

    // 1. Carved dark-rosewood outer stile/rail frame, 4 vertical folding-panel seams & inner silk border
    let panel_u = (u * 4.0).fract();
    let outer_frame = !(0.025..=0.975).contains(&u) || !(0.035..=0.965).contains(&v);
    let fold_seam = !(0.028..=0.972).contains(&panel_u);
    let inner_trim = !(0.045..=0.955).contains(&u)
        || !(0.060..=0.940).contains(&v)
        || !(0.042..=0.958).contains(&panel_u);
    if outer_frame || fold_seam {
        let grain = (fbm_tile(u * 2.0, v * 10.0, 6) - 0.5) * 0.06;
        // Subtle aged-bronze folding hinge knuckles near top & bottom of panel seams
        let is_hinge = fold_seam && ((v - 0.16).abs() < 0.028 || (v - 0.84).abs() < 0.028);
        if is_hinge {
            return rgba(0.62 + grain, 0.50 + grain, 0.28, 1.0);
        }
        return rgba(0.24 + grain, 0.13 + grain * 0.6, 0.08 + grain * 0.4, 1.0);
    }
    if inner_trim {
        // Warm woven brocade silk mounting mat (`绫边装裱`)
        let weave = (tile_noise(u * 2.0, v * 2.0, 48) - 0.5) * 0.05;
        return rgba(0.72 + weave, 0.67 + weave, 0.56 + weave, 1.0);
    }

    // 2. Aged warm Xuan-paper / raw Song silk canvas with subtle vertical mulberry fiber grain
    let fiber = fbm_tile(u * 1.5, v * 5.0, 12) * 0.65 + tile_noise(u, v, 44) * 0.35;
    let paper_luma = 0.84 + (fiber - 0.5) * 0.08 - (v - 0.35).abs() * 0.04;
    let mut col = Vec3::new(paper_luma, paper_luma * 0.955, paper_luma * 0.865);

    // 3. Three atmospheric *fbm*-sculpted misty karst mountain ranges (soft fog gradients, zero hard steps)
    let ridge_far =
        0.34 + (fbm_tile(u * 1.15, 0.17, 4) - 0.5) * 0.24 + (u * 5.4 + 0.4).sin() * 0.055;
    let ridge_mid =
        0.49 + (fbm_tile(u * 1.65 + 0.31, 0.53, 6) - 0.5) * 0.22 + (u * 7.8 + 1.9).cos() * 0.052;
    let ridge_near =
        0.66 + (fbm_tile(u * 2.25 + 0.67, 0.81, 8) - 0.5) * 0.16 + (u * 4.6 + 0.8).sin() * 0.045;
    let crag_tex = fbm_tile(u * 2.8, v * 6.5, 10);
    let mist_band = fbm_tile(u * 1.8, v * 2.4, 6);

    // Far celadon-indigo misty peaks (fade softly into valley mist near base)
    if v > ridge_far {
        let depth = ((v - ridge_far) / 0.20).clamp(0.0, 1.0);
        let crest_edge = ((v - ridge_far) / 0.018).clamp(0.0, 1.0);
        let valley_mist =
            ((v - (ridge_far + 0.10)) / 0.14).clamp(0.0, 1.0) * (0.55 + 0.45 * mist_band);
        let wash = (0.48 + depth * 0.26 + (crag_tex - 0.5) * 0.12).clamp(0.32, 0.82);
        let far_col = Vec3::new(wash * 0.86, wash * 0.94, wash * 0.96);
        let alpha = crest_edge * (1.0 - valley_mist * 0.72) * 0.78;
        col = col.lerp(far_col, alpha);
    }

    // Mid-ground mineral azurite-ink crags with dark ridge brushstrokes & pine tufts
    if v > ridge_mid {
        let depth = ((v - ridge_mid) / 0.22).clamp(0.0, 1.0);
        let crest_edge = ((v - ridge_mid) / 0.014).clamp(0.0, 1.0);
        let valley_mist =
            ((v - (ridge_mid + 0.11)) / 0.15).clamp(0.0, 1.0) * (0.60 + 0.40 * mist_band);
        let ink = (0.28 + depth * 0.24 + (crag_tex - 0.5) * 0.18).clamp(0.16, 0.70);
        let mid_col = Vec3::new(ink * 0.84, ink * 0.95, ink * 0.90);
        let alpha = crest_edge * (1.0 - valley_mist * 0.68) * 0.88;
        col = col.lerp(mid_col, alpha);
    }

    // Calm reflective river valley band across lower quarter (`v in 0.74..0.88`)
    let river_y = 0.79 + (u * 3.2).sin() * 0.025;
    let river_dist = (v - river_y).abs();
    if river_dist < 0.075 {
        let river_w = (1.0 - river_dist / 0.075).powf(1.4) * 0.58;
        let ripple = (tile_noise(u * 3.5, v * 14.0, 16) - 0.5) * 0.05;
        let water_col = Vec3::new(0.76 + ripple, 0.79 + ripple, 0.74 + ripple);
        col = col.lerp(water_col, river_w);
    }

    // Near foreground sumi-ink rocky bank & windswept pine clusters (left & right corners)
    let bank_mask = ((u - 0.5).abs() * 1.45).clamp(0.0, 1.0);
    let near_y = ridge_near + (1.0 - bank_mask) * 0.16;
    if v > near_y {
        let depth = ((v - near_y) / 0.16).clamp(0.0, 1.0);
        let crest_edge = ((v - near_y) / 0.012).clamp(0.0, 1.0);
        let ink = (0.14 + depth * 0.14 + (crag_tex - 0.5) * 0.14).clamp(0.08, 0.36);
        let near_col = Vec3::new(ink * 0.92, ink * 1.02, ink * 0.94);
        col = col.lerp(near_col, crest_edge * 0.92);
    }

    // 4. Delicate vertical ink calligraphy inscription + small square cinnabar chop seal (`朱文印`)
    if (0.835..=0.895).contains(&u) && (0.125..=0.285).contains(&v) {
        let col_idx = ((u - 0.835) / 0.024).floor();
        let lx = ((u - 0.835) / 0.024).fract();
        let stroke = fbm_tile(u * 14.0 + col_idx * 0.37, v * 28.0, 8);
        if (0.28..=0.72).contains(&lx) && stroke > 0.58 {
            col = col.lerp(Vec3::new(0.16, 0.15, 0.14), 0.72);
        }
    }
    if (0.855..=0.888).contains(&u) && (0.300..=0.336).contains(&v) {
        let su = (u - 0.855) / 0.033;
        let sv = (v - 0.300) / 0.036;
        let border = !(0.14..=0.86).contains(&su) || !(0.14..=0.86).contains(&sv);
        let glyph = tile_noise(su, sv, 5) > 0.52;
        if border || glyph {
            col = col.lerp(Vec3::new(0.68, 0.19, 0.15), 0.86);
        }
    }

    rgba(col.x, col.y, col.z, 1.0)
}

fn polar(x: u32, y: u32, s: u32) -> (f32, f32) {
    let dx = (x as f32 / s as f32) * 2.0 - 1.0;
    let dy = (y as f32 / s as f32) * 2.0 - 1.0;
    ((dx * dx + dy * dy).sqrt(), dy.atan2(dx))
}

fn decal_wine_px(x: u32, y: u32, s: u32) -> [u8; 4] {
    let (r, a) = polar(x, y, s);
    let edge = 0.72 + (a * 5.0).sin() * 0.12 + (a * 9.0 + 1.3).cos() * 0.08;
    let alpha = ((edge - r) * 6.5).clamp(0.0, 1.0) * 0.78;
    let rim = if r > edge - 0.11 { 0.82 } else { 1.0 };
    rgba(0.56 * rim, 0.32 * rim, 0.08, alpha)
}

fn decal_scorch_px(x: u32, y: u32, s: u32) -> [u8; 4] {
    let (r, a) = polar(x, y, s);
    let rays = 0.78 + (a * 11.0).sin() * 0.11 + (a * 7.0).cos() * 0.07;
    let alpha = ((rays - r) / rays).clamp(0.0, 1.0).powf(1.35) * 0.88;
    let glow = (1.0 - r / 0.36).clamp(0.0, 1.0).powf(2.0);
    rgba(0.07 + glow * 0.82, 0.05 + glow * 0.28, 0.04, alpha)
}

fn decal_frost_px(x: u32, y: u32, s: u32) -> [u8; 4] {
    let (r, a) = polar(x, y, s);
    let star = 0.76 + (a * 6.0).cos().abs() * 0.18;
    let ring = ((r * 10.0).sin() * 0.5 + 0.5) * 0.22;
    let alpha = ((star - r) * 3.8).clamp(0.0, 1.0) * 0.74;
    rgba(0.52 + ring, 0.88 + ring * 0.4, 0.99, alpha)
}

fn decal_ink_px(x: u32, y: u32, s: u32) -> [u8; 4] {
    let dx = (x as f32 / s as f32) * 2.0 - 1.0;
    let dy = ((y as f32 / s as f32) * 2.0 - 1.0) * 1.9;
    let r = (dx * dx + dy * dy).sqrt();
    let a = dy.atan2(dx);
    let jitter = 0.78 + (a * 8.0).sin() * 0.14;
    let ring = ((r - 0.56).abs() < 0.22) as u8 as f32;
    let core = ((jitter - r) * 3.2).clamp(0.0, 1.0);
    rgba(0.05, 0.07, 0.09, (core * (0.45 + ring * 0.32)).min(0.76))
}

fn decal_thunder_px(x: u32, y: u32, s: u32) -> [u8; 4] {
    let (r, a) = polar(x, y, s);
    let outer = (1.0 - ((r - 0.82).abs() / 0.065)).clamp(0.0, 1.0);
    let inner = (1.0 - ((r - 0.56).abs() / 0.045)).clamp(0.0, 1.0);
    let spokes = ((a * 4.0).sin().abs() < 0.10 && r > 0.22 && r < 0.84) as u8 as f32;
    let burn = (1.0 - r / 0.72).clamp(0.0, 1.0) * 0.52;
    let rune = (outer + inner + spokes * 0.75).clamp(0.0, 1.0);
    rgba(
        0.05 + rune * 0.24,
        0.11 + rune * 0.66,
        0.18 + rune * 0.92,
        (burn + rune * 0.78).min(0.92),
    )
}

fn decal_snare_px(x: u32, y: u32, s: u32) -> [u8; 4] {
    let (r, a) = polar(x, y, s);
    if r > 0.94 {
        return [0, 0, 0, 0];
    }
    let dx = ((x as f32 / s as f32) * 8.0).fract();
    let dy = ((y as f32 / s as f32) * 8.0).fract();
    let rim = r > 0.84;
    if rim && ((a * 4.0).sin().abs() > 0.92) {
        rgba(0.84, 0.64, 0.26, 0.96)
    } else if dx < 0.14 || dy < 0.14 || rim {
        rgba(0.76, 0.62, 0.38, 0.88)
    } else {
        rgba(0.18, 0.14, 0.09, 0.12)
    }
}

fn decal_dust_px(x: u32, y: u32, s: u32) -> [u8; 4] {
    let (r, a) = polar(x, y, s);
    let edge = 0.76 + (a * 6.0).cos() * 0.14;
    let alpha = ((edge - r) / edge).clamp(0.0, 1.0) * 0.52;
    rgba(0.56, 0.45, 0.31, alpha)
}

/// High-contrast jagged obsidian-and-lava radial ground fissure web (TLBB *光明殿* fire burst tribute).
fn decal_molten_crack_px(x: u32, y: u32, s: u32) -> [u8; 4] {
    let (r, a) = polar(x, y, s);
    if r > 0.98 {
        return [0, 0, 0, 0];
    }
    let u = x as f32 / s as f32;
    let v = y as f32 / s as f32;
    let warp = (fbm_tile(u, v, 8) - 0.5) * 0.44 + (r * 14.0).sin() * 0.085;
    let a_w = a + warp;
    // 9 primary jagged radial magma veins + secondary ring fracture
    let spokes = ((a_w * 4.5).sin().abs()).powf(0.45);
    let sub_spokes = (((a_w + 0.35) * 9.0).sin().abs()).powf(0.48);
    let fall = (1.0 - r / 0.96).clamp(0.0, 1.0);
    let crack_w = 0.24 * fall + 0.06;
    let primary = (1.0 - (spokes / crack_w)).clamp(0.0, 1.0);
    let secondary = (1.0 - (sub_spokes / (crack_w * 0.62))).clamp(0.0, 1.0) * (1.0 - r * 0.85);
    let ring_f = (1.0 - ((r - 0.50 - warp * 0.18).abs() / 0.048)).clamp(0.0, 1.0) * 0.82;
    let core = (1.0 - r / 0.30).clamp(0.0, 1.0).powf(1.55);
    let lava = (primary.max(secondary).max(ring_f) * fall.powf(0.45) + core).clamp(0.0, 1.0);
    let basalt_rim = (1.0 - (spokes / (crack_w * 2.15))).clamp(0.0, 1.0) * fall;
    let scorch = (1.0 - r / 0.86).clamp(0.0, 1.0).powf(1.6) * 0.68;
    let alpha = (scorch + basalt_rim * 0.72 + lava * 0.98).clamp(0.0, 0.96);
    if lava > 0.58 {
        let hot = ((lava - 0.58) / 0.42).clamp(0.0, 1.0);
        rgba(1.0, 0.44 + hot * 0.50, 0.06 + hot * 0.46, alpha)
    } else if lava > 0.18 {
        let mid = (lava - 0.18) / 0.40;
        rgba(0.28 + mid * 0.70, 0.05 + mid * 0.28, 0.02, alpha)
    } else {
        rgba(0.06, 0.04, 0.035, alpha)
    }
}

/// Dark charcoal-slate concentric radial fan-stone Northern Song ceremonial medallion plaza
/// framed with inlaid warm sandstone & tarnished antique-bronze compass rings (TLBB *光明殿* value discipline).
fn plaza_medallion_px(x: u32, y: u32, s: u32) -> [u8; 4] {
    let (r, a) = polar(x, y, s);
    if r > 0.97 {
        return [0, 0, 0, 0];
    }
    let u = x as f32 / s as f32;
    let v = y as f32 / s as f32;
    let grain = (fbm_tile(u, v, 14) - 0.5) * 0.09 + (tile_noise(u, v, 48) - 0.5) * 0.045;
    let edge_aa = ((0.97 - r) / 0.045).clamp(0.0, 1.0);

    // Subtle concentric ashlar fan rings inspired by classical Song temple courtyards
    let rings = 6.0f32;
    let rf = r * rings;
    let ring_idx = rf.floor() as i32;
    let r_local = rf.fract();
    let segs = match ring_idx {
        0 => 1.0,
        1 => 8.0,
        2 => 16.0,
        3 => 24.0,
        4 => 32.0,
        _ => 40.0,
    };
    let ang_norm = (a + std::f32::consts::PI) / std::f32::consts::TAU;
    let offset = if ring_idx % 2 == 0 { 0.0 } else { 0.5 };
    let af = (ang_norm * segs + offset).fract();
    let stone_id = hash2(ring_idx * 17, (ang_norm * segs + offset).floor() as i32);
    let mortar = r_local < 0.075 || (segs > 1.0 && af < (0.065 / (ring_idx as f32 * 0.42 + 0.6)));
    let bronze_ring =
        (r - 0.905).abs() < 0.022 || (r - 0.51).abs() < 0.014 || (r - 0.19).abs() < 0.015;
    let trigram_tick = (0.54..=0.61).contains(&r) && ((a * 4.0).sin().abs() < 0.09);

    let (cr, cg, cb) = if bronze_ring || trigram_tick {
        (0.56 + grain * 0.6, 0.44 + grain * 0.5, 0.24 + grain * 0.3)
    } else if mortar {
        (0.11, 0.105, 0.11)
    } else {
        // Deep charcoal-plum slate darkening slightly toward center so actors & elemental VFX pop cleanly
        let tone = 0.22 + (stone_id - 0.5) * 0.07 + r * 0.08 + grain;
        (tone * 1.04, tone * 0.95, tone * 0.96)
    };
    rgba(cr, cg, cb, edge_aa * 0.86)
}

/// 512×512 concentric Northern Song Daoist `八卦剑阵` calligraphic formation array decal:
/// triple hairline seal borders, 64 outer astrolabe notches, authentic 8 broken/solid Bagua
/// trigram stacks, interlocking octagram star lines, and radial inner talisman ticks.
fn vfx_bagua_array_px(x: u32, y: u32, s: u32) -> [u8; 4] {
    let (r, a) = polar(x, y, s);
    if r > 0.99 {
        return [0, 0, 0, 0];
    }
    let u = x as f32 / s as f32;
    let v = y as f32 / s as f32;
    let brush = 0.82 + 0.30 * fbm_tile(u, v, 14);
    let ang = (a + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU);

    let ring =
        |radius: f32, half_w: f32| -> f32 { (1.0 - ((r - radius).abs() / half_w)).clamp(0.0, 1.0) };
    let mut ink = 0.0f32;
    ink = ink.max(ring(0.94, 0.014));
    ink = ink.max(ring(0.88, 0.008));
    ink = ink.max(ring(0.65, 0.011));
    ink = ink.max(ring(0.61, 0.006));
    ink = ink.max(ring(0.39, 0.010));
    ink = ink.max(ring(0.18, 0.009));

    // 64 crisp outer compass notches + 8 cardinal seal bosses
    if (0.88..=0.94).contains(&r) {
        let tick = ((ang * 32.0).cos().abs()).powf(8.0);
        ink = ink.max(tick * 0.82);
    }
    let oct_idx = ((ang / std::f32::consts::TAU) * 8.0).floor() as usize % 8;
    let oct_local = ((ang / std::f32::consts::TAU) * 8.0).fract() - 0.5;
    if oct_local.abs() < 0.032 && (0.61..=0.88).contains(&r) {
        ink = ink.max(0.75);
    }

    // Authentic Early-Heaven Bagua trigram patterns (bit 0 = inner, bit 2 = outer; 1 = solid yang)
    const TRIGRAMS: [u8; 8] = [0b111, 0b011, 0b101, 0b001, 0b100, 0b010, 0b110, 0b000];
    let bars = TRIGRAMS[oct_idx];
    if oct_local.abs() < 0.32 {
        for b in 0..3u8 {
            let br = 0.705 + f32::from(b) * 0.056;
            let band = ring(br, 0.015);
            let is_solid = (bars >> b) & 1 == 1;
            let gap = if is_solid {
                1.0
            } else {
                ((oct_local.abs() - 0.058) / 0.025).clamp(0.0, 1.0)
            };
            ink = ink.max(band * gap * 0.98);
        }
    }

    // Interlocking twin rotated squares forming an 8-pointed Daoist sword-formation octagram
    let px = u * 2.0 - 1.0;
    let py = v * 2.0 - 1.0;
    let d_sq1 = px.abs().max(py.abs());
    let rx = (px + py) * std::f32::consts::FRAC_1_SQRT_2;
    let ry = (py - px) * std::f32::consts::FRAC_1_SQRT_2;
    let d_sq2 = rx.abs().max(ry.abs());
    let star_w = 0.013;
    let s1 = (1.0 - (d_sq1 - 0.435).abs() / star_w).clamp(0.0, 1.0);
    let s2 = (1.0 - (d_sq2 - 0.435).abs() / star_w).clamp(0.0, 1.0);
    ink = ink.max(s1.max(s2) * 0.90);

    // Inner talisman brush ticks radiating between r=0.21..0.36
    if (0.21..=0.36).contains(&r) {
        let spoke = ((ang * 8.0).sin().abs()).powf(14.0);
        let wave = ((r * 38.0 + ang * 4.0).sin() * 0.5 + 0.5).powf(2.0);
        ink = ink.max(spoke * wave * 0.72);
    }

    // Soft feathered dark sumi-wash disc beneath the bright calligraphy linework
    let wash = (1.0 - r / 0.96).clamp(0.0, 1.0).powf(1.9) * 0.34;
    let line = (ink * brush).clamp(0.0, 1.0);
    let alpha = (line * 0.96 + wash).clamp(0.0, 0.96);
    if line > 0.16 {
        let vcol = 0.52 + line * 0.48;
        rgba(vcol, vcol, vcol, alpha)
    } else {
        rgba(0.05, 0.06, 0.07, wash)
    }
}

/// 256×256 domain-warped roaring organic flame plume (v=1 base hot core, v=0 flickering curled tips).
fn vfx_flame_plume_px(x: u32, y: u32, s: u32) -> [u8; 4] {
    let u = x as f32 / s as f32;
    let v = y as f32 / s as f32; // 0 = tip top, 1 = fiery root bottom
    let rise = 1.0 - v;
    let cx = (u - 0.5) * 2.0;
    let curl = (fbm_tile(u * 1.4, v * 1.6, 4) - 0.5) * (0.28 + rise * 0.92)
        + (rise * 9.5 + u * 4.0).sin() * 0.10 * rise;
    let wx = cx + curl;
    let width = (1.0 - rise.powf(1.22)).clamp(0.04, 1.0) * 0.92;
    let body = (1.0 - (wx.abs() / width)).clamp(0.0, 1.0);
    let root_soft = ((1.0 - v) / 0.14).clamp(0.0, 1.0);
    let tip_noise = fbm_tile(u + curl * 0.22, v * 1.35, 6);
    let density = (body.powf(0.85) * (0.52 + 0.88 * tip_noise) - rise * 0.36) * root_soft;
    let alpha = ((density - 0.08) / 0.24).clamp(0.0, 1.0);
    if alpha < 0.01 {
        return [0, 0, 0, 0];
    }
    let heat = (density * 1.48 * (1.0 - rise * 0.48)).clamp(0.0, 1.0);
    if heat > 0.72 {
        let t = (heat - 0.72) / 0.28;
        rgba(1.0, 0.76 + t * 0.20, 0.24 + t * 0.44, alpha)
    } else if heat > 0.36 {
        let t = (heat - 0.36) / 0.36;
        rgba(0.96 + t * 0.04, 0.24 + t * 0.52, 0.04 + t * 0.18, alpha)
    } else {
        let t = heat / 0.36;
        rgba(
            0.14 + t * 0.78,
            0.05 + t * 0.17,
            0.04,
            alpha * (0.65 + 0.35 * t),
        )
    }
}

/// 192×192 painted multi-lobe billowing watercolor smoke/sumi-ink wisp with fibrous dry-brush rim.
fn vfx_smoke_wisp_px(x: u32, y: u32, s: u32) -> [u8; 4] {
    let u = x as f32 / s as f32;
    let v = y as f32 / s as f32;
    let px = u * 2.0 - 1.0;
    let py = v * 2.0 - 1.0;
    let lobes: [(f32, f32, f32); 5] = [
        (0.0, 0.02, 0.62),
        (-0.34, 0.12, 0.44),
        (0.32, 0.08, 0.46),
        (-0.14, -0.28, 0.44),
        (0.20, -0.24, 0.40),
    ];
    let mut base = 0.0f32;
    for &(lx, ly, lr) in &lobes {
        let d = ((px - lx).powi(2) + (py - ly).powi(2)).sqrt() / lr;
        base = base.max((1.0 - d).clamp(0.0, 1.0));
    }
    let n = fbm_tile(u, v, 6) * 0.68 + tile_noise(u, v, 18) * 0.32;
    let shape = base * (0.48 + 0.84 * n);
    let alpha = ((shape - 0.18) / 0.48).clamp(0.0, 1.0).powf(1.25);
    let shade = (0.66 - py * 0.18 + (n - 0.5) * 0.28).clamp(0.35, 1.0);
    rgba(shade, shade, shade, alpha)
}

/// 128×128 diamond-headed motion-blurred horizontal spark streak / petal silhouette (pointing `+X`).
fn vfx_spark_streak_px(x: u32, y: u32, s: u32) -> [u8; 4] {
    let u = x as f32 / s as f32;
    let v = (y as f32 / s as f32 - 0.5) * 2.0;
    // Asymmetric sleek profile: bright tapered tip at u=0.88, silky feathered tail fading to u=0.0
    let env_x = if u > 0.78 {
        ((1.0 - u) / 0.22).clamp(0.0, 1.0).powf(0.65)
    } else {
        (u / 0.78).clamp(0.0, 1.0).powf(1.65)
    };
    let half_w = (env_x * 0.72).max(0.001);
    let env_y = (1.0 - (v.abs() / half_w)).clamp(0.0, 1.0).powf(1.75);
    let alpha = (env_x * env_y).clamp(0.0, 1.0);
    let core = (alpha * (0.55 + 0.65 * u)).clamp(0.0, 1.0);
    rgba(
        0.75 + core * 0.25,
        0.78 + core * 0.22,
        0.80 + core * 0.20,
        alpha,
    )
}

/// 256×256 sculpted faceted translucent glacial ice spire sprite with sharp internal fracture planes.
fn vfx_frost_shard_px(x: u32, y: u32, s: u32) -> [u8; 4] {
    let u = x as f32 / s as f32;
    let v = y as f32 / s as f32; // 0 = needle apex, 1 = fractured root
    let cx = (u - 0.5) * 2.0;
    let jagged = ((v * 11.0).sin() * 0.08 + (v * 23.0 + 1.1).cos() * 0.04) * v;
    let half_w = if v < 0.72 {
        (v / 0.72).powf(0.78) * 0.72 + jagged
    } else {
        ((1.0 - v) / 0.28).powf(0.55) * 0.74
    }
    .max(0.001);
    let edge = ((half_w - cx.abs()) / 0.08).clamp(0.0, 1.0);
    if edge < 0.01 {
        return [0, 0, 0, 0];
    }
    // Split crisp central bevel ridge + diagonal internal refraction fracture lines
    let ridge = (cx / half_w + 0.08).clamp(-1.0, 1.0);
    let facet = if ridge < 0.0 {
        0.54 + (1.0 + ridge) * 0.34
    } else {
        0.92 - ridge * 0.52
    };
    let crack = (1.0 - (((cx * 5.2 + v * 7.8 + fbm_tile(u, v, 8) * 1.4).sin().abs()) / 0.07))
        .clamp(0.0, 1.0);
    let rim = (1.0 - ((half_w - cx.abs()) / 0.16).clamp(0.0, 1.0)) * 0.55;
    let tip = (1.0 - v).powf(2.0) * 0.36;
    let lum = (facet + crack * 0.42 + rim + tip).clamp(0.20, 1.0);
    rgba(
        lum * 0.48,
        lum * 0.86,
        lum,
        edge * (0.76 + 0.22 * (1.0 - v * 0.3)),
    )
}

/// 192×192 silky feathered atmospheric glow with delicate 4-point calligraphic diamond flare rays.
fn vfx_aura_flare_px(x: u32, y: u32, s: u32) -> [u8; 4] {
    let (r, _) = polar(x, y, s);
    if r > 0.99 {
        return [0, 0, 0, 0];
    }
    let px = (x as f32 / s as f32 - 0.5).abs() * 2.0;
    let py = (y as f32 / s as f32 - 0.5).abs() * 2.0;
    let core = (1.0 - r).powf(3.2);
    let ray_h = (1.0 - py / (0.14 * (1.0 - px) + 0.012)).clamp(0.0, 1.0) * (1.0 - px).powf(1.8);
    let ray_v = (1.0 - px / (0.14 * (1.0 - py) + 0.012)).clamp(0.0, 1.0) * (1.0 - py).powf(1.8);
    let v = (core * 0.95 + ray_h.max(ray_v) * 0.85).clamp(0.0, 1.0);
    rgba(1.0, 0.97, 0.90, v)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clean_clone_pbr_fallback_has_zero_unavailable_slots_and_instant_readiness() {
        let scratch = std::env::temp_dir().join(format!(
            "jianghu_test_clean_clone_textures_{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&scratch);
        std::fs::create_dir_all(&scratch).expect("create scratch dir");

        let mut app = App::new();
        app.add_plugins((
            TaskPoolPlugin::default(),
            AssetPlugin {
                file_path: scratch.to_string_lossy().into_owned(),
                ..default()
            },
        ));
        app.init_asset::<Image>();
        app.init_asset::<Mesh>();
        app.init_asset::<StandardMaterial>();
        app.init_asset::<WorldAsset>();
        let server = app.world().resource::<AssetServer>().clone();
        let mut images = app.world_mut().resource_mut::<Assets<Image>>();
        let mut inv = PbrStartupInventory::default();

        let plaster = PbrTriple::load(
            &server,
            &mut images,
            &scratch,
            &mut inv,
            "auditorium-plaster",
            "Diffuse",
        );
        let spray =
            PbrTriple::load_clamped(&server, &mut images, &scratch, &mut inv, "oak-spray", "");
        let armor = PbrTriple::load(
            &server,
            &mut images,
            &scratch,
            &mut inv,
            "char_shanwen_armor",
            "Diffuse",
        );
        assert_eq!(inv.disk_files, 0);
        assert_eq!(inv.portable_files, 0);
        assert_eq!(inv.procedural_fallbacks, 9);
        assert_eq!(inv.unavailable, 0);
        assert!(plaster.is_loaded(&server));
        assert!(spray.is_loaded(&server));
        assert!(armor.is_loaded(&server));
        assert!(images.get(&plaster.diffuse).is_some());
        assert!(images.get(&plaster.normal).is_some());
        assert!(images.get(&plaster.arm).is_some());

        // Procedural prop WorldAssets build cleanly without touching missing GLBs
        let prop_handle = pbr_fallback::synthesize_fallback_prop_world("market-crates", &server);
        assert!(prop_handle != Handle::default());

        let _ = std::fs::remove_dir_all(&scratch);
    }

    #[test]
    fn all_procedural_textures_have_power_of_two_dimensions() {
        type PixelGen = fn(u32, u32, u32) -> [u8; 4];
        let specs: &[(&str, u32, ImageAddressMode, PixelGen)] = &[
            (
                "celadon_tile",
                PROC_TEX_CELADON_TILE_SIZE,
                ImageAddressMode::Repeat,
                celadon_tile_px,
            ),
            (
                "lattice_window",
                PROC_TEX_LATTICE_WINDOW_SIZE,
                ImageAddressMode::ClampToEdge,
                lattice_px,
            ),
            (
                "ink_screen",
                PROC_TEX_INK_SCREEN_SIZE,
                ImageAddressMode::ClampToEdge,
                ink_screen_px,
            ),
            (
                "lantern_paper",
                PROC_TEX_LANTERN_PAPER_SIZE,
                ImageAddressMode::ClampToEdge,
                lantern_paper_px,
            ),
            (
                "foliage_leaf",
                PROC_TEX_FOLIAGE_LEAF_SIZE,
                ImageAddressMode::Repeat,
                foliage_px,
            ),
            (
                "decal_wine",
                PROC_TEX_DECAL_SIZE,
                ImageAddressMode::ClampToEdge,
                decal_wine_px,
            ),
            (
                "decal_scorch",
                PROC_TEX_DECAL_SIZE,
                ImageAddressMode::ClampToEdge,
                decal_scorch_px,
            ),
            (
                "decal_frost",
                PROC_TEX_DECAL_SIZE,
                ImageAddressMode::ClampToEdge,
                decal_frost_px,
            ),
            (
                "decal_ink",
                PROC_TEX_DECAL_SIZE,
                ImageAddressMode::ClampToEdge,
                decal_ink_px,
            ),
            (
                "decal_thunder",
                PROC_TEX_DECAL_SIZE,
                ImageAddressMode::ClampToEdge,
                decal_thunder_px,
            ),
            (
                "decal_snare",
                PROC_TEX_DECAL_SIZE,
                ImageAddressMode::ClampToEdge,
                decal_snare_px,
            ),
            (
                "decal_dust",
                PROC_TEX_DECAL_SIZE,
                ImageAddressMode::ClampToEdge,
                decal_dust_px,
            ),
            (
                "decal_molten_crack",
                PROC_TEX_DECAL_SIZE,
                ImageAddressMode::ClampToEdge,
                decal_molten_crack_px,
            ),
            (
                "plaza_medallion",
                PROC_TEX_PLAZA_MEDALLION_SIZE,
                ImageAddressMode::ClampToEdge,
                plaza_medallion_px,
            ),
            (
                "vfx_bagua_array",
                PROC_TEX_VFX_BAGUA_SIZE,
                ImageAddressMode::ClampToEdge,
                vfx_bagua_array_px,
            ),
            (
                "vfx_flame_plume",
                PROC_TEX_VFX_SPRITE_SIZE,
                ImageAddressMode::ClampToEdge,
                vfx_flame_plume_px,
            ),
            (
                "vfx_smoke_wisp",
                PROC_TEX_VFX_SPRITE_SIZE,
                ImageAddressMode::ClampToEdge,
                vfx_smoke_wisp_px,
            ),
            (
                "vfx_spark_streak",
                PROC_TEX_VFX_SPARK_SIZE,
                ImageAddressMode::ClampToEdge,
                vfx_spark_streak_px,
            ),
            (
                "vfx_frost_shard",
                PROC_TEX_VFX_SPRITE_SIZE,
                ImageAddressMode::ClampToEdge,
                vfx_frost_shard_px,
            ),
            (
                "vfx_aura_flare",
                PROC_TEX_VFX_SPRITE_SIZE,
                ImageAddressMode::ClampToEdge,
                vfx_aura_flare_px,
            ),
        ];

        assert_eq!(
            specs.len(),
            20,
            "all 20 procedural textures must be covered"
        );
        for &(name, size, mode, pixel_fn) in specs {
            assert!(
                size.is_power_of_two(),
                "{name} declared size {size} must be power-of-two"
            );
            let img = make_image(size, mode, pixel_fn);
            let ext = img.texture_descriptor.size;
            assert!(
                ext.width.is_power_of_two() && ext.height.is_power_of_two(),
                "{name} image dims {}x{} must be power-of-two",
                ext.width,
                ext.height
            );
            assert_eq!(ext.width, size);
            assert_eq!(ext.height, size);
        }

        let water_n = pbr_fallback::synthesize_water_normal_image();
        let wext = water_n.texture_descriptor.size;
        assert!(wext.width.is_power_of_two() && wext.height.is_power_of_two());
    }

    #[test]
    fn w11_song_material_factory_binds_pbr_maps_and_no_mold_bands() {
        let mut images = Assets::<Image>::default();
        let mut materials = Assets::<StandardMaterial>::default();
        let mut make_triple = |name: &str| {
            let synth = pbr_fallback::synthesize_pbr_triple(name, ImageAddressMode::Repeat);
            PbrTriple {
                diffuse: images.add(synth.diffuse),
                normal: images.add(synth.normal),
                arm: images.add(synth.arm),
                diffuse_from_server: false,
                normal_from_server: false,
                arm_from_server: false,
            }
        };
        let plaster_wall = make_triple("auditorium-plaster");
        let oak_timber = make_triple("oak-timber");
        let aged_wood = make_triple("aged-wood");
        let limestone = make_triple("limestone");
        let celadon_glaze = make_triple("celadon-glaze");
        let char_song_brocade = make_triple("char_song_brocade");
        let door_timber = make_triple("door-timber");
        let brass = make_triple("song_verdigris_bronze");
        let dirt = make_triple("dirt");
        let linen_fabric = make_triple("linen-fabric");
        let bare_steel = make_triple("song_forged_steel");
        let ink_screen = images.add(make_clamped(PROC_TEX_INK_SCREEN_SIZE, ink_screen_px));

        let factory = SongMaterialFactory {
            timber: SongMaterialFactory::tinted(
                &oak_timber,
                &mut materials,
                Color::srgb(0.54, 0.37, 0.24),
                0.68,
                0.02,
            ),
            warm_interior_plaster: SongMaterialFactory::tinted(
                &plaster_wall,
                &mut materials,
                Color::srgb(0.87, 0.84, 0.77),
                0.86,
                0.0,
            ),
            dark_wainscoting: SongMaterialFactory::tinted(
                &aged_wood,
                &mut materials,
                Color::srgb(0.36, 0.25, 0.17),
                0.62,
                0.03,
            ),
            granite_stone: SongMaterialFactory::tinted(
                &limestone,
                &mut materials,
                Color::srgb(0.62, 0.61, 0.58),
                0.82,
                0.03,
            ),
            celadon_ceramic: SongMaterialFactory::tinted(
                &celadon_glaze,
                &mut materials,
                Color::srgb(0.68, 0.78, 0.74),
                0.34,
                0.06,
            ),
            silk_brocade: SongMaterialFactory::tinted(
                &char_song_brocade,
                &mut materials,
                Color::srgb(0.76, 0.72, 0.66),
                0.64,
                0.02,
            ),
            lacquer_wood: SongMaterialFactory::tinted(
                &door_timber,
                &mut materials,
                Color::srgb(0.42, 0.21, 0.13),
                0.48,
                0.05,
            ),
            aged_bronze_iron: SongMaterialFactory::tinted(
                &brass,
                &mut materials,
                Color::srgb(0.62, 0.49, 0.28),
                0.38,
                0.76,
            ),
            compacted_road_earth: SongMaterialFactory::tinted(
                &dirt,
                &mut materials,
                Color::srgb(0.68, 0.61, 0.51),
                0.90,
                0.0,
            ),
            shanshui_ink_silk: materials.add(StandardMaterial {
                base_color: Color::srgb(0.92, 0.89, 0.82),
                base_color_texture: Some(ink_screen.clone()),
                normal_map_texture: Some(linen_fabric.normal.clone()),
                occlusion_texture: Some(linen_fabric.arm.clone()),
                metallic_roughness_texture: Some(linen_fabric.arm.clone()),
                perceptual_roughness: 0.78,
                metallic: 0.0,
                ..default()
            }),
            brushed_steel: SongMaterialFactory::tinted(
                &bare_steel,
                &mut materials,
                Color::srgb(0.76, 0.79, 0.84),
                0.28,
                0.86,
            ),
        };

        for (slot, handle) in factory.all_handles() {
            let mat = materials.get(handle).expect("factory material must exist");
            assert!(
                mat.base_color_texture.is_some(),
                "SongMaterialFactory::{slot} must bind base_color_texture"
            );
            assert!(
                mat.normal_map_texture.is_some(),
                "SongMaterialFactory::{slot} must bind normal_map_texture"
            );
            assert!(
                mat.metallic_roughness_texture.is_some(),
                "SongMaterialFactory::{slot} must bind metallic_roughness_texture"
            );
        }

        // Verify clean warm interior plaster has zero green mold bands (green never dominates red)
        let plaster_img = images.get(&plaster_wall.diffuse).expect("plaster diffuse");
        let pdata = plaster_img.data.as_ref().expect("plaster bytes");
        let mut mold_px = 0usize;
        for chunk in pdata.chunks_exact(4) {
            if chunk[1] > chunk[0].saturating_add(14) && chunk[1] > chunk[2].saturating_add(14) {
                mold_px += 1;
            }
        }
        assert_eq!(
            mold_px, 0,
            "warm_interior_plaster must have zero green mold-band pixels"
        );

        // Verify upgraded shanshui ink_screen_px has no giant red clipart disc at (0.73, 0.25)
        let old_dot = ink_screen_px(
            (0.73 * PROC_TEX_INK_SCREEN_SIZE as f32) as u32,
            (0.25 * PROC_TEX_INK_SCREEN_SIZE as f32) as u32,
            PROC_TEX_INK_SCREEN_SIZE,
        );
        assert!(
            old_dot[0].saturating_sub(old_dot[2]) < 50,
            "old red clipart sun dot at (0.73, 0.25) must be replaced by warm Xuan silk sky: {old_dot:?}"
        );
        // Verify authentic carved chop seal exists in upper-right inscription block
        let chop_px = ink_screen_px(
            (0.858 * PROC_TEX_INK_SCREEN_SIZE as f32) as u32,
            (0.303 * PROC_TEX_INK_SCREEN_SIZE as f32) as u32,
            PROC_TEX_INK_SCREEN_SIZE,
        );
        assert!(
            chop_px[0] > chop_px[2].saturating_add(60),
            "shanshui ink screen must include carved cinnabar chop seal: {chop_px:?}"
        );
    }

    #[test]
    fn w12_botaniq_wind_trampling_uniform_and_m120_assets_present() {
        // 1. Live atomic hero/horse trample sphere propagates cleanly into GPU uniform layout
        let probe = Vec4::new(12.5, 1.25, -8.75, 1.35);
        set_botaniq_trample_pos_radius(probe);
        let ext = BotaniqWindExt {
            wind_cfg: BotaniqWindParams {
                wind_params: Vec4::new(4.2, 0.65, 0.84, 0.54),
                season_params: Vec4::new(2.0, 0.25, 1.0, 0.15),
            },
        };
        let gpu = BotaniqWindGpuUniform::from(&ext);
        assert_eq!(gpu.wind_params, ext.wind_cfg.wind_params);
        assert_eq!(gpu.season_params, ext.wind_cfg.season_params);
        assert_eq!(gpu.trample_pos_radius, probe);
        set_botaniq_trample_pos_radius(Vec4::ZERO);

        // 2. Verify botaniq_wind.wesl declares trample_pos_radius and root-locked compute_trample_offset
        let asset_root = active_asset_root();
        let shader = std::fs::read_to_string(asset_root.join("shaders/botaniq_wind.wesl"))
            .expect("botaniq_wind.wesl must exist");
        assert!(
            shader.contains("trample_pos_radius: vec4<f32>")
                && shader.contains("fn compute_trample_offset"),
            "botaniq_wind.wesl must declare trample_pos_radius uniform and compute_trample_offset"
        );

        // 3. Verify all 6 W12-A m120_botaniq GLBs and 4 PBR card PNGs exist on disk
        for rel in [
            "models/m120_botaniq/song_maple_tree.glb",
            "models/m120_botaniq/golden_ginkgo_tree.glb",
            "models/m120_botaniq/peach_blossom_tree.glb",
            "models/m120_botaniq/camellia_tea_shrub.glb",
            "models/m120_botaniq/woodland_fern_azalea.glb",
            "models/m120_botaniq/wildflower_sedge_cluster.glb",
            "pbr/botaniq_grass_blades_albedo.png",
            "pbr/botaniq_grass_blades_normal.png",
            "pbr/botaniq_wildflower_spray_albedo.png",
            "pbr/botaniq_wildflower_spray_normal.png",
        ] {
            assert!(
                asset_root.join(rel).is_file(),
                "W12-A Botaniq asset missing on disk: {rel}"
            );
        }
    }
}
