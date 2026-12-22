//! M108 Live Client Playtest Telemetry Recorder (`client_telemetry_v1`).
//!
//! Captures real interactive session telemetry during play via `--record-playtest <path>` or
//! live `[Shift+F12]` toggle, emitting deterministic `client_telemetry_v1` JSON strictly matching
//! `tools/record_human_playtest.py` and `tools/blind_playtest_harness.py --ingest-telemetry`:
//! - **Report-70 Anti-Spoofing / Zero-Greenwashing Invariant**: Raw client telemetry ALWAYS emits
//!   `participant_kind: "synthetic_harness_dryrun"` — the client NEVER self-certifies as
//!   `independent_human`. Promotion to `independent_human` occurs exclusively via the external
//!   human intake pipeline (`tools/record_human_playtest.py`) with explicit blind attestations.
//! - **Strict `E:`-Only Disk Safety**: Every output path is validated through
//!   `jianghu_core::validate_persistence_path` plus explicit rejection of `C:`, `D:`, extended
//!   `\\?\` / `\\.\` prefixes, non-`E:` drives, and `..` traversal.

use std::{
    path::{Path, PathBuf},
    process::Command,
    time::Instant,
};

use bevy::prelude::*;
use jianghu_core::{UiLocale, locale_to_str, validate_persistence_path};
use jianghu_world::WorldRegionId;
use serde::{Deserialize, Serialize};

use crate::{
    SimRes, options_menu::UserOptionsState, world_map::WorldMapState, world_render::CameraMode,
};

/// Exact schema version for `client_telemetry_v1`.
pub const CLIENT_TELEMETRY_SCHEMA_VERSION: u32 = 1;

/// Exact format identifier matching `tools/blind_playtest_harness.py`.
pub const CLIENT_TELEMETRY_FORMAT: &str = "client_telemetry_v1";

/// Mandatory participant kind emitted by the client binary (NEVER `"independent_human"`!).
pub const CLIENT_PARTICIPANT_KIND: &str = "synthetic_harness_dryrun";

/// Fallback 12-char commit hash when git metadata is unavailable.
pub const FALLBACK_BUILD_COMMIT: &str = "000000000000";

/// Default `E:`-local telemetry output path when toggled live via `[Shift+F12]`.
pub const DEFAULT_PLAYTEST_TELEMETRY_PATH: &str = r"E:\tmp\jianghu\playtest_telemetry.json";

/// Maximum bounded frame-time sample reservoir size for percentile computation.
const MAX_FRAME_SAMPLES: usize = 8_192;

/// Periodic auto-flush interval in rendered frames (~3 s at 60 FPS).
const AUTO_FLUSH_INTERVAL_FRAMES: u64 = 180;

/// Single-frame hitch threshold in microseconds (50 ms) that records a throttled friction marker.
const FRAME_SPIKE_FRICTION_THRESHOLD_US: u64 = 50_000;

/// Frame-budget tail hitch threshold in microseconds (`33 ms`, exceeding a 30 FPS frame budget; `ADV-03`).
pub const FRAME_HITCH_THRESHOLD_US: u64 = 33_000;

/// Maximum automatic + manual friction markers stored per telemetry trace.
const MAX_FRICTION_MARKERS: usize = 64;

/// Strictly validates a playtest telemetry output path:
/// - Runs `jianghu_core::validate_persistence_path`
/// - Rejects `C:`, `D:`, Windows extended/device prefixes (`\\?\`, `\\.\`, `//?/`, `//./`),
///   non-`E:` drives, relative paths, and `..` parent traversal segments.
pub fn validate_playtest_output_path(path: &Path) -> Result<(), String> {
    validate_persistence_path(path)?;
    let raw = path.to_string_lossy();
    let trimmed = raw.trim();
    if trimmed.starts_with(r"\\?\")
        || trimmed.starts_with(r"\\.\")
        || trimmed.starts_with("//?/")
        || trimmed.starts_with("//./")
    {
        return Err(format!(
            "refusing extended/device prefix in playtest telemetry path `{trimmed}`; use a direct E:\\ path"
        ));
    }
    let bytes = trimmed.as_bytes();
    let is_e_drive = bytes.len() >= 3
        && bytes[0].eq_ignore_ascii_case(&b'E')
        && bytes[1] == b':'
        && matches!(bytes[2], b'\\' | b'/');
    if !is_e_drive {
        return Err(format!(
            "playtest telemetry path `{trimmed}` must target a local E:\\ path"
        ));
    }
    if trimmed
        .split(['\\', '/'])
        .any(|component| component == "..")
    {
        return Err(format!(
            "parent traversal `..` disallowed in playtest telemetry path `{trimmed}`"
        ));
    }
    Ok(())
}

/// Maps `WorldRegionId` (`0..=30`) cleanly to canonical `1..=31` playtest region IDs.
#[inline]
pub const fn region_id_1_based(region: WorldRegionId) -> u8 {
    (region as u8) + 1
}

/// Maps live camera / atlas presentation mode to `client_telemetry_v1` `view_modes_used` tokens.
#[inline]
pub const fn view_mode_token(cam_mode: CameraMode, world_map_open: bool) -> &'static str {
    if world_map_open {
        "world_map_atlas"
    } else {
        match cam_mode {
            CameraMode::IsometricOrtho => "iso_play",
            CameraMode::ArchVizPerspective => "archviz_dev",
        }
    }
}

/// Resolves a valid `7..=40` lowercase hex commit hash from env or `git rev-parse`, with fallback.
pub fn resolve_build_commit(repo_root: &Path) -> String {
    if let Ok(env_commit) = std::env::var("JIANGHU_GIT_COMMIT")
        && is_valid_commit_hex(env_commit.trim())
    {
        return env_commit.trim().to_ascii_lowercase();
    }
    if let Ok(out) = Command::new("git")
        .args(["rev-parse", "--short=12", "HEAD"])
        .current_dir(repo_root)
        .output()
        && out.status.success()
        && let Ok(s) = String::from_utf8(out.stdout)
    {
        let trimmed = s.trim();
        if is_valid_commit_hex(trimmed) {
            return trimmed.to_ascii_lowercase();
        }
    }
    FALLBACK_BUILD_COMMIT.to_owned()
}

fn is_valid_commit_hex(s: &str) -> bool {
    (7..=40).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_hexdigit())
}

/// One timestamped friction event in `client_telemetry_v1`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FrictionMarker {
    pub timestamp_sec: u64,
    pub reason: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub region_id: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub view_mode: Option<String>,
}

/// Exact `client_telemetry_v1` JSON payload matching `tools/record_human_playtest.py` 1:1.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ClientTelemetryV1 {
    pub schema_version: u32,
    pub format: String,
    pub participant_kind: String,
    pub headless: bool,
    pub build_commit: String,
    pub duration_sec: u64,
    pub frame_count: u64,
    pub frame_time_p50_us: u64,
    pub frame_time_p95_us: u64,
    #[serde(default)]
    pub frame_time_p99_us: u32,
    #[serde(default)]
    pub hitch_count_gt_33ms: u32,
    #[serde(default)]
    pub hitch_gt_33ms_pct: f32,
    pub default_locale: String,
    pub regions_visited: Vec<u8>,
    pub view_modes_used: Vec<String>,
    pub options_opened_count: u32,
    pub world_map_opened_count: u32,
    pub combat_encounters: u32,
    pub friction_markers: Vec<FrictionMarker>,
}

/// Strictly validates a `ClientTelemetryV1` record against every #142 schema & anti-spoofing invariant.
pub fn validate_telemetry_record(rec: &ClientTelemetryV1) -> Result<(), String> {
    if rec.schema_version != CLIENT_TELEMETRY_SCHEMA_VERSION {
        return Err(format!(
            "invalid schema_version {} (expected {})",
            rec.schema_version, CLIENT_TELEMETRY_SCHEMA_VERSION
        ));
    }
    if rec.format != CLIENT_TELEMETRY_FORMAT {
        return Err(format!(
            "invalid format `{}` (expected `{}`)",
            rec.format, CLIENT_TELEMETRY_FORMAT
        ));
    }
    if rec.participant_kind != CLIENT_PARTICIPANT_KIND {
        return Err(format!(
            "forged participant_kind `{}`: raw client telemetry must emit `{}`",
            rec.participant_kind, CLIENT_PARTICIPANT_KIND
        ));
    }
    if !is_valid_commit_hex(&rec.build_commit) {
        return Err(format!("invalid build_commit `{}`", rec.build_commit));
    }
    if !(1..=14_400).contains(&rec.duration_sec) {
        return Err(format!(
            "duration_sec {} out of range 1..=14400",
            rec.duration_sec
        ));
    }
    if rec.frame_count == 0 {
        return Err("frame_count must be >= 1".to_owned());
    }
    if rec.frame_time_p50_us == 0 || rec.frame_time_p95_us == 0 {
        return Err("frame_time_p50_us and frame_time_p95_us must be > 0".to_owned());
    }
    if rec.frame_time_p50_us > rec.frame_time_p95_us {
        return Err(format!(
            "inverted frame percentiles: p50 ({}) > p95 ({})",
            rec.frame_time_p50_us, rec.frame_time_p95_us
        ));
    }
    if rec.frame_time_p99_us > 0 && u64::from(rec.frame_time_p99_us) < rec.frame_time_p95_us {
        return Err(format!(
            "inverted frame tail percentile: p99 ({}) < p95 ({})",
            rec.frame_time_p99_us, rec.frame_time_p95_us
        ));
    }
    if !rec.hitch_gt_33ms_pct.is_finite() || !(0.0..=100.0).contains(&rec.hitch_gt_33ms_pct) {
        return Err(format!(
            "invalid hitch_gt_33ms_pct `{}` (expected finite 0.0..=100.0)",
            rec.hitch_gt_33ms_pct
        ));
    }
    if u64::from(rec.hitch_count_gt_33ms) > rec.frame_count {
        return Err(format!(
            "hitch_count_gt_33ms ({}) exceeds frame_count ({})",
            rec.hitch_count_gt_33ms, rec.frame_count
        ));
    }
    if !matches!(rec.default_locale.as_str(), "zh" | "bilingual" | "en") {
        return Err(format!(
            "invalid default_locale `{}` (expected zh | bilingual | en)",
            rec.default_locale
        ));
    }
    if rec.regions_visited.is_empty() {
        return Err("regions_visited must not be empty".to_owned());
    }
    for &r in &rec.regions_visited {
        if !(1..=31).contains(&r) {
            return Err(format!("region_id {r} out of valid range 1..=31"));
        }
    }
    if rec.view_modes_used.is_empty() {
        return Err("view_modes_used must not be empty".to_owned());
    }
    for vm in &rec.view_modes_used {
        if !matches!(vm.as_str(), "iso_play" | "archviz_dev" | "world_map_atlas") {
            return Err(format!("unknown view_mode `{vm}`"));
        }
    }
    let mut prev_ts = 0u64;
    for marker in &rec.friction_markers {
        if marker.reason.trim().is_empty() {
            return Err("friction marker reason must not be empty".to_owned());
        }
        if marker.timestamp_sec > rec.duration_sec {
            return Err(format!(
                "friction timestamp {} exceeds duration_sec {}",
                marker.timestamp_sec, rec.duration_sec
            ));
        }
        if marker.timestamp_sec < prev_ts {
            return Err(format!(
                "non-monotonic friction timestamp {} < {}",
                marker.timestamp_sec, prev_ts
            ));
        }
        if let Some(r) = marker.region_id
            && !(1..=31).contains(&r)
        {
            return Err(format!("friction region_id {r} out of valid range 1..=31"));
        }
        if let Some(vm) = &marker.view_mode
            && !matches!(vm.as_str(), "iso_play" | "archviz_dev" | "world_map_atlas")
        {
            return Err(format!("unknown friction view_mode `{vm}`"));
        }
        prev_ts = marker.timestamp_sec;
    }
    Ok(())
}

/// Frame-budget tail telemetry computed deterministically from microsecond frame-time samples (`ADV-03`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FrameTailTelemetry {
    pub p50_us: u64,
    pub p95_us: u64,
    pub p99_us: u32,
    pub hitch_count_gt_33ms: u32,
    pub hitch_gt_33ms_pct: f32,
}

#[inline]
fn rounded_hitch_pct(hitches: u32, total_frames: u64) -> f32 {
    if total_frames == 0 {
        return 0.0;
    }
    let raw = (f64::from(hitches) * 100.0) / (total_frames as f64);
    ((raw * 1000.0).round() / 1000.0) as f32
}

/// Computes exact `(p50, p95, p99)` microsecond percentiles plus `> 33 ms` hitch count and rate.
pub fn compute_frame_tail_telemetry(samples: &[u64]) -> FrameTailTelemetry {
    if samples.is_empty() {
        return FrameTailTelemetry {
            p50_us: 16_667,
            p95_us: 16_667,
            p99_us: 16_667,
            hitch_count_gt_33ms: 0,
            hitch_gt_33ms_pct: 0.0,
        };
    }
    let mut sorted: Vec<u64> = samples.iter().map(|&us| us.max(1)).collect();
    sorted.sort_unstable();
    let n = sorted.len();
    let p50_idx = (n - 1) / 2;
    let p95_idx = ((n - 1) * 95) / 100;
    let p99_idx = ((n - 1) * 99).div_ceil(100).min(n - 1);
    let p50_us = sorted[p50_idx];
    let p95_us = sorted[p95_idx].max(p50_us);
    let p99_us = sorted[p99_idx].max(p95_us).min(u64::from(u32::MAX)) as u32;
    let hitch_count_gt_33ms = sorted
        .iter()
        .filter(|&&us| us > FRAME_HITCH_THRESHOLD_US)
        .count()
        .min(u32::MAX as usize) as u32;
    let hitch_gt_33ms_pct = rounded_hitch_pct(hitch_count_gt_33ms, n as u64);
    FrameTailTelemetry {
        p50_us,
        p95_us,
        p99_us,
        hitch_count_gt_33ms,
        hitch_gt_33ms_pct,
    }
}

/// Computes exact integer `(p50_us, p95_us)` percentiles from microsecond frame-time samples.
#[allow(dead_code)]
pub fn compute_frame_percentiles_us(samples: &[u64]) -> (u64, u64) {
    let tail = compute_frame_tail_telemetry(samples);
    (tail.p50_us, tail.p95_us)
}

/// Live Bevy resource recording playtest telemetry (`--record-playtest <path>` or `[Shift+F12]`).
#[derive(Resource, Debug)]
pub struct PlaytestRecorderState {
    pub active: bool,
    pub output_path: PathBuf,
    pub headless: bool,
    pub build_commit: String,
    pub default_locale: UiLocale,
    pub started_at: Option<Instant>,
    pub accumulated_elapsed_us: u64,
    pub frame_count: u64,
    total_hitch_count_gt_33ms: u32,
    frame_samples_us: Vec<u64>,
    pub regions_visited: Vec<u8>,
    pub view_modes_used: Vec<String>,
    pub options_opened_count: u32,
    pub world_map_opened_count: u32,
    pub combat_encounters: u32,
    pub friction_markers: Vec<FrictionMarker>,
    prev_options_open: bool,
    prev_world_map_open: bool,
    prev_in_combat: bool,
    last_spike_sec: Option<u64>,
    last_flushed_frame: u64,
    pub flushes_completed: u32,
    pub last_error: Option<String>,
}

impl PlaytestRecorderState {
    /// Initializes recorder state from CLI launch options with strict `E:`-only path enforcement.
    pub fn from_launch(
        repo_root: &Path,
        cli_output_path: Option<&Path>,
        headless: bool,
        default_locale: UiLocale,
    ) -> Self {
        let build_commit = resolve_build_commit(repo_root);
        let (active, output_path, last_error) = match cli_output_path {
            Some(p) => match validate_playtest_output_path(p) {
                Ok(()) => (true, p.to_path_buf(), None),
                Err(err) => {
                    eprintln!("[jianghu_playtest] refusing invalid --record-playtest path: {err}");
                    (
                        false,
                        PathBuf::from(DEFAULT_PLAYTEST_TELEMETRY_PATH),
                        Some(err),
                    )
                }
            },
            None => (false, PathBuf::from(DEFAULT_PLAYTEST_TELEMETRY_PATH), None),
        };
        Self {
            active,
            output_path,
            headless,
            build_commit,
            default_locale,
            started_at: active.then(Instant::now),
            accumulated_elapsed_us: 0,
            frame_count: 0,
            total_hitch_count_gt_33ms: 0,
            frame_samples_us: Vec::with_capacity(512),
            regions_visited: Vec::with_capacity(8),
            view_modes_used: Vec::with_capacity(3),
            options_opened_count: 0,
            world_map_opened_count: 0,
            combat_encounters: 0,
            friction_markers: Vec::new(),
            prev_options_open: false,
            prev_world_map_open: false,
            prev_in_combat: false,
            last_spike_sec: None,
            last_flushed_frame: 0,
            flushes_completed: 0,
            last_error,
        }
    }

    /// Starts or stops recording; flushing validated `client_telemetry_v1` JSON on stop.
    pub fn toggle_recording(&mut self) -> Result<bool, String> {
        if self.active {
            self.active = false;
            if self.frame_count > 0 {
                self.flush_to_disk()?;
            }
            Ok(false)
        } else {
            validate_playtest_output_path(&self.output_path)?;
            self.active = true;
            if self.started_at.is_none() {
                self.started_at = Some(Instant::now());
            }
            Ok(true)
        }
    }

    /// Records a single frame observation deterministically (also callable directly in unit tests).
    #[allow(clippy::too_many_arguments)]
    pub fn observe_frame(
        &mut self,
        delta_us: u64,
        region: WorldRegionId,
        cam_mode: CameraMode,
        options_open: bool,
        world_map_open: bool,
        in_combat: bool,
    ) {
        if !self.active {
            return;
        }
        let dt_us = delta_us.max(1);
        self.frame_count = self.frame_count.saturating_add(1);
        self.accumulated_elapsed_us = self.accumulated_elapsed_us.saturating_add(dt_us);
        if dt_us > FRAME_HITCH_THRESHOLD_US {
            self.total_hitch_count_gt_33ms = self.total_hitch_count_gt_33ms.saturating_add(1);
        }

        if self.frame_samples_us.len() < MAX_FRAME_SAMPLES {
            self.frame_samples_us.push(dt_us);
        } else {
            let slot = (self.frame_count as usize) % MAX_FRAME_SAMPLES;
            self.frame_samples_us[slot] = dt_us;
        }

        let rid = region_id_1_based(region);
        if !self.regions_visited.contains(&rid) {
            self.regions_visited.push(rid);
        }

        let base_mode = match cam_mode {
            CameraMode::IsometricOrtho => "iso_play",
            CameraMode::ArchVizPerspective => "archviz_dev",
        };
        if !self.view_modes_used.iter().any(|m| m == base_mode) {
            self.view_modes_used.push(base_mode.to_owned());
        }
        if world_map_open && !self.view_modes_used.iter().any(|m| m == "world_map_atlas") {
            self.view_modes_used.push("world_map_atlas".to_owned());
        }

        if options_open && !self.prev_options_open {
            self.options_opened_count = self.options_opened_count.saturating_add(1);
        }
        if world_map_open && !self.prev_world_map_open {
            self.world_map_opened_count = self.world_map_opened_count.saturating_add(1);
        }
        if in_combat && !self.prev_in_combat {
            self.combat_encounters = self.combat_encounters.saturating_add(1);
        }
        self.prev_options_open = options_open;
        self.prev_world_map_open = world_map_open;
        self.prev_in_combat = in_combat;

        if self.frame_count > 30 && dt_us > FRAME_SPIKE_FRICTION_THRESHOLD_US {
            let ts = self.current_elapsed_sec();
            let throttled = self
                .last_spike_sec
                .is_some_and(|prev| ts < prev.saturating_add(5));
            if !throttled {
                let vm = view_mode_token(cam_mode, world_map_open);
                self.push_friction_marker("frame_spike_gt_50ms", Some(rid), Some(vm));
                self.last_spike_sec = Some(ts);
            }
        }
    }

    /// Appends a monotonic friction marker with reason, optional region (`1..=31`) & view mode.
    pub fn push_friction_marker(
        &mut self,
        reason: &str,
        region_id: Option<u8>,
        view_mode: Option<&str>,
    ) {
        let trimmed = reason.trim();
        if trimmed.is_empty() || self.friction_markers.len() >= MAX_FRICTION_MARKERS {
            return;
        }
        let min_ts = self.friction_markers.last().map_or(0, |m| m.timestamp_sec);
        let ts = self.current_elapsed_sec().max(min_ts);
        self.friction_markers.push(FrictionMarker {
            timestamp_sec: ts,
            reason: trimmed.to_owned(),
            region_id: region_id.filter(|r| (1..=31).contains(r)),
            view_mode: view_mode.map(str::to_owned),
        });
    }

    #[inline]
    fn current_elapsed_sec(&self) -> u64 {
        let from_acc = self.accumulated_elapsed_us / 1_000_000;
        let from_wall = self.started_at.map_or(0, |t| t.elapsed().as_secs());
        from_acc.max(from_wall).min(14_400)
    }

    /// Builds a validated `ClientTelemetryV1` snapshot (never self-certifies `independent_human`).
    pub fn build_snapshot(&self) -> ClientTelemetryV1 {
        let tail = compute_frame_tail_telemetry(&self.frame_samples_us);
        let frame_count = self.frame_count.max(1);
        let hitch_count_gt_33ms = if self.frame_count > 0 {
            self.total_hitch_count_gt_33ms
        } else {
            tail.hitch_count_gt_33ms
        };
        let hitch_gt_33ms_pct = if self.frame_count > 0 {
            rounded_hitch_pct(self.total_hitch_count_gt_33ms, self.frame_count)
        } else {
            tail.hitch_gt_33ms_pct
        };
        let max_marker_ts = self.friction_markers.last().map_or(0, |m| m.timestamp_sec);
        let duration_sec = self
            .current_elapsed_sec()
            .max(max_marker_ts)
            .clamp(1, 14_400);
        let regions_visited = if self.regions_visited.is_empty() {
            vec![region_id_1_based(WorldRegionId::QingheTown)]
        } else {
            self.regions_visited.clone()
        };
        let view_modes_used = if self.view_modes_used.is_empty() {
            vec!["iso_play".to_owned()]
        } else {
            self.view_modes_used.clone()
        };
        ClientTelemetryV1 {
            schema_version: CLIENT_TELEMETRY_SCHEMA_VERSION,
            format: CLIENT_TELEMETRY_FORMAT.to_owned(),
            participant_kind: CLIENT_PARTICIPANT_KIND.to_owned(),
            headless: self.headless,
            build_commit: self.build_commit.clone(),
            duration_sec,
            frame_count,
            frame_time_p50_us: tail.p50_us,
            frame_time_p95_us: tail.p95_us,
            frame_time_p99_us: tail.p99_us,
            hitch_count_gt_33ms,
            hitch_gt_33ms_pct,
            default_locale: locale_to_str(self.default_locale).to_owned(),
            regions_visited,
            view_modes_used,
            options_opened_count: self.options_opened_count,
            world_map_opened_count: self.world_map_opened_count,
            combat_encounters: self.combat_encounters,
            friction_markers: self.friction_markers.clone(),
        }
    }

    /// Validates both the `E:`-only output path and telemetry invariants, then writes JSON to disk.
    pub fn flush_to_disk(&mut self) -> Result<ClientTelemetryV1, String> {
        validate_playtest_output_path(&self.output_path)?;
        let snapshot = self.build_snapshot();
        validate_telemetry_record(&snapshot)?;
        if let Some(parent) = self.output_path.parent()
            && !parent.as_os_str().is_empty()
        {
            std::fs::create_dir_all(parent).map_err(|err| {
                format!(
                    "failed creating telemetry dir `{}`: {err}",
                    parent.display()
                )
            })?;
        }
        let mut payload = serde_json::to_string_pretty(&snapshot)
            .map_err(|err| format!("failed serializing client_telemetry_v1: {err}"))?;
        payload.push('\n');
        std::fs::write(&self.output_path, payload).map_err(|err| {
            format!(
                "failed writing playtest telemetry `{}`: {err}",
                self.output_path.display()
            )
        })?;
        self.last_flushed_frame = self.frame_count;
        self.flushes_completed = self.flushes_completed.saturating_add(1);
        self.last_error = None;
        Ok(snapshot)
    }
}

impl Drop for PlaytestRecorderState {
    fn drop(&mut self) {
        if self.active && self.frame_count > self.last_flushed_frame {
            let _ = self.flush_to_disk();
        }
    }
}

/// Live Bevy `Update` system handling `[Shift+F12]` toggle, per-frame metric capture, and periodic flushes.
#[allow(clippy::too_many_arguments)]
pub fn sync_playtest_recorder(
    time: Res<Time>,
    keys: Option<Res<ButtonInput<KeyCode>>>,
    sim_res: Res<SimRes>,
    cam_mode: Res<CameraMode>,
    options_state: Option<Res<UserOptionsState>>,
    world_map: Option<Res<WorldMapState>>,
    mut recorder: ResMut<PlaytestRecorderState>,
) {
    if let Some(ref kb) = keys {
        let shift = kb.pressed(KeyCode::ShiftLeft) || kb.pressed(KeyCode::ShiftRight);
        if shift && crate::live_input::unmodified(kb) && kb.just_pressed(KeyCode::F12) {
            match recorder.toggle_recording() {
                Ok(true) => {
                    println!(
                        "[jianghu_playtest] Recording STARTED -> {}",
                        recorder.output_path.display()
                    );
                }
                Ok(false) => {
                    println!(
                        "[jianghu_playtest] Recording STOPPED & flushed ({} frames) -> {}",
                        recorder.frame_count,
                        recorder.output_path.display()
                    );
                }
                Err(err) => {
                    eprintln!("[jianghu_playtest] toggle/flush error: {err}");
                    recorder.last_error = Some(err);
                }
            }
        }
    }

    if !recorder.active {
        return;
    }

    let delta_us = (time.delta().as_micros() as u64).clamp(1, 5_000_000);
    let sim = &sim_res.0;
    let options_open = options_state.as_deref().is_some_and(|s| s.open);
    let world_map_open = world_map.as_deref().is_some_and(|m| m.open);
    let in_combat = sim.player.combo_hits > 0 || sim.nearest_awake_boss(18_500).is_some();

    recorder.observe_frame(
        delta_us,
        sim.active_region,
        *cam_mode,
        options_open,
        world_map_open,
        in_combat,
    );

    if recorder
        .frame_count
        .saturating_sub(recorder.last_flushed_frame)
        >= AUTO_FLUSH_INTERVAL_FRAMES
        && let Err(err) = recorder.flush_to_disk()
    {
        eprintln!("[jianghu_playtest] periodic flush failed: {err}");
        recorder.last_error = Some(err);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use jianghu_core::ContentRegistry;
    use jianghu_sim::SimWorld;

    fn repo_root_from_manifest() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("..")
            .join("..")
    }

    #[test]
    fn default_locale_is_zh_and_emitted_json_matches_client_telemetry_v1_schema() {
        let out_path = PathBuf::from(format!(
            r"E:\tmp\jianghu\test_client_telemetry_v1_{}.json",
            std::process::id()
        ));
        let _ = std::fs::remove_file(&out_path);

        let repo = repo_root_from_manifest();
        let mut rec =
            PlaytestRecorderState::from_launch(&repo, Some(&out_path), false, UiLocale::default());
        assert!(rec.active);
        assert_eq!(rec.default_locale, UiLocale::Zh);

        // Simulate interactive gameplay across 2 regions, ISO + ArchViz + Map + Options + Combat
        rec.observe_frame(
            16_667,
            WorldRegionId::QingheTown,
            CameraMode::IsometricOrtho,
            false,
            false,
            false,
        );
        rec.observe_frame(
            18_200,
            WorldRegionId::QingheTown,
            CameraMode::IsometricOrtho,
            true,
            false,
            false,
        );
        rec.observe_frame(
            15_900,
            WorldRegionId::QingheTown,
            CameraMode::ArchVizPerspective,
            false,
            true,
            false,
        );
        rec.observe_frame(
            24_500,
            WorldRegionId::LinanWestLake,
            CameraMode::IsometricOrtho,
            true,
            false,
            true,
        );
        rec.push_friction_marker(
            "camera_zoom_hint_checked",
            Some(region_id_1_based(WorldRegionId::LinanWestLake)),
            Some("iso_play"),
        );

        let snap = rec.flush_to_disk().expect("flush telemetry to E:");
        validate_telemetry_record(&snap).expect("snapshot must satisfy all v1 invariants");

        let raw = std::fs::read_to_string(&out_path).expect("read written telemetry JSON");
        let v: serde_json::Value =
            serde_json::from_str(&raw).expect("telemetry must be valid JSON");

        assert_eq!(v["schema_version"].as_u64(), Some(1));
        assert_eq!(v["format"].as_str(), Some("client_telemetry_v1"));
        assert_eq!(
            v["participant_kind"].as_str(),
            Some("synthetic_harness_dryrun"),
            "client MUST NEVER self-certify as independent_human"
        );
        assert_eq!(v["headless"].as_bool(), Some(false));
        assert_eq!(v["default_locale"].as_str(), Some("zh"));
        assert_eq!(v["frame_count"].as_u64(), Some(4));
        assert!(v["duration_sec"].as_u64().unwrap_or(0) >= 1);
        let p50 = v["frame_time_p50_us"].as_u64().unwrap();
        let p95 = v["frame_time_p95_us"].as_u64().unwrap();
        assert!(p50 > 0 && p50 <= p95);
        assert_eq!(v["options_opened_count"].as_u64(), Some(2));
        assert_eq!(v["world_map_opened_count"].as_u64(), Some(1));
        assert_eq!(v["combat_encounters"].as_u64(), Some(1));

        let regions: Vec<u64> = v["regions_visited"]
            .as_array()
            .unwrap()
            .iter()
            .map(|x| x.as_u64().unwrap())
            .collect();
        assert_eq!(
            regions,
            vec![
                u64::from(region_id_1_based(WorldRegionId::QingheTown)),
                u64::from(region_id_1_based(WorldRegionId::LinanWestLake))
            ]
        );
        let modes: Vec<&str> = v["view_modes_used"]
            .as_array()
            .unwrap()
            .iter()
            .map(|x| x.as_str().unwrap())
            .collect();
        assert_eq!(modes, vec!["iso_play", "archviz_dev", "world_map_atlas"]);
        assert_eq!(v["friction_markers"].as_array().unwrap().len(), 1);
        assert_eq!(
            v["friction_markers"][0]["reason"].as_str(),
            Some("camera_zoom_hint_checked")
        );

        let _ = std::fs::remove_file(&out_path);
    }

    #[test]
    fn negative_control_path_guard_blocks_c_d_and_extended_prefix_paths() {
        assert!(validate_playtest_output_path(Path::new(DEFAULT_PLAYTEST_TELEMETRY_PATH)).is_ok());
        assert!(validate_playtest_output_path(Path::new(r"E:\tmp\jianghu\session.json")).is_ok());
        assert!(validate_playtest_output_path(Path::new("e:/tmp/jianghu/session.json")).is_ok());

        for forbidden in [
            r"C:\tmp\telemetry.json",
            r"c:\Users\yp\telemetry.json",
            r"D:\telemetry.json",
            r"\\?\E:\tmp\jianghu\telemetry.json",
            r"\\?\C:\tmp\telemetry.json",
            r"\\.\E:\tmp\jianghu\telemetry.json",
            "//?/E:/tmp/jianghu/telemetry.json",
            r"H:\tmp\telemetry.json",
            r"E:\tmp\..\Windows\telemetry.json",
            "relative/telemetry.json",
            "",
        ] {
            assert!(
                validate_playtest_output_path(Path::new(forbidden)).is_err(),
                "forbidden telemetry path must be rejected: {forbidden}"
            );
        }
    }

    #[test]
    fn negative_control_rejects_forged_independent_human_and_inverted_percentiles() {
        let repo = repo_root_from_manifest();
        let mut rec = PlaytestRecorderState::from_launch(&repo, None, false, UiLocale::Zh);
        rec.active = true;
        rec.observe_frame(
            16_000,
            WorldRegionId::QingheTown,
            CameraMode::IsometricOrtho,
            false,
            false,
            false,
        );
        let valid = rec.build_snapshot();
        assert!(validate_telemetry_record(&valid).is_ok());

        // 1. Forged independent_human participant_kind strictly rejected
        let mut forged = valid.clone();
        forged.participant_kind = "independent_human".to_owned();
        assert!(validate_telemetry_record(&forged).is_err());

        // 2. Inverted frame-time percentiles (p50 > p95) strictly rejected
        let mut inverted = valid.clone();
        inverted.frame_time_p50_us = 25_000;
        inverted.frame_time_p95_us = 12_000;
        assert!(validate_telemetry_record(&inverted).is_err());

        // 3. Out-of-range region IDs (0 or 32) strictly rejected
        let mut bad_region = valid.clone();
        bad_region.regions_visited = vec![0];
        assert!(validate_telemetry_record(&bad_region).is_err());
        bad_region.regions_visited = vec![32];
        assert!(validate_telemetry_record(&bad_region).is_err());

        // 4. Non-monotonic friction timestamps strictly rejected
        let mut non_mono = valid.clone();
        non_mono.duration_sec = 20;
        non_mono.friction_markers = vec![
            FrictionMarker {
                timestamp_sec: 10,
                reason: "first".to_owned(),
                region_id: Some(1),
                view_mode: Some("iso_play".to_owned()),
            },
            FrictionMarker {
                timestamp_sec: 5,
                reason: "out_of_order".to_owned(),
                region_id: Some(1),
                view_mode: Some("iso_play".to_owned()),
            },
        ];
        assert!(validate_telemetry_record(&non_mono).is_err());
    }

    #[test]
    fn shift_f12_toggle_records_and_flushes_in_headless_world() {
        let out_path = PathBuf::from(format!(
            r"E:\tmp\jianghu\test_shift_f12_telemetry_{}.json",
            std::process::id()
        ));
        let _ = std::fs::remove_file(&out_path);

        let repo = repo_root_from_manifest();
        let mut rec = PlaytestRecorderState::from_launch(&repo, None, false, UiLocale::default());
        rec.output_path = out_path.clone();
        assert!(!rec.active);

        let mut world = World::new();
        let mut time = Time::<()>::default();
        time.advance_by(std::time::Duration::from_millis(16));
        world.insert_resource(time);
        let mut kb = ButtonInput::<KeyCode>::default();
        kb.press(KeyCode::ShiftLeft);
        kb.press(KeyCode::F12);
        world.insert_resource(kb);
        world.insert_resource(SimRes(SimWorld::new(
            42,
            512,
            96,
            &ContentRegistry::default(),
        )));
        world.insert_resource(CameraMode::IsometricOrtho);
        world.insert_resource(rec);

        // Press [Shift+F12] -> starts recording & records frame 1
        world
            .run_system_cached(sync_playtest_recorder)
            .expect("start recording via Shift+F12");
        assert!(world.resource::<PlaytestRecorderState>().active);
        assert_eq!(world.resource::<PlaytestRecorderState>().frame_count, 1);

        // Release and press [Shift+F12] again -> stops & flushes JSON to E:
        world
            .resource_mut::<ButtonInput<KeyCode>>()
            .clear_just_pressed(KeyCode::F12);
        world
            .resource_mut::<ButtonInput<KeyCode>>()
            .release(KeyCode::F12);
        world
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::F12);
        world
            .run_system_cached(sync_playtest_recorder)
            .expect("stop recording via Shift+F12");

        let state = world.resource::<PlaytestRecorderState>();
        assert!(!state.active);
        assert_eq!(state.flushes_completed, 1);
        assert!(out_path.is_file());

        let _ = std::fs::remove_file(&out_path);
    }

    #[test]
    fn adv03_smooth_60hz_and_synthetic_42ms_hitch_traces_report_exact_p99_and_hitch_pct() {
        let repo = repo_root_from_manifest();

        // 1. Smooth 60 Hz trace (100 frames at 16_667 us): p99 == 16_667, hitches == 0, pct == 0.0
        let mut smooth = PlaytestRecorderState::from_launch(&repo, None, false, UiLocale::Zh);
        smooth.active = true;
        for _ in 0..100 {
            smooth.observe_frame(
                16_667,
                WorldRegionId::QingheTown,
                CameraMode::IsometricOrtho,
                false,
                false,
                false,
            );
        }
        let smooth_snap = smooth.build_snapshot();
        validate_telemetry_record(&smooth_snap).expect("smooth trace must validate");
        assert_eq!(smooth_snap.frame_time_p50_us, 16_667);
        assert_eq!(smooth_snap.frame_time_p95_us, 16_667);
        assert_eq!(smooth_snap.frame_time_p99_us, 16_667);
        assert_eq!(smooth_snap.hitch_count_gt_33ms, 0);
        assert_eq!(smooth_snap.hitch_gt_33ms_pct, 0.0);

        // 2. Synthetic hitch trace (98 smooth 60 Hz frames + 2 x 42 ms hitches = 100 frames)
        let mut hitchy = PlaytestRecorderState::from_launch(&repo, None, false, UiLocale::Zh);
        hitchy.active = true;
        for i in 0..100 {
            let dt = if i == 35 || i == 77 { 42_000 } else { 16_667 };
            hitchy.observe_frame(
                dt,
                WorldRegionId::QingheTown,
                CameraMode::IsometricOrtho,
                false,
                false,
                false,
            );
        }
        let hitch_snap = hitchy.build_snapshot();
        validate_telemetry_record(&hitch_snap).expect("synthetic hitch trace must validate");
        assert_eq!(hitch_snap.frame_time_p50_us, 16_667);
        assert_eq!(hitch_snap.frame_time_p95_us, 16_667);
        assert_eq!(hitch_snap.frame_time_p99_us, 42_000);
        assert_eq!(hitch_snap.hitch_count_gt_33ms, 2);
        assert!((hitch_snap.hitch_gt_33ms_pct - 2.0).abs() < 1e-4);

        // Verify JSON export contains exact new keys
        let json_str = serde_json::to_string(&hitch_snap).expect("serialize hitch telemetry");
        let val: serde_json::Value = serde_json::from_str(&json_str).expect("parse JSON");
        assert_eq!(val["frame_time_p99_us"].as_u64(), Some(42_000));
        assert_eq!(val["hitch_count_gt_33ms"].as_u64(), Some(2));
        assert!((val["hitch_gt_33ms_pct"].as_f64().unwrap() - 2.0).abs() < 1e-4);

        // 3. Backward-compatibility: legacy v1 JSON lacking the 3 new fields deserializes cleanly!
        let legacy_json = r#"{
            "schema_version": 1,
            "format": "client_telemetry_v1",
            "participant_kind": "synthetic_harness_dryrun",
            "headless": false,
            "build_commit": "0123456789ab",
            "duration_sec": 60,
            "frame_count": 3600,
            "frame_time_p50_us": 16667,
            "frame_time_p95_us": 19500,
            "default_locale": "zh",
            "regions_visited": [1],
            "view_modes_used": ["iso_play"],
            "options_opened_count": 0,
            "world_map_opened_count": 0,
            "combat_encounters": 0,
            "friction_markers": []
        }"#;
        let legacy: ClientTelemetryV1 = serde_json::from_str(legacy_json)
            .expect("legacy v1 JSON must deserialize via #[serde(default)]");
        assert_eq!(legacy.frame_time_p99_us, 0);
        assert_eq!(legacy.hitch_count_gt_33ms, 0);
        assert_eq!(legacy.hitch_gt_33ms_pct, 0.0);
        validate_telemetry_record(&legacy).expect("legacy v1 telemetry record must still validate");

        // 4. Negative control: inverted p99 < p95 must be rejected
        let mut bad_p99 = hitch_snap.clone();
        bad_p99.frame_time_p99_us = 12_000;
        assert!(validate_telemetry_record(&bad_p99).is_err());
    }
}
