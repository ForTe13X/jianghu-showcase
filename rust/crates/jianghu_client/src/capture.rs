//! Client offscreen capture bridge over the shared `jianghu_capture` crate.
//!
//! Binds `ShowcaseAudioRecorder`, `ProceduralTextures`, `FrameSimDelta`, and
//! `LifetimeTrackRecorder` without duplicating FFmpeg encoder or GPU readback logic.
mod encoder;
#[cfg(test)]
mod tests;

use crate::{
    audio_synth::ShowcaseAudioRecorder, textures::ProceduralTextures,
    track_qa::LifetimeTrackRecorder,
};
use bevy::{
    prelude::*,
    render::gpu_readback::{ReadbackComplete, ReadbackOnce},
};
pub use jianghu_capture::{CAPTURE_HEIGHT, CAPTURE_WIDTH, verify_adapter};
use std::{
    path::{Path, PathBuf},
    time::Instant,
};

impl jianghu_capture::AudioCaptureSink for ShowcaseAudioRecorder {
    fn write_wav(&self, path: &Path, duration_secs: f32) -> Result<usize, String> {
        ShowcaseAudioRecorder::write_wav(self, path, duration_secs)
    }
}

pub type OffscreenCapture = jianghu_capture::OffscreenCapture<ShowcaseAudioRecorder>;

/// Convenience constructor preserving the 7-argument client call site.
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

pub fn request_capture_frame(
    mut commands: Commands,
    cameras: Query<&Projection, crate::PlayCamera>,
    mut cap: ResMut<OffscreenCapture>,
    textures: Res<ProceduralTextures>,
    asset_server: Res<AssetServer>,
    mut exit: MessageWriter<AppExit>,
) {
    if cap.finished {
        return;
    }
    if let Err(error) = cap.check_frame_deadlines() {
        exit.write(cap.abort(&error));
        return;
    }
    if cap.in_flight.is_some() {
        return;
    }
    if !cap.scene_ready {
        if !textures.all_critical_loaded(&asset_server) {
            return;
        }
        if !cap.drain_startup_warmup() {
            return;
        }
    }
    // This runs after recording the current step. During the hold
    // dt=0 and the director, trace and soundtrack cannot advance.
    if cap.scene_ready && cap.has_review_view() {
        let Ok(projection) = cameras.single() else {
            exit.write(cap.abort("review requires one active game projection"));
            return;
        };
        cap.observe_projection(matches!(projection, Projection::Perspective(_)));
    }
    cap.in_flight = Some(Instant::now());
    commands
        .spawn(ReadbackOnce::texture(cap.target.clone()))
        .observe(on_readback_complete);
}

fn on_readback_complete(
    mut event: On<ReadbackComplete>,
    mut cap: ResMut<OffscreenCapture>,
    mut track: ResMut<LifetimeTrackRecorder>,
    mut commands: Commands,
    mut exit: MessageWriter<AppExit>,
) {
    commands.entity(event.entity).try_despawn();
    if cap.finished {
        return;
    }
    match cap.accept(std::mem::take(&mut event.data), |frames| {
        track.finish_capture(frames)
    }) {
        Err(err) => {
            exit.write(cap.abort(&err));
        }
        Ok(()) if cap.finished => {
            exit.write(AppExit::Success);
        }
        Ok(()) => {}
    }
}
