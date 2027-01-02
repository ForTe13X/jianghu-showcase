//! Client offscreen capture bridge over the shared `jianghu_capture` crate.
//!
//! Binds `ShowcaseAudioRecorder`, `ProceduralTextures`, `FrameSimDelta`, `PlayCamera`, and
//! `LifetimeTrackRecorder` onto `jianghu_capture`'s W13-4 3-slot ping-pong ring buffer,
//! `--qa-probe-fast` selective GPU prober, and FFmpeg H.264/AAC pipeline without duplicating
//! readback or encoder logic.
mod encoder;
#[cfg(test)]
mod tests;

use crate::{
    audio_synth::ShowcaseAudioRecorder, textures::ProceduralTextures,
    track_qa::LifetimeTrackRecorder,
};
use bevy::{
    anti_alias::taa::TemporalAntiAliasing,
    camera::RenderTarget,
    prelude::*,
    render::gpu_readback::{ReadbackComplete, ReadbackOnce},
};
pub use jianghu_capture::{
    CAPTURE_HEIGHT, CAPTURE_WIDTH, CapturePipelineState, FastProbePlan, ReadbackJob, verify_adapter,
};
use std::path::{Path, PathBuf};

// Rust can report the entire host even in a one-CPU Windows Job.
// Keep an unguarded capture bounded too. Bevy still needs at least
// one thread in each of the IO, async and compute pools.
fn worker_budget(parallelism: Option<usize>, affinity: Option<usize>) -> usize {
    let host = parallelism.unwrap_or(4);
    host.min(affinity.unwrap_or(host)).clamp(1, 8)
}

pub(super) fn pool_options() -> bevy::app::TaskPoolOptions {
    let parallelism = std::thread::available_parallelism().ok().map(|n| n.get());
    let affinity = jianghu_capture::process_affinity_count();
    let count = worker_budget(parallelism, affinity);
    eprintln!("[capture] Worker budget {count}, detected {parallelism:?}, affinity {affinity:?}");
    bevy::app::TaskPoolOptions::with_num_threads(count)
}

impl jianghu_capture::AudioCaptureSink for ShowcaseAudioRecorder {
    fn write_cues(&self, path: &Path, frames: u32, fps: u32) -> Result<(), String> {
        self.save_cues(path, frames, fps)
    }

    fn write_wav(&self, path: &Path, duration_secs: f32) -> Result<usize, String> {
        ShowcaseAudioRecorder::write_wav(self, path, duration_secs)
    }
}

pub type OffscreenCapture = jianghu_capture::OffscreenCapture<ShowcaseAudioRecorder>;

/// Convenience constructor preserving the 7-argument client MP4 capture call site.
pub fn start_client_capture(
    images: &mut Assets<Image>,
    output_mp4: PathBuf,
    frames_dir: PathBuf,
    width: u32,
    height: u32,
    fps: u32,
    total_frames: u32,
) -> Result<OffscreenCapture, String> {
    OffscreenCapture::start(
        images,
        output_mp4,
        frames_dir,
        width,
        height,
        fps,
        total_frames,
        ShowcaseAudioRecorder::new(),
    )
}

/// Convenience constructor for client `--qa-probe-fast` offscreen capture (zero FFmpeg dep).
pub fn start_client_fast_probe(
    images: &mut Assets<Image>,
    frames_dir: PathBuf,
    width: u32,
    height: u32,
    fps: u32,
    total_frames: u32,
) -> Result<OffscreenCapture, String> {
    OffscreenCapture::start_fast_probe(
        images,
        frames_dir,
        width,
        height,
        fps,
        total_frames,
        ShowcaseAudioRecorder::new(),
    )
}

// AnimationPlugin advances players and cross-fades in PostUpdate using Time.
// TimePlugin refreshes the generic clock from the wall clock every First.
// Replace it only for the offscreen presentation pass. Keep real deadlines
// on Instant and hold the pose while a GPU readback is pending.
pub fn sync_animation_time(
    step: Res<crate::FrameSimDelta>,
    mut sample_time: Local<Time>,
    mut time: ResMut<Time>,
) {
    jianghu_capture::sync_animation_time_secs(step.seconds, &mut sample_time, &mut time);
}

/// Wave-13 (W13-4): Pre-visibility camera activation & 3-slot `RenderTarget` selection.
#[allow(clippy::type_complexity)]
pub fn prepare_capture_camera(
    cameras: Query<
        (
            &mut Camera,
            &mut RenderTarget,
            &Projection,
            Option<&mut TemporalAntiAliasing>,
        ),
        crate::PlayCamera,
    >,
    cap: ResMut<OffscreenCapture>,
    pipe_opt: Option<ResMut<CapturePipelineState>>,
) {
    jianghu_capture::prepare_capture_camera_for(cameras, cap, pipe_opt);
}

#[allow(clippy::too_many_arguments)]
pub fn request_capture_frame(
    mut commands: Commands,
    cameras: Query<&Projection, crate::PlayCamera>,
    mut cap: ResMut<OffscreenCapture>,
    mut pipe_opt: Option<ResMut<CapturePipelineState>>,
    mut track_opt: Option<ResMut<LifetimeTrackRecorder>>,
    textures: Option<Res<ProceduralTextures>>,
    asset_server: Option<Res<AssetServer>>,
    mut exit: MessageWriter<AppExit>,
) {
    let critical_assets_ready = textures
        .as_deref()
        .zip(asset_server.as_deref())
        .is_some_and(|(t, a)| t.all_critical_loaded(a));
    let camera_perspective = cameras
        .single()
        .ok()
        .map(|p| matches!(p, Projection::Perspective(_)));
    let (readback_req, exit_code) = jianghu_capture::submit_capture_tick(
        &mut cap,
        pipe_opt.as_deref_mut(),
        critical_assets_ready,
        camera_perspective,
        |frames| {
            if let Some(tr) = track_opt.as_deref_mut() {
                tr.finish_capture(frames)
            } else {
                Ok(())
            }
        },
    );
    if let Some((target, job)) = readback_req {
        commands
            .spawn((ReadbackOnce::texture(target), job))
            .observe(on_readback_complete);
    }
    if let Some(code) = exit_code {
        exit.write(code);
    }
}

#[allow(clippy::too_many_arguments)]
fn on_readback_complete(
    mut event: On<ReadbackComplete>,
    jobs: Query<&ReadbackJob>,
    mut cap: ResMut<OffscreenCapture>,
    mut pipe_opt: Option<ResMut<CapturePipelineState>>,
    mut track_opt: Option<ResMut<LifetimeTrackRecorder>>,
    npc_rom_buf: Option<Res<crate::loco_sota::NpcRomTelemetryBuffer>>,
    mut npc_rom_target: Option<ResMut<crate::NpcRomTelemetryFlushTarget>>,
    mut clip_target: Option<ResMut<crate::ClipAuditTelemetryFlushTarget>>,
    sim_res: Option<Res<crate::SimRes>>,
    mut commands: Commands,
    mut exit: MessageWriter<AppExit>,
) {
    let job = jobs.get(event.entity).cloned().ok();
    commands.entity(event.entity).try_despawn();
    let data = std::mem::take(&mut event.data);
    if let Some(code) = jianghu_capture::handle_readback_complete(
        data,
        job,
        &mut cap,
        pipe_opt.as_deref_mut(),
        |frames, require_track| {
            // Wave-25 Pass-3 (`P3-5`): Flush `clip_audit_telemetry.jsonl` unconditionally BEFORE
            // `AppExit` for ALL showcases (including `--qinggong-climb-showcase` & `--sota-vfx-showcase`)!
            let mut flushed_clip = false;
            if let Some(ref mut ct) = clip_target
                && !ct.flushed
                && let Some(sim) = sim_res.as_deref()
                && crate::flush_clip_audit_telemetry_to_path(&ct.path, &sim.0)
            {
                ct.flushed = true;
                flushed_clip = true;
            }
            // Flush Wave-24 Contract C `npc_rom_telemetry.jsonl` & fallback `clip_audit_telemetry.jsonl`
            // deterministically alongside `track_log.jsonl` / `loco_telemetry.jsonl` right before exit!
            if let Some(ref mut tgt) = npc_rom_target
                && !tgt.flushed
                && let Some(buf) = npc_rom_buf.as_deref()
            {
                if let Some(parent) = tgt.path.parent() {
                    let _ = std::fs::create_dir_all(parent);
                }
                match buf.write_jsonl(&tgt.path) {
                    Ok(n) => {
                        tgt.flushed = true;
                        println!(
                            "[npc_rom_telemetry] flushed {n} rows to {}",
                            tgt.path.display()
                        );
                    }
                    Err(err) => eprintln!("[npc_rom_telemetry] flush warning: {err}"),
                }
                if !flushed_clip && let Some(sim) = sim_res.as_deref() {
                    crate::flush_clip_audit_telemetry_beside(&tgt.path, &sim.0);
                }
            }
            if let Some(tr) = track_opt.as_deref_mut() {
                tr.finish_capture(frames)
            } else if require_track {
                Err("missing LifetimeTrackRecorder for single-slot accept".into())
            } else {
                Ok(())
            }
        },
    ) {
        exit.write(code);
    }
}
