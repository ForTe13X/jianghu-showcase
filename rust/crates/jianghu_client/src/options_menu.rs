//! M104A — Unified Bilingual In-Game Options & Mode Settings Drawer (`[O]` key + HUD button).
//!
//! Renders a sleek translucent Song-ink obsidian glass modal drawer (`GlobalZIndex(110)`),
//! anchored centrally with zero collision against `HudViewModeBtn`, circular minimap, top caption,
//! or the top-left ArchViz inspection card.
//!
//! - Backed by `jianghu_core::UserOptions` SSOT and E:-local JSON persistence
//!   (`E:\tmp\jianghu\jianghu_user_options.json`, or `--options-file <path>`).
//! - Bidirectionally synced with live hotkeys (`[F10]`, `[F11]`, `[F7]`, `[F9]`, `[F3]`, `[F4]`)
//!   and camera/HUD/weather/crowd/audio systems.
//! - Footer pulls live honest progress dynamically from
//!   `jianghu_core::UnifiedProgressSnapshot::canonical()` with zero hardcoded completion `%`.

use std::path::{Path, PathBuf};

use bevy::{
    audio::{AudioSink, AudioSinkPlayback, GlobalVolume, PlaybackSettings, Volume},
    prelude::*,
    text::{FontSize, FontSource},
    window::PrimaryWindow,
};
use jianghu_core::{
    ArchVizCardPolicy, CompletionRollup, UiLocale, UnifiedProgressSnapshot, UserOptions,
    ViewModeOption, WeatherOption, format_archviz_fov_deg, format_audio_pct, format_bool_label,
    format_iso_zoom_bps, format_locale_label, user_options::ArtStyleOption,
    validate_persistence_path,
};
use jianghu_sim::{SimWorld, WeatherRegime, sim::confection::Sale};

use crate::{
    CameraRig, SimRes,
    anatomy_hud::SongAnatomyHudState,
    character_ui::CharacterDrawerState,
    crowd_vat::CrowdBatch,
    guoman_story_ui::StoryOverlayState,
    guoman_style::ActiveArtStyle,
    hud::{ActiveUiLocale, HudDebugState, HudOptionsBtn, set_text_if_changed},
    live_input,
    showcase::ShowcaseDirector,
    world_map::WorldMapState,
    world_render::{CameraMode, CinemaScopeState, TimeOfDay},
    wuxia_mythos::M35OverlayState,
};

/// Maps `jianghu_core::ViewModeOption` to client `CameraMode`.
#[inline]
pub const fn view_mode_to_camera(mode: ViewModeOption) -> CameraMode {
    match mode {
        ViewModeOption::IsoPlay => CameraMode::IsometricOrtho,
        ViewModeOption::ArchVizDev => CameraMode::ArchVizPerspective,
    }
}

/// Maps client `CameraMode` back to `jianghu_core::ViewModeOption`.
#[inline]
pub const fn camera_to_view_mode(mode: CameraMode) -> ViewModeOption {
    match mode {
        CameraMode::IsometricOrtho => ViewModeOption::IsoPlay,
        CameraMode::ArchVizPerspective => ViewModeOption::ArchVizDev,
    }
}

/// Live Bevy resource holding the unified `UserOptions` SSOT, modal state, and persistence status.
#[derive(Resource, Clone, Debug)]
pub struct UserOptionsState {
    pub options: UserOptions,
    pub last_applied: UserOptions,
    pub force_apply_all: bool,
    pub open: bool,
    pub just_toggled: bool,
    pub explicit_showcase_open: bool,
    pub options_path: PathBuf,
    pub dirty_unsaved: bool,
    pub status_en: String,
    pub status_zh: String,
}

impl UserOptionsState {
    pub fn from_options(options: UserOptions, options_path: PathBuf) -> Self {
        Self {
            options,
            last_applied: options,
            force_apply_all: true,
            open: false,
            just_toggled: false,
            explicit_showcase_open: false,
            options_path,
            dirty_unsaved: false,
            status_en: "Ready".to_owned(),
            status_zh: "就绪".to_owned(),
        }
    }

    #[inline]
    pub fn effective_audio_gain(&self) -> f32 {
        f32::from(self.options.effective_audio_pct()) / 100.0
    }

    #[inline]
    pub fn is_modal_blocking(&self) -> bool {
        self.open || self.just_toggled
    }

    pub fn set_status(&mut self, en: impl Into<String>, zh: impl Into<String>) {
        self.status_en = en.into();
        self.status_zh = zh.into();
    }

    pub fn status_line(&self, locale: UiLocale) -> String {
        let dirty_en = if self.dirty_unsaved { " [Unsaved]" } else { "" };
        let dirty_zh = if self.dirty_unsaved {
            " [未保存]"
        } else {
            ""
        };
        let path_s = self.options_path.display();
        match locale {
            UiLocale::En => format!("{}{dirty_en} · {path_s}", self.status_en),
            UiLocale::Zh => format!("{}{dirty_zh} · {path_s}", self.status_zh),
            UiLocale::Bilingual => format!(
                "{} · {}{dirty_en} · {path_s}",
                self.status_en, self.status_zh
            ),
        }
    }
}

/// Persists `UserOptions` deterministically as JSON after enforcing E:-only drive safety.
pub fn save_options_to_disk(path: &Path, options: &UserOptions) -> Result<(), String> {
    validate_persistence_path(path)?;
    options.validate()?;
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        std::fs::create_dir_all(parent)
            .map_err(|err| format!("failed creating options dir `{}`: {err}", parent.display()))?;
    }
    let payload = options.to_json();
    std::fs::write(path, payload)
        .map_err(|err| format!("failed writing options file `{}`: {err}", path.display()))
}

/// Loads `UserOptions` strictly from JSON on disk (`Ok(None)` when file does not exist yet).
pub fn load_options_from_disk(path: &Path) -> Result<Option<UserOptions>, String> {
    validate_persistence_path(path)?;
    if !path.exists() {
        return Ok(None);
    }
    let raw = std::fs::read_to_string(path)
        .map_err(|err| format!("failed reading options file `{}`: {err}", path.display()))?;
    let parsed = UserOptions::from_json(&raw)?;
    Ok(Some(parsed))
}

/// Loads startup `UserOptionsState` from `options_file` with strict CLI flag precedence:
/// explicit `--view-mode` / `--camera-mode`, `--art-style`, and `--cinematic` always override persisted config!
pub fn load_startup_options(
    options_file: &Path,
    cli_view_mode_override: Option<CameraMode>,
    cli_art_style_override: Option<ArtStyleOption>,
    cli_cinematic_override: bool,
) -> UserOptionsState {
    let (mut options, status_en, status_zh) = match load_options_from_disk(options_file) {
        Ok(Some(loaded)) => (loaded, "Loaded saved options", "已加载本地配置"),
        Ok(None) => (UserOptions::default(), "Defaults active", "当前为默认配置"),
        Err(err) => {
            eprintln!(
                "[jianghu_options] warning: failed loading `{}` ({err}); using defaults",
                options_file.display()
            );
            (
                UserOptions::default(),
                "Invalid config reset to defaults",
                "配置异常已恢复默认",
            )
        }
    };

    if let Some(cli_cam) = cli_view_mode_override {
        options.view_mode = camera_to_view_mode(cli_cam);
    }
    if let Some(cli_style) = cli_art_style_override {
        options.art_style = cli_style;
    }
    if cli_cinematic_override {
        options.cinemascope_239 = true;
    }

    let mut state = UserOptionsState::from_options(options, options_file.to_path_buf());
    state.set_status(status_en, status_zh);
    state
}

/// Identifies each clickable option cycle row in the Options Drawer.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub enum OptionsRowKind {
    ViewMode,
    ArtStyle,
    Locale,
    IsoZoom,
    ArchVizFov,
    ArchVizEye,
    CinemaScope,
    ArchVizCardPolicy,
    DebugHud,
    WeatherOverride,
    CrowdBudget,
    AudioMaster,
    AudioMute,
    SpecHotReload,
}

impl OptionsRowKind {
    pub const LEFT_COLUMN: [Self; 7] = [
        Self::ViewMode,
        Self::Locale,
        Self::IsoZoom,
        Self::ArchVizFov,
        Self::ArchVizEye,
        Self::CinemaScope,
        Self::ArchVizCardPolicy,
    ];

    pub const RIGHT_COLUMN: [Self; 7] = [
        Self::ArtStyle,
        Self::DebugHud,
        Self::WeatherOverride,
        Self::CrowdBudget,
        Self::AudioMaster,
        Self::AudioMute,
        Self::SpecHotReload,
    ];

    pub const fn caption(self, locale: UiLocale) -> &'static str {
        match (self, locale) {
            (Self::ViewMode, UiLocale::En) => "View Mode [F10]",
            (Self::ViewMode, UiLocale::Zh) => "视角模式 [F10]",
            (Self::ViewMode, UiLocale::Bilingual) => "View Mode · 视角 [F10]",

            (Self::ArtStyle, UiLocale::En) => "Art Style [Ctrl+F8]",
            (Self::ArtStyle, UiLocale::Zh) => "画面风格 [Ctrl+F8]",
            (Self::ArtStyle, UiLocale::Bilingual) => "画面风格 / Art Style [Ctrl+F8]",

            (Self::Locale, UiLocale::En) => "Language [F11]",
            (Self::Locale, UiLocale::Zh) => "界面语言 [F11]",
            (Self::Locale, UiLocale::Bilingual) => "Language · 语言 [F11]",

            (Self::IsoZoom, UiLocale::En) => "ISO Zoom Scale",
            (Self::IsoZoom, UiLocale::Zh) => "等距镜头缩放",
            (Self::IsoZoom, UiLocale::Bilingual) => "ISO Zoom · 等距缩放",

            (Self::ArchVizFov, UiLocale::En) => "ArchViz FOV",
            (Self::ArchVizFov, UiLocale::Zh) => "建筑透视视场角",
            (Self::ArchVizFov, UiLocale::Bilingual) => "ArchViz FOV · 透视视场",

            (Self::ArchVizEye, UiLocale::En) => "ArchViz Eye Height",
            (Self::ArchVizEye, UiLocale::Zh) => "建筑视点高度",
            (Self::ArchVizEye, UiLocale::Bilingual) => "Eye Height · 视点高度",

            (Self::CinemaScope, UiLocale::En) => "CinemaScope 2.39:1 [F9]",
            (Self::CinemaScope, UiLocale::Zh) => "宽银幕电影画幅 [F9]",
            (Self::CinemaScope, UiLocale::Bilingual) => "CinemaScope · 宽银幕 [F9]",

            (Self::ArchVizCardPolicy, UiLocale::En) => "ArchViz Card [F7]",
            (Self::ArchVizCardPolicy, UiLocale::Zh) => "建筑检视卡 [F7]",
            (Self::ArchVizCardPolicy, UiLocale::Bilingual) => "ArchViz Card · 检视卡 [F7]",

            (Self::DebugHud, UiLocale::En) => "Debug Telemetry [F3]",
            (Self::DebugHud, UiLocale::Zh) => "性能调试条 [F3]",
            (Self::DebugHud, UiLocale::Bilingual) => "Debug HUD · 调试条 [F3]",

            (Self::WeatherOverride, UiLocale::En) => "Weather Override",
            (Self::WeatherOverride, UiLocale::Zh) => "天时气候覆写",
            (Self::WeatherOverride, UiLocale::Bilingual) => "Weather · 天时覆写",

            (Self::CrowdBudget, UiLocale::En) => "Crowd Render Budget",
            (Self::CrowdBudget, UiLocale::Zh) => "宋民群体预算",
            (Self::CrowdBudget, UiLocale::Bilingual) => "Crowd Budget · 人群预算",

            (Self::AudioMaster, UiLocale::En) => "Master Audio Volume",
            (Self::AudioMaster, UiLocale::Zh) => "主音频音量",
            (Self::AudioMaster, UiLocale::Bilingual) => "Master Audio · 主音量",

            (Self::AudioMute, UiLocale::En) => "Mute All Audio",
            (Self::AudioMute, UiLocale::Zh) => "全局静音开关",
            (Self::AudioMute, UiLocale::Bilingual) => "Audio Mute · 静音",

            (Self::SpecHotReload, UiLocale::En) => "Spec Hot-Reload (Law 5)",
            (Self::SpecHotReload, UiLocale::Zh) => "规格零重编热重载",
            (Self::SpecHotReload, UiLocale::Bilingual) => "Spec Hot-Reload · 热重载",
        }
    }

    pub fn value_text(self, opts: &UserOptions, locale: UiLocale) -> String {
        match self {
            Self::ViewMode => opts.view_mode.label(locale).to_owned(),
            Self::ArtStyle => opts.art_style.label(locale).to_owned(),
            Self::Locale => format_locale_label(opts.locale).to_owned(),
            Self::IsoZoom => format_iso_zoom_bps(opts.iso_zoom_bps),
            Self::ArchVizFov => format_archviz_fov_deg(opts.archviz_fov_deg),
            Self::ArchVizEye => opts.archviz_eye_preset.label(locale).to_owned(),
            Self::CinemaScope => format_bool_label(opts.cinemascope_239, locale).to_owned(),
            Self::ArchVizCardPolicy => opts.archviz_card_policy.label(locale).to_owned(),
            Self::DebugHud => format_bool_label(opts.show_debug_hud, locale).to_owned(),
            Self::WeatherOverride => opts.weather_override.label(locale).to_owned(),
            Self::CrowdBudget => opts.crowd_budget.label(locale).to_owned(),
            Self::AudioMaster => format_audio_pct(opts.audio_master_pct, opts.audio_muted, locale),
            Self::AudioMute => match (opts.audio_muted, locale) {
                (true, UiLocale::En) => "Muted".to_owned(),
                (false, UiLocale::En) => "Active".to_owned(),
                (true, UiLocale::Zh) => "已静音".to_owned(),
                (false, UiLocale::Zh) => "正常出声".to_owned(),
                (true, UiLocale::Bilingual) => "Muted · 已静音".to_owned(),
                (false, UiLocale::Bilingual) => "Active · 正常".to_owned(),
            },
            Self::SpecHotReload => format_bool_label(opts.spec_hot_reload, locale).to_owned(),
        }
    }
}

/// Applies one deterministic cycle click for `row` directly on `UserOptions`.
pub fn apply_row_cycle(options: &mut UserOptions, row: OptionsRowKind) {
    match row {
        OptionsRowKind::ViewMode => options.view_mode = options.view_mode.next(),
        OptionsRowKind::ArtStyle => options.art_style = options.art_style.cycle(),
        OptionsRowKind::Locale => options.locale = options.locale.next(),
        OptionsRowKind::IsoZoom => options.cycle_iso_zoom_next(),
        OptionsRowKind::ArchVizFov => options.cycle_archviz_fov_next(),
        OptionsRowKind::ArchVizEye => {
            options.archviz_eye_preset = options.archviz_eye_preset.next();
        }
        OptionsRowKind::CinemaScope => options.cinemascope_239 = !options.cinemascope_239,
        OptionsRowKind::ArchVizCardPolicy => {
            options.archviz_card_policy = options.archviz_card_policy.next();
        }
        OptionsRowKind::DebugHud => options.show_debug_hud = !options.show_debug_hud,
        OptionsRowKind::WeatherOverride => {
            options.weather_override = options.weather_override.next();
        }
        OptionsRowKind::CrowdBudget => options.crowd_budget = options.crowd_budget.next(),
        OptionsRowKind::AudioMaster => options.cycle_audio_master_next(),
        OptionsRowKind::AudioMute => options.audio_muted = !options.audio_muted,
        OptionsRowKind::SpecHotReload => options.spec_hot_reload = !options.spec_hot_reload,
    }
}

/// Action buttons in the Options Drawer header/footer bar.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub enum OptionsActionBtn {
    ResetDefaults,
    SaveToDisk,
    Close,
}

#[derive(Component)]
pub struct OptionsBackdropRoot;
#[derive(Component)]
pub struct OptionsModalCard;
#[derive(Component)]
pub struct OptionsTitleText;
#[derive(Component)]
pub struct OptionsSubtitleText;
#[derive(Component)]
pub struct OptionsSectionLabel(pub u8);
#[derive(Component)]
pub struct OptionsRowLabel(pub OptionsRowKind);
#[derive(Component)]
pub struct OptionsRowValueText(pub OptionsRowKind);
#[derive(Component)]
pub struct OptionsActionBtnLabel(pub OptionsActionBtn);
#[derive(Component)]
pub struct OptionsStatusText;
#[derive(Component)]
pub struct OptionsProgressFooterText;

/// Localized Options Drawer heading shared identically by initial spawn and live `[F11]` updates.
pub const fn options_drawer_title(locale: UiLocale) -> &'static str {
    match locale {
        UiLocale::Zh => "系统选项与模式设置 [O]",
        UiLocale::En => "Options & Mode Settings [O]",
        UiLocale::Bilingual => "Options & Mode Settings · 系统选项与模式设置 [O]",
    }
}

/// Localized Options Drawer subtitle hint strip.
pub const fn options_drawer_subtitle(locale: UiLocale) -> &'static str {
    match locale {
        UiLocale::Zh => {
            "点击任意选项切换 · 与 [Ctrl+F8]/[F10]/[F11]/[F7]/[F9]/[F3] 双向同步 · 按 [Esc] 关闭"
        }
        UiLocale::En => {
            "Click any pill to cycle · Live synced with [Ctrl+F8]/[F10]/[F11]/[F7]/[F9]/[F3] · [Esc] Close"
        }
        UiLocale::Bilingual => {
            "Click any pill to cycle · Synced with [Ctrl+F8]/[F10]/[F11]/[F7]/[F9]/[F3] · 点击切换 / [Esc] 关闭"
        }
    }
}

/// Localized section column header (`0` = View & Presentation, `1` = World, Audio & Dev).
pub const fn options_section_title(section_idx: u8, locale: UiLocale) -> &'static str {
    match (section_idx, locale) {
        (0, UiLocale::Zh) => "视角与显示",
        (0, UiLocale::En) => "View & Presentation",
        (0, UiLocale::Bilingual) => "View & Presentation · 视角与显示",
        (_, UiLocale::Zh) => "天时、音效与开发",
        (_, UiLocale::En) => "World, Audio & Dev Engine",
        (_, UiLocale::Bilingual) => "World, Audio & Dev · 天时、音效与开发",
    }
}

/// Localized action button label (`保存配置` / `恢复默认` / `关闭 [Esc]` in default Chinese).
pub const fn options_action_btn_label(btn: OptionsActionBtn, locale: UiLocale) -> &'static str {
    match (btn, locale) {
        (OptionsActionBtn::SaveToDisk, UiLocale::Zh) => "保存配置",
        (OptionsActionBtn::SaveToDisk, UiLocale::En) => "Save to Disk",
        (OptionsActionBtn::SaveToDisk, UiLocale::Bilingual) => "Save to Disk · 保存配置",
        (OptionsActionBtn::ResetDefaults, UiLocale::Zh) => "恢复默认",
        (OptionsActionBtn::ResetDefaults, UiLocale::En) => "Reset Defaults",
        (OptionsActionBtn::ResetDefaults, UiLocale::Bilingual) => "Reset Defaults · 恢复默认",
        (OptionsActionBtn::Close, UiLocale::Zh) => "关闭 [Esc]",
        (OptionsActionBtn::Close, UiLocale::En) => "Close [Esc]",
        (OptionsActionBtn::Close, UiLocale::Bilingual) => "Close [Esc] · 关闭",
    }
}

/// Formats the Options Drawer honest progress footer dynamically from
/// `jianghu_core::UnifiedProgressSnapshot::canonical()` (zero hardcoded completion `%`).
pub fn format_options_progress_footer(locale: UiLocale, options_hash_hex: &str) -> String {
    let snap = UnifiedProgressSnapshot::canonical();
    let honest = CompletionRollup::fmt_pct_x10(snap.rollup.honest_overall_bps);
    let gap = CompletionRollup::fmt_pct_x10(snap.rollup.unclosed_gap_bps);
    let geo = CompletionRollup::fmt_pct_x10(snap.geo_coverage_bps);
    let ledger_hex = snap.state_hash_hex();
    match locale {
        UiLocale::Zh => format!(
            "实估进度 ({}) · 综合 {honest} (缺口 -{gap} · 地理 {geo}) · 账本 #{ledger_hex} · 配置 #{options_hash_hex}",
            snap.milestone_tag,
        ),
        UiLocale::En => format!(
            "Honest Progress ({}) · Prod {honest} (Gap -{gap} · Geo {geo}) · Ledger #{ledger_hex} · Opts #{options_hash_hex}",
            snap.milestone_tag,
        ),
        UiLocale::Bilingual => format!(
            "Progress ({}) · Prod {honest} (Gap -{gap} · Geo {geo}) · 实估进度 · Ledger #{ledger_hex} · Opts #{options_hash_hex}",
            snap.milestone_tag,
        ),
    }
}

/// Applies changed fields from `UserOptionsState` into live client camera, HUD, overlay, and
/// simulation resources (`Options -> Live` half of bidirectional sync).
#[allow(clippy::too_many_arguments)]
pub fn apply_options_to_live_state(
    state: &mut UserOptionsState,
    cam_mode: &mut CameraMode,
    art_style: &mut ActiveArtStyle,
    locale: &mut ActiveUiLocale,
    m35_overlay: &mut M35OverlayState,
    cinema: &mut CinemaScopeState,
    dbg_state: &mut HudDebugState,
    rig: &mut CameraRig,
    tod: &mut TimeOfDay,
    sim: &mut SimWorld,
    is_showcase: bool,
) {
    if is_showcase {
        return;
    }

    let opts = state.options;
    let prev = state.last_applied;
    let all = state.force_apply_all;

    if all || opts.view_mode != prev.view_mode {
        *cam_mode = view_mode_to_camera(opts.view_mode);
        rig.archviz_pose = None;
        m35_overlay.archviz_mode = opts.should_show_archviz_card();
    }
    if all || opts.art_style != prev.art_style {
        art_style.set_style(opts.art_style, all);
    }
    if all || opts.locale != prev.locale {
        locale.0 = opts.locale;
    }
    if all || opts.iso_zoom_bps != prev.iso_zoom_bps {
        let zoom = f32::from(opts.iso_zoom_bps) / 10_000.0;
        rig.target_zoom = zoom;
        if all {
            rig.zoom = zoom;
        }
    }
    if all || opts.archviz_fov_deg != prev.archviz_fov_deg {
        rig.archviz_fov_deg = f32::from(opts.archviz_fov_deg);
    }
    if all || opts.archviz_eye_preset != prev.archviz_eye_preset {
        rig.archviz_eye_offset_y = opts.archviz_eye_preset.eye_offset_mm() as f32 * 0.001;
    }
    if all || opts.cinemascope_239 != prev.cinemascope_239 {
        cinema.active = opts.cinemascope_239;
        if !opts.cinemascope_239 || state.open {
            cinema.hud_clean = false;
        }
    }
    if all || opts.archviz_card_policy != prev.archviz_card_policy {
        m35_overlay.archviz_mode = opts.should_show_archviz_card();
    }
    if all || opts.show_debug_hud != prev.show_debug_hud {
        dbg_state.visible = opts.show_debug_hud;
    }
    if all || opts.weather_override != prev.weather_override {
        apply_weather_override(opts.weather_override, sim, tod);
    } else if opts.weather_override != WeatherOption::Dynamic
        && sim.weather.manual_override_ticks < 600
    {
        sim.weather.manual_override_ticks = 72_000;
    }

    state.last_applied = opts;
    state.force_apply_all = false;
}

fn apply_weather_override(override_opt: WeatherOption, sim: &mut SimWorld, tod: &mut TimeOfDay) {
    match override_opt {
        WeatherOption::Dynamic => {
            sim.weather.manual_override_ticks = 0;
        }
        WeatherOption::Clear => {
            sim.weather.set_regime(WeatherRegime::ClearSunlit, 72_000);
            tod.target_phase = 0.0;
        }
        WeatherOption::Rain => {
            sim.weather.set_regime(WeatherRegime::JiangnanRain, 72_000);
        }
        WeatherOption::Snow => {
            sim.weather.set_regime(WeatherRegime::AlpineSnow, 72_000);
        }
        WeatherOption::Dusk => {
            sim.weather
                .set_regime(WeatherRegime::GoldenAfterglow, 72_000);
            tod.target_phase = 0.90;
        }
    }
}

/// Mirrors live hotkey changes (`[Ctrl+F8]`, `[F10]`, `[F11]`, `[F7]`, `[F9]`, `[F3]`, `[F4]`) back into
/// `UserOptionsState` (`Live -> Options` half of bidirectional sync).
#[allow(clippy::too_many_arguments)]
pub fn mirror_live_hotkeys_into_options(
    state: &mut UserOptionsState,
    cam_mode: CameraMode,
    art_style: ArtStyleOption,
    locale: UiLocale,
    m35_archviz_mode: bool,
    cinema_active: bool,
    dbg_visible: bool,
    f4_weather_cycled: bool,
    is_showcase: bool,
) {
    if is_showcase {
        return;
    }

    let mut changed = false;
    let live_view = camera_to_view_mode(cam_mode);
    if state.options.view_mode != live_view {
        state.options.view_mode = live_view;
        state.last_applied.view_mode = live_view;
        changed = true;
    }
    if state.options.art_style != art_style {
        state.options.art_style = art_style;
        state.last_applied.art_style = art_style;
        changed = true;
    }
    if state.options.locale != locale {
        state.options.locale = locale;
        state.last_applied.locale = locale;
        changed = true;
    }
    if state.options.should_show_archviz_card() != m35_archviz_mode {
        let next_policy = ArchVizCardPolicy::from_live_toggle(live_view, m35_archviz_mode);
        state.options.archviz_card_policy = next_policy;
        state.last_applied.archviz_card_policy = next_policy;
        changed = true;
    }
    if state.options.cinemascope_239 != cinema_active {
        state.options.cinemascope_239 = cinema_active;
        state.last_applied.cinemascope_239 = cinema_active;
        changed = true;
    }
    if state.options.show_debug_hud != dbg_visible {
        state.options.show_debug_hud = dbg_visible;
        state.last_applied.show_debug_hud = dbg_visible;
        changed = true;
    }
    if f4_weather_cycled && state.options.weather_override != WeatherOption::Dynamic {
        state.options.weather_override = WeatherOption::Dynamic;
        state.last_applied.weather_override = WeatherOption::Dynamic;
        changed = true;
    }

    if changed {
        state.dirty_unsaved = true;
    }
}

fn font_px(font: &Handle<Font>, px: f32) -> TextFont {
    TextFont {
        font: FontSource::Handle(font.clone()),
        font_size: FontSize::Px(px),
        ..default()
    }
}

fn ink_shadow() -> TextShadow {
    TextShadow {
        offset: Vec2::new(0.8, 1.2),
        color: Color::srgba(0.0, 0.0, 0.0, 0.92),
    }
}

/// Spawns the translucent Song-ink glass `[O]` Options & Settings modal drawer (hidden initially).
pub fn spawn_options_menu(
    commands: &mut Commands,
    asset_server: &AssetServer,
    options_state: &UserOptionsState,
) {
    let title_font: Handle<Font> = asset_server.load("fonts/noto_serif_sc_song.ttf");
    let ui_font: Handle<Font> = asset_server.load("fonts/noto_sans_sc_ui.otf");
    let shadow = ink_shadow();
    let locale = options_state.options.locale;

    let backdrop_bg = Color::srgba(0.015, 0.020, 0.028, 0.56);
    let panel_bg = Color::srgba(0.036, 0.044, 0.058, 0.93);
    let panel_border = Color::srgba(0.86, 0.72, 0.40, 0.72);
    let col_bg = Color::srgba(0.052, 0.064, 0.082, 0.72);
    let col_border = Color::srgba(0.76, 0.64, 0.38, 0.34);
    let pill_bg = Color::srgba(0.095, 0.195, 0.178, 0.92);
    let pill_border = Color::srgba(0.38, 0.86, 0.74, 0.72);
    let gold = Color::srgb(0.96, 0.85, 0.56);
    let cream = Color::srgb(0.96, 0.94, 0.88);
    let mist = Color::srgb(0.74, 0.90, 0.85);
    let muted = Color::srgb(0.74, 0.76, 0.74);

    commands
        .spawn((
            OptionsBackdropRoot,
            GlobalZIndex(110),
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(0.0),
                left: Val::Px(0.0),
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                display: Display::None,
                ..default()
            },
            BackgroundColor(backdrop_bg),
        ))
        .with_children(|backdrop| {
            backdrop
                .spawn((
                    OptionsModalCard,
                    Node {
                        width: Val::Px(764.0),
                        padding: UiRect::axes(Val::Px(18.0), Val::Px(14.0)),
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(10.0),
                        border: UiRect::all(Val::Px(1.5)),
                        border_radius: BorderRadius::all(Val::Px(6.0)),
                        ..default()
                    },
                    BackgroundColor(panel_bg),
                    BorderColor::all(panel_border),
                ))
                .with_children(|card| {
                    // Header row: title + subtitle + close button
                    card.spawn(Node {
                        width: Val::Percent(100.0),
                        flex_direction: FlexDirection::Row,
                        justify_content: JustifyContent::SpaceBetween,
                        align_items: AlignItems::Center,
                        ..default()
                    })
                    .with_children(|hdr| {
                        hdr.spawn(Node {
                            flex_direction: FlexDirection::Column,
                            row_gap: Val::Px(2.0),
                            ..default()
                        })
                        .with_children(|titles| {
                            titles.spawn((
                                OptionsTitleText,
                                Text::new(options_drawer_title(locale)),
                                font_px(&title_font, 17.5),
                                TextColor(gold),
                                shadow,
                            ));
                            titles.spawn((
                                OptionsSubtitleText,
                                Text::new(options_drawer_subtitle(locale)),
                                font_px(&ui_font, 10.6),
                                TextColor(mist),
                                shadow,
                            ));
                        });
                        hdr.spawn((
                            OptionsActionBtn::Close,
                            Node {
                                padding: UiRect::axes(Val::Px(11.0), Val::Px(5.0)),
                                border: UiRect::all(Val::Px(1.0)),
                                border_radius: BorderRadius::all(Val::Px(4.0)),
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::Center,
                                ..default()
                            },
                            BackgroundColor(Color::srgba(0.24, 0.11, 0.10, 0.90)),
                            BorderColor::all(Color::srgba(0.92, 0.56, 0.42, 0.74)),
                        ))
                        .with_children(|btn| {
                            btn.spawn((
                                OptionsActionBtnLabel(OptionsActionBtn::Close),
                                Text::new(options_action_btn_label(
                                    OptionsActionBtn::Close,
                                    locale,
                                )),
                                font_px(&ui_font, 11.2),
                                TextColor(cream),
                                shadow,
                            ));
                        });
                    });

                    // Two-column option body (7 left + 6 right)
                    card.spawn(Node {
                        width: Val::Percent(100.0),
                        flex_direction: FlexDirection::Row,
                        column_gap: Val::Px(12.0),
                        align_items: AlignItems::Stretch,
                        ..default()
                    })
                    .with_children(|cols| {
                        let spawn_column =
                            |parent: &mut ChildSpawnerCommands,
                             section_idx: u8,
                             section_title: &str,
                             rows: &[OptionsRowKind]| {
                                parent
                                    .spawn((
                                        Node {
                                            flex_grow: 1.0,
                                            flex_basis: Val::Percent(50.0),
                                            padding: UiRect::axes(Val::Px(10.0), Val::Px(8.0)),
                                            flex_direction: FlexDirection::Column,
                                            row_gap: Val::Px(6.0),
                                            border: UiRect::all(Val::Px(1.0)),
                                            border_radius: BorderRadius::all(Val::Px(4.0)),
                                            ..default()
                                        },
                                        BackgroundColor(col_bg),
                                        BorderColor::all(col_border),
                                    ))
                                    .with_children(|col| {
                                        col.spawn((
                                            OptionsSectionLabel(section_idx),
                                            Text::new(section_title),
                                            font_px(&title_font, 12.6),
                                            TextColor(gold),
                                            shadow,
                                        ));
                                        for &kind in rows {
                                            col.spawn(Node {
                                                width: Val::Percent(100.0),
                                                flex_direction: FlexDirection::Row,
                                                justify_content: JustifyContent::SpaceBetween,
                                                align_items: AlignItems::Center,
                                                column_gap: Val::Px(8.0),
                                                min_height: Val::Px(28.0),
                                                ..default()
                                            })
                                            .with_children(|row| {
                                                row.spawn((
                                                    OptionsRowLabel(kind),
                                                    Text::new(kind.caption(locale)),
                                                    font_px(&ui_font, 11.4),
                                                    TextColor(cream),
                                                    shadow,
                                                ));
                                                row.spawn((
                                                    kind,
                                                    Node {
                                                        min_width: Val::Px(148.0),
                                                        padding: UiRect::axes(
                                                            Val::Px(9.0),
                                                            Val::Px(4.0),
                                                        ),
                                                        border: UiRect::all(Val::Px(1.0)),
                                                        border_radius: BorderRadius::all(Val::Px(
                                                            3.5,
                                                        )),
                                                        justify_content: JustifyContent::Center,
                                                        align_items: AlignItems::Center,
                                                        ..default()
                                                    },
                                                    BackgroundColor(pill_bg),
                                                    BorderColor::all(pill_border),
                                                ))
                                                .with_children(|pill| {
                                                    pill.spawn((
                                                        OptionsRowValueText(kind),
                                                        Text::new(kind.value_text(
                                                            &options_state.options,
                                                            locale,
                                                        )),
                                                        font_px(&ui_font, 11.0),
                                                        TextColor(cream),
                                                        shadow,
                                                    ));
                                                });
                                            });
                                        }
                                    });
                            };

                        spawn_column(
                            cols,
                            0,
                            options_section_title(0, locale),
                            &OptionsRowKind::LEFT_COLUMN,
                        );
                        spawn_column(
                            cols,
                            1,
                            options_section_title(1, locale),
                            &OptionsRowKind::RIGHT_COLUMN,
                        );
                    });

                    // Action bar: Reset Defaults + Save to Disk + live persistence status
                    card.spawn(Node {
                        width: Val::Percent(100.0),
                        flex_direction: FlexDirection::Row,
                        justify_content: JustifyContent::SpaceBetween,
                        align_items: AlignItems::Center,
                        column_gap: Val::Px(10.0),
                        ..default()
                    })
                    .with_children(|bar| {
                        bar.spawn(Node {
                            flex_direction: FlexDirection::Row,
                            column_gap: Val::Px(8.0),
                            align_items: AlignItems::Center,
                            ..default()
                        })
                        .with_children(|btns| {
                            btns.spawn((
                                OptionsActionBtn::SaveToDisk,
                                Node {
                                    padding: UiRect::axes(Val::Px(13.0), Val::Px(6.0)),
                                    border: UiRect::all(Val::Px(1.0)),
                                    border_radius: BorderRadius::all(Val::Px(4.0)),
                                    justify_content: JustifyContent::Center,
                                    align_items: AlignItems::Center,
                                    ..default()
                                },
                                BackgroundColor(Color::srgba(0.10, 0.28, 0.21, 0.94)),
                                BorderColor::all(Color::srgba(0.42, 0.90, 0.72, 0.85)),
                            ))
                            .with_children(|b| {
                                b.spawn((
                                    OptionsActionBtnLabel(OptionsActionBtn::SaveToDisk),
                                    Text::new(options_action_btn_label(
                                        OptionsActionBtn::SaveToDisk,
                                        locale,
                                    )),
                                    font_px(&ui_font, 11.6),
                                    TextColor(cream),
                                    shadow,
                                ));
                            });
                            btns.spawn((
                                OptionsActionBtn::ResetDefaults,
                                Node {
                                    padding: UiRect::axes(Val::Px(13.0), Val::Px(6.0)),
                                    border: UiRect::all(Val::Px(1.0)),
                                    border_radius: BorderRadius::all(Val::Px(4.0)),
                                    justify_content: JustifyContent::Center,
                                    align_items: AlignItems::Center,
                                    ..default()
                                },
                                BackgroundColor(Color::srgba(0.28, 0.16, 0.10, 0.92)),
                                BorderColor::all(Color::srgba(0.92, 0.68, 0.36, 0.78)),
                            ))
                            .with_children(|b| {
                                b.spawn((
                                    OptionsActionBtnLabel(OptionsActionBtn::ResetDefaults),
                                    Text::new(options_action_btn_label(
                                        OptionsActionBtn::ResetDefaults,
                                        locale,
                                    )),
                                    font_px(&ui_font, 11.6),
                                    TextColor(cream),
                                    shadow,
                                ));
                            });
                        });
                        bar.spawn((
                            OptionsStatusText,
                            Text::new(options_state.status_line(locale)),
                            font_px(&ui_font, 10.2),
                            TextColor(mist),
                            shadow,
                        ));
                    });

                    // Dynamic Honest Progress Footer (SSOT `UnifiedProgressSnapshot::canonical()`, zero hardcoded `%`)
                    card.spawn((
                        Node {
                            width: Val::Percent(100.0),
                            padding: UiRect::top(Val::Px(6.0)),
                            border: UiRect::top(Val::Px(1.0)),
                            justify_content: JustifyContent::SpaceBetween,
                            align_items: AlignItems::Center,
                            ..default()
                        },
                        BorderColor::all(col_border),
                    ))
                    .with_children(|footer| {
                        footer.spawn((
                            OptionsProgressFooterText,
                            Text::new(format_options_progress_footer(
                                locale,
                                &options_state.options.state_hash_hex(),
                            )),
                            font_px(&ui_font, 10.2),
                            TextColor(muted),
                            shadow,
                        ));
                    });
                });
        });
}

/// Scales an authored playback `Volume` by `master_gain` (`0.0..=1.0`), preserving each clip's
/// relative gain (e.g., quiet `0.08` SFX vs `0.85` BGM) with zero double-scaling.
#[inline]
pub fn scaled_sink_volume(base: Volume, master_gain: f32) -> Volume {
    base * Volume::Linear(master_gain.clamp(0.0, 1.0))
}

/// Auto-dismisses the Options Drawer whenever a sibling modal (`[M]` World Map or `[C]` Character
/// Drawer) opens earlier in the frame so modals never stack behind `GlobalZIndex(110)`.
pub fn dismiss_if_sibling_modal_opened(
    options_state: &mut UserOptionsState,
    world_map_open: bool,
    drawer_open: bool,
) -> bool {
    if options_state.open && (world_map_open || drawer_open) {
        options_state.open = false;
        options_state.explicit_showcase_open = false;
        options_state.just_toggled = true;
        return true;
    }
    false
}

/// Handles `[O]` toggle, `[Esc]` close, top-right HUD `Options [O]` button click, and modal row/action clicks.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn handle_options_menu_input(
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    window_q: Query<&Window, With<PrimaryWindow>>,
    sim_res: Res<SimRes>,
    drawer: Res<CharacterDrawerState>,
    world_map: Res<WorldMapState>,
    story_overlay: Option<Res<StoryOverlayState>>,
    cinema: Res<CinemaScopeState>,
    anatomy_hud: Res<SongAnatomyHudState>,
    director: Option<Res<ShowcaseDirector>>,
    mut options_state: ResMut<UserOptionsState>,
    hud_btn_q: Query<
        (&ComputedNode, &UiGlobalTransform, &InheritedVisibility),
        With<HudOptionsBtn>,
    >,
    card_q: Query<(&ComputedNode, &UiGlobalTransform), With<OptionsModalCard>>,
    row_q: Query<(&ComputedNode, &UiGlobalTransform, &OptionsRowKind)>,
    action_q: Query<(&ComputedNode, &UiGlobalTransform, &OptionsActionBtn)>,
) {
    let story_open = story_overlay.as_deref().is_some_and(|s| s.open);
    options_state.just_toggled = false;
    if dismiss_if_sibling_modal_opened(
        &mut options_state,
        world_map.open || story_open,
        drawer.open,
    ) {
        return;
    }
    let Ok(win) = window_q.single() else {
        return;
    };
    if !win.focused {
        return;
    }

    let plain = live_input::unmodified(&keys);
    let in_showcase = director.is_some();

    // 1. `[O]` toggles Options Drawer (avoiding conflict when Character Drawer, World Map, or Story is open).
    if plain && keys.just_pressed(KeyCode::KeyO) && !drawer.open && !world_map.open && !story_open {
        options_state.open = !options_state.open;
        if in_showcase {
            options_state.explicit_showcase_open = options_state.open;
        }
        options_state.just_toggled = true;
        return;
    }

    // 2. `[Esc]` closes the Options Drawer cleanly.
    if options_state.open && keys.just_pressed(KeyCode::Escape) {
        options_state.open = false;
        options_state.explicit_showcase_open = false;
        options_state.just_toggled = true;
        return;
    }

    if !mouse.just_pressed(MouseButton::Left) {
        return;
    }
    let Some(cursor) = win.cursor_position() else {
        return;
    };
    let phys_cursor = cursor * win.scale_factor();

    // 3. When closed, check top-right `HudOptionsBtn` click.
    if !options_state.open {
        if !drawer.open
            && !world_map.open
            && !story_open
            && !cinema.hud_clean
            && !anatomy_hud.open
            && sim_res.0.counter.phase == Sale::Ready
        {
            for (node, tf, vis) in &hud_btn_q {
                if vis.get() && node.contains_point(*tf, phys_cursor) {
                    options_state.open = true;
                    if in_showcase {
                        options_state.explicit_showcase_open = true;
                    }
                    options_state.just_toggled = true;
                    return;
                }
            }
        }
        return;
    }

    // 4. When open, check clickable option value pills.
    for (node, tf, &kind) in &row_q {
        if node.contains_point(*tf, phys_cursor) {
            apply_row_cycle(&mut options_state.options, kind);
            options_state.dirty_unsaved = true;
            options_state.set_status("Updated live", "已实时生效");
            return;
        }
    }

    // 5. Check action buttons (Save / Reset / Close).
    for (node, tf, &btn) in &action_q {
        if node.contains_point(*tf, phys_cursor) {
            match btn {
                OptionsActionBtn::ResetDefaults => {
                    options_state.options.reset_defaults();
                    options_state.force_apply_all = true;
                    options_state.dirty_unsaved = true;
                    options_state.set_status("Reset to defaults", "已恢复默认选项");
                }
                OptionsActionBtn::SaveToDisk => {
                    let path = options_state.options_path.clone();
                    match save_options_to_disk(&path, &options_state.options) {
                        Ok(()) => {
                            options_state.dirty_unsaved = false;
                            options_state.set_status("Saved to disk", "已保存至本地 JSON");
                        }
                        Err(err) => {
                            eprintln!("[jianghu_options] save failed: {err}");
                            options_state.set_status("Save failed (see log)", "保存失败（见日志）");
                        }
                    }
                }
                OptionsActionBtn::Close => {
                    options_state.open = false;
                    options_state.explicit_showcase_open = false;
                    options_state.just_toggled = true;
                }
            }
            return;
        }
    }

    // 6. Clicking outside the modal card backdrop closes cleanly.
    if let Ok((card_node, card_tf)) = card_q.single()
        && !card_node.contains_point(*card_tf, phys_cursor)
    {
        options_state.open = false;
        options_state.explicit_showcase_open = false;
        options_state.just_toggled = true;
    }
}

/// Applies `UserOptionsState` changes to live camera, HUD, overlay, weather, and audio systems.
#[allow(clippy::too_many_arguments)]
pub fn sync_options_to_live_systems(
    mut options_state: ResMut<UserOptionsState>,
    director: Option<Res<ShowcaseDirector>>,
    mut cam_mode: ResMut<CameraMode>,
    mut art_style: ResMut<ActiveArtStyle>,
    mut locale: ResMut<ActiveUiLocale>,
    mut m35_overlay: ResMut<M35OverlayState>,
    mut cinema: ResMut<CinemaScopeState>,
    mut dbg_state: ResMut<HudDebugState>,
    mut rig: ResMut<CameraRig>,
    mut tod: ResMut<TimeOfDay>,
    mut sim_res: ResMut<SimRes>,
    mut global_volume: Option<ResMut<GlobalVolume>>,
    mut sinks: Query<(&PlaybackSettings, &mut AudioSink)>,
    mut last_audio_pct: Local<Option<u8>>,
) {
    let is_showcase = director.is_some();
    apply_options_to_live_state(
        &mut options_state,
        &mut cam_mode,
        &mut art_style,
        &mut locale,
        &mut m35_overlay,
        &mut cinema,
        &mut dbg_state,
        &mut rig,
        &mut tod,
        &mut sim_res.0,
        is_showcase,
    );

    let effective_pct = options_state.options.effective_audio_pct();
    if *last_audio_pct != Some(effective_pct) {
        let master_gain = f32::from(effective_pct) / 100.0;
        let master_vol = Volume::Linear(master_gain);
        if let Some(ref mut gv) = global_volume {
            gv.volume = master_vol;
        }
        for (settings, mut sink) in &mut sinks {
            sink.set_volume(scaled_sink_volume(settings.volume, master_gain));
        }
        *last_audio_pct = Some(effective_pct);
    }
}

/// Mirrors live hotkey changes (`[F10]`/`[F11]`/`[F7]`/`[F9]`/`[F3]`/`[F4]`) back into `UserOptionsState`.
#[allow(clippy::too_many_arguments)]
pub fn sync_live_hotkeys_to_options(
    keys: Res<ButtonInput<KeyCode>>,
    director: Option<Res<ShowcaseDirector>>,
    cam_mode: Res<CameraMode>,
    art_style: Res<ActiveArtStyle>,
    locale: Res<ActiveUiLocale>,
    m35_overlay: Res<M35OverlayState>,
    cinema: Res<CinemaScopeState>,
    dbg_state: Res<HudDebugState>,
    mut options_state: ResMut<UserOptionsState>,
) {
    let f4_cycled = live_input::unmodified(&keys) && keys.just_pressed(KeyCode::F4);
    mirror_live_hotkeys_into_options(
        &mut options_state,
        *cam_mode,
        art_style.style,
        locale.0,
        m35_overlay.archviz_mode,
        cinema.active,
        dbg_state.visible,
        f4_cycled,
        director.is_some(),
    );
}

/// Enforces `CrowdBudgetOption` (`Standard100k` / `HighDetail` / `ArchVizClean`) on live GPU-VAT
/// crowd batch entities immediately after `sync_song_crowd_vat`.
pub fn apply_crowd_budget_visibility(
    options_state: Res<UserOptionsState>,
    director: Option<Res<ShowcaseDirector>>,
    mut batches: Query<(&CrowdBatch, &mut Visibility)>,
) {
    if director.is_some() {
        return;
    }
    let max_batches = options_state.options.crowd_budget.max_vat_batches();
    let mut kept = 0usize;
    for (batch, mut vis) in &mut batches {
        if batch.instance_count == 0 {
            continue;
        }
        if kept < max_batches {
            kept += 1;
        } else {
            vis.set_if_neq(Visibility::Hidden);
        }
    }
}

/// Refreshes the Options Drawer visibility, bilingual labels, live pill values, and SSOT progress footer.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn update_options_menu_ui(
    options_state: Res<UserOptionsState>,
    locale_res: Res<ActiveUiLocale>,
    director: Option<Res<ShowcaseDirector>>,
    mut root_q: Query<&mut Node, With<OptionsBackdropRoot>>,
    mut title_q: Query<
        &mut Text,
        (
            With<OptionsTitleText>,
            Without<OptionsSubtitleText>,
            Without<OptionsSectionLabel>,
            Without<OptionsRowLabel>,
            Without<OptionsRowValueText>,
            Without<OptionsActionBtnLabel>,
            Without<OptionsStatusText>,
            Without<OptionsProgressFooterText>,
        ),
    >,
    mut subtitle_q: Query<
        &mut Text,
        (
            With<OptionsSubtitleText>,
            Without<OptionsTitleText>,
            Without<OptionsSectionLabel>,
            Without<OptionsRowLabel>,
            Without<OptionsRowValueText>,
            Without<OptionsActionBtnLabel>,
            Without<OptionsStatusText>,
            Without<OptionsProgressFooterText>,
        ),
    >,
    mut section_q: Query<
        (&OptionsSectionLabel, &mut Text),
        (
            Without<OptionsTitleText>,
            Without<OptionsSubtitleText>,
            Without<OptionsRowLabel>,
            Without<OptionsRowValueText>,
            Without<OptionsActionBtnLabel>,
            Without<OptionsStatusText>,
            Without<OptionsProgressFooterText>,
        ),
    >,
    mut row_label_q: Query<
        (&OptionsRowLabel, &mut Text),
        (
            Without<OptionsTitleText>,
            Without<OptionsSubtitleText>,
            Without<OptionsSectionLabel>,
            Without<OptionsRowValueText>,
            Without<OptionsActionBtnLabel>,
            Without<OptionsStatusText>,
            Without<OptionsProgressFooterText>,
        ),
    >,
    mut row_val_q: Query<
        (&OptionsRowValueText, &mut Text),
        (
            Without<OptionsTitleText>,
            Without<OptionsSubtitleText>,
            Without<OptionsSectionLabel>,
            Without<OptionsRowLabel>,
            Without<OptionsActionBtnLabel>,
            Without<OptionsStatusText>,
            Without<OptionsProgressFooterText>,
        ),
    >,
    mut action_lbl_q: Query<
        (&OptionsActionBtnLabel, &mut Text),
        (
            Without<OptionsTitleText>,
            Without<OptionsSubtitleText>,
            Without<OptionsSectionLabel>,
            Without<OptionsRowLabel>,
            Without<OptionsRowValueText>,
            Without<OptionsStatusText>,
            Without<OptionsProgressFooterText>,
        ),
    >,
    mut status_q: Query<
        &mut Text,
        (
            With<OptionsStatusText>,
            Without<OptionsTitleText>,
            Without<OptionsSubtitleText>,
            Without<OptionsSectionLabel>,
            Without<OptionsRowLabel>,
            Without<OptionsRowValueText>,
            Without<OptionsActionBtnLabel>,
            Without<OptionsProgressFooterText>,
        ),
    >,
    mut footer_q: Query<
        &mut Text,
        (
            With<OptionsProgressFooterText>,
            Without<OptionsTitleText>,
            Without<OptionsSubtitleText>,
            Without<OptionsSectionLabel>,
            Without<OptionsRowLabel>,
            Without<OptionsRowValueText>,
            Without<OptionsActionBtnLabel>,
            Without<OptionsStatusText>,
        ),
    >,
) {
    let visible =
        options_state.open && (director.is_none() || options_state.explicit_showcase_open);
    if let Ok(mut root) = root_q.single_mut() {
        let want = if visible {
            Display::Flex
        } else {
            Display::None
        };
        if root.display != want {
            root.display = want;
        }
    }
    if !visible {
        return;
    }

    let loc = locale_res.0;
    let opts = &options_state.options;

    if let Ok(mut t) = title_q.single_mut() {
        set_text_if_changed(&mut t, options_drawer_title(loc));
    }
    if let Ok(mut t) = subtitle_q.single_mut() {
        set_text_if_changed(&mut t, options_drawer_subtitle(loc));
    }
    for (sec, mut t) in &mut section_q {
        set_text_if_changed(&mut t, options_section_title(sec.0, loc));
    }
    for (lbl, mut t) in &mut row_label_q {
        set_text_if_changed(&mut t, lbl.0.caption(loc));
    }
    for (val, mut t) in &mut row_val_q {
        let text = val.0.value_text(opts, loc);
        set_text_if_changed(&mut t, &text);
    }
    for (btn, mut t) in &mut action_lbl_q {
        set_text_if_changed(&mut t, options_action_btn_label(btn.0, loc));
    }
    if let Ok(mut t) = status_q.single_mut() {
        let line = options_state.status_line(loc);
        set_text_if_changed(&mut t, &line);
    }
    if let Ok(mut t) = footer_q.single_mut() {
        let footer = format_options_progress_footer(loc, &opts.state_hash_hex());
        set_text_if_changed(&mut t, &footer);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use jianghu_core::{ArchVizEyePreset, ContentRegistry, CrowdBudgetOption};
    use jianghu_world::audit_interior_archviz;

    fn make_test_env() -> (
        SimWorld,
        CameraRig,
        CameraMode,
        ActiveUiLocale,
        M35OverlayState,
        CinemaScopeState,
        HudDebugState,
        TimeOfDay,
    ) {
        let sim = SimWorld::new(42, 512, 96, &ContentRegistry::default());
        let archviz_report = audit_interior_archviz(&sim.scene);
        let rig = CameraRig::new(Vec3::ZERO);
        let cam_mode = CameraMode::IsometricOrtho;
        let locale = ActiveUiLocale::default();
        let m35 = M35OverlayState {
            active_plate: None,
            cg_alpha: 0.0,
            archviz_mode: false,
            controller_badge: None,
            archviz_report,
        };
        let cinema = CinemaScopeState::default();
        let dbg = HudDebugState::default();
        let tod = TimeOfDay::default();
        (sim, rig, cam_mode, locale, m35, cinema, dbg, tod)
    }

    #[test]
    fn bidirectional_sync_covers_view_mode_locale_card_policy_and_fov() {
        let (mut sim, mut rig, mut cam_mode, mut locale, mut m35, mut cinema, mut dbg, mut tod) =
            make_test_env();
        let mut art_style = ActiveArtStyle::default();
        let path = PathBuf::from(r"E:\tmp\jianghu\test_options_bidir_unused.json");
        let mut state = UserOptionsState::from_options(UserOptions::default(), path);

        // 1. Options -> Live: cycle View Mode (ISO -> ArchViz), Art Style, Locale, FOV, Eye Height, CinemaScope, Debug
        apply_row_cycle(&mut state.options, OptionsRowKind::ViewMode);
        apply_row_cycle(&mut state.options, OptionsRowKind::ArtStyle);
        apply_row_cycle(&mut state.options, OptionsRowKind::Locale);
        apply_row_cycle(&mut state.options, OptionsRowKind::ArchVizFov);
        apply_row_cycle(&mut state.options, OptionsRowKind::ArchVizEye);
        apply_row_cycle(&mut state.options, OptionsRowKind::CinemaScope);
        apply_row_cycle(&mut state.options, OptionsRowKind::DebugHud);

        apply_options_to_live_state(
            &mut state,
            &mut cam_mode,
            &mut art_style,
            &mut locale,
            &mut m35,
            &mut cinema,
            &mut dbg,
            &mut rig,
            &mut tod,
            &mut sim,
            false,
        );

        assert_eq!(cam_mode, CameraMode::ArchVizPerspective);
        assert_eq!(art_style.style, ArtStyleOption::SongPhotoreal);
        assert_eq!(locale.0, UiLocale::Bilingual);
        assert_eq!(rig.archviz_fov_deg, 58.0);
        assert!((rig.archviz_eye_offset_y - 0.30).abs() < 1e-4);
        assert!(m35.archviz_mode, "AutoInArchViz must show card in ArchViz");
        assert!(cinema.active);
        assert!(dbg.visible);

        // 2. Options -> Live: Card Policy Hidden overrides ArchViz auto card
        state.options.archviz_card_policy = ArchVizCardPolicy::Hidden;
        apply_options_to_live_state(
            &mut state,
            &mut cam_mode,
            &mut art_style,
            &mut locale,
            &mut m35,
            &mut cinema,
            &mut dbg,
            &mut rig,
            &mut tod,
            &mut sim,
            false,
        );
        assert!(!m35.archviz_mode);

        // 3. Live Hotkeys -> Options: simulate [F8], [F10], [F11], [F7], [F9], [F3]
        cam_mode = CameraMode::IsometricOrtho;
        art_style.set_style(ArtStyleOption::GuomanHuijuan, true);
        locale.0 = UiLocale::En;
        m35.archviz_mode = true; // [F7] forced card ON while in ISO
        cinema.active = false;
        dbg.visible = false;

        mirror_live_hotkeys_into_options(
            &mut state,
            cam_mode,
            art_style.style,
            locale.0,
            m35.archviz_mode,
            cinema.active,
            dbg.visible,
            false,
            false,
        );

        assert_eq!(state.options.view_mode, ViewModeOption::IsoPlay);
        assert_eq!(state.options.art_style, ArtStyleOption::GuomanHuijuan);
        assert_eq!(state.options.locale, UiLocale::En);
        assert_eq!(
            state.options.archviz_card_policy,
            ArchVizCardPolicy::AlwaysOn
        );
        assert!(!state.options.cinemascope_239);
        assert!(!state.options.show_debug_hud);
        assert!(state.dirty_unsaved);
    }

    #[test]
    fn save_load_persistence_on_e_drive_and_cli_view_mode_precedence() {
        let unique = format!(
            r"E:\tmp\jianghu\test_user_options_{}_{}.json",
            std::process::id(),
            UserOptions::default().state_hash_hex()
        );
        let path = PathBuf::from(&unique);
        let _ = std::fs::remove_file(&path);

        let saved = UserOptions {
            view_mode: ViewModeOption::ArchVizDev,
            art_style: ArtStyleOption::SongPhotoreal,
            locale: UiLocale::En,
            iso_zoom_bps: 11_500,
            archviz_fov_deg: 68,
            archviz_eye_preset: ArchVizEyePreset::Overview600,
            cinemascope_239: true,
            archviz_card_policy: ArchVizCardPolicy::AlwaysOn,
            show_debug_hud: true,
            weather_override: WeatherOption::Snow,
            crowd_budget: CrowdBudgetOption::ArchVizClean,
            audio_master_pct: 50,
            audio_muted: false,
            spec_hot_reload: false,
        };
        save_options_to_disk(&path, &saved).expect("must persist cleanly on E:\\tmp\\jianghu");

        // Reload with no CLI override: exact bit-for-bit equality + StateHash parity
        let loaded_plain = load_startup_options(&path, None, None, false);
        assert_eq!(loaded_plain.options, saved);
        assert_eq!(loaded_plain.options.state_hash(), saved.state_hash());

        // Reload WITH explicit CLI `--view-mode iso --art-style guoman_huijuan`: CLI MUST take precedence!
        let loaded_cli = load_startup_options(
            &path,
            Some(CameraMode::IsometricOrtho),
            Some(ArtStyleOption::GuomanHuijuan),
            false,
        );
        assert_eq!(loaded_cli.options.view_mode, ViewModeOption::IsoPlay);
        assert_eq!(loaded_cli.options.art_style, ArtStyleOption::GuomanHuijuan);
        // All other saved preferences stay intact!
        assert_eq!(loaded_cli.options.locale, UiLocale::En);
        assert_eq!(loaded_cli.options.archviz_fov_deg, 68);
        assert_eq!(
            loaded_cli.options.crowd_budget,
            CrowdBudgetOption::ArchVizClean
        );

        // Negative safety check: saving to C: or D: (including extended prefixes) is strictly refused!
        assert!(save_options_to_disk(Path::new(r"C:\tmp\forbidden.json"), &saved).is_err());
        assert!(save_options_to_disk(Path::new(r"D:\tmp\forbidden.json"), &saved).is_err());
        assert!(save_options_to_disk(Path::new(r"\\?\C:\tmp\forbidden.json"), &saved).is_err());

        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn audio_scaling_preserves_authored_gains_and_sibling_modal_dismisses_options() {
        // 1. Authored quiet SFX (0.08) and BGM (0.85) scale proportionally by master gain — never stomped!
        let sfx = scaled_sink_volume(Volume::Linear(0.08), 0.85);
        let bgm = scaled_sink_volume(Volume::Linear(0.85), 0.85);
        assert!((sfx.to_linear() - 0.068).abs() < 1e-5);
        assert!((bgm.to_linear() - 0.7225).abs() < 1e-5);
        assert!(sfx.to_linear() < bgm.to_linear() * 0.2);
        assert_eq!(
            scaled_sink_volume(Volume::Linear(0.85), 0.0).to_linear(),
            0.0
        );

        // 2. Opening [M] World Map or [C] Character Drawer while Options is open auto-dismisses Options.
        let mut state = UserOptionsState::from_options(
            UserOptions::default(),
            PathBuf::from(r"E:\tmp\jianghu\test_modal_dismiss.json"),
        );
        state.open = true;
        state.explicit_showcase_open = true;
        assert!(!dismiss_if_sibling_modal_opened(&mut state, false, false));
        assert!(state.open);

        assert!(dismiss_if_sibling_modal_opened(&mut state, true, false));
        assert!(!state.open);
        assert!(!state.explicit_showcase_open);
        assert!(state.just_toggled);

        state.open = true;
        state.just_toggled = false;
        assert!(dismiss_if_sibling_modal_opened(&mut state, false, true));
        assert!(!state.open);
        assert!(state.just_toggled);
    }

    #[test]
    fn options_menu_footer_uses_ssot_with_zero_hardcoded_completion_percent() {
        let snap = UnifiedProgressSnapshot::canonical();
        let expected_honest = CompletionRollup::fmt_pct_x10(snap.rollup.honest_overall_bps);
        let expected_gap = CompletionRollup::fmt_pct_x10(snap.rollup.unclosed_gap_bps);
        let expected_geo = CompletionRollup::fmt_pct_x10(snap.geo_coverage_bps);
        let opts_hex = UserOptions::default().state_hash_hex();

        for loc in [UiLocale::Zh, UiLocale::Bilingual, UiLocale::En] {
            let footer = format_options_progress_footer(loc, &opts_hex);
            assert!(footer.contains(&expected_honest));
            assert!(footer.contains(&expected_gap));
            assert!(footer.contains(&expected_geo));
            assert!(footer.contains(&snap.state_hash_hex()));
            assert!(footer.contains(&opts_hex));
        }

        // Default Chinese (`UiLocale::Zh`) drawer chrome & all 14 option rows check.
        let zh = UiLocale::default();
        assert_eq!(zh, UiLocale::Zh);
        assert_eq!(options_drawer_title(zh), "系统选项与模式设置 [O]");
        assert_eq!(options_section_title(0, zh), "视角与显示");
        assert_eq!(options_section_title(1, zh), "天时、音效与开发");
        assert_eq!(OptionsRowKind::ArtStyle.caption(zh), "画面风格 [Ctrl+F8]");
        assert_eq!(
            OptionsRowKind::ArtStyle.value_text(&UserOptions::default(), zh),
            "国漫绘卷"
        );
        assert_eq!(
            options_action_btn_label(OptionsActionBtn::SaveToDisk, zh),
            "保存配置"
        );
        assert_eq!(
            options_action_btn_label(OptionsActionBtn::ResetDefaults, zh),
            "恢复默认"
        );
        let default_opts = UserOptions::default();
        for &row in OptionsRowKind::LEFT_COLUMN
            .iter()
            .chain(OptionsRowKind::RIGHT_COLUMN.iter())
        {
            assert!(!row.caption(zh).is_empty());
            assert!(!row.value_text(&default_opts, zh).is_empty());
        }

        // Source-level anti-drift check: non-test portion of `options_menu.rs` contains zero
        // hardcoded decimal percentage literals (e.g., `71.1%`, `100.0%`).
        let src = include_str!("options_menu.rs");
        let runtime_src = src.split("#[cfg(test)]").next().unwrap_or(src);
        let bytes = runtime_src.as_bytes();
        for i in 0..bytes.len() {
            if bytes[i] == b'%' && i >= 3 && bytes[i - 1].is_ascii_digit() && bytes[i - 2] == b'.' {
                panic!(
                    "hardcoded decimal percentage literal found in runtime options_menu.rs near byte {i}"
                );
            }
        }
    }
}
