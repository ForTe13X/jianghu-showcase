//! M104A — Unified Bilingual User Options & Mode Settings SSOT (`jianghu_core::user_options`).
//!
//! Pure deterministic integer/enum state container (zero floats, zero transcendentals,
//! zero SceneTree, zero global RNG, zero external JSON serializer deps):
//! - Unifies ALL player & dev mode controls (`ISO Play` vs `ArchViz Dev`, bilingual locale,
//!   ISO zoom basis points, ArchViz FOV & eye height presets, CinemaScope `2.39:1`, ArchViz
//!   inspection card policy, `[F3]` debug telemetry, weather override, crowd budget, master
//!   audio & mute, and Report-70 Law 5 spec hot-reload toggle).
//! - Deterministic RFC 8259 JSON serialization (`to_json`) and strict bounds-enforced parsing
//!   (`from_json`) using pure Rust `std`.
//! - Anchored by a BLAKE3 `StateHash`-derived `u64` digest (`state_hash`) where mutating any
//!   single option strictly changes the hash.
//! - Default persistence path resolves portably via `JIANGHU_OPTIONS_PATH`, permitted OS config
//!   or temp directories, and a portable relative fallback (`saves/jianghu_user_options.json`);
//!   writing to forbidden system volumes (`C:` or `D:`) is rejected by `validate_persistence_path`.

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

use crate::{StateHash, UiLocale};

/// Schema version persisted in `jianghu_user_options.json`.
pub const USER_OPTIONS_SCHEMA_VERSION: u16 = 1;

/// Canonical filename for persisted user options JSON.
pub const DEFAULT_OPTIONS_FILE_NAME: &str = "jianghu_user_options.json";

/// Environment variable allowing explicit portable override of the user options JSON path.
pub const OPTIONS_PATH_ENV_VAR: &str = "JIANGHU_OPTIONS_PATH";

/// Portable default sentinel / relative fallback path (never hardcodes a machine-specific drive).
///
/// Runtime callers resolve this sentinel through [`resolve_options_path`] / [`resolve_default_options_path`].
pub const DEFAULT_OPTIONS_FILE_PATH: &str = "saves/jianghu_user_options.json";

/// Minimum allowed ISO zoom scale in basis points (`7500` = `0.75x`).
pub const ISO_ZOOM_MIN_BPS: u16 = 7_500;
/// Maximum allowed ISO zoom scale in basis points (`15000` = `1.50x`).
pub const ISO_ZOOM_MAX_BPS: u16 = 15_000;
/// Default ISO zoom scale in basis points (`10000` = `1.00x`).
pub const ISO_ZOOM_DEFAULT_BPS: u16 = 10_000;
/// Discrete ISO zoom steps cycled by the Options Drawer button.
pub const ISO_ZOOM_PRESETS_BPS: [u16; 6] = [7_500, 8_500, 10_000, 11_500, 13_000, 15_000];

/// Strictly allowed ArchViz vertical FOV presets in integer degrees (`35 | 48 | 58 | 68`).
pub const ARCHVIZ_FOV_PRESETS_DEG: [u16; 4] = [35, 48, 58, 68];
/// Default ArchViz vertical FOV in integer degrees (`48 deg`).
pub const ARCHVIZ_FOV_DEFAULT_DEG: u16 = 48;

/// Maximum master audio volume percentage (`0..=100`).
pub const AUDIO_MASTER_MAX_PCT: u8 = 100;
/// Default master audio volume percentage (`85`).
pub const AUDIO_MASTER_DEFAULT_PCT: u8 = 85;
/// Discrete master audio percentage steps cycled by the Options Drawer button.
pub const AUDIO_MASTER_PRESETS_PCT: [u8; 6] = [0, 25, 50, 75, 85, 100];

/// Maximum camera screen-shake intensity percentage (`0..=100`, WCAG 2.2 motion comfort).
pub const SCREEN_SHAKE_MAX_PCT: u8 = 100;
/// Default camera screen-shake intensity percentage (`100`).
pub const SCREEN_SHAKE_DEFAULT_PCT: u8 = 100;
/// Discrete screen-shake intensity percentage steps cycled by the Options Drawer button.
pub const SCREEN_SHAKE_PRESETS_PCT: [u8; 5] = [0, 25, 50, 75, 100];

/// Canonical camera / presentation mode (`[F10]` synced).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[repr(u8)]
pub enum ViewModeOption {
    /// Original Project Zomboid isometric-oblique cutaway gameplay mode (default).
    #[default]
    IsoPlay = 0,
    /// Free perspective ArchViz developer / maintenance inspection mode.
    ArchVizDev = 1,
}

impl ViewModeOption {
    pub const ALL: [Self; 2] = [Self::IsoPlay, Self::ArchVizDev];

    #[inline]
    pub const fn toggle(self) -> Self {
        match self {
            Self::IsoPlay => Self::ArchVizDev,
            Self::ArchVizDev => Self::IsoPlay,
        }
    }

    #[inline]
    pub const fn next(self) -> Self {
        self.toggle()
    }

    #[inline]
    pub const fn is_archviz(self) -> bool {
        matches!(self, Self::ArchVizDev)
    }

    #[inline]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::IsoPlay => "iso_play",
            Self::ArchVizDev => "archviz_dev",
        }
    }

    pub fn from_str_strict(s: &str) -> Result<Self, String> {
        match s {
            "iso_play" => Ok(Self::IsoPlay),
            "archviz_dev" => Ok(Self::ArchVizDev),
            _ => Err(format!(
                "invalid view_mode `{s}` (expected `iso_play` or `archviz_dev`)"
            )),
        }
    }

    #[inline]
    pub const fn label(self, locale: UiLocale) -> &'static str {
        match (self, locale) {
            (Self::IsoPlay, UiLocale::En) => "ISO Play",
            (Self::IsoPlay, UiLocale::Zh) => "等距实战",
            (Self::IsoPlay, UiLocale::Bilingual) => "ISO Play · 等距实战",
            (Self::ArchVizDev, UiLocale::En) => "ArchViz Dev",
            (Self::ArchVizDev, UiLocale::Zh) => "建筑运维",
            (Self::ArchVizDev, UiLocale::Bilingual) => "ArchViz Dev · 建筑运维",
        }
    }
}

/// Zero-recompile selectable art-style presentation mode (`[F8]` / `[O]` synced).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[repr(u8)]
pub enum ArtStyleOption {
    /// *国漫绘卷* (Guoman / ACG wuxia scroll — default).
    #[default]
    GuomanHuijuan = 0,
    /// *写实古韵* (Northern Song photoreal baseline).
    SongPhotoreal = 1,
}

impl ArtStyleOption {
    pub const ALL: [Self; 2] = [Self::GuomanHuijuan, Self::SongPhotoreal];

    #[inline]
    pub const fn as_id(self) -> &'static str {
        match self {
            Self::GuomanHuijuan => "guoman_huijuan",
            Self::SongPhotoreal => "song_photoreal",
        }
    }

    #[inline]
    pub const fn as_str(self) -> &'static str {
        self.as_id()
    }

    pub fn from_id(s: &str) -> Result<Self, String> {
        match s {
            "guoman_huijuan" => Ok(Self::GuomanHuijuan),
            "song_photoreal" => Ok(Self::SongPhotoreal),
            _ => Err(format!(
                "invalid art_style `{s}` (expected `guoman_huijuan` or `song_photoreal`)"
            )),
        }
    }

    pub fn from_str_strict(s: &str) -> Result<Self, String> {
        Self::from_id(s)
    }

    #[inline]
    pub const fn cycle(self) -> Self {
        match self {
            Self::GuomanHuijuan => Self::SongPhotoreal,
            Self::SongPhotoreal => Self::GuomanHuijuan,
        }
    }

    #[inline]
    pub const fn next(self) -> Self {
        self.cycle()
    }

    #[inline]
    pub const fn label(self, locale: UiLocale) -> &'static str {
        match (self, locale) {
            (Self::GuomanHuijuan, UiLocale::Zh) => "国漫绘卷",
            (Self::SongPhotoreal, UiLocale::Zh) => "写实古韵",
            (Self::GuomanHuijuan, UiLocale::Bilingual) => "国漫绘卷 / Guoman",
            (Self::SongPhotoreal, UiLocale::Bilingual) => "写实古韵 / Photoreal",
            (Self::GuomanHuijuan, UiLocale::En) => "Guoman Scroll",
            (Self::SongPhotoreal, UiLocale::En) => "Song Photoreal",
        }
    }
}

/// Canonical ArchViz camera eye height presets (pure integer millimeters).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[repr(u8)]
pub enum ArchVizEyePreset {
    /// Grounded Song pedestrian eye height (`1550 mm` = baseline `+0 mm` offset).
    #[default]
    HumanEye155 = 0,
    /// Elevated gallery / lintel inspection height (`1850 mm` = `+300 mm` offset).
    Gallery185 = 1,
    /// Courtyard architectural overview height (`6000 mm` = `+4450 mm` offset).
    Overview600 = 2,
}

impl ArchVizEyePreset {
    pub const ALL: [Self; 3] = [Self::HumanEye155, Self::Gallery185, Self::Overview600];

    #[inline]
    pub const fn next(self) -> Self {
        match self {
            Self::HumanEye155 => Self::Gallery185,
            Self::Gallery185 => Self::Overview600,
            Self::Overview600 => Self::HumanEye155,
        }
    }

    /// Absolute eye height above player support floor in integer millimeters.
    #[inline]
    pub const fn eye_height_mm(self) -> i32 {
        match self {
            Self::HumanEye155 => 1_550,
            Self::Gallery185 => 1_850,
            Self::Overview600 => 6_000,
        }
    }

    /// Vertical eye offset relative to the `1550 mm` baseline in integer millimeters.
    #[inline]
    pub const fn eye_offset_mm(self) -> i32 {
        self.eye_height_mm() - 1_550
    }

    #[inline]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::HumanEye155 => "human_eye_155",
            Self::Gallery185 => "gallery_185",
            Self::Overview600 => "overview_600",
        }
    }

    pub fn from_str_strict(s: &str) -> Result<Self, String> {
        match s {
            "human_eye_155" => Ok(Self::HumanEye155),
            "gallery_185" => Ok(Self::Gallery185),
            "overview_600" => Ok(Self::Overview600),
            _ => Err(format!(
                "invalid archviz_eye_preset `{s}` (expected `human_eye_155`, `gallery_185`, or `overview_600`)"
            )),
        }
    }

    #[inline]
    pub const fn label(self, locale: UiLocale) -> &'static str {
        match (self, locale) {
            (Self::HumanEye155, UiLocale::En) => "1.55m Human Eye",
            (Self::HumanEye155, UiLocale::Zh) => "1.55米 人眼平视",
            (Self::HumanEye155, UiLocale::Bilingual) => "1.55m Human · 人眼",
            (Self::Gallery185, UiLocale::En) => "1.85m Gallery",
            (Self::Gallery185, UiLocale::Zh) => "1.85米 展厅视点",
            (Self::Gallery185, UiLocale::Bilingual) => "1.85m Gallery · 展厅",
            (Self::Overview600, UiLocale::En) => "6.00m Overview",
            (Self::Overview600, UiLocale::Zh) => "6.00米 庭院鸟瞰",
            (Self::Overview600, UiLocale::Bilingual) => "6.00m Overview · 鸟瞰",
        }
    }
}

/// Visibility policy for the Housing-Agency ArchViz inspection card (`[F7]` synced).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[repr(u8)]
pub enum ArchVizCardPolicy {
    /// Shown automatically in `ArchVizDev` and hidden in `IsoPlay` (default).
    #[default]
    AutoInArchViz = 0,
    /// Always visible in both `IsoPlay` and `ArchVizDev`.
    AlwaysOn = 1,
    /// Hidden in both modes until re-enabled.
    Hidden = 2,
}

impl ArchVizCardPolicy {
    pub const ALL: [Self; 3] = [Self::AutoInArchViz, Self::AlwaysOn, Self::Hidden];

    #[inline]
    pub const fn next(self) -> Self {
        match self {
            Self::AutoInArchViz => Self::AlwaysOn,
            Self::AlwaysOn => Self::Hidden,
            Self::Hidden => Self::AutoInArchViz,
        }
    }

    /// Evaluates whether the ArchViz inspection card should be visible for `view_mode`.
    #[inline]
    pub const fn should_show_card(self, view_mode: ViewModeOption) -> bool {
        match self {
            Self::AutoInArchViz => view_mode.is_archviz(),
            Self::AlwaysOn => true,
            Self::Hidden => false,
        }
    }

    /// Maps an explicit live `[F7]` toggle result back to the minimal consistent policy.
    #[inline]
    pub const fn from_live_toggle(view_mode: ViewModeOption, card_visible: bool) -> Self {
        if card_visible == view_mode.is_archviz() {
            Self::AutoInArchViz
        } else if card_visible {
            Self::AlwaysOn
        } else {
            Self::Hidden
        }
    }

    #[inline]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::AutoInArchViz => "auto_in_archviz",
            Self::AlwaysOn => "always_on",
            Self::Hidden => "hidden",
        }
    }

    pub fn from_str_strict(s: &str) -> Result<Self, String> {
        match s {
            "auto_in_archviz" => Ok(Self::AutoInArchViz),
            "always_on" => Ok(Self::AlwaysOn),
            "hidden" => Ok(Self::Hidden),
            _ => Err(format!(
                "invalid archviz_card_policy `{s}` (expected `auto_in_archviz`, `always_on`, or `hidden`)"
            )),
        }
    }

    #[inline]
    pub const fn label(self, locale: UiLocale) -> &'static str {
        match (self, locale) {
            (Self::AutoInArchViz, UiLocale::En) => "Auto (ArchViz)",
            (Self::AutoInArchViz, UiLocale::Zh) => "建筑模式自动",
            (Self::AutoInArchViz, UiLocale::Bilingual) => "Auto (ArchViz) · 自动",
            (Self::AlwaysOn, UiLocale::En) => "Always On",
            (Self::AlwaysOn, UiLocale::Zh) => "始终显示",
            (Self::AlwaysOn, UiLocale::Bilingual) => "Always On · 常驻",
            (Self::Hidden, UiLocale::En) => "Hidden",
            (Self::Hidden, UiLocale::Zh) => "隐藏卡片",
            (Self::Hidden, UiLocale::Bilingual) => "Hidden · 隐藏",
        }
    }
}

/// Atmospheric / weather override option.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[repr(u8)]
pub enum WeatherOption {
    /// Natural deterministic simulation weather cycle (default).
    #[default]
    Dynamic = 0,
    /// Clear sunlit Song day.
    Clear = 1,
    /// Jiangnan misty rain.
    Rain = 2,
    /// Alpine snowfall.
    Snow = 3,
    /// Lantern-lit golden Song dusk.
    Dusk = 4,
}

impl WeatherOption {
    pub const ALL: [Self; 5] = [
        Self::Dynamic,
        Self::Clear,
        Self::Rain,
        Self::Snow,
        Self::Dusk,
    ];

    #[inline]
    pub const fn next(self) -> Self {
        match self {
            Self::Dynamic => Self::Clear,
            Self::Clear => Self::Rain,
            Self::Rain => Self::Snow,
            Self::Snow => Self::Dusk,
            Self::Dusk => Self::Dynamic,
        }
    }

    #[inline]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Dynamic => "dynamic",
            Self::Clear => "clear",
            Self::Rain => "rain",
            Self::Snow => "snow",
            Self::Dusk => "dusk",
        }
    }

    pub fn from_str_strict(s: &str) -> Result<Self, String> {
        match s {
            "dynamic" => Ok(Self::Dynamic),
            "clear" => Ok(Self::Clear),
            "rain" => Ok(Self::Rain),
            "snow" => Ok(Self::Snow),
            "dusk" => Ok(Self::Dusk),
            _ => Err(format!(
                "invalid weather_override `{s}` (expected `dynamic`, `clear`, `rain`, `snow`, or `dusk`)"
            )),
        }
    }

    #[inline]
    pub const fn label(self, locale: UiLocale) -> &'static str {
        match (self, locale) {
            (Self::Dynamic, UiLocale::En) => "Dynamic Sim",
            (Self::Dynamic, UiLocale::Zh) => "动态天时",
            (Self::Dynamic, UiLocale::Bilingual) => "Dynamic · 动态",
            (Self::Clear, UiLocale::En) => "Clear Sun",
            (Self::Clear, UiLocale::Zh) => "晴日朗照",
            (Self::Clear, UiLocale::Bilingual) => "Clear · 晴朗",
            (Self::Rain, UiLocale::En) => "Jiangnan Rain",
            (Self::Rain, UiLocale::Zh) => "江南烟雨",
            (Self::Rain, UiLocale::Bilingual) => "Rain · 烟雨",
            (Self::Snow, UiLocale::En) => "Alpine Snow",
            (Self::Snow, UiLocale::Zh) => "高山飞雪",
            (Self::Snow, UiLocale::Bilingual) => "Snow · 飞雪",
            (Self::Dusk, UiLocale::En) => "Lantern Dusk",
            (Self::Dusk, UiLocale::Zh) => "暮霞灯市",
            (Self::Dusk, UiLocale::Bilingual) => "Dusk · 暮霞",
        }
    }
}

/// GPU crowd rendering budget preset.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[repr(u8)]
pub enum CrowdBudgetOption {
    /// Balanced 100k simulation crowd display (`<= 3` GPU-VAT batches / `<= 1,536` visible VAT).
    #[default]
    Standard100k = 0,
    /// Full GPU-VAT crowd detail (`<= 8` batches / `<= 4,096` visible VAT).
    HighDetail = 1,
    /// Clean architectural inspection mode (`0` GPU-VAT crowd batches rendered).
    ArchVizClean = 2,
}

impl CrowdBudgetOption {
    pub const ALL: [Self; 3] = [Self::Standard100k, Self::HighDetail, Self::ArchVizClean];

    #[inline]
    pub const fn next(self) -> Self {
        match self {
            Self::Standard100k => Self::HighDetail,
            Self::HighDetail => Self::ArchVizClean,
            Self::ArchVizClean => Self::Standard100k,
        }
    }

    /// Maximum active GPU-VAT crowd batches (`512` citizens/batch).
    #[inline]
    pub const fn max_vat_batches(self) -> usize {
        match self {
            Self::Standard100k => 3,
            Self::HighDetail => 8,
            Self::ArchVizClean => 0,
        }
    }

    /// Maximum visible GPU-VAT citizens permitted under this budget.
    #[inline]
    pub const fn max_visible_vat_citizens(self) -> usize {
        self.max_vat_batches() * 512
    }

    #[inline]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Standard100k => "standard_100k",
            Self::HighDetail => "high_detail",
            Self::ArchVizClean => "archviz_clean",
        }
    }

    pub fn from_str_strict(s: &str) -> Result<Self, String> {
        match s {
            "standard_100k" => Ok(Self::Standard100k),
            "high_detail" => Ok(Self::HighDetail),
            "archviz_clean" => Ok(Self::ArchVizClean),
            _ => Err(format!(
                "invalid crowd_budget `{s}` (expected `standard_100k`, `high_detail`, or `archviz_clean`)"
            )),
        }
    }

    #[inline]
    pub const fn label(self, locale: UiLocale) -> &'static str {
        match (self, locale) {
            (Self::Standard100k, UiLocale::En) => "Standard 100k",
            (Self::Standard100k, UiLocale::Zh) => "标准十万民",
            (Self::Standard100k, UiLocale::Bilingual) => "Standard 100k · 标准",
            (Self::HighDetail, UiLocale::En) => "High Detail",
            (Self::HighDetail, UiLocale::Zh) => "全量精绘",
            (Self::HighDetail, UiLocale::Bilingual) => "High Detail · 精绘",
            (Self::ArchVizClean, UiLocale::En) => "ArchViz Clean",
            (Self::ArchVizClean, UiLocale::Zh) => "建筑净景",
            (Self::ArchVizClean, UiLocale::Bilingual) => "ArchViz Clean · 净景",
        }
    }
}

/// Opt-in GPU compute PBD granular VFX quality tier (`Off` default to respect 12 GiB job caps).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[repr(u8)]
pub enum GpuPbdTier {
    /// Disabled by default (falls back to CPU AVX2 XPBD shards; safe under 12 GiB RAM cap).
    #[default]
    Off = 0,
    /// Opt-in 65,536-grain GPU compute `NeighborGrid3D` PBD tier.
    Low64k = 1,
    /// Opt-in 163,840-grain high-end GPU compute `NeighborGrid3D` PBD tier.
    High160k = 2,
}

impl GpuPbdTier {
    pub const ALL: [Self; 3] = [Self::Off, Self::Low64k, Self::High160k];

    #[inline]
    pub const fn next(self) -> Self {
        match self {
            Self::Off => Self::Low64k,
            Self::Low64k => Self::High160k,
            Self::High160k => Self::Off,
        }
    }

    #[inline]
    pub const fn max_grains(self) -> u32 {
        match self {
            Self::Off => 0,
            Self::Low64k => 65_536,
            Self::High160k => 163_840,
        }
    }

    #[inline]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Off => "off",
            Self::Low64k => "low_64k",
            Self::High160k => "high_160k",
        }
    }

    pub fn from_str_strict(s: &str) -> Result<Self, String> {
        match s {
            "off" => Ok(Self::Off),
            "low_64k" => Ok(Self::Low64k),
            "high_160k" => Ok(Self::High160k),
            _ => Err(format!(
                "invalid vfx_gpu_pbd_tier `{s}` (expected `off`, `low_64k`, or `high_160k`)"
            )),
        }
    }

    #[inline]
    pub const fn label(self, locale: UiLocale) -> &'static str {
        match (self, locale) {
            (Self::Off, UiLocale::En) => "Off (CPU Fallback)",
            (Self::Off, UiLocale::Zh) => "关闭（CPU回退）",
            (Self::Off, UiLocale::Bilingual) => "Off · 关闭",
            (Self::Low64k, UiLocale::En) => "Low (64k GPU)",
            (Self::Low64k, UiLocale::Zh) => "标准（6.4万粒）",
            (Self::Low64k, UiLocale::Bilingual) => "Low 64k · 6.4万粒",
            (Self::High160k, UiLocale::En) => "High (160k GPU)",
            (Self::High160k, UiLocale::Zh) => "极致（16万粒）",
            (Self::High160k, UiLocale::Bilingual) => "High 160k · 16万粒",
        }
    }
}

/// Canonical snake_case JSON token for `UiLocale`.
#[inline]
pub const fn locale_to_str(locale: UiLocale) -> &'static str {
    match locale {
        UiLocale::Zh => "zh",
        UiLocale::Bilingual => "bilingual",
        UiLocale::En => "en",
    }
}

/// Strict snake_case JSON parser for `UiLocale`.
pub fn locale_from_str_strict(s: &str) -> Result<UiLocale, String> {
    match s {
        "zh" => Ok(UiLocale::Zh),
        "bilingual" => Ok(UiLocale::Bilingual),
        "en" => Ok(UiLocale::En),
        _ => Err(format!(
            "invalid locale `{s}` (expected `bilingual`, `en`, or `zh`)"
        )),
    }
}

/// Display label for `UiLocale` (matches `[F11]` live cycle `中文 -> 中/EN -> EN`).
#[inline]
pub const fn format_locale_label(locale: UiLocale) -> &'static str {
    match locale {
        UiLocale::Zh => "简体中文 (中文)",
        UiLocale::Bilingual => "中/EN · 双语",
        UiLocale::En => "English (EN)",
    }
}

/// EN-first / ZH-aux display label for a boolean toggle.
#[inline]
pub const fn format_bool_label(enabled: bool, locale: UiLocale) -> &'static str {
    match (enabled, locale) {
        (true, UiLocale::En) => "ON",
        (false, UiLocale::En) => "OFF",
        (true, UiLocale::Zh) => "开启",
        (false, UiLocale::Zh) => "关闭",
        (true, UiLocale::Bilingual) => "ON · 开启",
        (false, UiLocale::Bilingual) => "OFF · 关闭",
    }
}

/// Pure integer basis-point zoom formatter (`10000 -> "1.00x"`, `7500 -> "0.75x"`).
pub fn format_iso_zoom_bps(bps: u16) -> String {
    let whole = bps / 10_000;
    let hundredths = (bps % 10_000) / 100;
    format!("{whole}.{hundredths:02}x")
}

/// Pure integer FOV formatter (`48 -> "48 deg"`).
pub fn format_archviz_fov_deg(fov_deg: u16) -> String {
    format!("{fov_deg} deg")
}

/// Pure integer master audio formatter (`85, false -> "85%"`).
pub fn format_audio_pct(pct: u8, muted: bool, locale: UiLocale) -> String {
    let clamped = pct.min(AUDIO_MASTER_MAX_PCT);
    if muted {
        match locale {
            UiLocale::En => format!("{clamped}% (Muted)"),
            UiLocale::Zh => format!("{clamped}% (已静音)"),
            UiLocale::Bilingual => format!("{clamped}% (Muted · 静音)"),
        }
    } else {
        format!("{clamped}%")
    }
}

/// Pure integer screen-shake intensity formatter (`100, false -> "100%"`, `100, true -> "100% (Reduced)"`).
pub fn format_screen_shake_pct(pct: u8, reduce_motion: bool, locale: UiLocale) -> String {
    let clamped = pct.min(SCREEN_SHAKE_MAX_PCT);
    if reduce_motion {
        match locale {
            UiLocale::En => format!("{clamped}% (Reduced)"),
            UiLocale::Zh => format!("{clamped}% (已减动效)"),
            UiLocale::Bilingual => format!("{clamped}% (Reduced · 减动效)"),
        }
    } else {
        format!("{clamped}%")
    }
}

/// Pure lexical safety guard refusing `C:` or `D:` drive targets (including Windows extended
/// `\\?\` and `\\.\` prefixes) so persisted user options never write to OS or forbidden volumes.
pub fn validate_persistence_path(path: &Path) -> Result<(), String> {
    let text = path.to_string_lossy();
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return Err("options persistence path must not be empty".to_owned());
    }
    let stripped = trimmed
        .strip_prefix(r"\\?\")
        .or_else(|| trimmed.strip_prefix(r"\\.\"))
        .or_else(|| trimmed.strip_prefix("//?/"))
        .or_else(|| trimmed.strip_prefix("//./"))
        .unwrap_or(trimmed);
    let bytes = stripped.as_bytes();
    if bytes.len() >= 2 && bytes[1] == b':' {
        let drive = bytes[0].to_ascii_uppercase();
        if drive == b'C' || drive == b'D' {
            return Err(format!(
                "refusing forbidden drive `{}:` in options path `{trimmed}`; use a portable or non-system path",
                drive as char
            ));
        }
    }
    Ok(())
}

/// Resolves the portable default user options file path using environment overrides and safe
/// OS config/temp fallbacks, never hardcoding a machine-specific drive path:
/// 1. `JIANGHU_OPTIONS_PATH` (when set, non-empty, and valid per [`validate_persistence_path`])
/// 2. Permitted OS config dir (`XDG_CONFIG_HOME`, `APPDATA`, `LOCALAPPDATA`, or `HOME/.config`)
/// 3. Permitted OS temp dir (`TEMP`, `TMP`, `TMPDIR`, or `temp_dir`) under `jianghu/`
/// 4. Portable relative fallback (`saves/jianghu_user_options.json`)
pub fn resolve_default_options_path_with<F>(env_var: F, temp_dir: &Path) -> PathBuf
where
    F: Fn(&str) -> Option<String>,
{
    let non_empty = |key: &str| -> Option<String> {
        env_var(key)
            .map(|v| v.trim().to_owned())
            .filter(|v| !v.is_empty())
    };

    if let Some(explicit) = non_empty(OPTIONS_PATH_ENV_VAR) {
        let mut candidate = PathBuf::from(explicit);
        if candidate.is_dir() {
            candidate = candidate.join(DEFAULT_OPTIONS_FILE_NAME);
        }
        if validate_persistence_path(&candidate).is_ok() {
            return candidate;
        }
    }

    for config_key in ["XDG_CONFIG_HOME", "APPDATA", "LOCALAPPDATA"] {
        if let Some(base) = non_empty(config_key) {
            let candidate = PathBuf::from(base)
                .join("jianghu")
                .join(DEFAULT_OPTIONS_FILE_NAME);
            if validate_persistence_path(&candidate).is_ok() {
                return candidate;
            }
        }
    }

    if let Some(home) = non_empty("HOME") {
        let candidate = PathBuf::from(home)
            .join(".config")
            .join("jianghu")
            .join(DEFAULT_OPTIONS_FILE_NAME);
        if validate_persistence_path(&candidate).is_ok() {
            return candidate;
        }
    }

    for temp_key in ["TEMP", "TMP", "TMPDIR"] {
        if let Some(base) = non_empty(temp_key) {
            let candidate = PathBuf::from(base)
                .join("jianghu")
                .join(DEFAULT_OPTIONS_FILE_NAME);
            if validate_persistence_path(&candidate).is_ok() {
                return candidate;
            }
        }
    }

    if !temp_dir.as_os_str().is_empty() {
        let candidate = temp_dir.join("jianghu").join(DEFAULT_OPTIONS_FILE_NAME);
        if validate_persistence_path(&candidate).is_ok() {
            return candidate;
        }
    }

    PathBuf::from(DEFAULT_OPTIONS_FILE_PATH)
}

/// Resolves the portable default user options file path against the live process environment.
pub fn resolve_default_options_path() -> PathBuf {
    resolve_default_options_path_with(|k| std::env::var(k).ok(), &std::env::temp_dir())
}

/// Resolves `configured`: if it matches the sentinel [`DEFAULT_OPTIONS_FILE_PATH`], expands to
/// [`resolve_default_options_path()`]; otherwise returns `configured` verbatim (preserving
/// explicit CLI `--options-file` and test paths).
pub fn resolve_options_path(configured: &Path) -> PathBuf {
    if configured == Path::new(DEFAULT_OPTIONS_FILE_PATH) {
        resolve_default_options_path()
    } else {
        configured.to_path_buf()
    }
}

/// Ordered list of backward-compatible fallback paths checked when loading the default options
/// path for the first time (if `primary` does not yet exist on disk).
pub fn legacy_options_fallback_paths_with<F>(
    primary: &Path,
    env_var: F,
    temp_dir: &Path,
) -> Vec<PathBuf>
where
    F: Fn(&str) -> Option<String>,
{
    let mut out: Vec<PathBuf> = Vec::new();
    let mut push_unique = |p: PathBuf| {
        if p != primary && validate_persistence_path(&p).is_ok() && !out.contains(&p) {
            out.push(p);
        }
    };

    for temp_key in ["TEMP", "TMP", "TMPDIR"] {
        if let Some(base) = env_var(temp_key) {
            let trimmed = base.trim();
            if !trimmed.is_empty() {
                push_unique(
                    PathBuf::from(trimmed)
                        .join("jianghu")
                        .join(DEFAULT_OPTIONS_FILE_NAME),
                );
            }
        }
    }
    if !temp_dir.as_os_str().is_empty() {
        push_unique(temp_dir.join("jianghu").join(DEFAULT_OPTIONS_FILE_NAME));
    }
    push_unique(PathBuf::from(DEFAULT_OPTIONS_FILE_PATH));
    push_unique(PathBuf::from(DEFAULT_OPTIONS_FILE_NAME));
    out
}

/// Ordered list of backward-compatible fallback paths against the live process environment.
pub fn legacy_options_fallback_paths(primary: &Path) -> Vec<PathBuf> {
    legacy_options_fallback_paths_with(primary, |k| std::env::var(k).ok(), &std::env::temp_dir())
}

/// Unified deterministic player & developer options Single Source of Truth (`SSOT`).
///
/// Contains strictly integer/enum/bool fields (zero floats, zero SceneTree, zero global RNG).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct UserOptions {
    pub view_mode: ViewModeOption,
    pub art_style: ArtStyleOption,
    pub locale: UiLocale,
    pub iso_zoom_bps: u16,
    pub archviz_fov_deg: u16,
    pub archviz_eye_preset: ArchVizEyePreset,
    pub cinemascope_239: bool,
    pub archviz_card_policy: ArchVizCardPolicy,
    pub show_debug_hud: bool,
    pub weather_override: WeatherOption,
    pub crowd_budget: CrowdBudgetOption,
    pub audio_master_pct: u8,
    pub audio_muted: bool,
    pub spec_hot_reload: bool,
    /// WCAG 2.2 camera screen-shake intensity (`0..=100`, default `100`).
    pub screen_shake_pct: u8,
    /// WCAG 2.2 Reduce Motion toggle (`false` default; suppresses camera shake when `true`).
    pub reduce_motion: bool,
    /// WCAG 2.2 High-Contrast UI toggle (`false` default; elevates modal/HUD contrast to AAA).
    pub high_contrast_ui: bool,
    /// Opt-in R4 GPU compute PBD granular VFX tier (`Off` default).
    #[serde(default)]
    pub vfx_gpu_pbd_tier: GpuPbdTier,
}

impl Default for UserOptions {
    fn default() -> Self {
        Self {
            view_mode: ViewModeOption::IsoPlay,
            art_style: ArtStyleOption::GuomanHuijuan,
            locale: UiLocale::Zh,
            iso_zoom_bps: ISO_ZOOM_DEFAULT_BPS,
            archviz_fov_deg: ARCHVIZ_FOV_DEFAULT_DEG,
            archviz_eye_preset: ArchVizEyePreset::HumanEye155,
            cinemascope_239: false,
            archviz_card_policy: ArchVizCardPolicy::AutoInArchViz,
            show_debug_hud: false,
            weather_override: WeatherOption::Dynamic,
            crowd_budget: CrowdBudgetOption::Standard100k,
            audio_master_pct: AUDIO_MASTER_DEFAULT_PCT,
            audio_muted: false,
            spec_hot_reload: true,
            screen_shake_pct: SCREEN_SHAKE_DEFAULT_PCT,
            reduce_motion: false,
            high_contrast_ui: false,
            vfx_gpu_pbd_tier: GpuPbdTier::Off,
        }
    }
}

impl UserOptions {
    /// Resets every option to its canonical default value.
    pub fn reset_defaults(&mut self) {
        *self = Self::default();
    }

    /// Returns `true` iff `fov_deg` is one of the strictly supported presets (`35 | 48 | 58 | 68`).
    #[inline]
    pub const fn is_valid_archviz_fov(fov_deg: u16) -> bool {
        matches!(fov_deg, 35 | 48 | 58 | 68)
    }

    /// Validates all numeric bounds strictly; rejects out-of-range zoom, FOV, or volume.
    pub fn validate(&self) -> Result<(), String> {
        if !(ISO_ZOOM_MIN_BPS..=ISO_ZOOM_MAX_BPS).contains(&self.iso_zoom_bps) {
            return Err(format!(
                "iso_zoom_bps={} out of bounds ({ISO_ZOOM_MIN_BPS}..={ISO_ZOOM_MAX_BPS})",
                self.iso_zoom_bps
            ));
        }
        if !Self::is_valid_archviz_fov(self.archviz_fov_deg) {
            return Err(format!(
                "archviz_fov_deg={} invalid (allowed: 35, 48, 58, 68)",
                self.archviz_fov_deg
            ));
        }
        if self.audio_master_pct > AUDIO_MASTER_MAX_PCT {
            return Err(format!(
                "audio_master_pct={} out of bounds (0..={AUDIO_MASTER_MAX_PCT})",
                self.audio_master_pct
            ));
        }
        if self.screen_shake_pct > SCREEN_SHAKE_MAX_PCT {
            return Err(format!(
                "screen_shake_pct={} out of bounds (0..={SCREEN_SHAKE_MAX_PCT})",
                self.screen_shake_pct
            ));
        }
        Ok(())
    }

    /// Effective master audio percentage (`0` when muted, otherwise `0..=100`).
    #[inline]
    pub const fn effective_audio_pct(&self) -> u8 {
        if self.audio_muted {
            0
        } else if self.audio_master_pct > AUDIO_MASTER_MAX_PCT {
            AUDIO_MASTER_MAX_PCT
        } else {
            self.audio_master_pct
        }
    }

    /// Clamped screen-shake intensity percentage (`0..=100`).
    #[inline]
    pub const fn clamped_screen_shake_pct(&self) -> u8 {
        if self.screen_shake_pct > SCREEN_SHAKE_MAX_PCT {
            SCREEN_SHAKE_MAX_PCT
        } else {
            self.screen_shake_pct
        }
    }

    /// Effective screen-shake percentage (`0` when `reduce_motion` is enabled, else `0..=100`).
    #[inline]
    pub const fn effective_shake_pct(&self) -> u8 {
        if self.reduce_motion {
            0
        } else {
            self.clamped_screen_shake_pct()
        }
    }

    /// Effective camera screen-shake scale multiplier in `[0.0, 1.0]`:
    /// returns `0.0` when `reduce_motion` is enabled, otherwise `clamped_screen_shake_pct / 100.0`.
    #[inline]
    pub fn effective_shake_scale(&self) -> f32 {
        if self.reduce_motion {
            0.0
        } else {
            f32::from(self.clamped_screen_shake_pct()) / 100.0
        }
    }

    /// Sets `screen_shake_pct`, clamping cleanly to `0..=100`.
    #[inline]
    pub fn set_screen_shake_pct(&mut self, pct: u8) {
        self.screen_shake_pct = pct.min(SCREEN_SHAKE_MAX_PCT);
    }

    /// Cycles `screen_shake_pct` through `0 -> 25 -> 50 -> 75 -> 100 -> 0`.
    pub fn cycle_screen_shake_next(&mut self) {
        let clamped = self.clamped_screen_shake_pct();
        let next = SCREEN_SHAKE_PRESETS_PCT
            .iter()
            .copied()
            .find(|&p| p > clamped)
            .unwrap_or(SCREEN_SHAKE_PRESETS_PCT[0]);
        self.screen_shake_pct = next;
    }

    /// Whether the ArchViz inspection card should currently be displayed.
    #[inline]
    pub const fn should_show_archviz_card(&self) -> bool {
        self.archviz_card_policy.should_show_card(self.view_mode)
    }

    /// Cycles `iso_zoom_bps` to the next preset in `ISO_ZOOM_PRESETS_BPS`.
    pub fn cycle_iso_zoom_next(&mut self) {
        let next = ISO_ZOOM_PRESETS_BPS
            .iter()
            .copied()
            .find(|&p| p > self.iso_zoom_bps)
            .unwrap_or(ISO_ZOOM_PRESETS_BPS[0]);
        self.iso_zoom_bps = next;
    }

    /// Cycles `archviz_fov_deg` through `35 -> 48 -> 58 -> 68 -> 35`.
    pub fn cycle_archviz_fov_next(&mut self) {
        let idx = ARCHVIZ_FOV_PRESETS_DEG
            .iter()
            .position(|&v| v == self.archviz_fov_deg)
            .unwrap_or(0);
        self.archviz_fov_deg = ARCHVIZ_FOV_PRESETS_DEG[(idx + 1) % ARCHVIZ_FOV_PRESETS_DEG.len()];
    }

    /// Cycles `audio_master_pct` through `0 -> 25 -> 50 -> 75 -> 85 -> 100 -> 0`.
    pub fn cycle_audio_master_next(&mut self) {
        let next = AUDIO_MASTER_PRESETS_PCT
            .iter()
            .copied()
            .find(|&p| p > self.audio_master_pct)
            .unwrap_or(AUDIO_MASTER_PRESETS_PCT[0]);
        self.audio_master_pct = next;
    }

    /// Deterministic BLAKE3-backed 64-bit state digest covering every option field.
    pub fn state_hash(&self) -> u64 {
        let mut hb = StateHash::builder();
        hb.bytes(b"jianghu.user_options.v1")
            .u32(u32::from(USER_OPTIONS_SCHEMA_VERSION))
            .u8(self.view_mode as u8)
            .u8(self.art_style as u8)
            .u8(self.locale as u8)
            .u32(u32::from(self.iso_zoom_bps))
            .u32(u32::from(self.archviz_fov_deg))
            .u8(self.archviz_eye_preset as u8)
            .u8(u8::from(self.cinemascope_239))
            .u8(self.archviz_card_policy as u8)
            .u8(u8::from(self.show_debug_hud))
            .u8(self.weather_override as u8)
            .u8(self.crowd_budget as u8)
            .u8(self.audio_master_pct)
            .u8(u8::from(self.audio_muted))
            .u8(u8::from(self.spec_hot_reload))
            .u8(self.clamped_screen_shake_pct())
            .u8(u8::from(self.reduce_motion))
            .u8(u8::from(self.high_contrast_ui))
            .u8(self.vfx_gpu_pbd_tier as u8);
        let digest = hb.finish();
        u64::from_le_bytes([
            digest.0[0],
            digest.0[1],
            digest.0[2],
            digest.0[3],
            digest.0[4],
            digest.0[5],
            digest.0[6],
            digest.0[7],
        ])
    }

    /// Canonical 16-character lowercase hexadecimal representation of `state_hash()`.
    pub fn state_hash_hex(&self) -> String {
        format!("{:016x}", self.state_hash())
    }

    /// Pure-std deterministic JSON serializer with canonical field order.
    pub fn to_json(&self) -> String {
        format!(
            "{{\n\
             \x20 \"schema_version\": {},\n\
             \x20 \"view_mode\": \"{}\",\n\
             \x20 \"art_style\": \"{}\",\n\
             \x20 \"locale\": \"{}\",\n\
             \x20 \"iso_zoom_bps\": {},\n\
             \x20 \"archviz_fov_deg\": {},\n\
             \x20 \"archviz_eye_preset\": \"{}\",\n\
             \x20 \"cinemascope_239\": {},\n\
             \x20 \"archviz_card_policy\": \"{}\",\n\
             \x20 \"show_debug_hud\": {},\n\
             \x20 \"weather_override\": \"{}\",\n\
             \x20 \"crowd_budget\": \"{}\",\n\
             \x20 \"audio_master_pct\": {},\n\
             \x20 \"audio_muted\": {},\n\
             \x20 \"spec_hot_reload\": {},\n\
             \x20 \"screen_shake_pct\": {},\n\
             \x20 \"reduce_motion\": {},\n\
             \x20 \"high_contrast_ui\": {},\n\
             \x20 \"vfx_gpu_pbd_tier\": \"{}\"\n\
             }}\n",
            USER_OPTIONS_SCHEMA_VERSION,
            self.view_mode.as_str(),
            self.art_style.as_id(),
            locale_to_str(self.locale),
            self.iso_zoom_bps,
            self.archviz_fov_deg,
            self.archviz_eye_preset.as_str(),
            self.cinemascope_239,
            self.archviz_card_policy.as_str(),
            self.show_debug_hud,
            self.weather_override.as_str(),
            self.crowd_budget.as_str(),
            self.audio_master_pct,
            self.audio_muted,
            self.spec_hot_reload,
            self.clamped_screen_shake_pct(),
            self.reduce_motion,
            self.high_contrast_ui,
            self.vfx_gpu_pbd_tier.as_str(),
        )
    }

    /// Pure-std strict JSON parser with full schema, enum, and integer bounds enforcement.
    ///
    /// Rejects malformed JSON, trailing data, unknown or duplicate keys, missing required fields,
    /// wrong `schema_version`, floating-point or negative numbers in integer fields, out-of-range
    /// bounds, and unknown enum variants.
    pub fn from_json(raw: &str) -> Result<Self, String> {
        let mut cursor = JsonCursor::new(raw);
        cursor.skip_ws();
        cursor.expect_byte(b'{')?;
        cursor.skip_ws();

        if cursor.peek() == Some(b'}') {
            return Err("empty JSON object: missing required UserOptions fields".to_owned());
        }

        let mut schema_version: Option<u16> = None;
        let mut view_mode: Option<ViewModeOption> = None;
        let mut art_style: Option<ArtStyleOption> = None;
        let mut locale: Option<UiLocale> = None;
        let mut iso_zoom_bps: Option<u16> = None;
        let mut archviz_fov_deg: Option<u16> = None;
        let mut archviz_eye_preset: Option<ArchVizEyePreset> = None;
        let mut cinemascope_239: Option<bool> = None;
        let mut archviz_card_policy: Option<ArchVizCardPolicy> = None;
        let mut show_debug_hud: Option<bool> = None;
        let mut weather_override: Option<WeatherOption> = None;
        let mut crowd_budget: Option<CrowdBudgetOption> = None;
        let mut audio_master_pct: Option<u8> = None;
        let mut audio_muted: Option<bool> = None;
        let mut spec_hot_reload: Option<bool> = None;
        let mut screen_shake_pct: Option<u8> = None;
        let mut reduce_motion: Option<bool> = None;
        let mut high_contrast_ui: Option<bool> = None;
        let mut vfx_gpu_pbd_tier: Option<GpuPbdTier> = None;

        loop {
            cursor.skip_ws();
            let key = cursor.parse_string()?;
            cursor.skip_ws();
            cursor.expect_byte(b':')?;
            cursor.skip_ws();

            match key.as_str() {
                "schema_version" => {
                    if schema_version.is_some() {
                        return Err("duplicate key `schema_version`".to_owned());
                    }
                    let v = cursor.parse_u16("schema_version")?;
                    if v != USER_OPTIONS_SCHEMA_VERSION {
                        return Err(format!(
                            "unsupported schema_version `{v}` (expected `{USER_OPTIONS_SCHEMA_VERSION}`)"
                        ));
                    }
                    schema_version = Some(v);
                }
                "view_mode" => {
                    if view_mode.is_some() {
                        return Err("duplicate key `view_mode`".to_owned());
                    }
                    let s = cursor.parse_string()?;
                    view_mode = Some(ViewModeOption::from_str_strict(&s)?);
                }
                "art_style" => {
                    if art_style.is_some() {
                        return Err("duplicate key `art_style`".to_owned());
                    }
                    let s = cursor.parse_string()?;
                    art_style = Some(ArtStyleOption::from_id(&s)?);
                }
                "locale" => {
                    if locale.is_some() {
                        return Err("duplicate key `locale`".to_owned());
                    }
                    let s = cursor.parse_string()?;
                    locale = Some(locale_from_str_strict(&s)?);
                }
                "iso_zoom_bps" => {
                    if iso_zoom_bps.is_some() {
                        return Err("duplicate key `iso_zoom_bps`".to_owned());
                    }
                    iso_zoom_bps = Some(cursor.parse_u16("iso_zoom_bps")?);
                }
                "archviz_fov_deg" => {
                    if archviz_fov_deg.is_some() {
                        return Err("duplicate key `archviz_fov_deg`".to_owned());
                    }
                    archviz_fov_deg = Some(cursor.parse_u16("archviz_fov_deg")?);
                }
                "archviz_eye_preset" => {
                    if archviz_eye_preset.is_some() {
                        return Err("duplicate key `archviz_eye_preset`".to_owned());
                    }
                    let s = cursor.parse_string()?;
                    archviz_eye_preset = Some(ArchVizEyePreset::from_str_strict(&s)?);
                }
                "cinemascope_239" => {
                    if cinemascope_239.is_some() {
                        return Err("duplicate key `cinemascope_239`".to_owned());
                    }
                    cinemascope_239 = Some(cursor.parse_bool("cinemascope_239")?);
                }
                "archviz_card_policy" => {
                    if archviz_card_policy.is_some() {
                        return Err("duplicate key `archviz_card_policy`".to_owned());
                    }
                    let s = cursor.parse_string()?;
                    archviz_card_policy = Some(ArchVizCardPolicy::from_str_strict(&s)?);
                }
                "show_debug_hud" => {
                    if show_debug_hud.is_some() {
                        return Err("duplicate key `show_debug_hud`".to_owned());
                    }
                    show_debug_hud = Some(cursor.parse_bool("show_debug_hud")?);
                }
                "weather_override" => {
                    if weather_override.is_some() {
                        return Err("duplicate key `weather_override`".to_owned());
                    }
                    let s = cursor.parse_string()?;
                    weather_override = Some(WeatherOption::from_str_strict(&s)?);
                }
                "crowd_budget" => {
                    if crowd_budget.is_some() {
                        return Err("duplicate key `crowd_budget`".to_owned());
                    }
                    let s = cursor.parse_string()?;
                    crowd_budget = Some(CrowdBudgetOption::from_str_strict(&s)?);
                }
                "audio_master_pct" => {
                    if audio_master_pct.is_some() {
                        return Err("duplicate key `audio_master_pct`".to_owned());
                    }
                    audio_master_pct = Some(cursor.parse_u8("audio_master_pct")?);
                }
                "audio_muted" => {
                    if audio_muted.is_some() {
                        return Err("duplicate key `audio_muted`".to_owned());
                    }
                    audio_muted = Some(cursor.parse_bool("audio_muted")?);
                }
                "spec_hot_reload" => {
                    if spec_hot_reload.is_some() {
                        return Err("duplicate key `spec_hot_reload`".to_owned());
                    }
                    spec_hot_reload = Some(cursor.parse_bool("spec_hot_reload")?);
                }
                "screen_shake_pct" => {
                    if screen_shake_pct.is_some() {
                        return Err("duplicate key `screen_shake_pct`".to_owned());
                    }
                    screen_shake_pct = Some(cursor.parse_u8("screen_shake_pct")?);
                }
                "reduce_motion" => {
                    if reduce_motion.is_some() {
                        return Err("duplicate key `reduce_motion`".to_owned());
                    }
                    reduce_motion = Some(cursor.parse_bool("reduce_motion")?);
                }
                "high_contrast_ui" => {
                    if high_contrast_ui.is_some() {
                        return Err("duplicate key `high_contrast_ui`".to_owned());
                    }
                    high_contrast_ui = Some(cursor.parse_bool("high_contrast_ui")?);
                }
                "vfx_gpu_pbd_tier" => {
                    if vfx_gpu_pbd_tier.is_some() {
                        return Err("duplicate key `vfx_gpu_pbd_tier`".to_owned());
                    }
                    let s = cursor.parse_string()?;
                    vfx_gpu_pbd_tier = Some(GpuPbdTier::from_str_strict(&s)?);
                }
                other => {
                    return Err(format!("unknown UserOptions JSON key `{other}`"));
                }
            }

            cursor.skip_ws();
            match cursor.peek() {
                Some(b',') => {
                    cursor.advance();
                }
                Some(b'}') => {
                    cursor.advance();
                    break;
                }
                Some(ch) => {
                    return Err(format!(
                        "expected `,` or `}}` at byte {}, found `{}`",
                        cursor.pos, ch as char
                    ));
                }
                None => {
                    return Err("unexpected end of JSON input while reading object".to_owned());
                }
            }
        }

        cursor.skip_ws();
        if !cursor.is_eof() {
            return Err(format!("unexpected trailing data at byte {}", cursor.pos));
        }

        let _ = schema_version.ok_or_else(|| "missing required key `schema_version`".to_owned())?;
        let opts = Self {
            view_mode: view_mode.ok_or_else(|| "missing required key `view_mode`".to_owned())?,
            art_style: art_style.unwrap_or_default(),
            locale: locale.ok_or_else(|| "missing required key `locale`".to_owned())?,
            iso_zoom_bps: iso_zoom_bps
                .ok_or_else(|| "missing required key `iso_zoom_bps`".to_owned())?,
            archviz_fov_deg: archviz_fov_deg
                .ok_or_else(|| "missing required key `archviz_fov_deg`".to_owned())?,
            archviz_eye_preset: archviz_eye_preset
                .ok_or_else(|| "missing required key `archviz_eye_preset`".to_owned())?,
            cinemascope_239: cinemascope_239
                .ok_or_else(|| "missing required key `cinemascope_239`".to_owned())?,
            archviz_card_policy: archviz_card_policy
                .ok_or_else(|| "missing required key `archviz_card_policy`".to_owned())?,
            show_debug_hud: show_debug_hud
                .ok_or_else(|| "missing required key `show_debug_hud`".to_owned())?,
            weather_override: weather_override
                .ok_or_else(|| "missing required key `weather_override`".to_owned())?,
            crowd_budget: crowd_budget
                .ok_or_else(|| "missing required key `crowd_budget`".to_owned())?,
            audio_master_pct: audio_master_pct
                .ok_or_else(|| "missing required key `audio_master_pct`".to_owned())?,
            audio_muted: audio_muted
                .ok_or_else(|| "missing required key `audio_muted`".to_owned())?,
            spec_hot_reload: spec_hot_reload
                .ok_or_else(|| "missing required key `spec_hot_reload`".to_owned())?,
            screen_shake_pct: screen_shake_pct.unwrap_or(SCREEN_SHAKE_DEFAULT_PCT),
            reduce_motion: reduce_motion.unwrap_or(false),
            high_contrast_ui: high_contrast_ui.unwrap_or(false),
            vfx_gpu_pbd_tier: vfx_gpu_pbd_tier.unwrap_or_default(),
        };
        opts.validate()?;
        Ok(opts)
    }
}

/// Pure-std strict RFC 8259 cursor for `UserOptions::from_json`.
struct JsonCursor<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> JsonCursor<'a> {
    fn new(raw: &'a str) -> Self {
        Self {
            bytes: raw.as_bytes(),
            pos: 0,
        }
    }

    #[inline]
    fn is_eof(&self) -> bool {
        self.pos >= self.bytes.len()
    }

    #[inline]
    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.pos).copied()
    }

    #[inline]
    fn advance(&mut self) {
        if self.pos < self.bytes.len() {
            self.pos += 1;
        }
    }

    fn skip_ws(&mut self) {
        while let Some(b) = self.peek() {
            if matches!(b, b' ' | b'\t' | b'\n' | b'\r') {
                self.pos += 1;
            } else {
                break;
            }
        }
    }

    fn expect_byte(&mut self, expected: u8) -> Result<(), String> {
        match self.peek() {
            Some(b) if b == expected => {
                self.pos += 1;
                Ok(())
            }
            Some(other) => Err(format!(
                "expected `{}` at byte {}, found `{}`",
                expected as char, self.pos, other as char
            )),
            None => Err(format!(
                "unexpected EOF: expected `{}` at byte {}",
                expected as char, self.pos
            )),
        }
    }

    fn parse_string(&mut self) -> Result<String, String> {
        self.expect_byte(b'"')?;
        let mut out = String::new();
        while self.pos < self.bytes.len() {
            let b = self.bytes[self.pos];
            if b == b'"' {
                self.pos += 1;
                return Ok(out);
            }
            if b < 0x20 {
                return Err(format!(
                    "unescaped control byte 0x{b:02x} in string at byte {}",
                    self.pos
                ));
            }
            if b == b'\\' {
                self.pos += 1;
                let esc = self
                    .peek()
                    .ok_or_else(|| "unterminated escape sequence in JSON string".to_owned())?;
                self.pos += 1;
                match esc {
                    b'"' => out.push('"'),
                    b'\\' => out.push('\\'),
                    b'/' => out.push('/'),
                    b'b' => out.push('\u{0008}'),
                    b'f' => out.push('\u{000c}'),
                    b'n' => out.push('\n'),
                    b'r' => out.push('\r'),
                    b't' => out.push('\t'),
                    b'u' => {
                        if self.pos + 4 > self.bytes.len() {
                            return Err("truncated \\uXXXX escape in JSON string".to_owned());
                        }
                        let hex = std::str::from_utf8(&self.bytes[self.pos..self.pos + 4])
                            .map_err(|_| "invalid UTF-8 in \\uXXXX escape".to_owned())?;
                        let code = u32::from_str_radix(hex, 16)
                            .map_err(|_| format!("invalid hex escape `\\u{hex}`"))?;
                        let ch = char::from_u32(code)
                            .ok_or_else(|| format!("invalid Unicode scalar `\\u{hex}`"))?;
                        out.push(ch);
                        self.pos += 4;
                    }
                    other => {
                        return Err(format!("invalid JSON string escape `\\{}`", other as char));
                    }
                }
                continue;
            }
            let rest = std::str::from_utf8(&self.bytes[self.pos..])
                .map_err(|_| format!("invalid UTF-8 in JSON string at byte {}", self.pos))?;
            let ch = rest
                .chars()
                .next()
                .ok_or_else(|| "unterminated JSON string".to_owned())?;
            out.push(ch);
            self.pos += ch.len_utf8();
        }
        Err("unterminated JSON string literal".to_owned())
    }

    fn parse_u64_strict(&mut self, field: &str) -> Result<u64, String> {
        let start = self.pos;
        match self.peek() {
            Some(b'0') => {
                self.pos += 1;
                if matches!(self.peek(), Some(b'0'..=b'9')) {
                    return Err(format!("leading zeros disallowed for `{field}`"));
                }
            }
            Some(b'1'..=b'9') => {
                while matches!(self.peek(), Some(b'0'..=b'9')) {
                    self.pos += 1;
                }
            }
            Some(b'-') => {
                return Err(format!("negative integer disallowed for `{field}`"));
            }
            Some(other) => {
                return Err(format!(
                    "expected unsigned integer for `{field}` at byte {}, found `{}`",
                    self.pos, other as char
                ));
            }
            None => {
                return Err(format!("unexpected EOF expecting integer for `{field}`"));
            }
        }
        if matches!(self.peek(), Some(b'.' | b'e' | b'E')) {
            return Err(format!(
                "floating-point number disallowed for integer field `{field}`"
            ));
        }
        let digits = &self.bytes[start..self.pos];
        let mut acc = 0u64;
        for &d in digits {
            acc = acc
                .checked_mul(10)
                .and_then(|v| v.checked_add(u64::from(d - b'0')))
                .ok_or_else(|| format!("integer overflow for `{field}`"))?;
        }
        Ok(acc)
    }

    fn parse_u16(&mut self, field: &str) -> Result<u16, String> {
        let v = self.parse_u64_strict(field)?;
        u16::try_from(v).map_err(|_| format!("value `{v}` out of u16 range for `{field}`"))
    }

    fn parse_u8(&mut self, field: &str) -> Result<u8, String> {
        let v = self.parse_u64_strict(field)?;
        u8::try_from(v).map_err(|_| format!("value `{v}` out of u8 range for `{field}`"))
    }

    fn parse_bool(&mut self, field: &str) -> Result<bool, String> {
        let rest = &self.bytes[self.pos..];
        if rest.starts_with(b"true") {
            self.pos += 4;
            Ok(true)
        } else if rest.starts_with(b"false") {
            self.pos += 5;
            Ok(false)
        } else {
            Err(format!(
                "expected boolean (`true` or `false`) for `{field}` at byte {}",
                self.pos
            ))
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;
    use std::path::PathBuf;

    use super::*;

    #[test]
    fn defaults_and_reset_defaults_match_m104a_contract() {
        let mut opts = UserOptions::default();
        assert_eq!(opts.view_mode, ViewModeOption::IsoPlay);
        assert_eq!(opts.art_style, ArtStyleOption::GuomanHuijuan);
        assert_eq!(opts.locale, UiLocale::Zh);
        assert_eq!(opts.iso_zoom_bps, 10_000);
        assert_eq!(opts.archviz_fov_deg, 48);
        assert_eq!(opts.archviz_eye_preset, ArchVizEyePreset::HumanEye155);
        assert!(!opts.cinemascope_239);
        assert_eq!(opts.archviz_card_policy, ArchVizCardPolicy::AutoInArchViz);
        assert!(!opts.show_debug_hud);
        assert_eq!(opts.weather_override, WeatherOption::Dynamic);
        assert_eq!(opts.crowd_budget, CrowdBudgetOption::Standard100k);
        assert_eq!(opts.audio_master_pct, 85);
        assert!(!opts.audio_muted);
        assert!(opts.spec_hot_reload);
        assert_eq!(opts.screen_shake_pct, 100);
        assert!(!opts.reduce_motion);
        assert!(!opts.high_contrast_ui);
        assert_eq!(opts.vfx_gpu_pbd_tier, GpuPbdTier::Off);
        assert_eq!(opts.effective_audio_pct(), 85);
        assert_eq!(opts.effective_shake_pct(), 100);
        assert!((opts.effective_shake_scale() - 1.0).abs() < 1e-6);
        assert!(!opts.should_show_archviz_card());
        assert!(opts.validate().is_ok());

        // Mutate everything then verify reset_defaults restores exact bit-equal state & hash.
        let default_hash = opts.state_hash();
        opts.view_mode = ViewModeOption::ArchVizDev;
        opts.art_style = ArtStyleOption::SongPhotoreal;
        opts.locale = UiLocale::En;
        opts.iso_zoom_bps = 13_000;
        opts.archviz_fov_deg = 68;
        opts.archviz_eye_preset = ArchVizEyePreset::Overview600;
        opts.cinemascope_239 = true;
        opts.archviz_card_policy = ArchVizCardPolicy::AlwaysOn;
        opts.show_debug_hud = true;
        opts.weather_override = WeatherOption::Snow;
        opts.crowd_budget = CrowdBudgetOption::ArchVizClean;
        opts.audio_master_pct = 25;
        opts.audio_muted = true;
        opts.spec_hot_reload = false;
        opts.screen_shake_pct = 25;
        opts.reduce_motion = true;
        opts.high_contrast_ui = true;
        opts.vfx_gpu_pbd_tier = GpuPbdTier::High160k;
        assert_ne!(opts.state_hash(), default_hash);

        opts.reset_defaults();
        assert_eq!(opts, UserOptions::default());
        assert_eq!(opts.state_hash(), default_hash);
    }

    #[test]
    fn json_round_trip_is_bit_exact_and_state_hash_is_deterministic() {
        let cases = [
            UserOptions::default(),
            UserOptions {
                view_mode: ViewModeOption::ArchVizDev,
                art_style: ArtStyleOption::SongPhotoreal,
                locale: UiLocale::En,
                iso_zoom_bps: 7_500,
                archviz_fov_deg: 35,
                archviz_eye_preset: ArchVizEyePreset::Gallery185,
                cinemascope_239: true,
                archviz_card_policy: ArchVizCardPolicy::Hidden,
                show_debug_hud: true,
                weather_override: WeatherOption::Rain,
                crowd_budget: CrowdBudgetOption::HighDetail,
                audio_master_pct: 100,
                audio_muted: false,
                spec_hot_reload: false,
                screen_shake_pct: 50,
                reduce_motion: false,
                high_contrast_ui: true,
                vfx_gpu_pbd_tier: GpuPbdTier::Low64k,
            },
            UserOptions {
                view_mode: ViewModeOption::IsoPlay,
                art_style: ArtStyleOption::GuomanHuijuan,
                locale: UiLocale::Bilingual,
                iso_zoom_bps: 15_000,
                archviz_fov_deg: 68,
                archviz_eye_preset: ArchVizEyePreset::Overview600,
                cinemascope_239: false,
                archviz_card_policy: ArchVizCardPolicy::AlwaysOn,
                show_debug_hud: false,
                weather_override: WeatherOption::Dusk,
                crowd_budget: CrowdBudgetOption::ArchVizClean,
                audio_master_pct: 0,
                audio_muted: true,
                spec_hot_reload: true,
                screen_shake_pct: 0,
                reduce_motion: true,
                high_contrast_ui: false,
                vfx_gpu_pbd_tier: GpuPbdTier::High160k,
            },
        ];

        for original in cases {
            let json_a = original.to_json();
            let parsed = UserOptions::from_json(&json_a).expect("canonical JSON must parse");
            let json_b = parsed.to_json();
            assert_eq!(parsed, original);
            assert_eq!(json_a, json_b, "JSON round-trip must be bit-exact");
            assert_eq!(
                parsed.state_hash(),
                original.state_hash(),
                "StateHash must be deterministic across round-trip"
            );
            assert_eq!(parsed.state_hash_hex().len(), 16);
        }
    }

    #[test]
    fn negative_control_rejects_malformed_json_and_out_of_bounds_values() {
        let valid = UserOptions::default().to_json();

        // 1. Malformed syntax / empty / trailing garbage
        for bad in [
            "",
            "{}",
            "{broken",
            "[]",
            &format!("{valid} trailing"),
            &valid.replace(
                "\"vfx_gpu_pbd_tier\": \"off\"",
                "\"vfx_gpu_pbd_tier\": \"off\",",
            ),
        ] {
            assert!(
                UserOptions::from_json(bad).is_err(),
                "malformed JSON must be rejected: {bad}"
            );
        }

        // 2. Out-of-range FOV (999, 45, float 48.5)
        for bad_fov in ["999", "45", "0", "-48", "48.5"] {
            let mutated = valid.replace(
                "\"archviz_fov_deg\": 48",
                &format!("\"archviz_fov_deg\": {bad_fov}"),
            );
            assert!(
                UserOptions::from_json(&mutated).is_err(),
                "invalid archviz_fov_deg={bad_fov} must be rejected"
            );
        }

        // 3. Out-of-range ISO zoom (500, 7499, 15001, 65000)
        for bad_zoom in ["500", "7499", "15001", "65000", "10000.5"] {
            let mutated = valid.replace(
                "\"iso_zoom_bps\": 10000",
                &format!("\"iso_zoom_bps\": {bad_zoom}"),
            );
            assert!(
                UserOptions::from_json(&mutated).is_err(),
                "out-of-range iso_zoom_bps={bad_zoom} must be rejected"
            );
        }

        // 4. Out-of-range audio volume (101, 255)
        for bad_audio in ["101", "255", "-1"] {
            let mutated = valid.replace(
                "\"audio_master_pct\": 85",
                &format!("\"audio_master_pct\": {bad_audio}"),
            );
            assert!(
                UserOptions::from_json(&mutated).is_err(),
                "out-of-range audio_master_pct={bad_audio} must be rejected"
            );
        }

        // 5. Unknown enum variants across every enum field
        assert!(valid.contains("\"locale\": \"zh\""));
        assert!(valid.contains("\"art_style\": \"guoman_huijuan\""));
        let bad_enum_cases = [
            ("\"iso_play\"", "\"flycam_illegal\""),
            ("\"guoman_huijuan\"", "\"cel_anime_invalid\""),
            ("\"guoman_huijuan\"", "\"\""),
            ("\"zh\"", "\"klingon\""),
            ("\"human_eye_155\"", "\"orbital_satellite\""),
            ("\"auto_in_archviz\"", "\"sometimes\""),
            ("\"dynamic\"", "\"meteor_shower\""),
            ("\"standard_100k\"", "\"ten_million\""),
            (
                "\"vfx_gpu_pbd_tier\": \"off\"",
                "\"vfx_gpu_pbd_tier\": \"ultra_1m\"",
            ),
        ];
        for (needle, replacement) in bad_enum_cases {
            let mutated = valid.replace(needle, replacement);
            assert!(
                UserOptions::from_json(&mutated).is_err(),
                "unknown enum variant {replacement} must be rejected"
            );
        }

        // 6. Wrong schema_version, unknown key, duplicate key, missing key
        let bad_schema = valid.replace("\"schema_version\": 1", "\"schema_version\": 99");
        assert!(UserOptions::from_json(&bad_schema).is_err());

        let unknown_key = valid.replace(
            "\"spec_hot_reload\": true",
            "\"spec_hot_reload\": true,\n  \"rogue_key\": 1",
        );
        assert!(UserOptions::from_json(&unknown_key).is_err());

        let duplicate_key = valid.replace(
            "\"spec_hot_reload\": true",
            "\"spec_hot_reload\": true,\n  \"spec_hot_reload\": false",
        );
        assert!(UserOptions::from_json(&duplicate_key).is_err());

        let missing_key = valid.replace("  \"audio_muted\": false,\n", "");
        assert!(UserOptions::from_json(&missing_key).is_err());

        // 7. Backward compatibility: legacy JSON lacking `art_style` parses cleanly and defaults to GuomanHuijuan!
        let legacy_json = valid.replace("  \"art_style\": \"guoman_huijuan\",\n", "");
        assert!(!legacy_json.contains("\"art_style\""));
        let parsed_legacy = UserOptions::from_json(&legacy_json)
            .expect("legacy JSON without art_style must parse cleanly");
        assert_eq!(parsed_legacy.art_style, ArtStyleOption::GuomanHuijuan);
        assert_eq!(parsed_legacy, UserOptions::default());
    }

    #[test]
    fn negative_control_mutating_any_single_option_strictly_changes_state_hash() {
        let base = UserOptions::default();
        let base_hash = base.state_hash();

        let single_mutations: [(&str, UserOptions); 18] = [
            (
                "view_mode",
                UserOptions {
                    view_mode: ViewModeOption::ArchVizDev,
                    ..base
                },
            ),
            (
                "art_style",
                UserOptions {
                    art_style: ArtStyleOption::SongPhotoreal,
                    ..base
                },
            ),
            (
                "locale",
                UserOptions {
                    locale: UiLocale::En,
                    ..base
                },
            ),
            (
                "iso_zoom_bps",
                UserOptions {
                    iso_zoom_bps: 11_500,
                    ..base
                },
            ),
            (
                "archviz_fov_deg",
                UserOptions {
                    archviz_fov_deg: 58,
                    ..base
                },
            ),
            (
                "archviz_eye_preset",
                UserOptions {
                    archviz_eye_preset: ArchVizEyePreset::Gallery185,
                    ..base
                },
            ),
            (
                "cinemascope_239",
                UserOptions {
                    cinemascope_239: true,
                    ..base
                },
            ),
            (
                "archviz_card_policy",
                UserOptions {
                    archviz_card_policy: ArchVizCardPolicy::AlwaysOn,
                    ..base
                },
            ),
            (
                "show_debug_hud",
                UserOptions {
                    show_debug_hud: true,
                    ..base
                },
            ),
            (
                "weather_override",
                UserOptions {
                    weather_override: WeatherOption::Rain,
                    ..base
                },
            ),
            (
                "crowd_budget",
                UserOptions {
                    crowd_budget: CrowdBudgetOption::ArchVizClean,
                    ..base
                },
            ),
            (
                "audio_master_pct",
                UserOptions {
                    audio_master_pct: 50,
                    ..base
                },
            ),
            (
                "audio_muted",
                UserOptions {
                    audio_muted: true,
                    ..base
                },
            ),
            (
                "spec_hot_reload",
                UserOptions {
                    spec_hot_reload: false,
                    ..base
                },
            ),
            (
                "screen_shake_pct",
                UserOptions {
                    screen_shake_pct: 50,
                    ..base
                },
            ),
            (
                "reduce_motion",
                UserOptions {
                    reduce_motion: true,
                    ..base
                },
            ),
            (
                "high_contrast_ui",
                UserOptions {
                    high_contrast_ui: true,
                    ..base
                },
            ),
            (
                "vfx_gpu_pbd_tier",
                UserOptions {
                    vfx_gpu_pbd_tier: GpuPbdTier::Low64k,
                    ..base
                },
            ),
        ];

        let mut seen = HashSet::new();
        seen.insert(base_hash);
        for (field_name, mutated) in single_mutations {
            let h = mutated.state_hash();
            assert_ne!(
                h, base_hash,
                "mutating `{field_name}` must strictly change state_hash()"
            );
            assert!(
                seen.insert(h),
                "mutating `{field_name}` produced a colliding state_hash()"
            );
        }
    }

    #[test]
    fn policy_formatting_and_persistence_path_safety_guard() {
        // Card policy live-toggle round-trip invariant across every combination
        for vm in ViewModeOption::ALL {
            for visible in [false, true] {
                let policy = ArchVizCardPolicy::from_live_toggle(vm, visible);
                assert_eq!(policy.should_show_card(vm), visible);
            }
        }

        // Default Chinese (`UiLocale::Zh`) & Bilingual labels + integer formatting
        assert_eq!(ViewModeOption::IsoPlay.label(UiLocale::Zh), "等距实战");
        assert_eq!(ViewModeOption::ArchVizDev.label(UiLocale::Zh), "建筑运维");
        assert_eq!(ArtStyleOption::default(), ArtStyleOption::GuomanHuijuan);
        assert_eq!(ArtStyleOption::GuomanHuijuan.as_id(), "guoman_huijuan");
        assert_eq!(ArtStyleOption::SongPhotoreal.as_id(), "song_photoreal");
        assert_eq!(
            ArtStyleOption::from_id("guoman_huijuan"),
            Ok(ArtStyleOption::GuomanHuijuan)
        );
        assert_eq!(
            ArtStyleOption::from_id("song_photoreal"),
            Ok(ArtStyleOption::SongPhotoreal)
        );
        assert!(ArtStyleOption::from_id("unknown_style").is_err());
        assert_eq!(
            ArtStyleOption::GuomanHuijuan.cycle(),
            ArtStyleOption::SongPhotoreal
        );
        assert_eq!(
            ArtStyleOption::SongPhotoreal.cycle(),
            ArtStyleOption::GuomanHuijuan
        );
        assert_eq!(
            ArtStyleOption::GuomanHuijuan.label(UiLocale::Zh),
            "国漫绘卷"
        );
        assert_eq!(
            ArtStyleOption::SongPhotoreal.label(UiLocale::Zh),
            "写实古韵"
        );
        assert_eq!(
            ArtStyleOption::GuomanHuijuan.label(UiLocale::Bilingual),
            "国漫绘卷 / Guoman"
        );
        assert_eq!(
            ArtStyleOption::SongPhotoreal.label(UiLocale::Bilingual),
            "写实古韵 / Photoreal"
        );
        assert_eq!(
            ArtStyleOption::GuomanHuijuan.label(UiLocale::En),
            "Guoman Scroll"
        );
        assert_eq!(
            ArtStyleOption::SongPhotoreal.label(UiLocale::En),
            "Song Photoreal"
        );
        assert_eq!(format_locale_label(UiLocale::Zh), "简体中文 (中文)");
        assert_eq!(format_bool_label(true, UiLocale::Zh), "开启");
        assert_eq!(format_bool_label(false, UiLocale::Zh), "关闭");
        assert!(
            ViewModeOption::IsoPlay
                .label(UiLocale::Bilingual)
                .starts_with("ISO Play")
        );
        assert!(
            ViewModeOption::ArchVizDev
                .label(UiLocale::Bilingual)
                .contains("建筑运维")
        );
        assert_eq!(format_iso_zoom_bps(10_000), "1.00x");
        assert_eq!(format_iso_zoom_bps(7_500), "0.75x");
        assert_eq!(format_iso_zoom_bps(15_000), "1.50x");
        assert_eq!(format_archviz_fov_deg(48), "48 deg");
        assert_eq!(format_audio_pct(85, false, UiLocale::Bilingual), "85%");
        assert!(format_audio_pct(85, true, UiLocale::Bilingual).contains("Muted"));

        // Persistence path drive safety: E: allowed, C:/D: (including \\?\ / \\.\ prefixes) rejected!
        assert!(validate_persistence_path(Path::new(DEFAULT_OPTIONS_FILE_PATH)).is_ok());
        assert!(
            validate_persistence_path(&PathBuf::from(
                r"\\?\E:\tmp\jianghu\jianghu_user_options.json"
            ))
            .is_ok()
        );
        assert!(
            validate_persistence_path(&PathBuf::from(r"C:\Users\yp\AppData\opts.json")).is_err()
        );
        assert!(validate_persistence_path(&PathBuf::from(r"D:\opts.json")).is_err());
        assert!(validate_persistence_path(&PathBuf::from(r"\\?\C:\tmp\opts.json")).is_err());
        assert!(validate_persistence_path(&PathBuf::from(r"\\?\c:\tmp\opts.json")).is_err());
        assert!(validate_persistence_path(&PathBuf::from(r"\\.\D:\tmp\opts.json")).is_err());
        assert!(validate_persistence_path(&PathBuf::from("//?/C:/tmp/opts.json")).is_err());
        assert!(validate_persistence_path(Path::new("")).is_err());
    }

    #[test]
    fn portable_default_path_resolution_supports_env_override_os_fallbacks_and_no_hardcoded_drive()
    {
        let dummy_tmp = PathBuf::from("/tmp");

        // 1. Explicit `JIANGHU_OPTIONS_PATH` takes highest precedence when permitted.
        let env_override = resolve_default_options_path_with(
            |k| match k {
                OPTIONS_PATH_ENV_VAR => Some("/custom/config/my_opts.json".to_owned()),
                "XDG_CONFIG_HOME" => Some("/home/player/.config".to_owned()),
                _ => None,
            },
            &dummy_tmp,
        );
        assert_eq!(env_override, PathBuf::from("/custom/config/my_opts.json"));

        // 2. Forbidden `C:`/`D:` override in `JIANGHU_OPTIONS_PATH` is skipped cleanly.
        let forbidden_override = resolve_default_options_path_with(
            |k| match k {
                OPTIONS_PATH_ENV_VAR => Some(r"C:\Users\bad\opts.json".to_owned()),
                "TEMP" => Some(r"E:\tmp".to_owned()),
                _ => None,
            },
            Path::new(r"C:\Windows\Temp"),
        );
        assert_eq!(
            forbidden_override,
            PathBuf::from(r"E:\tmp")
                .join("jianghu")
                .join(DEFAULT_OPTIONS_FILE_NAME)
        );

        // 3. Unix/Linux XDG_CONFIG_HOME and HOME/.config fallbacks work cleanly.
        let xdg = resolve_default_options_path_with(
            |k| match k {
                "XDG_CONFIG_HOME" => Some("/home/xia/.xdg".to_owned()),
                _ => None,
            },
            &dummy_tmp,
        );
        assert_eq!(
            xdg,
            PathBuf::from("/home/xia/.xdg")
                .join("jianghu")
                .join(DEFAULT_OPTIONS_FILE_NAME)
        );

        let home = resolve_default_options_path_with(
            |k| match k {
                "HOME" => Some("/Users/song".to_owned()),
                _ => None,
            },
            &dummy_tmp,
        );
        assert_eq!(
            home,
            PathBuf::from("/Users/song")
                .join(".config")
                .join("jianghu")
                .join(DEFAULT_OPTIONS_FILE_NAME)
        );

        // 4. When all OS env dirs point to guarded C:/D: drives, falls back to portable relative path.
        let portable_rel = resolve_default_options_path_with(
            |k| match k {
                "APPDATA" => Some(r"C:\Users\player\AppData\Roaming".to_owned()),
                "LOCALAPPDATA" => Some(r"C:\Users\player\AppData\Local".to_owned()),
                "TEMP" => Some(r"C:\Users\player\AppData\Local\Temp".to_owned()),
                _ => None,
            },
            Path::new(r"C:\Windows\Temp"),
        );
        assert_eq!(portable_rel, PathBuf::from(DEFAULT_OPTIONS_FILE_PATH));
        assert!(validate_persistence_path(&portable_rel).is_ok());

        // 5. Explicit custom path bypasses sentinel expansion.
        let explicit = PathBuf::from("/var/tmp/custom_opts.json");
        assert_eq!(resolve_options_path(&explicit), explicit);

        // 6. Legacy fallback list surfaces temp/relative candidates distinct from primary.
        let fallbacks = legacy_options_fallback_paths_with(
            &xdg,
            |k| match k {
                "TEMP" => Some("/var/tmp".to_owned()),
                _ => None,
            },
            &dummy_tmp,
        );
        assert!(
            fallbacks.contains(
                &PathBuf::from("/var/tmp")
                    .join("jianghu")
                    .join(DEFAULT_OPTIONS_FILE_NAME)
            )
        );
        assert!(fallbacks.contains(&PathBuf::from(DEFAULT_OPTIONS_FILE_PATH)));
        assert!(!fallbacks.contains(&xdg));

        // 7. Static guard: runtime user_options.rs contains zero hardcoded `E:\tmp\jianghu` paths.
        let src = include_str!("user_options.rs");
        let runtime_src = src.split("#[cfg(test)]").next().unwrap_or(src);
        assert!(
            !runtime_src.contains(r"E:\tmp\jianghu"),
            "runtime user_options.rs must not hardcode E:\\tmp\\jianghu"
        );
    }

    #[test]
    fn wcag_accessibility_options_shake_scale_clamping_and_v1_backward_compat() {
        // 1. `effective_shake_scale()` returns exact `0.0` when `reduce_motion` is true,
        //    else clamped `screen_shake_pct / 100.0` in `[0.0, 1.0]`.
        let mut opts = UserOptions::default();
        assert_eq!(opts.screen_shake_pct, 100);
        assert!(!opts.reduce_motion);
        assert!(!opts.high_contrast_ui);
        assert!((opts.effective_shake_scale() - 1.0).abs() < 1e-6);

        opts.set_screen_shake_pct(250);
        assert_eq!(
            opts.screen_shake_pct, 100,
            "setter must clamp cleanly to 100"
        );
        opts.set_screen_shake_pct(50);
        assert!((opts.effective_shake_scale() - 0.50).abs() < 1e-6);
        opts.set_screen_shake_pct(0);
        assert_eq!(opts.effective_shake_scale(), 0.0);

        // Even if struct field is mutated directly past 100, helper clamps safely to 1.0 and validate rejects it.
        opts.screen_shake_pct = 180;
        assert!((opts.effective_shake_scale() - 1.0).abs() < 1e-6);
        assert!(opts.validate().is_err());

        // `reduce_motion = true` strictly overrides `screen_shake_pct` to exact 0.0!
        opts.screen_shake_pct = 100;
        opts.reduce_motion = true;
        assert_eq!(opts.effective_shake_pct(), 0);
        assert_eq!(opts.effective_shake_scale(), 0.0);
        assert!(format_screen_shake_pct(100, true, UiLocale::En).contains("Reduced"));
        assert!(format_screen_shake_pct(100, true, UiLocale::Zh).contains("已减动效"));
        assert_eq!(format_screen_shake_pct(75, false, UiLocale::En), "75%");

        // Cycling presets walks `100 -> 0 -> 25 -> 50 -> 75 -> 100`.
        let mut cycled = Vec::new();
        for _ in 0..5 {
            opts.cycle_screen_shake_next();
            cycled.push(opts.screen_shake_pct);
        }
        assert_eq!(cycled, vec![0, 25, 50, 75, 100]);

        // 2. Out-of-bounds / malformed `screen_shake_pct` values in JSON are rejected cleanly.
        let valid = UserOptions::default().to_json();
        for bad_shake in ["101", "255", "-10", "50.5"] {
            let mutated = valid.replace(
                "\"screen_shake_pct\": 100",
                &format!("\"screen_shake_pct\": {bad_shake}"),
            );
            assert!(
                UserOptions::from_json(&mutated).is_err(),
                "invalid screen_shake_pct={bad_shake} must be rejected"
            );
        }

        // 3. 100% backward compatibility with pre-Wave-3 v1 JSON lacking all 3 WCAG fields
        //    (both WITH `art_style` and legacy WITHOUT `art_style`).
        let v1_json = "{\n\
          \"schema_version\": 1,\n\
          \"view_mode\": \"archviz_dev\",\n\
          \"art_style\": \"song_photoreal\",\n\
          \"locale\": \"en\",\n\
          \"iso_zoom_bps\": 11500,\n\
          \"archviz_fov_deg\": 58,\n\
          \"archviz_eye_preset\": \"gallery_185\",\n\
          \"cinemascope_239\": true,\n\
          \"archviz_card_policy\": \"always_on\",\n\
          \"show_debug_hud\": true,\n\
          \"weather_override\": \"rain\",\n\
          \"crowd_budget\": \"high_detail\",\n\
          \"audio_master_pct\": 75,\n\
          \"audio_muted\": false,\n\
          \"spec_hot_reload\": false\n\
        }\n";
        let loaded_v1 =
            UserOptions::from_json(v1_json).expect("v1 JSON without WCAG fields must load cleanly");
        assert_eq!(loaded_v1.view_mode, ViewModeOption::ArchVizDev);
        assert_eq!(loaded_v1.art_style, ArtStyleOption::SongPhotoreal);
        assert_eq!(loaded_v1.audio_master_pct, 75);
        assert_eq!(loaded_v1.screen_shake_pct, 100);
        assert!(!loaded_v1.reduce_motion);
        assert!(!loaded_v1.high_contrast_ui);
        assert!((loaded_v1.effective_shake_scale() - 1.0).abs() < 1e-6);

        let ancient_v1 = v1_json.replace("\"art_style\": \"song_photoreal\",\n", "");
        assert!(!ancient_v1.contains("\"art_style\""));
        let loaded_ancient = UserOptions::from_json(&ancient_v1)
            .expect("ancient v1 JSON without art_style or WCAG fields must load cleanly");
        assert_eq!(loaded_ancient.art_style, ArtStyleOption::GuomanHuijuan);
        assert_eq!(loaded_ancient.screen_shake_pct, 100);
        assert!(!loaded_ancient.reduce_motion);
        assert!(!loaded_ancient.high_contrast_ui);

        // 4. Full WCAG round-trip serialization preserves non-default settings & hash bit-exactly.
        let custom = UserOptions {
            screen_shake_pct: 25,
            reduce_motion: true,
            high_contrast_ui: true,
            ..UserOptions::default()
        };
        let serialized = custom.to_json();
        assert!(serialized.contains("\"screen_shake_pct\": 25"));
        assert!(serialized.contains("\"reduce_motion\": true"));
        assert!(serialized.contains("\"high_contrast_ui\": true"));
        let reparsed = UserOptions::from_json(&serialized).expect("WCAG JSON must round-trip");
        assert_eq!(reparsed, custom);
        assert_eq!(reparsed.state_hash(), custom.state_hash());
        assert_eq!(reparsed.effective_shake_scale(), 0.0);
    }
}
