//! M110 — *国漫绘卷* (Guoman Stylized Wuxia) Dual Art-Style Runtime (`guoman_style.rs`).
//!
//! Loads and validates the pure-integer `rust/assets/specs/art_style_presets.json` specification
//! (with embedded compile-time fallback so unit tests pass anywhere), maintains `ActiveArtStyle`
//! synced with `UserOptions.art_style`, and smoothly applies the selected art style
//! (**`国漫绘卷` / `guoman_huijuan`** vs **`写实古韵` / `song_photoreal`**) across:
//! - Primary `DirectionalLight` (warm amber-peach raking golden-hour key vs Song photoreal sun,
//!   modulating cleanly with `TimeOfDay` & weather)
//! - `GlobalAmbientLight` (lifted cool plum-indigo painterly fill vs cool sky)
//! - `DistanceFog` & `VolumetricFog` (lavender-azure aerial mist + warm solar Mie inscatter)
//! - Camera `ColorGrading` (`AgX`, strictly enforcing `shadows == highlights` and
//!   `shadows.saturation < midtones.saturation`), `Bloom`, `Vignette`,
//!   `ContrastAdaptiveSharpening`, `Exposure`, and `AtmosphereEnvironmentMapLight`
//! - Reversible warm lantern emissive boost + hero sash & foliage chroma boost (cleanly
//!   restored bit-for-bit on revert to `写实古韵`)

use std::collections::{HashMap, HashSet};
use std::path::Path;

use bevy::{
    anti_alias::contrast_adaptive_sharpening::ContrastAdaptiveSharpening,
    camera::Exposure,
    core_pipeline::tonemapping::Tonemapping,
    light::{AtmosphereEnvironmentMapLight, VolumetricFog},
    pbr::{DistanceFog, FogFalloff},
    post_process::{bloom::Bloom, effect_stack::Vignette},
    prelude::*,
    render::view::ColorGrading,
};
use jianghu_core::user_options::ArtStyleOption;
use serde::Deserialize;

use crate::{
    SimRes,
    actors::{ActorMaterials, HeroRigMatBound, HeroRimLight, NpcVisualBody},
    interior_gi_m87::AfterlightGiState,
    textures::{
        BotaniqWindMaterial, ProceduralTextures, SongWeatheredFacadeMaterial,
        SongWetPavementMaterial,
    },
    world_render::{
        BreakableWindowVis, CameraMode, CinemaScopeState, DuskLampLight, LanternPointLight,
        SunLight, TimeOfDay,
    },
};

mod hero_surface;

/// Embedded pure-integer fallback of `rust/assets/specs/art_style_presets.json`.
pub const EMBEDDED_ART_STYLE_PRESETS_JSON: &str =
    include_str!("../../../assets/specs/art_style_presets.json");

/// Expected schema version for `art_style_presets.json`.
pub const ART_STYLE_SCHEMA_VERSION: u16 = 1;

/// Pure-integer lighting section of an art-style preset.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct LightingPreset {
    pub sun_color_rgb: [u8; 3],
    pub sun_illuminance_lux: u32,
    pub sun_elevation_deg_x10: u16,
    pub sunset_sun_color_rgb: [u8; 3],
    pub sunset_elevation_deg_x10: u16,
    pub ambient_sky_color_rgb: [u8; 3],
    pub ambient_brightness: u16,
    pub env_map_intensity_bps: u16,
    pub lantern_warmth_bps: u16,
    pub lantern_emissive_boost_bps: u16,
    pub lantern_color_rgb: [u8; 3],
}

/// Pure-integer atmosphere & fog section of an art-style preset.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct AtmospherePreset {
    pub fog_color_rgb: [u8; 3],
    pub fog_directional_rgba: [u8; 4],
    pub fog_start_m: u16,
    pub fog_end_m: u16,
    pub fog_density_bps: u16,
    pub volumetric_ambient_rgb: [u8; 3],
    pub volumetric_intensity_bps: u16,
}

/// Pure-integer color grading & post-process section of an art-style preset.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct ColorGradingPreset {
    pub tonemapping: String,
    pub exposure_ev100_x1000: u16,
    pub bloom_intensity_bps: u16,
    pub bloom_low_freq_boost_bps: u16,
    pub post_saturation_bps: u16,
    pub contrast_bps: u16,
    pub temperature_bps: i16,
    pub tint_bps: i16,
    pub shadows_gain_bps: u16,
    pub shadows_saturation_bps: u16,
    pub highlights_gain_bps: u16,
    pub highlights_saturation_bps: u16,
    pub midtones_gamma_bps: u16,
    pub midtones_saturation_bps: u16,
    pub vignette_intensity_bps: u16,
    pub cas_sharpening_bps: u16,
}

/// Pure-integer stylized shader & material contrast tuning section.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct StylizedShaderPreset {
    pub rim_light_strength_bps: u16,
    pub rim_light_power_x100: u16,
    pub rim_light_color_rgb: [u8; 3],
    pub foliage_vibrancy_bps: u16,
    pub foliage_backlit_translucency_bps: u16,
    pub glazed_tile_vibrance_bps: u16,
    pub hero_sash_chroma_bps: u16,
    pub crowd_chroma_cap_bps: u16,
    pub masonry_chroma_cap_bps: u16,
}

/// Pure-integer *河洛群侠传2* UI palette & theme section.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct UiThemePreset {
    pub dialogue_bg_rgba: [u8; 4],
    pub gold_accent_rgba: [u8; 4],
    pub choice_idle_rgba: [u8; 4],
    pub choice_highlight_rgba: [u8; 4],
    pub choice_highlight_edge_rgba: [u8; 4],
    pub text_primary_rgba: [u8; 4],
    pub text_speaker_rgba: [u8; 4],
    pub compass_bg_top_rgba: [u8; 4],
    pub compass_accent_rgba: [u8; 4],
    pub continue_key_label_zh: String,
    pub continue_key_cap: String,
    pub use_minimalist_compass: bool,
    pub use_ink_cutscene_frame: bool,
}

/// Complete declarative art-style preset (`guoman_huijuan` or `song_photoreal`).
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct ArtStylePreset {
    pub id: String,
    pub display_name_zh: String,
    pub display_name_en: String,
    pub tagline_zh: String,
    pub lighting: LightingPreset,
    pub atmosphere: AtmospherePreset,
    pub color_grading: ColorGradingPreset,
    pub stylized_shader: StylizedShaderPreset,
    pub ui_theme: UiThemePreset,
}

/// Top *十二时辰* compass strip configuration loaded from `art_style_presets.json`.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct CompassConfig {
    pub shichen_labels_zh: Vec<String>,
    pub cardinals_zh: Vec<String>,
    pub sample_display_zh: String,
}

/// Single branching RPG choice inside a *水墨国漫* story encounter.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct StoryChoiceSpec {
    pub id: String,
    pub skill_tag_zh: String,
    pub check_skill: String,
    pub check_threshold: u16,
    pub label_zh: String,
    pub result_speaker_zh: String,
    pub result_narration_zh: String,
    pub outcome_tag: String,
    pub reputation_delta: i16,
}

/// Authored Chinese narrative encounter with cutscene plate, *立绘* portrait, and choices.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct StoryEncounterSpec {
    pub id: String,
    pub title_zh: String,
    pub source_milestone: String,
    pub linked_code: String,
    pub region_id: u8,
    pub cutscene_plate: String,
    pub speaker_id: String,
    pub speaker_name_zh: String,
    pub portrait_asset: String,
    pub prompt_zh: String,
    pub choices: Vec<StoryChoiceSpec>,
}

/// Root document parsed from `rust/assets/specs/art_style_presets.json`.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct ArtStylePresetsDoc {
    pub schema_version: u16,
    pub doc_id: String,
    pub default_style_id: String,
    pub styles: Vec<ArtStylePreset>,
    pub compass_config: CompassConfig,
    pub story_encounters: Vec<StoryEncounterSpec>,
}

/// Bevy resource holding the validated *国漫绘卷* / *写实古韵* spec library.
#[derive(Resource, Clone, Debug)]
pub struct GuomanArtStyleLibrary {
    pub doc: ArtStylePresetsDoc,
    guoman_idx: usize,
    photoreal_idx: usize,
}

impl Default for GuomanArtStyleLibrary {
    fn default() -> Self {
        Self::from_json(EMBEDDED_ART_STYLE_PRESETS_JSON)
            .expect("embedded art_style_presets.json must always parse and validate")
    }
}

impl GuomanArtStyleLibrary {
    /// Parses and strictly validates an `art_style_presets.json` payload.
    pub fn from_json(raw: &str) -> Result<Self, String> {
        let doc: ArtStylePresetsDoc = serde_json::from_str(raw)
            .map_err(|err| format!("failed parsing art_style_presets.json: {err}"))?;
        validate_presets_doc(&doc)?;
        let guoman_idx = doc
            .styles
            .iter()
            .position(|s| s.id == ArtStyleOption::GuomanHuijuan.as_id())
            .ok_or_else(|| "missing `guoman_huijuan` preset".to_owned())?;
        let photoreal_idx = doc
            .styles
            .iter()
            .position(|s| s.id == ArtStyleOption::SongPhotoreal.as_id())
            .ok_or_else(|| "missing `song_photoreal` preset".to_owned())?;
        Ok(Self {
            doc,
            guoman_idx,
            photoreal_idx,
        })
    }

    /// Loads `rust/assets/specs/art_style_presets.json` from `repo_root` when present and valid,
    /// falling back gracefully to the compile-time embedded copy.
    pub fn load_from_repo_or_embedded(repo_root: &Path) -> Self {
        let path = repo_root.join("rust/assets/specs/art_style_presets.json");
        if let Ok(raw) = std::fs::read_to_string(&path) {
            match Self::from_json(&raw) {
                Ok(lib) => return lib,
                Err(err) => {
                    eprintln!(
                        "[guoman_style] warning: invalid `{}` ({err}); falling back to embedded preset",
                        path.display()
                    );
                }
            }
        }
        Self::default()
    }

    #[inline]
    pub fn preset(&self, style: ArtStyleOption) -> &ArtStylePreset {
        match style {
            ArtStyleOption::GuomanHuijuan => &self.doc.styles[self.guoman_idx],
            ArtStyleOption::SongPhotoreal => &self.doc.styles[self.photoreal_idx],
        }
    }

    #[inline]
    pub fn guoman(&self) -> &ArtStylePreset {
        &self.doc.styles[self.guoman_idx]
    }

    #[inline]
    pub fn photoreal(&self) -> &ArtStylePreset {
        &self.doc.styles[self.photoreal_idx]
    }

    #[inline]
    pub fn compass(&self) -> &CompassConfig {
        &self.doc.compass_config
    }

    #[inline]
    pub fn encounters(&self) -> &[StoryEncounterSpec] {
        &self.doc.story_encounters
    }

    pub fn encounter_index_by_id(&self, id: &str) -> Option<usize> {
        self.doc.story_encounters.iter().position(|e| e.id == id)
    }
}

/// Validates schema version, bounds, required styles/encounters, and AgX `shadows == highlights`
/// continuity invariants across every preset in `art_style_presets.json`.
pub fn validate_presets_doc(doc: &ArtStylePresetsDoc) -> Result<(), String> {
    if doc.schema_version != ART_STYLE_SCHEMA_VERSION {
        return Err(format!(
            "unsupported schema_version {} (expected {ART_STYLE_SCHEMA_VERSION})",
            doc.schema_version
        ));
    }
    if doc.doc_id.trim().is_empty() {
        return Err("doc_id must not be empty".to_owned());
    }
    if ArtStyleOption::from_id(&doc.default_style_id).is_err() {
        return Err(format!(
            "invalid default_style_id `{}`",
            doc.default_style_id
        ));
    }
    if doc.styles.len() < 2 {
        return Err("styles must contain at least guoman_huijuan and song_photoreal".to_owned());
    }

    for style in &doc.styles {
        validate_single_preset(style)?;
    }

    for required in [
        ArtStyleOption::GuomanHuijuan.as_id(),
        ArtStyleOption::SongPhotoreal.as_id(),
    ] {
        if !doc.styles.iter().any(|s| s.id == required) {
            return Err(format!("missing required art style preset `{required}`"));
        }
    }

    if doc.compass_config.shichen_labels_zh.len() != 12 {
        return Err(format!(
            "compass_config.shichen_labels_zh must have 12 entries (got {})",
            doc.compass_config.shichen_labels_zh.len()
        ));
    }
    if doc.compass_config.cardinals_zh.len() != 4 {
        return Err(format!(
            "compass_config.cardinals_zh must have 4 entries (got {})",
            doc.compass_config.cardinals_zh.len()
        ));
    }
    if doc.story_encounters.len() < 3 {
        return Err(format!(
            "story_encounters must have at least 3 encounters (got {})",
            doc.story_encounters.len()
        ));
    }
    for enc in &doc.story_encounters {
        if enc.id.is_empty()
            || enc.title_zh.is_empty()
            || enc.cutscene_plate.is_empty()
            || enc.portrait_asset.is_empty()
            || enc.choices.is_empty()
        {
            return Err(format!(
                "story encounter `{}` is missing required fields or choices",
                enc.id
            ));
        }
    }
    Ok(())
}

fn validate_single_preset(p: &ArtStylePreset) -> Result<(), String> {
    let l = &p.lighting;
    if !(1_000..=150_000).contains(&l.sun_illuminance_lux) {
        return Err(format!(
            "preset `{}` sun_illuminance_lux={} out of bounds",
            p.id, l.sun_illuminance_lux
        ));
    }
    if !(50..=850).contains(&l.sun_elevation_deg_x10)
        || !(50..=600).contains(&l.sunset_elevation_deg_x10)
    {
        return Err(format!("preset `{}` sun elevation out of bounds", p.id));
    }
    if !(10..=2_000).contains(&l.ambient_brightness) {
        return Err(format!(
            "preset `{}` ambient_brightness={} out of bounds",
            p.id, l.ambient_brightness
        ));
    }
    if !(1_000..=30_000).contains(&l.env_map_intensity_bps)
        || !(5_000..=25_000).contains(&l.lantern_warmth_bps)
        || !(5_000..=25_000).contains(&l.lantern_emissive_boost_bps)
    {
        return Err(format!("preset `{}` lighting bps out of bounds", p.id));
    }

    let a = &p.atmosphere;
    if !(10..=2_000).contains(&a.fog_start_m)
        || !(50..=10_000).contains(&a.fog_end_m)
        || a.fog_start_m >= a.fog_end_m
    {
        return Err(format!(
            "preset `{}` fog range {}..{} invalid",
            p.id, a.fog_start_m, a.fog_end_m
        ));
    }
    if a.volumetric_intensity_bps > 5_000 {
        return Err(format!(
            "preset `{}` volumetric_intensity_bps={} out of bounds",
            p.id, a.volumetric_intensity_bps
        ));
    }

    let cg = &p.color_grading;
    if cg.tonemapping != "AgX" {
        return Err(format!(
            "preset `{}` tonemapping `{}` must be `AgX`",
            p.id, cg.tonemapping
        ));
    }
    if !(8_000..=16_000).contains(&cg.exposure_ev100_x1000) {
        return Err(format!(
            "preset `{}` exposure_ev100_x1000={} out of bounds",
            p.id, cg.exposure_ev100_x1000
        ));
    }
    if cg.bloom_intensity_bps > 10_000
        || cg.bloom_low_freq_boost_bps > 10_000
        || cg.vignette_intensity_bps > 6_000
        || cg.cas_sharpening_bps > 10_000
    {
        return Err(format!("preset `{}` post-process bps out of bounds", p.id));
    }
    if !(5_000..=16_000).contains(&cg.post_saturation_bps)
        || !(5_000..=16_000).contains(&cg.contrast_bps)
        || !(-3_000..=3_000).contains(&cg.temperature_bps)
        || !(-3_000..=3_000).contains(&cg.tint_bps)
        || !(5_000..=16_000).contains(&cg.shadows_gain_bps)
        || !(5_000..=16_000).contains(&cg.shadows_saturation_bps)
        || !(5_000..=15_000).contains(&cg.midtones_gamma_bps)
        || !(5_000..=16_000).contains(&cg.midtones_saturation_bps)
    {
        return Err(format!("preset `{}` color_grading bps out of bounds", p.id));
    }
    // Critical Bevy 0.20.1 sectional AgX lower-transition continuity invariant!
    if cg.shadows_gain_bps != cg.highlights_gain_bps {
        return Err(format!(
            "preset `{}` breaches AgX continuity: shadows_gain_bps ({}) != highlights_gain_bps ({})",
            p.id, cg.shadows_gain_bps, cg.highlights_gain_bps
        ));
    }
    if cg.shadows_saturation_bps != cg.highlights_saturation_bps {
        return Err(format!(
            "preset `{}` breaches AgX continuity: shadows_saturation_bps ({}) != highlights_saturation_bps ({})",
            p.id, cg.shadows_saturation_bps, cg.highlights_saturation_bps
        ));
    }
    if cg.shadows_saturation_bps >= cg.midtones_saturation_bps {
        return Err(format!(
            "preset `{}` breaches tonal saturation hierarchy: shadows_saturation_bps ({}) >= midtones_saturation_bps ({})",
            p.id, cg.shadows_saturation_bps, cg.midtones_saturation_bps
        ));
    }
    Ok(())
}

/// Active runtime art-style resource synced with `UserOptions.art_style`.
#[derive(Resource, Clone, Copy, Debug)]
pub struct ActiveArtStyle {
    pub style: ArtStyleOption,
    /// Smoothly blended weight (`0.0` = `SongPhotoreal`, `1.0` = `GuomanHuijuan`).
    pub guoman_blend: f32,
    /// When true, snaps `guoman_blend` immediately on the next `apply_art_style_preset` run.
    pub snap_next: bool,
}

impl Default for ActiveArtStyle {
    fn default() -> Self {
        Self::new(ArtStyleOption::GuomanHuijuan)
    }
}

impl ActiveArtStyle {
    pub fn new(style: ArtStyleOption) -> Self {
        let blend = match style {
            ArtStyleOption::GuomanHuijuan => 1.0,
            ArtStyleOption::SongPhotoreal => 0.0,
        };
        Self {
            style,
            guoman_blend: blend,
            snap_next: true,
        }
    }

    pub fn set_style(&mut self, style: ArtStyleOption, snap: bool) {
        self.style = style;
        if snap {
            self.snap_next = true;
        }
    }

    pub fn toggle(&mut self) -> ArtStyleOption {
        self.style = self.style.cycle();
        self.style
    }
}

/// Caches baseline material properties once so `国漫绘卷` contrast/emissive/chroma/translucency
/// adjustments revert bit-for-bit when switching back to `写实古韵` (`song_photoreal`), and keeps
/// signboard plaques & carved transom windows clamped against daytime whiteout across all 31 regions.
#[derive(Resource, Default)]
pub struct ArtStyleMaterialBaselines {
    last_applied_blend: Option<f32>,
    last_day_bucket: Option<i32>,
    last_std_mat_count: usize,
    last_facade_mat_count: usize,
    last_wind_mat_count: usize,
    last_wet_mat_count: usize,
    last_npc_count: usize,
    last_window_count: usize,
    hero_ids: HashSet<AssetId<StandardMaterial>>,
    hero_surfaces: HashMap<AssetId<StandardMaterial>, hero_surface::Surface>,
    wet_pavement_bases: HashMap<AssetId<SongWetPavementMaterial>, Color>,
    paving_std_bases: HashMap<AssetId<StandardMaterial>, Color>,
    foliage_bases: HashMap<AssetId<BotaniqWindMaterial>, (Color, LinearRgba, f32)>,
    foliage_std_bases: HashMap<AssetId<StandardMaterial>, (Color, LinearRgba, f32)>,
    facade_bases: HashMap<AssetId<SongWeatheredFacadeMaterial>, (Color, f32, f32, bool)>,
    glazed_std_bases: HashMap<AssetId<StandardMaterial>, (Color, f32, f32)>,
    masonry_std_bases: HashMap<AssetId<StandardMaterial>, Color>,
    crowd_std_bases: HashMap<AssetId<StandardMaterial>, Color>,
    signage_bases: HashMap<AssetId<StandardMaterial>, (Color, LinearRgba, f32, f32)>,
    window_pane_bases: HashMap<AssetId<StandardMaterial>, (Color, LinearRgba, f32, f32)>,
    lantern_emissive_bases: HashMap<AssetId<StandardMaterial>, LinearRgba>,
}

#[inline]
pub fn bps_f32(bps: u16) -> f32 {
    f32::from(bps) * 0.0001
}

#[inline]
pub fn bps_signed_f32(bps: i16) -> f32 {
    f32::from(bps) * 0.0001
}

#[inline]
pub fn rgb_u8_to_vec3(rgb: [u8; 3]) -> Vec3 {
    Vec3::new(
        f32::from(rgb[0]) / 255.0,
        f32::from(rgb[1]) / 255.0,
        f32::from(rgb[2]) / 255.0,
    )
}

#[inline]
pub fn rgba_u8_to_color(rgba: [u8; 4]) -> Color {
    Color::srgba(
        f32::from(rgba[0]) / 255.0,
        f32::from(rgba[1]) / 255.0,
        f32::from(rgba[2]) / 255.0,
        f32::from(rgba[3]) / 255.0,
    )
}

#[inline]
fn lerp_f32(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

#[inline]
fn lerp_vec3(a: Vec3, b: Vec3, t: f32) -> Vec3 {
    a.lerp(b, t)
}

/// Builds a Bevy `0.20.1` `ColorGrading` interpolated cleanly between `photoreal` (`w = 0.0`)
/// and `guoman` (`w = 1.0`), strictly preserving `shadows == highlights` and
/// `shadows.saturation < midtones.saturation` at every blend value `w in [0.0, 1.0]`.
pub fn build_blended_color_grading(
    photoreal: &ColorGradingPreset,
    guoman: &ColorGradingPreset,
    w: f32,
) -> ColorGrading {
    let t = w.clamp(0.0, 1.0);
    let mut grade = ColorGrading::default();
    grade.global.post_saturation = lerp_f32(
        bps_f32(photoreal.post_saturation_bps),
        bps_f32(guoman.post_saturation_bps),
        t,
    );
    grade.global.temperature = lerp_f32(
        bps_signed_f32(photoreal.temperature_bps),
        bps_signed_f32(guoman.temperature_bps),
        t,
    );
    grade.global.tint = lerp_f32(
        bps_signed_f32(photoreal.tint_bps),
        bps_signed_f32(guoman.tint_bps),
        t,
    );
    grade.shadows.contrast = 1.005;
    grade.shadows.gain = lerp_f32(
        bps_f32(photoreal.shadows_gain_bps),
        bps_f32(guoman.shadows_gain_bps),
        t,
    );
    grade.shadows.saturation = lerp_f32(
        bps_f32(photoreal.shadows_saturation_bps),
        bps_f32(guoman.shadows_saturation_bps),
        t,
    );
    // Strict lower-transition continuity invariant for Bevy 0.20.1 AgX sectional grading!
    grade.highlights = grade.shadows;
    grade.midtones.contrast = lerp_f32(
        bps_f32(photoreal.contrast_bps),
        bps_f32(guoman.contrast_bps),
        t,
    );
    grade.midtones.gamma = lerp_f32(
        bps_f32(photoreal.midtones_gamma_bps),
        bps_f32(guoman.midtones_gamma_bps),
        t,
    );
    grade.midtones.saturation = lerp_f32(
        bps_f32(photoreal.midtones_saturation_bps),
        bps_f32(guoman.midtones_saturation_bps),
        t,
    );
    grade
}

/// Wave-11 (`RC-3`): Calibrates lantern point-light chromaticity into natural warm Song beeswax
/// candlelight (`~[1.0, 0.80, 0.58]`), neutralizing raw red-orange preset values (`[255, 112, 68]`)
/// that drove `a* = +10.1..+18.8` indoor magenta/red color cast across 8/8 failing Living-Day rooms.
#[inline]
#[must_use]
pub fn calibrate_beeswax_lantern_rgb(raw_rgb: Vec3) -> Vec3 {
    let r = raw_rgb.x.clamp(0.80, 1.0);
    let g = raw_rgb.y.max(r * 0.79).clamp(0.68, 0.90);
    let b = raw_rgb.z.max(r * 0.56).clamp(0.46, 0.70);
    Vec3::new(r, g, b)
}

/// Computes smooth outdoor daylight attenuation (`0.0` at night/indoors/tomb, `1.0` in full sun)
/// uniformly across all 31 Song regions (`R01–R31`).
#[inline]
pub fn compute_outdoor_daylight_fade(
    in_tomb: bool,
    is_indoors: bool,
    has_sim: bool,
    sun_lux: f32,
) -> f32 {
    if !in_tomb && !is_indoors && has_sim {
        let t = ((sun_lux - 7_000.0) / 23_000.0).clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    } else {
        0.0
    }
}

/// Maximum sRGB channel permitted on signboard plaques (`204 / 255 = 0.80`) so bright sunlight
/// + AgX + Guoman contrast never clips shop calligraphy to blank white (`peak RGB < 235`).
pub const SIGNBOARD_MAX_SRGB: f32 = 0.80;
/// Minimum roughness for signboard plaques (`>= 0.76`) to suppress grazing solar glare.
pub const SIGNBOARD_MIN_ROUGHNESS: f32 = 0.76;
/// Maximum dielectric reflectance for signboard plaques (`<= 0.22`).
pub const SIGNBOARD_MAX_REFLECTANCE: f32 = 0.22;

/// Clamps signboard plaque albedo, emissive, roughness, and reflectance so plaques across Qinghe
/// and all 31 regions retain legible calligraphy without specular or emissive whiteout.
#[inline]
pub fn clamp_signboard_surface(
    base_color: Color,
    emissive: LinearRgba,
    roughness: f32,
    reflectance: f32,
    day_strength: f32,
    dusk_sq: f32,
) -> (Color, LinearRgba, f32, f32) {
    let s = base_color.to_srgba();
    let clamped_col = Color::srgba(
        s.red.min(SIGNBOARD_MAX_SRGB),
        s.green.min(SIGNBOARD_MAX_SRGB),
        s.blue.min(SIGNBOARD_MAX_SRGB),
        s.alpha,
    );
    let em_scale =
        lerp_f32(0.18, 0.95, dusk_sq.clamp(0.0, 1.0)) * (1.0 - day_strength.clamp(0.0, 1.0) * 0.72);
    let max_em = lerp_f32(0.045, 0.012, day_strength.clamp(0.0, 1.0));
    let clamped_em = LinearRgba::new(
        (emissive.red * em_scale).min(max_em),
        (emissive.green * em_scale).min(max_em),
        (emissive.blue * em_scale).min(max_em),
        emissive.alpha,
    );
    (
        clamped_col,
        clamped_em,
        roughness.max(SIGNBOARD_MIN_ROUGHNESS),
        reflectance.min(SIGNBOARD_MAX_REFLECTANCE),
    )
}

/// Clamps carved lattice transom/breakable window panes so daytime sunlight never combines with
/// unattenuated lantern-grade emissive to create blown-white fascia rectangles above doorways.
#[inline]
pub fn clamp_window_transom_surface(
    base_color: Color,
    emissive: LinearRgba,
    roughness: f32,
    reflectance: f32,
    day_strength: f32,
    dusk_sq: f32,
) -> (Color, LinearRgba, f32, f32) {
    let s = base_color.to_srgba();
    let clamped_col = Color::srgba(
        s.red.min(0.76),
        s.green.min(0.74),
        s.blue.min(0.68),
        s.alpha,
    );
    let d = day_strength.clamp(0.0, 1.0);
    let dusk = dusk_sq.clamp(0.0, 1.0);
    let em_scale = lerp_f32(0.06, 0.56, dusk) * (1.0 - d * 0.72);
    let max_em = lerp_f32(1.05, 0.14, d);
    let clamped_em = LinearRgba::new(
        (emissive.red * em_scale).min(max_em),
        (emissive.green * em_scale).min(max_em),
        (emissive.blue * em_scale).min(max_em),
        emissive.alpha,
    );
    (
        clamped_col,
        clamped_em,
        roughness.max(0.78),
        reflectance.min(0.20),
    )
}

/// Scales chroma around Rec.709 sRGB luminance without crushing shadows or clipping highlights.
fn boost_srgb_chroma(base: Color, chroma_scale: f32) -> Color {
    if (chroma_scale - 1.0).abs() < 1e-4 {
        return base;
    }
    let s = base.to_srgba();
    let luma = 0.2126 * s.red + 0.7152 * s.green + 0.0722 * s.blue;
    Color::srgba(
        (luma + (s.red - luma) * chroma_scale).clamp(0.0, 1.0),
        (luma + (s.green - luma) * chroma_scale).clamp(0.0, 1.0),
        (luma + (s.blue - luma) * chroma_scale).clamp(0.0, 1.0),
        s.alpha,
    )
}

/// Maximum sRGB channel target for untextured hero material focal lift (`0.86` -> `< 220/255`)
/// so `AgX` + Guoman sunlit rim lift achieves clear figure-ground pop with zero `>245` whiteout (`ADV-01`).
pub const HERO_FOCAL_MAX_SRGB: f32 = 0.86;

/// Converts an sRGB `Color` to exact D65 CIE `L*` perceptual lightness (`0.0..=100.0`).
#[allow(dead_code)]
#[inline]
pub fn srgb_to_cie_lab_lstar(color: Color) -> f32 {
    let s = color.to_srgba();
    let to_lin = |c: f32| {
        let c = c.clamp(0.0, 1.0);
        if c <= 0.04045 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    };
    let y = 0.2126 * to_lin(s.red) + 0.7152 * to_lin(s.green) + 0.0722 * to_lin(s.blue);
    let fy = if y > 0.008_856 {
        y.cbrt()
    } else {
        7.787 * y + (16.0 / 116.0)
    };
    (116.0 * fy - 16.0).clamp(0.0, 100.0)
}

/// Applies reversible figure-ground value & sunlit rim separation to hero actor materials
/// across BOTH `SongPhotoreal` (`w = 0.0`, subtle physical daylight bounce/rim separation) and
/// `GuomanHuijuan` (`w = 1.0`, richer warm silk-scroll rim separation; `ADV-01`/`A2`).
///
/// Textured surfaces receive the actual scene and hero rim lights. Preserve their
/// reflectance and authored emission so a constant fill cannot wash out the weave.
/// Retain the stylized fallback for flat swatches.
#[inline]
pub fn apply_hero_focal_value_lift(
    base_color: Color,
    base_emissive: LinearRgba,
    has_base_texture: bool,
    rim_rgb: Vec3,
    rim_strength: f32,
    w: f32,
) -> (Color, LinearRgba) {
    let t = w.clamp(0.0, 1.0);
    if has_base_texture {
        return (base_color, base_emissive);
    }
    // Keep subtle physical sky-bounce separation active at `w = 0.0` (SongPhotoreal) while
    // preserving a strong, distinct Guoman silk-scroll lift at `w = 1.0`.
    let eff_t = lerp_f32(0.46, 1.0, t);
    let s = base_color.to_srgba();
    let lifted = {
        let lift = 0.14 * eff_t;
        let gain = 1.0 + 0.18 * eff_t;
        Color::srgba(
            (s.red * gain + lift * (0.94 + 0.12 * rim_rgb.x)).min(HERO_FOCAL_MAX_SRGB.max(s.red)),
            (s.green * gain + lift * (0.92 + 0.10 * rim_rgb.y))
                .min(HERO_FOCAL_MAX_SRGB.max(s.green)),
            (s.blue * gain + lift * (0.86 + 0.08 * rim_rgb.z)).min(HERO_FOCAL_MAX_SRGB.max(s.blue)),
            s.alpha,
        )
    };
    let rim_lift =
        (lerp_f32(0.24, 0.28, t) + rim_strength.clamp(0.0, 1.0) * 0.76) * lerp_f32(0.84, 1.0, t);
    let emissive = LinearRgba::new(
        (base_emissive.red + rim_rgb.x * rim_lift).min(0.62),
        (base_emissive.green + rim_rgb.y * rim_lift * 0.95).min(0.58),
        (base_emissive.blue + rim_rgb.z * rim_lift * 0.88).min(0.52),
        base_emissive.alpha,
    );
    (lifted, emissive)
}

/// Calms outdoor cobblestone/flagstone ground planes across BOTH `SongPhotoreal` (`w = 0.0`, subtle
/// weathered-stone albedo grounding `0.80x`) and `GuomanHuijuan` (`w = 1.0`, ink-scroll slate `0.72x`)
/// for crisp hero figure-ground separation with deterministic toggle reversibility (`ADV-01`/`A2`).
#[inline]
pub fn apply_pavement_grounding(base_color: Color, masonry_chroma_cap: f32, w: f32) -> Color {
    let t = w.clamp(0.0, 1.0);
    let chroma_cap = lerp_f32(0.92, masonry_chroma_cap, t);
    let calmed = boost_srgb_chroma(base_color, chroma_cap);
    let s = calmed.to_srgba();
    let val_scale = lerp_f32(0.80, 0.72, t);
    let blue_bias = lerp_f32(1.0, 1.02, t);
    Color::srgba(
        (s.red * val_scale).clamp(0.0, 1.0),
        (s.green * val_scale).clamp(0.0, 1.0),
        (s.blue * (val_scale * blue_bias)).clamp(0.0, 1.0),
        s.alpha,
    )
}

#[derive(bevy::ecs::system::SystemParam)]
pub struct ArtStyleMaterialParams<'w, 's> {
    baselines: Option<ResMut<'w, ArtStyleMaterialBaselines>>,
    actors: Option<Res<'w, ActorMaterials>>,
    tex: Option<Res<'w, ProceduralTextures>>,
    std_mats: Option<ResMut<'w, Assets<StandardMaterial>>>,
    wind_mats: Option<ResMut<'w, Assets<BotaniqWindMaterial>>>,
    facade_mats: Option<ResMut<'w, Assets<SongWeatheredFacadeMaterial>>>,
    wet_mats: Option<ResMut<'w, Assets<SongWetPavementMaterial>>>,
    npc_bodies: Query<'w, 's, &'static NpcVisualBody>,
    breakable_windows: Query<
        'w,
        's,
        &'static MeshMaterial3d<StandardMaterial>,
        (With<BreakableWindowVis>, Without<HeroRigMatBound>),
    >,
    // The wardrobe supplies explicit accents. The imported rig also
    // contains bare pigments (lashes, tongue, enamel, hair and bronze)
    // lit by vertex colour and the scene. A missing albedo map does
    // not make any of them an emissive trim.
    hero_rig_mats: Query<
        'w,
        's,
        &'static MeshMaterial3d<StandardMaterial>,
        (
            With<HeroRigMatBound>,
            Without<bevy::mesh::skinning::SkinnedMesh>,
        ),
    >,
}

#[derive(bevy::ecs::system::SystemParam)]
pub struct ArtStyleWorldContext<'w> {
    time: Option<Res<'w, Time>>,
    tod: Option<Res<'w, TimeOfDay>>,
    sim_res: Option<Res<'w, SimRes>>,
    cam_mode: Option<Res<'w, CameraMode>>,
    rig: Option<Res<'w, crate::CameraRig>>,
    cinema: Option<Res<'w, CinemaScopeState>>,
    gi_state: Option<Res<'w, AfterlightGiState>>,
}

/// Live Bevy `Update` system applying the active *国漫绘卷* / *写实古韵* preset smoothly to
/// directional sunlight, ambient sky fill, distance/volumetric fog, AgX color grading, bloom,
/// vignette, CAS sharpening, exposure, lantern warmth, and hero sash / foliage vibrancy.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn apply_art_style_preset(
    library: Res<GuomanArtStyleLibrary>,
    mut active: ResMut<ActiveArtStyle>,
    ctx: ArtStyleWorldContext,
    mut ambient: Option<ResMut<GlobalAmbientLight>>,
    mut sun_q: Query<(&mut DirectionalLight, &mut Transform), With<SunLight>>,
    mut fallback_sun_q: Query<(&mut DirectionalLight, &mut Transform), Without<SunLight>>,
    mut cam_q: Query<
        (
            Option<&mut ColorGrading>,
            Option<&mut Tonemapping>,
            Option<&mut DistanceFog>,
            Option<&mut Bloom>,
            Option<&mut Vignette>,
            Option<&mut ContrastAdaptiveSharpening>,
            Option<&mut Exposure>,
            Option<&mut VolumetricFog>,
            Option<&mut AtmosphereEnvironmentMapLight>,
            Has<IsDefaultUiCamera>,
            Has<bevy::anti_alias::taa::TemporalAntiAliasing>,
        ),
        crate::character_ui::preview::WorldView,
    >,
    mut lantern_lights_q: Query<
        (
            &LanternPointLight,
            &mut PointLight,
            Option<&GlobalTransform>,
            Option<&Visibility>,
        ),
        (Without<DuskLampLight>, Without<HeroRimLight>),
    >,
    mut dusk_lights_q: Query<
        (
            &DuskLampLight,
            &mut PointLight,
            Option<&GlobalTransform>,
            Option<&Visibility>,
        ),
        (Without<LanternPointLight>, Without<HeroRimLight>),
    >,
    mut rim_lights_q: Query<
        &mut PointLight,
        (
            With<HeroRimLight>,
            Without<LanternPointLight>,
            Without<DuskLampLight>,
        ),
    >,
    mut mat_params: ArtStyleMaterialParams,
) {
    let target_w = match active.style {
        ArtStyleOption::GuomanHuijuan => 1.0_f32,
        ArtStyleOption::SongPhotoreal => 0.0_f32,
    };
    let dt = ctx.time.as_deref().map_or(0.0, |t| t.delta_secs());
    if active.snap_next || dt <= 0.0 {
        active.guoman_blend = target_w;
        active.snap_next = false;
    } else {
        let rate = (dt * 6.5).clamp(0.0, 1.0);
        active.guoman_blend += (target_w - active.guoman_blend) * rate;
        if (target_w - active.guoman_blend).abs() < 0.002 {
            active.guoman_blend = target_w;
        }
    }
    let w = active.guoman_blend.clamp(0.0, 1.0);

    let lens = ctx
        .rig
        .as_ref()
        .map(|rig| rig.combat_lens)
        .unwrap_or_default();
    let tavern = lens == crate::lighting::rooms::CombatLens::Tavern;
    let photo = library.photoreal();
    let guoman = library.guoman();

    let p = ctx.tod.as_deref().map_or(0.0, |t| t.phase.clamp(0.0, 1.0));
    let sunset = (1.0 - ((p - 0.52) / 0.48).abs()).clamp(0.0, 1.0);
    let dusk_sq = p * p;

    let sim_opt = ctx.sim_res.as_deref().map(|s| &s.0);
    let in_tomb = sim_opt.is_some_and(crate::tomb_render::is_subterranean_active);
    let is_indoors = sim_opt.is_some_and(|s| s.player.is_indoors);
    let in_linan =
        sim_opt.is_some_and(|s| jianghu_world::linan::SITE.contains(s.player.x_mm, s.player.z_mm));
    let cam_is_archviz = ctx
        .cam_mode
        .as_deref()
        .is_some_and(|m| *m == CameraMode::ArchVizPerspective);
    let cinema_active = ctx.cinema.as_deref().is_some_and(|c| c.active);
    let under_blind = match (
        sim_opt,
        ctx.rig.as_deref(),
        ctx.cam_mode.as_deref(),
        ctx.cinema.as_deref(),
    ) {
        (Some(sim), Some(rig), Some(mode), Some(cin)) => {
            crate::confectionery::lens::at_counter_lens(sim, rig, mode, cin)
        }
        _ => false,
    };

    let weather_regime = sim_opt
        .map(|s| s.weather.regime)
        .unwrap_or(jianghu_sim::WeatherRegime::ClearSunlit);
    let is_afterglow = weather_regime == jianghu_sim::WeatherRegime::GoldenAfterglow;
    let fog_fac = sim_opt.map_or(0.0, |s| f32::from(s.weather.fog_density_bps) * 0.0001);
    let (w_sun_mul, w_amb_tint, w_fog_tint): (f32, Vec3, Vec3) = match weather_regime {
        jianghu_sim::WeatherRegime::ClearSunlit => (1.00, Vec3::ONE, Vec3::ONE),
        jianghu_sim::WeatherRegime::MountainMist => (
            0.90,
            Vec3::new(0.94, 0.98, 1.04),
            Vec3::new(0.90, 0.95, 1.02),
        ),
        jianghu_sim::WeatherRegime::JiangnanRain => (
            0.80,
            Vec3::new(0.88, 0.94, 1.04),
            Vec3::new(0.76, 0.84, 0.94),
        ),
        jianghu_sim::WeatherRegime::AlpineSnow => (
            0.86,
            Vec3::new(0.92, 0.96, 1.06),
            Vec3::new(0.90, 0.95, 1.04),
        ),
        jianghu_sim::WeatherRegime::MonsoonSquall => (
            0.74,
            Vec3::new(0.84, 0.92, 1.02),
            Vec3::new(0.70, 0.80, 0.90),
        ),
        jianghu_sim::WeatherRegime::GoldenAfterglow => (
            1.04,
            Vec3::new(1.06, 0.99, 0.92),
            Vec3::new(1.05, 0.95, 0.86),
        ),
    };
    let reg_tint = sim_opt
        .map(|s| Vec3::from_array(s.active_region.atmosphere_tint_rgb()))
        .unwrap_or(Vec3::ONE);
    let base_lux = lerp_f32(
        photo.lighting.sun_illuminance_lux as f32,
        guoman.lighting.sun_illuminance_lux as f32,
        w,
    );
    let sun_lux = (base_lux * (1.0 - p).powf(1.24) + 3_800.0 * p) * w_sun_mul;
    // Across all 31 Song regions (R01–R31), outdoor streets, canals and awnings share the sky
    // opening. Use the actual weather-adjusted sun on this frame to fade excessive daytime lamp
    // glow and bloom uniformly across the realm while keeping warm flame at dusk/rain/indoors.
    let day_strength =
        compute_outdoor_daylight_fade(in_tomb, is_indoors, sim_opt.is_some(), sun_lux);
    let day = w * day_strength;

    // 1. Camera color grading (`AgX`), bloom, vignette, CAS, exposure, fog, IBL
    let blended_grade = build_blended_color_grading(&photo.color_grading, &guoman.color_grading, w);
    let ev_photo = f32::from(photo.color_grading.exposure_ev100_x1000) * 0.001;
    let ev_guoman = f32::from(guoman.color_grading.exposure_ev100_x1000) * 0.001;
    let ev_delta = (ev_guoman - ev_photo) * w;

    for (
        grade_opt,
        tone_opt,
        fog_opt,
        bloom_opt,
        vig_opt,
        cas_opt,
        exp_opt,
        vfog_opt,
        ibl_opt,
        player_view,
        has_taa,
    ) in &mut cam_q
    {
        let under_blind = under_blind && player_view;
        let exterior_fog = !player_view
            || ctx
                .rig
                .as_ref()
                .is_none_or(|rig| rig.air == crate::framing::ViewAir::Outdoors);
        if let Some(mut grade) = grade_opt {
            *grade = blended_grade.clone();
            if sim_opt.is_some() {
                // Wave-11 (`RC-3`): Trim excess amber `b*` saturation outdoors (`p90_b* <= 26.0`)
                // and counter warm-wood/lantern red `a*` drift indoors (`|a*| <= 7.0`) via global
                // white-balance/saturation while preserving exact sectional `shadows`/`midtones`!
                grade.global.post_saturation = 1.0 + (grade.global.post_saturation - 1.0) * 0.60;
                grade.global.temperature *= 0.60;
                if is_indoors {
                    grade.global.tint = (grade.global.tint + 0.024).clamp(-0.08, 0.06);
                    grade.global.temperature =
                        (grade.global.temperature - 0.016).clamp(-0.08, 0.08);
                }
            }
            if under_blind {
                // Start from the current blend on every present. Never stack
                // the close treatment or restore a stale style on release.
                grade.shadows.contrast = 1.025;
                grade.shadows.gain *= 0.938;
                grade.shadows.saturation *= 0.94;
                grade.highlights = grade.shadows;
                grade.midtones.contrast *= 0.986;
                grade.midtones.saturation *= 0.94;
            }
            if player_view && tavern {
                grade.global.temperature =
                    (grade.global.temperature - (0.012 + 0.008 * w)).clamp(-0.09, 0.08);
                grade.global.tint = (grade.global.tint + (0.006 + 0.004 * w)).clamp(-0.08, 0.08);
                grade.global.post_saturation *= 0.97;
            }
        }
        if let Some(mut tone) = tone_opt {
            *tone = Tonemapping::AgX;
        }
        if let Some(mut cas) = cas_opt {
            cas.enabled = true;
            cas.denoise = true;
            cas.sharpening_strength = lerp_f32(
                bps_f32(photo.color_grading.cas_sharpening_bps),
                bps_f32(guoman.color_grading.cas_sharpening_bps),
                w,
            );
            if under_blind {
                cas.sharpening_strength = cas.sharpening_strength.min(0.25);
            } else if has_taa {
                // Wave-12 (`M120`): Post-TAA brushwork crispness floor (`0.48`) preserves Song
                // ink-wash edges on TAA cameras without altering non-TAA cameras or close portraits.
                cas.sharpening_strength = cas.sharpening_strength.max(0.48);
            }
        }
        if exterior_fog && let Some(mut vfog) = vfog_opt {
            let vrgb = lerp_vec3(
                rgb_u8_to_vec3(photo.atmosphere.volumetric_ambient_rgb),
                rgb_u8_to_vec3(guoman.atmosphere.volumetric_ambient_rgb),
                w,
            );
            vfog.ambient_color = Color::srgb(vrgb.x, vrgb.y, vrgb.z);
            vfog.ambient_intensity = lerp_f32(
                bps_f32(photo.atmosphere.volumetric_intensity_bps),
                bps_f32(guoman.atmosphere.volumetric_intensity_bps),
                w,
            );
        }

        if in_tomb {
            continue;
        }

        if let Some(mut bloom) = bloom_opt {
            let base_bloom = lerp_f32(
                bps_f32(photo.color_grading.bloom_intensity_bps),
                bps_f32(guoman.color_grading.bloom_intensity_bps),
                w,
            );
            let cinema_bloom = if cinema_active { 0.032 } else { 0.0 };
            let afterglow_bloom = if is_afterglow { 0.025 } else { 0.0 };
            let mut intensity = base_bloom + p * 0.08 + afterglow_bloom + cinema_bloom;
            if under_blind {
                intensity *= 0.41;
            }
            if in_linan {
                intensity *= 0.68;
            }
            bloom.intensity = intensity * (1.0 - day * if under_blind { 0.39 } else { 0.53 });
            bloom.low_frequency_boost = lerp_f32(
                bps_f32(photo.color_grading.bloom_low_freq_boost_bps),
                bps_f32(guoman.color_grading.bloom_low_freq_boost_bps),
                w,
            );
        }

        if let Some(mut vig) = vig_opt {
            let base_vig = lerp_f32(
                bps_f32(photo.color_grading.vignette_intensity_bps),
                bps_f32(guoman.color_grading.vignette_intensity_bps),
                w,
            );
            vig.intensity = if under_blind {
                0.235
            } else if cinema_active {
                (base_vig + 0.045).clamp(0.05, 0.35)
            } else {
                (base_vig + dusk_sq * 0.045).clamp(0.05, 0.32)
            };
        }

        if let Some(mut exp) = exp_opt {
            if let (Some(_sim), Some(gi)) = (sim_opt, ctx.gi_state.as_deref()) {
                let mut ev = gi.calibrated_ev100;
                if in_linan {
                    ev += 0.25 * (1.0 - dusk_sq);
                }
                exp.ev100 = ev + ev_delta;
            } else {
                exp.ev100 = lerp_f32(ev_photo, ev_guoman, w) - p * 1.85;
            }
            if !in_linan {
                exp.ev100 += day * if under_blind { 0.11 } else { 0.24 };
            }
            if player_view {
                exp.ev100 -= lens.lift_ev();
            }
        }

        if let Some(mut ibl) = ibl_opt {
            let ratio = lerp_f32(
                1.0,
                f32::from(guoman.lighting.env_map_intensity_bps)
                    / f32::from(photo.lighting.env_map_intensity_bps.max(1)),
                w,
            );
            if sim_opt.is_some() {
                // Wave-19 Pass #2 (`W19-P2A`, `#1162 P0-1`): Share calibrated
                // `DAYLIGHT_SKY_IBL_INTENSITY` (`1.58`) so `apply_art_style_preset` delivers
                // luminous shadow fill without returning `2.34 * 1.18` sky specular washout.
                let mut base = (crate::world_render::DAYLIGHT_SKY_IBL_INTENSITY * (1.0 - p * 0.72)
                    + 0.30 * p)
                    * (0.93 + w_sun_mul * 0.11);
                if under_blind {
                    base *= 0.57;
                }
                ibl.intensity = base * ratio;
            } else {
                ibl.intensity = lerp_f32(
                    bps_f32(photo.lighting.env_map_intensity_bps),
                    bps_f32(guoman.lighting.env_map_intensity_bps),
                    w,
                );
            }
            if player_view && tavern {
                ibl.intensity *= 0.48 - 0.02 * w;
            }
        }

        if exterior_fog && let Some(mut fog) = fog_opt {
            if !(in_linan && w < 0.005) {
                let fog_base = lerp_vec3(
                    rgb_u8_to_vec3(photo.atmosphere.fog_color_rgb),
                    rgb_u8_to_vec3(guoman.atmosphere.fog_color_rgb),
                    w,
                );
                let sunset_shift = Vec3::new(0.14 * sunset, -0.10 * sunset, -0.24 * sunset);
                let dusk_drop = Vec3::new(-0.56 * dusk_sq, -0.60 * dusk_sq, -0.58 * dusk_sq);
                let mut f_rgb = ((fog_base + sunset_shift + dusk_drop) * w_fog_tint)
                    .clamp(Vec3::splat(0.04), Vec3::ONE);
                if in_linan {
                    let daylight = 1.0 - dusk_sq;
                    let lake_rgb = Vec3::new(
                        0.08 + 0.48 * daylight,
                        0.11 + 0.54 * daylight,
                        0.17 + 0.51 * daylight,
                    );
                    f_rgb = lake_rgb.lerp(f_rgb, 0.55 * w);
                }
                let fog_alpha = if !is_indoors && cam_is_archviz && !in_linan {
                    // Northern Song *青绿山水* aerial perspective ink-wash veil: keeps >= 12%
                    // silhouette contrast on distant 1.8..5.8 km mountain ridges & skyline pagodas!
                    0.88
                } else {
                    1.0
                };
                fog.color = Color::srgba(f_rgb.x, f_rgb.y, f_rgb.z, fog_alpha);

                let dir_photo = photo.atmosphere.fog_directional_rgba;
                let dir_guoman = guoman.atmosphere.fog_directional_rgba;
                let d_rgb = lerp_vec3(
                    rgb_u8_to_vec3([dir_photo[0], dir_photo[1], dir_photo[2]]),
                    rgb_u8_to_vec3([dir_guoman[0], dir_guoman[1], dir_guoman[2]]),
                    w,
                );
                let d_alpha = lerp_f32(
                    f32::from(dir_photo[3]) / 255.0,
                    f32::from(dir_guoman[3]) / 255.0,
                    w,
                );
                let mod_rgb = (d_rgb
                    * Vec3::new(
                        1.0 - dusk_sq * 0.40,
                        1.0 - sunset * 0.14 - dusk_sq * 0.28,
                        1.0 - sunset * 0.22 + dusk_sq * 0.08,
                    )
                    * w_fog_tint)
                    .clamp(Vec3::splat(0.05), Vec3::ONE);
                let mod_a = ((d_alpha + fog_fac * 0.18) * (1.0 - dusk_sq * 0.55)).clamp(0.04, 0.92);
                fog.directional_light_color = Color::srgba(mod_rgb.x, mod_rgb.y, mod_rgb.z, mod_a);
            }

            if !is_indoors && !cam_is_archviz {
                let start = lerp_f32(
                    f32::from(photo.atmosphere.fog_start_m),
                    f32::from(guoman.atmosphere.fog_start_m),
                    w,
                );
                let end = lerp_f32(
                    f32::from(photo.atmosphere.fog_end_m),
                    f32::from(guoman.atmosphere.fog_end_m),
                    w,
                );
                fog.falloff = FogFalloff::Linear { start, end };
            } else if !is_indoors && cam_is_archviz && !in_linan {
                // Wave-6 B3 Long-Horizon Song Ink-Wash (*青绿山水*) Perspective Aerial Haze:
                // Extends perspective outdoor sightlines from ~500 m out to 5.8..6.2 km so
                // Wuchang Yellow Crane Tower (1.8 km) and outer skyline monuments read clearly!
                let start = lerp_f32(520.0, 440.0, w);
                let end = lerp_f32(6_200.0, 5_800.0, w);
                fog.falloff = FogFalloff::Linear { start, end };
            }
        }
    }

    if in_tomb {
        // The same system owns the above-ground preset below. A cut to
        // a crypt must not carry the outdoor key light underground.
        for mut rim in &mut rim_lights_q {
            rim.intensity = 2_800.;
        }
        return;
    }

    // 2. Primary `DirectionalLight` (warm amber-peach raking golden-hour key vs photoreal sun)
    let day_sun_rgb = lerp_vec3(
        rgb_u8_to_vec3(photo.lighting.sun_color_rgb),
        rgb_u8_to_vec3(guoman.lighting.sun_color_rgb),
        w,
    );
    let sunset_sun_rgb = lerp_vec3(
        rgb_u8_to_vec3(photo.lighting.sunset_sun_color_rgb),
        rgb_u8_to_vec3(guoman.lighting.sunset_sun_color_rgb),
        w,
    );
    let ag_warm = if is_afterglow {
        Vec3::new(0.05, -0.01, -0.05)
    } else {
        Vec3::ZERO
    };
    let sun_rgb = (day_sun_rgb.lerp(sunset_sun_rgb, sunset * (1.0 - 0.39 * day))
        * Vec3::new(
            1.0 - dusk_sq * 0.34,
            1.0 - dusk_sq * 0.22,
            1.0 + dusk_sq * 0.08,
        )
        + ag_warm)
        .clamp(Vec3::new(0.28, 0.28, 0.36), Vec3::ONE);
    let day_elev_deg = lerp_f32(
        f32::from(photo.lighting.sun_elevation_deg_x10) * 0.1,
        f32::from(guoman.lighting.sun_elevation_deg_x10) * 0.1,
        w,
    );
    let sunset_elev_deg = lerp_f32(
        f32::from(photo.lighting.sunset_elevation_deg_x10) * 0.1,
        f32::from(guoman.lighting.sunset_elevation_deg_x10) * 0.1,
        w,
    );
    let elev_rad = lerp_f32(day_elev_deg, sunset_elev_deg, p).to_radians();
    let base_az = 26.0_f32.atan2(42.0);
    let az = base_az - p * 0.65;
    let sun_dist = 58.0_f32;
    let horiz = sun_dist * elev_rad.cos();
    let sun_pos = Vec3::new(
        horiz * az.cos(),
        sun_dist * elev_rad.sin(),
        horiz * az.sin(),
    );
    let sun_tf = Transform::from_translation(sun_pos).looking_at(Vec3::ZERO, Vec3::Y);

    let mut updated_sun = false;
    for (mut sun, mut tf) in &mut sun_q {
        sun.color = Color::srgb(sun_rgb.x, sun_rgb.y, sun_rgb.z);
        sun.illuminance = sun_lux;
        *tf = sun_tf;
        updated_sun = true;
    }
    if !updated_sun {
        for (mut sun, mut tf) in &mut fallback_sun_q {
            sun.color = Color::srgb(sun_rgb.x, sun_rgb.y, sun_rgb.z);
            sun.illuminance = sun_lux;
            *tf = sun_tf;
        }
    }

    // 3. `GlobalAmbientLight` (cool plum-indigo painterly shadow fill vs cool sky)
    if let Some(ref mut amb) = ambient {
        let amb_base = lerp_vec3(
            rgb_u8_to_vec3(photo.lighting.ambient_sky_color_rgb),
            rgb_u8_to_vec3(guoman.lighting.ambient_sky_color_rgb),
            w,
        );
        let sky_warmth = sunset * (1.0 - 0.54 * day);
        let amb_mod = Vec3::new(
            (amb_base.x + sky_warmth * 0.14 - dusk_sq * 0.22) * reg_tint.x * w_amb_tint.x,
            (amb_base.y - sky_warmth * 0.04 - dusk_sq * 0.21) * reg_tint.y * w_amb_tint.y,
            (amb_base.z - sky_warmth * 0.12 - dusk_sq * 0.05) * reg_tint.z * w_amb_tint.z,
        )
        .clamp(Vec3::new(0.16, 0.18, 0.25), Vec3::ONE);
        amb.color = Color::srgb(amb_mod.x, amb_mod.y, amb_mod.z);

        let amb_ratio = lerp_f32(
            1.0,
            f32::from(guoman.lighting.ambient_brightness)
                / f32::from(photo.lighting.ambient_brightness.max(1)),
            w,
        );
        if sim_opt.is_some() {
            let overcast_fill = match weather_regime {
                jianghu_sim::WeatherRegime::JiangnanRain
                | jianghu_sim::WeatherRegime::MonsoonSquall => 1.11,
                jianghu_sim::WeatherRegime::MountainMist
                | jianghu_sim::WeatherRegime::GoldenAfterglow => 1.04,
                _ => 0.98,
            };
            let indoor_archviz = cam_is_archviz && is_indoors;
            let indoor_fill_lift = if indoor_archviz {
                if tavern {
                    45.0
                } else {
                    crate::world_render::INDOOR_ARCHVIZ_AMBIENT_LIFT
                }
            } else {
                0.0
            };
            // Wave-19 Pass #2 (`W19-P2A`, `#1162 P0-1`): Share pure-Lambertian-diffuse
            // `DAYLIGHT_GLOBAL_AMBIENT_BRIGHTNESS` (`1_160.0`) + non-tavern indoor bounce lift
            // (`220.0`) so shaded alleys and Song interiors stay legible (`SHADOW_CRUSH -> ~0%`)
            // with zero specular glare.
            let mut base_b = (crate::world_render::DAYLIGHT_GLOBAL_AMBIENT_BRIGHTNESS
                * (1.0 - p * 0.76)
                + 145.0 * p)
                * (0.90 + fog_fac * 0.14)
                * overcast_fill
                + indoor_fill_lift;
            if under_blind {
                base_b *= 0.68;
            }
            amb.brightness = base_b * amb_ratio;
        } else {
            let raw_b = lerp_f32(
                f32::from(photo.lighting.ambient_brightness),
                f32::from(guoman.lighting.ambient_brightness),
                w,
            );
            amb.brightness = raw_b * (1.0 - p * 0.72);
        }
        if tavern {
            amb.brightness *= 0.44 - 0.02 * w;
        }
    }

    // 4. Subtle warm lantern point-light boost (idempotent from `base_intensity`, Wave-11 beeswax neutral)
    let lantern_warmth = lerp_f32(
        bps_f32(photo.lighting.lantern_warmth_bps),
        bps_f32(guoman.lighting.lantern_warmth_bps),
        w,
    );
    let raw_lantern_rgb = lerp_vec3(
        rgb_u8_to_vec3(photo.lighting.lantern_color_rgb),
        rgb_u8_to_vec3(guoman.lighting.lantern_color_rgb),
        w,
    );
    let lantern_rgb = calibrate_beeswax_lantern_rgb(raw_lantern_rgb);
    let lantern_color = Color::srgb(lantern_rgb.x, lantern_rgb.y, lantern_rgb.z);
    let sim_t = sim_opt.map_or(0.0, |s| s.tick as f32 / 60.0);
    // Wave-12 (`M120`): Distance-gate & visibility-skip lantern/dusk PointLight writes (`<= 58 m`)
    // so culled distant lamps never trigger redundant `Changed<PointLight>` cluster uploads!
    const LANTERN_ACTIVE_RANGE_SQ: f32 = 58.0 * 58.0;
    let light_focus = sim_opt.map(|s| {
        Vec3::new(
            s.player.x_mm as f32 * 0.001,
            s.player.elevation_mm as f32 * 0.001 + 1.4,
            s.player.z_mm as f32 * 0.001,
        )
    });
    for (lp, mut pl, gtf_opt, vis_opt) in &mut lantern_lights_q {
        if vis_opt.is_some_and(|v| *v == Visibility::Hidden) {
            continue;
        }
        if let (Some(focus), Some(gtf)) = (light_focus, gtf_opt)
            && gtf.translation().distance_squared(focus) > LANTERN_ACTIVE_RANGE_SQ
        {
            continue;
        }
        let destroyed = sim_opt
            .and_then(|s| s.scene.props.get(lp.prop_idx))
            .is_some_and(|prop| prop.is_destroyed);
        if destroyed {
            if pl.intensity != 0.0 {
                pl.intensity = 0.0;
            }
        } else {
            let flicker = 1.0 + (sim_t * 7.3 + lp.prop_idx as f32 * 1.9).sin() * 0.07;
            pl.intensity =
                (lp.base_intensity * flicker * lantern_warmth * (1.0 - day * 0.46)).min(26_000.0);
            pl.color = lantern_color;
        }
    }
    let lamp_mul =
        (0.34 + sunset * 1.9 + dusk_sq * 4.4) * 2.75 * lantern_warmth * (1.0 - day * 0.72);
    for (dl, mut pl, gtf_opt, vis_opt) in &mut dusk_lights_q {
        if vis_opt.is_some_and(|v| *v == Visibility::Hidden) {
            continue;
        }
        if let (Some(focus), Some(gtf)) = (light_focus, gtf_opt)
            && gtf.translation().distance_squared(focus) > LANTERN_ACTIVE_RANGE_SQ
        {
            continue;
        }
        let flicker = 1.0 + (sim_t * 6.1 + dl.phase).sin() * 0.08;
        pl.intensity = (dl.base_intensity * lamp_mul * flicker).min(28_000.0);
        pl.color = lantern_color;
    }

    // 4b. Wire `rim_light_strength_bps`, `rim_light_power_x100`, and `rim_light_color_rgb`
    // into the 3-point `HeroRimLight` so silhouette separation reflects the active art style!
    let mut rim_strength = lerp_f32(
        bps_f32(photo.stylized_shader.rim_light_strength_bps),
        bps_f32(guoman.stylized_shader.rim_light_strength_bps),
        w,
    );
    // Wave-19 (`W19-3`, `#1121 §1.3`): Tactile live rim damping (`4600 -> ~2400` effective Guoman
    // rim strength) eliminates milky upward Fresnel washout on dry roofs & architectural facades.
    if sim_opt.is_some() {
        rim_strength *= 0.52;
    }
    let rim_power = lerp_f32(
        f32::from(photo.stylized_shader.rim_light_power_x100) * 0.01,
        f32::from(guoman.stylized_shader.rim_light_power_x100) * 0.01,
        w,
    );
    let raw_rim_rgb = lerp_vec3(
        rgb_u8_to_vec3(photo.stylized_shader.rim_light_color_rgb),
        rgb_u8_to_vec3(guoman.stylized_shader.rim_light_color_rgb),
        w,
    );
    let rim_rgb = if is_indoors {
        // Neutral ivory-daylight rim separation indoors prevents adding warm red `a*` to hero!
        raw_rim_rgb.lerp(Vec3::new(0.95, 0.95, 0.94), 0.70)
    } else {
        raw_rim_rgb
    };
    // Wave-11 (`RC-3`): Stronger neutral-ivory indoor rim (`34_000 lm`) gives hero clean figure-ground
    // silhouette separation against room furniture without orange glare or underfoot spotlight!
    let hero_rim_base = if is_indoors { 34_000.0 } else { 58_000.0 };
    let hero_rim_intensity = hero_rim_base * (0.65 + rim_strength * 1.55);
    let hero_rim_range = (1.85 + (5.2 - rim_power).clamp(0.0, 3.0) * 0.30).clamp(1.85, 2.55);
    for mut pl in &mut rim_lights_q {
        pl.color = Color::srgb(rim_rgb.x, rim_rgb.y, rim_rgb.z);
        pl.intensity = hero_rim_intensity;
        pl.range = hero_rim_range;
        pl.radius = 0.24;
    }

    // 5. Reversible stylized shader & material accents + signboard/window highlight clamp + ADV-01 hero pop
    if let Some(ref mut baselines_res) = mat_params.baselines {
        let baselines: &mut ArtStyleMaterialBaselines = baselines_res.as_mut();
        let actors = mat_params.actors.as_deref();
        let wardrobe = actors.into_iter().flat_map(|a| {
            [
                a.hero_coat_mat.id(),
                a.hero_cloak_mat.id(),
                a.hero_sash_mat.id(),
                a.hero_trim_mat.id(),
            ]
        });
        let rig = mat_params.hero_rig_mats.iter().map(|h| h.0.id());
        let hero_changed = if let Some(materials) = mat_params.std_mats.as_deref_mut() {
            baselines.apply_hero_surfaces(
                materials,
                wardrobe.chain(rig),
                actors.map(|a| a.hero_sash_mat.id()),
                hero_surface::Finish {
                    rim: rim_rgb,
                    strength: rim_strength,
                    blend: w,
                    sash_chroma: lerp_f32(
                        bps_f32(photo.stylized_shader.hero_sash_chroma_bps),
                        bps_f32(guoman.stylized_shader.hero_sash_chroma_bps),
                        w,
                    ),
                },
            )
        } else {
            false
        };
        let cur_day_bucket =
            (day_strength * 40.0).round() as i32 * 100 + (dusk_sq * 40.0).round() as i32;
        let cur_std_count = mat_params.std_mats.as_deref().map_or(0, Assets::len);
        let cur_facade_count = mat_params.facade_mats.as_deref().map_or(0, Assets::len);
        let cur_wind_count = mat_params.wind_mats.as_deref().map_or(0, Assets::len);
        let cur_wet_count = mat_params.wet_mats.as_deref().map_or(0, Assets::len);
        let cur_npc_count = mat_params.npc_bodies.iter().count();
        let cur_window_count = mat_params.breakable_windows.iter().count();

        let blend_dirty = baselines
            .last_applied_blend
            .is_none_or(|prev| (prev - w).abs() > 1e-4);
        let day_dirty = baselines.last_day_bucket != Some(cur_day_bucket);
        let assets_dirty = cur_std_count != baselines.last_std_mat_count
            || cur_facade_count != baselines.last_facade_mat_count
            || cur_wind_count != baselines.last_wind_mat_count
            || cur_wet_count != baselines.last_wet_mat_count
            || cur_npc_count != baselines.last_npc_count
            || cur_window_count != baselines.last_window_count
            || hero_changed;

        if blend_dirty || day_dirty || assets_dirty {
            let foliage_chroma = lerp_f32(
                bps_f32(photo.stylized_shader.foliage_vibrancy_bps),
                bps_f32(guoman.stylized_shader.foliage_vibrancy_bps),
                w,
            );
            let foliage_backlit = lerp_f32(
                bps_f32(photo.stylized_shader.foliage_backlit_translucency_bps),
                bps_f32(guoman.stylized_shader.foliage_backlit_translucency_bps),
                w,
            );
            let photo_backlit = bps_f32(photo.stylized_shader.foliage_backlit_translucency_bps);
            let glazed_vibrance = lerp_f32(
                bps_f32(photo.stylized_shader.glazed_tile_vibrance_bps),
                bps_f32(guoman.stylized_shader.glazed_tile_vibrance_bps),
                w,
            );
            let crowd_chroma_cap = lerp_f32(
                bps_f32(photo.stylized_shader.crowd_chroma_cap_bps),
                bps_f32(guoman.stylized_shader.crowd_chroma_cap_bps),
                w,
            );
            let masonry_chroma_cap = lerp_f32(
                bps_f32(photo.stylized_shader.masonry_chroma_cap_bps),
                bps_f32(guoman.stylized_shader.masonry_chroma_cap_bps),
                w,
            );
            let sunlit_leaf_factor = (1.0 - dusk_sq * 0.85).clamp(0.12, 1.0);

            // Build texture-handle lookup sets from `ProceduralTextures` when present
            let mut signage_tex_ids: HashSet<AssetId<Image>> = HashSet::new();
            let mut window_tex_ids: HashSet<AssetId<Image>> = HashSet::new();
            let mut glazed_tex_ids: HashSet<AssetId<Image>> = HashSet::new();
            let mut paving_tex_ids: HashSet<AssetId<Image>> = HashSet::new();
            let mut masonry_tex_ids: HashSet<AssetId<Image>> = HashSet::new();
            let mut crowd_tex_ids: HashSet<AssetId<Image>> = HashSet::new();
            let mut foliage_tex_ids: HashSet<AssetId<Image>> = HashSet::new();
            if let Some(tex) = mat_params.tex.as_deref() {
                for h in &tex.m39_signage {
                    signage_tex_ids.insert(h.id());
                }
                window_tex_ids.insert(tex.lattice_window.id());
                // Wave-19 Pass #2 (`W19-P2A`, `#1162 P0-2`): True glazed porcelain celadon tiles
                // only — matte fired-clay roofs (`cinema_glazed_tile`, `roof_tile`, `roof_slate`,
                // `kawara_tile`) are excluded so they keep `perceptual_roughness: 1.0` and
                // `reflectance: 0.12` instead of getting forced glossy (`* 0.90` / `* 1.12`).
                for id in collect_glazed_porcelain_tex_ids(tex) {
                    glazed_tex_ids.insert(id);
                }
                for id in [
                    tex.cinema_flagstone.diffuse.id(),
                    tex.flagstone.diffuse.id(),
                    tex.mossy_flagstone.diffuse.id(),
                ] {
                    paving_tex_ids.insert(id);
                }
                for id in [
                    tex.plaster_wall.diffuse.id(),
                    tex.limewash.diffuse.id(),
                    tex.weathered_plaster.diffuse.id(),
                    tex.red_brick.diffuse.id(),
                    tex.fortress_ashlar.diffuse.id(),
                    tex.running_bond_stone.diffuse.id(),
                    tex.limestone.diffuse.id(),
                    tex.cinema_ashlar_wall.diffuse.id(),
                    tex.cliff_strata.diffuse.id(),
                    tex.cinema_cliff_granite.diffuse.id(),
                ] {
                    masonry_tex_ids.insert(id);
                }
                crowd_tex_ids.insert(tex.linen_fabric.diffuse.id());
                crowd_tex_ids.insert(tex.woven_twill.diffuse.id());
                for id in [
                    tex.oak_spray.diffuse.id(),
                    tex.birch_spray.diffuse.id(),
                    tex.woodland_bough.diffuse.id(),
                    tex.prairie_understory.diffuse.id(),
                    tex.foliage_leaf.id(),
                ] {
                    foliage_tex_ids.insert(id);
                }
            }

            let mut npc_mat_ids: HashSet<AssetId<StandardMaterial>> = HashSet::new();
            for body in &mat_params.npc_bodies {
                let id = body.base_mat.id();
                if !baselines.hero_ids.contains(&id) {
                    npc_mat_ids.insert(id);
                }
            }
            let mut breakable_win_mat_ids: HashSet<AssetId<StandardMaterial>> = HashSet::new();
            for mat_h in &mat_params.breakable_windows {
                breakable_win_mat_ids.insert(mat_h.0.id());
            }

            // Scan & classify `StandardMaterial`s: signboard plaques, transom windows,
            //     lantern emissives, glazed tiles, paving, masonry, crowd robes, and foliage cards.
            if let Some(std_mats) = mat_params.std_mats.as_deref_mut() {
                if assets_dirty || baselines.last_applied_blend.is_none() {
                    let all_ids: Vec<_> = std_mats.iter().map(|(id, _)| id).collect();
                    for id in all_ids {
                        if baselines.hero_ids.contains(&id) {
                            continue;
                        }
                        let Some(mat) = std_mats.get(id) else {
                            continue;
                        };
                        let tex_id = mat.base_color_texture.as_ref().map(Handle::id);

                        // Signboard plaques (`m39_signage`) — always clamped, never treated as lanterns
                        if tex_id.is_some_and(|tid| signage_tex_ids.contains(&tid)) {
                            baselines.signage_bases.entry(id).or_insert((
                                mat.base_color,
                                mat.emissive,
                                mat.perceptual_roughness,
                                mat.reflectance,
                            ));
                            baselines.lantern_emissive_bases.remove(&id);
                            continue;
                        }

                        // Breakable lattice transom windows — always clamped & excluded from lantern boost!
                        if breakable_win_mat_ids.contains(&id)
                            || tex_id.is_some_and(|tid| window_tex_ids.contains(&tid))
                        {
                            baselines.window_pane_bases.entry(id).or_insert((
                                mat.base_color,
                                mat.emissive,
                                mat.perceptual_roughness,
                                mat.reflectance,
                            ));
                            baselines.lantern_emissive_bases.remove(&id);
                            continue;
                        }

                        // Foliage `StandardMaterial` cards
                        if tex_id.is_some_and(|tid| foliage_tex_ids.contains(&tid)) {
                            baselines.foliage_std_bases.entry(id).or_insert((
                                mat.base_color,
                                mat.emissive,
                                mat.diffuse_transmission,
                            ));
                            continue;
                        }

                        // Glazed roof/ceramic tiles (`StandardMaterial`)
                        if tex_id.is_some_and(|tid| glazed_tex_ids.contains(&tid)) {
                            baselines.glazed_std_bases.entry(id).or_insert((
                                mat.base_color,
                                mat.perceptual_roughness,
                                mat.reflectance,
                            ));
                            continue;
                        }

                        // Crowd NPC robes & linen attire (driven by `crowd_chroma_cap_bps`)
                        if npc_mat_ids.contains(&id)
                            || tex_id.is_some_and(|tid| crowd_tex_ids.contains(&tid))
                        {
                            baselines
                                .crowd_std_bases
                                .entry(id)
                                .or_insert(mat.base_color);
                            continue;
                        }

                        // Ground flagstones / paving slabs (`ADV-01` calm figure-ground value grounding)
                        if tex_id.is_some_and(|tid| paving_tex_ids.contains(&tid)) {
                            baselines
                                .paving_std_bases
                                .entry(id)
                                .or_insert(mat.base_color);
                            continue;
                        }

                        // Masonry & stone `StandardMaterial`s (driven by `masonry_chroma_cap_bps`)
                        if tex_id.is_some_and(|tid| masonry_tex_ids.contains(&tid)) {
                            baselines
                                .masonry_std_bases
                                .entry(id)
                                .or_insert(mat.base_color);
                            continue;
                        }

                        // Warm emissive paper lanterns (scanned across streamed regions too)
                        let e = mat.emissive;
                        if e.red > 0.5 && e.red > e.blue * 1.45 && e.green < e.red * 1.15 {
                            baselines.lantern_emissive_bases.entry(id).or_insert(e);
                        }
                    }
                }

                // Apply signboard plaque highlight clamp (`peak RGB < 235`, crisp calligraphy)
                for (&id, &(base_col, base_em, base_rough, base_refl)) in &baselines.signage_bases {
                    if let Some(mut mat) = std_mats.get_mut(id) {
                        let (c, e, r, refl) = clamp_signboard_surface(
                            base_col,
                            base_em,
                            base_rough,
                            base_refl,
                            day_strength,
                            dusk_sq,
                        );
                        mat.base_color = c;
                        mat.emissive = e;
                        mat.perceptual_roughness = r;
                        mat.reflectance = refl;
                    }
                }

                // Apply carved lattice transom window clamp (eliminates Qinghe whiteout fascia)
                for (&id, &(base_col, base_em, base_rough, base_refl)) in
                    &baselines.window_pane_bases
                {
                    if let Some(mut mat) = std_mats.get_mut(id) {
                        let (c, e, r, refl) = clamp_window_transom_surface(
                            base_col,
                            base_em,
                            base_rough,
                            base_refl,
                            day_strength,
                            dusk_sq,
                        );
                        mat.base_color = c;
                        mat.emissive = e;
                        mat.perceptual_roughness = r;
                        mat.reflectance = refl;
                    }
                }

                // Apply lantern emissive boost with 31-region daytime attenuation
                let em_boost = lerp_f32(
                    bps_f32(photo.lighting.lantern_emissive_boost_bps),
                    bps_f32(guoman.lighting.lantern_emissive_boost_bps),
                    w,
                ) * (1.0 - day * 0.56);
                for (&id, &base_e) in &baselines.lantern_emissive_bases {
                    if let Some(mut mat) = std_mats.get_mut(id) {
                        mat.emissive = LinearRgba::new(
                            base_e.red * em_boost,
                            base_e.green * (em_boost * 0.94).max(0.15),
                            base_e.blue * (em_boost * 0.80).max(0.10),
                            base_e.alpha,
                        );
                    }
                }

                // Apply `glazed_tile_vibrance_bps` to glazed tile `StandardMaterial`s
                for (&id, &(base_col, base_rough, base_refl)) in &baselines.glazed_std_bases {
                    if let Some(mut mat) = std_mats.get_mut(id) {
                        mat.base_color = boost_srgb_chroma(base_col, glazed_vibrance);
                        mat.perceptual_roughness =
                            (base_rough * lerp_f32(1.0, 0.90, w)).clamp(0.18, 0.95);
                        mat.reflectance = (base_refl * lerp_f32(1.0, 1.12, w)).clamp(0.20, 0.88);
                    }
                }

                // Apply calm figure-ground value grounding to ground flagstone `StandardMaterial`s
                for (&id, &base_col) in &baselines.paving_std_bases {
                    if let Some(mut mat) = std_mats.get_mut(id) {
                        mat.base_color = apply_pavement_grounding(base_col, masonry_chroma_cap, w);
                    }
                }

                // Apply `masonry_chroma_cap_bps` to masonry `StandardMaterial`s
                for (&id, &base_col) in &baselines.masonry_std_bases {
                    if let Some(mut mat) = std_mats.get_mut(id) {
                        mat.base_color = boost_srgb_chroma(base_col, masonry_chroma_cap);
                    }
                }

                // Apply `crowd_chroma_cap_bps` to NPC / crowd linen `StandardMaterial`s
                for (&id, &base_col) in &baselines.crowd_std_bases {
                    if let Some(mut mat) = std_mats.get_mut(id) {
                        mat.base_color = boost_srgb_chroma(base_col, crowd_chroma_cap);
                    }
                }

                // Apply `foliage_vibrancy_bps` + `foliage_backlit_translucency_bps` to foliage `StandardMaterial`s
                let leaf_backlit_delta = (foliage_backlit - photo_backlit).max(0.0);
                for (&id, &(base_col, base_em, base_trans)) in &baselines.foliage_std_bases {
                    if let Some(mut mat) = std_mats.get_mut(id) {
                        mat.base_color = boost_srgb_chroma(base_col, foliage_chroma);
                        mat.diffuse_transmission =
                            (base_trans.max(0.0) + foliage_backlit * 0.55).clamp(0.04, 0.72);
                        let glow = leaf_backlit_delta * 0.14 * sunlit_leaf_factor;
                        let s = base_col.to_srgba();
                        mat.emissive = LinearRgba::new(
                            base_em.red + s.red * 1.10 * glow,
                            base_em.green + s.green * 1.15 * glow,
                            base_em.blue + s.blue * 0.72 * glow,
                            base_em.alpha,
                        );
                    }
                }
            }

            // 5b-ii. Calm wet plaza cobblestones (`SongWetPavementMaterial`) for crisp hero separation (`ADV-01`)
            if let Some(wet_mats) = mat_params.wet_mats.as_deref_mut() {
                let ids: Vec<_> = wet_mats.iter().map(|(id, _)| id).collect();
                for id in ids {
                    if let Some(mut mat) = wet_mats.get_mut(id) {
                        let base_col = *baselines
                            .wet_pavement_bases
                            .entry(id)
                            .or_insert(mat.base.base_color);
                        mat.base.base_color =
                            apply_pavement_grounding(base_col, masonry_chroma_cap, w);
                    }
                }
            }

            // 5c. Painterly foliage vibrancy + backlit translucency (`BotaniqWindMaterial`)
            if let Some(wind_mats) = mat_params.wind_mats.as_deref_mut() {
                let leaf_backlit_delta = (foliage_backlit - photo_backlit).max(0.0);
                let ids: Vec<_> = wind_mats.iter().map(|(id, _)| id).collect();
                for id in ids {
                    if let Some(mut mat) = wind_mats.get_mut(id) {
                        let (base_col, base_em, base_trans) =
                            *baselines.foliage_bases.entry(id).or_insert((
                                mat.base.base_color,
                                mat.base.emissive,
                                mat.base.diffuse_transmission,
                            ));
                        mat.base.base_color = boost_srgb_chroma(base_col, foliage_chroma);
                        mat.base.diffuse_transmission =
                            (base_trans.max(0.0) + foliage_backlit * 0.55).clamp(0.04, 0.72);
                        let glow = leaf_backlit_delta * 0.14 * sunlit_leaf_factor;
                        let s = base_col.to_srgba();
                        mat.base.emissive = LinearRgba::new(
                            base_em.red + s.red * 1.10 * glow,
                            base_em.green + s.green * 1.15 * glow,
                            base_em.blue + s.blue * 0.72 * glow,
                            base_em.alpha,
                        );
                    }
                }
            }

            // 5d. Wire `SongWeatheredFacadeMaterial` GPU stylized shader controls:
            //     `rim_light_strength_bps`, `rim_light_power_x100`, `guoman_blend`,
            //     `glazed_tile_vibrance_bps` (true glazed porcelain celadon only), and
            //     `masonry_chroma_cap_bps` (walls, stone, and matte fired-clay roofs).
            //     Transported via unused `StandardMaterial::emissive` + `emissive_exposure_weight`
            //     and zeroed before PBR lighting inside `song_weathered_facade.wesl`.
            if let Some(facade_mats) = mat_params.facade_mats.as_deref_mut() {
                let ids: Vec<_> = facade_mats.iter().map(|(id, _)| id).collect();
                for id in ids {
                    if let Some(mut mat) = facade_mats.get_mut(id) {
                        let tex_id = mat.base.base_color_texture.as_ref().map(Handle::id);
                        let is_glazed = if !glazed_tex_ids.is_empty() {
                            tex_id.is_some_and(|tid| glazed_tex_ids.contains(&tid))
                        } else {
                            mat.extension.facade_cfg.aging_params.w >= 0.90
                                && mat.base.perceptual_roughness <= 0.65
                        };
                        let (base_col, base_rough, base_refl, glazed) =
                            *baselines.facade_bases.entry(id).or_insert((
                                mat.base.base_color,
                                mat.base.perceptual_roughness,
                                mat.base.reflectance,
                                is_glazed,
                            ));
                        let shader_chroma = if glazed {
                            mat.base.base_color =
                                boost_srgb_chroma(base_col, 1.0 + (glazed_vibrance - 1.0) * 0.5);
                            mat.base.perceptual_roughness =
                                (base_rough * lerp_f32(1.0, 0.90, w)).clamp(0.18, 0.95);
                            mat.base.reflectance =
                                (base_refl * lerp_f32(1.0, 1.12, w)).clamp(0.20, 0.88);
                            1.0 + (glazed_vibrance - 1.0) * 0.65
                        } else {
                            mat.base.base_color = boost_srgb_chroma(
                                base_col,
                                lerp_f32(1.0, masonry_chroma_cap, 0.55),
                            );
                            mat.base.perceptual_roughness = base_rough;
                            mat.base.reflectance = base_refl;
                            lerp_f32(1.0, masonry_chroma_cap, 0.72)
                        };
                        mat.base.emissive = LinearRgba::new(rim_strength, rim_power, w, 1.0);
                        mat.base.emissive_exposure_weight = shader_chroma;
                    }
                }
            }

            baselines.last_applied_blend = Some(w);
            baselines.last_day_bucket = Some(cur_day_bucket);
            baselines.last_std_mat_count = cur_std_count;
            baselines.last_facade_mat_count = cur_facade_count;
            baselines.last_wind_mat_count = cur_wind_count;
            baselines.last_wet_mat_count = cur_wet_count;
            baselines.last_npc_count = cur_npc_count;
            baselines.last_window_count = cur_window_count;
        }
    }
}

/// Wave-19 Pass #2 (`W19-P2A`, `#1162 P0-2`): Returns only true glazed porcelain ceramic texture
/// IDs (`celadon_glaze`, `celadon_tile`). Matte clay roof textures (`cinema_glazed_tile`,
/// `roof_tile`, `roof_slate`, `kawara_tile`) are deliberately excluded so Guoman stylization never
/// forces `roughness *= 0.90` or `reflectance *= 1.12` onto sunlit Song barrel-tile roofs.
pub(crate) fn collect_glazed_porcelain_tex_ids(tex: &ProceduralTextures) -> [AssetId<Image>; 2] {
    [tex.celadon_glaze.diffuse.id(), tex.celadon_tile.id()]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn qinghe_keeps_the_lamp_local_while_sunlight_reaches_the_street() {
        use jianghu_sim::{SimWorld, WeatherRegime};

        let mut world = World::new();
        let mut sim = SimWorld::new(42, 512, 96, &jianghu_core::ContentRegistry::default());
        sim.weather.regime = WeatherRegime::ClearSunlit;
        assert!(!sim.player.is_indoors);
        world.insert_resource(SimRes(sim));
        world.insert_resource(GuomanArtStyleLibrary::default());
        world.insert_resource(ActiveArtStyle::new(ArtStyleOption::GuomanHuijuan));
        world.insert_resource(TimeOfDay::default());
        let sun = world
            .spawn((SunLight, DirectionalLight::default(), Transform::default()))
            .id();
        let view = world
            .spawn((Camera3d::default(), Bloom::NATURAL, Exposure { ev100: 12. }))
            .id();
        let lamp = world
            .spawn((
                DuskLampLight {
                    base_intensity: 100.,
                    phase: 0.,
                },
                PointLight::default(),
            ))
            .id();
        let sample = |world: &mut World, p| {
            world.resource_mut::<TimeOfDay>().phase = p;
            world.run_system_cached(apply_art_style_preset).unwrap();
            let key = world.get::<DirectionalLight>(sun).unwrap();
            (
                key.illuminance,
                key.color.to_srgba().green,
                world.get::<PointLight>(lamp).unwrap().intensity,
                world.get::<Bloom>(view).unwrap().intensity,
                world.get::<Exposure>(view).unwrap().ev100,
            )
        };
        let street = sample(&mut world, 0.46);
        assert!((30_000.0..32_000.).contains(&street.0));
        assert!((0.76..0.82).contains(&street.1));
        assert!((250.0..350.0).contains(&street.2));
        assert!((0.10..0.14).contains(&street.3));
        let night = sample(&mut world, 1.);
        assert!((night.0 - 3800.).abs() < 1.);
        assert!((night.3 - 0.305).abs() < 0.001);
        assert!(night.2 > street.2 * 4.);
        assert_eq!(sample(&mut world, 0.46), street);
        world.resource_mut::<SimRes>().0.weather.regime = WeatherRegime::MonsoonSquall;
        let rain = sample(&mut world, 0.46);
        assert!(rain.0 < street.0 && rain.2 > street.2 && rain.2 < night.2);
        world.resource_mut::<SimRes>().0.weather.regime = WeatherRegime::ClearSunlit;
        world.resource_mut::<SimRes>().0.player.is_indoors = true;
        let room = sample(&mut world, 0.46);
        assert!(room.2 > street.2 * 3. && room.3 > street.3 * 2.);
        assert!(room.4 < street.4);
        world.resource_mut::<SimRes>().0.player.is_indoors = false;
        world
            .resource_mut::<ActiveArtStyle>()
            .set_style(ArtStyleOption::SongPhotoreal, true);
        let natural = sample(&mut world, 0.46);
        assert!((natural.3 - 0.1768).abs() < 0.0001);
        assert!(natural.2 > street.2 * 2.);
    }

    #[test]
    fn qinghe_holds_the_grade_and_releases_to_the_current_style() {
        use crate::confectionery::lens::{counter_pose, scale_shadows};
        use jianghu_sim::{SimWorld, sim::confection::Sale};

        let mut world = World::new();
        let mut sim = SimWorld::new(42, 512, 96, &jianghu_core::ContentRegistry::default());
        sim.counter.phase = Sale::Quote;
        let mut rig = crate::CameraRig::new(Vec3::ZERO);
        rig.archviz_pose = counter_pose(&sim);
        assert!(rig.archviz_pose.is_some());
        let library = GuomanArtStyleLibrary::default();
        let street = |k| {
            build_blended_color_grading(
                &library.photoreal().color_grading,
                &library.guoman().color_grading,
                k,
            )
        };
        let (scroll, natural) = (street(1.), street(0.));
        world.insert_resource(library);
        world.insert_resource(ActiveArtStyle::new(ArtStyleOption::GuomanHuijuan));
        world.insert_resource(SimRes(sim));
        world.insert_resource(rig);
        world.insert_resource(CameraMode::ArchVizPerspective);
        world.insert_resource(CinemaScopeState {
            active: true,
            dof_focal_override: Some(1.25),
            ..default()
        });
        world.spawn((
            SunLight,
            DirectionalLight::default(),
            bevy::light::CascadeShadowConfigBuilder::default().build(),
        ));
        let view = world
            .spawn((
                Camera3d::default(),
                IsDefaultUiCamera,
                bevy::pbr::ScreenSpaceAmbientOcclusion::default(),
                bevy::pbr::ContactShadows {
                    linear_steps: 21,
                    thickness: 0.08,
                    length: 0.45,
                },
                ColorGrading::default(),
                ContrastAdaptiveSharpening::default(),
            ))
            .id();
        let other = world
            .spawn((Camera3d::default(), ColorGrading::default()))
            .id();
        // Both systems run after the camera. Exercise both legal orders,
        // repeated presents, a style change during the quote and a manual
        // exit while the sale is still open.
        for i in 0..10 {
            if i == 4 {
                world
                    .resource_mut::<ActiveArtStyle>()
                    .set_style(ArtStyleOption::SongPhotoreal, true);
            }
            if i == 7 {
                world.resource_mut::<crate::CameraRig>().archviz_pose = None;
            }
            if i % 2 == 0 {
                world.run_system_cached(scale_shadows).unwrap();
                world.run_system_cached(apply_art_style_preset).unwrap();
            } else {
                world.run_system_cached(apply_art_style_preset).unwrap();
                world.run_system_cached(scale_shadows).unwrap();
            }
            let g = world.get::<ColorGrading>(view).unwrap();
            let cas = world
                .get::<ContrastAdaptiveSharpening>(view)
                .unwrap()
                .sharpening_strength;
            let expected = if i < 4 { &scroll } else { &natural };
            let outside = world.get::<ColorGrading>(other).unwrap();
            assert_eq!(outside.shadows, expected.shadows);
            assert_eq!(g.shadows, g.highlights);
            assert_eq!(g.midtones.gamma, expected.midtones.gamma);
            assert!(g.shadows.saturation < g.midtones.saturation);
            if i < 7 {
                assert!(
                    g.shadows.gain < expected.shadows.gain,
                    "lost portrait at {i}"
                );
                assert!((cas - 0.25).abs() < 1e-6, "portrait sharpen at {i}");
            } else {
                assert_eq!(g.shadows, natural.shadows);
                assert_eq!(g.midtones, natural.midtones);
                assert!((cas - 0.42).abs() < 1e-6, "street sharpen at {i}");
            }
        }
    }

    #[test]
    fn scroll_blend_keeps_paper_neutral_and_the_jade_swatches_distinct() {
        // The temperature/tint controls offset the CIE white point. Check the
        // actual transform used by the view, before AgX and illumination.
        let lib = GuomanArtStyleLibrary::default();
        for step in 0..=32 {
            let grade = build_blended_color_grading(
                &lib.photoreal().color_grading,
                &lib.guoman().color_grading,
                step as f32 / 32.0,
            );
            let balance = bevy::render::view::ColorGradingUniform::from(grade).balance;
            let paper = balance * Vec3::ONE;
            assert!(
                (paper - Vec3::ONE).abs().max_element() < 0.06,
                "step {step}: {paper:?}"
            );
            let coat = balance * Vec3::new(0.052, 0.132, 0.121);
            assert!(
                coat.y > coat.z && coat.z > 1.7 * coat.x,
                "step {step}: {coat:?}"
            );
        }
    }

    #[test]
    fn embedded_presets_parse_validate_and_enforce_agx_continuity() {
        let lib = GuomanArtStyleLibrary::default();
        assert_eq!(lib.doc.schema_version, 1);
        assert_eq!(lib.doc.doc_id, "song_art_style_presets_v1");
        assert_eq!(lib.doc.default_style_id, "guoman_huijuan");
        assert_eq!(lib.guoman().display_name_zh, "国漫绘卷");
        assert_eq!(lib.photoreal().display_name_zh, "写实古韵");
        assert_eq!(lib.compass().shichen_labels_zh.len(), 12);
        assert_eq!(lib.compass().cardinals_zh.len(), 4);
        assert_eq!(lib.encounters().len(), 3);
        assert!(
            lib.encounter_index_by_id("enc_qinghe_hearth_oath")
                .is_some()
        );
        assert!(
            lib.encounter_index_by_id("enc_jianmen_crypt_boulder")
                .is_some()
        );
        assert!(lib.encounter_index_by_id("enc_yuelu_stele_bell").is_some());

        // Continuous AgX lower-transition invariant holds at endpoints and all intermediate blends
        for step in 0..=10 {
            let w = step as f32 * 0.1;
            let grade = build_blended_color_grading(
                &lib.photoreal().color_grading,
                &lib.guoman().color_grading,
                w,
            );
            assert_eq!(
                grade.shadows, grade.highlights,
                "shadows must equal highlights at blend w={w}"
            );
            assert!(
                grade.shadows.saturation < grade.midtones.saturation,
                "shadows.saturation must remain < midtones.saturation at blend w={w}"
            );
        }
    }

    #[test]
    fn negative_control_rejects_broken_agx_continuity_and_bad_bounds() {
        let mut bad_continuity =
            serde_json::from_str::<ArtStylePresetsDoc>(EMBEDDED_ART_STYLE_PRESETS_JSON).unwrap();
        bad_continuity.styles[0].color_grading.highlights_gain_bps = 9_999;
        assert!(validate_presets_doc(&bad_continuity).is_err());

        let mut bad_sat =
            serde_json::from_str::<ArtStylePresetsDoc>(EMBEDDED_ART_STYLE_PRESETS_JSON).unwrap();
        bad_sat.styles[0].color_grading.shadows_saturation_bps = 12_000;
        bad_sat.styles[0].color_grading.highlights_saturation_bps = 12_000;
        assert!(validate_presets_doc(&bad_sat).is_err());

        let mut bad_tonemap =
            serde_json::from_str::<ArtStylePresetsDoc>(EMBEDDED_ART_STYLE_PRESETS_JSON).unwrap();
        bad_tonemap.styles[0].color_grading.tonemapping = "Reinhard".to_owned();
        assert!(validate_presets_doc(&bad_tonemap).is_err());

        let mut bad_fog =
            serde_json::from_str::<ArtStylePresetsDoc>(EMBEDDED_ART_STYLE_PRESETS_JSON).unwrap();
        bad_fog.styles[0].atmosphere.fog_start_m = 600;
        bad_fog.styles[0].atmosphere.fog_end_m = 500;
        assert!(validate_presets_doc(&bad_fog).is_err());
    }

    #[test]
    fn anti_tautology_switching_art_style_measurably_updates_light_fog_grading_and_bloom() {
        let mut world = World::new();
        world.insert_resource(GuomanArtStyleLibrary::default());
        world.insert_resource(ActiveArtStyle::new(ArtStyleOption::GuomanHuijuan));
        world.insert_resource(TimeOfDay {
            phase: 0.0,
            target_phase: 0.0,
        });
        world.insert_resource(GlobalAmbientLight {
            color: Color::WHITE,
            brightness: 100.0,
            ..default()
        });
        world.insert_resource(ArtStyleMaterialBaselines::default());

        let sun_ent = world
            .spawn((SunLight, DirectionalLight::default(), Transform::default()))
            .id();
        let cam_ent = world
            .spawn((
                Camera3d::default(),
                ColorGrading::default(),
                Tonemapping::AgX,
                DistanceFog::default(),
                Bloom::NATURAL,
                Vignette::default(),
                ContrastAdaptiveSharpening::default(),
                Exposure { ev100: 12.15 },
                VolumetricFog::default(),
                AtmosphereEnvironmentMapLight::default(),
            ))
            .id();

        let studio = world
            .spawn((
                Camera3d::default(),
                crate::character_ui::preview::PreviewCamera,
                Exposure { ev100: 7.25 },
                Tonemapping::AgX,
            ))
            .id();
        let check_studio = |w: &World| {
            assert_eq!(w.get::<Exposure>(studio).unwrap().ev100, 7.25);
            assert_eq!(w.get::<Tonemapping>(studio), Some(&Tonemapping::AgX));
        };

        // 1. Apply GuomanHuijuan preset
        world.run_system_cached(apply_art_style_preset).unwrap();
        let guoman_sun = *world.get::<DirectionalLight>(sun_ent).unwrap();
        let guoman_amb = world.resource::<GlobalAmbientLight>().clone();
        let guoman_fog = world.get::<DistanceFog>(cam_ent).unwrap().clone();
        let guoman_grade = world.get::<ColorGrading>(cam_ent).unwrap().clone();
        let guoman_bloom = world.get::<Bloom>(cam_ent).unwrap().clone();
        let guoman_vig = world.get::<Vignette>(cam_ent).unwrap().clone();
        let guoman_cas = world
            .get::<ContrastAdaptiveSharpening>(cam_ent)
            .unwrap()
            .clone();
        let guoman_exp = world.get::<Exposure>(cam_ent).unwrap().ev100;
        check_studio(&world);

        assert!((guoman_sun.illuminance - 62_500.0).abs() < 1.0);
        assert_eq!(guoman_grade.shadows, guoman_grade.highlights);
        assert!(guoman_grade.shadows.saturation < guoman_grade.midtones.saturation);
        assert!((guoman_bloom.intensity - 0.225).abs() < 1e-4);
        assert!((guoman_cas.sharpening_strength - 0.54).abs() < 1e-4);

        // 2. Switch to SongPhotoreal and verify every component measurably updates & preserves invariant!
        world
            .resource_mut::<ActiveArtStyle>()
            .set_style(ArtStyleOption::SongPhotoreal, true);
        world.run_system_cached(apply_art_style_preset).unwrap();

        let photo_sun = *world.get::<DirectionalLight>(sun_ent).unwrap();
        let photo_amb = world.resource::<GlobalAmbientLight>().clone();
        let photo_fog = world.get::<DistanceFog>(cam_ent).unwrap().clone();
        let photo_grade = world.get::<ColorGrading>(cam_ent).unwrap().clone();
        let photo_bloom = world.get::<Bloom>(cam_ent).unwrap().clone();
        let photo_vig = world.get::<Vignette>(cam_ent).unwrap().clone();
        let photo_cas = world
            .get::<ContrastAdaptiveSharpening>(cam_ent)
            .unwrap()
            .clone();
        let photo_exp = world.get::<Exposure>(cam_ent).unwrap().ev100;
        check_studio(&world);

        assert!((photo_sun.illuminance - 54_000.0).abs() < 1.0);
        assert_ne!(guoman_sun.illuminance, photo_sun.illuminance);
        assert_ne!(guoman_sun.color, photo_sun.color);
        assert_ne!(guoman_amb.color, photo_amb.color);
        assert_ne!(guoman_amb.brightness, photo_amb.brightness);
        assert_ne!(guoman_fog.color, photo_fog.color);
        assert_ne!(
            guoman_fog.directional_light_color,
            photo_fog.directional_light_color
        );
        assert_ne!(
            guoman_grade.global.post_saturation,
            photo_grade.global.post_saturation
        );
        assert_ne!(
            guoman_grade.global.temperature,
            photo_grade.global.temperature
        );
        assert_eq!(photo_grade.shadows, photo_grade.highlights);
        assert!(photo_grade.shadows.saturation < photo_grade.midtones.saturation);
        assert_ne!(guoman_bloom.intensity, photo_bloom.intensity);
        assert_ne!(guoman_vig.intensity, photo_vig.intensity);
        assert_ne!(
            guoman_cas.sharpening_strength,
            photo_cas.sharpening_strength
        );
        assert!(
            guoman_exp < photo_exp,
            "Guoman EV100 lifts world brightness"
        );

        // 3. Switch back to GuomanHuijuan and verify exact deterministic restoration + ToD modulation
        world
            .resource_mut::<ActiveArtStyle>()
            .set_style(ArtStyleOption::GuomanHuijuan, true);
        world.run_system_cached(apply_art_style_preset).unwrap();
        let restored_sun = world.get::<DirectionalLight>(sun_ent).unwrap().illuminance;
        assert!((restored_sun - guoman_sun.illuminance).abs() < 1e-3);

        // Advance TimeOfDay to golden dusk and confirm illuminance modulates smoothly!
        world.resource_mut::<TimeOfDay>().phase = 0.65;
        world.run_system_cached(apply_art_style_preset).unwrap();
        let dusk_sun = world.get::<DirectionalLight>(sun_ent).unwrap().illuminance;
        assert!(
            dusk_sun < restored_sun * 0.5,
            "TimeOfDay dusk phase must measurably modulate DirectionalLight illuminance"
        );
    }

    #[test]
    fn all_nine_stylized_shader_fields_drive_live_materials_and_revert_cleanly() {
        use crate::textures::{
            BotaniqWindExt, BotaniqWindParams, SongWeatheredFacadeExt, SongWeatheredFacadeParams,
        };
        use bevy::pbr::ExtendedMaterial;

        let mut world = World::new();
        world.insert_resource(GuomanArtStyleLibrary::default());
        world.insert_resource(ActiveArtStyle::new(ArtStyleOption::GuomanHuijuan));
        world.insert_resource(TimeOfDay {
            phase: 0.12,
            target_phase: 0.12,
        });
        world.insert_resource(ArtStyleMaterialBaselines::default());

        let mut std_mats = Assets::<StandardMaterial>::default();
        let mut wind_mats = Assets::<BotaniqWindMaterial>::default();
        let mut facade_mats = Assets::<SongWeatheredFacadeMaterial>::default();

        // Crowd NPC robe material (`crowd_chroma_cap_bps`)
        let npc_robe_h = std_mats.add(StandardMaterial {
            base_color: Color::srgb(0.74, 0.36, 0.16),
            ..default()
        });
        world.spawn(NpcVisualBody {
            idx: 0,
            base_mat: npc_robe_h.clone(),
        });

        // Breakable transom window (`VIS-15` clamp + exclusion from lantern boost)
        let win_mat_h = std_mats.add(StandardMaterial {
            base_color: Color::srgb(1.0, 0.92, 0.74),
            emissive: LinearRgba::new(2.35, 1.68, 0.52, 1.0),
            perceptual_roughness: 0.42,
            reflectance: 0.50,
            ..default()
        });
        world.spawn((
            BreakableWindowVis {
                id: 0,
                building_id: 0,
                floor_level: 1,
            },
            MeshMaterial3d(win_mat_h.clone()),
        ));

        // Foliage `BotaniqWindMaterial` (`foliage_vibrancy_bps` + `foliage_backlit_translucency_bps`)
        let wind_h = wind_mats.add(ExtendedMaterial {
            base: StandardMaterial {
                base_color: Color::srgb(0.32, 0.62, 0.24),
                ..default()
            },
            extension: BotaniqWindExt {
                wind_cfg: BotaniqWindParams {
                    wind_params: Vec4::ZERO,
                    season_params: Vec4::ZERO,
                },
            },
        });

        // Glazed tile roof facade (`glazed_tile_vibrance_bps` + `rim_light_*`)
        let roof_h = facade_mats.add(ExtendedMaterial {
            base: StandardMaterial {
                base_color: Color::srgb(0.22, 0.52, 0.48),
                perceptual_roughness: 0.46,
                reflectance: 0.50,
                ..default()
            },
            extension: SongWeatheredFacadeExt {
                facade_cfg: SongWeatheredFacadeParams {
                    weather_params: Vec4::new(0.0, 0.5, 0.4, 0.3),
                    aging_params: Vec4::new(1.0, 0.5, 1.2, 1.05),
                    gi_bounce_params: Vec4::new(0.28, 0.25, 0.20, 1.0),
                },
            },
        });

        // Masonry wall facade (`masonry_chroma_cap_bps` + `rim_light_*`)
        let wall_h = facade_mats.add(ExtendedMaterial {
            base: StandardMaterial {
                base_color: Color::srgb(0.84, 0.62, 0.42),
                perceptual_roughness: 0.84,
                ..default()
            },
            extension: SongWeatheredFacadeExt {
                facade_cfg: SongWeatheredFacadeParams {
                    weather_params: Vec4::new(0.0, 0.8, 0.4, 0.6),
                    aging_params: Vec4::new(1.0, 0.6, 1.45, 0.25),
                    gi_bounce_params: Vec4::new(0.28, 0.25, 0.20, 1.0),
                },
            },
        });

        world.insert_resource(std_mats);
        world.insert_resource(wind_mats);
        world.insert_resource(facade_mats);

        let rim_ent = world.spawn((HeroRimLight, PointLight::default())).id();

        // 1. Run in GuomanHuijuan (`w = 1.0`)
        world.run_system_cached(apply_art_style_preset).unwrap();
        let guo_rim = *world.get::<PointLight>(rim_ent).unwrap();
        let guo_npc = world
            .resource::<Assets<StandardMaterial>>()
            .get(&npc_robe_h)
            .unwrap()
            .base_color
            .to_srgba();
        let guo_wind = world
            .resource::<Assets<BotaniqWindMaterial>>()
            .get(&wind_h)
            .unwrap()
            .base
            .clone();
        let guo_roof = world
            .resource::<Assets<SongWeatheredFacadeMaterial>>()
            .get(&roof_h)
            .unwrap()
            .base
            .clone();
        let guo_wall = world
            .resource::<Assets<SongWeatheredFacadeMaterial>>()
            .get(&wall_h)
            .unwrap()
            .base
            .clone();

        // 2. Switch to SongPhotoreal (`w = 0.0`)
        world
            .resource_mut::<ActiveArtStyle>()
            .set_style(ArtStyleOption::SongPhotoreal, true);
        world.run_system_cached(apply_art_style_preset).unwrap();
        let pho_rim = *world.get::<PointLight>(rim_ent).unwrap();
        let pho_npc = world
            .resource::<Assets<StandardMaterial>>()
            .get(&npc_robe_h)
            .unwrap()
            .base_color
            .to_srgba();
        let pho_wind = world
            .resource::<Assets<BotaniqWindMaterial>>()
            .get(&wind_h)
            .unwrap()
            .base
            .clone();
        let pho_roof = world
            .resource::<Assets<SongWeatheredFacadeMaterial>>()
            .get(&roof_h)
            .unwrap()
            .base
            .clone();
        let pho_wall = world
            .resource::<Assets<SongWeatheredFacadeMaterial>>()
            .get(&wall_h)
            .unwrap()
            .base
            .clone();

        // Verify `rim_light_strength_bps`, `rim_light_power_x100`, `rim_light_color_rgb` (`ODY-V5`)
        assert!(guo_rim.intensity > pho_rim.intensity * 1.4);
        assert!(
            (45_000.0..=85_000.0).contains(&guo_rim.intensity),
            "Guoman outdoor HeroRimLight must stay in 45k..85k lm (got {})",
            guo_rim.intensity
        );
        assert!(
            (45_000.0..=85_000.0).contains(&pho_rim.intensity),
            "Photoreal outdoor HeroRimLight must stay in 45k..85k lm (got {})",
            pho_rim.intensity
        );
        assert!(guo_rim.range > pho_rim.range + 0.35);
        assert!(
            guo_rim.range <= 2.60,
            "HeroRimLight range must stay <= 2.6 m to prevent ground scorching (got {})",
            guo_rim.range
        );
        assert_ne!(guo_rim.color, pho_rim.color);
        assert!((guo_roof.emissive.red - 0.46).abs() < 1e-3);
        assert!((guo_roof.emissive.green - 3.20).abs() < 1e-3);
        assert!((guo_roof.emissive.blue - 1.0).abs() < 1e-3);
        assert!((pho_roof.emissive.red - 0.12).abs() < 1e-3);
        assert!((pho_roof.emissive.green - 4.80).abs() < 1e-3);
        assert!(pho_roof.emissive.blue.abs() < 1e-4);

        // Verify `foliage_vibrancy_bps` + `foliage_backlit_translucency_bps`
        assert!(guo_wind.diffuse_transmission > pho_wind.diffuse_transmission + 0.12);
        assert!(guo_wind.emissive.green > pho_wind.emissive.green + 0.01);
        assert_ne!(guo_wind.base_color, pho_wind.base_color);

        // Verify `glazed_tile_vibrance_bps`
        assert!(guo_roof.emissive_exposure_weight > pho_roof.emissive_exposure_weight + 0.12);
        assert!(guo_roof.perceptual_roughness < pho_roof.perceptual_roughness);
        assert!(guo_roof.reflectance > pho_roof.reflectance);

        // Verify `masonry_chroma_cap_bps` (Guoman caps masonry more tightly than Photoreal)
        assert!(guo_wall.emissive_exposure_weight < pho_wall.emissive_exposure_weight - 0.12);
        let guo_wall_span =
            guo_wall.base_color.to_srgba().red - guo_wall.base_color.to_srgba().blue;
        let pho_wall_span =
            pho_wall.base_color.to_srgba().red - pho_wall.base_color.to_srgba().blue;
        assert!(guo_wall_span < pho_wall_span);

        // Verify `crowd_chroma_cap_bps` (Guoman calms crowd robes relative to Photoreal)
        let guo_npc_span = guo_npc.red - guo_npc.blue;
        let pho_npc_span = pho_npc.red - pho_npc.blue;
        assert!(guo_npc_span < pho_npc_span);
    }

    #[test]
    fn daytime_lamp_fade_applies_across_all_31_regions() {
        use jianghu_sim::{SimWorld, WeatherRegime};
        use jianghu_world::WorldRegionId;

        let mut world = World::new();
        let mut sim = SimWorld::new(42, 512, 96, &jianghu_core::ContentRegistry::default());
        sim.weather.regime = WeatherRegime::ClearSunlit;
        sim.player.is_indoors = false;
        world.insert_resource(SimRes(sim));
        world.insert_resource(GuomanArtStyleLibrary::default());
        world.insert_resource(ActiveArtStyle::new(ArtStyleOption::GuomanHuijuan));
        world.insert_resource(TimeOfDay {
            phase: 0.25,
            target_phase: 0.25,
        });
        let lamp = world
            .spawn((
                DuskLampLight {
                    base_intensity: 100.0,
                    phase: 0.0,
                },
                PointLight::default(),
            ))
            .id();

        let mut checked = 0usize;
        for region_idx in 0u8..31u8 {
            let region = WorldRegionId::from_u8(region_idx);
            world.resource_mut::<SimRes>().0.active_region = region;
            world.resource_mut::<TimeOfDay>().phase = 0.25;
            world.run_system_cached(apply_art_style_preset).unwrap();
            let day_lamp = world.get::<PointLight>(lamp).unwrap().intensity;

            world.resource_mut::<TimeOfDay>().phase = 1.0;
            world.run_system_cached(apply_art_style_preset).unwrap();
            let night_lamp = world.get::<PointLight>(lamp).unwrap().intensity;

            assert!(
                night_lamp > day_lamp * 6.0,
                "region {:?} (#{region_idx}) must attenuate daytime lamps: day={day_lamp:.1} night={night_lamp:.1}",
                region
            );
            checked += 1;
        }
        assert_eq!(checked, 31);
    }

    #[test]
    fn signboard_and_transom_highlight_clamp_prevents_daylight_whiteout() {
        // Noon sunlight (`day_strength = 1.0`, `dusk_sq = 0.0`)
        let (sign_col, sign_em, sign_rough, sign_refl) = clamp_signboard_surface(
            Color::WHITE,
            LinearRgba::new(0.045, 0.038, 0.026, 1.0),
            0.42,
            0.50,
            1.0,
            0.0,
        );
        let sc = sign_col.to_srgba();
        assert!(sc.red * 255.0 < 210.0 && sc.green * 255.0 < 210.0 && sc.blue * 255.0 < 210.0);
        assert!(sign_em.red <= 0.012 && sign_em.green <= 0.012 && sign_em.blue <= 0.012);
        assert!(sign_rough >= 0.76);
        assert!(sign_refl <= 0.22);

        let (win_col, win_em, win_rough, win_refl) = clamp_window_transom_surface(
            Color::srgb(1.0, 0.92, 0.74),
            LinearRgba::new(2.35, 1.68, 0.52, 1.0),
            0.42,
            0.50,
            1.0,
            0.0,
        );
        let wc = win_col.to_srgba();
        assert!(wc.red * 255.0 < 200.0 && wc.green * 255.0 < 195.0);
        assert!(win_em.red <= 0.14 && win_em.green <= 0.14 && win_em.blue <= 0.14);
        assert!(win_rough >= 0.78);
        assert!(win_refl <= 0.20);

        // At night (`day_strength = 0.0`, `dusk_sq = 1.0`), windows recover warm candlelit glow
        let (_, night_em, _, _) = clamp_window_transom_surface(
            Color::srgb(1.0, 0.92, 0.74),
            LinearRgba::new(2.35, 1.68, 0.52, 1.0),
            0.42,
            0.50,
            0.0,
            1.0,
        );
        assert!(night_em.red > win_em.red * 5.0);
    }

    #[test]
    fn adv01_hero_figure_ground_value_separation_exceeds_jnd_and_reverts_cleanly() {
        use crate::textures::{SongWetPavementExt, SongWetPavementParams};
        use bevy::pbr::ExtendedMaterial;

        // 1. Direct perceptual CIE L* separation check on equal-value Qinghe mid-tone baseline
        let baseline_hero = Color::srgb(0.40, 0.40, 0.39);
        let baseline_paving = Color::srgb(0.40, 0.40, 0.39);
        let base_delta_l =
            (srgb_to_cie_lab_lstar(baseline_hero) - srgb_to_cie_lab_lstar(baseline_paving)).abs();
        assert!(base_delta_l < 0.1);

        let rim_rgb = Vec3::new(1.0, 0.87, 0.69);
        let (lifted_hero, hero_em) = apply_hero_focal_value_lift(
            baseline_hero,
            LinearRgba::BLACK,
            false,
            rim_rgb,
            0.46,
            1.0,
        );
        let grounded_paving = apply_pavement_grounding(baseline_paving, 0.76, 1.0);

        let lifted_delta_l =
            (srgb_to_cie_lab_lstar(lifted_hero) - srgb_to_cie_lab_lstar(grounded_paving)).abs();
        assert!(
            lifted_delta_l >= 14.0,
            "hero vs cobblestone CIE |ΔL*| must exceed 8.0 JND (got {lifted_delta_l:.2})"
        );
        let hs = lifted_hero.to_srgba();
        assert!(
            hs.red <= HERO_FOCAL_MAX_SRGB + 1e-4
                && hs.green <= HERO_FOCAL_MAX_SRGB + 1e-4
                && hs.blue <= HERO_FOCAL_MAX_SRGB + 1e-4,
            "lifted hero albedo must remain strictly below highlight clip ceiling"
        );
        assert!(hero_em.red > 0.10 && hero_em.red <= 0.62);

        // 2. Live ECS system check on `HeroRigMatBound` + `SongWetPavementMaterial` + clean Photoreal revert
        let mut world = World::new();
        world.insert_resource(GuomanArtStyleLibrary::default());
        world.insert_resource(ActiveArtStyle::new(ArtStyleOption::GuomanHuijuan));
        world.insert_resource(TimeOfDay {
            phase: 0.12,
            target_phase: 0.12,
        });
        world.insert_resource(ArtStyleMaterialBaselines::default());

        let mut std_mats = Assets::<StandardMaterial>::default();
        let hero_rig_h = std_mats.add(StandardMaterial {
            base_color: baseline_hero,
            emissive: LinearRgba::BLACK,
            ..default()
        });
        world.spawn((HeroRigMatBound, MeshMaterial3d(hero_rig_h.clone())));

        let mut wet_mats = Assets::<SongWetPavementMaterial>::default();
        let wet_h = wet_mats.add(ExtendedMaterial {
            base: StandardMaterial {
                base_color: baseline_paving,
                ..default()
            },
            extension: SongWetPavementExt {
                wet_cfg: SongWetPavementParams {
                    weather_params: Vec4::ZERO,
                    puddle_tint: Vec4::ONE,
                },
            },
        });
        world.insert_resource(std_mats);
        world.insert_resource(wet_mats);

        world.run_system_cached(apply_art_style_preset).unwrap();
        let guo_hero = world
            .resource::<Assets<StandardMaterial>>()
            .get(&hero_rig_h)
            .unwrap()
            .clone();
        let guo_wet = world
            .resource::<Assets<SongWetPavementMaterial>>()
            .get(&wet_h)
            .unwrap()
            .base
            .base_color;
        let ecs_delta_l =
            (srgb_to_cie_lab_lstar(guo_hero.base_color) - srgb_to_cie_lab_lstar(guo_wet)).abs();
        assert!(
            ecs_delta_l >= 14.0,
            "ECS hero-vs-wet-paving |ΔL*|={ecs_delta_l:.2}"
        );
        assert!(guo_hero.emissive.red > 0.10);

        // Switch to SongPhotoreal (`w = 0.0`) -> keeps subtle physical hero separation (>= 8.5 JND)
        // while staying clearly distinct from GuomanHuijuan and restoring bit-for-bit on round-trip!
        world
            .resource_mut::<ActiveArtStyle>()
            .set_style(ArtStyleOption::SongPhotoreal, true);
        world.run_system_cached(apply_art_style_preset).unwrap();
        let pho_hero = world
            .resource::<Assets<StandardMaterial>>()
            .get(&hero_rig_h)
            .unwrap()
            .clone();
        let pho_wet = world
            .resource::<Assets<SongWetPavementMaterial>>()
            .get(&wet_h)
            .unwrap()
            .base
            .base_color;
        let pho_delta_l =
            (srgb_to_cie_lab_lstar(pho_hero.base_color) - srgb_to_cie_lab_lstar(pho_wet)).abs();
        assert!(
            pho_delta_l >= 8.5,
            "SongPhotoreal hero-vs-wet-paving |ΔL*| must exceed 8.5 JND (got {pho_delta_l:.2})"
        );
        assert!(
            ecs_delta_l > pho_delta_l + 4.0,
            "GuomanHuijuan ({ecs_delta_l:.2}) must remain distinctly stronger than SongPhotoreal ({pho_delta_l:.2})"
        );
        assert!(
            guo_hero.emissive.red > pho_hero.emissive.red * 1.6,
            "Guoman hero rim ({:.3}) must remain distinctly stronger than Photoreal ({:.3})",
            guo_hero.emissive.red,
            pho_hero.emissive.red
        );
        assert_ne!(guo_wet, pho_wet);

        // Round-trip GuomanHuijuan -> SongPhotoreal -> GuomanHuijuan -> SongPhotoreal reverts bit-for-bit!
        world
            .resource_mut::<ActiveArtStyle>()
            .set_style(ArtStyleOption::GuomanHuijuan, true);
        world.run_system_cached(apply_art_style_preset).unwrap();
        let guo_hero_rt = world
            .resource::<Assets<StandardMaterial>>()
            .get(&hero_rig_h)
            .unwrap()
            .clone();
        let guo_wet_rt = world
            .resource::<Assets<SongWetPavementMaterial>>()
            .get(&wet_h)
            .unwrap()
            .base
            .base_color;
        assert_eq!(guo_hero_rt.base_color, guo_hero.base_color);
        assert_eq!(guo_hero_rt.emissive, guo_hero.emissive);
        assert_eq!(guo_wet_rt, guo_wet);

        world
            .resource_mut::<ActiveArtStyle>()
            .set_style(ArtStyleOption::SongPhotoreal, true);
        world.run_system_cached(apply_art_style_preset).unwrap();
        let pho_hero_rt = world
            .resource::<Assets<StandardMaterial>>()
            .get(&hero_rig_h)
            .unwrap();
        let pho_wet_rt = world
            .resource::<Assets<SongWetPavementMaterial>>()
            .get(&wet_h)
            .unwrap()
            .base
            .base_color;
        assert_eq!(pho_hero_rt.base_color, pho_hero.base_color);
        assert_eq!(pho_hero_rt.emissive, pho_hero.emissive);
        assert_eq!(pho_wet_rt, pho_wet);
    }

    #[test]
    fn b3_perspective_horizon_fog_extends_beyond_5km_while_preserving_ortho_presets() {
        let mut world = World::new();
        world.insert_resource(GuomanArtStyleLibrary::default());
        world.insert_resource(ActiveArtStyle::new(ArtStyleOption::GuomanHuijuan));
        world.insert_resource(TimeOfDay {
            phase: 0.10,
            target_phase: 0.10,
        });
        world.insert_resource(CameraMode::IsometricOrtho);
        world.spawn((SunLight, DirectionalLight::default(), Transform::default()));
        let cam = world
            .spawn((Camera3d::default(), DistanceFog::default()))
            .id();

        // 1. IsometricOrtho preserves exact JSON atmosphere fog bounds (`guoman.atmosphere`)
        let expected_start = f32::from(
            GuomanArtStyleLibrary::default()
                .guoman()
                .atmosphere
                .fog_start_m,
        );
        let expected_end = f32::from(
            GuomanArtStyleLibrary::default()
                .guoman()
                .atmosphere
                .fog_end_m,
        );
        world.run_system_cached(apply_art_style_preset).unwrap();
        let ortho_guo_fog = world.get::<DistanceFog>(cam).unwrap().clone();
        match ortho_guo_fog.falloff {
            FogFalloff::Linear { start, end } => {
                assert!((start - expected_start).abs() < 1e-3);
                assert!((end - expected_end).abs() < 1e-3);
            }
            other => panic!("expected linear ortho fog, got {other:?}"),
        }
        assert!((ortho_guo_fog.color.alpha() - 1.0).abs() < 1e-4);

        // 2. ArchVizPerspective extends outdoor horizon sightlines to >= 5.8 km with shan-shui veil!
        *world.resource_mut::<CameraMode>() = CameraMode::ArchVizPerspective;
        world.run_system_cached(apply_art_style_preset).unwrap();
        let persp_guo_fog = world.get::<DistanceFog>(cam).unwrap().clone();
        match persp_guo_fog.falloff {
            FogFalloff::Linear { start, end } => {
                assert!(
                    start >= 400.0 && end >= 5_800.0,
                    "Guoman perspective horizon fog must extend >= 5.8 km (got {start}..{end})"
                );
            }
            other => panic!("expected linear perspective horizon fog, got {other:?}"),
        }
        assert!(
            (0.80..0.95).contains(&persp_guo_fog.color.alpha()),
            "shan-shui aerial veil must preserve distant silhouette legibility (alpha={})",
            persp_guo_fog.color.alpha()
        );

        // 3. SongPhotoreal in ArchVizPerspective also extends >= 6.0 km and remains distinct from Guoman!
        world
            .resource_mut::<ActiveArtStyle>()
            .set_style(ArtStyleOption::SongPhotoreal, true);
        world.run_system_cached(apply_art_style_preset).unwrap();
        let persp_pho_fog = world.get::<DistanceFog>(cam).unwrap().clone();
        match persp_pho_fog.falloff {
            FogFalloff::Linear { start, end } => {
                assert!(
                    start >= 500.0 && end >= 6_200.0,
                    "Photoreal perspective horizon fog must extend >= 6.2 km (got {start}..{end})"
                );
            }
            other => panic!("expected linear perspective horizon fog, got {other:?}"),
        }
        assert_ne!(persp_guo_fog.color, persp_pho_fog.color);
    }

    #[test]
    fn w11_beeswax_lantern_calibration_neutralizes_red_magenta_cast() {
        let raw_guoman = rgb_u8_to_vec3([255, 112, 68]);
        let cal = calibrate_beeswax_lantern_rgb(raw_guoman);
        assert!(
            cal.y >= 0.78 && cal.z >= 0.54,
            "calibrated beeswax lantern RGB must lift green/blue out of magenta-red cast: {cal:?}"
        );
        assert!(
            cal.x >= cal.y && cal.y >= cal.z,
            "calibrated lantern RGB must preserve warm beeswax ordering: {cal:?}"
        );
    }

    #[test]
    fn w12_distant_and_hidden_lanterns_skip_point_light_mutation() {
        use jianghu_sim::SimWorld;

        let mut world = World::new();
        let mut sim = SimWorld::new(42, 512, 96, &jianghu_core::ContentRegistry::default());
        sim.player.x_mm = 0;
        sim.player.z_mm = 0;
        sim.player.elevation_mm = 0;
        world.insert_resource(SimRes(sim));
        world.insert_resource(GuomanArtStyleLibrary::default());
        world.insert_resource(ActiveArtStyle::new(ArtStyleOption::GuomanHuijuan));
        world.insert_resource(TimeOfDay {
            phase: 1.0,
            target_phase: 1.0,
        });

        let sentinel_intensity = 123.5_f32;
        let near_visible = world
            .spawn((
                DuskLampLight {
                    base_intensity: 100.0,
                    phase: 0.0,
                },
                PointLight {
                    intensity: sentinel_intensity,
                    ..default()
                },
                GlobalTransform::from_translation(Vec3::new(12.0, 2.5, 8.0)),
                Visibility::Visible,
            ))
            .id();
        let far_visible = world
            .spawn((
                DuskLampLight {
                    base_intensity: 100.0,
                    phase: 0.0,
                },
                PointLight {
                    intensity: sentinel_intensity,
                    ..default()
                },
                GlobalTransform::from_translation(Vec3::new(90.0, 2.5, 0.0)),
                Visibility::Visible,
            ))
            .id();
        let near_hidden = world
            .spawn((
                DuskLampLight {
                    base_intensity: 100.0,
                    phase: 0.0,
                },
                PointLight {
                    intensity: sentinel_intensity,
                    ..default()
                },
                GlobalTransform::from_translation(Vec3::new(10.0, 2.5, 4.0)),
                Visibility::Hidden,
            ))
            .id();
        let taa_cam = world
            .spawn((
                Camera3d::default(),
                bevy::anti_alias::taa::TemporalAntiAliasing::default(),
                ContrastAdaptiveSharpening::default(),
            ))
            .id();

        world.run_system_cached(apply_art_style_preset).unwrap();

        let near_vis_intensity = world.get::<PointLight>(near_visible).unwrap().intensity;
        let far_vis_intensity = world.get::<PointLight>(far_visible).unwrap().intensity;
        let near_hid_intensity = world.get::<PointLight>(near_hidden).unwrap().intensity;
        let taa_cas = world
            .get::<ContrastAdaptiveSharpening>(taa_cam)
            .unwrap()
            .clone();

        assert!(
            (near_vis_intensity - sentinel_intensity).abs() > 10.0,
            "near visible lantern within 58 m must receive live dusk modulation (got {near_vis_intensity})"
        );
        assert_eq!(
            far_vis_intensity, sentinel_intensity,
            "far lantern (> 58 m) must skip redundant PointLight mutation"
        );
        assert_eq!(
            near_hid_intensity, sentinel_intensity,
            "hidden lantern (Visibility::Hidden) must skip redundant PointLight mutation"
        );
        assert!(
            taa_cas.enabled && taa_cas.denoise && taa_cas.sharpening_strength >= 0.48 - 1e-6,
            "TAA camera must maintain post-TAA CAS brushwork floor >= 0.48 (enabled={}, denoise={}, strength={})",
            taa_cas.enabled,
            taa_cas.denoise,
            taa_cas.sharpening_strength,
        );
    }

    #[test]
    fn w19_live_guoman_style_tames_ibl_ambient_bloom_and_rim_specular_flood() {
        use crate::textures::{SongWeatheredFacadeExt, SongWeatheredFacadeParams};
        use bevy::pbr::ExtendedMaterial;
        use jianghu_sim::{SimWorld, WeatherRegime};

        let lib = GuomanArtStyleLibrary::default();
        assert_eq!(
            lib.guoman().lighting.env_map_intensity_bps,
            9_800,
            "Guoman preset env_map_intensity_bps must be calibrated to 9800"
        );

        let mut world = World::new();
        let mut sim = SimWorld::new(42, 64, 16, &jianghu_core::ContentRegistry::default());
        sim.weather.regime = WeatherRegime::ClearSunlit;
        sim.player.is_indoors = false;
        world.insert_resource(SimRes(sim));
        world.insert_resource(lib);
        world.insert_resource(ActiveArtStyle::new(ArtStyleOption::GuomanHuijuan));
        world.insert_resource(CameraMode::ArchVizPerspective);
        world.insert_resource(TimeOfDay {
            phase: 0.10,
            target_phase: 0.10,
        });
        world.insert_resource(GlobalAmbientLight::default());
        world.insert_resource(ArtStyleMaterialBaselines::default());

        let mut facade_mats = Assets::<SongWeatheredFacadeMaterial>::default();
        let roof_h = facade_mats.add(ExtendedMaterial {
            base: StandardMaterial {
                base_color: Color::srgb(0.28, 0.31, 0.35),
                perceptual_roughness: 1.0,
                reflectance: crate::world_render::CLAY_ROOF_REFLECTANCE,
                ..default()
            },
            extension: SongWeatheredFacadeExt {
                facade_cfg: SongWeatheredFacadeParams {
                    weather_params: Vec4::new(0.0, 0.8, 0.9, 0.7),
                    aging_params: Vec4::new(0.95, 0.58, 0.5, 1.25),
                    gi_bounce_params: Vec4::new(0.28, 0.25, 0.20, 1.0),
                },
            },
        });
        world.insert_resource(facade_mats);

        let cam_ent = world
            .spawn((
                Camera3d::default(),
                Bloom::NATURAL,
                AtmosphereEnvironmentMapLight::default(),
            ))
            .id();

        world.run_system_cached(apply_art_style_preset).unwrap();

        let ibl = world
            .get::<AtmosphereEnvironmentMapLight>(cam_ent)
            .unwrap()
            .intensity;
        let bloom = world.get::<Bloom>(cam_ent).unwrap().intensity;
        let amb = world.resource::<GlobalAmbientLight>().brightness;
        let roof_mat = &world
            .resource::<Assets<SongWeatheredFacadeMaterial>>()
            .get(&roof_h)
            .unwrap()
            .base;
        let roof_rim = roof_mat.emissive.red;

        assert!(
            (1.10..=1.75).contains(&ibl),
            "live Guoman sky IBL intensity must stay balanced in [1.10, 1.75] (got {ibl:.3})"
        );
        assert!(
            (1_050.0..=1_450.0).contains(&amb),
            "live Guoman pure-diffuse GlobalAmbientLight must lift shadows into [1050, 1450] (got {amb:.1})"
        );
        assert!(
            bloom <= 0.14,
            "live daytime Guoman bloom intensity must stay restrained <= 0.14 (got {bloom:.4})"
        );
        assert!(
            (0.20..=0.26).contains(&roof_rim),
            "live Guoman roof Fresnel rim strength must be damped into [0.20, 0.26] (got {roof_rim:.4})"
        );
        assert!(
            (roof_mat.reflectance - crate::world_render::CLAY_ROOF_REFLECTANCE).abs() < 1e-6,
            "matte clay roof reflectance must stay locked at 0.12 (got {:.4})",
            roof_mat.reflectance
        );

        // Entering an ordinary non-tavern Song interior (`ArchVizPerspective` + `is_indoors`)
        // lifts pure-Lambertian diffuse fill while keeping sky IBL specular unchanged.
        world.resource_mut::<SimRes>().0.player.is_indoors = true;
        world.run_system_cached(apply_art_style_preset).unwrap();
        let indoor_amb = world.resource::<GlobalAmbientLight>().brightness;
        let indoor_ibl = world
            .get::<AtmosphereEnvironmentMapLight>(cam_ent)
            .unwrap()
            .intensity;
        assert!(
            indoor_amb > amb + 200.0,
            "non-tavern ArchViz interiors must lift pure-diffuse ambient fill by > 200 (outdoor={amb:.1}, indoor={indoor_amb:.1})"
        );
        assert!(
            (indoor_ibl - ibl).abs() < 1e-4,
            "indoor diffuse lift must not raise sky IBL specular (outdoor={ibl:.3}, indoor={indoor_ibl:.3})"
        );
    }

    #[test]
    fn w19_p2_clay_roof_textures_excluded_from_glazed_tex_ids_and_preserve_matte_reflectance() {
        use crate::textures::{SongWeatheredFacadeExt, SongWeatheredFacadeParams};
        use bevy::pbr::ExtendedMaterial;
        use std::collections::HashSet;

        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()));
        app.init_asset::<Image>();
        app.init_asset::<Mesh>();
        app.init_asset::<StandardMaterial>();
        app.init_asset::<WorldAsset>();
        app.init_asset::<AnimationClip>();
        app.init_asset::<Gltf>();

        let asset_server = app.world().resource::<AssetServer>().clone();
        let (tex, _) = {
            let mut images = app.world_mut().resource_mut::<Assets<Image>>();
            ProceduralTextures::build(&asset_server, &mut images, true)
        };

        let glazed_ids: HashSet<AssetId<Image>> =
            collect_glazed_porcelain_tex_ids(&tex).into_iter().collect();
        assert!(
            glazed_ids.contains(&tex.celadon_glaze.diffuse.id()),
            "true porcelain celadon_glaze must remain in glazed_tex_ids"
        );
        assert!(
            glazed_ids.contains(&tex.celadon_tile.id()),
            "true porcelain celadon_tile must remain in glazed_tex_ids"
        );
        for (label, clay_id) in [
            ("cinema_glazed_tile", tex.cinema_glazed_tile.diffuse.id()),
            ("roof_tile", tex.roof_tile.diffuse.id()),
            ("roof_slate", tex.roof_slate.diffuse.id()),
            ("kawara_tile", tex.kawara_tile.diffuse.id()),
        ] {
            assert!(
                !glazed_ids.contains(&clay_id),
                "matte fired-clay roof texture `{label}` must be excluded from glazed_tex_ids"
            );
        }

        // Verify live `apply_art_style_preset` preserves `perceptual_roughness == 1.0` and
        // `reflectance == 0.12` on all 4 matte clay roof textures while still boosting porcelain!
        let mut world = World::new();
        world.insert_resource(GuomanArtStyleLibrary::default());
        world.insert_resource(ActiveArtStyle::new(ArtStyleOption::GuomanHuijuan));
        world.insert_resource(TimeOfDay {
            phase: 0.12,
            target_phase: 0.12,
        });
        world.insert_resource(ArtStyleMaterialBaselines::default());

        let mut facade_mats = Assets::<SongWeatheredFacadeMaterial>::default();
        let make_facade = |mats: &mut Assets<SongWeatheredFacadeMaterial>,
                           diffuse: Handle<Image>,
                           rough: f32,
                           refl: f32| {
            mats.add(ExtendedMaterial {
                base: StandardMaterial {
                    base_color: Color::srgb(0.32, 0.36, 0.40),
                    base_color_texture: Some(diffuse),
                    perceptual_roughness: rough,
                    reflectance: refl,
                    metallic: 0.0,
                    ..default()
                },
                extension: SongWeatheredFacadeExt {
                    facade_cfg: SongWeatheredFacadeParams {
                        weather_params: Vec4::new(0.0, 0.88, 1.05, 0.72),
                        aging_params: Vec4::new(0.95, 0.58, 0.5, 1.25),
                        gi_bounce_params: Vec4::new(0.28, 0.25, 0.20, 1.0),
                    },
                },
            })
        };

        let clay_handles = [
            (
                "cinema_glazed_tile",
                make_facade(
                    &mut facade_mats,
                    tex.cinema_glazed_tile.diffuse.clone(),
                    1.0,
                    crate::world_render::CLAY_ROOF_REFLECTANCE,
                ),
            ),
            (
                "roof_tile",
                make_facade(
                    &mut facade_mats,
                    tex.roof_tile.diffuse.clone(),
                    1.0,
                    crate::world_render::CLAY_ROOF_REFLECTANCE,
                ),
            ),
            (
                "roof_slate",
                make_facade(
                    &mut facade_mats,
                    tex.roof_slate.diffuse.clone(),
                    1.0,
                    crate::world_render::CLAY_ROOF_REFLECTANCE,
                ),
            ),
            (
                "kawara_tile",
                make_facade(
                    &mut facade_mats,
                    tex.kawara_tile.diffuse.clone(),
                    1.0,
                    crate::world_render::CLAY_ROOF_REFLECTANCE,
                ),
            ),
        ];
        let celadon_h = make_facade(
            &mut facade_mats,
            tex.celadon_glaze.diffuse.clone(),
            0.50,
            0.34,
        );

        world.insert_resource(tex);
        world.insert_resource(facade_mats);
        world.run_system_cached(apply_art_style_preset).unwrap();

        let mats = world.resource::<Assets<SongWeatheredFacadeMaterial>>();
        for (label, handle) in &clay_handles {
            let base = &mats.get(handle).unwrap().base;
            assert!(
                (base.perceptual_roughness - 1.0).abs() < 1e-6,
                "clay roof `{label}` roughness must stay 1.0 (got {:.4})",
                base.perceptual_roughness
            );
            assert!(
                (base.reflectance - crate::world_render::CLAY_ROOF_REFLECTANCE).abs() < 1e-6,
                "clay roof `{label}` reflectance must stay 0.12 (got {:.4})",
                base.reflectance
            );
        }
        let celadon = &mats.get(&celadon_h).unwrap().base;
        assert!(
            celadon.perceptual_roughness < 0.50 && celadon.reflectance > 0.34,
            "true porcelain celadon_glaze must still receive glazed Guoman sheen (rough={:.4}, refl={:.4})",
            celadon.perceptual_roughness,
            celadon.reflectance
        );
    }
}
