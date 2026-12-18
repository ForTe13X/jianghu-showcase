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

use std::collections::HashMap;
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
    actors::ActorMaterials,
    interior_gi_m87::AfterlightGiState,
    textures::BotaniqWindMaterial,
    world_render::{
        CameraMode, CinemaScopeState, DuskLampLight, LanternPointLight, SunLight, TimeOfDay,
    },
};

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

/// Caches baseline material colors once so `国漫绘卷` contrast/emissive boosts revert bit-for-bit
/// when switching back to `写实古韵` (`song_photoreal`).
#[derive(Resource, Default)]
pub struct ArtStyleMaterialBaselines {
    last_applied_blend: Option<f32>,
    last_hero_uniform: Option<u8>,
    hero_sash_base: Option<(Color, LinearRgba)>,
    foliage_bases: HashMap<AssetId<BotaniqWindMaterial>, Color>,
    lantern_emissive_bases: HashMap<AssetId<StandardMaterial>, LinearRgba>,
    lantern_scan_done: bool,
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

#[derive(bevy::ecs::system::SystemParam)]
pub struct ArtStyleMaterialParams<'w> {
    baselines: Option<ResMut<'w, ArtStyleMaterialBaselines>>,
    actors: Option<Res<'w, ActorMaterials>>,
    std_mats: Option<ResMut<'w, Assets<StandardMaterial>>>,
    wind_mats: Option<ResMut<'w, Assets<BotaniqWindMaterial>>>,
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
        ),
        With<Camera3d>,
    >,
    mut lantern_lights_q: Query<(&LanternPointLight, &mut PointLight), Without<DuskLampLight>>,
    mut dusk_lights_q: Query<(&DuskLampLight, &mut PointLight), Without<LanternPointLight>>,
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

    let photo = library.photoreal();
    let guoman = library.guoman();

    let p = ctx.tod.as_deref().map_or(0.0, |t| t.phase.clamp(0.0, 1.0));
    let sunset = (1.0 - ((p - 0.52) / 0.48).abs()).clamp(0.0, 1.0);
    let dusk_sq = p * p;

    let sim_opt = ctx.sim_res.as_deref().map(|s| &s.0);
    let in_tomb = sim_opt.is_some_and(|s| s.active_tomb.active_inside);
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
    // In Qinghe the street and the awning share the same sky opening.
    // Use the actual weather-adjusted sun on this frame. Fade the extra
    // glow of the lamps as daylight takes over, keeping their flame and
    // the cool fill on the shaded side of the silk.
    let day = if !in_tomb
        && !is_indoors
        && !in_linan
        && sim_opt.is_some_and(|s| s.active_region == jianghu_world::WorldRegionId::QingheTown)
    {
        let t = ((sun_lux - 7_000.) / 23_000.).clamp(0., 1.);
        w * t * t * (3.0 - 2.0 * t)
    } else {
        0.
    };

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
    ) in &mut cam_q
    {
        let under_blind = under_blind && player_view;
        if let Some(mut grade) = grade_opt {
            *grade = blended_grade.clone();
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
        }
        if let Some(mut tone) = tone_opt {
            *tone = Tonemapping::AgX;
        }
        if let Some(mut cas) = cas_opt {
            cas.enabled = true;
            cas.sharpening_strength = lerp_f32(
                bps_f32(photo.color_grading.cas_sharpening_bps),
                bps_f32(guoman.color_grading.cas_sharpening_bps),
                w,
            );
            if under_blind {
                cas.sharpening_strength = cas.sharpening_strength.min(0.25);
            }
        }
        if let Some(mut vfog) = vfog_opt {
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
                let weather_ev_comp = match weather_regime {
                    jianghu_sim::WeatherRegime::MonsoonSquall => 0.18,
                    jianghu_sim::WeatherRegime::JiangnanRain => 0.14,
                    jianghu_sim::WeatherRegime::MountainMist => 0.08,
                    jianghu_sim::WeatherRegime::GoldenAfterglow => 0.04,
                    _ => 0.0,
                };
                let indoor_archviz = cam_is_archviz && is_indoors;
                let mut ev = crate::interior_gi_m87::calibrated_chiaroscuro_ev100(
                    p,
                    weather_ev_comp,
                    indoor_archviz,
                    false,
                    gi.active_cube.sky_occlusion,
                );
                if in_linan {
                    ev += 0.25 * (1.0 - dusk_sq);
                }
                exp.ev100 = ev + ev_delta;
            } else {
                exp.ev100 = lerp_f32(ev_photo, ev_guoman, w) - p * 1.85;
            }
            exp.ev100 += day * if under_blind { 0.11 } else { 0.24 };
        }

        if let Some(mut ibl) = ibl_opt {
            let ratio = lerp_f32(
                1.0,
                f32::from(guoman.lighting.env_map_intensity_bps)
                    / f32::from(photo.lighting.env_map_intensity_bps.max(1)),
                w,
            );
            if sim_opt.is_some() {
                let mut base = (2.34 * (1.0 - p * 0.72) + 0.42 * p) * (0.93 + w_sun_mul * 0.11);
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
        }

        if let Some(mut fog) = fog_opt {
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
                fog.color = Color::srgba(f_rgb.x, f_rgb.y, f_rgb.z, 1.0);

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
            }
        }
    }

    if in_tomb {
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
            let mut base_b =
                (1_400.0 * (1.0 - p * 0.76) + 250.0 * p) * (0.90 + fog_fac * 0.14) * overcast_fill
                    + if indoor_archviz { 60.0 } else { 0.0 };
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
    }

    // 4. Subtle warm lantern point-light boost (idempotent from `base_intensity`)
    let lantern_warmth = lerp_f32(
        bps_f32(photo.lighting.lantern_warmth_bps),
        bps_f32(guoman.lighting.lantern_warmth_bps),
        w,
    );
    let lantern_rgb = lerp_vec3(
        rgb_u8_to_vec3(photo.lighting.lantern_color_rgb),
        rgb_u8_to_vec3(guoman.lighting.lantern_color_rgb),
        w,
    );
    let lantern_color = Color::srgb(lantern_rgb.x, lantern_rgb.y, lantern_rgb.z);
    let sim_t = sim_opt.map_or(0.0, |s| s.tick as f32 / 60.0);
    for (lp, mut pl) in &mut lantern_lights_q {
        let destroyed = sim_opt
            .and_then(|s| s.scene.props.get(lp.prop_idx))
            .is_some_and(|prop| prop.is_destroyed);
        if destroyed {
            pl.intensity = 0.0;
        } else {
            let flicker = 1.0 + (sim_t * 7.3 + lp.prop_idx as f32 * 1.9).sin() * 0.09;
            pl.intensity = lp.base_intensity * flicker * lantern_warmth * (1.0 - day * 0.46);
            pl.color = lantern_color;
        }
    }
    let lamp_mul =
        (0.34 + sunset * 1.9 + dusk_sq * 4.4) * 2.75 * lantern_warmth * (1.0 - day * 0.72);
    for (dl, mut pl) in &mut dusk_lights_q {
        let flicker = 1.0 + (sim_t * 6.1 + dl.phase).sin() * 0.08;
        pl.intensity = dl.base_intensity * lamp_mul * flicker;
        pl.color = lantern_color;
    }

    // 5. Reversible material accents: warm lantern emissive, hero sash contrast, foliage vibrancy
    if let Some(ref mut baselines) = mat_params.baselines {
        let cur_uniform = mat_params.actors.as_deref().map(|a| a.applied_uniform);
        let blend_dirty = baselines
            .last_applied_blend
            .is_none_or(|prev| (prev - w).abs() > 1e-4);
        let uniform_dirty = cur_uniform != baselines.last_hero_uniform;

        if blend_dirty || uniform_dirty {
            // 5a. Hero sash contrast boost (with uniform-change baseline recapture)
            if let (Some(actors), Some(std_mats)) = (
                mat_params.actors.as_deref(),
                mat_params.std_mats.as_deref_mut(),
            ) && let Some(mut sash_mat) = std_mats.get_mut(&actors.hero_sash_mat)
            {
                if uniform_dirty || baselines.hero_sash_base.is_none() {
                    baselines.hero_sash_base = Some((sash_mat.base_color, sash_mat.emissive));
                }
                if let Some((base_col, base_em)) = baselines.hero_sash_base {
                    let sash_chroma = lerp_f32(
                        bps_f32(photo.stylized_shader.hero_sash_chroma_bps),
                        bps_f32(guoman.stylized_shader.hero_sash_chroma_bps),
                        w,
                    );
                    sash_mat.base_color = boost_srgb_chroma(base_col, sash_chroma);
                    let rim_tint = rgb_u8_to_vec3(guoman.stylized_shader.rim_light_color_rgb);
                    let rim_lift = 0.035 * w;
                    sash_mat.emissive = LinearRgba::new(
                        base_em.red + rim_tint.x * rim_lift,
                        base_em.green + rim_tint.y * rim_lift,
                        base_em.blue + rim_tint.z * rim_lift,
                        base_em.alpha,
                    );
                }
            }

            // 5b. Warm emissive lantern materials (scanned once on first live material pass)
            if let Some(std_mats) = mat_params.std_mats.as_deref_mut() {
                let hero_sash_id = mat_params.actors.as_deref().map(|a| a.hero_sash_mat.id());
                if !baselines.lantern_scan_done {
                    for (id, mat) in std_mats.iter() {
                        if Some(id) == hero_sash_id {
                            continue;
                        }
                        let e = mat.emissive;
                        if e.red > 0.5 && e.red > e.blue * 1.45 && e.green < e.red * 1.15 {
                            baselines.lantern_emissive_bases.insert(id, e);
                        }
                    }
                    if !baselines.lantern_emissive_bases.is_empty() {
                        baselines.lantern_scan_done = true;
                    }
                }
                let em_boost = lerp_f32(
                    bps_f32(photo.lighting.lantern_emissive_boost_bps),
                    bps_f32(guoman.lighting.lantern_emissive_boost_bps),
                    w,
                );
                for (&id, &base_e) in &baselines.lantern_emissive_bases {
                    if let Some(mut mat) = std_mats.get_mut(id) {
                        mat.emissive = LinearRgba::new(
                            base_e.red * em_boost,
                            base_e.green * (1.0 + (em_boost - 1.0) * 0.88),
                            base_e.blue * (1.0 + (em_boost - 1.0) * 0.65),
                            base_e.alpha,
                        );
                    }
                }
            }

            // 5c. Painterly foliage vibrancy boost (`BotaniqWindMaterial`)
            if let Some(wind_mats) = mat_params.wind_mats.as_deref_mut() {
                let foliage_chroma = lerp_f32(
                    bps_f32(photo.stylized_shader.foliage_vibrancy_bps),
                    bps_f32(guoman.stylized_shader.foliage_vibrancy_bps),
                    w,
                );
                let ids: Vec<_> = wind_mats.iter().map(|(id, _)| id).collect();
                for id in ids {
                    if let Some(mut mat) = wind_mats.get_mut(id) {
                        let base_col = *baselines
                            .foliage_bases
                            .entry(id)
                            .or_insert(mat.base.base_color);
                        mat.base.base_color = boost_srgb_chroma(base_col, foliage_chroma);
                    }
                }
            }

            baselines.last_applied_blend = Some(w);
            baselines.last_hero_uniform = cur_uniform;
        }
    }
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
}
