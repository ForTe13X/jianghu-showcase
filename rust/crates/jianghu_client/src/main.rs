//! 行者江湖 (Jianghu) Bevy `0.20.1` Client — `survival-lab-audit` isometric-oblique cutaway style,
//! dual-stick + Soul Sacrifice (PSV) Offering Deck real-time action combat indoors & outdoors,
//! destructible props, layered HDR wuxia VFX, 100k-agent tiered Song simulation, and native
//! frame-accurate offscreen MP4 showcase capture.

mod actors;
mod audio_synth;
mod capture;
mod character_ui;
mod foliage_arch;
mod hud;
mod particles;
mod raid_render;
mod showcase;
mod textures;
mod vfx;
mod world_render;
mod wuxia_overlay;

use actors::{
    m, spawn_actors, sync_boss_skinned_animations, sync_hero_skinned_animation,
    sync_hero_uniform_and_aura, sync_npcs_and_projectiles, sync_player_and_telegraph,
};
use audio_synth::{LiveAudioBank, ZoneTheme};
use bevy::{
    anti_alias::{
        contrast_adaptive_sharpening::ContrastAdaptiveSharpening,
        smaa::{Smaa, SmaaPreset},
    },
    app::ScheduleRunnerPlugin,
    audio::{AudioPlugin, AudioSource, PlaybackSettings, Volume},
    camera::{Exposure, Hdr, Projection, RenderTarget, ScalingMode},
    core_pipeline::{
        prepass::{DepthPrepass, NormalPrepass},
        tonemapping::Tonemapping,
    },
    input::mouse::MouseWheel,
    light::{
        Atmosphere, AtmosphereEnvironmentMapLight, CascadeShadowConfigBuilder,
        ShadowFilteringMethod, atmosphere::ScatteringMedium,
    },
    pbr::{
        ContactShadows, DistanceFog, FogFalloff, ScreenSpaceAmbientOcclusion,
        ScreenSpaceAmbientOcclusionQualityLevel,
    },
    post_process::bloom::Bloom,
    prelude::*,
    render::view::ColorGrading,
    window::{PrimaryWindow, WindowResolution},
    winit::WinitPlugin,
};
use capture::{CAPTURE_HEIGHT, CAPTURE_WIDTH, OffscreenCapture, request_capture_frame};
use character_ui::{
    CharacterDrawerState, DrawerTab, PendingUiIntent, handle_character_drawer_clicks,
    spawn_character_drawer, update_character_drawer_left, update_character_drawer_right,
};
use hud::{
    HudDebugState, spawn_hud, update_boss_bar_hud, update_hud_caption_and_combo, update_hud_deck,
    update_hud_panels, update_hud_rage_seal, update_hud_vitals_and_context,
};
use jianghu_core::{ContentRegistry, SaveSnapshot};
use jianghu_sim::{DEFAULT_POPULATION, PlayerIntent, RAGE_MAX_BPS, SimWorld};
use particles::{init_particle_pool, tick_particle_pool};
use raid_render::{spawn_raid_zones_and_chests, sync_maze_mechanisms, sync_raid_zones_and_chests};
use showcase::{ShowcaseDirector, ShowcaseKind};
use std::{
    env,
    path::PathBuf,
    time::{Duration, Instant},
};
use textures::{ProceduralTextures, SongWaterMaterial};
use vfx::{
    WuxiaVfxMaterial, drain_and_spawn_vfx, init_vfx, sync_boss_telegraphs,
    sync_feilong_orbit_sentries, sync_hero_sword_trail, tick_vfx_and_pools,
};
use world_render::{
    SunLight, TimeOfDay, spawn_m3_cruising_boats, spawn_settlement, sync_clue_nodes,
    sync_m3_atmosphere_and_traffic, sync_m18_ambient_vfx, sync_m20_world_dynamics,
    sync_resource_nodes, sync_settlement_state,
};
use wuxia_overlay::{
    spawn_wuxia_overlay, sync_minimap_poi_pips, update_minimap_overlay,
    update_world_nameplates_and_popups,
};

#[derive(Component)]
struct BgmTrackPlayer;

/// Exact isometric-oblique octant angle inherited from sibling `E:\Dev\Bevy\survival-lab-audit`.
const CAMERA_OFFSET: Vec3 = Vec3::new(36.0, 43.0, 40.0);
const VIEW_HEIGHT: f32 = 22.0;

#[derive(Resource)]
pub struct SimRes(pub SimWorld);

#[derive(Clone, Debug, Resource)]
struct LaunchConfig {
    repo_root: PathBuf,
    seed: u64,
    population: usize,
    visible_crowd: usize,
    showcase: Option<ShowcaseKind>,
    record_mp4: Option<PathBuf>,
    record_fps: u32,
    frames_dir: PathBuf,
}

impl LaunchConfig {
    fn parse() -> Self {
        let mut cfg = Self {
            repo_root: PathBuf::from(".."),
            seed: 42,
            population: DEFAULT_POPULATION,
            visible_crowd: 96,
            showcase: None,
            record_mp4: None,
            record_fps: 30,
            frames_dir: PathBuf::from("../reports/raw/bevy_showcase/frames"),
        };
        let mut args = env::args().skip(1);
        while let Some(arg) = args.next() {
            match arg.as_str() {
                "--repo-root" => {
                    if let Some(v) = args.next() {
                        cfg.repo_root = PathBuf::from(v);
                    }
                }
                "--seed" => {
                    if let Some(v) = args.next().and_then(|s| s.parse().ok()) {
                        cfg.seed = v;
                    }
                }
                "--population" => {
                    if let Some(v) = args.next().and_then(|s| s.parse().ok()) {
                        cfg.population = v;
                    }
                }
                "--visible-crowd" => {
                    if let Some(v) = args.next().and_then(|s| s.parse().ok()) {
                        cfg.visible_crowd = v;
                    }
                }
                "--showcase" => cfg.showcase = Some(ShowcaseKind::CombatAndWorld),
                "--life-showcase" => cfg.showcase = Some(ShowcaseKind::WeekLifeChronicle),
                "--qinggong-showcase" => cfg.showcase = Some(ShowcaseKind::QinggongAndMenpai),
                "--citadel-showcase" => cfg.showcase = Some(ShowcaseKind::MenpaiAndCitadel),
                "--crowd-showcase" => {
                    cfg.showcase = Some(ShowcaseKind::CrowdLodOverview);
                    if cfg.visible_crowd < 600 {
                        cfg.visible_crowd = 1_600;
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
                "--frames-dir" => {
                    if let Some(v) = args.next() {
                        cfg.frames_dir = PathBuf::from(v);
                    }
                }
                _ => {}
            }
        }
        cfg
    }

    fn offscreen(&self) -> bool {
        self.showcase.is_some() && self.record_mp4.is_some()
    }
}

#[derive(Resource)]
struct CameraRig {
    focus: Vec3,
    focus_override: Option<Vec2>,
    snap_camera: bool,
    zoom: f32,
    target_zoom: f32,
    orbit_rad: f32,
    target_orbit_rad: f32,
    aim_world_dir: Vec2,
    accum_sec: f32,
}

#[derive(Resource, Default)]
pub struct FrameSimDelta {
    pub seconds: f32,
}

#[derive(Resource)]
pub struct PerfCounter {
    last_instant: Instant,
    pub fps: f32,
}

impl Default for PerfCounter {
    fn default() -> Self {
        Self {
            last_instant: Instant::now(),
            fps: 60.0,
        }
    }
}

fn main() {
    let cfg = LaunchConfig::parse();
    let content = ContentRegistry::load_or_empty(&cfg.repo_root);
    let sim = SimWorld::new(cfg.seed, cfg.population, cfg.visible_crowd, &content);
    println!(
        "[jianghu_client] Seed={} | Pop={} (T0={} T1={} T2={}) | JSON skills={} tiles={} items={} | Backend={}",
        cfg.seed,
        sim.agents.len(),
        sim.agents.tier0_count,
        sim.agents.tier1_count(),
        sim.agents.tier2_count(),
        sim.skills_loaded_count,
        sim.tiles_loaded_count,
        sim.items_loaded_count,
        jianghu_sim::active_backend().label()
    );

    let asset_dir = cfg.repo_root.join("rust/assets");
    let asset_path = if asset_dir.is_dir() {
        asset_dir.to_string_lossy().into_owned()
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
        app.add_plugins(
            plugins.set(WindowPlugin {
                primary_window: Some(Window {
                    title: "行者江湖 · Song Dynasty Real-Time Sandbox (Bevy 0.20)".into(),
                    resolution: WindowResolution::new(CAPTURE_WIDTH, CAPTURE_HEIGHT)
                        .with_scale_factor_override(1.0),
                    ..default()
                }),
                ..default()
            }),
        );
    }

    let start_focus = Vec3::new(m(sim.player.x_mm), 0.9, m(sim.player.z_mm));
    app.add_plugins((
        MaterialPlugin::<SongWaterMaterial>::default(),
        MaterialPlugin::<WuxiaVfxMaterial>::default(),
    ))
    .insert_resource(SimRes(sim))
    .insert_resource(ClearColor(Color::srgb(0.46, 0.58, 0.70)))
    .insert_resource(GlobalAmbientLight {
        color: Color::srgb(0.76, 0.85, 0.96),
        brightness: 165.0,
        ..default()
    })
    .insert_resource(CameraRig {
        focus: start_focus,
        focus_override: None,
        snap_camera: false,
        zoom: 1.15,
        target_zoom: 1.0,
        orbit_rad: 0.0,
        target_orbit_rad: 0.0,
        aim_world_dir: Vec2::X,
        accum_sec: 0.0,
    })
    .insert_resource(FrameSimDelta::default())
    .insert_resource(TimeOfDay::default())
    .insert_resource(PerfCounter::default());

    if let Some(kind) = cfg.showcase {
        app.insert_resource(ShowcaseDirector::new(kind));
    }
    app.insert_resource(cfg);

    app.add_systems(Startup, setup_scene);
    if offscreen {
        app.add_systems(
            Update,
            (
                (
                    step_showcase_offscreen,
                    drain_and_spawn_vfx,
                    sync_settlement_state,
                    sync_raid_zones_and_chests,
                    sync_m3_atmosphere_and_traffic,
                    sync_player_and_telegraph,
                    sync_hero_uniform_and_aura,
                    sync_hero_skinned_animation,
                    sync_boss_skinned_animations,
                    sync_npcs_and_projectiles,
                    sync_boss_telegraphs,
                    sync_hero_sword_trail,
                    tick_vfx_and_pools,
                    tick_particle_pool,
                    update_camera,
                )
                    .chain(),
                (
                    update_hud_panels,
                    sync_resource_nodes,
                    sync_maze_mechanisms,
                    sync_clue_nodes,
                    sync_m18_ambient_vfx,
                    update_hud_caption_and_combo,
                    update_boss_bar_hud,
                    update_hud_deck,
                    update_hud_vitals_and_context,
                    update_hud_rage_seal,
                    update_minimap_overlay,
                    sync_minimap_poi_pips,
                    update_world_nameplates_and_popups,
                    update_character_drawer_left,
                    update_character_drawer_right,
                )
                    .chain(),
                (sync_m20_world_dynamics, sync_feilong_orbit_sentries).chain(),
            )
                .chain(),
        );
        app.add_systems(PostUpdate, request_capture_frame);
    } else {
        app.add_systems(
            Update,
            (
                (
                    handle_character_drawer_clicks,
                    step_interactive_live,
                    play_live_audio_queue,
                    drain_and_spawn_vfx,
                    sync_settlement_state,
                    sync_m20_world_dynamics,
                    sync_raid_zones_and_chests,
                    sync_m3_atmosphere_and_traffic,
                )
                    .chain(),
                (
                    sync_player_and_telegraph,
                    sync_hero_uniform_and_aura,
                    sync_hero_skinned_animation,
                    sync_boss_skinned_animations,
                    sync_npcs_and_projectiles,
                    sync_boss_telegraphs,
                    sync_hero_sword_trail,
                    sync_feilong_orbit_sentries,
                    tick_vfx_and_pools,
                    tick_particle_pool,
                    update_camera,
                )
                    .chain(),
                (
                    update_hud_panels,
                    sync_resource_nodes,
                    sync_maze_mechanisms,
                    sync_clue_nodes,
                    sync_m18_ambient_vfx,
                    update_hud_caption_and_combo,
                    update_boss_bar_hud,
                    update_hud_deck,
                    update_hud_vitals_and_context,
                    update_hud_rage_seal,
                    update_minimap_overlay,
                    sync_minimap_poi_pips,
                    update_world_nameplates_and_popups,
                    update_character_drawer_left,
                    update_character_drawer_right,
                )
                    .chain(),
            )
                .chain(),
        );
    }

    app.run();
}

#[allow(clippy::too_many_arguments)]
fn setup_scene(
    mut commands: Commands,
    cfg: Res<LaunchConfig>,
    director: Option<Res<ShowcaseDirector>>,
    sim_res: Res<SimRes>,
    asset_server: Res<AssetServer>,
    mut images: ResMut<Assets<Image>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut water_materials: ResMut<Assets<SongWaterMaterial>>,
    mut wuxia_materials: ResMut<Assets<WuxiaVfxMaterial>>,
    mut anim_graphs: ResMut<Assets<AnimationGraph>>,
    mut scattering_mediums: ResMut<Assets<ScatteringMedium>>,
    audio_sources: Option<ResMut<Assets<AudioSource>>>,
) {
    if !cfg.offscreen()
        && let Some(mut sources) = audio_sources
    {
        let bank = LiveAudioBank::build(&mut sources);
        commands.spawn((
            BgmTrackPlayer,
            AudioPlayer::new(bank.theme_loops[ZoneTheme::MarketDay as usize].clone()),
            PlaybackSettings::LOOP.with_volume(Volume::Linear(0.85)),
        ));
        commands.insert_resource(bank);
    }
    let sim = &sim_res.0;
    let tex = ProceduralTextures::build(&asset_server, &mut images);
    spawn_settlement(
        &mut commands,
        &mut meshes,
        &mut materials,
        &mut water_materials,
        &tex,
        &sim.scene,
    );
    spawn_m3_cruising_boats(
        &mut commands,
        &mut meshes,
        &mut materials,
        &tex,
        &sim.cruising_boats,
    );
    spawn_raid_zones_and_chests(&mut commands, &mut meshes, &mut materials, &tex, &sim.scene);
    spawn_actors(
        &mut commands,
        &mut meshes,
        &mut materials,
        &mut anim_graphs,
        &tex,
        sim,
    );
    init_vfx(
        &mut commands,
        &mut meshes,
        &mut materials,
        &mut wuxia_materials,
        &tex,
        sim.debris.len(),
    );
    init_particle_pool(&mut commands, &mut meshes, &mut materials, &tex);
    commands.insert_resource(tex);

    let render_target = if let (Some(mp4), Some(dir)) = (&cfg.record_mp4, &director) {
        let cap = OffscreenCapture::start(
            &mut images,
            mp4.clone(),
            cfg.frames_dir.clone(),
            cfg.record_fps,
            dir.total_frames,
        )
        .expect("initialize offscreen FFmpeg capture");
        let handle = cap.target.clone();
        commands.insert_resource(cap);
        RenderTarget::Image(handle.into())
    } else {
        RenderTarget::default()
    };

    let focus = Vec3::new(m(sim.player.x_mm), 0.9, m(sim.player.z_mm));
    let init_zoom = if cfg.showcase == Some(ShowcaseKind::CrowdLodOverview) {
        1.05
    } else {
        1.24
    };
    // AgX-Punchy photorealistic color grading + physical EV100 + Earth sky IBL + GTAO + ContactShadows + SMAA + CAS
    let mut grading = ColorGrading::default();
    grading.global.post_saturation = 1.22;
    grading.global.temperature = 0.022;
    grading.shadows.contrast = 1.05;
    grading.shadows.saturation = 1.06;
    grading.midtones.contrast = 1.13;
    grading.midtones.gamma = 0.94;
    grading.midtones.saturation = 1.09;
    grading.highlights.gain = 1.14;
    grading.highlights.saturation = 1.05;
    let medium = scattering_mediums.add(ScatteringMedium::default());

    let cam_ent = commands
        .spawn((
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
                intensity: 0.11,
                ..Bloom::NATURAL
            },
            Projection::Orthographic(OrthographicProjection {
                scaling_mode: ScalingMode::FixedVertical {
                    viewport_height: VIEW_HEIGHT,
                },
                scale: init_zoom,
                near: -400.0,
                far: 900.0,
                ..OrthographicProjection::default_3d()
            }),
            Transform::from_translation(focus + CAMERA_OFFSET).looking_at(focus, Vec3::Y),
        ))
        .id();
    commands.entity(cam_ent).insert((
        DepthPrepass,
        NormalPrepass,
        Smaa {
            preset: SmaaPreset::Ultra,
        },
        ContrastAdaptiveSharpening {
            enabled: true,
            sharpening_strength: 0.42,
            denoise: true,
        },
        Atmosphere::earth(medium),
        AtmosphereEnvironmentMapLight {
            intensity: 1.05,
            affects_lightmapped_mesh_diffuse: true,
            size: UVec2::new(128, 128),
        },
        ScreenSpaceAmbientOcclusion {
            quality_level: ScreenSpaceAmbientOcclusionQualityLevel::High,
            radius: 0.72,
            constant_object_thickness: 0.25,
        },
        ContactShadows {
            linear_steps: 16,
            thickness: 0.08,
            length: 0.35,
        },
        ShadowFilteringMethod::Gaussian,
        DistanceFog {
            color: Color::srgba(0.68, 0.77, 0.85, 1.0),
            directional_light_color: Color::srgba(1.0, 0.92, 0.78, 0.35),
            directional_light_exponent: 12.0,
            falloff: FogFalloff::Linear {
                start: 112.0,
                end: 410.0,
            },
        },
    ));

    // Physical golden-afternoon Northern Song directional sunlight (~50,000 lux matched to EV100 11.6)
    commands.spawn((
        SunLight,
        DirectionalLight {
            color: Color::srgb(1.0, 0.94, 0.82),
            illuminance: 50_000.0,
            shadow_maps_enabled: true,
            shadow_depth_bias: 0.08,
            shadow_normal_bias: 0.85,
            ..default()
        },
        CascadeShadowConfigBuilder {
            num_cascades: 4,
            minimum_distance: 1.0,
            first_cascade_far_bound: 34.0,
            maximum_distance: 255.0,
            ..default()
        }
        .build(),
        Transform::from_xyz(34.0, 46.0, 22.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));

    spawn_hud(&mut commands, &asset_server, director.is_some());
    spawn_wuxia_overlay(&mut commands, &asset_server, &sim.scene);
    spawn_character_drawer(&mut commands, &asset_server);
}

#[allow(clippy::too_many_arguments)]
fn step_showcase_offscreen(
    mut sim_res: ResMut<SimRes>,
    mut director: ResMut<ShowcaseDirector>,
    mut cap: ResMut<OffscreenCapture>,
    mut rig: ResMut<CameraRig>,
    mut tod: ResMut<TimeOfDay>,
    mut drawer: ResMut<CharacterDrawerState>,
    mut dt_step: ResMut<FrameSimDelta>,
    mut fps_res: ResMut<PerfCounter>,
) {
    let sim = &mut sim_res.0;
    let now = Instant::now();
    let wall = now
        .duration_since(fps_res.last_instant)
        .as_secs_f32()
        .max(0.0005);
    fps_res.last_instant = now;
    fps_res.fps = fps_res.fps * 0.88 + (1.0 / wall).min(240.0) * 0.12;

    if cap.in_flight || cap.finished || !cap.scene_ready {
        dt_step.seconds = 0.0;
        return;
    }
    if cap.warmup_frames > 0 {
        dt_step.seconds = 0.0;
        return;
    }
    let frame = cap.captured_frames;
    let step = director.evaluate(frame, sim);
    tod.phase = step.time_of_day;
    tod.target_phase = step.time_of_day;
    sim.set_solar_clock(step.day_number, step.time_of_day);
    drawer.open = step.drawer_open;
    if let Some(tab_idx) = step.drawer_tab {
        drawer.tab = match tab_idx {
            1 => DrawerTab::Stash,
            2 => DrawerTab::Gems,
            3 => DrawerTab::Curios,
            4 => DrawerTab::Life,
            _ => DrawerTab::Equipped,
        };
    }
    if step.ensure_full_rage {
        sim.grant_rage_bps(RAGE_MAX_BPS);
    }
    if let Some((tx, tz)) = step.teleport_mm {
        sim.player.x_mm = tx;
        sim.player.z_mm = tz;
        sim.player.floor_level = step.teleport_floor.unwrap_or(0);
        sim.player.elevation_mm = if sim.player.floor_level > 0 {
            let b_base = sim
                .scene
                .building_containing(tx, tz)
                .map_or(0, |b| sim.scene.building_base_y_mm(b.id));
            b_base + i32::from(sim.player.floor_level) * 3_450 + 50
        } else {
            sim.scene.terrain_height_at(tx, tz, 20_000).0
        };
        sim.player.vel_x_mm = 0;
        sim.player.vel_y_mm = 0;
        sim.player.vel_z_mm = 0;
        sim.player.air_jumps_used = 0;
        sim.player.on_rooftop = false;
        rig.snap_camera = true;
    }
    rig.focus_override = step.camera_focus_override.map(Vec2::from_array);
    rig.target_zoom = step.target_zoom;
    rig.target_orbit_rad = step.target_orbit_rad;
    if frame == 0 {
        rig.snap_camera = true;
    }
    let substeps = (60 / cap.fps).max(1);
    for sub in 0..substeps {
        let mut sub_intent = step.intent;
        if sub > 0 {
            sub_intent.page_delta = 0;
            sub_intent.dash_pressed = false;
            sub_intent.jump_pressed = false;
            sub_intent.cast_menpai_skill = None;
            sub_intent.cycle_menpai = false;
            sub_intent.trigger_ultimate = false;
            sub_intent.cycle_uniform = false;
            sub_intent.cycle_meridian = false;
            sub_intent.reforge_slot = None;
            sub_intent.swap_inlay = None;
            sub_intent.fuse_jades = false;
            sub_intent.interact_pressed = false;
            sub_intent.equip_stash_idx = None;
            sub_intent.salvage_stash_idx = None;
            sub_intent.reset_raids = false;
            sub_intent.travel_region = None;
            sub_intent.cook_recipe = None;
            sub_intent.rest_at_inn = false;
            sub_intent.sell_material = None;
            sub_intent.ore_forge_slot = None;
        }
        sim.step(sub_intent);
        let tick = sim.tick;
        let theme = ZoneTheme::pick(
            m(sim.player.x_mm),
            m(sim.player.z_mm),
            tod.phase,
            sim.player.combo_timer > 0,
        );
        cap.audio.record_theme(tick, theme);
        cap.audio.record(tick, sim.audio_queue.drain(..));
    }
    dt_step.seconds = substeps as f32 / 60.0;
    if let Some(name) = step.keyframe_name {
        cap.pending_keyframe = Some((name, frame));
    }
}

#[allow(clippy::too_many_arguments)]
fn step_interactive_live(
    cfg: Res<LaunchConfig>,
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut wheel: MessageReader<MouseWheel>,
    gamepads: Query<&Gamepad>,
    window_q: Query<&Window, With<PrimaryWindow>>,
    cam_q: Query<(&Camera, &GlobalTransform), With<Camera3d>>,
    mut rig: ResMut<CameraRig>,
    mut tod: ResMut<TimeOfDay>,
    mut drawer: ResMut<CharacterDrawerState>,
    mut pending_ui: ResMut<PendingUiIntent>,
    mut dbg_state: ResMut<HudDebugState>,
    mut sim_res: ResMut<SimRes>,
    mut dt_step: ResMut<FrameSimDelta>,
    mut fps_res: ResMut<PerfCounter>,
) {
    if keys.just_pressed(KeyCode::KeyC) {
        drawer.open = !drawer.open;
    }
    if drawer.open && keys.just_pressed(KeyCode::Tab) {
        drawer.tab = match drawer.tab {
            DrawerTab::Equipped => DrawerTab::Stash,
            DrawerTab::Stash => DrawerTab::Gems,
            DrawerTab::Gems => DrawerTab::Curios,
            DrawerTab::Curios => DrawerTab::Life,
            DrawerTab::Life => DrawerTab::Equipped,
        };
    }
    if keys.just_pressed(KeyCode::F3) {
        dbg_state.visible = !dbg_state.visible;
    }
    let sim = &mut sim_res.0;
    let dt = time.delta_secs().min(0.05);
    if dt > 0.0001 {
        fps_res.fps = fps_res.fps * 0.90 + (1.0 / dt) * 0.10;
    }
    for ev in wheel.read() {
        rig.target_zoom = (rig.target_zoom - ev.y * 0.12).clamp(0.55, 3.8);
    }
    if !drawer.open && keys.just_pressed(KeyCode::KeyR) {
        rig.target_orbit_rad += std::f32::consts::FRAC_PI_4;
    }
    if keys.just_pressed(KeyCode::KeyT) {
        tod.target_phase = if tod.target_phase < 0.25 {
            0.55
        } else if tod.target_phase < 0.75 {
            0.92
        } else {
            0.0
        };
    }
    tod.phase += (tod.target_phase - tod.phase) * (dt * 2.8).min(1.0);

    // Build screen-relative planar basis from current isometric-oblique camera orbit
    let offset = Quat::from_rotation_y(rig.orbit_rad) * CAMERA_OFFSET;
    let forward = Vec2::new(-offset.x, -offset.z).normalize_or_zero();
    let right = Vec2::new(-forward.y, forward.x);

    let mut raw_move = Vec2::ZERO;
    if keys.pressed(KeyCode::KeyW) {
        raw_move += forward;
    }
    if keys.pressed(KeyCode::KeyS) {
        raw_move -= forward;
    }
    if keys.pressed(KeyCode::KeyD) {
        raw_move += right;
    }
    if keys.pressed(KeyCode::KeyA) {
        raw_move -= right;
    }

    let mut aim = rig.aim_world_dir;
    if let (Ok(win), Ok((cam, cam_tf))) = (window_q.single(), cam_q.single())
        && let Some(cursor) = win.cursor_position()
        && let Ok(ray) = cam.viewport_to_world(cam_tf, cursor)
        && ray.direction.y.abs() > 1e-4
    {
        let hit_t = (0.9 - ray.origin.y) / ray.direction.y;
        let hit = ray.origin + ray.direction * hit_t;
        let delta = Vec2::new(hit.x - m(sim.player.x_mm), hit.z - m(sim.player.z_mm));
        if delta.length_squared() > 0.04 {
            aim = delta.normalize();
        }
    }

    let mut page_delta: i8 = 0;
    if keys.just_pressed(KeyCode::KeyQ) {
        page_delta -= 1;
    }
    if keys.just_pressed(KeyCode::KeyE) {
        page_delta += 1;
    }

    let mut select_slot = None;
    if keys.just_pressed(KeyCode::Digit1) || keys.just_pressed(KeyCode::KeyJ) {
        select_slot = Some(0);
    }
    if keys.just_pressed(KeyCode::Digit2) || keys.just_pressed(KeyCode::KeyK) {
        select_slot = Some(1);
    }
    if keys.just_pressed(KeyCode::Digit3) || keys.just_pressed(KeyCode::KeyL) {
        select_slot = Some(2);
    }

    let ui_act = std::mem::take(&mut *pending_ui);
    let mut trigger_held = mouse.pressed(MouseButton::Left) && !drawer.open;
    let mut guard_held = mouse.pressed(MouseButton::Right) && !drawer.open;
    let mut jump_pressed = keys.just_pressed(KeyCode::Space) && !drawer.open;
    let mut dash_pressed = keys.just_pressed(KeyCode::ShiftLeft) && !drawer.open;
    let mut cast_menpai_skill = if drawer.open {
        None
    } else if keys.just_pressed(KeyCode::Digit4) || keys.just_pressed(KeyCode::KeyZ) {
        Some(0u8) // 丐帮 · 天下无狗
    } else if keys.just_pressed(KeyCode::Digit5) {
        Some(1u8) // 丐帮 · 飞龙在天 (twin orbiting 3D dragon sentries)
    } else if keys.just_pressed(KeyCode::Digit6) {
        Some(2u8) // 大理天龙 · 六脉神剑 (move-and-fire wave shooter)
    } else if keys.just_pressed(KeyCode::Digit7) {
        Some(3u8) // 大理天龙 · 中冲剑 (16 m Qi bazooka cannon)
    } else if keys.just_pressed(KeyCode::Digit8) {
        Some(4u8) // 大理天龙 · 少商剑 (low-profile control pulse)
    } else if keys.just_pressed(KeyCode::Digit9) {
        Some(5u8) // 武当星宿 · 北斗神兽天象阵 (Big Dipper + mythic beast + sky swords)
    } else {
        None
    };
    let cycle_menpai = !drawer.open && keys.just_pressed(KeyCode::KeyP);
    let mut trigger_ultimate = keys.just_pressed(KeyCode::KeyF) && !drawer.open;
    let cycle_uniform = keys.just_pressed(KeyCode::KeyU) || ui_act.cycle_uniform;
    let cycle_meridian = keys.just_pressed(KeyCode::KeyM) || ui_act.cycle_meridian;
    let reforge_slot = ui_act.reforge_slot.or_else(|| {
        keys.just_pressed(KeyCode::KeyG)
            .then_some(drawer.selected_slot as u8)
    });
    let fuse_jades = keys.just_pressed(KeyCode::KeyH) || ui_act.fuse_jades;
    let salvage_stash_idx = if ((drawer.open && keys.just_pressed(KeyCode::KeyX))
        || ui_act.salvage_oldest_stash)
        && !sim.hero_build.stash_gear.is_empty()
    {
        Some(0)
    } else {
        None
    };
    let interact_pressed = keys.just_pressed(KeyCode::KeyV) && !drawer.open;
    let reset_raids = (drawer.open && keys.just_pressed(KeyCode::KeyR)) || ui_act.reset_raids;
    let travel_region = ui_act.travel_region.or_else(|| {
        (!drawer.open && keys.just_pressed(KeyCode::KeyN)).then_some(sim.active_region.next() as u8)
    });
    let cook_recipe = ui_act.cook_recipe.or_else(|| {
        if !drawer.open && keys.just_pressed(KeyCode::KeyB) {
            jianghu_core::RecipeId::ALL
                .iter()
                .position(|&r| sim.hero_build.pantry.can_cook(r))
                .map(|i| i as u8)
        } else {
            None
        }
    });
    let ore_forge_slot = ui_act.ore_forge_slot.or_else(|| {
        (!drawer.open && keys.just_pressed(KeyCode::KeyO)).then_some(drawer.selected_slot as u8)
    });
    if keys.just_pressed(KeyCode::F6) || ui_act.cycle_save_slot {
        drawer.save_slot = (drawer.save_slot % 3) + 1;
        sim.push_log(
            format!("【切换档位】当前存档槽：档{}", drawer.save_slot),
            [0.88, 0.80, 0.56],
        );
    }
    let slot_num = drawer.save_slot.clamp(1, 3);
    let save_rel = format!("rust/saves/slot_{slot_num}.json");
    let save_path = cfg.repo_root.join(&save_rel);
    if keys.just_pressed(KeyCode::F5) || ui_act.save_snapshot {
        let snap = sim.export_save_snapshot(cfg.seed);
        match snap.write_to_path(&save_path) {
            Ok(()) => sim.push_log(
                format!("【已存盘 · 档{slot_num}】{save_rel}"),
                [0.96, 0.84, 0.44],
            ),
            Err(err) => sim.push_log(format!("【存盘失败】{err}"), [0.98, 0.44, 0.34]),
        }
    }
    if keys.just_pressed(KeyCode::F9) || ui_act.load_snapshot {
        match SaveSnapshot::read_from_path(&save_path) {
            Ok(snap) => sim.apply_save_snapshot(&snap),
            Err(_) => sim.push_log(
                format!("【档{slot_num} 暂无存档】请先按 F5 存盘"),
                [0.92, 0.72, 0.46],
            ),
        }
    }
    let mut select_page_and_slot = None;

    // Dual-stick gamepad + Soul Sacrifice (PSV) Offering Deck mappings (LB/RB + X/Y/B + RT trigger)
    if let Some(gp) = gamepads.iter().next() {
        let lx = gp.get(GamepadAxis::LeftStickX).unwrap_or(0.0);
        let ly = gp.get(GamepadAxis::LeftStickY).unwrap_or(0.0);
        if lx * lx + ly * ly > 0.04 {
            raw_move = right * lx + forward * ly;
        }
        let rx = gp.get(GamepadAxis::RightStickX).unwrap_or(0.0);
        let ry = gp.get(GamepadAxis::RightStickY).unwrap_or(0.0);
        if rx * rx + ry * ry > 0.05 {
            aim = (right * rx + forward * ry).normalize_or_zero();
        }
        let face_slot = if gp.just_pressed(GamepadButton::West) {
            Some(0u8) // X / Square
        } else if gp.just_pressed(GamepadButton::North) {
            Some(1u8) // Y / Triangle
        } else if gp.just_pressed(GamepadButton::East) {
            Some(2u8) // B / Circle
        } else {
            None
        };
        if let Some(slot) = face_slot {
            if gp.pressed(GamepadButton::RightTrigger) {
                select_page_and_slot = Some((1, slot)); // Hold RB + face -> direct Page II slot
            } else if gp.pressed(GamepadButton::LeftTrigger) {
                select_page_and_slot = Some((2, slot)); // Hold LB + face -> direct Page III slot
            } else {
                select_slot = Some(slot);
            }
        } else {
            if gp.just_pressed(GamepadButton::LeftTrigger) {
                page_delta -= 1;
            }
            if gp.just_pressed(GamepadButton::RightTrigger) {
                page_delta += 1;
            }
        }
        let rt_val = gp.get(GamepadButton::RightTrigger2).unwrap_or(0.0);
        let lt_val = gp.get(GamepadButton::LeftTrigger2).unwrap_or(0.0);
        if rt_val > 0.25 || gp.pressed(GamepadButton::RightTrigger2) {
            trigger_held = true;
        }
        if lt_val > 0.25 || gp.pressed(GamepadButton::LeftTrigger2) {
            guard_held = true;
        }
        if gp.just_pressed(GamepadButton::South) {
            jump_pressed = true;
        }
        if gp.just_pressed(GamepadButton::LeftThumb) {
            dash_pressed = true;
        }
        if gp.just_pressed(GamepadButton::DPadUp) {
            cast_menpai_skill = Some(0);
        }
        if gp.pressed(GamepadButton::LeftTrigger) && gp.just_pressed(GamepadButton::RightTrigger)
            || gp.pressed(GamepadButton::RightTrigger)
                && gp.just_pressed(GamepadButton::LeftTrigger)
        {
            trigger_ultimate = true;
            page_delta = 0;
        }
    }

    if raw_move.length_squared() > 1.0 {
        raw_move = raw_move.normalize();
    }
    rig.aim_world_dir = aim;

    let intent = PlayerIntent {
        move_x: (raw_move.x * 1000.0) as i16,
        move_z: (raw_move.y * 1000.0) as i16,
        aim_x: (aim.x * 1000.0) as i16,
        aim_z: (aim.y * 1000.0) as i16,
        select_slot,
        page_delta,
        select_page_and_slot,
        trigger_held,
        guard_held,
        dash_pressed,
        jump_pressed,
        cast_menpai_skill,
        cycle_menpai,
        trigger_ultimate,
        cycle_uniform,
        cycle_meridian,
        reforge_slot,
        swap_inlay: ui_act.swap_inlay,
        fuse_jades,
        interact_pressed,
        equip_stash_idx: ui_act.equip_stash_idx,
        salvage_stash_idx,
        reset_raids,
        travel_region,
        cook_recipe,
        rest_at_inn: false,
        sell_material: ui_act.sell_material,
        ore_forge_slot,
    };

    rig.accum_sec += dt;
    let fixed = 1.0 / 60.0;
    let mut ran = 0u32;
    let mut first = true;
    while rig.accum_sec >= fixed && ran < 4 {
        let mut step_intent = intent;
        if !first {
            step_intent.page_delta = 0;
            step_intent.dash_pressed = false;
            step_intent.jump_pressed = false;
            step_intent.cast_menpai_skill = None;
            step_intent.select_slot = None;
            step_intent.select_page_and_slot = None;
            step_intent.trigger_ultimate = false;
            step_intent.cycle_uniform = false;
            step_intent.cycle_meridian = false;
            step_intent.reforge_slot = None;
            step_intent.fuse_jades = false;
            step_intent.interact_pressed = false;
            step_intent.equip_stash_idx = None;
            step_intent.salvage_stash_idx = None;
            step_intent.reset_raids = false;
            step_intent.travel_region = None;
            step_intent.cook_recipe = None;
            step_intent.rest_at_inn = false;
            step_intent.sell_material = None;
            step_intent.ore_forge_slot = None;
        }
        sim.step(step_intent);
        rig.accum_sec -= fixed;
        ran += 1;
        first = false;
    }
    dt_step.seconds = ran as f32 * fixed;
}

fn play_live_audio_queue(
    mut commands: Commands,
    mut sim_res: ResMut<SimRes>,
    tod: Res<TimeOfDay>,
    bank: Option<ResMut<LiveAudioBank>>,
    bgm_q: Query<Entity, With<BgmTrackPlayer>>,
) {
    let sim = &mut sim_res.0;
    let drained: Vec<_> = sim.audio_queue.drain(..).collect();
    let desired_theme = ZoneTheme::pick(
        m(sim.player.x_mm),
        m(sim.player.z_mm),
        tod.phase,
        sim.player.combo_timer > 0,
    );
    if let Some(mut bank) = bank {
        if bank.active_theme != desired_theme {
            bank.active_theme = desired_theme;
            for ent in &bgm_q {
                commands.entity(ent).try_despawn();
            }
            commands.spawn((
                BgmTrackPlayer,
                AudioPlayer::new(bank.theme_loops[desired_theme as usize].clone()),
                PlaybackSettings::LOOP.with_volume(Volume::Linear(0.85)),
            ));
        }
        for ev in drained.into_iter().take(8) {
            bank.spawn_event(&mut commands, ev);
        }
    }
}

fn update_camera(
    sim_res: Res<SimRes>,
    mut rig: ResMut<CameraRig>,
    dt_step: Res<FrameSimDelta>,
    mut cam_q: Query<(&mut Transform, &mut Projection), With<Camera3d>>,
) {
    let sim = &sim_res.0;
    let alpha = (dt_step.seconds * 8.5).clamp(0.08, 0.35);
    let focus_y = 0.9 + m(sim.player.elevation_mm);
    let target_focus = match rig.focus_override {
        Some(xz) => Vec3::new(xz.x, focus_y, xz.y),
        None => Vec3::new(m(sim.player.x_mm), focus_y, m(sim.player.z_mm)),
    };
    if rig.snap_camera {
        rig.focus = target_focus;
        rig.zoom = rig.target_zoom;
        rig.orbit_rad = rig.target_orbit_rad;
        rig.snap_camera = false;
    } else {
        rig.focus = rig.focus.lerp(target_focus, alpha);
        rig.zoom += (rig.target_zoom - rig.zoom) * alpha;
        rig.orbit_rad += (rig.target_orbit_rad - rig.orbit_rad) * alpha;
    }

    let shake_amp = (sim.screen_shake_bps as f32 / 10_000.0) * 0.52;
    let t = sim.tick as f32 * 1.9;
    let shake = Vec3::new(
        t.sin() * shake_amp,
        (t * 1.37).cos() * shake_amp * 0.45,
        (t * 0.83).cos() * shake_amp,
    );
    let offset = Quat::from_rotation_y(rig.orbit_rad) * CAMERA_OFFSET;

    if let Ok((mut tf, mut proj)) = cam_q.single_mut() {
        let focus = rig.focus + shake;
        tf.translation = focus + offset;
        tf.look_at(focus, Vec3::Y);
        if let Projection::Orthographic(ortho) = proj.as_mut() {
            let charge_tighten = 1.0 - sim.deck.charge_ratio() * 0.045;
            let ult_pulse = if sim.player.ultimate_iframe_ticks > 0 {
                let u = (f32::from(sim.player.ultimate_iframe_ticks) / 42.0).clamp(0.0, 1.0);
                1.0 - (u * std::f32::consts::PI).sin() * 0.11
            } else {
                1.0
            };
            ortho.scale = rig.zoom * charge_tighten * ult_pulse;
        }
    }
}
