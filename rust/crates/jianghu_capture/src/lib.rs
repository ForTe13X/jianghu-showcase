//! Shared frame-accurate native offscreen GPU readback + FFmpeg H.264/AAC capture crate.
//!
//! Strictly decoupled from `jianghu_sim` so both `jianghu_client` and fast-compile
//! `jianghu_poc` share the exact same RTX 4090 offscreen capture, adapter verification,
//! animation-clock synchronization, readiness gate, and atomic FFmpeg mux pipeline.

pub mod encoder;
#[cfg(test)]
mod tests;

use bevy::{
    prelude::*,
    render::{
        render_resource::{TextureFormat, TextureUsages},
        renderer::RenderDevice,
    },
};
use encoder::Encoder;
use std::{
    fs,
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

pub const CAPTURE_WIDTH: u32 = 1920;
pub const CAPTURE_HEIGHT: u32 = 1080;
pub const READY_LIMIT: Duration = Duration::from_secs(90);
pub const READBACK_LIMIT: Duration = Duration::from_secs(120);

/// Trait implemented by client/POC deterministic 48 kHz stereo WAV synthesizers.
pub trait AudioCaptureSink: Send + Sync + 'static {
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

pub const LENS_SAMPLES: u8 = 8;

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
    /// Optional burst QA PNG (`qa/burst_00/burst_00_0.png`, etc.) saved alongside or
    /// independently of `pending_keyframe`, creating parent subdirs automatically.
    pub pending_burst_frame: Option<(String, u32)>,
    frames_dir: PathBuf,
    output_mp4: PathBuf,
    ffmpeg: PathBuf,
    started_at: Instant,
    pub audio: A,
    encoder: Option<Encoder>,
}

impl<A: AudioCaptureSink> OffscreenCapture<A> {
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
                "[capture] Assets loaded at {:.2}s, draining {} GPU upload settle frames",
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
        if self.captured_frames >= self.total_frames {
            return Err("unexpected extra frame".into());
        }
        if let Some((filename, index)) = self.pending_keyframe.take() {
            if index != self.captured_frames {
                return Err(format!("stale keyframe {filename} for frame {index}"));
            }
            let path = self.frames_dir.join(filename);
            image::save_buffer_with_format(
                &path,
                &data,
                w,
                h,
                image::ColorType::Rgba8,
                image::ImageFormat::Png,
            )
            .map_err(|e| format!("save keyframe {}: {e}", path.display()))?;
        }
        if let Some((relpath, index)) = self.pending_burst_frame.take() {
            if index != self.captured_frames {
                return Err(format!("stale burst frame {relpath} for frame {index}"));
            }
            let path = self.frames_dir.join(relpath);
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent)
                    .map_err(|e| format!("create burst dir {}: {e}", parent.display()))?;
            }
            image::save_buffer_with_format(
                &path,
                &data,
                w,
                h,
                image::ColorType::Rgba8,
                image::ImageFormat::Png,
            )
            .map_err(|e| format!("save burst frame {}: {e}", path.display()))?;
        }
        // Keep FFmpeg out of asset loading and do not allocate a second full-size frame.
        if self.encoder.is_none() {
            self.encoder = Some(Encoder::start(
                &self.ffmpeg,
                &self.output_mp4,
                w,
                h,
                self.fps,
            )?);
        }
        self.encoder
            .as_mut()
            .ok_or("missing encoder")?
            .write(data)?;
        self.captured_frames += 1;
        if self.captured_frames.is_multiple_of(150) && self.captured_frames < self.total_frames {
            println!(
                "[capture] Encoded input {}/{} at {:.2}s",
                self.captured_frames,
                self.total_frames,
                self.started_at.elapsed().as_secs_f64()
            );
        }
        if self.captured_frames == self.total_frames {
            finish_track(self.total_frames)?;
            let duration = self.total_frames as f32 / self.fps as f32;
            let wav = self.frames_dir.join("showcase_audio.wav");
            let cues = self.encoder.take().ok_or("missing encoder")?.finish(
                self.total_frames,
                &wav,
                |path| self.audio.write_wav(path, duration),
            )?;
            self.finished = true;
            println!(
                "[capture] {} frames @ {} fps, AAC 48 kHz ({cues} cues), {:.2}s elapsed -> {}",
                self.total_frames,
                self.fps,
                self.started_at.elapsed().as_secs_f64(),
                self.output_mp4.display()
            );
        }
        Ok(())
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
