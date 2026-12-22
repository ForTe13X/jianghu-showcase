//! M106 — Live Bevy Runtime Playback of Declarative Spec-Plane JSON & `< 0.5 ms` FNV-1a Hot-Reload
//! (`零重编译规范引擎实机回放与热重载`).
//!
//! Closes the runtime gap of `DUAL_VIEW_TOOLING` by wiring `jianghu_world::spec_plane`
//! (`SpecPlaneDoc`, 8-rule Report-70 Law 5 safety blocklist, `SpecHotReloadCache`, and
//! last-known-good fallback) directly into `jianghu_client`:
//!
//! - **Zero-Hijack Default**: Inactive (`active == false`) unless toggled live via **`[Ctrl+F6]`**,
//!   cycled via **`[Ctrl+Shift+F6]`**, or launched with **`--spec-play`**; completely yields whenever
//!   `ShowcaseDirector` is active so deterministic showcase captures are never altered.
//! - **Safe Path Guard**: Strictly validates `--spec-file <path>` and disk reads, rejecting `C:`/`D:`
//!   drive targets (including Windows extended `\\?\` / `\\.\` prefixes), URL schemes, NUL bytes,
//!   and `..` traversal.
//! - **FNV-1a Hot-Reload Cadence**: Respects `UserOptions::spec_hot_reload` (`[O]` Options Drawer).
//!   When enabled, polls spec bytes every 30 frames (~0.5 s at 60 Hz) through
//!   `SpecHotReloadCache::reload_from_bytes(...)`, applying valid edits live with zero Rust
//!   recompilation and absorbing corrupt or blocklisted edits via last-known-good fallback without
//!   panicking.
//! - **Live Beat & Preset Playback**: Drives `CameraMode` (`IsoPlay` vs `ArchVizDev`), `CameraRig`
//!   (`eye`/`look`/`fov`/`zoom`/ISO orbit), `CinemaScopeState`, `TimeOfDay`, `SimWorld.weather`,
//!   region streaming residency, and `[O]` Options Drawer / `[M]` World Map / `[F12]` Anatomy HUD
//!   triggers directly from JSON.

use std::{
    path::{Component, Path, PathBuf},
    time::Instant,
};

use bevy::{ecs::system::SystemParam, prelude::*, window::PrimaryWindow};
use jianghu_core::{ViewModeOption, validate_persistence_path};
use jianghu_sim::{PlayerIntent, SimWorld, WeatherRegime};
use jianghu_world::{
    WorldRegionId,
    spec_plane::{
        SpecCameraPreset, SpecHotReloadCache, SpecPlaneDoc, SpecReloadOutcome, SpecShowcaseBeat,
        SpecViewMode, fnv1a_64,
    },
};

use crate::{
    CAMERA_OFFSET, CameraRig, SimRes,
    anatomy_hud::{ANATOMY_TAB_COUNT, SongAnatomyHudState},
    options_menu::UserOptionsState,
    showcase::ShowcaseDirector,
    world_map::WorldMapState,
    world_render::{ArchVizPose, CameraMode, CinemaScopeState, TimeOfDay},
    wuxia_mythos::M35OverlayState,
};

/// Default relative path (from repo root) to the dual-view options showcase timeline spec.
pub const DEFAULT_SPEC_REL_PATH: &str = "rust/assets/specs/m104_dual_view_options_spec.json";
/// Default relative path (from repo root) to the curated camera presets spec (`[Ctrl+Shift+F6]`).
pub const DEFAULT_PRESETS_REL_PATH: &str = "rust/assets/specs/camera_presets.json";
/// Live disk polling cadence in Bevy `Update` frames (~0.5 s at 60 Hz).
pub const HOT_RELOAD_POLL_INTERVAL_FRAMES: u32 = 30;
/// Minimum remaining hold ticks before spec playback re-dispatches a weather `PlayerIntent`.
const SPEC_WEATHER_REFRESH_THRESHOLD_TICKS: u32 = 600;

/// Active runtime playback mode when `SpecPlaybackState::active == true`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SpecPlaybackMode {
    /// Plays monotonic timeline beats (`SpecShowcaseBeat`) from `spec_path`, advancing `current_frame`.
    #[default]
    TimelineBeats,
    /// Holds a curated preset from `presets_path` (`camera_presets.json`), cycled via `[Ctrl+Shift+F6]`.
    CuratedPreset,
}

/// Outcome of one live FNV-1a hot-reload poll pass.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpecPollStatus {
    Disabled,
    SkippedCadence,
    Unchanged,
    UnchangedRejected,
    Reloaded {
        content_hash_fnv64: u64,
        generation: u64,
        elapsed_us: u64,
    },
    RejectedKeptLastGood,
    RejectedNoFallback,
    IoOrPathError,
}

/// Pure lexical & drive safety guard for spec-plane file paths.
///
/// Strictly refuses empty paths, NUL bytes, URL schemes, `..` traversal components, and any
/// `C:` or `D:` Windows drive target (including `\\?\`, `\\.\`, `//?/`, and `//./` prefixes).
pub fn validate_spec_file_path(path: &Path) -> Result<(), String> {
    validate_persistence_path(path)?;
    let raw = path.to_string_lossy();
    let trimmed = raw.trim();
    if trimmed.contains('\0') {
        return Err("spec file path must not contain NUL bytes".to_owned());
    }
    let lower = trimmed.to_ascii_lowercase();
    for scheme in ["http://", "https://", "file://"] {
        if lower.contains(scheme) {
            return Err(format!(
                "refusing forbidden URL scheme `{scheme}` in spec path `{trimmed}`"
            ));
        }
    }
    if lower.starts_with(r"\\") && !lower.starts_with(r"\\?\") && !lower.starts_with(r"\\.\") {
        return Err(format!(
            "refusing UNC network path `{trimmed}`; use a local E:-resident spec path"
        ));
    }
    for comp in path.components() {
        if matches!(comp, Component::ParentDir) {
            return Err(format!(
                "refusing parent-directory traversal `..` in spec path `{trimmed}`"
            ));
        }
    }
    if path.is_relative()
        && let Ok(cwd) = std::env::current_dir()
    {
        validate_persistence_path(&cwd)?;
    }
    Ok(())
}

/// Resolves a repo-relative spec asset into a clean normalized path without `..` components.
pub fn resolve_repo_spec_path(repo_root: &Path, rel_path: &str) -> PathBuf {
    let joined = repo_root.join(rel_path);
    let candidate = if joined.is_file() {
        joined
    } else {
        PathBuf::from(rel_path)
    };
    normalize_clean_path(&candidate)
}

fn normalize_clean_path(path: &Path) -> PathBuf {
    if let Ok(canon) = std::fs::canonicalize(path) {
        let text = canon.to_string_lossy();
        if let Some(stripped) = text.strip_prefix(r"\\?\") {
            return PathBuf::from(stripped);
        }
        return canon;
    }
    let abs = if path.is_absolute() {
        path.to_path_buf()
    } else if let Ok(cwd) = std::env::current_dir() {
        cwd.join(path)
    } else {
        path.to_path_buf()
    };
    let mut normalized = PathBuf::new();
    for comp in abs.components() {
        match comp {
            Component::CurDir => {}
            Component::ParentDir => {
                normalized.pop();
            }
            other => normalized.push(other.as_os_str()),
        }
    }
    normalized
}

/// Maps declarative `SpecViewMode` to client `CameraMode`.
#[inline]
pub const fn spec_view_to_camera_mode(mode: SpecViewMode) -> CameraMode {
    match mode {
        SpecViewMode::IsoPlay => CameraMode::IsometricOrtho,
        SpecViewMode::ArchVizDev => CameraMode::ArchVizPerspective,
    }
}

/// Maps declarative `SpecViewMode` to `jianghu_core::ViewModeOption`.
#[inline]
pub const fn spec_view_to_option(mode: SpecViewMode) -> ViewModeOption {
    match mode {
        SpecViewMode::IsoPlay => ViewModeOption::IsoPlay,
        SpecViewMode::ArchVizDev => ViewModeOption::ArchVizDev,
    }
}

/// Maps declarative spec `weather_id` (`0..=4`) directly to deterministic `WeatherRegime`.
#[inline]
pub const fn spec_weather_to_regime(weather_id: u8) -> WeatherRegime {
    WeatherRegime::from_u8(weather_id)
}

/// Converts millimeter triple `[x, y, z]` into Bevy world meters `[f32; 3]`.
#[inline]
pub fn mm_to_meters_arr(mm: [i32; 3]) -> [f32; 3] {
    [
        mm[0] as f32 * 0.001,
        mm[1] as f32 * 0.001,
        mm[2] as f32 * 0.001,
    ]
}

/// Computes the orthographic isometric camera orbit angle (radians) matching `(eye - look)` XZ.
#[inline]
pub fn iso_orbit_rad_from_eye_look(eye_m: [f32; 3], look_m: [f32; 3]) -> f32 {
    let dx = eye_m[0] - look_m[0];
    let dz = eye_m[2] - look_m[2];
    if dx * dx + dz * dz <= 1e-4 {
        return 0.0;
    }
    let base_bearing = CAMERA_OFFSET.x.atan2(CAMERA_OFFSET.z);
    let want_bearing = dx.atan2(dz);
    want_bearing - base_bearing
}

/// Live Bevy runtime resource driving declarative JSON spec playback & `< 0.5 ms` FNV-1a hot-reload.
#[derive(Resource, Clone, Debug)]
pub struct SpecPlaybackState {
    pub spec_path: PathBuf,
    pub presets_path: PathBuf,
    pub cache: SpecHotReloadCache,
    pub presets_cache: SpecHotReloadCache,
    pub active: bool,
    pub mode: SpecPlaybackMode,
    pub current_frame: u32,
    pub active_preset_idx: usize,
    pub hot_reload_count: u32,
    pub rejected_reload_count: u32,
    pub last_good_hash: u64,
    pub last_error: Option<String>,
    pub last_reload_latency_us: u64,
    pub poll_frame_counter: u32,
    pub last_applied_preset_id: Option<String>,
    pub last_applied_beat_idx: Option<u16>,
    pub active_caption_en: String,
    pub active_caption_zh: String,
    pub was_active: bool,
    // Recomputed by live input before its fixed steps, including zero-step frames.
    reserved_by_player: bool,
}

impl SpecPlaybackState {
    /// Constructs a new `SpecPlaybackState` from validated `spec_path` & `presets_path`,
    /// performing an initial cold load (leaving `hot_reload_count == 0` for subsequent live edits).
    pub fn new(spec_path: PathBuf, presets_path: PathBuf, active: bool) -> Self {
        let mut state = Self {
            spec_path,
            presets_path,
            cache: SpecHotReloadCache::new(),
            presets_cache: SpecHotReloadCache::new(),
            active,
            mode: SpecPlaybackMode::TimelineBeats,
            current_frame: 0,
            active_preset_idx: 0,
            hot_reload_count: 0,
            rejected_reload_count: 0,
            last_good_hash: 0,
            last_error: None,
            last_reload_latency_us: 0,
            poll_frame_counter: 0,
            last_applied_preset_id: None,
            last_applied_beat_idx: None,
            active_caption_en: String::new(),
            active_caption_zh: String::new(),
            was_active: false,
            reserved_by_player: false,
        };
        state.cold_load_initial();
        state
    }

    /// Builds `SpecPlaybackState` from `LaunchConfig` repo root, optional `--spec-file`, and `--spec-play`.
    ///
    /// Rejects unsafe `--spec-file` overrides (e.g., `C:`/`D:` drives or `..` traversal) without
    /// touching the forbidden path, recording `last_error` and falling back to the repo default spec.
    pub fn from_launch(
        repo_root: &Path,
        cli_spec_file: Option<&Path>,
        launch_active: bool,
    ) -> Self {
        let default_spec = resolve_repo_spec_path(repo_root, DEFAULT_SPEC_REL_PATH);
        let default_presets = resolve_repo_spec_path(repo_root, DEFAULT_PRESETS_REL_PATH);

        let mut startup_path_err: Option<String> = None;
        let resolved_spec = match cli_spec_file {
            Some(override_path) => match validate_spec_file_path(override_path) {
                Ok(()) => {
                    if override_path.is_file() {
                        normalize_clean_path(override_path)
                    } else if override_path.is_relative() {
                        let repo_joined = repo_root.join(override_path);
                        if repo_joined.is_file() {
                            normalize_clean_path(&repo_joined)
                        } else {
                            override_path.to_path_buf()
                        }
                    } else {
                        override_path.to_path_buf()
                    }
                }
                Err(err) => {
                    eprintln!(
                        "[jianghu_spec_playback] rejected unsafe --spec-file `{}`: {err}",
                        override_path.display()
                    );
                    startup_path_err = Some(err);
                    default_spec
                }
            },
            None => default_spec,
        };

        let mut state = Self::new(resolved_spec, default_presets, launch_active);
        if let Some(err) = startup_path_err {
            state.rejected_reload_count = state.rejected_reload_count.saturating_add(1);
            state.last_error = Some(err);
        }
        state
    }

    /// Cold-loads both the primary timeline spec and curated presets spec at startup.
    /// Does NOT increment `hot_reload_count` so live reload metrics strictly track post-boot edits.
    fn cold_load_initial(&mut self) {
        if let Err(err) = validate_spec_file_path(&self.spec_path) {
            self.rejected_reload_count = self.rejected_reload_count.saturating_add(1);
            self.last_error = Some(err);
        } else if self.spec_path.is_file() {
            match std::fs::read(&self.spec_path) {
                Ok(bytes) => {
                    let t0 = Instant::now();
                    let outcome = self.cache.reload_from_bytes(&bytes);
                    self.last_reload_latency_us = t0.elapsed().as_micros() as u64;
                    match outcome {
                        SpecReloadOutcome::Reloaded {
                            content_hash_fnv64, ..
                        }
                        | SpecReloadOutcome::Unchanged {
                            content_hash_fnv64, ..
                        } => {
                            self.last_good_hash = content_hash_fnv64;
                            self.last_error = None;
                        }
                        SpecReloadOutcome::KeptLastKnownGood {
                            active_hash_fnv64,
                            error,
                            ..
                        } => {
                            self.last_good_hash = active_hash_fnv64;
                            self.rejected_reload_count =
                                self.rejected_reload_count.saturating_add(1);
                            self.last_error = Some(error.to_string());
                        }
                        SpecReloadOutcome::FailedWithoutFallback { error, .. } => {
                            self.rejected_reload_count =
                                self.rejected_reload_count.saturating_add(1);
                            self.last_error = Some(error.to_string());
                        }
                    }
                }
                Err(err) => {
                    self.last_error = Some(format!(
                        "failed reading initial spec `{}`: {err}",
                        self.spec_path.display()
                    ));
                }
            }
        }

        if validate_spec_file_path(&self.presets_path).is_ok()
            && self.presets_path.is_file()
            && let Ok(bytes) = std::fs::read(&self.presets_path)
        {
            let _ = self.presets_cache.reload_from_bytes(&bytes);
        }
    }

    fn route_busy(sim: &SimWorld) -> bool {
        sim.festivals.west_pier.engaged()
            || sim.counter.phase != jianghu_sim::sim::confection::Sale::Ready
    }

    fn release_camera(&mut self, rig: &mut CameraRig, hud: &mut SongAnatomyHudState) {
        if self.was_active {
            rig.archviz_pose = None;
            rig.focus_override = None;
            hud.showcase_force = false;
            self.last_applied_preset_id = None;
            self.last_applied_beat_idx = None;
            self.was_active = false;
        }
    }

    pub(super) fn reserve_live_frame(
        &mut self,
        sim: &SimWorld,
        pending: bool,
        rig: &mut CameraRig,
        hud: &mut SongAnatomyHudState,
    ) {
        self.reserved_by_player = pending || Self::route_busy(sim);
        if self.reserved_by_player {
            self.active = false;
            self.release_camera(rig, hud);
        }
    }

    /// Toggles `[Ctrl+F6]` live timeline playback ON/OFF.
    pub fn toggle_active(&mut self) {
        self.active = !self.active;
        if self.active {
            self.mode = SpecPlaybackMode::TimelineBeats;
            // Trigger an immediate hot-reload check on activation if enabled.
            self.poll_frame_counter = HOT_RELOAD_POLL_INTERVAL_FRAMES;
        }
    }

    /// Handles `[Ctrl+Shift+F6]`: enters or cycles curated presets from `camera_presets.json`.
    pub fn cycle_next_preset(&mut self) {
        let count = self.curated_preset_count();
        if count == 0 {
            return;
        }
        if self.active && self.mode == SpecPlaybackMode::CuratedPreset {
            self.active_preset_idx = (self.active_preset_idx + 1) % count;
        } else if self.active {
            self.mode = SpecPlaybackMode::CuratedPreset;
            self.active_preset_idx = (self.active_preset_idx + 1) % count;
        } else {
            self.active = true;
            self.mode = SpecPlaybackMode::CuratedPreset;
            self.active_preset_idx %= count;
        }
        self.poll_frame_counter = HOT_RELOAD_POLL_INTERVAL_FRAMES;
    }

    /// Returns the number of curated presets available for `[Ctrl+Shift+F6]` cycling.
    #[inline]
    pub fn curated_preset_count(&self) -> usize {
        self.presets_cache
            .active_doc()
            .or_else(|| self.cache.active_doc())
            .map_or(0, |d| d.presets.len())
    }

    /// Evaluates raw spec bytes through `SpecHotReloadCache::reload_from_bytes` with FNV-1a
    /// change detection, `< 0.5 ms` budget timing, and last-known-good fallback.
    pub fn reload_primary_from_bytes(
        &mut self,
        bytes: &[u8],
        hot_reload_enabled: bool,
    ) -> SpecPollStatus {
        if !hot_reload_enabled {
            return SpecPollStatus::Disabled;
        }
        let incoming_hash = fnv1a_64(bytes);
        if self.cache.last_rejected_hash_fnv64() == Some(incoming_hash) {
            return SpecPollStatus::UnchangedRejected;
        }

        let t0 = Instant::now();
        let outcome = self.cache.reload_from_bytes(bytes);
        let elapsed_us = t0.elapsed().as_micros() as u64;
        self.last_reload_latency_us = elapsed_us;

        match outcome {
            SpecReloadOutcome::Unchanged {
                content_hash_fnv64, ..
            } => {
                self.last_good_hash = content_hash_fnv64;
                SpecPollStatus::Unchanged
            }
            SpecReloadOutcome::Reloaded {
                content_hash_fnv64,
                generation,
                ..
            } => {
                self.last_good_hash = content_hash_fnv64;
                self.hot_reload_count = self.hot_reload_count.saturating_add(1);
                self.last_error = None;
                SpecPollStatus::Reloaded {
                    content_hash_fnv64,
                    generation,
                    elapsed_us,
                }
            }
            SpecReloadOutcome::KeptLastKnownGood {
                active_hash_fnv64,
                error,
                ..
            } => {
                self.last_good_hash = active_hash_fnv64;
                self.rejected_reload_count = self.rejected_reload_count.saturating_add(1);
                let msg = error.to_string();
                eprintln!(
                    "[jianghu_spec_playback] rejected unsafe/corrupt live edit (kept last-known-good hash=0x{active_hash_fnv64:016x}): {msg}"
                );
                self.last_error = Some(msg);
                SpecPollStatus::RejectedKeptLastGood
            }
            SpecReloadOutcome::FailedWithoutFallback { error, .. } => {
                self.rejected_reload_count = self.rejected_reload_count.saturating_add(1);
                let msg = error.to_string();
                eprintln!("[jianghu_spec_playback] spec load failed without fallback: {msg}");
                self.last_error = Some(msg);
                SpecPollStatus::RejectedNoFallback
            }
        }
    }

    /// Polls `spec_path` (and `presets_path` when distinct) from disk immediately when
    /// `hot_reload_enabled == true`, enforcing strict `E:`-safe path validation before any I/O.
    pub fn poll_disk_now(&mut self, hot_reload_enabled: bool) -> SpecPollStatus {
        if !hot_reload_enabled {
            return SpecPollStatus::Disabled;
        }
        if let Err(err) = validate_spec_file_path(&self.spec_path) {
            self.rejected_reload_count = self.rejected_reload_count.saturating_add(1);
            self.last_error = Some(err);
            return SpecPollStatus::IoOrPathError;
        }
        let primary_status = match std::fs::read(&self.spec_path) {
            Ok(bytes) => self.reload_primary_from_bytes(&bytes, true),
            Err(err) => {
                self.last_error = Some(format!(
                    "failed reading spec `{}`: {err}",
                    self.spec_path.display()
                ));
                SpecPollStatus::IoOrPathError
            }
        };

        // Also keep curated `camera_presets.json` hot-reloaded when distinct from `spec_path`.
        if self.presets_path != self.spec_path
            && validate_spec_file_path(&self.presets_path).is_ok()
            && let Ok(preset_bytes) = std::fs::read(&self.presets_path)
        {
            let h = fnv1a_64(&preset_bytes);
            if self.presets_cache.last_rejected_hash_fnv64() != Some(h) {
                let _ = self.presets_cache.reload_from_bytes(&preset_bytes);
            }
        }

        primary_status
    }

    /// Advances the 30-frame (~0.5 s) poll cadence and triggers `poll_disk_now` when due.
    pub fn poll_disk_if_due(&mut self, hot_reload_enabled: bool) -> SpecPollStatus {
        if !hot_reload_enabled {
            self.poll_frame_counter = 0;
            return SpecPollStatus::Disabled;
        }
        self.poll_frame_counter = self.poll_frame_counter.saturating_add(1);
        if self.poll_frame_counter < HOT_RELOAD_POLL_INTERVAL_FRAMES {
            return SpecPollStatus::SkippedCadence;
        }
        self.poll_frame_counter = 0;
        self.poll_disk_now(true)
    }

    /// Resolves the currently selected `(SpecCameraPreset, Option<SpecShowcaseBeat>, preset_idx)`
    /// for the active playback mode without mutating frame counters.
    pub fn resolve_active_selection(
        &self,
    ) -> Option<(&SpecCameraPreset, Option<&SpecShowcaseBeat>, usize)> {
        match self.mode {
            SpecPlaybackMode::TimelineBeats => {
                let doc = self.cache.active_doc()?;
                let beat = resolve_beat_for_frame(doc, self.current_frame)?;
                let (idx, preset) = doc
                    .presets
                    .iter()
                    .enumerate()
                    .find(|(_, p)| p.id == beat.preset_id)?;
                Some((preset, Some(beat), idx))
            }
            SpecPlaybackMode::CuratedPreset => {
                let doc = self
                    .presets_cache
                    .active_doc()
                    .or_else(|| self.cache.active_doc())?;
                if doc.presets.is_empty() {
                    return None;
                }
                let idx = self.active_preset_idx % doc.presets.len();
                let preset = &doc.presets[idx];
                let beat = doc.beats.iter().find(|b| b.preset_id == preset.id);
                Some((preset, beat, idx))
            }
        }
    }

    /// Advances `current_frame` cleanly across the active timeline beats (wrapping seamlessly).
    fn advance_timeline_frame(&mut self) {
        if self.mode != SpecPlaybackMode::TimelineBeats {
            return;
        }
        let Some(doc) = self.cache.active_doc() else {
            return;
        };
        let Some(first) = doc.beats.first() else {
            return;
        };
        let max_end = doc.beats.last().map_or(first.end_frame, |b| b.end_frame);
        self.current_frame = if self.current_frame >= max_end {
            first.start_frame
        } else {
            self.current_frame.saturating_add(1)
        };
    }

    /// English-first (Chinese-auxiliary) runtime status line for logs & inspection.
    pub fn status_summary(&self) -> String {
        let mode_lbl = match self.mode {
            SpecPlaybackMode::TimelineBeats => "Beats · 分镜回放",
            SpecPlaybackMode::CuratedPreset => "Preset · 预设巡检",
        };
        let state_lbl = if self.active {
            "ACTIVE · 激活"
        } else {
            "STANDBY · 待命"
        };
        format!(
            "[{state_lbl}] {mode_lbl} | frame={} preset_idx={} | reloads={} rejected={} | hash=0x{:016x} | last={}us",
            self.current_frame,
            self.active_preset_idx,
            self.hot_reload_count,
            self.rejected_reload_count,
            self.last_good_hash,
            self.last_reload_latency_us,
        )
    }
}

/// Resolves the active `SpecShowcaseBeat` for `frame`, wrapping or clamping gracefully on gaps.
pub fn resolve_beat_for_frame(doc: &SpecPlaneDoc, frame: u32) -> Option<&SpecShowcaseBeat> {
    if doc.beats.is_empty() {
        return None;
    }
    if let Some(exact) = doc.beat_at_frame(frame) {
        return Some(exact);
    }
    let max_end = doc.beats.last().map_or(0, |b| b.end_frame);
    if frame > max_end {
        return doc.beats.first();
    }
    doc.beats
        .iter()
        .rev()
        .find(|b| b.start_frame <= frame)
        .or_else(|| doc.beats.first())
}

/// Pure deterministic application of active `SpecPlaybackState` onto live client resources.
///
/// Called by `sync_spec_hot_reload_and_playback` and directly exercisable in headless unit tests.
#[allow(clippy::too_many_arguments)]
pub fn apply_spec_playback_step(
    state: &mut SpecPlaybackState,
    just_reloaded: bool,
    cam_mode: &mut CameraMode,
    rig: &mut CameraRig,
    cinema: &mut CinemaScopeState,
    tod: &mut TimeOfDay,
    sim: &mut SimWorld,
    options_state: &mut UserOptionsState,
    world_map: &mut WorldMapState,
    anatomy_hud: &mut SongAnatomyHudState,
    m35_overlay: &mut M35OverlayState,
) -> bool {
    // Recheck after simulation, also covering automatic cuts, reloads and
    // callers that drive a playback step without the live keyboard system.
    if state.reserved_by_player || SpecPlaybackState::route_busy(sim) {
        state.active = false;
    }
    if !state.active {
        state.release_camera(rig, anatomy_hud);
        return false;
    }

    let just_activated = !state.was_active;
    state.was_active = true;

    let Some((preset, beat_opt, preset_idx)) = state.resolve_active_selection() else {
        return false;
    };
    let preset = preset.clone();
    let beat_owned = beat_opt.cloned();

    let preset_changed = state.last_applied_preset_id.as_deref() != Some(preset.id.as_str());
    let beat_idx = beat_owned.as_ref().map(|b| b.beat_index);
    let beat_changed = state.last_applied_beat_idx != beat_idx;
    let trigger_transition = just_activated || just_reloaded || preset_changed || beat_changed;

    // 1. Region residency & weather: route strictly through `SimWorld::step(PlayerIntent)` reducer
    //    so spec playback never performs direct non-reducer `SimWorld` mutations.
    let target_region = WorldRegionId::from_u8(preset.region_id);
    let target_regime = spec_weather_to_regime(preset.weather_id);
    let mut spec_intent = PlayerIntent::default();
    let mut dispatch_intent = false;
    if sim.active_region != target_region {
        spec_intent.travel_region = Some(target_region as u8);
        dispatch_intent = true;
    }
    if sim.weather.regime != target_regime
        || (trigger_transition
            && sim.weather.manual_override_ticks < SPEC_WEATHER_REFRESH_THRESHOLD_TICKS)
        || (sim.weather.manual_override_ticks > 0
            && sim.weather.manual_override_ticks < SPEC_WEATHER_REFRESH_THRESHOLD_TICKS / 2)
    {
        spec_intent.set_weather = Some(target_regime as u8);
        dispatch_intent = true;
    }
    if dispatch_intent {
        sim.step(spec_intent);
    }

    // 2. CameraMode + CameraRig (`eye`/`look`/`fov`/`zoom`/ISO orbit).
    *cam_mode = spec_view_to_camera_mode(preset.view_mode);
    let eye = mm_to_meters_arr(preset.eye_mm);
    let look = mm_to_meters_arr(preset.look_mm);
    let fov_deg = f32::from(preset.fov_deg_x10) * 0.1;
    let iso_zoom = f32::from(preset.iso_zoom_bps) / 10_000.0;

    rig.archviz_fov_deg = fov_deg;
    rig.target_zoom = iso_zoom;
    rig.zoom = iso_zoom;
    rig.focus_override = Some(Vec2::new(look[0], look[2]));

    match preset.view_mode {
        SpecViewMode::ArchVizDev => {
            rig.archviz_pose = Some(ArchVizPose {
                eye_pos: eye,
                look_target: look,
                fov_deg,
            });
        }
        SpecViewMode::IsoPlay => {
            rig.archviz_pose = None;
            let orbit = iso_orbit_rad_from_eye_look(eye, look);
            rig.target_orbit_rad = orbit;
            rig.orbit_rad = orbit;
        }
    }
    if trigger_transition {
        rig.snap_camera = true;
    }

    // 3. CinemaScope & ArchViz inspection card policy.
    cinema.active = preset.cinemascope;
    if !preset.cinemascope {
        cinema.hud_clean = false;
    }
    let view_opt = spec_view_to_option(preset.view_mode);
    m35_overlay.archviz_mode = options_state
        .options
        .archviz_card_policy
        .should_show_card(view_opt);

    // 4. Visual TimeOfDay lighting preview (`time_of_day_bps`: 0..=10_000 -> 0.0..=1.0).
    let phase = (f32::from(preset.time_of_day_bps) / 10_000.0).clamp(0.0, 1.0);
    tod.phase = phase;
    tod.target_phase = phase;

    // 6. Optional `[O]` Options Drawer / `[M]` World Map / `[F12]` Anatomy HUD beat triggers.
    // Applied on beat/preset change, activation, or live hot-reload so users can still toggle `[O]`
    // mid-beat without being fought every frame.
    if trigger_transition && let Some(ref beat) = beat_owned {
        options_state.open = beat.open_options_drawer;
        world_map.open = beat.open_world_map && !beat.open_options_drawer;
        if let Some(tab) = beat.anatomy_tab {
            anatomy_hud.open = true;
            anatomy_hud.tab = usize::from(tab) % ANATOMY_TAB_COUNT;
            anatomy_hud.showcase_force = true;
        } else {
            anatomy_hud.open = false;
            anatomy_hud.showcase_force = false;
        }
        if beat.open_options_drawer || beat.open_world_map || beat.anatomy_tab.is_some() {
            cinema.hud_clean = false;
        }
    }

    // 7. Bookkeeping & frame advance.
    state.active_preset_idx = preset_idx;
    state.last_applied_preset_id = Some(preset.id);
    state.last_applied_beat_idx = beat_idx;
    if let Some(beat) = beat_owned {
        state.active_caption_en = beat.caption_en;
        state.active_caption_zh = beat.caption_zh;
    } else {
        state.active_caption_en = preset.title_en;
        state.active_caption_zh = preset.title_zh;
    }

    state.advance_timeline_frame();
    true
}

/// Bundled UI resource params to keep `sync_spec_hot_reload_and_playback` concise.
#[derive(SystemParam)]
pub struct SpecPlaybackUiParams<'w> {
    options_state: ResMut<'w, UserOptionsState>,
    world_map: ResMut<'w, WorldMapState>,
    anatomy_hud: ResMut<'w, SongAnatomyHudState>,
    m35_overlay: ResMut<'w, M35OverlayState>,
    drawer: Option<Res<'w, crate::CharacterDrawerState>>,
    pending: Option<Res<'w, crate::PendingUiIntent>>,
}

/// Live Bevy `Update` system integrating `[Ctrl+F6]` / `[Ctrl+Shift+F6]` toggles, `< 0.5 ms` FNV-1a
/// hot-reload polling (gated by `UserOptions.spec_hot_reload`), and declarative beat/preset playback.
#[allow(clippy::too_many_arguments)]
pub fn sync_spec_hot_reload_and_playback(
    keys: Res<ButtonInput<KeyCode>>,
    window_q: Query<&Window, With<PrimaryWindow>>,
    director: Option<Res<ShowcaseDirector>>,
    mut playback: ResMut<SpecPlaybackState>,
    mut cam_mode: ResMut<CameraMode>,
    mut rig: ResMut<CameraRig>,
    mut cinema: ResMut<CinemaScopeState>,
    mut tod: ResMut<TimeOfDay>,
    mut sim_res: ResMut<SimRes>,
    mut ui: SpecPlaybackUiParams,
) {
    // Hard guard: never hijack or interfere with deterministic `ShowcaseDirector` captures.
    if director.is_some() {
        return;
    }

    // 1. Live keyboard toggles require a focused primary window, while active `--spec-play`
    //    playback and hot-reload polling continue deterministically even offscreen / unfocused.
    use crate::live_input::{FunctionSix, function_six};
    let focused = window_q.single().is_ok_and(|win| win.focused);
    // Only start a preview from free play. A preview can show its
    // own menu or map, so the stop command always remains available.
    let free = !ui.options_state.is_modal_blocking()
        && !ui.world_map.open
        && !ui.drawer.as_deref().is_some_and(|d| d.open)
        && !ui.pending.as_deref().is_some_and(|p| p.map_open)
        && !ui.anatomy_hud.open;
    let reserved = playback.reserved_by_player || SpecPlaybackState::route_busy(&sim_res.0);
    if focused && !reserved && (playback.active || free) {
        match function_six(&keys) {
            Some(FunctionSix::TogglePlayback) => playback.toggle_active(),
            Some(FunctionSix::NextPreset) => playback.cycle_next_preset(),
            Some(FunctionSix::SelectSlot) | None => {}
        }
    }

    // 2. Live FNV-1a hot-reload polling gated by `UserOptions::spec_hot_reload`.
    let hot_reload_enabled = ui.options_state.options.spec_hot_reload;
    let poll_status = playback.poll_disk_if_due(hot_reload_enabled);
    let just_reloaded = matches!(poll_status, SpecPollStatus::Reloaded { .. });
    if just_reloaded {
        println!(
            "[jianghu_spec_playback] hot-reloaded: {}",
            playback.status_summary()
        );
    }

    // 3. Apply active declarative beat/preset (no-op when `playback.active == false`).
    apply_spec_playback_step(
        &mut playback,
        just_reloaded,
        &mut cam_mode,
        &mut rig,
        &mut cinema,
        &mut tod,
        &mut sim_res.0,
        &mut ui.options_state,
        &mut ui.world_map,
        &mut ui.anatomy_hud,
        &mut ui.m35_overlay,
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use jianghu_core::{ContentRegistry, UserOptions};
    use jianghu_world::audit_interior_archviz;
    use std::sync::atomic::{AtomicU64, Ordering};

    static TEMP_SEQ: AtomicU64 = AtomicU64::new(1);

    fn repo_root_dir() -> PathBuf {
        // `CARGO_MANIFEST_DIR` = `<repo>/rust/crates/jianghu_client`
        let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        manifest
            .parent()
            .and_then(Path::parent)
            .and_then(Path::parent)
            .expect("resolve repository root from CARGO_MANIFEST_DIR")
            .to_path_buf()
    }

    fn unique_e_tmp_spec_path(tag: &str) -> PathBuf {
        let base = std::env::temp_dir().join("jianghu");
        let dir = if validate_spec_file_path(&base).is_ok() {
            base
        } else {
            repo_root_dir().join("rust/target/spec_test_tmp")
        };
        let _ = std::fs::create_dir_all(&dir);
        let seq = TEMP_SEQ.fetch_add(1, Ordering::Relaxed);
        dir.join(format!(
            "test_spec_playback_{tag}_{}_{seq}.json",
            std::process::id()
        ))
    }

    fn build_headless_world(playback: SpecPlaybackState, options: UserOptions) -> World {
        let mut world = World::new();
        let sim = SimWorld::new(42, 512, 24, &ContentRegistry::default());
        let archviz_report = audit_interior_archviz(&sim.scene);
        world.insert_resource(M35OverlayState {
            active_plate: None,
            cg_alpha: 0.0,
            archviz_mode: false,
            controller_badge: None,
            archviz_report,
        });
        world.insert_resource(SimRes(sim));
        world.insert_resource(CameraRig::new(Vec3::ZERO));
        world.insert_resource(CameraMode::IsometricOrtho);
        world.insert_resource(CinemaScopeState::default());
        world.insert_resource(TimeOfDay::default());
        world.insert_resource(WorldMapState::default());
        world.insert_resource(SongAnatomyHudState::default());
        world.insert_resource(UserOptionsState::from_options(
            options,
            PathBuf::from(r"E:\tmp\jianghu\test_spec_playback_opts_unused.json"),
        ));
        world.insert_resource(playback);
        world.init_resource::<ButtonInput<KeyCode>>();
        world.spawn((
            Window {
                focused: true,
                ..default()
            },
            PrimaryWindow,
        ));
        world
    }

    fn run_frame_with_keys(world: &mut World, keys_to_press: &[KeyCode]) {
        {
            let mut input = world.resource_mut::<ButtonInput<KeyCode>>();
            input.reset_all();
            for &k in keys_to_press {
                input.press(k);
            }
        }
        world
            .run_system_cached(sync_spec_hot_reload_and_playback)
            .expect("sync_spec_hot_reload_and_playback must execute cleanly");
    }

    #[test]
    fn cold_load_real_repo_specs_populates_cache_without_inflating_hot_reload_count() {
        let repo = repo_root_dir();
        let state = SpecPlaybackState::from_launch(&repo, None, false);

        assert!(!state.active);
        assert_eq!(state.hot_reload_count, 0);
        assert_eq!(state.rejected_reload_count, 0);
        assert_ne!(state.last_good_hash, 0);
        assert!(state.last_error.is_none());

        let doc = state
            .cache
            .active_doc()
            .expect("m104_dual_view_options_spec.json must load cleanly");
        assert_eq!(doc.doc_id, "m104_dual_view_options_spec");
        assert_eq!(doc.presets.len(), 13);
        assert_eq!(doc.beats.len(), 16);

        let presets_doc = state
            .presets_cache
            .active_doc()
            .expect("camera_presets.json must load cleanly");
        assert_eq!(presets_doc.doc_id, "song_camera_presets_v1");
        assert_eq!(presets_doc.presets.len(), 12);
        assert!(state.status_summary().contains("STANDBY"));
    }

    #[test]
    fn neg_control_a_valid_live_hot_reload_updates_hash_count_and_camera_pose() {
        let repo = repo_root_dir();
        let baseline_path = repo.join(DEFAULT_SPEC_REL_PATH);
        let presets_path = repo.join(DEFAULT_PRESETS_REL_PATH);
        let baseline_bytes =
            std::fs::read(&baseline_path).expect("read baseline m104 spec from repo");
        let tmp_spec = unique_e_tmp_spec_path("neg_a_valid_reload");
        std::fs::write(&tmp_spec, &baseline_bytes).expect("write temp spec on E:");

        let playback = SpecPlaybackState::new(tmp_spec.clone(), presets_path, true);
        let baseline_hash = playback.last_good_hash;
        assert_ne!(baseline_hash, 0);
        assert_eq!(playback.hot_reload_count, 0);

        let opts = UserOptions {
            spec_hot_reload: true,
            ..UserOptions::default()
        };
        let mut world = build_headless_world(playback, opts);

        // Frame 0: Beat 0 uses `qinghe_six_doors_iso` (IsoPlay, ClearSunlit, tod=0.28, cinemascope=false).
        run_frame_with_keys(&mut world, &[]);
        assert_eq!(*world.resource::<CameraMode>(), CameraMode::IsometricOrtho);
        assert!(world.resource::<CameraRig>().archviz_pose.is_none());
        assert!(!world.resource::<CinemaScopeState>().active);
        assert!((world.resource::<TimeOfDay>().phase - 0.28).abs() < 1e-4);
        assert_eq!(
            world.resource::<SimRes>().0.weather.regime,
            WeatherRegime::ClearSunlit
        );
        assert_eq!(world.resource::<SpecPlaybackState>().hot_reload_count, 0);

        // Mutate the spec on disk cleanly: switch `qinghe_six_doors_iso` to ArchVizDev + Rain + CinemaScope.
        let mut mutated = world
            .resource::<SpecPlaybackState>()
            .cache
            .active_doc()
            .expect("baseline doc active")
            .clone();
        let p0 = mutated
            .presets
            .iter_mut()
            .find(|p| p.id == "qinghe_six_doors_iso")
            .expect("find preset 0");
        p0.view_mode = SpecViewMode::ArchVizDev;
        p0.eye_mm = [14_200, 3_100, -4_200];
        p0.look_mm = [16_400, 1_500, -2_800];
        p0.fov_deg_x10 = 620;
        p0.weather_id = 2; // JiangnanRain
        p0.time_of_day_bps = 7_200;
        p0.cinemascope = true;
        mutated.beats[0].open_options_drawer = true;

        std::fs::write(&tmp_spec, mutated.to_canonical_json())
            .expect("write valid mutated spec on E:");

        // Advance to next hot-reload poll cadence (30 frames) while staying inside Beat 0 (`0..=37`).
        world.resource_mut::<SpecPlaybackState>().current_frame = 0;
        world.resource_mut::<SpecPlaybackState>().poll_frame_counter =
            HOT_RELOAD_POLL_INTERVAL_FRAMES - 1;
        run_frame_with_keys(&mut world, &[]);

        let pb = world.resource::<SpecPlaybackState>();
        assert_ne!(
            pb.last_good_hash, baseline_hash,
            "valid hot-reload must update FNV-1a last_good_hash"
        );
        assert_eq!(pb.hot_reload_count, 1);
        assert_eq!(pb.rejected_reload_count, 0);
        assert!(pb.last_error.is_none());

        assert_eq!(
            *world.resource::<CameraMode>(),
            CameraMode::ArchVizPerspective
        );
        let pose = world
            .resource::<CameraRig>()
            .archviz_pose
            .expect("mutated ArchVizDev beat must drive live ArchVizPose immediately");
        assert!((pose.eye_pos[0] - 14.2).abs() < 1e-4);
        assert!((pose.eye_pos[1] - 3.1).abs() < 1e-4);
        assert!((pose.eye_pos[2] - (-4.2)).abs() < 1e-4);
        assert!((pose.look_target[0] - 16.4).abs() < 1e-4);
        assert!((pose.look_target[1] - 1.5).abs() < 1e-4);
        assert!((pose.look_target[2] - (-2.8)).abs() < 1e-4);
        assert!((pose.fov_deg - 62.0).abs() < 1e-4);
        assert!(world.resource::<CinemaScopeState>().active);
        assert!((world.resource::<TimeOfDay>().phase - 0.72).abs() < 1e-4);
        assert_eq!(
            world.resource::<SimRes>().0.weather.regime,
            WeatherRegime::JiangnanRain
        );
        assert!(world.resource::<UserOptionsState>().open);

        let _ = std::fs::remove_file(&tmp_spec);
    }

    #[test]
    fn neg_control_b_blocklisted_fov_and_corrupt_json_preserve_last_good_hash_and_pose() {
        let repo = repo_root_dir();
        let baseline_path = repo.join(DEFAULT_SPEC_REL_PATH);
        let presets_path = repo.join(DEFAULT_PRESETS_REL_PATH);
        let baseline_bytes =
            std::fs::read(&baseline_path).expect("read baseline m104 spec from repo");
        let tmp_spec = unique_e_tmp_spec_path("neg_b_reject_fallback");
        std::fs::write(&tmp_spec, &baseline_bytes).expect("write temp spec on E:");

        let mut playback = SpecPlaybackState::new(tmp_spec.clone(), presets_path, true);
        // Position on Beat 2 (`start_frame = 94`, `qinghe_six_doors_archviz`, ArchVizDev, FOV=58.0 deg).
        playback.current_frame = 94;
        let good_hash = playback.last_good_hash;
        assert_ne!(good_hash, 0);

        let opts = UserOptions {
            spec_hot_reload: true,
            ..UserOptions::default()
        };
        let mut world = build_headless_world(playback, opts);

        run_frame_with_keys(&mut world, &[]);
        let good_pose = world
            .resource::<CameraRig>()
            .archviz_pose
            .expect("Beat 2 must establish ArchVizPose");
        assert_eq!(
            *world.resource::<CameraMode>(),
            CameraMode::ArchVizPerspective
        );
        assert!((good_pose.fov_deg - 58.0).abs() < 1e-4);

        // Sub-case 1: Blocklisted FOV = 140.0 deg (`fov_deg_x10 = 1400 > 850`).
        let mut bad_fov_doc = world
            .resource::<SpecPlaybackState>()
            .cache
            .active_doc()
            .expect("active doc")
            .clone();
        bad_fov_doc.presets[1].fov_deg_x10 = 1_400;
        std::fs::write(&tmp_spec, bad_fov_doc.to_canonical_json())
            .expect("write blocklisted FOV spec on E:");

        world.resource_mut::<SpecPlaybackState>().poll_frame_counter =
            HOT_RELOAD_POLL_INTERVAL_FRAMES - 1;
        run_frame_with_keys(&mut world, &[]);

        {
            let pb = world.resource::<SpecPlaybackState>();
            assert_eq!(pb.rejected_reload_count, 1);
            assert_eq!(pb.hot_reload_count, 0);
            assert_eq!(
                pb.last_good_hash, good_hash,
                "blocklisted FOV edit must preserve exact previous last_good_hash"
            );
            assert!(
                pb.last_error
                    .as_deref()
                    .is_some_and(|e| e.contains("LAW5_R4_OPTICS_BOUNDS"))
            );
            let pose_now = world
                .resource::<CameraRig>()
                .archviz_pose
                .expect("pose preserved after blocklisted FOV");
            assert_eq!(pose_now.eye_pos, good_pose.eye_pos);
            assert_eq!(pose_now.look_target, good_pose.look_target);
            assert_eq!(pose_now.fov_deg, good_pose.fov_deg);
        }

        // Sub-case 2: Corrupt / truncated JSON written live on disk (zero panic!).
        std::fs::write(
            &tmp_spec,
            br#"{"schema_version": 1, "doc_id": "corrupt_edit", "presets": [{"#,
        )
        .expect("write corrupt JSON on E:");

        world.resource_mut::<SpecPlaybackState>().poll_frame_counter =
            HOT_RELOAD_POLL_INTERVAL_FRAMES - 1;
        run_frame_with_keys(&mut world, &[]);

        {
            let pb = world.resource::<SpecPlaybackState>();
            assert_eq!(pb.rejected_reload_count, 2);
            assert_eq!(pb.hot_reload_count, 0);
            assert_eq!(
                pb.last_good_hash, good_hash,
                "corrupt JSON edit must preserve exact previous last_good_hash"
            );
            assert!(pb.last_error.is_some());
            let pose_now = world
                .resource::<CameraRig>()
                .archviz_pose
                .expect("pose preserved after corrupt JSON");
            assert_eq!(pose_now.eye_pos, good_pose.eye_pos);
            assert_eq!(pose_now.look_target, good_pose.look_target);
            assert_eq!(pose_now.fov_deg, good_pose.fov_deg);
        }

        // Sub-case 3: Repeated poll on the exact same untouched corrupt payload does not double-count.
        world.resource_mut::<SpecPlaybackState>().poll_frame_counter =
            HOT_RELOAD_POLL_INTERVAL_FRAMES - 1;
        run_frame_with_keys(&mut world, &[]);
        assert_eq!(
            world.resource::<SpecPlaybackState>().rejected_reload_count,
            2
        );
        assert_eq!(
            world.resource::<SpecPlaybackState>().last_good_hash,
            good_hash
        );

        let _ = std::fs::remove_file(&tmp_spec);
    }

    #[test]
    fn neg_control_c_spec_hot_reload_disabled_ignores_disk_edits() {
        let repo = repo_root_dir();
        let baseline_path = repo.join(DEFAULT_SPEC_REL_PATH);
        let presets_path = repo.join(DEFAULT_PRESETS_REL_PATH);
        let baseline_bytes =
            std::fs::read(&baseline_path).expect("read baseline m104 spec from repo");
        let tmp_spec = unique_e_tmp_spec_path("neg_c_disabled");
        std::fs::write(&tmp_spec, &baseline_bytes).expect("write temp spec on E:");

        let playback = SpecPlaybackState::new(tmp_spec.clone(), presets_path, true);
        let baseline_hash = playback.last_good_hash;

        let opts = UserOptions {
            spec_hot_reload: false,
            ..UserOptions::default()
        };
        let mut world = build_headless_world(playback, opts);

        // Mutate the file cleanly on disk while `spec_hot_reload == false`.
        let mut mutated = world
            .resource::<SpecPlaybackState>()
            .cache
            .active_doc()
            .expect("baseline doc")
            .clone();
        mutated.presets[0].view_mode = SpecViewMode::ArchVizDev;
        mutated.presets[0].fov_deg_x10 = 660;
        std::fs::write(&tmp_spec, mutated.to_canonical_json()).expect("write mutated spec on E:");

        // Run 3 full 30-frame poll windows (90 frames) keeping frame inside Beat 0.
        for _ in 0..(HOT_RELOAD_POLL_INTERVAL_FRAMES * 3) {
            world.resource_mut::<SpecPlaybackState>().current_frame = 0;
            run_frame_with_keys(&mut world, &[]);
        }

        {
            let pb = world.resource::<SpecPlaybackState>();
            assert_eq!(
                pb.hot_reload_count, 0,
                "disk edits MUST be ignored when UserOptions::spec_hot_reload == false"
            );
            assert_eq!(pb.rejected_reload_count, 0);
            assert_eq!(pb.last_good_hash, baseline_hash);
            assert_eq!(*world.resource::<CameraMode>(), CameraMode::IsometricOrtho);
            assert!(world.resource::<CameraRig>().archviz_pose.is_none());
        }

        // Anti-tautology proof: enabling `spec_hot_reload = true` picks up the exact same disk edit!
        world
            .resource_mut::<UserOptionsState>()
            .options
            .spec_hot_reload = true;
        world.resource_mut::<SpecPlaybackState>().current_frame = 0;
        world.resource_mut::<SpecPlaybackState>().poll_frame_counter =
            HOT_RELOAD_POLL_INTERVAL_FRAMES - 1;
        run_frame_with_keys(&mut world, &[]);

        let pb = world.resource::<SpecPlaybackState>();
        assert_eq!(pb.hot_reload_count, 1);
        assert_ne!(pb.last_good_hash, baseline_hash);
        assert_eq!(
            *world.resource::<CameraMode>(),
            CameraMode::ArchVizPerspective
        );
        assert!(
            (world
                .resource::<CameraRig>()
                .archviz_pose
                .expect("enabled hot-reload applies mutated ArchVizPose")
                .fov_deg
                - 66.0)
                .abs()
                < 1e-4
        );

        let _ = std::fs::remove_file(&tmp_spec);
    }

    #[test]
    fn inactive_state_and_showcase_director_are_never_hijacked() {
        let repo = repo_root_dir();

        // 1. When `active == false`, normal gameplay state stays completely untouched.
        let playback = SpecPlaybackState::from_launch(&repo, None, false);
        let mut world = build_headless_world(playback, UserOptions::default());
        world.resource_mut::<CameraRig>().target_zoom = 1.42;
        world.resource_mut::<TimeOfDay>().phase = 0.61;
        world.resource_mut::<CinemaScopeState>().active = true;

        run_frame_with_keys(&mut world, &[]);
        assert_eq!(*world.resource::<CameraMode>(), CameraMode::IsometricOrtho);
        assert!((world.resource::<CameraRig>().target_zoom - 1.42).abs() < 1e-5);
        assert!((world.resource::<TimeOfDay>().phase - 0.61).abs() < 1e-5);
        assert!(world.resource::<CinemaScopeState>().active);
        assert_eq!(world.resource::<SpecPlaybackState>().current_frame, 0);

        // 2. Even if `active == true`, presence of `ShowcaseDirector` yields completely.
        let active_pb = SpecPlaybackState::from_launch(&repo, None, true);
        let mut sc_world = build_headless_world(active_pb, UserOptions::default());
        sc_world.insert_resource(ShowcaseDirector::new(
            crate::showcase::ShowcaseKind::DualViewGapEvalM97,
        ));
        sc_world.resource_mut::<CameraRig>().target_zoom = 1.77;
        sc_world.resource_mut::<TimeOfDay>().phase = 0.83;

        run_frame_with_keys(
            &mut sc_world,
            &[KeyCode::ControlLeft, KeyCode::ShiftLeft, KeyCode::F6],
        );
        assert!((sc_world.resource::<CameraRig>().target_zoom - 1.77).abs() < 1e-5);
        assert!((sc_world.resource::<TimeOfDay>().phase - 0.83).abs() < 1e-5);
        assert_eq!(sc_world.resource::<SpecPlaybackState>().current_frame, 0);
        assert_eq!(
            sc_world.resource::<SpecPlaybackState>().mode,
            SpecPlaybackMode::TimelineBeats
        );
    }

    #[test]
    fn ctrl_f6_toggle_shift_f6_preset_cycle_and_beat_ui_triggers_work_live() {
        let repo = repo_root_dir();
        let playback = SpecPlaybackState::from_launch(&repo, None, false);
        let mut world = build_headless_world(playback, UserOptions::default());

        // Press `[Ctrl+F6]` to activate timeline playback at Beat 0 (`IsoPlay`).
        run_frame_with_keys(&mut world, &[KeyCode::ControlLeft, KeyCode::F6]);
        assert!(world.resource::<SpecPlaybackState>().active);
        assert_eq!(
            world.resource::<SpecPlaybackState>().mode,
            SpecPlaybackMode::TimelineBeats
        );
        assert_eq!(*world.resource::<CameraMode>(), CameraMode::IsometricOrtho);

        // Jump to Beat 3 (`open_options_drawer: true`, frame 152).
        world.resource_mut::<SpecPlaybackState>().current_frame = 152;
        run_frame_with_keys(&mut world, &[]);
        assert!(world.resource::<UserOptionsState>().open);
        assert!(!world.resource::<WorldMapState>().open);

        // Jump to Beat 5 (`anatomy_tab: Some(4)` -> Tab 5 Report-70 Ledger, `cinemascope: true`).
        world.resource_mut::<SpecPlaybackState>().current_frame = 268;
        run_frame_with_keys(&mut world, &[]);
        assert!(!world.resource::<UserOptionsState>().open);
        assert!(world.resource::<SongAnatomyHudState>().open);
        assert_eq!(world.resource::<SongAnatomyHudState>().tab, 4);
        assert!(world.resource::<CinemaScopeState>().active);

        // Jump to Beat 6 (`open_world_map: true`).
        world.resource_mut::<SpecPlaybackState>().current_frame = 326;
        run_frame_with_keys(&mut world, &[]);
        assert!(world.resource::<WorldMapState>().open);
        assert!(!world.resource::<SongAnatomyHudState>().open);

        // Jump to Beat 13 (`qinghe_rainy_quay_iso`, `weather_id: 2` -> JiangnanRain).
        world.resource_mut::<SpecPlaybackState>().current_frame = 732;
        run_frame_with_keys(&mut world, &[]);
        assert!(!world.resource::<WorldMapState>().open);
        assert_eq!(
            world.resource::<SimRes>().0.weather.regime,
            WeatherRegime::JiangnanRain
        );

        // Press `[Ctrl+Shift+F6]` to cycle curated `camera_presets.json` presets.
        let before_idx = world.resource::<SpecPlaybackState>().active_preset_idx;
        run_frame_with_keys(
            &mut world,
            &[KeyCode::ControlLeft, KeyCode::ShiftLeft, KeyCode::F6],
        );
        assert_eq!(
            world.resource::<SpecPlaybackState>().mode,
            SpecPlaybackMode::CuratedPreset
        );
        let after_idx = world.resource::<SpecPlaybackState>().active_preset_idx;
        assert_eq!(after_idx, (before_idx + 1) % 12);

        // Press `[Ctrl+F6]` again to deactivate cleanly and release camera overrides.
        run_frame_with_keys(&mut world, &[KeyCode::ControlLeft, KeyCode::F6]);
        assert!(!world.resource::<SpecPlaybackState>().active);
        assert!(world.resource::<CameraRig>().archviz_pose.is_none());
        assert!(world.resource::<CameraRig>().focus_override.is_none());
        assert!(!world.resource::<SongAnatomyHudState>().showcase_force);
    }

    #[test]
    fn path_validation_rejects_c_d_drives_traversal_and_schemes() {
        for bad in [
            "",
            "   ",
            r"C:\Windows\spec.json",
            r"D:\forbidden\spec.json",
            "c:/temp/spec.json",
            "d:/temp/spec.json",
            r"\\?\C:\temp\spec.json",
            r"\\.\D:\temp\spec.json",
            "//?/C:/temp/spec.json",
            r"\\fileserver\share\spec.json",
            "../../secret.json",
            "http://example.com/spec.json",
            "file:///C:/evil.json",
        ] {
            assert!(
                validate_spec_file_path(Path::new(bad)).is_err(),
                "path `{bad}` must be strictly rejected"
            );
        }

        for good in [
            r"E:\Documents\Dev\Jianghu\rust\assets\specs\m104_dual_view_options_spec.json",
            r"E:\tmp\jianghu\custom_spec.json",
            "rust/assets/specs/camera_presets.json",
        ] {
            assert!(
                validate_spec_file_path(Path::new(good)).is_ok(),
                "safe path `{good}` must be accepted"
            );
        }

        // `from_launch` with forbidden `--spec-file C:\...` records rejection without reading C:.
        let repo = repo_root_dir();
        let state =
            SpecPlaybackState::from_launch(&repo, Some(Path::new(r"C:\forbidden\evil.json")), true);
        assert_eq!(state.rejected_reload_count, 1);
        assert!(state.last_error.is_some());
        assert!(
            state
                .spec_path
                .to_string_lossy()
                .to_ascii_uppercase()
                .starts_with("E:"),
            "unsafe CLI override must fall back to E:-local default path"
        );
    }

    #[test]
    fn spec_playback_runtime_contains_zero_hardcoded_completion_percent_literals() {
        let src = include_str!("spec_playback.rs");
        let runtime_src = src.split("#[cfg(test)]").next().unwrap_or(src);
        let bytes = runtime_src.as_bytes();
        for i in 0..bytes.len() {
            if bytes[i] == b'%' && i >= 3 && bytes[i - 1].is_ascii_digit() && bytes[i - 2] == b'.' {
                panic!(
                    "hardcoded decimal percentage literal found in runtime spec_playback.rs near byte {i}"
                );
            }
        }
    }

    #[test]
    fn offscreen_and_unfocused_spec_play_advances_deterministically_while_blocking_unfocused_hotkeys()
     {
        let repo = repo_root_dir();

        // 1. Unfocused window with `--spec-play` (`active == true`) MUST execute beats & weather/camera updates.
        let playback = SpecPlaybackState::from_launch(&repo, None, true);
        let mut world = build_headless_world(playback, UserOptions::default());
        {
            let mut q = world.query_filtered::<&mut Window, With<PrimaryWindow>>();
            q.single_mut(&mut world).unwrap().focused = false;
        }
        world.resource_mut::<SpecPlaybackState>().current_frame = 94; // Beat 2: ArchVizDev FOV 58
        run_frame_with_keys(&mut world, &[]);
        assert_eq!(
            world.resource::<SpecPlaybackState>().current_frame,
            95,
            "unfocused --spec-play must still advance timeline frames"
        );
        assert_eq!(
            *world.resource::<CameraMode>(),
            CameraMode::ArchVizPerspective
        );
        assert!(world.resource::<CameraRig>().archviz_pose.is_some());

        // 2. Headless / offscreen world with NO PrimaryWindow entity MUST also advance `--spec-play`.
        let mut headless = build_headless_world(
            SpecPlaybackState::from_launch(&repo, None, true),
            UserOptions::default(),
        );
        let win_entities: Vec<Entity> = headless
            .query_filtered::<Entity, With<PrimaryWindow>>()
            .iter(&headless)
            .collect();
        for ent in win_entities {
            headless.despawn(ent);
        }
        headless.resource_mut::<SpecPlaybackState>().current_frame = 732; // Beat 13: JiangnanRain
        run_frame_with_keys(&mut headless, &[]);
        assert_eq!(headless.resource::<SpecPlaybackState>().current_frame, 733);
        assert_eq!(
            headless.resource::<SimRes>().0.weather.regime,
            WeatherRegime::JiangnanRain
        );

        // 3. Unfocused window with `active == false` MUST still ignore `[Ctrl+F6]` hotkey presses.
        let mut unfocused_idle = build_headless_world(
            SpecPlaybackState::from_launch(&repo, None, false),
            UserOptions::default(),
        );
        {
            let mut q = unfocused_idle.query_filtered::<&mut Window, With<PrimaryWindow>>();
            q.single_mut(&mut unfocused_idle).unwrap().focused = false;
        }
        run_frame_with_keys(&mut unfocused_idle, &[KeyCode::ControlLeft, KeyCode::F6]);
        assert!(
            !unfocused_idle.resource::<SpecPlaybackState>().active,
            "unfocused keyboard [Ctrl+F6] must not activate playback"
        );
    }

    #[test]
    fn spec_playback_routes_sim_changes_strictly_through_reducer_without_direct_field_writes() {
        let src = include_str!("spec_playback.rs");
        let runtime_src = src.split("#[cfg(test)]").next().unwrap_or(src);
        assert!(
            !runtime_src.contains("sim.weather.set_regime"),
            "spec_playback runtime must route weather through SimWorld::step(PlayerIntent)"
        );
        assert!(
            !runtime_src.contains("sim.weather.manual_override_ticks ="),
            "spec_playback runtime must not poke sim.weather.manual_override_ticks directly"
        );
        assert!(
            !runtime_src.contains("sim.travel_to_region"),
            "spec_playback runtime must route travel through SimWorld::step(PlayerIntent)"
        );
        assert!(
            !runtime_src.contains("sim.set_solar_clock"),
            "spec_playback runtime must not mutate sim solar clock outside reducer"
        );

        let repo = repo_root_dir();
        let mut playback = SpecPlaybackState::from_launch(&repo, None, true);
        playback.current_frame = 732; // Beat 13: JiangnanRain
        let mut world = build_headless_world(playback, UserOptions::default());
        let tick_before = world.resource::<SimRes>().0.tick;
        run_frame_with_keys(&mut world, &[]);
        assert_eq!(
            world.resource::<SimRes>().0.weather.regime,
            WeatherRegime::JiangnanRain
        );
        assert!(
            world.resource::<SimRes>().0.tick > tick_before,
            "weather override must be applied through SimWorld::step reducer"
        );
    }
}
