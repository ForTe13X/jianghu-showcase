//! Pure encoder, GPU readback, readiness, and deterministic clock unit tests (zero `jianghu_sim` dep).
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
