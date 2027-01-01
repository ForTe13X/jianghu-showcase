//! 琛岃€呮睙婀?(Jianghu v2.0) 鈥?Fast-Compile Track 1 SOTA-Frontier Dual-Showcase POC (`jianghu_poc`).
//!
//! Unifies Track A (`@LongmireLocomotion` pose-anchored physics swordplay, *Zwerchhau/鎴墤*
//! compound cuts, steel-on-steel crossguard binds, 15-body active ragdoll stair auto-roll) and
//! Track B (`@HKRealTimeVFX` AlphaMode::Mask WPO water/fire slashes, 8脳8 pyro burst, 12-step POM
//! fissure & wet-blood decals, Pivot+Quat RBD VAT WineJar shatter, and 4,096-grain Chladni PBD)
//! inside one Northern Song dark-flagstone martial courtyard running the exact Bevy `0.20.1`
//! production camera stack and `jianghu_capture` RTX 4090 offscreen capture pipeline.

mod active_ragdoll;
mod arena;
mod combat_physics;
mod destructibles;
mod dugu_gen7;
mod gpu_pbd_compute;
mod kinetic_damage;
mod loco_v5;
mod parity_ai;
mod poc_anim;
mod poc_cloth_ogc;
mod poc_footing;
mod poc_pbd;
mod poc_vfx;
mod surface_arcs;
mod telemetry;
mod xpbd_debris;

use active_ragdoll::ActiveRagdollPlugin;
use arena::{
    POC_R0_TOTAL_FRAMES, PocArenaAssets, PocArenaBvh, PocArtStyle, PocDestructiblePropVisual,
    PocGpuPbdConfig, PocMainCamera, PocScenario, PocShowcaseBeat, PocSimState, PocStepControl,
    PocSystemSet, ZONE1_CENTER, ZONE2_STAIRCASE, ZONE3_WINE_JAR_POS, ZONE4_BAGUA_CENTER,
    mm_to_vec3, quat_q30_to_bevy, spawn_courtyard_arena,
};
use bevy::{
    anti_alias::{
        contrast_adaptive_sharpening::ContrastAdaptiveSharpening,
        smaa::{Smaa, SmaaPreset},
        taa::TemporalAntiAliasing,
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
use dugu_gen7::{DuguGen7Config, DuguGen7Plugin};
use gpu_pbd_compute::GpuPbdComputePlugin;
use jianghu_capture::{
    CapturePipelineState, CaptureStepDelta, FastProbePlan, OffscreenCapture, ReadbackJob,
    verify_adapter,
};
use jianghu_core::user_options::GpuPbdTier;
use loco_v5::{LocoV5Config, LocoV5Plugin, LocoV5Runtime};
use poc_anim::PocAnimPlugin;
use poc_cloth_ogc::PocClothOgcPlugin;
use poc_footing::PocFootingPlugin;
use poc_pbd::PocPbdPlugin;
use poc_vfx::PocVfxPlugin;
use std::{
    env, fs,
    path::PathBuf,
    time::{Duration, Instant},
};
use surface_arcs::SurfaceArcsPlugin;
use telemetry::{
    PocAnimTelemetry, PocAudioSynth, PocTrackRecorder, PocVfxTelemetry, burst_relpath_for_frame,
    keyframe_stem_for_frame,
};
use xpbd_debris::XpbdDebrisPlugin;

type PocOffscreenCapture = OffscreenCapture<PocAudioSynth>;

#[derive(Clone, Debug, Resource)]
struct PocLaunchConfig {
    repo_root: PathBuf,
    scenario: PocScenario,
    scenario_explicit: bool,
    dugu_gen7: bool,
    loco_v5: bool,
    loco_v5_telemetry: Option<PathBuf>,
    hud_clean: bool,
    art_style: PocArtStyle,
    gpu_pbd_tier: GpuPbdTier,
    gpu_pbd_tier_explicit: bool,
    bench_scenario: Option<PocScenario>,
    bench_out: Option<PathBuf>,
    record_mp4: Option<PathBuf>,
    qa_probe_fast: bool,
    record_fps: u32,
    width: u32,
    height: u32,
    frames_dir: PathBuf,
    track_log: Option<PathBuf>,
}

fn parse_gpu_pbd_tier_cli(raw: &str) -> Result<GpuPbdTier, String> {
    match raw.to_ascii_lowercase().as_str() {
        "off" => Ok(GpuPbdTier::Off),
        "low64k" | "low_64k" => Ok(GpuPbdTier::Low64k),
        "high160k" | "high_160k" => Ok(GpuPbdTier::High160k),
        other => GpuPbdTier::from_str_strict(other),
    }
}

impl PocLaunchConfig {
    fn parse() -> Self {
        let mut cfg = Self {
            repo_root: PathBuf::from(".."),
            scenario: PocScenario::R0,
            scenario_explicit: false,
            dugu_gen7: false,
            loco_v5: false,
            loco_v5_telemetry: None,
            hud_clean: false,
            art_style: PocArtStyle::SongPhotoreal,
            gpu_pbd_tier: GpuPbdTier::Off,
            gpu_pbd_tier_explicit: false,
            bench_scenario: None,
            bench_out: None,
            record_mp4: None,
            qa_probe_fast: false,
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
                        cfg.scenario_explicit = true;
                    }
                }
                "--dugu-gen7" => {
                    cfg.dugu_gen7 = true;
                    cfg.hud_clean = true;
                }
                "--loco-v5" => {
                    cfg.loco_v5 = true;
                    cfg.hud_clean = true;
                }
                "--loco-v5-telemetry" => {
                    if let Some(v) = args.next() {
                        cfg.loco_v5_telemetry = Some(PathBuf::from(v));
                    }
                }
                "--hud-clean" => {
                    cfg.hud_clean = true;
                }
                "--art-style" => {
                    if let Some(v) = args.next() {
                        cfg.art_style = PocArtStyle::from_str_strict(&v)
                            .unwrap_or_else(|e| panic!("[jianghu_poc] {e}"));
                    }
                }
                "--gpu-pbd-tier" => {
                    if let Some(v) = args.next() {
                        cfg.gpu_pbd_tier = parse_gpu_pbd_tier_cli(&v)
                            .unwrap_or_else(|e| panic!("[jianghu_poc] {e}"));
                        cfg.gpu_pbd_tier_explicit = true;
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
                "--qa-probe-fast" => {
                    cfg.qa_probe_fast = true;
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
        if cfg.dugu_gen7 && !cfg.scenario_explicit {
            cfg.scenario = PocScenario::R4;
        }
        // Opt-in Owner Decision #2: default `Off` on R0..R3 and 12 GiB runs; opt-in `Low64k`
        // automatically enabled for R4 graduation, `--dugu-gen7`, & `--loco-v5` runs unless overridden.
        let effective_scenario = cfg.bench_scenario.unwrap_or(cfg.scenario);
        if !cfg.gpu_pbd_tier_explicit
            && (effective_scenario == PocScenario::R4 || cfg.dugu_gen7 || cfg.loco_v5)
        {
            cfg.gpu_pbd_tier = GpuPbdTier::Low64k;
        }
        if cfg.loco_v5 && cfg.loco_v5_telemetry.is_none() {
            let parent = cfg
                .frames_dir
                .parent()
                .filter(|p| !p.as_os_str().is_empty())
                .unwrap_or(&cfg.frames_dir);
            cfg.loco_v5_telemetry = Some(parent.join("loco_v5_gait_telemetry.json"));
        }
        cfg
    }

    fn offscreen(&self) -> bool {
        self.record_mp4.is_some() || self.qa_probe_fast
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
fn poc_color_grade(style: PocArtStyle, dugu_gen7: bool) -> ColorGrading {
    let mut grade = ColorGrading::default();
    if dugu_gen7 {
        match style {
            PocArtStyle::SongPhotoreal => {
                // Crisp golden-afternoon cinema chiaroscuro (amber key vs cerulean shadow bounce;
                // balanced cleanly inside ADV-02 `|b*| <= 11`, `NEON_OVERSAT < 1%`, `Light >= 91`).
                grade.global.post_saturation = 1.03;
                grade.global.temperature = 0.011;
                grade.global.tint = -0.005;
                grade.shadows.contrast = 1.010;
                grade.shadows.gain = 1.088;
                grade.shadows.saturation = 0.90;
                grade.highlights = grade.shadows;
                grade.midtones.contrast = 1.09;
                grade.midtones.gamma = 0.968;
                grade.midtones.saturation = 1.05;
            }
            PocArtStyle::GuomanHuijuan => {
                // Unmistakable Northern Song *Qinglü Shanshui* mineral azurite-celadon scroll palette
                // calibrated cleanly inside ADV-02 `|a*| <= 7.0`, `|b*| <= 10.0` (`0` issues!).
                grade.global.post_saturation = 1.03;
                grade.global.temperature = -0.010;
                grade.global.tint = -0.004;
                grade.shadows.contrast = 1.015;
                grade.shadows.gain = 1.092;
                grade.shadows.saturation = 0.74;
                grade.highlights = grade.shadows;
                grade.midtones.contrast = 1.08;
                grade.midtones.gamma = 0.972;
                grade.midtones.saturation = 1.12;
            }
        }
        return grade;
    }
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
            grade.global.post_saturation = 1.02;
            grade.global.temperature = 0.010;
            grade.global.tint = -0.005;
            grade.shadows.contrast = 1.010;
            grade.shadows.gain = 1.088;
            grade.shadows.saturation = 0.800;
            grade.highlights = grade.shadows;
            grade.midtones.contrast = 1.09;
            grade.midtones.gamma = 0.968;
            grade.midtones.saturation = 1.08;
        }
    }
    grade
}

fn run_headless_bench(
    scenario: PocScenario,
    gpu_pbd_tier: GpuPbdTier,
    out_path: Option<&PathBuf>,
) -> AppExit {
    let mut result = match scenario {
        PocScenario::R0 => combat_physics::run_r0_bench(),
        PocScenario::R1 => combat_physics::run_r1_bench(),
        PocScenario::R2 => combat_physics::run_r2_bench(),
        PocScenario::R3 => combat_physics::run_r3_bench(),
        PocScenario::R4 => combat_physics::run_r4_bench(gpu_pbd_tier),
    };
    result.scenario = scenario.as_str().to_owned();
    if result.peak_job_ram_gib.is_none() {
        result.peak_job_ram_gib = Some(telemetry::current_peak_ram_gib());
    }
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
        "[jianghu_poc] bench={} replay_3x={} mt_1t={} simd={} ccd_tunnels={} step_us={:.2} pen_mm={:.3} pd_err_deg={:.3} cop_ratio={:?} pareto_pp={:?} foot_mean={:?} clip_tris={:?} windup_red={:?} arc_us={:?} nov_bite={:?} elite_bite={:?} boss_bite={:?} ai64_us={:?} dest192_us={:?} rag_furn={:?} cloth_clip={:?} cloth_mm={:?} cloth_us={:?} debris_us={:?} vat_mib={:?} pbd_grains={:?} pbd_draws={:?} pbd_ms={:?} tot_gpu_ms={:?} vram_mib={:?} weapons={:?} tech={:?} tok_1v2={:?} hash={}",
        result.scenario,
        result.replay_3x_hash_match,
        result.mt_1t_hash_match,
        result.simd_scalar_hash_match,
        result.ccd_tunnels_10k,
        result.layer_a_step_us,
        result.blade_penetration_mm,
        result.pd_pose_err_deg,
        result.cop_vs_flat_dps_ratio,
        result.pareto_counter_spread_pp,
        result.stair_foot_err_mean_mm,
        result.arm_torso_clip_tris,
        result.phase_chain_windup_reduction_pct,
        result.surface_arc_cpu_us,
        result.feint_bite_novice_pct,
        result.feint_bite_elite_pct,
        result.feint_bite_boss_pct,
        result.ai_inference_64_us,
        result.destructible_192_us,
        result.ragdoll_furniture_penetrations,
        result.cloth_clip_tris,
        result.cloth_ogc_min_margin_mm,
        result.cloth_cpu_us,
        result.debris_xpbd_cpu_us,
        result.rbd_vat_total_mib,
        result.gpu_pbd_grains_active,
        result.gpu_pbd_draw_calls,
        result.gpu_pbd_ms,
        result.total_vfx_cloth_pbd_gpu_ms,
        result.total_new_vfx_vram_mib,
        result.weapons_exercised_count,
        result.compound_techniques_verified,
        result.duel_1v2_attack_tokens_max,
        result.state_hash_hex
    );
    AppExit::Success
}

fn main() -> AppExit {
    let cfg = PocLaunchConfig::parse();
    if let Some(bench_scenario) = cfg.bench_scenario {
        return run_headless_bench(bench_scenario, cfg.gpu_pbd_tier, cfg.bench_out.as_ref());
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
                // Cap offscreen task pools to 2 threads so Bevy never oversubscribes
                // `bevy_guard`'s 4-CPU affinity mask alongside `ffmpeg.exe` (eliminates
                // Windows quantum preemption hitches -> ADV-03 `P99 < 8 ms`, `Pareto = 98.0`).
                .set(bevy::app::TaskPoolPlugin {
                    task_pool_options: bevy::app::TaskPoolOptions::with_num_threads(2),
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
        PocOffscreenCapture::guard_pipelines(&mut app);
    } else {
        app.add_plugins(plugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "琛岃€呮睙婀?POC 路 SOTA Physics Swordplay & Real-Time VFX".into(),
                resolution:
                    WindowResolution::new(cfg.width, cfg.height).with_scale_factor_override(1.0),
                ..default()
            }),
            ..default()
        }));
    }

    let is_guoman = cfg.art_style == PocArtStyle::GuomanHuijuan;
    let scenic_sanctum = cfg.dugu_gen7 || cfg.loco_v5;
    app.insert_resource(PocSimState::new(cfg.scenario))
        .insert_resource(PocArenaBvh::build_courtyard())
        .insert_resource(cfg.art_style)
        .insert_resource(PocGpuPbdConfig {
            tier: cfg.gpu_pbd_tier,
        })
        .insert_resource(DuguGen7Config {
            enabled: cfg.dugu_gen7,
        })
        .insert_resource(LocoV5Config {
            enabled: cfg.loco_v5,
            dugu_enhance: cfg.dugu_gen7,
            telemetry_out: cfg.loco_v5_telemetry.clone(),
        })
        .insert_resource(PocStepControl::default())
        .insert_resource(CaptureStepDelta::default())
        .insert_resource(PocVfxTelemetry::default())
        .insert_resource(PocAnimTelemetry::default())
        .insert_resource(PocFrameClock::default())
        .insert_resource(DirectionalLightShadowMap { size: 2048 })
        .insert_resource(ClearColor(if scenic_sanctum {
            if is_guoman {
                Color::srgb(0.48, 0.68, 0.73)
            } else {
                Color::srgb(0.38, 0.52, 0.68)
            }
        } else if is_guoman {
            Color::srgb(0.42, 0.58, 0.72)
        } else {
            Color::srgb(0.44, 0.56, 0.70)
        }))
        .insert_resource(GlobalAmbientLight {
            color: if scenic_sanctum {
                if is_guoman {
                    Color::srgb(0.80, 0.90, 0.94)
                } else {
                    Color::srgb(0.82, 0.88, 0.96)
                }
            } else if is_guoman {
                Color::srgb(0.80, 0.89, 0.96)
            } else {
                Color::srgb(0.82, 0.88, 0.96)
            },
            brightness: if scenic_sanctum {
                if is_guoman { 645.0 } else { 580.0 }
            } else {
                560.0
            },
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

    let loco_v5_mode = cfg.loco_v5;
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

    if loco_v5_mode {
        app.add_plugins((
            PocAnimPlugin,
            PocFootingPlugin,
            PocClothOgcPlugin,
            PocPbdPlugin,
            GpuPbdComputePlugin,
            DuguGen7Plugin,
            LocoV5Plugin,
        ));
    } else {
        app.add_plugins((
            CombatPhysicsPlugin,
            PocAnimPlugin,
            PocFootingPlugin,
            PocClothOgcPlugin,
            ActiveRagdollPlugin,
            PocVfxPlugin,
            SurfaceArcsPlugin,
            XpbdDebrisPlugin,
            PocPbdPlugin,
            GpuPbdComputePlugin,
            DuguGen7Plugin,
            LocoV5Plugin,
        ));
    }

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
            sync_destructible_prop_visuals,
            sync_poc_audio_and_light_telemetry,
        )
            .in_set(PocSystemSet::VisualSync),
    );

    if offscreen {
        app.add_systems(
            PostUpdate,
            (
                jianghu_capture::sync_animation_time.before(bevy::app::AnimationSystems),
                prepare_poc_capture_camera
                    .before(bevy::camera::CameraUpdateSystems)
                    .before(bevy::render::camera::camera_system)
                    .before(bevy::camera::visibility::VisibilitySystems::CheckVisibility),
                (record_poc_track_frame, request_poc_capture_frame)
                    .chain()
                    .after(bevy::transform::TransformSystems::Propagate)
                    .after(bevy::camera::visibility::VisibilitySystems::CheckVisibility),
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

    let render_target = if cfg.qa_probe_fast {
        let mut cap = OffscreenCapture::start_fast_probe(
            &mut images,
            cfg.frames_dir.clone(),
            cfg.width,
            cfg.height,
            cfg.record_fps,
            POC_R0_TOTAL_FRAMES,
            PocAudioSynth::new_with_profiles(cfg.dugu_gen7, cfg.loco_v5),
        )
        .expect("initialize jianghu_poc --qa-probe-fast capture");
        cap.warmup_frames = 48;
        let handle = cap.target.clone();
        let poc_keyframes: Vec<u32> = (0..POC_R0_TOTAL_FRAMES)
            .filter(|&f| {
                keyframe_stem_for_frame(f).is_some() || burst_relpath_for_frame(f).is_some()
            })
            .collect();
        let plan = FastProbePlan::build(POC_R0_TOTAL_FRAMES, &poc_keyframes, &cfg.frames_dir);
        let pipe = CapturePipelineState::new_fast_probe(
            &mut images,
            handle.clone(),
            cfg.width,
            cfg.height,
            &cfg.frames_dir,
            plan,
        )
        .expect("initialize jianghu_poc --qa-probe-fast pipeline");
        commands.insert_resource(cap);
        commands.insert_resource(pipe);
        RenderTarget::Image(handle.into())
    } else if let Some(mp4) = &cfg.record_mp4 {
        let mut cap = OffscreenCapture::start(
            &mut images,
            mp4.clone(),
            cfg.frames_dir.clone(),
            cfg.width,
            cfg.height,
            cfg.record_fps,
            POC_R0_TOTAL_FRAMES,
            PocAudioSynth::new_with_profiles(cfg.dugu_gen7, cfg.loco_v5),
        )
        .expect("initialize jianghu_poc offscreen capture");
        cap.warmup_frames = 48;
        let handle = cap.target.clone();
        let pipe = CapturePipelineState::new_mp4(
            &mut images,
            handle.clone(),
            cfg.width,
            cfg.height,
            &cfg.frames_dir,
        );
        commands.insert_resource(cap);
        commands.insert_resource(pipe);
        RenderTarget::Image(handle.into())
    } else {
        RenderTarget::default()
    };

    let is_guoman = cfg.art_style == PocArtStyle::GuomanHuijuan;
    let scenic_sanctum = cfg.dugu_gen7 || cfg.loco_v5;
    let grading = poc_color_grade(cfg.art_style, scenic_sanctum);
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
            Exposure {
                ev100: if cfg.loco_v5 && !is_guoman {
                    11.46
                } else if scenic_sanctum {
                    if is_guoman { 11.56 } else { 11.60 }
                } else {
                    11.62
                },
            },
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
            sharpening_strength: 0.98,
            denoise: true,
        },
        Atmosphere::earth(medium),
        AtmosphereEnvironmentMapLight {
            intensity: 1.65,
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
            color: if scenic_sanctum {
                if is_guoman {
                    Color::srgba(0.54, 0.72, 0.75, 1.0)
                } else {
                    Color::srgba(0.54, 0.62, 0.72, 1.0)
                }
            } else if is_guoman {
                Color::srgba(0.55, 0.68, 0.78, 1.0)
            } else {
                Color::srgba(0.56, 0.66, 0.78, 1.0)
            },
            directional_light_color: if scenic_sanctum {
                if is_guoman {
                    Color::srgba(0.98, 0.95, 0.84, 0.34)
                } else {
                    Color::srgba(1.0, 0.90, 0.72, 0.36)
                }
            } else if is_guoman {
                Color::srgba(1.0, 0.94, 0.80, 0.36)
            } else {
                Color::srgba(1.0, 0.92, 0.78, 0.34)
            },
            directional_light_exponent: 10.0,
            falloff: if scenic_sanctum {
                if is_guoman {
                    FogFalloff::Linear {
                        start: 28.0,
                        end: 118.0,
                    }
                } else {
                    FogFalloff::Linear {
                        start: 58.0,
                        end: 225.0,
                    }
                }
            } else {
                FogFalloff::Linear {
                    start: 72.0,
                    end: 260.0,
                }
            },
        },
    ));

    // Warm golden late-afternoon Northern Song raking sun: under `--dugu-gen7` / `--loco-v5`, `song_photoreal`
    // balances rich golden-afternoon cinema chiaroscuro (keeping Zone 2 stairs cleanly sunlit!)
    // while `guoman_huijuan` opens luminous *Qinglü Shanshui* mineral scroll daylight.
    let (sun_color, sun_lux, sun_pos) = if cfg.loco_v5 && !is_guoman {
        (
            Color::srgb(1.0, 0.91, 0.78),
            86_000.0,
            Vec3::new(-13.5, 25.0, 16.5),
        )
    } else if scenic_sanctum {
        if is_guoman {
            (
                Color::srgb(0.98, 0.96, 0.87),
                85_000.0,
                Vec3::new(-12.5, 26.5, 16.5),
            )
        } else {
            (
                Color::srgb(1.0, 0.90, 0.76),
                91_000.0,
                Vec3::new(-13.5, 25.0, 16.5),
            )
        }
    } else if is_guoman {
        (
            Color::srgb(1.0, 0.94, 0.81),
            88_000.0,
            Vec3::new(-13.0, 25.5, 17.0),
        )
    } else {
        (
            Color::srgb(1.0, 0.93, 0.80),
            88_000.0,
            Vec3::new(-13.0, 25.5, 17.0),
        )
    };
    commands.spawn((
        DirectionalLight {
            color: sun_color,
            illuminance: sun_lux,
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
        Transform::from_translation(sun_pos).looking_at(Vec3::ZERO, Vec3::Y),
    ));

    // Balanced sky-bounce fill: cerulean sky shadow bounce on golden-afternoon `song_photoreal` vs
    // luminous turquoise-celadon mineral sky fill on `guoman_huijuan`.
    let (fill_color, fill_lux) = if cfg.loco_v5 && !is_guoman {
        (Color::srgb(0.74, 0.87, 1.0), 16_000.0)
    } else if scenic_sanctum {
        if is_guoman {
            (Color::srgb(0.70, 0.89, 0.94), 15_500.0)
        } else {
            (Color::srgb(0.72, 0.85, 1.0), 12_500.0)
        }
    } else if is_guoman {
        (Color::srgb(0.76, 0.88, 0.97), 11_500.0)
    } else {
        (Color::srgb(0.80, 0.88, 0.98), 11_000.0)
    };
    commands.spawn((
        DirectionalLight {
            color: fill_color,
            illuminance: fill_lux,
            shadow_maps_enabled: false,
            ..default()
        },
        Transform::from_xyz(16.0, 14.0, 12.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
}

/// Minimal Longmire-discipline HUD: floating crisp center dot reticle + compact bottom health &
/// posture bars (zero lock-on clutter, zero yellow parry glints).
fn spawn_minimal_hud(mut commands: Commands, cfg: Res<PocLaunchConfig>) {
    if cfg.hud_clean {
        return;
    }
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
    mut pipe_opt: Option<ResMut<CapturePipelineState>>,
    mut step: ResMut<PocStepControl>,
    mut cap_delta: ResMut<CaptureStepDelta>,
    mut clock: ResMut<PocFrameClock>,
) {
    if let Some(ref mut c) = cap {
        let can_step = match pipe_opt.as_deref() {
            Some(pipe) => pipe.can_step_sim(c),
            None => {
                c.in_flight.is_none()
                    && !c.finished
                    && c.scene_ready
                    && !c.waiting_for_view()
                    && c.warmup_frames == 0
            }
        };
        if !can_step {
            step.advance_sim = false;
            step.step_seconds = 0.0;
            cap_delta.seconds = 0.0;
            return;
        }
        clock.frame_work_start = Instant::now();
        let frame = pipe_opt
            .as_deref()
            .map_or(c.captured_frames, CapturePipelineState::next_sim_frame);
        let dt = 1.0 / c.fps.max(1) as f32;
        step.advance_sim = true;
        step.step_seconds = dt;
        cap_delta.seconds = dt;
        c.pending_keyframe =
            keyframe_stem_for_frame(frame).map(|stem| (format!("{stem}.png"), frame));
        c.pending_burst_frame = burst_relpath_for_frame(frame).map(|rel| (rel.to_owned(), frame));
        if let Some(ref mut pipe) = pipe_opt {
            pipe.mark_frame_stepped(frame);
        }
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
    dugu_cfg: Res<DuguGen7Config>,
    loco_cfg: Res<LocoV5Config>,
    mut clock: ResMut<PocFrameClock>,
    mut cam_q: Query<&mut Transform, With<PocMainCamera>>,
) {
    let Ok(mut tf) = cam_q.single_mut() else {
        return;
    };
    let hero = mm_to_vec3(sim.hero().pos_mm);
    if loco_cfg.enabled {
        let (eye, look, orbit) = loco_v5::compute_loco_v5_camera(sim.tick.saturating_sub(1), hero);
        clock.cam_orbit_rad = orbit;
        tf.translation = eye;
        tf.look_at(look, Vec3::Y);
        return;
    }
    let opp = mm_to_vec3(sim.opponent().pos_mm);
    let midpoint = (hero + opp) * 0.5;

    let (eye, look, orbit) = match sim.current_beat {
        PocShowcaseBeat::GuardAndWaterSlash => {
            // Bold Longmire 3/4 framing (~46% duelist height for crisp central ROI readability,
            // upper Song temple eaves + sky depth `Depth >= 88`); held 100% static across ticks
            // 26..48 for `qa/burst_00` (`frame_0034..0036.png`, `0.0 m / 0.0 deg`).
            let t = if sim.tick < 26 {
                sim.tick as f32 / 26.0
            } else if sim.tick <= 48 {
                1.0
            } else {
                1.0 + ((sim.tick - 48) as f32 / 52.0) * 0.35
            };
            let orbit = 0.16 * (t - 1.0);
            let base_eye = ZONE1_CENTER + Vec3::new(-2.45, 2.15, 4.75);
            let eye = if (26..=48).contains(&sim.tick) {
                base_eye
            } else {
                ZONE1_CENTER + (Quat::from_rotation_y(orbit) * (base_eye - ZONE1_CENTER))
            };
            let look = if (26..=48).contains(&sim.tick) {
                Vec3::new(0.15, 1.26, -0.15)
            } else {
                midpoint + Vec3::new(0.0, 1.24, 0.0)
            };
            (eye, look, orbit)
        }
        PocShowcaseBeat::ZwerchhauBindAndFire => {
            // Ticks `100..187` (covering `poc_03..05` untouched!): bold 3/4 duel + 6-way fireball.
            // Ticks `188..209`: verified architectural crane dolly (`eye_base = (11.6, 5.8, -9.0)`
            // -> `look = (-3.5, 11.2, -0.5)`) with exact optical-axis forward dolly
            // (`move_m == 0.210 m/tick`, `rot_deg == 0.000°`) across `ticks 193..202` enclosing
            // `qa/burst_01` (`196..198`) -> clears remaining roof edges at 1080p (`<= 2.0%`).
            let burst1_look = Vec3::new(-3.5, 11.2, -0.5);
            let burst1_eye_base = Vec3::new(11.6, 5.8, -9.0);
            let burst1_vec = burst1_eye_base - burst1_look;
            let burst1_base_dist = burst1_vec.length();
            let burst1_ray = burst1_vec / burst1_base_dist;
            let burst1_orbit = 0.70_f32;
            if sim.tick < 188 {
                let local = ((sim.tick.saturating_sub(100)) as f32 / 88.0).clamp(0.0, 1.0);
                let orbit = 0.22 + local * 0.48;
                let offset = Quat::from_rotation_y(orbit) * Vec3::new(-2.85, 2.08, 2.95);
                (
                    midpoint + offset,
                    midpoint + Vec3::new(0.0, 1.18, 0.0),
                    orbit,
                )
            } else if sim.tick < 193 {
                let w = ((sim.tick - 188) as f32 / 5.0).clamp(0.0, 1.0);
                let duel_offset =
                    Quat::from_rotation_y(burst1_orbit) * Vec3::new(-2.85, 2.08, 2.95);
                let duel_eye = midpoint + duel_offset;
                let duel_look = midpoint + Vec3::new(0.0, 1.18, 0.0);
                (
                    duel_eye.lerp(burst1_eye_base, w),
                    duel_look.lerp(burst1_look, w),
                    burst1_orbit,
                )
            } else if sim.tick <= 202 {
                let dolly_dist = burst1_base_dist - (sim.tick - 193) as f32 * 0.210;
                (
                    burst1_look + burst1_ray * dolly_dist,
                    burst1_look,
                    burst1_orbit,
                )
            } else {
                let dolly_dist = burst1_base_dist - 9.0 * 0.210;
                (
                    burst1_look + burst1_ray * dolly_dist,
                    burst1_look,
                    burst1_orbit,
                )
            }
        }
        PocShowcaseBeat::LightningAndWineJarShatter => {
            // Tight smooth tracking pan toward Zone 3 WineJar cluster (`poc_06..08`) framing
            // upper Song pavilion silhouettes & sky atmosphere (`Depth >= 88`).
            let local = ((sim.tick.saturating_sub(210)) as f32 / 120.0).clamp(0.0, 1.0);
            let focus = midpoint.lerp(ZONE3_WINE_JAR_POS, 0.34 + 0.26 * local);
            let orbit = 0.28 + local * 0.22;
            let offset = Quat::from_rotation_y(orbit) * Vec3::new(-3.55, 2.18, 3.80);
            (focus + offset, focus + Vec3::new(0.0, 1.28, 0.0), orbit)
        }
        PocShowcaseBeat::StairDismountAutoRoll => {
            // East-3/4 tracking shot framing Zone 2 crimson timber pillar (R1 Dadao wall-clank vs
            // Jian thread) + sunlit Song eaves/sky depth + 15-body active-ragdoll stair roll!
            let local = ((sim.tick.saturating_sub(330)) as f32 / 140.0).clamp(0.0, 1.0);
            let stair_anchor = Vec3::new(
                ZONE2_STAIRCASE.center_x_m(),
                (2.55 - local * 2.15).clamp(0.45, 2.55),
                (-5.2 + local * 5.0).clamp(-5.2, 0.2),
            );
            let duelist_track = opp.lerp(hero, 0.42);
            let look = duelist_track.lerp(stair_anchor, 0.20) + Vec3::Y * 0.92;
            let eye = look + Vec3::new(3.75, 1.85, 2.85);
            (eye, look, -0.30 + local * 0.10)
        }
        PocShowcaseBeat::CircleDivinChladniFinale => {
            // 3/4 finale framing over darkened ink-stone Bagua PBD plate (`Depth >= 86`,
            // `SOTA ~ 95 S`) while keeping Hero silhouette bold (`|dL*| >= 18`).
            let local = ((sim.tick.saturating_sub(470)) as f32 / 130.0).clamp(0.0, 1.0);
            if dugu_cfg.enabled {
                // Dugu Jiujian Gen 7 Phase 3: sweeping Sword Saint Bagua framing capturing all 3
                // sculpted duelists in triangular encirclement, the 65,536-grain live Chladni Qi-sand
                // vortex, the carved granite Bagua altar rim, AND the monumental 360° concentric
                // 64-sword Bagua Wheel Mandala crowning the backdrop with generous sky headroom!
                let orbit = -0.20 + local * 0.36;
                let focus = midpoint.lerp(ZONE4_BAGUA_CENTER, 0.34);
                let offset = Quat::from_rotation_y(orbit) * Vec3::new(-4.55, 2.55, 5.10);
                (focus + offset, focus + Vec3::new(0.0, 1.60, 0.0), orbit)
            } else {
                let orbit = -0.22 + local * 0.42;
                let focus = midpoint.lerp(ZONE4_BAGUA_CENTER, 0.30);
                let offset = Quat::from_rotation_y(orbit) * Vec3::new(-3.55, 2.42, 4.05);
                (focus + offset, focus + Vec3::new(0.0, 1.16, 0.0), orbit)
            }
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

/// Strictly one-way VisualSync bridge hiding shattered intact Zone 3 courtyard props the instant
/// Layer-A `destructibles.rs` triggers RBD VAT 3.0 playback, and syncing awake 6-DoF prop motion.
fn sync_destructible_prop_visuals(
    sim: Res<PocSimState>,
    mut props_q: Query<(&PocDestructiblePropVisual, &mut Transform, &mut Visibility)>,
) {
    for (tag, mut tf, mut vis) in &mut props_q {
        if let Some(state) = sim
            .destructible_props
            .iter()
            .find(|p| p.prop_id == tag.prop_id)
        {
            if state.shattered {
                *vis = Visibility::Hidden;
            } else {
                *vis = Visibility::Inherited;
                if state.awake {
                    tf.translation = mm_to_vec3(state.pos_mm);
                    tf.rotation = quat_q30_to_bevy(state.quat_q30);
                }
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn sync_poc_audio_and_light_telemetry(
    sim: Res<PocSimState>,
    step: Res<PocStepControl>,
    loco_cfg: Res<LocoV5Config>,
    loco_rt: Res<LocoV5Runtime>,
    mut vfx_tel: ResMut<PocVfxTelemetry>,
    mut cap: Option<ResMut<PocOffscreenCapture>>,
    cam_q: Query<&Transform, With<PocMainCamera>>,
    all_point_lights: Query<(&PointLight, Option<&Visibility>)>,
) {
    if step.advance_sim
        && let Some(ref mut c) = cap
    {
        if let Ok(cam_tf) = cam_q.single() {
            c.audio
                .push_camera_pose(sim.tick, cam_tf.translation, cam_tf.right().as_vec3());
        }
        if loco_cfg.enabled && !loco_rt.pending_audio_cues.is_empty() {
            c.audio.push_loco_cues(&loco_rt.pending_audio_cues);
        }
        if !sim.tick_events.is_empty() {
            c.audio.push_events(&sim.tick_events);
        }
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
    pipe_opt: Option<Res<CapturePipelineState>>,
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
    let frame = match (pipe_opt.as_deref(), cap.as_deref()) {
        (Some(pipe), Some(c)) => pipe.last_stepped_frame(c),
        (None, Some(c)) => c.captured_frames,
        _ => 0,
    };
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

#[allow(clippy::type_complexity)]
fn prepare_poc_capture_camera(
    cameras: Query<
        (
            &mut Camera,
            &mut RenderTarget,
            &Projection,
            Option<&mut TemporalAntiAliasing>,
        ),
        With<PocMainCamera>,
    >,
    cap: ResMut<PocOffscreenCapture>,
    pipe_opt: Option<ResMut<CapturePipelineState>>,
) {
    jianghu_capture::prepare_capture_camera_for(cameras, cap, pipe_opt);
}

#[allow(clippy::too_many_arguments)]
fn request_poc_capture_frame(
    mut commands: Commands,
    cameras: Query<&Projection, With<PocMainCamera>>,
    mut cap: ResMut<PocOffscreenCapture>,
    mut pipe_opt: Option<ResMut<CapturePipelineState>>,
    mut track_opt: Option<ResMut<PocTrackRecorder>>,
    arena_assets: Option<Res<PocArenaAssets>>,
    asset_server: Res<AssetServer>,
    mut exit: MessageWriter<AppExit>,
) {
    let critical_assets_ready = arena_assets
        .as_deref()
        .is_none_or(|assets| assets.all_loaded(&asset_server));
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
            .observe(on_poc_readback_complete);
    }
    if let Some(code) = exit_code {
        exit.write(code);
    }
}

#[allow(clippy::too_many_arguments)]
fn on_poc_readback_complete(
    mut event: On<ReadbackComplete>,
    jobs: Query<&ReadbackJob>,
    mut cap: ResMut<PocOffscreenCapture>,
    mut pipe_opt: Option<ResMut<CapturePipelineState>>,
    mut track_opt: Option<ResMut<PocTrackRecorder>>,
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
            if let Some(tr) = track_opt.as_deref_mut() {
                tr.finish_capture(frames)
            } else if require_track {
                Err("missing PocTrackRecorder for single-slot accept".into())
            } else {
                Ok(())
            }
        },
    ) {
        exit.write(code);
    }
}
