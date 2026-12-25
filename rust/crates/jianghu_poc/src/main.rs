//! 行者江湖 (Jianghu v2.0) — Fast-Compile Track 1 SOTA-Frontier Dual-Showcase POC (`jianghu_poc`).
//!
//! Unifies Track A (`@LongmireLocomotion` pose-anchored physics swordplay, *Zwerchhau/截剑*
//! compound cuts, steel-on-steel crossguard binds, 15-body active ragdoll stair auto-roll) and
//! Track B (`@HKRealTimeVFX` AlphaMode::Mask WPO water/fire slashes, 8×8 pyro burst, 12-step POM
//! fissure & wet-blood decals, Pivot+Quat RBD VAT WineJar shatter, and 4,096-grain Chladni PBD)
//! inside one Northern Song dark-flagstone martial courtyard running the exact Bevy `0.20.1`
//! production camera stack and `jianghu_capture` RTX 4090 offscreen capture pipeline.

mod active_ragdoll;
mod arena;
mod combat_physics;
mod poc_anim;
mod poc_pbd;
mod poc_vfx;
mod telemetry;

use active_ragdoll::ActiveRagdollPlugin;
use arena::{
    POC_R0_TOTAL_FRAMES, PocArenaAssets, PocArtStyle, PocMainCamera, PocScenario, PocShowcaseBeat,
    PocSimState, PocStepControl, PocSystemSet, ZONE1_CENTER, ZONE2_STAIRCASE, ZONE3_WINE_JAR_POS,
    ZONE4_BAGUA_CENTER, mm_to_vec3, spawn_courtyard_arena,
};
use bevy::{
    anti_alias::{
        contrast_adaptive_sharpening::ContrastAdaptiveSharpening,
        smaa::{Smaa, SmaaPreset},
    },
    app::ScheduleRunnerPlugin,
    audio::AudioPlugin,
    camera::{Exposure, Hdr, Projection, RenderTarget},
    core_pipeline::{
        prepass::{DepthPrepass, NormalPrepass},
        tonemapping::Tonemapping,
    },
    light::{
        Atmosphere, AtmosphereEnvironmentMapLight, CascadeShadowConfigBuilder,
        DirectionalLightShadowMap, ShadowFilteringMethod, atmosphere::ScatteringMedium,
    },
    pbr::{
        ContactShadows, DistanceFog, FogFalloff, ScreenSpaceAmbientOcclusion,
        ScreenSpaceAmbientOcclusionQualityLevel,
    },
    post_process::{bloom::Bloom, effect_stack::Vignette},
    prelude::*,
    render::{
        gpu_readback::{ReadbackComplete, ReadbackOnce},
        view::ColorGrading,
    },
    window::WindowResolution,
    winit::WinitPlugin,
};
use combat_physics::CombatPhysicsPlugin;
use jianghu_capture::{CaptureStepDelta, OffscreenCapture, verify_adapter};
use poc_anim::PocAnimPlugin;
use poc_pbd::PocPbdPlugin;
use poc_vfx::PocVfxPlugin;
use std::{
    env, fs,
    path::PathBuf,
    time::{Duration, Instant},
};
use telemetry::{
    PocAnimTelemetry, PocAudioSynth, PocTrackRecorder, PocVfxTelemetry, burst_relpath_for_frame,
    keyframe_stem_for_frame,
};

type PocOffscreenCapture = OffscreenCapture<PocAudioSynth>;

#[derive(Clone, Debug, Resource)]
struct PocLaunchConfig {
    repo_root: PathBuf,
    scenario: PocScenario,
    art_style: PocArtStyle,
    bench_scenario: Option<PocScenario>,
    bench_out: Option<PathBuf>,
    record_mp4: Option<PathBuf>,
    record_fps: u32,
    width: u32,
    height: u32,
    frames_dir: PathBuf,
    track_log: Option<PathBuf>,
}

impl PocLaunchConfig {
    fn parse() -> Self {
        let mut cfg = Self {
            repo_root: PathBuf::from(".."),
            scenario: PocScenario::R0,
            art_style: PocArtStyle::SongPhotoreal,
            bench_scenario: None,
            bench_out: None,
            record_mp4: None,
            record_fps: 60,
            width: 1280,
            height: 720,
            frames_dir: PathBuf::from("../reports/raw/poc_r0/frames"),
            track_log: None,
        };
        let mut args = env::args().skip(1);
        while let Some(arg) = args.next() {
            match arg.as_str() {
                "--repo-root" => {
                    if let Some(v) = args.next() {
                        cfg.repo_root = PathBuf::from(v);
                    }
                }
                "--scenario" => {
                    if let Some(v) = args.next() {
                        cfg.scenario = PocScenario::from_str_strict(&v)
                            .unwrap_or_else(|e| panic!("[jianghu_poc] {e}"));
                    }
                }
                "--art-style" => {
                    if let Some(v) = args.next() {
                        cfg.art_style = PocArtStyle::from_str_strict(&v)
                            .unwrap_or_else(|e| panic!("[jianghu_poc] {e}"));
                    }
                }
                "--bench-scenario" => {
                    if let Some(v) = args.next() {
                        cfg.bench_scenario = Some(
                            PocScenario::from_str_strict(&v)
                                .unwrap_or_else(|e| panic!("[jianghu_poc] {e}")),
                        );
                    }
                }
                "--bench-out" => {
                    if let Some(v) = args.next() {
                        cfg.bench_out = Some(PathBuf::from(v));
                    }
                }
                "--record" => {
                    if let Some(v) = args.next() {
                        cfg.record_mp4 = Some(PathBuf::from(v));
                    }
                }
                "--record-fps" => {
                    if let Some(v) = args.next().and_then(|s| s.parse::<u32>().ok()) {
                        cfg.record_fps = v.clamp(15, 60);
                    }
                }
                "--width" => {
                    if let Some(v) = args.next().and_then(|s| s.parse::<u32>().ok()) {
                        cfg.width = (v.clamp(640, 3840) / 2) * 2;
                    }
                }
                "--height" => {
                    if let Some(v) = args.next().and_then(|s| s.parse::<u32>().ok()) {
                        cfg.height = (v.clamp(360, 2160) / 2) * 2;
                    }
                }
                "--frames-dir" => {
                    if let Some(v) = args.next() {
                        cfg.frames_dir = PathBuf::from(v);
                    }
                }
                "--track-log" => {
                    if let Some(v) = args.next() {
                        cfg.track_log = Some(PathBuf::from(v));
                    }
                }
                _ => {}
            }
        }
        cfg
    }

    fn offscreen(&self) -> bool {
        self.record_mp4.is_some()
    }
}

#[derive(Resource)]
struct PocFrameClock {
    frame_work_start: Instant,
    cam_orbit_rad: f32,
}

impl Default for PocFrameClock {
    fn default() -> Self {
        Self {
            frame_work_start: Instant::now(),
            cam_orbit_rad: 0.0,
        }
    }
}

#[derive(Component)]
struct HeroHpBarFill;
#[derive(Component)]
struct HeroPostureBarFill;
#[derive(Component)]
struct OppHpBarFill;
#[derive(Component)]
struct OppPostureBarFill;

// Identical to `jianghu_client::outdoor_grade`: keep `grade.highlights == grade.shadows` to avoid
// the pinned Bevy `0.20.1` sectional colour shader step at linear `0.1`.
fn poc_color_grade(style: PocArtStyle) -> ColorGrading {
    let mut grade = ColorGrading::default();
    match style {
        PocArtStyle::SongPhotoreal => {
            grade.global.post_saturation = 1.03;
            grade.global.temperature = 0.006;
            grade.global.tint = -0.005;
            grade.shadows.contrast = 1.005;
            grade.shadows.gain = 1.085;
            grade.shadows.saturation = 0.925;
            grade.highlights = grade.shadows;
            grade.midtones.contrast = 1.08;
            grade.midtones.gamma = 0.970;
            grade.midtones.saturation = 1.04;
        }
        PocArtStyle::GuomanHuijuan => {
            grade.global.post_saturation = 1.12;
            grade.global.temperature = 0.012;
            grade.global.tint = -0.004;
            grade.shadows.contrast = 1.015;
            grade.shadows.gain = 1.090;
            grade.shadows.saturation = 0.960;
            grade.highlights = grade.shadows;
            grade.midtones.contrast = 1.10;
            grade.midtones.gamma = 0.965;
            grade.midtones.saturation = 1.10;
        }
    }
    grade
}

fn run_headless_bench(scenario: PocScenario, out_path: Option<&PathBuf>) -> AppExit {
    let mut result = combat_physics::run_r0_bench();
    result.scenario = scenario.as_str().to_owned();
    let payload = match serde_json::to_string_pretty(&result) {
        Ok(s) => format!("{s}\n"),
        Err(err) => {
            eprintln!("[jianghu_poc] serialize bench result failed: {err}");
            return AppExit::error();
        }
    };
    if let Some(path) = out_path {
        if let Some(parent) = path.parent()
            && !parent.as_os_str().is_empty()
            && let Err(err) = fs::create_dir_all(parent)
        {
            eprintln!(
                "[jianghu_poc] failed creating bench dir {}: {err}",
                parent.display()
            );
            return AppExit::error();
        }
        if let Err(err) = fs::write(path, &payload) {
            eprintln!("[jianghu_poc] failed writing {}: {err}", path.display());
            return AppExit::error();
        }
    }
    println!(
        "[jianghu_poc] bench={} replay_3x={} mt_1t={} simd={} ccd_tunnels={} step_us={:.2} pen_mm={:.3} pd_err_deg={:.3} hash={}",
        result.scenario,
        result.replay_3x_hash_match,
        result.mt_1t_hash_match,
        result.simd_scalar_hash_match,
        result.ccd_tunnels_10k,
        result.layer_a_step_us,
        result.blade_penetration_mm,
        result.pd_pose_err_deg,
        result.state_hash_hex
    );
    AppExit::Success
}

fn main() -> AppExit {
    let cfg = PocLaunchConfig::parse();
    if let Some(bench_scenario) = cfg.bench_scenario {
        return run_headless_bench(bench_scenario, cfg.bench_out.as_ref());
    }

    let asset_dir = cfg.repo_root.join("rust/assets");
    let asset_path = if asset_dir.is_dir() {
        std::path::absolute(&asset_dir)
            .unwrap_or(asset_dir)
            .to_string_lossy()
            .into_owned()
    } else {
        "assets".to_owned()
    };

    let plugins = DefaultPlugins.set(AssetPlugin {
        file_path: asset_path,
        ..default()
    });

    let mut app = App::new();
    let offscreen = cfg.offscreen();
    if offscreen {
        app.add_plugins(
            plugins
                .set(bevy::render::RenderPlugin {
                    synchronous_pipeline_compilation: true,
                    ..default()
                })
                .disable::<bevy::gilrs::GilrsPlugin>()
                .set(bevy::app::TaskPoolPlugin {
                    task_pool_options: bevy::app::TaskPoolOptions::with_num_threads(
                        std::thread::available_parallelism().map_or(4, |n| n.get().min(8)),
                    ),
                })
                .set(WindowPlugin {
                    primary_window: None,
                    exit_condition: bevy::window::ExitCondition::DontExit,
                    ..default()
                })
                .disable::<AudioPlugin>()
                .disable::<WinitPlugin>(),
        )
        .add_plugins(ScheduleRunnerPlugin::run_loop(Duration::from_millis(1)));
    } else {
        app.add_plugins(plugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "行者江湖 POC · SOTA Physics Swordplay & Real-Time VFX".into(),
                resolution:
                    WindowResolution::new(cfg.width, cfg.height).with_scale_factor_override(1.0),
                ..default()
            }),
            ..default()
        }));
    }

    app.insert_resource(PocSimState::new(cfg.scenario))
        .insert_resource(cfg.art_style)
        .insert_resource(PocStepControl::default())
        .insert_resource(CaptureStepDelta::default())
        .insert_resource(PocVfxTelemetry::default())
        .insert_resource(PocAnimTelemetry::default())
        .insert_resource(PocFrameClock::default())
        .insert_resource(DirectionalLightShadowMap { size: 2048 })
        .insert_resource(ClearColor(Color::srgb(0.44, 0.56, 0.70)))
        .insert_resource(GlobalAmbientLight {
            color: Color::srgb(0.74, 0.82, 0.94),
            brightness: 760.0,
            ..default()
        });

    if offscreen {
        match PocTrackRecorder::open(&cfg.frames_dir, cfg.track_log.as_deref()) {
            Ok(rec) => {
                app.insert_resource(rec);
            }
            Err(err) => {
                eprintln!("[jianghu_poc] cannot open track_log.jsonl: {err}");
                return AppExit::error();
            }
        }
    }

    app.insert_resource(cfg);

    app.configure_sets(
        Update,
        (
            PocSystemSet::StepControl,
            PocSystemSet::LayerASim,
            PocSystemSet::VisualSync,
        )
            .chain(),
    );

    app.add_plugins((
        CombatPhysicsPlugin,
        PocAnimPlugin,
        ActiveRagdollPlugin,
        PocVfxPlugin,
        PocPbdPlugin,
    ));

    app.add_systems(
        Startup,
        (
            setup_poc_camera_and_lighting,
            spawn_courtyard_arena,
            spawn_minimal_hud,
        ),
    );

    app.add_systems(
        Update,
        step_poc_capture_gate.in_set(PocSystemSet::StepControl),
    );
    app.add_systems(
        Update,
        (
            update_poc_camera,
            update_minimal_hud,
            sync_poc_audio_and_light_telemetry,
        )
            .in_set(PocSystemSet::VisualSync),
    );

    if offscreen {
        app.add_systems(
            PostUpdate,
            (
                jianghu_capture::sync_animation_time.before(bevy::app::AnimationSystems),
                (record_poc_track_frame, request_poc_capture_frame)
                    .chain()
                    .after(bevy::transform::TransformSystems::Propagate),
            ),
        );
    }

    app.run()
}

fn setup_poc_camera_and_lighting(
    mut commands: Commands,
    cfg: Res<PocLaunchConfig>,
    adapter: Res<bevy::render::renderer::RenderAdapterInfo>,
    mut images: ResMut<Assets<Image>>,
    mut scattering_mediums: ResMut<Assets<ScatteringMedium>>,
    mut exit: MessageWriter<AppExit>,
) {
    if cfg.offscreen() {
        let requested = std::env::var("WGPU_ADAPTER_NAME").ok();
        if let Err(err) = verify_adapter(&adapter.name, requested.as_deref()) {
            eprintln!("[jianghu_poc] GPU adapter gate failed: {err}");
            exit.write(AppExit::error());
            return;
        }
        println!(
            "[jianghu_poc] Offscreen adapter verified: {} ({:?})",
            adapter.name, adapter.backend
        );
    }

    let render_target = if let Some(mp4) = &cfg.record_mp4 {
        let mut cap = OffscreenCapture::start(
            &mut images,
            mp4.clone(),
            cfg.frames_dir.clone(),
            cfg.width,
            cfg.height,
            cfg.record_fps,
            POC_R0_TOTAL_FRAMES,
            PocAudioSynth::new(),
        )
        .expect("initialize jianghu_poc offscreen capture");
        cap.warmup_frames = 48;
        let handle = cap.target.clone();
        commands.insert_resource(cap);
        RenderTarget::Image(handle.into())
    } else {
        RenderTarget::default()
    };

    let grading = poc_color_grade(cfg.art_style);
    let medium = scattering_mediums.add(ScatteringMedium::default());

    let cam_ent = commands
        .spawn((
            PocMainCamera,
            Camera3d::default(),
            bevy::camera::ShadowLodOrigin,
            Msaa::Off,
            Hdr,
            IsDefaultUiCamera,
            render_target,
            Exposure { ev100: 12.15 },
            Tonemapping::AgX,
            grading,
            Bloom {
                intensity: 0.14,
                low_frequency_boost: 0.65,
                low_frequency_boost_curvature: 0.95,
                ..Bloom::NATURAL
            },
            Vignette {
                intensity: 0.14,
                radius: 0.84,
                smoothness: 4.5,
                roundness: 1.0,
                ..default()
            },
            Projection::Perspective(PerspectiveProjection {
                fov: 46.0_f32.to_radians(),
                near: 0.12,
                far: 450.0,
                ..default()
            }),
            Transform::from_xyz(-3.8, 2.35, 4.4).looking_at(Vec3::new(0.2, 1.15, -0.2), Vec3::Y),
        ))
        .id();

    commands.entity(cam_ent).insert((
        DepthPrepass,
        NormalPrepass,
        Smaa {
            preset: SmaaPreset::High,
        },
        ContrastAdaptiveSharpening {
            enabled: true,
            sharpening_strength: 0.38,
            denoise: true,
        },
        Atmosphere::earth(medium),
        AtmosphereEnvironmentMapLight {
            intensity: 2.55,
            affects_lightmapped_mesh_diffuse: true,
            size: UVec2::new(256, 256),
        },
        ScreenSpaceAmbientOcclusion {
            quality_level: ScreenSpaceAmbientOcclusionQualityLevel::High,
            radius: 0.62,
            constant_object_thickness: 0.20,
        },
        ContactShadows {
            linear_steps: 12,
            thickness: 0.065,
            length: 0.34,
        },
        ShadowFilteringMethod::Gaussian,
        DistanceFog {
            color: Color::srgba(0.56, 0.66, 0.78, 1.0),
            directional_light_color: Color::srgba(1.0, 0.92, 0.78, 0.34),
            directional_light_exponent: 10.0,
            falloff: FogFalloff::Linear {
                start: 72.0,
                end: 260.0,
            },
        },
    ));

    // Raking golden-afternoon Northern Song directional sun from SW-overhead so BOTH North (-Z)
    // and East (+X) masonry walls receive warm sunlight while casting crisp blade shadows on the
    // dark-slate courtyard floor without over-darkening perimeter walls.
    commands.spawn((
        DirectionalLight {
            color: Color::srgb(1.0, 0.95, 0.86),
            illuminance: 58_000.0,
            shadow_maps_enabled: true,
            shadow_depth_bias: 0.06,
            shadow_normal_bias: 0.70,
            ..default()
        },
        CascadeShadowConfigBuilder {
            num_cascades: 4,
            minimum_distance: 0.5,
            first_cascade_far_bound: 18.0,
            maximum_distance: 140.0,
            ..default()
        }
        .build(),
        Transform::from_xyz(-14.0, 26.0, 18.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));

    // Cool-neutral Northern Song sky-bounce fill from SE-overhead (no shadows) directly lifting
    // the Zone 2 staircase East face, stair risers, and under-eave masonry walls so SHADOW_CRUSH
    // stays near 0% across all 16 keyframes.
    commands.spawn((
        DirectionalLight {
            color: Color::srgb(0.76, 0.84, 0.96),
            illuminance: 18_500.0,
            shadow_maps_enabled: false,
            ..default()
        },
        Transform::from_xyz(16.0, 14.0, 12.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
}

/// Minimal Longmire-discipline HUD: floating crisp center dot reticle + compact bottom health &
/// posture bars (zero lock-on clutter, zero yellow parry glints).
fn spawn_minimal_hud(mut commands: Commands) {
    // Center white reticle dot (Longmire `ZdU5xztjUwY` signature).
    commands
        .spawn(Node {
            position_type: PositionType::Absolute,
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        })
        .with_children(|root| {
            root.spawn((
                Node {
                    width: Val::Px(6.0),
                    height: Val::Px(6.0),
                    border: UiRect::all(Val::Px(1.0)),
                    border_radius: BorderRadius::all(Val::Px(3.0)),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.92, 0.94, 0.96, 0.82)),
                BorderColor::all(Color::srgba(0.05, 0.06, 0.08, 0.85)),
            ));
        });

    // Minimal bottom health + posture bar strip (hero left, opponent right).
    commands
        .spawn(Node {
            position_type: PositionType::Absolute,
            bottom: Val::Px(18.0),
            left: Val::Percent(22.0),
            width: Val::Percent(56.0),
            flex_direction: FlexDirection::Row,
            justify_content: JustifyContent::SpaceBetween,
            align_items: AlignItems::Center,
            column_gap: Val::Px(28.0),
            ..default()
        })
        .with_children(|bar| {
            // Hero bars (warm crimson health + ochre-gold posture)
            bar.spawn((
                Node {
                    width: Val::Percent(44.0),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(4.0),
                    padding: UiRect::all(Val::Px(5.0)),
                    border: UiRect::all(Val::Px(1.0)),
                    border_radius: BorderRadius::all(Val::Px(3.0)),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.04, 0.05, 0.07, 0.72)),
                BorderColor::all(Color::srgba(0.76, 0.64, 0.36, 0.60)),
            ))
            .with_children(|col| {
                col.spawn((
                    Node {
                        width: Val::Percent(100.0),
                        height: Val::Px(7.0),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.14, 0.06, 0.06, 0.90)),
                ))
                .with_children(|bg| {
                    bg.spawn((
                        HeroHpBarFill,
                        Node {
                            width: Val::Percent(100.0),
                            height: Val::Percent(100.0),
                            ..default()
                        },
                        BackgroundColor(Color::srgb(0.76, 0.22, 0.18)),
                    ));
                });
                col.spawn((
                    Node {
                        width: Val::Percent(100.0),
                        height: Val::Px(5.0),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.14, 0.11, 0.05, 0.90)),
                ))
                .with_children(|bg| {
                    bg.spawn((
                        HeroPostureBarFill,
                        Node {
                            width: Val::Percent(100.0),
                            height: Val::Percent(100.0),
                            ..default()
                        },
                        BackgroundColor(Color::srgb(0.84, 0.68, 0.24)),
                    ));
                });
            });

            // Opponent bars (deep iron-crimson health + muted gold posture)
            bar.spawn((
                Node {
                    width: Val::Percent(44.0),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(4.0),
                    padding: UiRect::all(Val::Px(5.0)),
                    border: UiRect::all(Val::Px(1.0)),
                    border_radius: BorderRadius::all(Val::Px(3.0)),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.04, 0.05, 0.07, 0.72)),
                BorderColor::all(Color::srgba(0.68, 0.28, 0.24, 0.60)),
            ))
            .with_children(|col| {
                col.spawn((
                    Node {
                        width: Val::Percent(100.0),
                        height: Val::Px(7.0),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.14, 0.06, 0.06, 0.90)),
                ))
                .with_children(|bg| {
                    bg.spawn((
                        OppHpBarFill,
                        Node {
                            width: Val::Percent(100.0),
                            height: Val::Percent(100.0),
                            ..default()
                        },
                        BackgroundColor(Color::srgb(0.68, 0.18, 0.16)),
                    ));
                });
                col.spawn((
                    Node {
                        width: Val::Percent(100.0),
                        height: Val::Px(5.0),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.14, 0.11, 0.05, 0.90)),
                ))
                .with_children(|bg| {
                    bg.spawn((
                        OppPostureBarFill,
                        Node {
                            width: Val::Percent(100.0),
                            height: Val::Percent(100.0),
                            ..default()
                        },
                        BackgroundColor(Color::srgb(0.80, 0.62, 0.22)),
                    ));
                });
            });
        });
}

fn step_poc_capture_gate(
    mut cap: Option<ResMut<PocOffscreenCapture>>,
    mut step: ResMut<PocStepControl>,
    mut cap_delta: ResMut<CaptureStepDelta>,
    mut clock: ResMut<PocFrameClock>,
) {
    if let Some(ref mut c) = cap {
        if c.in_flight.is_some()
            || c.finished
            || !c.scene_ready
            || c.waiting_for_view()
            || c.warmup_frames > 0
        {
            step.advance_sim = false;
            step.step_seconds = 0.0;
            cap_delta.seconds = 0.0;
            return;
        }
        clock.frame_work_start = Instant::now();
        let frame = c.captured_frames;
        let dt = 1.0 / c.fps.max(1) as f32;
        step.advance_sim = true;
        step.step_seconds = dt;
        cap_delta.seconds = dt;
        c.pending_keyframe =
            keyframe_stem_for_frame(frame).map(|stem| (format!("{stem}.png"), frame));
        c.pending_burst_frame = burst_relpath_for_frame(frame).map(|rel| (rel.to_owned(), frame));
    } else {
        clock.frame_work_start = Instant::now();
        let dt = 1.0 / 60.0;
        step.advance_sim = true;
        step.step_seconds = dt;
        cap_delta.seconds = dt;
    }
}

/// Deterministic Longmire-style over-shoulder & 3/4 courtyard camera director framing all 4 zones,
/// keeping a rock-steady static camera during `qa/burst_00` (`ticks 30..45`) and a smooth
/// controlled pan during `qa/burst_01` (`ticks 245..260`).
fn update_poc_camera(
    sim: Res<PocSimState>,
    mut clock: ResMut<PocFrameClock>,
    mut cam_q: Query<&mut Transform, With<PocMainCamera>>,
) {
    let Ok(mut tf) = cam_q.single_mut() else {
        return;
    };
    let hero = mm_to_vec3(sim.hero().pos_mm);
    let opp = mm_to_vec3(sim.opponent().pos_mm);
    let midpoint = (hero + opp) * 0.5;

    let (eye, look, orbit) = match sim.current_beat {
        PocShowcaseBeat::GuardAndWaterSlash => {
            // Tight Longmire over-right-shoulder framing (~42% duelist height); held 100% static
            // across ticks 26..48 so `qa/burst_00` (`frame_0034..0036.png`) measures pure static ADV-06!
            let t = if sim.tick < 26 {
                sim.tick as f32 / 26.0
            } else if sim.tick <= 48 {
                1.0
            } else {
                1.0 + ((sim.tick - 48) as f32 / 52.0) * 0.35
            };
            let orbit = 0.16 * (t - 1.0);
            let base_eye = ZONE1_CENTER + Vec3::new(-3.25, 2.02, 3.55);
            let eye = if (26..=48).contains(&sim.tick) {
                base_eye
            } else {
                ZONE1_CENTER + (Quat::from_rotation_y(orbit) * (base_eye - ZONE1_CENTER))
            };
            let look = if (26..=48).contains(&sim.tick) {
                Vec3::new(0.10, 1.16, -0.08)
            } else {
                midpoint + Vec3::new(0.0, 1.14, 0.0)
            };
            (eye, look, orbit)
        }
        PocShowcaseBeat::ZwerchhauBindAndFire => {
            let local = ((sim.tick.saturating_sub(100)) as f32 / 110.0).clamp(0.0, 1.0);
            let orbit = 0.22 + local * 0.48;
            let offset = Quat::from_rotation_y(orbit) * Vec3::new(-3.55, 2.18, 3.85);
            (
                midpoint + offset,
                midpoint + Vec3::new(0.0, 1.12, 0.0),
                orbit,
            )
        }
        PocShowcaseBeat::LightningAndWineJarShatter => {
            // Tighter pan toward Zone 3 WineJar cluster (`qa/burst_01` at frames 250..252).
            let local = ((sim.tick.saturating_sub(210)) as f32 / 120.0).clamp(0.0, 1.0);
            let focus = midpoint.lerp(ZONE3_WINE_JAR_POS, 0.34 + 0.26 * local);
            let orbit = 0.28 + local * 0.20;
            let offset = Quat::from_rotation_y(orbit) * Vec3::new(-3.85, 2.50, 4.15);
            (focus + offset, focus + Vec3::new(0.0, 1.00, 0.0), orbit)
        }
        PocShowcaseBeat::StairDismountAutoRoll => {
            // Close-mid 3/4 tracking shot right beside Zone 2 timber staircase (~40% duelist height
            // in central ROI, following Opponent smoothly from balcony shove through stair auto-roll!).
            let local = ((sim.tick.saturating_sub(330)) as f32 / 140.0).clamp(0.0, 1.0);
            let stair_anchor = Vec3::new(
                ZONE2_STAIRCASE.center_x_m(),
                (2.55 - local * 2.15).clamp(0.45, 2.55),
                (-5.2 + local * 5.0).clamp(-5.2, 0.2),
            );
            let duelist_track = opp.lerp(hero, 0.35);
            let look = duelist_track.lerp(stair_anchor, 0.25) + Vec3::Y * 0.85;
            let eye = look + Vec3::new(3.55, 1.35, 3.15);
            (eye, look, -0.30 + local * 0.10)
        }
        PocShowcaseBeat::CircleDivinChladniFinale => {
            // Closer 3/4 composition keeping duelists bold (~38% height) across the Bagua PBD plate.
            let local = ((sim.tick.saturating_sub(470)) as f32 / 130.0).clamp(0.0, 1.0);
            let orbit = -0.22 + local * 0.42;
            let focus = midpoint.lerp(ZONE4_BAGUA_CENTER, 0.30);
            let offset = Quat::from_rotation_y(orbit) * Vec3::new(-3.65, 2.75, 4.25);
            (focus + offset, focus + Vec3::new(0.0, 0.85, 0.0), orbit)
        }
    };

    clock.cam_orbit_rad = orbit;
    tf.translation = eye;
    tf.look_at(look, Vec3::Y);
}

#[allow(clippy::type_complexity)]
fn update_minimal_hud(
    sim: Res<PocSimState>,
    mut hero_hp_q: Query<
        &mut Node,
        (
            With<HeroHpBarFill>,
            Without<HeroPostureBarFill>,
            Without<OppHpBarFill>,
            Without<OppPostureBarFill>,
        ),
    >,
    mut hero_pos_q: Query<
        &mut Node,
        (
            With<HeroPostureBarFill>,
            Without<HeroHpBarFill>,
            Without<OppHpBarFill>,
            Without<OppPostureBarFill>,
        ),
    >,
    mut opp_hp_q: Query<
        &mut Node,
        (
            With<OppHpBarFill>,
            Without<HeroHpBarFill>,
            Without<HeroPostureBarFill>,
            Without<OppPostureBarFill>,
        ),
    >,
    mut opp_pos_q: Query<
        &mut Node,
        (
            With<OppPostureBarFill>,
            Without<HeroHpBarFill>,
            Without<HeroPostureBarFill>,
            Without<OppHpBarFill>,
        ),
    >,
) {
    let pct = |bps: u16| Val::Percent((bps.min(10_000) as f32) * 0.01);
    if let Ok(mut n) = hero_hp_q.single_mut() {
        n.width = pct(sim.hero().hp_bps);
    }
    if let Ok(mut n) = hero_pos_q.single_mut() {
        n.width = pct(sim.hero().posture_bps);
    }
    if let Ok(mut n) = opp_hp_q.single_mut() {
        n.width = pct(sim.opponent().hp_bps);
    }
    if let Ok(mut n) = opp_pos_q.single_mut() {
        n.width = pct(sim.opponent().posture_bps);
    }
}

fn sync_poc_audio_and_light_telemetry(
    sim: Res<PocSimState>,
    step: Res<PocStepControl>,
    mut vfx_tel: ResMut<PocVfxTelemetry>,
    mut cap: Option<ResMut<PocOffscreenCapture>>,
    all_point_lights: Query<(&PointLight, Option<&Visibility>)>,
) {
    if step.advance_sim
        && let Some(ref mut c) = cap
        && !sim.tick_events.is_empty()
    {
        c.audio.push_events(&sim.tick_events);
    }
    vfx_tel.point_lights_active = all_point_lights
        .iter()
        .filter(|(pl, vis)| pl.intensity > 1.0 && !matches!(vis, Some(Visibility::Hidden)))
        .count() as u32;
}

fn compute_hero_screen_box(
    camera: &Camera,
    cam_tf: &GlobalTransform,
    hero_pos: Vec3,
    width: u32,
    height: u32,
) -> Option<[f32; 4]> {
    if width < 8 || height < 8 {
        return None;
    }
    const HALF_R: f32 = 0.14;
    const Y_MIN: f32 = 0.96;
    const Y_MAX: f32 = 1.50;
    let corners = [
        hero_pos + Vec3::new(-HALF_R, Y_MIN, -HALF_R),
        hero_pos + Vec3::new(HALF_R, Y_MIN, -HALF_R),
        hero_pos + Vec3::new(-HALF_R, Y_MIN, HALF_R),
        hero_pos + Vec3::new(HALF_R, Y_MIN, HALF_R),
        hero_pos + Vec3::new(-HALF_R, Y_MAX, -HALF_R),
        hero_pos + Vec3::new(HALF_R, Y_MAX, -HALF_R),
        hero_pos + Vec3::new(-HALF_R, Y_MAX, HALF_R),
        hero_pos + Vec3::new(HALF_R, Y_MAX, HALF_R),
    ];
    let mut min_x = f32::INFINITY;
    let mut min_y = f32::INFINITY;
    let mut max_x = f32::NEG_INFINITY;
    let mut max_y = f32::NEG_INFINITY;
    let mut projected = 0u32;
    for pt in corners {
        if let Ok(vp) = camera.world_to_viewport(cam_tf, pt)
            && vp.is_finite()
        {
            min_x = min_x.min(vp.x);
            min_y = min_y.min(vp.y);
            max_x = max_x.max(vp.x);
            max_y = max_y.max(vp.y);
            projected += 1;
        }
    }
    if projected < 2 {
        return None;
    }
    let wf = width as f32;
    let hf = height as f32;
    let x0 = min_x.clamp(0.0, wf - 2.0);
    let y0 = min_y.clamp(0.0, hf - 2.0);
    let x1 = max_x.clamp(x0 + 2.0, wf);
    let y1 = max_y.clamp(y0 + 2.0, hf);
    if (x1 - x0) < 4.0 || (y1 - y0) < 4.0 {
        return None;
    }
    let r1 = |v: f32| (v * 10.0).round() * 0.1;
    Some([r1(x0), r1(y0), r1(x1), r1(y1)])
}

#[allow(clippy::too_many_arguments)]
fn record_poc_track_frame(
    cfg: Res<PocLaunchConfig>,
    sim: Res<PocSimState>,
    step: Res<PocStepControl>,
    vfx_tel: Res<PocVfxTelemetry>,
    anim_tel: Res<PocAnimTelemetry>,
    clock: Res<PocFrameClock>,
    mut cap: Option<ResMut<PocOffscreenCapture>>,
    cam_q: Query<(&Camera, &GlobalTransform), With<PocMainCamera>>,
    mut recorder: Option<ResMut<PocTrackRecorder>>,
    mut exit: MessageWriter<AppExit>,
) {
    let Some(ref mut rec) = recorder else {
        return;
    };
    if !step.advance_sim || cap.as_ref().is_some_and(|c| c.finished) {
        return;
    }
    let frame = cap.as_ref().map_or(0, |c| c.captured_frames);
    let fps = cap.as_ref().map_or(60, |c| c.fps);
    let width = cfg.width;
    let height = cfg.height;
    let kf_stem = cap
        .as_ref()
        .and_then(|c| c.pending_keyframe.as_ref())
        .map(|(name, _)| name.strip_suffix(".png").unwrap_or(name.as_str()));
    let (cam_pos, hero_box) = match cam_q.single() {
        Ok((camera, cam_tf)) => (
            cam_tf.translation(),
            compute_hero_screen_box(camera, cam_tf, mm_to_vec3(sim.hero().pos_mm), width, height),
        ),
        Err(_) => (Vec3::ZERO, None),
    };
    let cpu_work_us = (clock.frame_work_start.elapsed().as_micros() as u64).max(1_000);
    if let Err(err) = rec.record_frame(
        frame,
        &sim,
        &vfx_tel,
        &anim_tel,
        cam_pos,
        clock.cam_orbit_rad,
        fps,
        cpu_work_us,
        kf_stem,
        hero_box,
    ) {
        if let Some(c) = cap.as_mut() {
            exit.write(c.abort(&err));
        } else {
            eprintln!("[jianghu_poc] track error: {err}");
        }
    }
}

fn request_poc_capture_frame(
    mut commands: Commands,
    mut cap: ResMut<PocOffscreenCapture>,
    arena_assets: Option<Res<PocArenaAssets>>,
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
        if let Some(assets) = arena_assets.as_deref()
            && !assets.all_loaded(&asset_server)
        {
            return;
        }
        if !cap.drain_startup_warmup() {
            return;
        }
    }
    cap.in_flight = Some(Instant::now());
    commands
        .spawn(ReadbackOnce::texture(cap.target.clone()))
        .observe(on_poc_readback_complete);
}

fn on_poc_readback_complete(
    mut event: On<ReadbackComplete>,
    mut cap: ResMut<PocOffscreenCapture>,
    mut track: ResMut<PocTrackRecorder>,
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
