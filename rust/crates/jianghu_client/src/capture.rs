//! Frame-accurate Bevy `0.20.1` offscreen `RenderTarget::Image` + `ReadbackOnce` MP4 recorder
//! modeled on `E:\Dev\Bevy\survival-lab-audit\crates\bevy_client\src\native_movie.rs`, extended
//! with async KTX2/GLB readiness gating and deterministic 48 kHz AAC combat audio muxing.

use crate::{audio_synth::ShowcaseAudioRecorder, textures::ProceduralTextures};
use bevy::{
    prelude::*,
    render::{
        gpu_readback::{ReadbackComplete, ReadbackOnce},
        render_resource::{TextureFormat, TextureUsages},
        renderer::RenderDevice,
    },
};
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
    process::{Child, ChildStdin, Command, Stdio},
    time::{Duration, Instant},
};

pub const CAPTURE_WIDTH: u32 = 1920;
pub const CAPTURE_HEIGHT: u32 = 1080;

#[derive(Resource)]
pub struct OffscreenCapture {
    pub target: Handle<Image>,
    pub width: u32,
    pub height: u32,
    pub fps: u32,
    pub total_frames: u32,
    pub captured_frames: u32,
    pub warmup_frames: u32,
    pub assets_loaded_logged: bool,
    pub scene_ready: bool,
    pub in_flight: bool,
    pub finished: bool,
    pub pending_keyframe: Option<(String, u32)>,
    pub frames_dir: PathBuf,
    pub video_only_mp4: PathBuf,
    pub output_mp4: PathBuf,
    pub saved_keyframes: Vec<String>,
    pub started_at: Instant,
    pub audio: ShowcaseAudioRecorder,
    ffmpeg_child: Option<Child>,
    ffmpeg_stdin: Option<ChildStdin>,
}

impl OffscreenCapture {
    pub fn start(
        images: &mut Assets<Image>,
        output_mp4: PathBuf,
        frames_dir: PathBuf,
        width: u32,
        height: u32,
        fps: u32,
        total_frames: u32,
    ) -> Result<Self, String> {
        let width = (width.clamp(640, 3840) / 2) * 2;
        let height = (height.clamp(360, 2160) / 2) * 2;
        if let Some(parent) = output_mp4.parent() {
            fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
        }
        fs::create_dir_all(&frames_dir).map_err(|e| format!("{}: {e}", frames_dir.display()))?;
        let video_only_mp4 = frames_dir.join("video_only.mp4");

        let mut img = Image::new_target_texture(width, height, TextureFormat::Rgba8UnormSrgb, None);
        img.texture_descriptor.usage |= TextureUsages::COPY_SRC;
        let target = images.add(img);

        // M62 High-Bitrate CRF-15 Mastering (Report 50 §2.3: preserves 1K/2K stone, snow & foliage micro-grain!)
        let mut child = Command::new("ffmpeg")
            .args([
                "-hide_banner",
                "-loglevel",
                "error",
                "-nostdin",
                "-f",
                "rawvideo",
                "-pixel_format",
                "rgba",
                "-video_size",
            ])
            .arg(format!("{width}x{height}"))
            .args(["-framerate", &fps.to_string(), "-i", "pipe:0", "-an"])
            .args([
                "-c:v",
                "libx264",
                "-preset",
                "fast",
                "-crf",
                "15",
                "-threads",
                "4",
                "-pix_fmt",
                "yuv420p",
                "-movflags",
                "+faststart",
                "-y",
            ])
            .arg(&video_only_mp4)
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::inherit())
            .spawn()
            .map_err(|e| format!("failed spawning ffmpeg: {e}"))?;
        let stdin = child
            .stdin
            .take()
            .ok_or_else(|| "ffmpeg stdin unavailable".to_owned())?;

        Ok(Self {
            target,
            width,
            height,
            fps,
            total_frames,
            captured_frames: 0,
            warmup_frames: 36,
            assets_loaded_logged: false,
            scene_ready: false,
            in_flight: false,
            finished: false,
            pending_keyframe: None,
            frames_dir,
            video_only_mp4,
            output_mp4,
            saved_keyframes: Vec::new(),
            started_at: Instant::now(),
            audio: ShowcaseAudioRecorder::new(),
            ffmpeg_child: Some(child),
            ffmpeg_stdin: Some(stdin),
        })
    }

    pub fn finalize(&mut self) {
        if self.finished {
            return;
        }
        self.finished = true;
        drop(self.ffmpeg_stdin.take());
        let Some(mut child) = self.ffmpeg_child.take() else {
            return;
        };
        let status = child.wait();
        let elapsed = self.started_at.elapsed().as_secs_f64();
        let duration_secs = self.captured_frames as f32 / self.fps.max(1) as f32;

        let wav_path = self.frames_dir.join("showcase_audio.wav");
        let mux_msg = if self.captured_frames > 0 && self.video_only_mp4.is_file() {
            match self.audio.write_wav(&wav_path, duration_secs) {
                Ok(cues) => {
                    // M62 Theatrical Audio Mastering (Report 49 §4: EBU R128 -14 LUFS / -1.5 dBTP, 320 kbps AAC)
                    let mux = Command::new("ffmpeg")
                        .args(["-hide_banner", "-loglevel", "error", "-y", "-i"])
                        .arg(&self.video_only_mp4)
                        .arg("-i")
                        .arg(&wav_path)
                        .args([
                            "-c:v",
                            "copy",
                            "-af",
                            "loudnorm=I=-14:TP=-1.5:LRA=11",
                            "-c:a",
                            "aac",
                            "-b:a",
                            "320k",
                            "-shortest",
                            "-movflags",
                            "+faststart",
                        ])
                        .arg(&self.output_mp4)
                        .stdout(Stdio::null())
                        .stderr(Stdio::inherit())
                        .status();
                    match mux {
                        Ok(s) if s.success() => {
                            let _ = fs::remove_file(&self.video_only_mp4);
                            format!("aac 48kHz stereo 320k -14 LUFS ({cues} spatial SFX cues)")
                        }
                        other => {
                            let _ = fs::copy(&self.video_only_mp4, &self.output_mp4);
                            format!("mux failed ({other:?}), kept video-only fallback")
                        }
                    }
                }
                Err(err) => {
                    let _ = fs::copy(&self.video_only_mp4, &self.output_mp4);
                    format!("wav write failed ({err}), kept video-only fallback")
                }
            }
        } else {
            "skipped (0 frames)".to_owned()
        };

        println!(
            "[capture] Encoded {} frames ({:.1}s @ {} fps) in {:.2}s ({:.1} capture fps) | audio: {} -> {} (video_status={:?})",
            self.captured_frames,
            duration_secs,
            self.fps,
            elapsed,
            f64::from(self.captured_frames) / elapsed.max(0.001),
            mux_msg,
            self.output_mp4.display(),
            status.map(|s| s.code())
        );
    }
}

impl Drop for OffscreenCapture {
    fn drop(&mut self) {
        self.finalize();
    }
}

pub fn request_capture_frame(
    mut commands: Commands,
    mut cap: ResMut<OffscreenCapture>,
    textures: Res<ProceduralTextures>,
    asset_server: Res<AssetServer>,
) {
    if cap.finished || cap.in_flight {
        return;
    }
    if !cap.scene_ready {
        let loaded = textures.all_critical_loaded(&asset_server);
        let elapsed = cap.started_at.elapsed();
        if !loaded && elapsed < Duration::from_secs(35) {
            return;
        }
        if !cap.assets_loaded_logged {
            cap.assets_loaded_logged = true;
            println!(
                "[capture] Asset barrier cleared (all_loaded={loaded}) at {:.2}s; draining {} GPU upload settle frames",
                elapsed.as_secs_f64(),
                cap.warmup_frames
            );
        }
        if cap.warmup_frames > 0 || elapsed < Duration::from_millis(1200) {
            cap.warmup_frames = cap.warmup_frames.saturating_sub(1);
            return;
        }
    }
    if cap.captured_frames >= cap.total_frames {
        return;
    }
    let tex = cap.target.clone();
    cap.in_flight = true;
    commands
        .spawn(ReadbackOnce::texture(tex))
        .observe(on_readback_complete);
}

fn on_readback_complete(
    mut event: On<ReadbackComplete>,
    mut cap: ResMut<OffscreenCapture>,
    mut commands: Commands,
    mut exit: MessageWriter<AppExit>,
) {
    commands.entity(event.entity).try_despawn();
    let (w, h) = (cap.width, cap.height);
    let mut data = std::mem::take(&mut event.data);
    if let Err(err) = unpad_rgba(&mut data, w, h) {
        eprintln!("[capture] {err}");
        cap.finalize();
        exit.write(AppExit::error());
        return;
    }
    if !cap.scene_ready {
        // Require rich quantized color diversity across a 7x5 central grid so floating UI labels
        // drawn over a flat sky-blue ClearColor can never prematurely trigger frame 0 capture.
        let mut buckets: Vec<u16> = Vec::with_capacity(35);
        for gy in 0..5usize {
            let sy = (h as usize * (26 + gy * 11)) / 100;
            for gx in 0..7usize {
                let sx = (w as usize * (14 + gx * 11)) / 100;
                let p = (sy * w as usize + sx) * 4;
                let key = (u16::from(data[p] >> 4) << 8)
                    | (u16::from(data[p + 1] >> 4) << 4)
                    | u16::from(data[p + 2] >> 4);
                if !buckets.contains(&key) {
                    buckets.push(key);
                }
            }
        }
        if buckets.len() >= 14 || cap.started_at.elapsed() >= Duration::from_secs(40) {
            cap.scene_ready = true;
            cap.started_at = Instant::now();
        }
        cap.in_flight = false;
        return;
    }
    if let Some(stdin) = cap.ffmpeg_stdin.as_mut()
        && let Err(err) = stdin.write_all(&data)
    {
        eprintln!("[capture] ffmpeg write failed: {err}");
        cap.finalize();
        exit.write(AppExit::error());
        return;
    }
    if let Some((filename, frame_idx)) = cap.pending_keyframe.take() {
        let path = cap.frames_dir.join(&filename);
        if let Err(err) = save_png(&path, w, h, &data) {
            eprintln!("[capture] png save failed ({}): {err}", path.display());
        } else {
            cap.saved_keyframes
                .push(format!("{filename} @ frame {frame_idx}"));
        }
    }
    cap.captured_frames += 1;
    cap.in_flight = false;
    if cap.captured_frames >= cap.total_frames {
        cap.finalize();
        exit.write(AppExit::Success);
    }
}

fn save_png(path: &Path, width: u32, height: u32, rgba: &[u8]) -> Result<(), String> {
    let img = image::RgbaImage::from_raw(width, height, rgba.to_vec())
        .ok_or_else(|| "invalid RGBA buffer size".to_owned())?;
    img.save(path).map_err(|e| e.to_string())
}

fn unpad_rgba(data: &mut Vec<u8>, width: u32, height: u32) -> Result<(), String> {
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
