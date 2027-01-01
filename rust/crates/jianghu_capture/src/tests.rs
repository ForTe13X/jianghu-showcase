//! Pure encoder, GPU readback, 3-slot ring buffer, `--qa-probe-fast`, readiness, and
//! deterministic clock unit tests (zero `jianghu_sim` dep).
use super::*;
use std::{
    io::Write,
    sync::atomic::{AtomicU64, Ordering},
};

pub(crate) struct Scratch(pub(crate) PathBuf);

impl Scratch {
    pub(crate) fn new() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let root = std::env::temp_dir().join(format!(
            "jianghu-capture-core-test-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&root).unwrap();
        Self(root)
    }

    pub(crate) fn output(&self) -> PathBuf {
        self.0.join("previous good 清河.mp4")
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        fn remove_tree(dir: &Path) {
            if let Ok(entries) = fs::read_dir(dir) {
                for entry in entries.flatten() {
                    let path = entry.path();
                    if entry.file_type().is_ok_and(|t| t.is_dir()) {
                        remove_tree(&path);
                    } else {
                        let _ = fs::remove_file(&path);
                    }
                }
            }
            let _ = fs::remove_dir(dir);
        }
        remove_tree(&self.0);
    }
}

struct SilentWavSink;

impl AudioCaptureSink for SilentWavSink {
    fn write_wav(&self, path: &Path, duration_secs: f32) -> Result<usize, String> {
        let sample_rate: u32 = 48_000;
        let samples = ((duration_secs.max(0.05)) * sample_rate as f32).round() as usize;
        let data_bytes = (samples * 4) as u32;
        let riff_size = 36 + data_bytes;
        let mut f = fs::File::create(path).map_err(|e| format!("create wav: {e}"))?;
        f.write_all(b"RIFF").unwrap();
        f.write_all(&riff_size.to_le_bytes()).unwrap();
        f.write_all(b"WAVEfmt ").unwrap();
        f.write_all(&16u32.to_le_bytes()).unwrap();
        f.write_all(&1u16.to_le_bytes()).unwrap();
        f.write_all(&2u16.to_le_bytes()).unwrap();
        f.write_all(&sample_rate.to_le_bytes()).unwrap();
        f.write_all(&(sample_rate * 4).to_le_bytes()).unwrap();
        f.write_all(&4u16.to_le_bytes()).unwrap();
        f.write_all(&16u16.to_le_bytes()).unwrap();
        f.write_all(b"data").unwrap();
        f.write_all(&data_bytes.to_le_bytes()).unwrap();
        // Non-zero deterministic 440 Hz stereo sine tone so FFmpeg `-af loudnorm` stays finite.
        let mut pcm = Vec::with_capacity(data_bytes as usize);
        for i in 0..samples {
            let phase = (i as f32 / sample_rate as f32) * std::f32::consts::TAU * 440.0;
            let sample = (phase.sin() * 0.18 * f32::from(i16::MAX)).round() as i16;
            let bytes = sample.to_le_bytes();
            pcm.extend_from_slice(&bytes);
            pcm.extend_from_slice(&bytes);
        }
        f.write_all(&pcm).unwrap();
        Ok(1)
    }
}

fn pixels(w: u32, h: u32) -> Vec<u8> {
    let mut data = vec![0; (w * h * 4) as usize];
    for (i, rgba) in data.chunks_exact_mut(4).enumerate() {
        let x = i as u32 % w;
        let y = i as u32 / w;
        rgba.copy_from_slice(&[(255 * x / w) as u8, (255 * y / h) as u8, 96, 255]);
    }
    data
}

fn scene_has_detail(data: &[u8], w: u32, h: u32) -> bool {
    FrameDetail::measure(data, w, h).ready()
}

#[test]
fn capture_pose_clock_ignores_wall_delays_and_duplicate_updates() {
    let mut app = App::new();
    app.init_resource::<Time>()
        .init_resource::<CaptureStepDelta>()
        .add_systems(PostUpdate, sync_animation_time);
    let mut expected = 0.0_f32;
    for ticks in [0, 0, 2, 0, 0, 2, 1, 0, 5] {
        let step = ticks as f32 / 60.0;
        app.world_mut().resource_mut::<CaptureStepDelta>().seconds = step;
        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(Duration::from_millis(750));
        app.update();
        expected += step;
        let clock = app.world().resource::<Time>();
        assert!((clock.delta_secs() - step).abs() < 1e-6);
        assert!((clock.elapsed_secs() - expected).abs() < 1e-6);
    }
}

#[test]
fn requested_adapter_must_match_the_renderer() {
    assert!(verify_adapter("NVIDIA GeForce RTX 4090", Some("rtx 4090")).is_ok());
    assert!(verify_adapter("Integrated Adapter", Some("RTX 4090")).is_err());
    assert!(verify_adapter("Software", Some("RTX 4090")).is_err());
    assert!(verify_adapter("Default GPU", None).is_ok());
}

#[test]
fn readiness_distinguishes_a_clear_field_with_isolated_ink_from_a_scene() {
    let (w, h) = (640, 360);
    let mut sparse = vec![0; w * h * 4];
    let mut scene = pixels(w as u32, h as u32);
    for y in 0..5 {
        for x in 0..7 {
            let p = (((26 + 11 * y) * h / 100) * w + (14 + 11 * x) * w / 100) * 4;
            let key = 1 + y * 7 + x;
            sparse[p..p + 4].copy_from_slice(&[
                (key % 16 * 16) as u8,
                (key / 16 * 16) as u8,
                160,
                255,
            ]);
            scene[p..p + 4].fill(0);
        }
    }
    let detail = |buf: &[u8]| FrameDetail::measure(buf, w as u32, h as u32);
    let isolated = detail(&sparse);
    let actual = detail(&scene);
    assert!(isolated.sparse >= 14);
    assert!(actual.sparse < 14);
    assert!(!isolated.ready());
    assert!(actual.ready());
}

#[test]
fn readiness_rejects_detail_confined_to_a_single_panel() {
    let mut image = pixels(640, 360);
    for y in 0..360 {
        for x in 0..640 {
            if x >= 320 || y >= 180 {
                let p = (640 * y + x) * 4;
                image[p..p + 4].fill(0);
            }
        }
    }
    let stats = FrameDetail::measure(&image, 640, 360);
    assert_eq!(stats.quarters, 1);
    assert!(!stats.ready());
}

#[test]
fn each_projection_requires_consecutive_views_and_has_a_local_deadline() {
    let start = Instant::now();
    let mut view = ReviewView::new(start);
    assert!(!view.select(false, start));
    for i in 1..=LENS_SAMPLES {
        assert_eq!(view.accept(true, start).unwrap(), i == LENS_SAMPLES);
    }
    let cut = start + READY_LIMIT * 5;
    assert!(view.select(true, cut));
    for _ in 0..2 {
        for _ in 1..LENS_SAMPLES {
            assert!(!view.accept(true, cut).unwrap());
        }
        assert!(!view.accept(false, cut).unwrap());
    }
    assert!(!view.select(true, cut + READY_LIMIT));
    assert!(view.accept(true, cut + READY_LIMIT).is_err());
}

#[test]
fn readiness_requires_scene_detail_and_bounded_time() {
    let flat = vec![0; 64 * 48 * 4];
    assert!(!scene_has_detail(&flat, 64, 48));
    assert!(scene_has_detail(&pixels(64, 48), 64, 48));
    assert!(check_deadlines(false, READY_LIMIT, None).is_err());
    assert!(check_deadlines(true, READY_LIMIT, Some(READBACK_LIMIT)).is_err());
    assert!(check_deadlines(true, READY_LIMIT * 10, Some(Duration::ZERO)).is_ok());
}

#[test]
fn readback_checks_row_alignment_and_size() {
    let mut data = vec![0; 512];
    data[256..260].copy_from_slice(&[9, 8, 7, 6]);
    unpad_rgba(&mut data, 1, 2).unwrap();
    assert_eq!(data, [0, 0, 0, 0, 9, 8, 7, 6]);
    unpad_rgba(&mut data, 1, 2).unwrap();
    data.pop();
    assert!(unpad_rgba(&mut data, 1, 2).is_err());
}

#[test]
fn bad_keyframe_and_readback_abort_before_spawning_an_encoder() {
    let scratch = Scratch::new();
    fs::write(scratch.output(), b"keep").unwrap();
    let mut cap = OffscreenCapture::new_for_test(
        4,
        2,
        30,
        1,
        scratch.0.clone(),
        scratch.output(),
        scratch.0.join("absent"),
        SilentWavSink,
    );
    assert!(
        cap.accept(vec![], |_| Ok(()))
            .unwrap_err()
            .contains("unsolicited")
    );
    cap.in_flight = Some(Instant::now());
    assert!(cap.accept(vec![], |_| Ok(())).unwrap_err().contains("size"));
    cap.in_flight = Some(Instant::now());
    cap.pending_keyframe = Some(("frame.png".into(), 1));
    assert!(
        cap.accept(pixels(4, 2), |_| Ok(()))
            .unwrap_err()
            .contains("stale")
    );
    cap.in_flight = Some(Instant::now());
    cap.pending_keyframe = Some(("missing/frame.png".into(), 0));
    let error = cap.accept(pixels(4, 2), |_| Ok(())).unwrap_err();
    assert!(error.contains("save keyframe"));
    assert_eq!(cap.abort(&error), AppExit::error());
    assert!(cap.finished && !cap.has_encoder());
    assert_eq!(cap.captured_frames, 0);
    assert_eq!(fs::read(scratch.output()).unwrap(), b"keep");
}

#[test]
#[ignore = "Requires local FFmpeg. Run bevy_dev.ps1 -Action CaptureCheck"]
fn burst_frames_and_mux_publish_cleanly_in_standalone_capture_crate() {
    let scratch = Scratch::new();
    let mut cap = OffscreenCapture::start(
        &mut Assets::default(),
        scratch.output(),
        scratch.0.clone(),
        640,
        360,
        60,
        4,
        SilentWavSink,
    )
    .unwrap();
    let data = pixels(640, 360);
    // Warmup probe transitions scene_ready -> true.
    cap.in_flight = Some(Instant::now());
    cap.accept(data.clone(), |_| Ok(())).unwrap();
    assert!(cap.scene_ready);

    for frame in 0..4 {
        if frame == 0 {
            cap.pending_keyframe = Some(("poc_00.png".into(), frame));
        }
        if frame < 3 {
            cap.pending_burst_frame = Some((format!("qa/burst_00/burst_00_{frame}.png"), frame));
        }
        cap.in_flight = Some(Instant::now());
        cap.accept(data.clone(), |_| Ok(())).unwrap();
    }
    assert!(cap.finished && !cap.has_encoder());
    assert!(scratch.0.join("poc_00.png").is_file());
    for i in 0..3 {
        assert!(
            scratch
                .0
                .join(format!("qa/burst_00/burst_00_{i}.png"))
                .is_file()
        );
    }
    encoder::verify_test_streams(&scratch.output(), &scratch.0.join("decode.txt"), 4);
}

#[test]
#[ignore = "Requires local FFmpeg. Run bevy_dev.ps1 -Action CaptureCheck"]
fn accepted_lens_frames_and_ring_readbacks_share_one_movie_and_report() {
    let scratch = Scratch::new();
    let frames = scratch.0.join("frames").join(".jianghu-run-test");
    let prior = scratch.0.join("playtest_telemetry.json");
    fs::write(&prior, b"previous report").unwrap();
    let mut images = Assets::default();
    let mut cap = OffscreenCapture::start(
        &mut images,
        scratch.output(),
        frames.clone(),
        640,
        360,
        60,
        4,
        SilentWavSink,
    )
    .unwrap();
    let mut pipe =
        CapturePipelineState::new_mp4(&mut images, cap.target.clone(), 640, 360, &frames);
    let data = pixels(640, 360);
    let mut finishes = vec![];
    cap.in_flight = Some(Instant::now());
    assert!(
        handle_readback_complete(
            data.clone(),
            Some(ReadbackJob::WarmupOrReview),
            &mut cap,
            Some(&mut pipe),
            |n, _| {
                finishes.push(n);
                Ok(())
            }
        )
        .is_none()
    );
    assert!(cap.scene_ready);
    assert_eq!(pipe.rendered_gpu_frames, 0);
    cap.warmup_frames = 0;
    cap.start_review_view();
    for frame in 0..4 {
        pipe.mark_frame_stepped(frame);
        cap.observe_projection(frame >= 2);
        cap.pending_keyframe = Some((format!("shot_{frame}.png"), frame));
        cap.pending_burst_frame = Some((format!("qa/burst_00/frame_{frame}.png"), frame));
        // Both the opening frame and the cut must wait, with no submissions for rejected probes.
        let lens = frame == 0 || frame == 2;
        assert_eq!(cap.waiting_for_view(), lens);
        let samples = if lens { LENS_SAMPLES } else { 1 };
        for sample in 0..samples {
            pipe.prepared_tick = Some(if lens {
                PreparedCaptureTick::ReviewViewProbe
            } else {
                PreparedCaptureTick::RenderAndReadback {
                    frame_idx: frame,
                    slot: pipe.free_slot_index().unwrap(),
                    burst_path: None,
                }
            });
            let (request, exit) =
                submit_capture_tick(&mut cap, Some(&mut pipe), true, Some(true), |_| Ok(()));
            assert!(exit.is_none());
            let finished = handle_readback_complete(
                data.clone(),
                Some(request.unwrap().1),
                &mut cap,
                Some(&mut pipe),
                |n, _| {
                    finishes.push(n);
                    Ok(())
                },
            );
            let accepted = sample + 1 == samples;
            let expected = frame + u32::from(accepted);
            assert_eq!(finished, (expected == 4).then_some(AppExit::Success));
            assert_eq!(cap.captured_frames, expected);
            assert_eq!(pipe.submitted_frames, expected);
            assert_eq!(pipe.readback_frames, expected);
            assert_eq!(pipe.rendered_gpu_frames, expected);
            assert_eq!(pipe.stepped_frame, (!accepted).then_some(frame));
            assert_eq!(frames.join(format!("shot_{frame}.png")).is_file(), accepted);
            assert_eq!(
                frames
                    .join(format!("qa/burst_00/frame_{frame}.png"))
                    .is_file(),
                accepted
            );
        }
    }
    assert_eq!(finishes, vec![4]);
    assert_eq!(fs::read(prior).unwrap(), b"previous report");
    let report: serde_json::Value =
        serde_json::from_slice(&fs::read(frames.join("playtest_telemetry.json")).unwrap()).unwrap();
    assert_eq!(report["mode"], "mp4_capture");
    assert_eq!(report["total_frames"], 4);
    assert_eq!(report["readback_frames"], 4);
    assert_eq!(report["rendered_gpu_frames"], 4);
    assert_eq!(report["skipped_gpu_frames"], 0);
    assert_eq!(report["frame_count"], 3); // Frame times measure intervals.
    assert!(report.get("probe_frames").is_none());
    encoder::verify_test_streams(&scratch.output(), &scratch.0.join("decode.txt"), 4);
}

#[test]
fn fast_probe_accounts_for_settle_and_skip_and_propagates_report_failure() {
    let scratch = Scratch::new();
    let frames = scratch.0.join("frames");
    let mut images = Assets::default();
    let mut cap = OffscreenCapture::start_fast_probe(
        &mut images,
        frames.clone(),
        640,
        360,
        30,
        2,
        SilentWavSink,
    )
    .unwrap();
    let plan = FastProbePlan::build(2, &[], &frames);
    let mut pipe = CapturePipelineState::new_fast_probe(
        &mut images,
        cap.target.clone(),
        640,
        360,
        &frames,
        plan,
    )
    .unwrap();
    cap.scene_ready = true;
    cap.warmup_frames = 0;
    let path = scratch.0.join("playtest_telemetry.json");
    fs::create_dir(&path).unwrap();
    for frame in 0..2 {
        pipe.mark_frame_stepped(frame);
        pipe.prepared_tick = Some(if frame == 0 {
            PreparedCaptureTick::FastRenderSettleOnly { frame_idx: frame }
        } else {
            PreparedCaptureTick::FastSkipGpu { frame_idx: frame }
        });
        let (request, exit) =
            submit_capture_tick(&mut cap, Some(&mut pipe), true, Some(true), |_| Ok(()));
        assert!(request.is_none());
        assert_eq!(exit, (frame == 1).then_some(AppExit::error()));
    }
    assert_eq!(pipe.submitted_frames, 2);
    assert_eq!(pipe.rendered_gpu_frames, 1);
    assert_eq!(pipe.readback_frames, 0);
    assert_eq!(pipe.skipped_gpu_frames, 1);
    assert!(cap.finished && !pipe.telemetry_written);
    fs::remove_dir(&path).unwrap();
    pipe.write_playtest_telemetry(&cap).unwrap();
    assert!(pipe.telemetry_written && path.is_file());
    let report: serde_json::Value = serde_json::from_slice(&fs::read(path).unwrap()).unwrap();
    assert_eq!(
        report["probe_frames"],
        serde_json::json!({"rendered":[0], "readback":[]})
    );
}

#[test]
fn retryable_assets_wait_but_bad_shaders_veto_a_final_readback() {
    use CachedPipelineState::{Err as Failed, Queued};
    for state in [
        Queued,
        Failed(ShaderCacheError::ShaderNotLoaded(AssetId::default())),
        Failed(ShaderCacheError::ShaderImportNotYetAvailable),
    ] {
        assert!(pipeline_failure(&state).is_none());
    }
    for error in [
        ShaderCacheError::ProcessShaderError("bad import".to_owned()),
        ShaderCacheError::CreateShaderModule("duplicate binding".to_owned()),
    ] {
        let scratch = Scratch::new();
        let mut images = Assets::default();
        let mut cap = OffscreenCapture::start_fast_probe(
            &mut images,
            scratch.0.join("frames"),
            640,
            360,
            60,
            1,
            SilentWavSink,
        )
        .unwrap();
        cap.in_flight = Some(Instant::now());
        let mut app = App::new();
        app.insert_resource(cap);
        app.world_mut().write_message(AppExit::Success);
        let failure = Failed(error);
        type Probe = OffscreenCapture<SilentWavSink>;
        Probe::reject_render(app.world_mut(), pipeline_failure(&failure).unwrap());
        assert_eq!(app.should_exit(), Some(AppExit::error()));
        let mut probe = app.world_mut().resource_mut::<Probe>();
        assert!(probe.finished && probe.in_flight.is_none());
        assert!(
            handle_readback_complete(Vec::new(), None, &mut probe, None, |_, _| panic!(
                "committed failed exposure"
            ))
            .is_none()
        );
    }
}

#[test]
fn probe_indices_follow_dynamic_exports_in_submission_order() {
    let scratch = Scratch::new();
    let frames = scratch.0.join("frames");
    let mut images = Assets::default();
    let mut cap = OffscreenCapture::start_fast_probe(
        &mut images,
        frames.clone(),
        640,
        360,
        60,
        4,
        SilentWavSink,
    )
    .unwrap();
    let plan = FastProbePlan::build(4, &[], &frames);
    assert_eq!(plan.planned_readback_frames(), 0);
    let mut pipe = CapturePipelineState::new_fast_probe(
        &mut images,
        cap.target.clone(),
        640,
        360,
        &frames,
        plan,
    )
    .unwrap();
    cap.scene_ready = true;
    cap.warmup_frames = 0;
    let mut jobs = Vec::new();
    for frame in 0..4 {
        pipe.mark_frame_stepped(frame);
        pipe.prepared_tick = Some(match frame {
            0 => PreparedCaptureTick::FastSkipGpu { frame_idx: frame },
            1 => PreparedCaptureTick::FastRenderSettleOnly { frame_idx: frame },
            _ => {
                cap.pending_keyframe = Some((format!("dynamic_{frame}.png"), frame));
                PreparedCaptureTick::RenderAndReadback {
                    frame_idx: frame,
                    slot: pipe.free_slot_index().unwrap(),
                    burst_path: None,
                }
            }
        });
        let (request, exit) =
            submit_capture_tick(&mut cap, Some(&mut pipe), true, Some(true), |_| Ok(()));
        assert!(exit.is_none());
        if let Some((_, job)) = request {
            jobs.push(job);
        }
    }
    assert_eq!(jobs.len(), 2);
    assert_eq!(cap.captured_frames, 2);
    assert!(pipe.write_playtest_telemetry(&cap).is_err());
    assert!(!scratch.0.join("playtest_telemetry.json").exists());
    for (i, job) in jobs.into_iter().rev().enumerate() {
        let exit = handle_readback_complete(
            pixels(640, 360),
            Some(job),
            &mut cap,
            Some(&mut pipe),
            |_, _| Ok(()),
        );
        assert_eq!(exit, (i == 1).then_some(AppExit::Success));
    }
    let report: serde_json::Value =
        serde_json::from_slice(&fs::read(scratch.0.join("playtest_telemetry.json")).unwrap())
            .unwrap();
    assert_eq!(
        report["probe_frames"],
        serde_json::json!({"rendered":[1,2,3], "readback":[2,3]})
    );
    assert_eq!(report["skipped_gpu_frames"], 1);
    assert_eq!(report["rendered_gpu_frames"], 3);
    assert_eq!(report["readback_frames"], 2);
    for frame in 2..4 {
        assert!(frames.join(format!("dynamic_{frame}.png")).is_file());
    }
}

#[test]
fn avx2_rgba8_to_rgb24_matches_scalar_bit_exact_across_sizes() {
    for pixel_count in [
        0usize,
        1,
        2,
        3,
        7,
        8,
        9,
        15,
        16,
        17,
        31,
        32,
        33,
        1920 * 4 + 5,
    ] {
        let mut src = vec![0u8; pixel_count * 4];
        for (i, b) in src.iter_mut().enumerate() {
            *b = ((i.wrapping_mul(73).wrapping_add(19)) & 0xFF) as u8;
        }
        let mut dst_simd = vec![0xAAu8; pixel_count * 3];
        let mut dst_scalar = vec![0x55u8; pixel_count * 3];
        pack_rgba8_to_rgb24(&src, &mut dst_simd);
        pack_rgba8_to_rgb24_scalar(&src, &mut dst_scalar);
        assert_eq!(
            dst_simd, dst_scalar,
            "AVX2 RGBA8->RGB24 mismatch at {pixel_count} pixels"
        );
    }
}

#[test]
fn discover_dxc_cached_is_idempotent_and_never_returns_d_drive() {
    let first = discover_dxc_cached().map(Path::to_path_buf);
    let second = discover_dxc_cached().map(Path::to_path_buf);
    assert_eq!(first, second);
    if let Some(p) = first {
        let s = p.to_string_lossy();
        assert!(
            !s.to_ascii_lowercase().starts_with("d:"),
            "DXC discovery must never probe or return D:: {s}"
        );
    }
}

#[test]
fn broadcast_2pass_neg9_dbfs_guarantees_zero_clips_and_target_ceiling() {
    let mut l = vec![0.0_f32; 4_800];
    let mut r = vec![0.0_f32; 4_800];
    for (i, (sl, sr)) in l.iter_mut().zip(r.iter_mut()).enumerate() {
        let t = i as f32 / 48_000.0;
        *sl = (t * 440.0 * std::f32::consts::TAU).sin() * 2.4;
        *sr = (t * 660.0 * std::f32::consts::TAU).sin() * 1.8;
    }
    l[100] = f32::NAN;
    r[200] = f32::INFINITY;
    let stats = normalize_broadcast_2pass_neg9_dbfs(&mut l, &mut r);
    assert_eq!(stats.clipped_samples, 0);
    assert!(
        (stats.normalized_peak_dbfs - BROADCAST_TARGET_PEAK_DBFS).abs() <= 0.05,
        "expected ~-9.0 dBFS, got {:.3} dBFS",
        stats.normalized_peak_dbfs
    );
    assert!(
        l.iter()
            .chain(r.iter())
            .all(|v| v.is_finite() && v.abs() <= BROADCAST_TARGET_PEAK_LINEAR + 1e-5)
    );
}

#[test]
fn w13_fast_probe_plan_marks_keyframe_settle_windows_and_burst_triples() {
    let scratch = Scratch::new();
    let frames_dir = scratch.0.join("frames_guoman");
    let keyframes: Vec<u32> = (0..18).map(|i| 65 + i * 95).collect();
    let plan = FastProbePlan::build(1_800, &keyframes, &frames_dir);
    plan.prepare_burst_dirs(&frames_dir).unwrap();

    // 1. All 18 keyframes + 3x3 burst triples require readback, preceded by 6 TAA settle frames!
    for &kf in &keyframes {
        assert!(
            matches!(
                plan.action_for(kf, false),
                FastProbeAction::RenderAndReadback { .. }
            ),
            "keyframe {kf} must be readback-enabled"
        );
        for settle in kf.saturating_sub(FAST_PROBE_TAA_SETTLE_FRAMES)..kf {
            assert!(
                !matches!(plan.action_for(settle, false), FastProbeAction::SkipGpu),
                "settle frame {settle} before keyframe {kf} must activate GPU"
            );
        }
    }
    for (seg, f0) in [
        ("burst_start_seg", 40u32),
        ("burst_mid_seg", 900u32),
        ("burst_end_seg", 1740u32),
    ] {
        let meta_path = scratch.0.join("qa").join(seg).join("burst_meta.json");
        assert!(meta_path.is_file(), "must create {seg}/burst_meta.json");
        for off in 0..3 {
            let f = f0 + off;
            match plan.action_for(f, false) {
                FastProbeAction::RenderAndReadback {
                    burst_path: Some(p),
                } => {
                    assert!(p.ends_with(format!("frame_{f:04}.png")));
                }
                other => panic!("burst frame {f} must request burst readback, got {other:?}"),
            }
        }
    }
    // 2. Total GPU renders must slash ~5,460 -> <= 165 (~35x-40x fewer GPU renders)!
    let planned_gpu = plan.planned_gpu_render_frames();
    assert!(
        (120..=165).contains(&planned_gpu),
        "1,800-frame fast-probe GPU renders must stay in 120..=165 (got {planned_gpu})"
    );
    // 3. Dynamic keyframe override always promotes a skipped frame to RenderAndReadback.
    assert_eq!(plan.action_for(10, false), FastProbeAction::SkipGpu);
    assert!(matches!(
        plan.action_for(10, true),
        FastProbeAction::RenderAndReadback { .. }
    ));
    // 4. Atomic staging dir under frames/ unwraps cleanly to canonical suite root.
    let staged = frames_dir.join(".jianghu-run-abc123");
    assert_eq!(resolve_suite_root(&staged), scratch.0);
}

#[test]
fn w13_capture_pipeline_pauses_camera_while_in_flight_and_resets_taa_on_wake() {
    let scratch = Scratch::new();
    let frames_dir = scratch.0.join("frames_guoman");
    let mut images = Assets::<Image>::default();
    let mut cap = OffscreenCapture::start_fast_probe(
        &mut images,
        frames_dir.clone(),
        640,
        360,
        30,
        12,
        SilentWavSink,
    )
    .unwrap();
    let mut pipe =
        CapturePipelineState::new_mp4(&mut images, cap.target.clone(), 640, 360, &frames_dir);
    let mut cam = Camera::default();
    let mut taa = TemporalAntiAliasing { reset: false };

    // 1. Pausing camera while readback is in flight sets `is_active = false` & `camera_paused = true`
    pipe.set_camera_active(&mut cam, Some(&mut taa), false);
    assert!(!cam.is_active && pipe.camera_paused);
    assert!(!taa.reset);

    // 2. Resuming camera flips `is_active = true` AND sets `taa.reset = true` cleanly
    pipe.set_camera_active(&mut cam, Some(&mut taa), true);
    assert!(cam.is_active && !pipe.camera_paused);
    assert!(taa.reset, "waking from camera pause must reset TAA history");

    // 3. 3-slot ring buffer allows 3 concurrent in-flight frames with 0 stalls, then blocks on 4th
    cap.scene_ready = true;
    cap.warmup_frames = 0;
    assert!(pipe.can_step_sim(&cap));
    let s0 = pipe.alloc_slot(Instant::now()).unwrap();
    let s1 = pipe.alloc_slot(Instant::now()).unwrap();
    let s2 = pipe.alloc_slot(Instant::now()).unwrap();
    assert_ne!(s0, s1);
    assert_ne!(s1, s2);
    assert_eq!(pipe.in_flight_slot_count(), 3);
    assert!(!pipe.can_step_sim(&cap));
    pipe.clear_slot_busy_for_test(s0);
    assert!(pipe.can_step_sim(&cap));

    // 4. Host-load telemetry writes schema-compatible `playtest_telemetry.json`
    let load = compute_host_load_window(
        SystemCpuTicks {
            idle: 100,
            total: 200,
        },
        0,
        SystemCpuTicks {
            idle: 130,
            total: 300,
        },
        2,
    );
    assert!((load.host_cpu_pct - 70.0).abs() < 0.2);
    assert_eq!(load.concurrent_rustc_count, 2);
    assert!(load.host_contended);

    let mut at = Instant::now();
    for frame in 0..12 {
        at += Duration::from_millis([12, 14, 16, 42][frame % 4]);
        pipe.record_submission(frame as u32, Submission::Readback(at))
            .unwrap();
    }
    pipe.write_playtest_telemetry(&cap).unwrap();
    let tel_path = scratch.0.join("playtest_telemetry.json");
    let raw = fs::read_to_string(&tel_path).unwrap();
    let v: serde_json::Value = serde_json::from_str(&raw).unwrap();
    assert_eq!(v["rendered_gpu_frames"].as_u64(), Some(12));
    assert_eq!(v["frame_time_p95_us"].as_u64(), Some(42_000));
    assert!(v["host_cpu_pct"].is_number());
    assert!(v["concurrent_rustc_count"].is_number());
    assert!(v["host_contended"].is_boolean());
}

#[test]
fn w13_fast_probe_executes_without_ffmpeg_and_writes_keyframes_bursts_and_telemetry() {
    let scratch = Scratch::new();
    let frames_dir = scratch.0.join("frames_guoman");
    let mut images = Assets::<Image>::default();
    let mut cap = OffscreenCapture::start_fast_probe(
        &mut images,
        frames_dir.clone(),
        640,
        360,
        30,
        10,
        SilentWavSink,
    )
    .unwrap();
    cap.started_at = Instant::now() - Duration::from_secs(2);
    let updates = cap.warmup_frames;
    let plan = FastProbePlan::build(10, &[2, 9], &frames_dir);
    let pipe = CapturePipelineState::new_fast_probe(
        &mut images,
        cap.target.clone(),
        640,
        360,
        &frames_dir,
        plan,
    )
    .unwrap();

    // Exercise the real wake before culling. Count down all upload
    // updates and draw the settle window before the first detail check.
    let mut app = App::new();
    app.insert_resource(cap)
        .insert_resource(pipe)
        .add_systems(Update, prepare_capture_camera_for::<SilentWavSink, ()>);
    let eye = app
        .world_mut()
        .spawn((
            Camera::default(),
            RenderTarget::default(),
            Projection::default(),
        ))
        .id();
    let mut drawn = 0;
    for remaining in (0..=updates).rev() {
        app.update();
        let active = app.world().get::<Camera>(eye).unwrap().is_active;
        let (request, exit) = app.world_mut().resource_scope(
            |world, mut cap: Mut<OffscreenCapture<SilentWavSink>>| {
                let mut pipe = world.resource_mut::<CapturePipelineState>();
                assert!(!pipe.can_step_sim(&cap));
                submit_capture_tick(&mut cap, Some(&mut pipe), true, Some(true), |_| {
                    panic!("premature publication")
                })
            },
        );
        assert!(exit.is_none());
        assert_eq!(request.is_some(), remaining == 0);
        if active {
            drawn += 1;
        }
    }
    assert_eq!(drawn, FAST_PROBE_TAA_SETTLE_FRAMES + 1);
    let mut cap = app
        .world_mut()
        .remove_resource::<OffscreenCapture<SilentWavSink>>()
        .unwrap();
    let mut pipe = app
        .world_mut()
        .remove_resource::<CapturePipelineState>()
        .unwrap();
    cap.accept(pixels(640, 360), |_| panic!("startup advanced movie"))
        .unwrap();
    assert!(cap.scene_ready && cap.captured_frames == 0);

    let rgba = vec![180u8; 640 * 360 * 4];
    // The real submission ledger is ordered even when a callback arrives early.
    for frame in 0..10 {
        let action = match pipe.fast_probe.as_ref().unwrap().action_for(frame, false) {
            FastProbeAction::SkipGpu => Submission::Skip,
            FastProbeAction::RenderSettleOnly => Submission::Settle(Instant::now()),
            FastProbeAction::RenderAndReadback { .. } => Submission::Readback(Instant::now()),
        };
        pipe.record_submission(frame, action).unwrap();
    }
    // Feed frames 0..10 (including out-of-order readback arrival for 9 before 8)
    for f in [0u32, 1, 2, 3, 4, 5, 6, 7, 9, 8] {
        let kf = if f == 2 {
            Some("living_01.png".to_owned())
        } else if f == 9 {
            Some("living_02.png".to_owned())
        } else {
            None
        };
        let burst_path = pipe
            .fast_probe
            .as_ref()
            .and_then(|p| p.burst_path_for(f))
            .map(Path::to_path_buf);
        if kf.is_some() || burst_path.is_some() {
            pipe.completed_frames.insert(
                f,
                CompletedCaptureFrame {
                    data: Some(rgba.clone()),
                    keyframe: kf,
                    burst_path,
                    extra_burst_path: None,
                },
            );
        } else {
            pipe.completed_frames
                .insert(f, CompletedCaptureFrame::skipped());
        }
    }
    pipe.drain_completed(&mut cap, |_| Ok(())).unwrap();
    assert!(cap.finished);
    assert_eq!(cap.captured_frames, 10);
    assert!(frames_dir.join("living_01.png").is_file());
    assert!(frames_dir.join("living_02.png").is_file());
    assert!(scratch.0.join("playtest_telemetry.json").is_file());
    let report: serde_json::Value =
        serde_json::from_slice(&fs::read(scratch.0.join("playtest_telemetry.json")).unwrap())
            .unwrap();
    assert_eq!(
        report["probe_frames"]["readback"],
        serde_json::json!([0, 1, 2, 5, 6, 7, 8, 9])
    );
}

#[test]
fn w13_three_slot_mp4_preserves_pending_burst_frames_and_out_of_order_drain() {
    let scratch = Scratch::new();
    let frames_dir = scratch.0.join("frames");
    let mut images = Assets::<Image>::default();
    let mut cap = OffscreenCapture::start_fast_probe(
        &mut images,
        frames_dir.clone(),
        640,
        360,
        60,
        3,
        SilentWavSink,
    )
    .unwrap();
    cap.scene_ready = true;
    cap.warmup_frames = 0;

    let mut pipe =
        CapturePipelineState::new_mp4(&mut images, cap.target.clone(), 640, 360, &frames_dir);
    let mut jobs = Vec::new();
    for frame in 0..3u32 {
        pipe.mark_frame_stepped(frame);
        if frame == 0 {
            cap.pending_keyframe = Some(("sota_vfx_00.png".to_owned(), frame));
        }
        cap.pending_burst_frame = Some((format!("qa/burst_00/frame_{frame:04}.png"), frame));
        let slot = pipe.free_slot_index().expect("3-slot ring must have room");
        pipe.prepared_tick = Some(PreparedCaptureTick::RenderAndReadback {
            frame_idx: frame,
            slot,
            burst_path: None,
        });
        let (req, exit_code) =
            submit_capture_tick(&mut cap, Some(&mut pipe), true, Some(true), |_| Ok(()));
        assert!(exit_code.is_none());
        let (_, job) = req.expect("RenderAndReadback must emit ReadbackJob");
        jobs.push(job);
    }
    assert_eq!(pipe.in_flight_slot_count(), 3);
    assert!(cap.pending_burst_frame.is_none());

    // Switch pipe into fast-probe drain mode just to verify PNG output & out-of-order ordering
    // without spawning FFmpeg in unit test; all 3 burst_path values came from `pending_burst_frame`!
    pipe.fast_probe = Some(FastProbePlan::build(3, &[], &frames_dir));
    let rgba = pixels(640, 360);
    let mut final_exit = None;
    for idx in [2usize, 0, 1] {
        let code = handle_readback_complete(
            rgba.clone(),
            Some(jobs[idx].clone()),
            &mut cap,
            Some(&mut pipe),
            |_, _| Ok(()),
        );
        if code.is_some() {
            final_exit = code;
        }
    }
    assert_eq!(final_exit, Some(AppExit::Success));
    assert!(cap.finished);
    assert_eq!(cap.captured_frames, 3);
    assert!(frames_dir.join("sota_vfx_00.png").is_file());
    for f in 0..3u32 {
        assert!(
            frames_dir
                .join(format!("qa/burst_00/frame_{f:04}.png"))
                .is_file(),
            "3-slot pipelined capture must publish qa/burst_00/frame_{f:04}.png"
        );
    }
}

#[test]
fn camera_holds_explain_every_missing_interval_in_publication_order() {
    let scratch = Scratch::new();
    let frames = scratch.0.join("frames");
    let mut images = Assets::default();
    let mut cap = OffscreenCapture::start_fast_probe(
        &mut images,
        frames.clone(),
        16,
        16,
        60,
        5,
        SilentWavSink,
    )
    .unwrap();
    cap.scene_ready = true;
    cap.warmup_frames = 0;
    let mut pipe = CapturePipelineState::new_mp4(&mut images, cap.target.clone(), 16, 16, &frames);
    let at = Instant::now();
    pipe.record_submission(0, Submission::Readback(at)).unwrap();
    let slots = std::array::from_fn::<_, CAPTURE_RING_SLOTS, _>(|_| pipe.alloc_slot(at).unwrap());
    let mut app = App::new();
    app.insert_resource(cap)
        .insert_resource(pipe)
        .add_systems(Update, prepare_capture_camera_for::<SilentWavSink, ()>);
    app.world_mut().spawn((
        Camera::default(),
        RenderTarget::default(),
        Projection::default(),
    ));
    // The same full ring can stall the Update loop several times.
    app.update();
    app.update();
    {
        let mut pipe = app.world_mut().resource_mut::<CapturePipelineState>();
        pipe.clear_slot_busy_for_test(slots[0]);
        pipe.record_submission(1, Submission::Readback(at)).unwrap();
    }
    app.world_mut()
        .resource_mut::<OffscreenCapture<SilentWavSink>>()
        .in_flight = Some(at);
    app.update();
    {
        let mut pipe = app.world_mut().resource_mut::<CapturePipelineState>();
        pipe.record_submission(2, Submission::Readback(at)).unwrap();
    }
    {
        let mut cap = app
            .world_mut()
            .resource_mut::<OffscreenCapture<SilentWavSink>>();
        cap.in_flight = None;
        cap.start_review_view();
    }
    app.update();
    let mut pipe = app
        .world_mut()
        .remove_resource::<CapturePipelineState>()
        .unwrap();
    pipe.record_submission(3, Submission::Readback(at)).unwrap();
    pipe.record_submission(4, Submission::Readback(at + Duration::from_millis(12)))
        .unwrap();
    let cap = app.world().resource::<OffscreenCapture<SilentWavSink>>();
    pipe.write_playtest_telemetry(cap).unwrap();
    let data: serde_json::Value =
        serde_json::from_slice(&fs::read(scratch.0.join("playtest_telemetry.json")).unwrap())
            .unwrap();
    assert_eq!(data["frame_count"], 1);
    assert_eq!(data["frame_time_p50_us"], 12_000);
    assert_eq!(
        data["capture_holds"],
        serde_json::json!({
            "ring_full":[1],"pending_readback":[2],
            "view_change":[3],"no_step":[]
        })
    );
}
