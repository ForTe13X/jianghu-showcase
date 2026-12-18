//! No graphics device or player profile is opened by these tests.
use super::*;
use jianghu_core::ContentRegistry;
use jianghu_sim::SimWorld;
use std::sync::atomic::{AtomicU64, Ordering};

pub(super) struct Scratch(pub(super) PathBuf);

impl Scratch {
    pub(super) fn new() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let root = std::env::temp_dir().join(format!(
            "jianghu-capture-test-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&root).unwrap();
        Self(root)
    }

    pub(super) fn output(&self) -> PathBuf {
        self.0.join("previous good 清河.mp4")
    }

    fn track(&self) -> LifetimeTrackRecorder {
        LifetimeTrackRecorder::open(self.0.join("track_log.jsonl"), &Default::default()).unwrap()
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        for entry in fs::read_dir(&self.0).unwrap().flatten() {
            if entry.file_type().unwrap().is_file() {
                let _ = fs::remove_file(entry.path());
            }
        }
        let _ = fs::remove_dir(&self.0);
    }
}

fn record(track: &mut LifetimeTrackRecorder, sim: &SimWorld, frame: u32) -> Result<(), String> {
    track.record_frame(frame, sim, 0.5, Vec3::ZERO, 1., 0., 30., false, false, None)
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

#[test]
fn capture_pose_clock_ignores_wall_delays_and_duplicate_updates() {
    let mut app = App::new();
    app.init_resource::<Time>()
        .init_resource::<crate::FrameSimDelta>()
        .add_systems(PostUpdate, sync_animation_time);
    let mut expected = 0.0_f32;
    for ticks in [0, 0, 2, 0, 0, 2, 1, 0, 5] {
        let step = ticks as f32 / 60.0;
        app.world_mut()
            .resource_mut::<crate::FrameSimDelta>()
            .seconds = step;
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
fn regional_motion_uses_travel_even_when_the_wait_timer_is_positive() {
    use crate::{
        FrameSimDelta, SimRes,
        actors::Hm08AnimLibrary,
        wave1_render::{LakeResident, Wave1RegionalCitizenVis, sync_wave1_regional_citizens},
    };
    let sim = SimWorld::new(42, 512, 24, &ContentRegistry::default());
    let idx = 27;
    let citizen = &sim.life_sim.regional_citizens[idx];
    let identity = LakeResident::new(citizen.id, None);
    assert!(citizen.dwell_ticks > 0);
    let x = citizen.x_mm as f32 * 0.001;
    let z = citizen.z_mm as f32 * 0.001;
    let (_, nodes) = AnimationGraph::from_clips((0..6).map(|_| Handle::<AnimationClip>::default()));
    let mut app = App::new();
    app.insert_resource(SimRes(sim))
        .insert_resource(FrameSimDelta::default())
        .insert_resource(Hm08AnimLibrary {
            graphs: default(),
            nodes: [nodes.clone().try_into().unwrap(); 5],
            runs: [None; 5],
        })
        .add_systems(Update, sync_wave1_regional_citizens);
    let root = app
        .world_mut()
        .spawn((
            identity,
            Wave1RegionalCitizenVis {
                citizen_idx: idx,
                archetype: 3,
                base_y: 1.52,
                last_x: x,
                last_z: z,
                anim_bound: false,
                last_walking: false,
            },
            Transform::default(),
        ))
        .id();
    let child = app
        .world_mut()
        .spawn((AnimationPlayer::default(), ChildOf(root)))
        .id();
    // Seed the previous presentation sample without changing the simulation.
    for (ticks, previous_z_offset, expected_clip, rate) in [
        (2, 0.028, 1, Some(0.65)),
        (2, 0.056, 1, Some(1.30)),
        (0, 0.0, 1, Some(1.30)),
        (2, 0.0, 0, None),
        (1, 0.028, 1, Some(1.30)),
        (1, 50.0, 0, None),
    ] {
        app.world_mut().resource_mut::<FrameSimDelta>().seconds = ticks as f32 / 60.0;
        app.world_mut()
            .get_mut::<Wave1RegionalCitizenVis>(root)
            .unwrap()
            .last_z = z + previous_z_offset;
        app.update();
        let player = app.world().get::<AnimationPlayer>(child).unwrap();
        let active = app.world().get::<AnimationTransitions>(child).unwrap();
        assert_eq!(active.get_main_animation(), Some(nodes[expected_clip]));
        assert!(player.is_playing_animation(nodes[expected_clip]));
        if let Some(speed) = rate {
            let walk = player.animation(nodes[expected_clip]).unwrap();
            assert!((walk.speed() - speed).abs() < 0.02);
            if previous_z_offset == 0.056 || ticks == 0 {
                assert!((walk.seek_time() - 0.57).abs() < 0.0001);
            }
            if previous_z_offset == 0.028 && ticks == 2 {
                app.world_mut()
                    .get_mut::<AnimationPlayer>(child)
                    .unwrap()
                    .animation_mut(nodes[1])
                    .unwrap()
                    .set_seek_time(0.57);
            }
        }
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
    // Same display framing. A sparse grid can invert both verdicts.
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
    for i in 1..=OffscreenCapture::LENS_SAMPLES {
        assert_eq!(
            view.accept(true, start).unwrap(),
            i == OffscreenCapture::LENS_SAMPLES
        );
    }
    let cut = start + READY_LIMIT * 5;
    assert!(view.select(true, cut));
    for _ in 0..2 {
        for _ in 1..OffscreenCapture::LENS_SAMPLES {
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
fn track_rejects_skips_duplicates_incomplete_or_closed_streams() {
    let scratch = Scratch::new();
    let mut track = scratch.track();
    let sim = SimWorld::new(42, 512, 24, &ContentRegistry::default());
    assert!(record(&mut track, &sim, 1).is_err());
    record(&mut track, &sim, 0).unwrap();
    assert!(record(&mut track, &sim, 0).is_err());
    assert!(track.finish_capture(2).is_err());
    track.finish_capture(1).unwrap();
    assert!(record(&mut track, &sim, 1).is_err());
    assert_eq!(
        fs::read_to_string(&track.log_path).unwrap().lines().count(),
        1
    );
}

#[test]
fn bad_keyframe_and_readback_abort_before_spawning_an_encoder() {
    let scratch = Scratch::new();
    fs::write(scratch.output(), b"keep").unwrap();
    let mut track = scratch.track();
    let mut cap = OffscreenCapture {
        target: Handle::default(),
        width: 4,
        height: 2,
        fps: 30,
        total_frames: 1,
        captured_frames: 0,
        warmup_frames: 0,
        assets_loaded_logged: true,
        probes: 0,
        scene_ready: true,
        view: None,
        in_flight: None,
        finished: false,
        pending_keyframe: None,
        frames_dir: scratch.0.clone(),
        output_mp4: scratch.output(),
        ffmpeg: scratch.0.join("absent"),
        started_at: Instant::now(),
        audio: ShowcaseAudioRecorder::new(),
        encoder: None,
    };
    assert!(
        cap.accept(vec![], &mut track)
            .unwrap_err()
            .contains("unsolicited")
    );
    cap.in_flight = Some(Instant::now());
    assert!(cap.accept(vec![], &mut track).unwrap_err().contains("size"));
    cap.in_flight = Some(Instant::now());
    cap.pending_keyframe = Some(("frame.png".into(), 1));
    assert!(
        cap.accept(pixels(4, 2), &mut track)
            .unwrap_err()
            .contains("stale")
    );
    cap.in_flight = Some(Instant::now());
    cap.pending_keyframe = Some(("missing/frame.png".into(), 0));
    let error = cap.accept(pixels(4, 2), &mut track).unwrap_err();
    assert!(error.contains("save keyframe"));
    assert_eq!(cap.abort(&error), AppExit::error());
    assert!(cap.finished && cap.encoder.is_none());
    assert_eq!(cap.captured_frames, 0);
    assert_eq!(fs::read(scratch.output()).unwrap(), b"keep");
}

#[test]
#[ignore = "Requires local FFmpeg. Run bevy_dev.ps1 -Action CaptureCheck"]
fn synthetic_frames_use_the_production_audio_and_capture_path() {
    let scratch = Scratch::new();
    fs::write(scratch.output(), b"previous").unwrap();
    let mut track = scratch.track();
    let sim = SimWorld::new(42, 512, 24, &ContentRegistry::default());
    let mut cap = OffscreenCapture::start(
        &mut Assets::default(),
        scratch.output(),
        scratch.0.clone(),
        640,
        360,
        30,
        6,
    )
    .unwrap();
    let data = pixels(640, 360);
    cap.in_flight = Some(Instant::now());
    cap.accept(data.clone(), &mut track).unwrap();
    assert!(cap.scene_ready && cap.encoder.is_none());
    cap.start_review_view();
    cap.observe_projection(false);
    cap.pending_keyframe = Some(("first.png".into(), 0));
    for _ in 0..2 {
        cap.in_flight = Some(Instant::now());
        cap.accept(data.clone(), &mut track).unwrap();
    }
    cap.in_flight = Some(Instant::now());
    cap.accept(vec![116; data.len()], &mut track).unwrap();
    for _ in 1..OffscreenCapture::LENS_SAMPLES {
        cap.in_flight = Some(Instant::now());
        cap.accept(data.clone(), &mut track).unwrap();
    }
    assert!(cap.waiting_for_view() && cap.encoder.is_none() && cap.pending_keyframe.is_some());
    assert_eq!(cap.captured_frames, 0);
    assert!(!scratch.0.join("first.png").exists());
    for frame in 0..6 {
        assert_eq!(fs::read(scratch.output()).unwrap(), b"previous");
        record(&mut track, &sim, frame).unwrap();
        if frame == 2 {
            cap.pending_keyframe = Some(("frame.png".into(), frame));
        }
        let perspective = (2..5).contains(&frame);
        cap.observe_projection(perspective);
        if frame == 2 || frame == 5 {
            for probe in 0..(13 + OffscreenCapture::LENS_SAMPLES - 1) {
                cap.observe_projection(perspective);
                cap.in_flight = Some(Instant::now());
                let test = if probe < 13 {
                    vec![141; data.len()]
                } else {
                    data.clone()
                };
                cap.accept(test, &mut track).unwrap();
                assert!(cap.waiting_for_view() && cap.encoder.is_some());
                assert_eq!(cap.captured_frames, frame);
                if frame == 2 {
                    assert!(!scratch.0.join("frame.png").exists());
                    assert!(cap.pending_keyframe.is_some());
                }
            }
        } else if frame > 0 {
            assert!(!cap.waiting_for_view())
        }
        cap.in_flight = Some(Instant::now());
        cap.accept(data.clone(), &mut track).unwrap();
    }
    assert_eq!(cap.captured_frames, 6);
    assert!(cap.finished && cap.encoder.is_none());
    assert!(scratch.0.join("first.png").is_file());
    assert!(!cap.waiting_for_view());
    assert_eq!(
        fs::read_to_string(&track.log_path).unwrap().lines().count(),
        6
    );
    assert_eq!(
        image::image_dimensions(scratch.0.join("frame.png")).unwrap(),
        (640, 360)
    );
    encoder::verify_test_streams(&scratch.output(), &scratch.0.join("decode.txt"), 6);
}
