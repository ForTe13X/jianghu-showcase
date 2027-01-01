//! Shared frame-accurate native offscreen GPU readback + FFmpeg H.264/AAC capture crate.
//!
//! Strictly decoupled from `jianghu_sim` so both `jianghu_client` and fast-compile
//! `jianghu_poc` share the exact same RTX 4090 3-slot ping-pong offscreen capture,
//! `--qa-probe-fast` selective GPU probing, pre-visibility camera activation, adapter
//! verification, animation-clock synchronization, readiness gate, host-load telemetry,
//! AVX2 `RGBA8 -> RGB24` packing, 2-pass `-9.0 dBFS` broadcast audio normalization, and
//! atomic FFmpeg mux pipeline.

pub mod encoder;
#[cfg(test)]
mod tests;
mod timing;

use bevy::{
    anti_alias::taa::TemporalAntiAliasing,
    camera::RenderTarget,
    ecs::query::QueryFilter,
    prelude::*,
    render::{
        ExtractSchedule, MainWorld, RenderApp,
        render_resource::{CachedPipelineState, PipelineCache, TextureFormat, TextureUsages},
        renderer::RenderDevice,
    },
    shader::ShaderCacheError,
};
use encoder::Encoder;
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
    time::{Duration, Instant},
};
use timing::{Hold, SubmissionClock};

pub use encoder::{discover_dxc_cached, pack_rgba8_to_rgb24, pack_rgba8_to_rgb24_scalar};

/// Target broadcast stereo peak ceiling (`-9.0 dBFS` = `10^(-9/20) ≈ 0.35481339`, `LWR-09`).
pub const BROADCAST_TARGET_PEAK_DBFS: f32 = -9.0;
pub const BROADCAST_TARGET_PEAK_LINEAR: f32 = 0.354_813_4;

/// Two-pass broadcast stereo audio normalization telemetry (`LWR-09`, `0`-clip gate).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BroadcastAudioStats {
    pub raw_peak_linear: f32,
    pub normalized_peak_linear: f32,
    pub normalized_peak_dbfs: f32,
    pub clipped_samples: usize,
}

/// Enforces 2-pass `-9.0 dBFS` peak / `0`-clip broadcast stereo audio normalization (`LWR-09`).
///
/// - Pass 1 sanitizes non-finite values to `0.0` and measures true raw stereo peak.
/// - Pass 2 scales smoothly to `<= -9.0 dBFS` (capping upward gain at `+18 dB` so near-silence
///   is never amplified into noise) and verifies zero clipped samples (`clipped_samples == 0`).
pub fn normalize_broadcast_2pass_neg9_dbfs(l: &mut [f32], r: &mut [f32]) -> BroadcastAudioStats {
    let mut raw_peak = 0.0_f32;
    for (sl, sr) in l.iter_mut().zip(r.iter_mut()) {
        if !sl.is_finite() {
            *sl = 0.0;
        }
        if !sr.is_finite() {
            *sr = 0.0;
        }
        raw_peak = raw_peak.max(sl.abs()).max(sr.abs());
    }
    let scale = if raw_peak > 1e-5 {
        (BROADCAST_TARGET_PEAK_LINEAR / raw_peak).min(8.0)
    } else {
        1.0
    };
    let mut norm_peak = 0.0_f32;
    let mut clipped = 0usize;
    for (sl_slot, sr_slot) in l.iter_mut().zip(r.iter_mut()) {
        let sl = *sl_slot * scale;
        let sr = *sr_slot * scale;
        if sl.abs() > 1.0 || sr.abs() > 1.0 {
            clipped += 1;
        }
        let cl = sl.clamp(-BROADCAST_TARGET_PEAK_LINEAR, BROADCAST_TARGET_PEAK_LINEAR);
        let cr = sr.clamp(-BROADCAST_TARGET_PEAK_LINEAR, BROADCAST_TARGET_PEAK_LINEAR);
        *sl_slot = cl;
        *sr_slot = cr;
        norm_peak = norm_peak.max(cl.abs()).max(cr.abs());
    }
    let dbfs = if norm_peak > 1e-6 {
        20.0 * norm_peak.log10()
    } else {
        -120.0
    };
    BroadcastAudioStats {
        raw_peak_linear: raw_peak,
        normalized_peak_linear: norm_peak,
        normalized_peak_dbfs: dbfs,
        clipped_samples: clipped,
    }
}

pub const CAPTURE_WIDTH: u32 = 1920;
pub const CAPTURE_HEIGHT: u32 = 1080;
/// Wave-13 (W13-4): 3-slot ping-pong render target ring buffer eliminates the `3x` serial
/// GPU readback stall on offscreen captures (1 GPU render per MP4 frame with unbroken
/// `frame_count` TAA ping-pong parity and zero duplicate zero-motion hold frames).
pub const CAPTURE_RING_SLOTS: usize = 3;
/// Wave-13 (W13-4): Number of consecutive GPU-active TAA settle frames rendered before every
/// keyframe and `qa/burst_*` triple in `--qa-probe-fast` mode.
pub const FAST_PROBE_TAA_SETTLE_FRAMES: u32 = 6;
pub const READY_LIMIT: Duration = Duration::from_secs(90);
pub const READBACK_LIMIT: Duration = Duration::from_secs(120);
pub const LENS_SAMPLES: u8 = 8;

/// Trait implemented by client/POC deterministic 48 kHz stereo WAV synthesizers.
pub trait AudioCaptureSink: Send + Sync + 'static {
    /// Called for probes as well as movies. The standalone POC has no event recorder.
    fn write_cues(&self, _path: &Path, _frames: u32, _fps: u32) -> Result<(), String> {
        Ok(())
    }

    fn write_wav(&self, path: &Path, duration_secs: f32) -> Result<usize, String>;
}

/// Shared deterministic presentation delta resource for `sync_animation_time`.
#[derive(Resource, Default, Clone, Copy, Debug)]
pub struct CaptureStepDelta {
    pub seconds: f32,
}

/// Advances the Bevy presentation `Time` strictly by `step_seconds` (never wall clock),
/// holding animated poses frozen while an offscreen GPU readback is in flight.
pub fn sync_animation_time_secs(step_seconds: f32, sample_time: &mut Time, time: &mut Time) {
    sample_time.advance_by(Duration::from_secs_f32(step_seconds));
    *time = *sample_time;
}

/// Ready-to-use `PostUpdate` system (`.before(bevy::app::AnimationSystems)`) backed by
/// [`CaptureStepDelta`].
pub fn sync_animation_time(
    step: Res<CaptureStepDelta>,
    mut sample_time: Local<Time>,
    mut time: ResMut<Time>,
) {
    sync_animation_time_secs(step.seconds, &mut sample_time, &mut time);
}

/// `WGPU_ADAPTER_NAME` is only a preference in Bevy. Offscreen review must not
/// quietly move a capture to a fallback GPU or software adapter.
pub fn verify_adapter(actual: &str, requested: Option<&str>) -> Result<(), String> {
    if let Some(name) = requested.map(str::trim).filter(|name| !name.is_empty())
        && !actual.to_lowercase().contains(&name.to_lowercase())
    {
        return Err(format!("requested GPU {name}, got {actual}"));
    }
    Ok(())
}

/// Offscreen only. A change of lens opens its own deadline. The
/// global stopwatch continues to measure the cost of the whole take.
pub struct ReviewView {
    perspective: Option<bool>,
    remaining: u8,
    since: Instant,
}

impl ReviewView {
    pub fn new(now: Instant) -> Self {
        Self {
            perspective: None,
            remaining: LENS_SAMPLES,
            since: now,
        }
    }

    pub fn select(&mut self, perspective: bool, now: Instant) -> bool {
        if self
            .perspective
            .replace(perspective)
            .is_some_and(|old| old != perspective)
        {
            self.since = now;
            self.remaining = LENS_SAMPLES;
            return true;
        }
        false
    }

    pub fn accept(&mut self, detailed: bool, now: Instant) -> Result<bool, String> {
        if now.duration_since(self.since) >= READY_LIMIT {
            return Err("film view did not become ready after projection change".into());
        }
        self.remaining = if detailed {
            self.remaining.saturating_sub(1)
        } else {
            LENS_SAMPLES
        };
        Ok(self.remaining == 0)
    }
}

#[derive(Resource)]
pub struct OffscreenCapture<A: AudioCaptureSink> {
    pub target: Handle<Image>,
    width: u32,
    height: u32,
    pub fps: u32,
    total_frames: u32,
    pub captured_frames: u32,
    pub warmup_frames: u32,
    assets_loaded_logged: bool,
    probes: u32,
    pub scene_ready: bool,
    // The same scene can require different opaque, skinned and
    // atmospheric pipelines when a review changes projection.
    view: Option<ReviewView>,
    pub in_flight: Option<Instant>,
    pub finished: bool,
    pub pending_keyframe: Option<(String, u32)>,
    /// Optional burst QA PNG (`qa/burst_00/frame_0034.png`, etc.) saved alongside or
    /// independently of `pending_keyframe`, creating parent subdirs automatically in BOTH
    /// 3-slot MP4 capture and `--qa-probe-fast` modes.
    pub pending_burst_frame: Option<(String, u32)>,
    frames_dir: PathBuf,
    output_mp4: PathBuf,
    ffmpeg: PathBuf,
    started_at: Instant,
    pub audio: A,
    encoder: Option<Encoder>,
}

struct FrameExports {
    keyframe: Option<String>,
    burst_path: Option<PathBuf>,
    extra_burst_path: Option<PathBuf>,
}

/// A detailed background can pass the warm-up probe with an actor or
/// a compute pass missing. Bevy retries a missing shader or an unresolved
/// import. A translation or module error leaves a failed cache entry.
fn pipeline_failure(state: &CachedPipelineState) -> Option<&ShaderCacheError> {
    match state {
        CachedPipelineState::Err(
            error @ (ShaderCacheError::ProcessShaderError(_)
            | ShaderCacheError::CreateShaderModule(_)),
        ) => Some(error),
        _ => None,
    }
}

impl<A: AudioCaptureSink> OffscreenCapture<A> {
    /// Install after RenderPlugin only on an offscreen app. During
    /// extraction the main world owns the readbacks from the last pass.
    /// An error exit takes precedence even if that same pass also handed
    /// back its final image. Never publish that capture as a success.
    pub fn guard_pipelines(app: &mut App) {
        app.sub_app_mut(RenderApp).add_systems(
            ExtractSchedule,
            |cache: Res<PipelineCache>, mut main: ResMut<MainWorld>| {
                if let Some(error) = cache.pipelines().find_map(|p| pipeline_failure(&p.state)) {
                    Self::reject_render(&mut main, error);
                }
            },
        );
    }

    fn reject_render(world: &mut World, error: &ShaderCacheError) {
        let exit = if let Some(mut capture) = world.get_resource_mut::<Self>() {
            capture.abort(&error.to_string())
        } else {
            eprintln!("[capture] renderer failed to start: {error}");
            AppExit::error()
        };
        world.write_message(exit);
    }
    pub const LENS_SAMPLES: u8 = LENS_SAMPLES;

    #[allow(clippy::too_many_arguments)]
    pub fn start(
        images: &mut Assets<Image>,
        output_mp4: PathBuf,
        frames_dir: PathBuf,
        width: u32,
        height: u32,
        fps: u32,
        total_frames: u32,
        audio: A,
    ) -> Result<Self, String> {
        if total_frames == 0 || fps == 0 || output_mp4.file_name().is_none() {
            return Err("missing frames, frame rate or output filename".into());
        }
        let ffmpeg = encoder::executable()?;
        let width = (width.clamp(640, 3840) / 2) * 2;
        let height = (height.clamp(360, 2160) / 2) * 2;
        if let Some(parent) = output_mp4.parent() {
            fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
        }
        fs::create_dir_all(&frames_dir).map_err(|e| format!("{}: {e}", frames_dir.display()))?;
        let mut img = Image::new_target_texture(width, height, TextureFormat::Rgba8UnormSrgb, None);
        img.texture_descriptor.usage |= TextureUsages::COPY_SRC;
        Ok(Self {
            target: images.add(img),
            width,
            height,
            fps,
            total_frames,
            captured_frames: 0,
            warmup_frames: 36,
            assets_loaded_logged: false,
            probes: 0,
            scene_ready: false,
            view: None,
            in_flight: None,
            finished: false,
            pending_keyframe: None,
            pending_burst_frame: None,
            frames_dir,
            output_mp4,
            ffmpeg,
            started_at: Instant::now(),
            audio,
            encoder: None,
        })
    }

    /// Wave-13 (W13-4): Initializes offscreen `--qa-probe-fast` capture WITHOUT requiring FFmpeg
    /// or opening an MP4 encoder. Steps all `total_frames` bit-identically while activating the
    /// GPU strictly on the keyframe settle windows and `qa/burst_*` triples.
    #[allow(clippy::too_many_arguments)]
    pub fn start_fast_probe(
        images: &mut Assets<Image>,
        frames_dir: PathBuf,
        width: u32,
        height: u32,
        fps: u32,
        total_frames: u32,
        audio: A,
    ) -> Result<Self, String> {
        if total_frames == 0 || fps == 0 {
            return Err("missing frames or frame rate for --qa-probe-fast".into());
        }
        let width = (width.clamp(640, 3840) / 2) * 2;
        let height = (height.clamp(360, 2160) / 2) * 2;
        fs::create_dir_all(&frames_dir).map_err(|e| format!("{}: {e}", frames_dir.display()))?;
        let mut img = Image::new_target_texture(width, height, TextureFormat::Rgba8UnormSrgb, None);
        img.texture_descriptor.usage |= TextureUsages::COPY_SRC;
        Ok(Self {
            target: images.add(img),
            width,
            height,
            fps,
            total_frames,
            captured_frames: 0,
            warmup_frames: 36,
            assets_loaded_logged: false,
            probes: 0,
            scene_ready: false,
            view: None,
            in_flight: None,
            finished: false,
            pending_keyframe: None,
            pending_burst_frame: None,
            frames_dir,
            output_mp4: PathBuf::new(),
            ffmpeg: PathBuf::new(),
            started_at: Instant::now(),
            audio,
            encoder: None,
        })
    }

    #[allow(clippy::too_many_arguments)]
    pub fn new_for_test(
        width: u32,
        height: u32,
        fps: u32,
        total_frames: u32,
        frames_dir: PathBuf,
        output_mp4: PathBuf,
        ffmpeg: PathBuf,
        audio: A,
    ) -> Self {
        Self {
            target: Handle::default(),
            width,
            height,
            fps,
            total_frames,
            captured_frames: 0,
            warmup_frames: 0,
            assets_loaded_logged: true,
            probes: 0,
            scene_ready: true,
            view: None,
            in_flight: None,
            finished: false,
            pending_keyframe: None,
            pending_burst_frame: None,
            frames_dir,
            output_mp4,
            ffmpeg,
            started_at: Instant::now(),
            audio,
            encoder: None,
        }
    }

    pub fn width(&self) -> u32 {
        self.width
    }

    pub fn height(&self) -> u32 {
        self.height
    }

    pub fn frames_dir(&self) -> &Path {
        &self.frames_dir
    }

    pub fn has_encoder(&self) -> bool {
        self.encoder.is_some()
    }

    pub fn total_frames(&self) -> u32 {
        self.total_frames
    }

    pub fn has_review_view(&self) -> bool {
        self.view.is_some()
    }

    pub fn start_review_view(&mut self) {
        self.probes = 0;
        self.view = Some(ReviewView::new(Instant::now()));
    }

    pub fn waiting_for_view(&self) -> bool {
        self.view.as_ref().is_some_and(|v| v.remaining > 0)
    }

    pub fn observe_projection(&mut self, perspective: bool) {
        if let Some(view) = &mut self.view
            && view.select(perspective, Instant::now())
        {
            self.probes = 0;
            println!(
                "[capture] projection change at frame {}, perspective={perspective}",
                self.captured_frames
            );
        }
    }

    pub fn check_frame_deadlines(&self) -> Result<(), String> {
        check_deadlines(
            self.scene_ready,
            self.started_at.elapsed(),
            self.in_flight.map(|t| t.elapsed()),
        )
    }

    /// Drains initial GPU upload settle frames once critical assets have loaded.
    /// Returns `true` when ready to begin readback probing.
    pub fn drain_startup_warmup(&mut self) -> bool {
        let elapsed = self.started_at.elapsed();
        if !self.assets_loaded_logged {
            self.assets_loaded_logged = true;
            println!(
                "[capture] Assets loaded at {:.2}s, draining {} upload updates before the detail probe",
                elapsed.as_secs_f64(),
                self.warmup_frames
            );
        }
        if self.warmup_frames == 1 {
            println!("[capture] asset warmup complete");
        }
        if self.warmup_frames > 0 || elapsed < Duration::from_millis(1200) {
            self.warmup_frames = self.warmup_frames.saturating_sub(1);
            return false;
        }
        true
    }

    fn detail(&mut self, pixels: &[u8]) -> bool {
        self.probes += 1;
        let stats = FrameDetail::measure(pixels, self.width, self.height);
        if self.probes.is_power_of_two() {
            println!(
                "[capture] warmup {} view={} {stats:?} distributed={}",
                self.probes,
                if self.scene_ready { "film" } else { "startup" },
                stats.ready()
            );
        }
        stats.ready()
    }

    pub fn save_rgba_png(&self, path: &Path, data: &[u8]) -> Result<(), String> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("create dir {}: {e}", parent.display()))?;
        }
        image::save_buffer_with_format(
            path,
            data,
            self.width,
            self.height,
            image::ColorType::Rgba8,
            image::ImageFormat::Png,
        )
        .map_err(|e| format!("save keyframe {}: {e}", path.display()))
    }

    #[allow(clippy::too_many_arguments)]
    pub fn encode_and_advance_frame(
        &mut self,
        data: Option<Vec<u8>>,
        keyframe: Option<String>,
        burst_path: Option<PathBuf>,
        extra_burst_path: Option<PathBuf>,
        fast_probe: bool,
        finish_track: impl FnOnce(u32) -> Result<(), String>,
    ) -> Result<(), String> {
        if self.captured_frames >= self.total_frames {
            return Err("unexpected extra frame".into());
        }
        if let Some(ref rgba) = data {
            if let Some(filename) = keyframe {
                // Keyframes live directly in FramesDir. Only burst exports can create subdirectories.
                if Path::new(&filename).file_name() != Some(filename.as_ref()) {
                    return Err(format!("save keyframe {filename}: expected a filename"));
                }
                let path = self.frames_dir.join(filename);
                self.save_rgba_png(&path, rgba)?;
            }
            if let Some(bpath) = burst_path {
                self.save_rgba_png(&bpath, rgba)?;
            }
            if let Some(epath) = extra_burst_path {
                self.save_rgba_png(&epath, rgba)?;
            }
        }
        if !fast_probe {
            let pixels = data.ok_or("missing RGBA payload for MP4 frame")?;
            if self.encoder.is_none() {
                self.encoder = Some(Encoder::start(
                    &self.ffmpeg,
                    &self.output_mp4,
                    self.width,
                    self.height,
                    self.fps,
                )?);
            }
            self.encoder
                .as_mut()
                .ok_or("missing encoder")?
                .write(pixels)?;
        }
        self.captured_frames += 1;
        if self.captured_frames.is_multiple_of(150) && self.captured_frames < self.total_frames {
            println!(
                "[capture] {} {}/{} at {:.2}s",
                if fast_probe {
                    "Fast-probe stepped"
                } else {
                    "Encoded input"
                },
                self.captured_frames,
                self.total_frames,
                self.started_at.elapsed().as_secs_f64()
            );
        }
        if self.captured_frames == self.total_frames {
            finish_track(self.total_frames)?;
            self.audio.write_cues(
                &self.frames_dir.join("showcase_foley.json"),
                self.total_frames,
                self.fps,
            )?;
            if !fast_probe {
                let duration = self.total_frames as f32 / self.fps as f32;
                let wav = self.frames_dir.join("showcase_audio.wav");
                let cues = self.encoder.take().ok_or("missing encoder")?.finish(
                    self.total_frames,
                    &wav,
                    |path| self.audio.write_wav(path, duration),
                )?;
                println!(
                    "[capture] {} frames @ {} fps, AAC 48 kHz ({cues} cues), {:.2}s elapsed -> {}",
                    self.total_frames,
                    self.fps,
                    self.started_at.elapsed().as_secs_f64(),
                    self.output_mp4.display()
                );
            } else {
                println!(
                    "[capture] fast-probe completed {} frames in {:.2}s -> {}",
                    self.total_frames,
                    self.started_at.elapsed().as_secs_f64(),
                    self.frames_dir.display()
                );
            }
            self.finished = true;
        }
        Ok(())
    }

    pub fn abort(&mut self, error: &str) -> AppExit {
        self.finished = true;
        self.in_flight = None;
        self.encoder.take();
        eprintln!(
            "[capture] failed at frame {}: {error}",
            self.captured_frames
        );
        AppExit::error()
    }

    pub fn accept(
        &mut self,
        mut data: Vec<u8>,
        finish_track: impl FnOnce(u32) -> Result<(), String>,
    ) -> Result<(), String> {
        let sent = self.in_flight.take().ok_or("unsolicited GPU readback")?;
        check_deadlines(
            self.scene_ready,
            self.started_at.elapsed(),
            Some(sent.elapsed()),
        )?;
        let (w, h) = (self.width, self.height);
        unpad_rgba(&mut data, w, h)?;
        if !self.scene_ready {
            if self.detail(&data) {
                println!(
                    "[capture] Scene ready in {:.2}s",
                    self.started_at.elapsed().as_secs_f64()
                );
                self.scene_ready = true;
                self.started_at = Instant::now();
            }
            return Ok(());
        }
        if self.waiting_for_view() {
            let detailed = self.detail(&data);
            if !self
                .view
                .as_mut()
                .unwrap()
                .accept(detailed, Instant::now())?
            {
                return Ok(());
            }
            println!(
                "[capture] film view ready, releasing frame {}",
                self.captured_frames
            );
        }
        let exports = self.take_exports(self.captured_frames, None)?;
        self.encode_and_advance_frame(
            Some(data),
            exports.keyframe,
            exports.burst_path,
            exports.extra_burst_path,
            false,
            finish_track,
        )
    }

    fn take_exports(
        &mut self,
        frame: u32,
        planned_burst: Option<PathBuf>,
    ) -> Result<FrameExports, String> {
        let take = |pending: Option<(String, u32)>, label: &str| {
            pending
                .map(|(name, idx)| {
                    if idx != frame {
                        return Err(format!(
                            "stale {label} {name} for frame {idx} (expected {frame})"
                        ));
                    }
                    Ok(name)
                })
                .transpose()
        };
        let keyframe = take(self.pending_keyframe.take(), "keyframe")?;
        let burst = take(self.pending_burst_frame.take(), "burst frame")?;
        let mut exports = FrameExports {
            keyframe,
            burst_path: planned_burst,
            extra_burst_path: None,
        };
        if let Some(rel) = burst {
            if rel.is_empty()
                || !Path::new(&rel)
                    .components()
                    .all(|part| matches!(part, std::path::Component::Normal(_)))
            {
                return Err(format!("invalid burst path {rel}"));
            }
            let path = self.frames_dir.join(rel);
            // The director and a sparse QA window may both request the same frame.
            if exports.burst_path.is_none() {
                exports.burst_path = Some(path);
            } else if exports.burst_path.as_ref() != Some(&path) {
                exports.extra_burst_path = Some(path);
            }
        }
        Ok(exports)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct HostLoadSnapshot {
    pub host_cpu_pct: f32,
    pub concurrent_rustc_count: u32,
    pub host_contended: bool,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct SystemCpuTicks {
    pub idle: u64,
    pub total: u64,
}

#[cfg(windows)]
mod win32_host_probe {
    use super::SystemCpuTicks;

    #[repr(C)]
    #[derive(Clone, Copy, Default)]
    struct FileTime {
        low_date_time: u32,
        high_date_time: u32,
    }

    impl FileTime {
        fn as_u64(self) -> u64 {
            (u64::from(self.high_date_time) << 32) | u64::from(self.low_date_time)
        }
    }

    #[repr(C)]
    struct ProcessEntry32W {
        dw_size: u32,
        cnt_usage: u32,
        th32_process_id: u32,
        th32_default_heap_id: usize,
        th32_module_id: u32,
        cnt_threads: u32,
        th32_parent_process_id: u32,
        pc_pri_class_base: i32,
        dw_flags: u32,
        sz_exe_file: [u16; 260],
    }

    const TH32CS_SNAPPROCESS: u32 = 0x0000_0002;
    const INVALID_HANDLE_VALUE: isize = -1;

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetCurrentProcess() -> isize;
        fn GetProcessAffinityMask(process: isize, allowed: *mut usize, system: *mut usize) -> i32;
        fn GetSystemTimes(idle: *mut FileTime, kernel: *mut FileTime, user: *mut FileTime) -> i32;
        fn CreateToolhelp32Snapshot(dw_flags: u32, th32_process_id: u32) -> isize;
        fn Process32FirstW(h_snapshot: isize, lppe: *mut ProcessEntry32W) -> i32;
        fn Process32NextW(h_snapshot: isize, lppe: *mut ProcessEntry32W) -> i32;
        fn CloseHandle(h_object: isize) -> i32;
    }

    pub(super) fn affinity() -> Option<usize> {
        let mut process = 0;
        let mut system = 0;
        // SAFETY: The current-process pseudo-handle needs no release.
        // Both outputs are distinct, writable DWORD_PTR values.
        let ok = unsafe { GetProcessAffinityMask(GetCurrentProcess(), &mut process, &mut system) };
        // Windows can return zero masks for a multi-group process.
        (ok != 0 && process != 0).then_some(process.count_ones() as usize)
    }

    pub(super) fn sample_cpu_ticks() -> SystemCpuTicks {
        let mut idle = FileTime::default();
        let mut kernel = FileTime::default();
        let mut user = FileTime::default();
        // SAFETY: All three pointers reference valid stack-allocated `FileTime` structs.
        let ok = unsafe { GetSystemTimes(&mut idle, &mut kernel, &mut user) };
        if ok == 0 {
            return SystemCpuTicks::default();
        }
        SystemCpuTicks {
            idle: idle.as_u64(),
            total: kernel.as_u64().saturating_add(user.as_u64()),
        }
    }

    pub(super) fn count_concurrent_rustc() -> u32 {
        // SAFETY: Read-only Win32 process snapshot handle closed before returning.
        let snap = unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) };
        if snap == INVALID_HANDLE_VALUE || snap == 0 {
            return 0;
        }
        let mut entry = ProcessEntry32W {
            dw_size: std::mem::size_of::<ProcessEntry32W>() as u32,
            cnt_usage: 0,
            th32_process_id: 0,
            th32_default_heap_id: 0,
            th32_module_id: 0,
            cnt_threads: 0,
            th32_parent_process_id: 0,
            pc_pri_class_base: 0,
            dw_flags: 0,
            sz_exe_file: [0u16; 260],
        };
        let mut count = 0u32;
        // SAFETY: `entry.dw_size` matches `sizeof(PROCESSENTRY32W)` and `snap` is valid.
        let mut has = unsafe { Process32FirstW(snap, &mut entry) } != 0;
        while has {
            let nul = entry
                .sz_exe_file
                .iter()
                .position(|&c| c == 0)
                .unwrap_or(entry.sz_exe_file.len());
            let exe = String::from_utf16_lossy(&entry.sz_exe_file[..nul]).to_ascii_lowercase();
            if exe == "rustc.exe" || exe == "rustc" {
                count = count.saturating_add(1);
            }
            // SAFETY: `snap` and `entry` remain valid throughout enumeration.
            has = unsafe { Process32NextW(snap, &mut entry) } != 0;
        }
        // SAFETY: Closing the snapshot handle returned by `CreateToolhelp32Snapshot`.
        unsafe {
            CloseHandle(snap);
        }
        count
    }
}

/// Number of logical processors in the current Windows process mask,
/// where the OS supplies a single usable mask. A startup observation only.
pub fn process_affinity_count() -> Option<usize> {
    #[cfg(windows)]
    {
        win32_host_probe::affinity()
    }
    #[cfg(not(windows))]
    {
        None
    }
}

fn sample_cpu_ticks() -> SystemCpuTicks {
    #[cfg(windows)]
    {
        win32_host_probe::sample_cpu_ticks()
    }
    #[cfg(not(windows))]
    {
        SystemCpuTicks::default()
    }
}

fn count_concurrent_rustc() -> u32 {
    #[cfg(windows)]
    {
        win32_host_probe::count_concurrent_rustc()
    }
    #[cfg(not(windows))]
    {
        0
    }
}

pub fn compute_host_load_window(
    start: SystemCpuTicks,
    start_rustc: u32,
    end: SystemCpuTicks,
    end_rustc: u32,
) -> HostLoadSnapshot {
    let d_total = end.total.saturating_sub(start.total);
    let d_idle = end.idle.saturating_sub(start.idle);
    let cpu_pct = if d_total > 0 {
        let busy = d_total.saturating_sub(d_idle);
        ((busy as f64 / d_total as f64) * 100.0).clamp(0.0, 100.0) as f32
    } else {
        0.0
    };
    let rustc = start_rustc.max(end_rustc);
    let host_contended = cpu_pct >= 55.0 || rustc >= 2;
    HostLoadSnapshot {
        host_cpu_pct: (cpu_pct * 10.0).round() * 0.1,
        concurrent_rustc_count: rustc,
        host_contended,
    }
}

fn is_capture_stage(path: &Path) -> bool {
    path.file_name()
        .and_then(|n| n.to_str())
        .is_some_and(|s| s.starts_with(".jianghu-run-"))
}

/// Resolves the stable suite directory used by QA windows and direct captures.
/// Managed recordings keep telemetry inside the private stage until publication.
#[must_use]
pub fn resolve_suite_root(frames_dir: &Path) -> PathBuf {
    let mut cur = frames_dir;
    if is_capture_stage(cur)
        && let Some(parent) = cur.parent()
    {
        cur = parent;
    }
    let is_frames_subdir = cur
        .file_name()
        .and_then(|n| n.to_str())
        .is_some_and(|s| s.to_ascii_lowercase().starts_with("frames"));
    if is_frames_subdir && let Some(parent) = cur.parent() {
        parent.to_path_buf()
    } else {
        cur.to_path_buf()
    }
}

/// Per-frame GPU action selected by `--qa-probe-fast`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FastProbeAction {
    /// Step simulation + log `track_log.jsonl`, pause `Camera::is_active = false` (0 GPU cost).
    SkipGpu,
    /// Render GPU frame (`Camera::is_active = true`) to converge TAA, no GPU readback stall.
    RenderSettleOnly,
    /// Render GPU frame + submit `ReadbackOnce` to emit keyframe and/or `qa/burst_*` PNG.
    RenderAndReadback { burst_path: Option<PathBuf> },
}

/// Deterministic GPU-activation schedule for `--qa-probe-fast`:
/// activates the camera strictly on `[f - 6..=f]` TAA settle windows around every keyframe and
/// 3 consecutive `qa/burst_{start,mid,end}_seg` triples (`~135` GPU renders vs `5,460`).
#[derive(Clone, Debug)]
pub struct FastProbePlan {
    render_mask: Vec<bool>,
    readback_mask: Vec<bool>,
    burst_paths: BTreeMap<u32, PathBuf>,
    burst_triples: Vec<(String, u32)>,
}

impl FastProbePlan {
    pub fn build(total_frames: u32, keyframe_indices: &[u32], frames_dir: &Path) -> Self {
        let n = total_frames as usize;
        let mut render_mask = vec![false; n];
        let mut readback_mask = vec![false; n];
        let mut burst_paths = BTreeMap::new();
        let mut burst_triples = Vec::new();
        let suite_root = resolve_suite_root(frames_dir);
        let qa_root = suite_root.join("qa");

        let mut mark_target = |frame: u32| {
            if frame >= total_frames {
                return;
            }
            readback_mask[frame as usize] = true;
            let lo = frame.saturating_sub(FAST_PROBE_TAA_SETTLE_FRAMES);
            for slot in &mut render_mask[lo as usize..=frame as usize] {
                *slot = true;
            }
        };

        for &kf in keyframe_indices {
            mark_target(kf);
        }

        if total_frames >= 6 {
            let start_f = 40u32.min(total_frames.saturating_sub(3));
            let mid_f = (total_frames / 2).min(total_frames.saturating_sub(3));
            let end_f = total_frames
                .saturating_sub(60)
                .min(total_frames.saturating_sub(3));
            for (name, f0) in [
                ("burst_start_seg", start_f),
                ("burst_mid_seg", mid_f),
                ("burst_end_seg", end_f),
            ] {
                if burst_triples.iter().any(|(_, prev)| *prev == f0) {
                    continue;
                }
                let dir = qa_root.join(name);
                for off in 0..3u32 {
                    let f = f0 + off;
                    if f < total_frames {
                        mark_target(f);
                        burst_paths.insert(f, dir.join(format!("frame_{f:04}.png")));
                    }
                }
                burst_triples.push((name.to_owned(), f0));
            }
        }

        Self {
            render_mask,
            readback_mask,
            burst_paths,
            burst_triples,
        }
    }

    pub fn prepare_burst_dirs(&self, frames_dir: &Path) -> Result<(), String> {
        let qa_root = resolve_suite_root(frames_dir).join("qa");
        for (name, f0) in &self.burst_triples {
            let dir = qa_root.join(name);
            fs::create_dir_all(&dir).map_err(|e| format!("create {}: {e}", dir.display()))?;
            let meta = format!(
                "{{\"start_frame\":{f0},\"frames\":[{},{},{}]}}\n",
                f0,
                f0 + 1,
                f0 + 2
            );
            fs::write(dir.join("burst_meta.json"), meta)
                .map_err(|e| format!("write burst_meta.json in {}: {e}", dir.display()))?;
        }
        Ok(())
    }

    #[must_use]
    pub fn action_for(&self, frame: u32, has_dynamic_keyframe: bool) -> FastProbeAction {
        let idx = frame as usize;
        let burst_path = self.burst_paths.get(&frame).cloned();
        if has_dynamic_keyframe
            || burst_path.is_some()
            || self.readback_mask.get(idx).copied().unwrap_or(false)
        {
            FastProbeAction::RenderAndReadback { burst_path }
        } else if self.render_mask.get(idx).copied().unwrap_or(false) {
            FastProbeAction::RenderSettleOnly
        } else {
            FastProbeAction::SkipGpu
        }
    }

    #[must_use]
    pub fn burst_path_for(&self, frame: u32) -> Option<&Path> {
        self.burst_paths.get(&frame).map(PathBuf::as_path)
    }

    #[must_use]
    pub fn planned_gpu_render_frames(&self) -> usize {
        self.render_mask.iter().filter(|&&b| b).count()
    }

    #[must_use]
    pub fn planned_readback_frames(&self) -> usize {
        self.readback_mask.iter().filter(|&&b| b).count()
    }
}

#[derive(Component, Clone, Debug)]
pub enum ReadbackJob {
    WarmupOrReview,
    PipelinedFrame {
        slot: usize,
        frame_idx: u32,
        keyframe: Option<String>,
        burst_path: Option<PathBuf>,
        extra_burst_path: Option<PathBuf>,
    },
}

struct CompletedCaptureFrame {
    data: Option<Vec<u8>>,
    keyframe: Option<String>,
    burst_path: Option<PathBuf>,
    extra_burst_path: Option<PathBuf>,
}

impl CompletedCaptureFrame {
    fn skipped() -> Self {
        Self {
            data: None,
            keyframe: None,
            burst_path: None,
            extra_burst_path: None,
        }
    }
}

#[derive(Debug, Clone)]
enum PreparedCaptureTick {
    Pause,
    WarmupOrProbe,
    ReviewViewProbe,
    FastSkipGpu {
        frame_idx: u32,
    },
    FastRenderSettleOnly {
        frame_idx: u32,
    },
    RenderAndReadback {
        frame_idx: u32,
        slot: usize,
        burst_path: Option<PathBuf>,
    },
}

/// Wave-13 (W13-4) co-resident capture pipeline resource managing the 3-slot ping-pong target
/// ring buffer, `Camera::is_active` pause/resume + TAA reset, `--qa-probe-fast` window gating,
/// and start/finish host-load telemetry (`playtest_telemetry.json`), shared by both
/// `jianghu_client` and `jianghu_poc` with zero `jianghu_sim` dependency.
#[derive(Resource)]
pub struct CapturePipelineState {
    pub targets: [Handle<Image>; CAPTURE_RING_SLOTS],
    slot_busy: [Option<Instant>; CAPTURE_RING_SLOTS],
    next_slot: usize,
    pub submitted_frames: u32,
    pub stepped_frame: Option<u32>,
    completed_frames: BTreeMap<u32, CompletedCaptureFrame>,
    prepared_tick: Option<PreparedCaptureTick>,
    pub camera_paused: bool,
    pub fast_probe: Option<FastProbePlan>,
    pub rendered_gpu_frames: u32,
    pub readback_frames: u32,
    pub skipped_gpu_frames: u32,
    probe_frames: ProbeFrames,
    clock: SubmissionClock,
    telemetry_path: PathBuf,
    start_cpu_ticks: SystemCpuTicks,
    start_rustc_count: u32,
    pub telemetry_written: bool,
}

/// Only sparse captures need an index. A row absent from rendered has no
/// camera visibility evidence. An image requires a readback as well.
#[derive(Default, serde::Serialize)]
struct ProbeFrames {
    rendered: Vec<u32>,
    readback: Vec<u32>,
}

enum Submission {
    Skip,
    Settle(Instant),
    Readback(Instant),
}

impl CapturePipelineState {
    fn build_targets(
        images: &mut Assets<Image>,
        first_target: Handle<Image>,
        width: u32,
        height: u32,
    ) -> [Handle<Image>; CAPTURE_RING_SLOTS] {
        let w = (width.clamp(640, 3840) / 2) * 2;
        let h = (height.clamp(360, 2160) / 2) * 2;
        let mut alloc = || {
            let mut img = Image::new_target_texture(w, h, TextureFormat::Rgba8UnormSrgb, None);
            img.texture_descriptor.usage |= TextureUsages::COPY_SRC;
            images.add(img)
        };
        [first_target, alloc(), alloc()]
    }

    pub fn new_mp4(
        images: &mut Assets<Image>,
        first_target: Handle<Image>,
        width: u32,
        height: u32,
        frames_dir: &Path,
    ) -> Self {
        Self {
            targets: Self::build_targets(images, first_target, width, height),
            slot_busy: [None; CAPTURE_RING_SLOTS],
            next_slot: 0,
            submitted_frames: 0,
            stepped_frame: None,
            completed_frames: BTreeMap::new(),
            prepared_tick: None,
            camera_paused: false,
            fast_probe: None,
            rendered_gpu_frames: 0,
            readback_frames: 0,
            skipped_gpu_frames: 0,
            probe_frames: ProbeFrames::default(),
            clock: SubmissionClock::new(),
            telemetry_path: if is_capture_stage(frames_dir) {
                frames_dir.to_path_buf()
            } else {
                resolve_suite_root(frames_dir)
            }
            .join("playtest_telemetry.json"),
            start_cpu_ticks: sample_cpu_ticks(),
            start_rustc_count: count_concurrent_rustc(),
            telemetry_written: false,
        }
    }

    pub fn new_fast_probe(
        images: &mut Assets<Image>,
        first_target: Handle<Image>,
        width: u32,
        height: u32,
        frames_dir: &Path,
        plan: FastProbePlan,
    ) -> Result<Self, String> {
        plan.prepare_burst_dirs(frames_dir)?;
        let mut st = Self::new_mp4(images, first_target, width, height, frames_dir);
        st.fast_probe = Some(plan);
        Ok(st)
    }

    #[must_use]
    pub fn is_fast_probe(&self) -> bool {
        self.fast_probe.is_some()
    }

    /// Wave-14 (`W14-3`): Returns the configured `playtest_telemetry.json` destination path.
    #[must_use]
    pub fn telemetry_path(&self) -> &Path {
        &self.telemetry_path
    }

    /// Wave-14 (`W14-3`): Overrides the destination path for `write_playtest_telemetry`
    /// (used when `--record-playtest .../playtest_telemetry.json` accompanies an offscreen capture).
    pub fn set_telemetry_path(&mut self, path: PathBuf) {
        self.telemetry_path = path;
    }

    #[must_use]
    pub fn in_flight_slot_count(&self) -> usize {
        self.slot_busy.iter().filter(|s| s.is_some()).count()
    }

    #[must_use]
    pub fn has_free_slot(&self) -> bool {
        self.slot_busy.iter().any(Option::is_none)
    }

    #[must_use]
    fn free_slot_index(&self) -> Option<usize> {
        for off in 0..CAPTURE_RING_SLOTS {
            let idx = (self.next_slot + off) % CAPTURE_RING_SLOTS;
            if self.slot_busy[idx].is_none() {
                return Some(idx);
            }
        }
        None
    }

    fn claim_slot(&mut self, slot: usize, now: Instant) {
        debug_assert!(slot < CAPTURE_RING_SLOTS);
        self.slot_busy[slot] = Some(now);
        self.next_slot = (slot + 1) % CAPTURE_RING_SLOTS;
    }

    #[cfg(test)]
    fn alloc_slot(&mut self, now: Instant) -> Option<usize> {
        let slot = self.free_slot_index()?;
        self.claim_slot(slot, now);
        Some(slot)
    }

    #[doc(hidden)]
    pub fn clear_slot_busy_for_test(&mut self, slot: usize) {
        self.slot_busy[slot] = None;
    }

    fn oldest_slot_age(&self) -> Option<Duration> {
        self.slot_busy.iter().flatten().map(Instant::elapsed).max()
    }

    #[must_use]
    pub fn can_step_sim<A: AudioCaptureSink>(&self, cap: &OffscreenCapture<A>) -> bool {
        if cap.finished
            || !cap.scene_ready
            || cap.waiting_for_view()
            || cap.warmup_frames > 0
            || cap.in_flight.is_some()
            || self.stepped_frame.is_some()
            || self.submitted_frames >= cap.total_frames
        {
            return false;
        }
        self.has_free_slot()
    }

    #[must_use]
    pub fn next_sim_frame(&self) -> u32 {
        self.submitted_frames
    }

    #[must_use]
    pub fn last_stepped_frame<A: AudioCaptureSink>(&self, cap: &OffscreenCapture<A>) -> u32 {
        self.stepped_frame.unwrap_or(cap.captured_frames)
    }

    pub fn mark_frame_stepped(&mut self, frame: u32) {
        self.stepped_frame = Some(frame);
    }

    fn record_submission(&mut self, frame: u32, action: Submission) -> Result<(), String> {
        if frame != self.submitted_frames {
            return Err(format!(
                "capture submitted frame {frame}, expected {}",
                self.submitted_frames
            ));
        }
        self.submitted_frames += 1;
        self.stepped_frame = None;
        let now = match action {
            Submission::Skip => {
                self.skipped_gpu_frames += 1;
                self.clock.submit(frame, None);
                return Ok(());
            }
            Submission::Settle(now) => now,
            Submission::Readback(now) => {
                self.readback_frames += 1;
                now
            }
        };
        self.rendered_gpu_frames += 1;
        // Keep actual submissions in timeline order. The plan can be
        // overridden by dynamic exports and GPU callbacks can arrive late.
        if self.is_fast_probe() {
            self.probe_frames.rendered.push(frame);
            if matches!(action, Submission::Readback(_)) {
                self.probe_frames.readback.push(frame);
            }
        }
        self.clock.submit(frame, Some(now));
        Ok(())
    }

    pub fn set_camera_active(
        &mut self,
        cam: &mut Camera,
        mut taa_opt: Option<&mut TemporalAntiAliasing>,
        active: bool,
    ) {
        if !active {
            self.pause_camera(cam, Hold::NoStep);
        } else if !cam.is_active || self.camera_paused {
            cam.is_active = true;
            self.camera_paused = false;
            if let Some(ref mut taa) = taa_opt {
                taa.reset = true;
            }
        }
    }

    fn deactivate(&mut self, cam: &mut Camera) {
        cam.is_active = false;
        self.camera_paused = true;
    }

    fn pause_camera(&mut self, cam: &mut Camera, reason: Hold) {
        self.clock.pause(reason);
        self.deactivate(cam);
    }

    fn wait_for_frame(&mut self, cam: &mut Camera, reason: Hold) {
        self.pause_camera(cam, reason);
        self.prepared_tick = Some(PreparedCaptureTick::Pause);
    }

    pub fn drain_completed<A: AudioCaptureSink>(
        &mut self,
        cap: &mut OffscreenCapture<A>,
        mut finish_track: impl FnMut(u32) -> Result<(), String>,
    ) -> Result<(), String> {
        let fast_probe = self.is_fast_probe();
        while let Some(cf) = self.completed_frames.remove(&cap.captured_frames) {
            cap.encode_and_advance_frame(
                cf.data,
                cf.keyframe,
                cf.burst_path,
                cf.extra_burst_path,
                fast_probe,
                &mut finish_track,
            )?;
            if cap.finished {
                self.write_playtest_telemetry(cap)?;
                break;
            }
        }
        Ok(())
    }

    pub fn write_playtest_telemetry<A: AudioCaptureSink>(
        &mut self,
        cap: &OffscreenCapture<A>,
    ) -> Result<(), String> {
        if self.telemetry_written {
            return Ok(());
        }
        if self.is_fast_probe()
            && (self.submitted_frames != cap.total_frames
                || cap.captured_frames != cap.total_frames)
        {
            return Err("cannot publish telemetry for an incomplete probe".into());
        }
        let end_ticks = sample_cpu_ticks();
        let end_rustc = count_concurrent_rustc();
        let load = compute_host_load_window(
            self.start_cpu_ticks,
            self.start_rustc_count,
            end_ticks,
            end_rustc,
        );
        let mut sorted = self.clock.intervals_us.clone();
        sorted.sort_unstable();
        let pct = |num: usize, den: usize| -> u32 {
            if sorted.is_empty() {
                0
            } else {
                let idx = ((sorted.len() - 1) * num)
                    .div_ceil(den)
                    .min(sorted.len() - 1);
                sorted[idx]
            }
        };
        let p50 = pct(50, 100);
        let p95 = pct(95, 100);
        let p99 = pct(99, 100);
        let hitch_count = sorted.iter().filter(|&&us| us > 33_333).count();
        let frame_count = sorted.len().max(1);
        let hitch_pct = (hitch_count as f64 / frame_count as f64) * 100.0;
        let elapsed_s = cap.started_at.elapsed().as_secs_f64();
        let holds = serde_json::to_string(&self.clock.holds)
            .map_err(|e| format!("serialize capture holds: {e}"))?;
        let probe_frames = if self.is_fast_probe() {
            let indices = serde_json::to_string(&self.probe_frames)
                .map_err(|e| format!("serialize probe frames: {e}"))?;
            format!(",\n  \"probe_frames\": {indices}")
        } else {
            String::new()
        };

        if let Some(parent) = self.telemetry_path.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("create telemetry dir {}: {e}", parent.display()))?;
        }
        let json = format!(
            "{{\n  \"mode\": \"{}\",\n  \"total_frames\": {},\n  \"rendered_gpu_frames\": {},\n  \"readback_frames\": {},\n  \"skipped_gpu_frames\": {},\n  \"elapsed_secs\": {:.3},\n  \"frame_count\": {},\n  \"frame_time_p50_us\": {},\n  \"frame_time_p95_us\": {},\n  \"frame_time_p99_us\": {},\n  \"hitch_count_gt_33ms\": {},\n  \"hitch_gt_33ms_pct\": {:.3},\n  \"host_cpu_pct\": {:.1},\n  \"concurrent_rustc_count\": {},\n  \"host_contended\": {},\n  \"start_rustc_count\": {},\n  \"finish_rustc_count\": {},\n  \"host_load\": {{\n    \"host_cpu_pct\": {:.1},\n    \"concurrent_rustc_count\": {},\n    \"host_contended\": {},\n    \"start_rustc_count\": {},\n    \"finish_rustc_count\": {}\n  }},\n  \"capture_holds\": {holds}{probe_frames}\n}}\n",
            if self.is_fast_probe() {
                "qa_probe_fast"
            } else {
                "mp4_capture"
            },
            cap.total_frames,
            self.rendered_gpu_frames,
            self.readback_frames,
            self.skipped_gpu_frames,
            elapsed_s,
            sorted.len(),
            p50,
            p95,
            p99,
            hitch_count,
            hitch_pct,
            load.host_cpu_pct,
            load.concurrent_rustc_count,
            load.host_contended,
            self.start_rustc_count,
            end_rustc,
            load.host_cpu_pct,
            load.concurrent_rustc_count,
            load.host_contended,
            self.start_rustc_count,
            end_rustc,
        );
        fs::write(&self.telemetry_path, json)
            .map_err(|e| format!("write {}: {e}", self.telemetry_path.display()))?;
        self.telemetry_written = true;
        Ok(())
    }
}

fn set_render_target_slot(render_target: &mut RenderTarget, target: &Handle<Image>) {
    let already_selected = matches!(
        render_target,
        RenderTarget::Image(img) if img.handle == *target
    );
    if !already_selected {
        *render_target = RenderTarget::Image(target.clone().into());
    }
}

/// Wave-13 (W13-4): Generic pre-visibility camera activation & 3-slot `RenderTarget` selection.
///
/// Schedule in `PostUpdate` strictly `.before(bevy::camera::CameraUpdateSystems)`,
/// `.before(bevy::render::camera::camera_system)`, and
/// `.before(bevy::camera::visibility::VisibilitySystems::CheckVisibility)` so every
/// `Camera::is_active` wake (`false -> true`) and ring-buffer target switch finishes BEFORE
/// `camera_system`, `bevy_ui`, and Bevy's `check_visibility_cpu_culling` run — guaranteeing
/// freshly culled `ViewVisibility` and `VisibleEntities` on every startup probe, `ReviewView`
/// lens probe, `--qa-probe-fast` settle/readback wake, and pipelined MP4 frame.
#[allow(clippy::type_complexity)]
pub fn prepare_capture_camera_for<A: AudioCaptureSink, CamFilter: QueryFilter + 'static>(
    mut cameras: Query<
        (
            &mut Camera,
            &mut RenderTarget,
            &Projection,
            Option<&mut TemporalAntiAliasing>,
        ),
        CamFilter,
    >,
    mut cap: ResMut<OffscreenCapture<A>>,
    mut pipe_opt: Option<ResMut<CapturePipelineState>>,
) {
    let Some(ref mut pipe) = pipe_opt else {
        return;
    };
    pipe.prepared_tick = None;
    let Ok((mut cam, mut render_target, projection, mut taa_opt)) = cameras.single_mut() else {
        return;
    };

    // Finished or waiting on a single-slot WarmupOrReview readback: pause camera cleanly
    // before culling so zero wasted 1080p renders execute while the readback maps.
    if cap.finished || cap.in_flight.is_some() {
        pipe.wait_for_frame(&mut cam, Hold::PendingReadback);
        return;
    }

    // 1. Startup asset & scene-detail warmup / readiness probe on slot 0
    if !cap.scene_ready {
        set_render_target_slot(&mut render_target, &pipe.targets[0]);
        // Upload and bind assets for all startup updates. Only the
        // probe needs the final TAA window, exactly like a keyframe.
        // Waking the camera still resets history before visibility runs.
        let draw = !pipe.is_fast_probe() || cap.warmup_frames <= FAST_PROBE_TAA_SETTLE_FRAMES;
        pipe.set_camera_active(&mut cam, taa_opt.as_deref_mut(), draw);
        pipe.prepared_tick = Some(PreparedCaptureTick::WarmupOrProbe);
        return;
    }

    // 2. Projection-change ReviewView probe (full MP4 captures only; drain prior ring slots first)
    if !pipe.is_fast_probe() && cap.view.is_some() {
        cap.observe_projection(matches!(projection, Projection::Perspective(_)));
    }
    if cap.waiting_for_view() {
        if pipe.in_flight_slot_count() > 0 {
            pipe.wait_for_frame(&mut cam, Hold::ViewChange);
            return;
        }
        set_render_target_slot(&mut render_target, &pipe.targets[0]);
        pipe.set_camera_active(&mut cam, taa_opt.as_deref_mut(), true);
        pipe.prepared_tick = Some(PreparedCaptureTick::ReviewViewProbe);
        return;
    }

    // 3. Steady-state stepped frame (`--qa-probe-fast` window mask or 3-slot pipelined MP4)
    let Some(frame_idx) = pipe.stepped_frame else {
        let reason = if pipe.has_free_slot() {
            Hold::NoStep
        } else {
            Hold::RingFull
        };
        pipe.wait_for_frame(&mut cam, reason);
        return;
    };
    let has_dynamic_target = cap
        .pending_keyframe
        .as_ref()
        .is_some_and(|(_, kf_idx)| *kf_idx == frame_idx)
        || cap
            .pending_burst_frame
            .as_ref()
            .is_some_and(|(_, bf_idx)| *bf_idx == frame_idx);

    if let Some(ref plan) = pipe.fast_probe {
        match plan.action_for(frame_idx, has_dynamic_target) {
            FastProbeAction::SkipGpu => {
                // The timeline advanced. A planned skip is not a stalled update.
                pipe.deactivate(&mut cam);
                pipe.prepared_tick = Some(PreparedCaptureTick::FastSkipGpu { frame_idx });
            }
            FastProbeAction::RenderSettleOnly => {
                let Some(slot) = pipe.free_slot_index() else {
                    pipe.wait_for_frame(&mut cam, Hold::RingFull);
                    return;
                };
                set_render_target_slot(&mut render_target, &pipe.targets[slot]);
                pipe.set_camera_active(&mut cam, taa_opt.as_deref_mut(), true);
                pipe.prepared_tick = Some(PreparedCaptureTick::FastRenderSettleOnly { frame_idx });
            }
            FastProbeAction::RenderAndReadback { burst_path } => {
                let Some(slot) = pipe.free_slot_index() else {
                    pipe.wait_for_frame(&mut cam, Hold::RingFull);
                    return;
                };
                set_render_target_slot(&mut render_target, &pipe.targets[slot]);
                pipe.set_camera_active(&mut cam, taa_opt.as_deref_mut(), true);
                pipe.prepared_tick = Some(PreparedCaptureTick::RenderAndReadback {
                    frame_idx,
                    slot,
                    burst_path,
                });
            }
        }
        return;
    }

    // Full MP4 capture: 3-slot ping-pong pipelining (1 GPU render per MP4 frame, 0 hold frames)
    let Some(slot) = pipe.free_slot_index() else {
        pipe.wait_for_frame(&mut cam, Hold::RingFull);
        return;
    };
    set_render_target_slot(&mut render_target, &pipe.targets[slot]);
    pipe.set_camera_active(&mut cam, taa_opt.as_deref_mut(), true);
    pipe.prepared_tick = Some(PreparedCaptureTick::RenderAndReadback {
        frame_idx,
        slot,
        burst_path: None,
    });
}

/// Evaluates the prepared capture tick and returns `(readback_request, optional_exit)` whenever
/// a Bevy `ReadbackOnce::texture(target)` should be spawned or the capture finishes/aborts
/// (shared by both `jianghu_client` and `jianghu_poc`).
pub fn submit_capture_tick<A: AudioCaptureSink>(
    cap: &mut OffscreenCapture<A>,
    pipe_opt: Option<&mut CapturePipelineState>,
    critical_assets_ready: bool,
    camera_perspective: Option<bool>,
    mut finish_track: impl FnMut(u32) -> Result<(), String>,
) -> (Option<(Handle<Image>, ReadbackJob)>, Option<AppExit>) {
    if cap.finished {
        if let Some(pipe) = pipe_opt {
            pipe.prepared_tick = None;
        }
        return (None, None);
    }
    let elapsed = cap.started_at.elapsed();
    let max_in_flight = cap
        .in_flight
        .map(|t| t.elapsed())
        .into_iter()
        .chain(pipe_opt.as_ref().and_then(|p| p.oldest_slot_age()))
        .max();
    if let Err(error) = check_deadlines(cap.scene_ready, elapsed, max_in_flight) {
        return (None, Some(cap.abort(&error)));
    }

    // Legacy single-slot path (when `CapturePipelineState` is absent in standalone tests)
    let Some(pipe) = pipe_opt else {
        if cap.in_flight.is_some() {
            return (None, None);
        }
        if !cap.scene_ready {
            if !critical_assets_ready {
                return (None, None);
            }
            if !cap.drain_startup_warmup() {
                return (None, None);
            }
        }
        if cap.scene_ready && cap.view.is_some() {
            let Some(perspective) = camera_perspective else {
                return (
                    None,
                    Some(cap.abort("review requires one active game projection")),
                );
            };
            cap.observe_projection(perspective);
        }
        cap.in_flight = Some(Instant::now());
        return (
            Some((cap.target.clone(), ReadbackJob::WarmupOrReview)),
            None,
        );
    };

    if camera_perspective.is_none() {
        return (
            None,
            Some(cap.abort("offscreen capture requires one active game camera")),
        );
    }

    let Some(prepared) = pipe.prepared_tick.take() else {
        return (None, None);
    };

    match prepared {
        PreparedCaptureTick::Pause => (None, None),
        PreparedCaptureTick::WarmupOrProbe => {
            if !critical_assets_ready {
                return (None, None);
            }
            if !cap.drain_startup_warmup() {
                return (None, None);
            }
            cap.in_flight = Some(Instant::now());
            (
                Some((pipe.targets[0].clone(), ReadbackJob::WarmupOrReview)),
                None,
            )
        }
        PreparedCaptureTick::ReviewViewProbe => {
            cap.in_flight = Some(Instant::now());
            (
                Some((pipe.targets[0].clone(), ReadbackJob::WarmupOrReview)),
                None,
            )
        }
        tick @ (PreparedCaptureTick::FastSkipGpu { frame_idx }
        | PreparedCaptureTick::FastRenderSettleOnly { frame_idx }) => {
            // A late export request cannot be satisfied by a frame with no readback.
            if cap.pending_keyframe.is_some() || cap.pending_burst_frame.is_some() {
                return (
                    None,
                    Some(cap.abort(&format!(
                        "capture export without readback at frame {frame_idx}"
                    ))),
                );
            }
            let action = if matches!(tick, PreparedCaptureTick::FastSkipGpu { .. }) {
                Submission::Skip
            } else {
                Submission::Settle(Instant::now())
            };
            if let Err(err) = pipe.record_submission(frame_idx, action) {
                return (None, Some(cap.abort(&err)));
            }
            pipe.completed_frames
                .insert(frame_idx, CompletedCaptureFrame::skipped());
            let exit_code = if let Err(err) = pipe.drain_completed(cap, &mut finish_track) {
                Some(cap.abort(&err))
            } else if cap.finished {
                Some(AppExit::Success)
            } else {
                None
            };
            (None, exit_code)
        }
        PreparedCaptureTick::RenderAndReadback {
            frame_idx,
            slot,
            burst_path,
        } => {
            let FrameExports {
                keyframe,
                burst_path,
                extra_burst_path,
            } = match cap.take_exports(frame_idx, burst_path) {
                Ok(exports) => exports,
                Err(err) => return (None, Some(cap.abort(&err))),
            };
            let now = Instant::now();
            if let Err(err) = pipe.record_submission(frame_idx, Submission::Readback(now)) {
                return (None, Some(cap.abort(&err)));
            }
            pipe.claim_slot(slot, now);
            (
                Some((
                    pipe.targets[slot].clone(),
                    ReadbackJob::PipelinedFrame {
                        slot,
                        frame_idx,
                        keyframe,
                        burst_path,
                        extra_burst_path,
                    },
                )),
                None,
            )
        }
    }
}

/// Processes a completed Bevy `ReadbackComplete` event for either a 3-slot `PipelinedFrame` or a
/// single-slot `WarmupOrReview` probe, draining completed frames strictly in order.
/// `finish_track(frames, require_track)` receives `require_track = true` on legacy single-slot
/// accept and `false` on pipelined drain.
pub fn handle_readback_complete<A: AudioCaptureSink>(
    mut data: Vec<u8>,
    job: Option<ReadbackJob>,
    cap: &mut OffscreenCapture<A>,
    pipe_opt: Option<&mut CapturePipelineState>,
    mut finish_track: impl FnMut(u32, bool) -> Result<(), String>,
) -> Option<AppExit> {
    if cap.finished {
        return None;
    }
    match (job, pipe_opt) {
        (
            Some(ReadbackJob::PipelinedFrame {
                slot,
                frame_idx,
                keyframe,
                burst_path,
                extra_burst_path,
            }),
            Some(pipe),
        ) => {
            let sent = pipe.slot_busy[slot].take();
            if let Err(err) = check_deadlines(
                cap.scene_ready,
                cap.started_at.elapsed(),
                sent.map(|t| t.elapsed()),
            ) {
                return Some(cap.abort(&err));
            }
            if let Err(err) = unpad_rgba(&mut data, cap.width, cap.height) {
                return Some(cap.abort(&err));
            }
            pipe.completed_frames.insert(
                frame_idx,
                CompletedCaptureFrame {
                    data: Some(data),
                    keyframe,
                    burst_path,
                    extra_burst_path,
                },
            );
            match pipe.drain_completed(cap, |frames| finish_track(frames, false)) {
                Err(err) => Some(cap.abort(&err)),
                Ok(()) if cap.finished => Some(AppExit::Success),
                Ok(()) => None,
            }
        }
        (_, pipe_ref) => {
            let submitted_at = cap.in_flight;
            let before_captured = cap.captured_frames;
            match cap.accept(data, |frames| finish_track(frames, true)) {
                Err(err) => Some(cap.abort(&err)),
                Ok(()) => {
                    if let Some(pipe) = pipe_ref {
                        // Only a probe accepted as an output frame belongs in the ledger.
                        // cap.accept takes the original GPU timestamp before it encodes.
                        if cap.captured_frames > before_captured
                            && let Some(sent) = submitted_at
                            && let Err(err) =
                                pipe.record_submission(before_captured, Submission::Readback(sent))
                        {
                            return Some(cap.abort(&err));
                        }
                        if cap.finished
                            && let Err(err) = pipe.write_playtest_telemetry(cap)
                        {
                            return Some(cap.abort(&err));
                        }
                    }
                    if cap.finished {
                        Some(AppExit::Success)
                    } else {
                        None
                    }
                }
            }
        }
    }
}

pub fn check_deadlines(
    ready: bool,
    elapsed: Duration,
    in_flight: Option<Duration>,
) -> Result<(), String> {
    if in_flight.is_some_and(|age| age >= READBACK_LIMIT) {
        return Err("GPU readback timed out".into());
    }
    if !ready && elapsed >= READY_LIMIT {
        return Err("assets or scene detail did not become ready".into());
    }
    Ok(())
}

/// The old sparse grid is kept as a diagnostic. Also measure a wider
/// field and spatial distribution, independently of the camera's content.
#[derive(Debug, Clone, Copy, Default)]
pub struct FrameDetail {
    pub sparse: usize,
    pub colors: usize,
    pub variation: usize,
    pub quarters: usize,
}

impl FrameDetail {
    pub fn measure(data: &[u8], w: u32, h: u32) -> Self {
        let color = |x: usize, y: usize| -> usize {
            let i = ((y * h as usize / 100) * w as usize + x * w as usize / 100) * 4;
            (usize::from(data[i] >> 4) << 8)
                | (usize::from(data[i + 1] >> 4) << 4)
                | usize::from(data[i + 2] >> 4)
        };
        let mut sparse = [0u16; 35];
        let mut out = Self::default();
        for y in 0..5 {
            for x in 0..7 {
                let entry = color(14 + x * 11, 26 + y * 11) as u16;
                if !sparse[..out.sparse].contains(&entry) {
                    sparse[out.sparse] = entry;
                    out.sparse += 1;
                }
            }
        }
        let mut bins = [0u8; 4096];
        let mut mask = [0u8; 4096];
        let mut counts = [0; 4];
        let mut peak = 0;
        for y in 0..11 {
            for x in 0..17 {
                let key = color(10 + x * 5, 24 + y * 5);
                out.colors += usize::from(bins[key] == 0);
                bins[key] += 1;
                peak = peak.max(bins[key]);
                let part = 2 * usize::from(y >= 6) + usize::from(x >= 8);
                if mask[key] & (1 << part) == 0 {
                    counts[part] += 1;
                    mask[key] |= 1 << part;
                }
            }
        }
        out.variation = 187 - usize::from(peak);
        out.quarters = counts.into_iter().filter(|&n| n >= 6).count();
        out
    }

    pub fn ready(self) -> bool {
        // 108 reference stills across the five review routes had at least
        // 40 bins and 118/187 points outside the dominant color. Require
        // both spread and coverage, leaving room for changes in lighting.
        self.colors >= 28 && self.variation >= 47 && self.quarters >= 3
    }
}

pub fn unpad_rgba(data: &mut Vec<u8>, width: u32, height: u32) -> Result<(), String> {
    let row = width as usize * 4;
    let rows = height as usize;
    let pitch = RenderDevice::align_copy_bytes_per_row(row);
    if data.len() == row * rows {
        return Ok(());
    }
    if data.len() != pitch * rows {
        return Err(format!(
            "unexpected readback size: got {}, expected {} or {}",
            data.len(),
            row * rows,
            pitch * rows
        ));
    }
    for y in 1..rows {
        let src = y * pitch;
        data.copy_within(src..src + row, y * row);
    }
    data.truncate(row * rows);
    Ok(())
}

#[cfg(test)]
mod w14_tests {
    use super::*;

    #[derive(Default)]
    struct DummyAudioSink;

    impl AudioCaptureSink for DummyAudioSink {
        fn write_wav(&self, _path: &Path, _duration_secs: f32) -> Result<usize, String> {
            Ok(0)
        }
    }

    #[test]
    fn w14_mp4_playtest_telemetry_emits_host_load_parity() {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        let root = std::env::temp_dir().join(format!(
            "jianghu_w14_telemetry_{}_{nanos}",
            std::process::id()
        ));
        let frames_dir = root.join("frames_guoman");
        fs::create_dir_all(&frames_dir).unwrap();
        let custom_out = root.join("custom").join("playtest_telemetry.json");

        let mut images = Assets::<Image>::default();
        let cap = OffscreenCapture::start_fast_probe(
            &mut images,
            frames_dir.clone(),
            640,
            360,
            30,
            10,
            DummyAudioSink,
        )
        .unwrap();
        let mut pipe =
            CapturePipelineState::new_mp4(&mut images, cap.target.clone(), 640, 360, &frames_dir);
        pipe.set_telemetry_path(custom_out.clone());
        assert_eq!(pipe.telemetry_path(), custom_out.as_path());

        pipe.write_playtest_telemetry(&cap).unwrap();
        let raw = fs::read_to_string(&custom_out).unwrap();
        let doc: serde_json::Value = serde_json::from_str(&raw).unwrap();

        assert_eq!(doc["mode"], "mp4_capture");
        assert!(doc["host_cpu_pct"].is_number());
        assert!(doc["concurrent_rustc_count"].is_u64());
        assert!(doc["host_contended"].is_boolean());
        assert!(doc["start_rustc_count"].is_u64());
        assert!(doc["finish_rustc_count"].is_u64());

        let hl = doc["host_load"]
            .as_object()
            .expect("full-MP4 playtest_telemetry.json must include nested host_load object");
        assert_eq!(hl["host_cpu_pct"], doc["host_cpu_pct"]);
        assert_eq!(hl["concurrent_rustc_count"], doc["concurrent_rustc_count"]);
        assert_eq!(hl["host_contended"], doc["host_contended"]);
        assert_eq!(hl["start_rustc_count"], doc["start_rustc_count"]);
        assert_eq!(hl["finish_rustc_count"], doc["finish_rustc_count"]);

        let _ = fs::remove_dir_all(&root);
    }
}
