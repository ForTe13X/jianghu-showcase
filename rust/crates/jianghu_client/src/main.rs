//! 行者江湖 (Jianghu) Bevy `0.20.1` Client — `survival-lab-audit` isometric-oblique cutaway style,
//! dual-stick + Soul Sacrifice (PSV) Offering Deck real-time action combat indoors & outdoors,
//! destructible props, layered HDR wuxia VFX, 100k-agent tiered Song simulation, and native
//! frame-accurate offscreen MP4 showcase capture.

mod actors;
mod anatomy_hud;
mod audio_synth;
mod banquet_render;
mod biomech_v11;
mod botaniq_flora;
mod capture;
mod character_ui;
mod chunk_stream;
mod companion_render;
mod crowd_vat;
mod culinary_render;
mod distant_lod;
mod empire_transit_render;
mod foliage_arch;
mod hud;
mod interior_gi_m87;
mod m76_atmosphere_wildlife;
mod macro_streaming;
mod open_road_render;
mod particles;
mod raid_render;
mod showcase;
mod sky_clouds;
mod song_cloth;
mod textures;
mod tomb_render;
mod track_qa;
mod ui_icons;
mod vfx;
mod wave1_render;
mod wave2_render;
mod wave3_render;
mod wave4_render;
mod world_map;
mod world_render;
mod wuxia_mythos;
mod wuxia_overlay;

use actors::{
    m, spawn_actors, sync_articulated_npc_and_creature_limbs, sync_boss_skinned_animations,
    sync_hero_activity_bones_and_weapons, sync_hero_skinned_animation, sync_hero_uniform_and_aura,
    sync_hm08_facs_and_npc_clips, sync_horse_mounts, sync_m81_squads_and_lair_props,
    sync_m85_biomech_v11_and_hand_props, sync_mountain_trial_bosses_and_rim_light,
    sync_npcs_and_projectiles, sync_player_and_telegraph, sync_wuxia_legend_bosses,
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
        DirectionalLightShadowMap, ShadowFilteringMethod, VolumetricFog, VolumetricLight,
        atmosphere::ScatteringMedium,
    },
    pbr::{
        ContactShadows, DistanceFog, FogFalloff, ScreenSpaceAmbientOcclusion,
        ScreenSpaceAmbientOcclusionQualityLevel,
    },
    post_process::{
        bloom::Bloom,
        dof::{DepthOfField, DepthOfFieldMode},
        effect_stack::Vignette,
    },
    prelude::*,
    render::view::ColorGrading,
    window::{PrimaryWindow, WindowResolution},
    winit::WinitPlugin,
};
use botaniq_flora::{spawn_core_hub_botaniq_enrichment, sync_botaniq_wind_and_seasons};
use capture::{CAPTURE_HEIGHT, CAPTURE_WIDTH, OffscreenCapture, request_capture_frame};
use character_ui::{
    CharacterDrawerState, DrawerTab, PendingUiIntent, handle_character_drawer_clicks,
    spawn_character_drawer, sync_character_preview_studio, trigger_drawer_row_action,
    update_character_drawer_left, update_character_drawer_right, update_character_paperdoll,
};
use chunk_stream::{init_continent_chunk_streamer, sync_continent_chunk_streamer};
use crowd_vat::{SongCrowdVatPlugin, sync_song_crowd_vat};
use distant_lod::{init_distant_lod, sync_distant_lod};
use empire_transit_render::{
    spawn_convoy_ambush_raiders, sync_convoy_ambush_raiders, sync_empire_transit_convoys,
};
use hud::{
    ActiveUiLocale, EldenCrossState, HudDebugState, spawn_hud, update_boss_bar_hud,
    update_elden_cross_hud, update_hud_caption_and_combo, update_hud_deck, update_hud_mmorpg_icons,
    update_hud_panels, update_hud_rage_seal, update_hud_vitals_and_context,
};
use jianghu_core::{ContentRegistry, SaveSnapshot};
use jianghu_sim::{DEFAULT_POPULATION, PlayerIntent, RAGE_MAX_BPS, SimWorld};
use m76_atmosphere_wildlife::{
    spawn_m76_atmosphere_and_core_wildlife, sync_m76_atmosphere_and_wildlife,
    sync_m82_song_festivals,
};
use macro_streaming::{MacroRegionStreamer, sync_dynamic_macro_region_streaming};
use open_road_render::{spawn_open_road_world, sync_open_road_world_and_hud};
use particles::{init_particle_pool, tick_particle_pool};
use raid_render::{spawn_raid_zones_and_chests, sync_maze_mechanisms, sync_raid_zones_and_chests};
use showcase::{ShowcaseDirector, ShowcaseKind};
use sky_clouds::{SkyCloudDomeState, sync_sky_cloud_dome};
use song_cloth::SongClothPlugin;
use std::{
    env,
    path::PathBuf,
    time::{Duration, Instant},
};
use textures::{
    BotaniqWindMaterial, GeoTerrainMaterial, ProceduralTextures, SongLatticeWindowMaterial,
    SongMacroTerrainMaterial, SongWaterMaterial, SongWeatheredFacadeMaterial,
    SongWetPavementMaterial,
};
use tomb_render::{spawn_overworld_tomb_entrances, sync_tomb_dungeon_scene};
use track_qa::LifetimeTrackRecorder;
use vfx::{
    WuxiaVfxMaterial, drain_and_spawn_vfx, init_vfx, sync_boss_telegraphs,
    sync_feilong_orbit_sentries, sync_hero_sword_trail, sync_substance_pools, tick_vfx_and_pools,
};
use wave1_render::sync_wave1_regional_citizens;
use wave2_render::sync_m83_citadel_raid;
use world_map::{WorldMapState, handle_world_map_input, spawn_world_map_ui, update_world_map_ui};
use world_render::{
    ActiveRegionResidency, ArchVizPose, CameraMode, CinemaScopeState, SunLight, TimeOfDay,
    spawn_m3_cruising_boats, spawn_settlement, sync_active_region_residency, sync_clue_nodes,
    sync_festival_sky_lanterns, sync_m3_atmosphere_and_traffic, sync_m18_ambient_vfx,
    sync_m20_world_dynamics, sync_resource_nodes, sync_settlement_state,
};
use wuxia_mythos::{M35OverlayState, spawn_m35_overlays, sync_m35_overlays};
use wuxia_overlay::{
    spawn_wuxia_overlay, sync_minimap_poi_pips, update_cinemascope_overlay,
    update_minimap_buff_tray, update_minimap_overlay, update_world_nameplates_and_popups,
};

#[derive(Component)]
struct BgmTrackPlayer;

/// Exact isometric-oblique octant angle inherited from sibling `E:\Dev\Bevy\survival-lab-audit`.
const CAMERA_OFFSET: Vec3 = Vec3::new(36.0, 43.0, 40.0);
const VIEW_HEIGHT: f32 = 22.0;

#[derive(Resource)]
pub struct SimRes(pub SimWorld);

#[derive(Clone, Debug, Resource)]
pub struct LaunchConfig {
    pub repo_root: PathBuf,
    seed: u64,
    population: usize,
    visible_crowd: usize,
    showcase: Option<ShowcaseKind>,
    record_mp4: Option<PathBuf>,
    record_fps: u32,
    width: u32,
    height: u32,
    frames_dir: PathBuf,
    track_log: Option<PathBuf>,
    initial_camera_mode: CameraMode,
    cinematic_start: bool,
    life_hud_tab: Option<usize>,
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
            width: CAPTURE_WIDTH,
            height: CAPTURE_HEIGHT,
            frames_dir: PathBuf::from("../reports/raw/bevy_showcase/frames"),
            track_log: None,
            initial_camera_mode: CameraMode::IsometricOrtho,
            cinematic_start: false,
            life_hud_tab: None,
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
                "--realism-showcase" => cfg.showcase = Some(ShowcaseKind::RealismGeology),
                "--peak-fortress-showcase" => cfg.showcase = Some(ShowcaseKind::PeakFortressUltra),
                "--suzhou-living-showcase" => cfg.showcase = Some(ShowcaseKind::SuzhouLivingWorld),
                "--fidelity-showcase" => cfg.showcase = Some(ShowcaseKind::HighFidelityWorld),
                "--dungeon-showcase" => cfg.showcase = Some(ShowcaseKind::SeamlessDungeonCrawl),
                "--continuous-showcase" => {
                    cfg.showcase = Some(ShowcaseKind::ContinuousControllerOdyssey)
                }
                "--openroad-showcase" => cfg.showcase = Some(ShowcaseKind::SongOpenRoadOdyssey),
                "--world-engine-showcase" => cfg.showcase = Some(ShowcaseKind::WorldEngineM37),
                "--m38-showcase" => cfg.showcase = Some(ShowcaseKind::ContinentCharactersM38),
                "--m39-showcase" => cfg.showcase = Some(ShowcaseKind::LivingGastronomyM39),
                "--m40-showcase" => cfg.showcase = Some(ShowcaseKind::UnifiedSurveysM40),
                "--m41-showcase" => cfg.showcase = Some(ShowcaseKind::CulinaryBiopicM41),
                "--m42-multicohort-qa" => cfg.showcase = Some(ShowcaseKind::MultiCohortQaM42),
                "--m43-hud-showcase" => cfg.showcase = Some(ShowcaseKind::MmorpgHudM43),
                "--m44-asset-refinement" => cfg.showcase = Some(ShowcaseKind::AssetRefinementM44),
                "--m45-autonomous-living" => cfg.showcase = Some(ShowcaseKind::AutonomousLivingM45),
                "--m47-guofeng-couture" => cfg.showcase = Some(ShowcaseKind::GuofengCoutureM47),
                "--m48-ontology-pipeline" => cfg.showcase = Some(ShowcaseKind::OntologyPipelineM48),
                "--m49-living-odyssey" => cfg.showcase = Some(ShowcaseKind::LivingOdysseyM49),
                "--m51-visual-patrol" => {
                    cfg.showcase = Some(ShowcaseKind::AutonomousVisualPatrolM51)
                }
                "--m52-full-integration" => cfg.showcase = Some(ShowcaseKind::FullIntegrationM52),
                "--m55-sacred-mountains" => cfg.showcase = Some(ShowcaseKind::SacredMountainsM55),
                "--m58-maritime-weather" => {
                    cfg.showcase = Some(ShowcaseKind::MaritimeWeatherBossM58)
                }
                "--m61-shaolin-festivals" => {
                    cfg.showcase = Some(ShowcaseKind::ShaolinVoyageFestivalM61)
                }
                "--m64-cinematic-v2" => cfg.showcase = Some(ShowcaseKind::CinematicUpgradeV2M64),
                "--m66-props-furnishing" => {
                    cfg.showcase = Some(ShowcaseKind::PropsFurnishingOverhaulM66)
                }
                "--m68-expansion-prep" => cfg.showcase = Some(ShowcaseKind::CityArchExpansionM68),
                "--m69-wave1-regions" => {
                    cfg.showcase = Some(ShowcaseKind::Wave1ContinentExpansionM69)
                }
                "--m70-wave2-regions" => {
                    cfg.showcase = Some(ShowcaseKind::Wave2ContinentExpansionM70)
                }
                "--m71-wave3-capstone" => cfg.showcase = Some(ShowcaseKind::Wave3CapstoneM71),
                "--m72-empire-transit" => {
                    cfg.showcase = Some(ShowcaseKind::EmpireTransitChiaroscuroM72)
                }
                "--m73-botaniq-convoy" => {
                    cfg.showcase = Some(ShowcaseKind::BotaniqEcosystemConvoyM73)
                }
                "--m74-wind-terrain-escort" => {
                    cfg.showcase = Some(ShowcaseKind::WindTerrainAmbushM74)
                }
                "--m75-horizon-biomech" => {
                    cfg.showcase = Some(ShowcaseKind::SeamlessHorizonBiomechM75)
                }
                "--m76-celestial-wildlife" => {
                    cfg.showcase = Some(ShowcaseKind::CelestialWildlifeM76)
                }
                "--m77-wuxia-ultimates-lotus" => {
                    cfg.showcase = Some(ShowcaseKind::WuxiaUltimatesLotusM77)
                }
                "--m78-reactive-wildlife-soundscape" => {
                    cfg.showcase = Some(ShowcaseKind::ReactiveWildlifeSoundscapeM78)
                }
                "--m79-wuxia-wave2" => cfg.showcase = Some(ShowcaseKind::WuxiaWave2M79),
                "--m80-boss-legends" => cfg.showcase = Some(ShowcaseKind::BossLegendsM80),
                "--m81-squads-lairs" => cfg.showcase = Some(ShowcaseKind::SquadsLairsM81),
                "--m82-song-festivals" => cfg.showcase = Some(ShowcaseKind::SongFestivalsM82),
                "--m83-citadel-raid" => cfg.showcase = Some(ShowcaseKind::CitadelRaidM83),
                "--m84-interactive-festivals" => {
                    cfg.showcase = Some(ShowcaseKind::InteractiveFestivalsM84)
                }
                "--m85-biomech-props-foliage" => {
                    cfg.showcase = Some(ShowcaseKind::BiomechPropsFoliageM85)
                }
                "--m86-anatomy-aegis-hud" => cfg.showcase = Some(ShowcaseKind::AnatomyAegisHudM86),
                "--m87-interior-gi-shafts" => {
                    cfg.showcase = Some(ShowcaseKind::InteriorGiShaftsM87)
                }
                "--m88-tomb-gi-puzzle" => cfg.showcase = Some(ShowcaseKind::TombGiMirrorPuzzleM88),
                "--m89-companion-squad" => cfg.showcase = Some(ShowcaseKind::CompanionSquadM89),
                "--m90-culinary-mastery" => cfg.showcase = Some(ShowcaseKind::CulinaryMasteryM90),
                "--m91-wave4-frontiers" => cfg.showcase = Some(ShowcaseKind::Wave4FrontiersM91),
                "--m92-banquet-tournament" => {
                    cfg.showcase = Some(ShowcaseKind::BanquetTournamentM92)
                }
                "--m93-world-map-quests" => cfg.showcase = Some(ShowcaseKind::WorldMapQuestM93),
                "--world-map-coverage-shot" => {
                    cfg.showcase = Some(ShowcaseKind::WorldMapCoverageAtlas)
                }
                "--life-hud" => {
                    let tab = args
                        .next()
                        .and_then(|s| s.parse::<usize>().ok())
                        .unwrap_or(0)
                        % anatomy_hud::ANATOMY_TAB_COUNT;
                    cfg.life_hud_tab = Some(tab);
                }
                "--cinematic" => {
                    cfg.cinematic_start = true;
                }
                "--track-log" => {
                    if let Some(v) = args.next() {
                        cfg.track_log = Some(PathBuf::from(v));
                    }
                }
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
                "--camera-mode" => {
                    if let Some(v) = args.next() {
                        cfg.initial_camera_mode = match v.to_ascii_lowercase().as_str() {
                            "archviz" | "perspective" | "realestate" => {
                                CameraMode::ArchVizPerspective
                            }
                            _ => CameraMode::IsometricOrtho,
                        };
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
    archviz_pose: Option<ArchVizPose>,
    snap_camera: bool,
    zoom: f32,
    target_zoom: f32,
    orbit_rad: f32,
    target_orbit_rad: f32,
    aim_world_dir: Vec2,
    look_ahead_xz: Vec2,
    lock_on_active: bool,
    accum_sec: f32,
}

#[derive(Resource, Default)]
pub struct FrameSimDelta {
    pub seconds: f32,
    pub move_requested: bool,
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
        app.add_plugins(plugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "行者江湖 · Song Dynasty Real-Time Sandbox (Bevy 0.20)".into(),
                resolution:
                    WindowResolution::new(cfg.width, cfg.height).with_scale_factor_override(1.0),
                ..default()
            }),
            ..default()
        }));
    }

    let start_focus = Vec3::new(m(sim.player.x_mm), 0.9, m(sim.player.z_mm));
    app.add_plugins((
        MaterialPlugin::<SongWaterMaterial>::default(),
        MaterialPlugin::<WuxiaVfxMaterial>::default(),
        MaterialPlugin::<GeoTerrainMaterial>::default(),
        MaterialPlugin::<SongLatticeWindowMaterial>::default(),
        MaterialPlugin::<SongWetPavementMaterial>::default(),
        MaterialPlugin::<SongWeatheredFacadeMaterial>::default(),
        MaterialPlugin::<SongMacroTerrainMaterial>::default(),
        MaterialPlugin::<BotaniqWindMaterial>::default(),
        MaterialPlugin::<interior_gi_m87::SongVolumetricShaftMaterial>::default(),
        SongCrowdVatPlugin,
        SongClothPlugin,
    ))
    .init_resource::<ActiveRegionResidency>()
    .insert_resource(SimRes(sim))
    .insert_resource(cfg.initial_camera_mode)
    .insert_resource(CinemaScopeState {
        active: cfg.cinematic_start,
        hud_clean: false,
        dof_focal_override: None,
        title_card: None,
    })
    .init_resource::<SkyCloudDomeState>()
    .insert_resource(DirectionalLightShadowMap { size: 4096 })
    .insert_resource(UiScale((cfg.height as f32 / 760.0).clamp(1.0, 2.5)))
    .insert_resource(ClearColor(Color::srgb(0.46, 0.58, 0.70)))
    .insert_resource(GlobalAmbientLight {
        color: Color::srgb(0.64, 0.79, 0.97),
        brightness: 128.0,
        ..default()
    })
    .insert_resource(CameraRig {
        focus: start_focus,
        focus_override: None,
        archviz_pose: None,
        snap_camera: false,
        zoom: 1.15,
        target_zoom: 1.0,
        orbit_rad: 0.0,
        target_orbit_rad: 0.0,
        aim_world_dir: Vec2::X,
        look_ahead_xz: Vec2::ZERO,
        lock_on_active: false,
        accum_sec: 0.0,
    })
    .insert_resource(FrameSimDelta::default())
    .insert_resource(TimeOfDay::default())
    .insert_resource(PerfCounter::default());

    if let Some(kind) = cfg.showcase {
        app.insert_resource(ShowcaseDirector::new(kind));
    }
    let auto_track = cfg
        .track_log
        .clone()
        .or_else(|| offscreen.then(|| cfg.frames_dir.join("track_log.jsonl")));
    if let Some(track_path) = auto_track {
        match LifetimeTrackRecorder::open(
            track_path,
            &app.world().resource::<SimRes>().0.scene.geo_field.metrics,
        ) {
            Ok(rec) => {
                app.insert_resource(rec);
            }
            Err(err) => eprintln!("[jianghu_track_qa] warning: failed opening track log: {err}"),
        }
    }
    let init_anatomy = anatomy_hud::SongAnatomyHudState {
        open: cfg.life_hud_tab.is_some(),
        tab: cfg.life_hud_tab.unwrap_or(0),
        resident_idx: 0,
        showcase_force: false,
    };
    app.insert_resource(cfg);
    app.insert_resource(init_anatomy);
    app.init_resource::<MacroRegionStreamer>();
    app.init_resource::<biomech_v11::SongBiomechV11Telemetry>();
    app.init_resource::<interior_gi_m87::AfterlightGiState>();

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
                    sync_dynamic_macro_region_streaming,
                    sync_active_region_residency,
                    sync_wave1_regional_citizens,
                    sync_empire_transit_convoys,
                    sync_convoy_ambush_raiders,
                    sync_festival_sky_lanterns,
                    sync_player_and_telegraph,
                    sync_mountain_trial_bosses_and_rim_light,
                    sync_wuxia_legend_bosses,
                    sync_m81_squads_and_lair_props,
                    sync_hero_uniform_and_aura,
                    sync_hero_skinned_animation,
                    sync_hero_activity_bones_and_weapons,
                    sync_boss_skinned_animations,
                    sync_hm08_facs_and_npc_clips,
                )
                    .chain(),
                (
                    sync_m85_biomech_v11_and_hand_props,
                    interior_gi_m87::sync_m87_afterlight_gi_and_shafts,
                    companion_render::sync_m89_companions_and_auras,
                    culinary_render::sync_m90_culinary_aroma,
                    banquet_render::sync_m92_banquet_celebration,
                    sync_npcs_and_projectiles,
                    sync_boss_telegraphs,
                    sync_hero_sword_trail,
                    tick_vfx_and_pools,
                    tick_particle_pool,
                    update_camera,
                    sync_sky_cloud_dome,
                    sync_continent_chunk_streamer,
                    sync_distant_lod,
                    sync_botaniq_wind_and_seasons,
                    sync_m76_atmosphere_and_wildlife,
                    sync_m82_song_festivals,
                    sync_m83_citadel_raid,
                    sync_song_crowd_vat,
                    sync_character_preview_studio,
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
                    update_hud_mmorpg_icons,
                    update_elden_cross_hud,
                )
                    .chain(),
                (
                    update_minimap_overlay,
                    update_minimap_buff_tray,
                    sync_minimap_poi_pips,
                    update_world_nameplates_and_popups,
                    update_character_paperdoll,
                    update_character_drawer_left,
                    update_character_drawer_right,
                    update_world_map_ui,
                    sync_m35_overlays,
                    sync_open_road_world_and_hud,
                    update_cinemascope_overlay,
                    anatomy_hud::sync_song_anatomy_hud,
                )
                    .chain(),
                (
                    sync_m20_world_dynamics,
                    sync_feilong_orbit_sentries,
                    sync_substance_pools,
                    sync_horse_mounts,
                    sync_articulated_npc_and_creature_limbs,
                    sync_tomb_dungeon_scene,
                    record_lifetime_track_frame,
                )
                    .chain(),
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
                    handle_world_map_input,
                    step_interactive_live,
                    play_live_audio_queue,
                    drain_and_spawn_vfx,
                    sync_settlement_state,
                    sync_m20_world_dynamics,
                    sync_raid_zones_and_chests,
                    sync_m3_atmosphere_and_traffic,
                    sync_dynamic_macro_region_streaming,
                    sync_active_region_residency,
                    sync_wave1_regional_citizens,
                    sync_empire_transit_convoys,
                    sync_convoy_ambush_raiders,
                    sync_festival_sky_lanterns,
                )
                    .chain(),
                (
                    sync_player_and_telegraph,
                    sync_mountain_trial_bosses_and_rim_light,
                    sync_wuxia_legend_bosses,
                    sync_m81_squads_and_lair_props,
                    sync_hero_uniform_and_aura,
                    sync_hero_skinned_animation,
                    sync_hero_activity_bones_and_weapons,
                    sync_boss_skinned_animations,
                    sync_hm08_facs_and_npc_clips,
                    sync_m85_biomech_v11_and_hand_props,
                    interior_gi_m87::sync_m87_afterlight_gi_and_shafts,
                    companion_render::sync_m89_companions_and_auras,
                    culinary_render::sync_m90_culinary_aroma,
                    banquet_render::sync_m92_banquet_celebration,
                    sync_npcs_and_projectiles,
                    sync_boss_telegraphs,
                    sync_hero_sword_trail,
                    sync_feilong_orbit_sentries,
                    sync_substance_pools,
                )
                    .chain(),
                (
                    sync_horse_mounts,
                    sync_articulated_npc_and_creature_limbs,
                    sync_tomb_dungeon_scene,
                    tick_vfx_and_pools,
                    tick_particle_pool,
                    update_camera,
                    sync_sky_cloud_dome,
                    sync_continent_chunk_streamer,
                    sync_distant_lod,
                    sync_botaniq_wind_and_seasons,
                    sync_m76_atmosphere_and_wildlife,
                    sync_m82_song_festivals,
                    sync_m83_citadel_raid,
                    sync_song_crowd_vat,
                    sync_character_preview_studio,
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
                    update_hud_mmorpg_icons,
                    update_elden_cross_hud,
                )
                    .chain(),
                (
                    update_minimap_overlay,
                    update_minimap_buff_tray,
                    sync_minimap_poi_pips,
                    update_world_nameplates_and_popups,
                    update_character_paperdoll,
                    update_character_drawer_left,
                    update_character_drawer_right,
                    update_world_map_ui,
                    sync_m35_overlays,
                    sync_open_road_world_and_hud,
                    update_cinemascope_overlay,
                    anatomy_hud::sync_song_anatomy_hud,
                )
                    .chain(),
            )
                .chain(),
        );
    }

    app.run();
}

#[derive(bevy::ecs::system::SystemParam)]
struct SetupMaterialAssets<'w> {
    water_materials: ResMut<'w, Assets<SongWaterMaterial>>,
    geo_materials: ResMut<'w, Assets<GeoTerrainMaterial>>,
    window_materials: ResMut<'w, Assets<SongLatticeWindowMaterial>>,
    wet_materials: ResMut<'w, Assets<SongWetPavementMaterial>>,
    facade_materials: ResMut<'w, Assets<SongWeatheredFacadeMaterial>>,
    macro_terrain_materials: ResMut<'w, Assets<SongMacroTerrainMaterial>>,
    wind_materials: ResMut<'w, Assets<BotaniqWindMaterial>>,
    wuxia_materials: ResMut<'w, Assets<WuxiaVfxMaterial>>,
    shaft_materials: ResMut<'w, Assets<interior_gi_m87::SongVolumetricShaftMaterial>>,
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
    mut ext_mats: SetupMaterialAssets,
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
        &mut ext_mats.water_materials,
        &mut ext_mats.geo_materials,
        &mut ext_mats.window_materials,
        &mut ext_mats.wet_materials,
        &mut ext_mats.facade_materials,
        &tex,
        &sim.scene,
    );
    // M73 Core Hub Botaniq Vegetation Enrichment (dense meadow carpets, canal lotus-reeds, willows, bamboo & peonies)
    spawn_core_hub_botaniq_enrichment(
        &mut commands,
        &mut meshes,
        &mut ext_mats.wind_materials,
        &tex,
    );
    // M76 Four-Season Atmospheric Flora Particles + Core Hub Soaring Song Cranes & Qixia Pond Koi!
    spawn_m76_atmosphere_and_core_wildlife(&mut commands, &mut meshes, &mut materials, &tex);
    // M87 `AFTERLIGHT` 5-Bounce 6-Lobe Ambient Cube Interior GI, `Jimenez IGN` Volumetric Shafts & Bronze Fixtures!
    interior_gi_m87::spawn_m87_afterlight_gi_and_shafts(
        &mut commands,
        &mut meshes,
        &mut ext_mats.shaft_materials,
        &tex.glb_m87_bronze_incense_censer,
        &tex.glb_m87_palace_floor_brazier,
    );
    // M89 Expanded Wuxia Menpai & Companion Squad Co-op AI (`林晚 / 苏书生 / 展捕头`) + Sculpted Relics!
    companion_render::spawn_m89_companions_and_relics(
        &mut commands,
        &mut meshes,
        &mut materials,
        &tex,
        &sim.scene,
    );
    // M90 Song Culinary Mastery (`神级庖厨`) Sculpted Master Wok Hearths & Ru-Ware Celadon Tureens!
    culinary_render::spawn_m90_culinary_stations(
        &mut commands,
        &mut meshes,
        &mut materials,
        &tex,
        &sim.scene,
    );
    banquet_render::spawn_m92_banquet_venues(
        &mut commands,
        &mut meshes,
        &mut materials,
        &tex,
        &sim.scene,
    );
    // M71 True Dynamic GPU Macro-Region Residency Streaming:
    // Continent macro-regions (`R14–R21`) are NO LONGER statically spawned at startup;
    // `sync_dynamic_macro_region_streaming` spawns on demand & evicts LRU strictly at `<= 3` macros!
    init_distant_lod(
        &mut commands,
        &mut meshes,
        &mut ext_mats.macro_terrain_materials,
        &tex,
        cfg.seed,
        IVec2::new(sim.player.x_mm / 1000, sim.player.z_mm / 1000),
    );
    init_continent_chunk_streamer(
        &mut commands,
        &mut meshes,
        &mut materials,
        &tex,
        cfg.seed,
        sim.player.x_mm,
        sim.player.z_mm,
    );
    spawn_m3_cruising_boats(
        &mut commands,
        &mut meshes,
        &mut materials,
        &tex,
        &sim.cruising_boats,
    );
    spawn_raid_zones_and_chests(&mut commands, &mut meshes, &mut materials, &tex, &sim.scene);
    spawn_overworld_tomb_entrances(
        &mut commands,
        &mut meshes,
        &mut materials,
        &mut ext_mats.facade_materials,
        &tex,
        &sim.scene,
    );
    spawn_open_road_world(
        &mut commands,
        &asset_server,
        &mut meshes,
        &mut materials,
        &tex,
        &sim.scene,
        sim,
    );
    spawn_actors(
        &mut commands,
        &mut meshes,
        &mut materials,
        &mut anim_graphs,
        &tex,
        sim,
    );
    spawn_convoy_ambush_raiders(&mut commands, &mut meshes, &mut materials, &tex);
    init_vfx(
        &mut commands,
        &mut meshes,
        &mut materials,
        &mut ext_mats.wuxia_materials,
        &tex,
        sim.debris.len(),
    );
    init_particle_pool(&mut commands, &mut meshes, &mut materials, &tex);
    let preview_hero_glb = tex.glb_m38_hero_xingzhe.clone();
    commands.insert_resource(tex);

    let render_target = if let (Some(mp4), Some(dir)) = (&cfg.record_mp4, &director) {
        let cap = OffscreenCapture::start(
            &mut images,
            mp4.clone(),
            cfg.frames_dir.clone(),
            cfg.width,
            cfg.height,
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
    // M72 Vision3 Filmic AgX + Calibrated Cool Shadow-Toe Desaturation:
    // Gently rolls off shadow chroma (`0.78`) to land right in the natural photographic sky-bounce zone
    // (`sh_sat ~ 0.26-0.34`) while keeping crisp dark-to-bright dynamic range (`dr ~ 160+`, `crush < 1.5%`)
    // and rich Song *Qinglü* midtone & highlight vibrance!
    let mut grading = ColorGrading::default();
    grading.global.post_saturation = 1.03;
    grading.global.temperature = 0.006;
    grading.global.tint = -0.005;
    grading.shadows.contrast = 1.005;
    grading.shadows.gain = 1.070;
    grading.shadows.saturation = 0.69;
    grading.midtones.contrast = 1.08;
    grading.midtones.gamma = 0.970;
    grading.midtones.saturation = 1.04;
    grading.highlights.gain = 1.13;
    grading.highlights.saturation = 0.93;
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
                intensity: 0.14,
                low_frequency_boost: 0.68,
                low_frequency_boost_curvature: 0.95,
                ..Bloom::NATURAL
            },
            Vignette {
                intensity: 0.16,
                radius: 0.82,
                smoothness: 4.5,
                roundness: 1.0,
                ..default()
            },
            DepthOfField {
                mode: DepthOfFieldMode::Bokeh,
                focal_distance: 16.0,
                aperture_f_stops: 64.0,
                max_circle_of_confusion_diameter: 0.0,
                max_depth: 140.0,
                ..default()
            },
            VolumetricFog {
                ambient_color: Color::srgb(0.84, 0.88, 0.94),
                ambient_intensity: 0.055,
                jitter: 0.55,
                step_count: 48,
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
            size: UVec2::new(256, 256),
        },
        ScreenSpaceAmbientOcclusion {
            quality_level: ScreenSpaceAmbientOcclusionQualityLevel::Ultra,
            radius: 0.68,
            constant_object_thickness: 0.22,
        },
        ContactShadows {
            linear_steps: 24,
            thickness: 0.070,
            length: 0.36,
        },
        ShadowFilteringMethod::Gaussian,
        DistanceFog {
            color: Color::srgba(0.68, 0.77, 0.85, 1.0),
            directional_light_color: Color::srgba(1.0, 0.92, 0.78, 0.35),
            directional_light_exponent: 12.0,
            falloff: FogFalloff::Linear {
                start: 128.0,
                end: 465.0,
            },
        },
    ));

    // Physical raking golden-afternoon Northern Song directional sunlight (~54,000 lux) + M62 Volumetric Light Shafts
    commands.spawn((
        SunLight,
        VolumetricLight,
        DirectionalLight {
            color: Color::srgb(1.0, 0.94, 0.82),
            illuminance: 54_000.0,
            shadow_maps_enabled: true,
            shadow_depth_bias: 0.08,
            shadow_normal_bias: 0.85,
            ..default()
        },
        CascadeShadowConfigBuilder {
            num_cascades: 4,
            minimum_distance: 1.0,
            first_cascade_far_bound: 28.0,
            maximum_distance: 270.0,
            ..default()
        }
        .build(),
        Transform::from_xyz(42.0, 34.0, 26.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));

    let icons = ui_icons::WuxiaIconAtlas::build(&mut images);
    spawn_hud(&mut commands, &asset_server, &icons, director.is_some());
    spawn_wuxia_overlay(&mut commands, &asset_server, &sim.scene, &icons);
    spawn_character_drawer(
        &mut commands,
        &asset_server,
        &mut images,
        &mut meshes,
        &mut materials,
        preview_hero_glb,
        &icons,
    );
    commands.insert_resource(icons);
    spawn_world_map_ui(&mut commands, &asset_server, &mut images, &sim.scene);
    spawn_m35_overlays(&mut commands, &asset_server, &sim.scene);
    anatomy_hud::spawn_song_anatomy_hud(&mut commands, &asset_server);
}

#[derive(bevy::ecs::system::SystemParam)]
struct ShowcaseUiAux<'w> {
    m35_overlay: ResMut<'w, M35OverlayState>,
    locale: ResMut<'w, ActiveUiLocale>,
    cinema: ResMut<'w, CinemaScopeState>,
    anatomy_hud: ResMut<'w, anatomy_hud::SongAnatomyHudState>,
}

#[allow(clippy::too_many_arguments)]
fn step_showcase_offscreen(
    cfg: Res<LaunchConfig>,
    mut sim_res: ResMut<SimRes>,
    mut director: ResMut<ShowcaseDirector>,
    mut cap: ResMut<OffscreenCapture>,
    mut rig: ResMut<CameraRig>,
    mut cam_mode: ResMut<CameraMode>,
    distant_lod: Option<Res<distant_lod::DistantLodState>>,
    crowd_vat: Option<Res<crowd_vat::SongCrowdVatState>>,
    mut tod: ResMut<TimeOfDay>,
    mut drawer: ResMut<CharacterDrawerState>,
    mut world_map: ResMut<WorldMapState>,
    mut ui_aux: ShowcaseUiAux,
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
    if frame == 0
        && matches!(
            director.kind,
            ShowcaseKind::ContinuousControllerOdyssey
                | ShowcaseKind::SongOpenRoadOdyssey
                | ShowcaseKind::WorldEngineM37
        )
    {
        let out_dir = cfg.repo_root.join("reports/bevy_showcase");
        let _ = std::fs::create_dir_all(&out_dir);
        let archviz = jianghu_world::audit_interior_archviz(&sim.scene);
        let cs2 = jianghu_world::audit_urban_planning_cs2(&sim.scene, &sim.atlas);
        let society = jianghu_sim::audit_lifetime_commonsense(cfg.seed);
        let open_world = jianghu_world::audit_open_world_songshard(&sim.scene, &sim.atlas);
        let cohort = jianghu_sim::audit_multi_cohort_lifetime_tracks(cfg.seed);
        let castle_graph = jianghu_world::windcliff_peak_castle_graph().audit(0);
        let tomb_audits: Vec<_> = jianghu_world::TombSiteId::ALL
            .iter()
            .map(|&site| {
                let lay = jianghu_world::TombDungeonLayout::generate(cfg.seed, site, 0);
                jianghu_world::tomb_dungeon_spatial_graph(&lay).audit(0)
            })
            .collect();
        let (r2_cells, r3_cells) = distant_lod
            .as_deref()
            .map_or((0, 0), distant_lod::DistantLodState::ring_counts);
        let lod_tris = distant_lod.as_deref().map_or(0, |d| d.total_triangles);
        let (vat_npcs, vat_batches) = crowd_vat
            .as_deref()
            .map_or((0, 0), |c| (c.visible_vat_citizens, c.active_gpu_batches));

        let mut m37_md = cohort.to_markdown();
        m37_md.push_str("\n## 2. Stormveil 级三维复合拓扑 (`SpatialGraph`) 固定点可达性证明\n\n");
        m37_md.push_str("| 建筑/地宫复合体 | 分区数 | 有向边数 | 初始可达 | 解锁捷径 | 最终可达 | 中庭挑空 | 单向落差 | 状态 |\n");
        m37_md.push_str("|---|---:|---:|---:|---:|---:|---|---|---|\n");
        for g in std::iter::once(&castle_graph).chain(tomb_audits.iter()) {
            m37_md.push_str(&format!(
                "| {} | {} | {} | {} | {} | {}/{} | {} | {} | **{}** |\n",
                g.title_zh,
                g.total_zones,
                g.total_edges,
                g.initial_reachable,
                g.unlocked_shortcuts,
                g.final_reachable,
                g.total_zones,
                if g.has_atrium_void { "是" } else { "否" },
                if g.has_one_way_drop { "是" } else { "否" },
                if g.passed { "PASS" } else { "FAIL" }
            ));
        }
        m37_md.push_str("\n## 3. 异步远山剪裁图 (`Ring 2/3`) 与 GPU-VAT 群体实例化遥测\n\n");
        m37_md.push_str(&format!(
            "- **压缩大宋大陆宏观地质主脊**: `24 km × 24 km` (`±12,000 m`)，英雄主城戳记区 `±276 m` 平滑衔接\n- **异步流式远景地形**: Ring 2 (`96 m`) = `{r2_cells}` 单元 + Ring 3 (`384 m`) = `{r3_cells}` 单元，共 `{lod_tris}` 三角面（`-14 m` 悬崖裙边 + T-junction 严密缝合）\n- **GPU 实例化 VAT 宋民群体**: `{vat_npcs}` 同屏动画宋民（`{vat_batches}` 批次，`<= 512/批`，`64 B/实例`，全方向阴影与预通道）\n"
        ));
        let _ = std::fs::write(out_dir.join("M37_WORLD_ENGINE_AUDIT.md"), m37_md);
        let _ = std::fs::write(
            out_dir.join("INTERIOR_ARCHVIZ_AUDIT.md"),
            archviz.to_markdown(),
        );
        let _ = std::fs::write(
            out_dir.join("URBAN_PLANNING_CS2_AUDIT.md"),
            cs2.to_markdown(),
        );
        let _ = std::fs::write(
            out_dir.join("LIFETIME_COMMONSENSE_AUDIT.md"),
            society.to_markdown(),
        );
        let _ = std::fs::write(
            out_dir.join("OPEN_WORLD_SONGSHARD_AUDIT.md"),
            open_world.to_markdown(),
        );
        println!(
            "[jianghu_m37_audit] Archviz={:.1}/100 | CS2={:.1}/100 | Society={}/100 | OpenWorld={:.1}/100 | Cohort={}/{} anomalies={} | SpatialGraph={}/{} | Ring2/3={}+{} ({} tris) | GPU-VAT={} ({} batches)",
            archviz.overall_score,
            cs2.overall_score,
            society.score,
            open_world.overall_score,
            cohort.cohort_size,
            cohort.total_track_points,
            cohort.total_anomalies,
            castle_graph.final_reachable,
            castle_graph.total_zones,
            r2_cells,
            r3_cells,
            lod_tris,
            vat_npcs,
            vat_batches
        );
    }
    let step = director.evaluate(frame, sim);
    if let Some(loc) = director.locale_override {
        ui_aux.locale.0 = loc;
    }
    if let Some(cin) = &director.cinema_override {
        *ui_aux.cinema = cin.clone();
    } else if !cfg.cinematic_start {
        *ui_aux.cinema = CinemaScopeState::default();
    }
    if let Some((plate, alpha)) = step.cg_plate {
        ui_aux.m35_overlay.active_plate = Some(plate);
        ui_aux.m35_overlay.cg_alpha = alpha;
    } else {
        ui_aux.m35_overlay.active_plate = None;
        ui_aux.m35_overlay.cg_alpha = 0.0;
    }
    ui_aux.m35_overlay.archviz_mode = step.archviz_mode;
    ui_aux.m35_overlay.controller_badge = step.controller_badge.map(str::to_owned);
    rig.lock_on_active = step.lock_on_target;
    tod.phase = step.time_of_day;
    tod.target_phase = step.time_of_day;
    sim.set_solar_clock(step.day_number, step.time_of_day);
    drawer.open = step.drawer_open;
    if let Some((mz, mpan, msel)) = step.world_map_view {
        world_map.open = true;
        world_map.zoom = mz;
        world_map.target_zoom = mz;
        world_map.pan_m = Vec2::from_array(mpan);
        world_map.target_pan_m = Vec2::from_array(mpan);
        if mz < 0.72 {
            world_map.selected_circuit = Some(msel);
        } else {
            world_map.selected_landmark = Some(msel);
            world_map.pinned_landmark = Some(msel);
        }
        if let Some((tf_u8, show_q, q_sel)) = director.world_map_extras {
            world_map.tier_filter = world_map::CoverageTierFilter::from_u8(tf_u8);
            world_map.show_quests = show_q;
            world_map.selected_quest = q_sel;
        }
    } else {
        world_map.open = false;
    }
    if let Some(tab_idx) = step.drawer_tab {
        drawer.tab = match tab_idx {
            1 => DrawerTab::Stash,
            2 => DrawerTab::Gems,
            3 => DrawerTab::Curios,
            4 => DrawerTab::Life,
            5 => DrawerTab::Skills,
            6 => DrawerTab::Gastronomy,
            7 => DrawerTab::Surveys,
            8 => DrawerTab::Biopic,
            _ => DrawerTab::Equipped,
        };
        if tab_idx == 5 {
            drawer.focused_row = 4; // Focus `丐帮 · 天下无狗` roaring dragon emblem in showcase!
        } else if tab_idx == 6 {
            drawer.focused_row = 0; // Focus `蟹酿橙` flagship dish in Gastronomy workbench!
        } else if tab_idx == 7 {
            drawer.focused_row = 0; // Focus Pillar 1 Yuanfeng Jiuyu Zhi in Unified Survey dashboard!
        } else if tab_idx == 8 {
            drawer.focused_row = 0; // Focus Act chronicle in Culinary Biopic dashboard!
        }
    }
    if step.ensure_full_rage {
        sim.grant_rage_bps(RAGE_MAX_BPS);
    }
    // In M39 Living Gastronomy showcase, keep peaceful Acts 1–7 (frames 0..960) free of stray bandit
    // skirmish VFX inside the winehouse/bakery/tea pavilion, then stage the bandit squad right onto
    // Qinghe Street at frame 960 for the roaring `天下无狗` climax!
    if matches!(
        cfg.showcase,
        Some(
            ShowcaseKind::LivingGastronomyM39
                | ShowcaseKind::UnifiedSurveysM40
                | ShowcaseKind::CulinaryBiopicM41
                | ShowcaseKind::MultiCohortQaM42
                | ShowcaseKind::AssetRefinementM44
                | ShowcaseKind::AutonomousLivingM45
                | ShowcaseKind::GuofengCoutureM47
                | ShowcaseKind::OntologyPipelineM48
                | ShowcaseKind::LivingOdysseyM49
                | ShowcaseKind::AutonomousVisualPatrolM51
                | ShowcaseKind::FullIntegrationM52
                | ShowcaseKind::SacredMountainsM55
        )
    ) {
        let climax_f = if matches!(
            cfg.showcase,
            Some(ShowcaseKind::MultiCohortQaM42 | ShowcaseKind::AssetRefinementM44)
        ) {
            780
        } else if matches!(
            cfg.showcase,
            Some(
                ShowcaseKind::AutonomousLivingM45
                    | ShowcaseKind::GuofengCoutureM47
                    | ShowcaseKind::OntologyPipelineM48
                    | ShowcaseKind::LivingOdysseyM49
                    | ShowcaseKind::AutonomousVisualPatrolM51
                    | ShowcaseKind::FullIntegrationM52
                    | ShowcaseKind::SacredMountainsM55
            )
        ) {
            630
        } else {
            960
        };
        if frame < climax_f {
            sim.boss_telegraphs.clear();
            for i in 0..sim.agents.tier0_count {
                if sim.agents.faction[i] == jianghu_core::Faction::BlackwindBandit as u8 {
                    sim.agents.rel_x_mm[i] = -52_000 - ((i as i32 % 5) * 1_800);
                    sim.agents.rel_z_mm[i] = -36_000 - ((i as i32 % 4) * 1_800);
                    sim.agents.vel_x_mm[i] = 0;
                    sim.agents.vel_z_mm[i] = 0;
                    sim.agents.ai_state[i] = jianghu_sim::AI_IDLE;
                }
            }
        } else if frame == climax_f {
            let mut staged = 0i32;
            for i in 0..sim.agents.tier0_count {
                if sim.agents.faction[i] == jianghu_core::Faction::BlackwindBandit as u8
                    && staged < 7
                {
                    sim.agents.rel_x_mm[i] = -1_200 + (staged % 4) * 2_200;
                    sim.agents.rel_z_mm[i] = 7_600 + (staged / 4) * 2_200;
                    sim.agents.ai_state[i] = jianghu_sim::AI_CHASE;
                    staged += 1;
                }
            }
        }
    } else if matches!(cfg.showcase, Some(ShowcaseKind::MmorpgHudM43)) {
        // Keep street sub-bandits (`x < 35 m`) off serene Qinghe Street / Winehouse during Beats 0..2,
        // while keeping Blackwind Fortress Boss (`x = 62 m`) untouched for Beats 3..6!
        if frame < 135 {
            sim.boss_telegraphs.clear();
            for i in 0..sim.agents.tier0_count {
                if sim.agents.faction[i] == jianghu_core::Faction::BlackwindBandit as u8
                    && sim.agents.rel_x_mm[i] < 35_000
                {
                    sim.agents.rel_x_mm[i] = -52_000 - ((i as i32 % 5) * 1_800);
                    sim.agents.rel_z_mm[i] = -36_000 - ((i as i32 % 4) * 1_800);
                    sim.agents.vel_x_mm[i] = 0;
                    sim.agents.vel_z_mm[i] = 0;
                    sim.agents.ai_state[i] = jianghu_sim::AI_IDLE;
                }
            }
        } else if frame == 496 {
            let mut staged = 0i32;
            for i in 0..sim.agents.tier0_count {
                if sim.agents.faction[i] == jianghu_core::Faction::BlackwindBandit as u8
                    && sim.agents.ai_state[i] != jianghu_sim::AI_DEAD
                    && staged < 5
                {
                    sim.agents.rel_x_mm[i] = 1_200 + (staged % 3) * 1_600;
                    sim.agents.rel_z_mm[i] = 5_800 + (staged / 3) * 1_600;
                    sim.agents.ai_state[i] = jianghu_sim::AI_CHASE;
                    staged += 1;
                }
            }
        }
    }
    if let Some((tx, tz)) = step.teleport_mm {
        sim.player.x_mm = tx;
        sim.player.z_mm = tz;
        sim.player.floor_level = step.teleport_floor.unwrap_or(0);
        sim.player.elevation_mm = if sim.active_tomb.active_inside {
            jianghu_world::TOMB_FLOOR_Y_MM
        } else if sim.player.floor_level > 0 {
            let b_base = sim
                .scene
                .building_containing(tx, tz)
                .map_or(0, |b| sim.scene.building_base_y_mm(b.id));
            b_base + i32::from(sim.player.floor_level) * 3_450 + 50
        } else {
            sim.scene.terrain_height_at(tx, tz, 50_000).0
        };
        sim.player.vel_x_mm = 0;
        sim.player.vel_y_mm = 0;
        sim.player.vel_z_mm = 0;
        sim.player.air_jumps_used = 0;
        sim.player.on_rooftop = false;
        rig.snap_camera = true;
    }
    if let Some((tab, res_idx)) = director.anatomy_hud_override {
        ui_aux.anatomy_hud.open = true;
        ui_aux.anatomy_hud.tab = tab;
        ui_aux.anatomy_hud.resident_idx = res_idx;
        ui_aux.anatomy_hud.showcase_force = true;
    } else if cfg.life_hud_tab.is_none() {
        ui_aux.anatomy_hud.open = false;
        ui_aux.anatomy_hud.showcase_force = false;
    }
    rig.focus_override = step.camera_focus_override.map(Vec2::from_array);
    rig.archviz_pose = step.archviz_pose;
    *cam_mode = if step.archviz_pose.is_some() {
        CameraMode::ArchVizPerspective
    } else {
        CameraMode::IsometricOrtho
    };
    rig.target_zoom = step.target_zoom;
    rig.target_orbit_rad = step.target_orbit_rad;
    if frame == 0 {
        rig.snap_camera = true;
    }
    let speed_mult = u32::from(step.sim_speed_mult.clamp(1, 5));
    let substeps = (60 / cap.fps).max(1) * speed_mult;
    for sub in 0..substeps {
        let mut sub_intent = step.intent;
        if step.lock_on_target
            && let Some((tx, tz, _)) = sim.nearest_combat_target_mm(22_000)
        {
            let dx = f32::from((tx - sim.player.x_mm).clamp(-30_000, 30_000) as i16);
            let dz = f32::from((tz - sim.player.z_mm).clamp(-30_000, 30_000) as i16);
            let len = dx.hypot(dz).max(1.0);
            sub_intent.aim_x = ((dx / len) * 1000.0) as i16;
            sub_intent.aim_z = ((dz / len) * 1000.0) as i16;
            rig.aim_world_dir = Vec2::new(dx / len, dz / len);
        } else if sub_intent.aim_x.abs() > 80 || sub_intent.aim_z.abs() > 80 {
            rig.aim_world_dir = Vec2::new(f32::from(sub_intent.aim_x), f32::from(sub_intent.aim_z))
                .normalize_or_zero();
        } else if sub_intent.move_x.abs() > 120 || sub_intent.move_z.abs() > 120 {
            rig.aim_world_dir =
                Vec2::new(f32::from(sub_intent.move_x), f32::from(sub_intent.move_z))
                    .normalize_or_zero();
        }
        if sub > 0 {
            sub_intent.page_delta = 0;
            sub_intent.dash_pressed = false;
            sub_intent.jump_pressed = false;
            sub_intent.cast_menpai_skill = None;
            sub_intent.cycle_menpai = false;
            sub_intent.cycle_weapon = false;
            sub_intent.attune_suit = None;
            sub_intent.trigger_activity = None;
            sub_intent.toggle_mount = false;
            sub_intent.reset_tomb_dungeon = false;
            sub_intent.scout_pressed = false;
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
            sub_intent.cook_song_dish = None;
            sub_intent.biopic_action = None;
            sub_intent.cycle_weather = false;
            sub_intent.set_weather = None;
            sub_intent.start_mountain_trial = None;
            sub_intent.citadel_action = None;
            sub_intent.festival_action = None;
            sub_intent.launch_voyage = None;
            sub_intent.cycle_festival = false;
            sub_intent.set_festival = None;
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
        cap.audio.record_soundscape(
            tick,
            audio_synth::M78BiomeSoundscape::for_region(
                sim.active_region,
                jianghu_sim::SongSeason::from_day(sim.day_count),
            ),
        );
        if matches!(
            director.kind,
            ShowcaseKind::SongFestivalsM82
                | ShowcaseKind::InteractiveFestivalsM84
                | ShowcaseKind::BiomechPropsFoliageM85
                | ShowcaseKind::AnatomyAegisHudM86
        ) {
            cap.audio.festival_bed_gain = 0.36;
        }
        cap.audio.record(tick, sim.audio_queue.drain(..));
    }
    dt_step.seconds = substeps as f32 / 60.0;
    dt_step.move_requested =
        (i32::from(step.intent.move_x).abs() + i32::from(step.intent.move_z).abs()) > 400;
    if let Some(name) = step.keyframe_name {
        cap.pending_keyframe = Some((name, frame));
    }
}

#[derive(bevy::ecs::system::SystemParam)]
struct LiveAuxParams<'w> {
    dbg_state: ResMut<'w, HudDebugState>,
    m35_overlay: ResMut<'w, M35OverlayState>,
    cam_mode: ResMut<'w, CameraMode>,
    cinema: ResMut<'w, CinemaScopeState>,
    dt_step: ResMut<'w, FrameSimDelta>,
    fps_res: ResMut<'w, PerfCounter>,
    cross: ResMut<'w, EldenCrossState>,
    locale: ResMut<'w, ActiveUiLocale>,
    anatomy_hud: ResMut<'w, anatomy_hud::SongAnatomyHudState>,
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn step_interactive_live(
    cfg: Res<LaunchConfig>,
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut wheel: MessageReader<MouseWheel>,
    gamepads: Query<&Gamepad>,
    window_q: Query<&Window, With<PrimaryWindow>>,
    cam_q: Query<(&Camera, &GlobalTransform), (With<Camera3d>, With<IsDefaultUiCamera>)>,
    mut rig: ResMut<CameraRig>,
    mut tod: ResMut<TimeOfDay>,
    mut drawer: ResMut<CharacterDrawerState>,
    mut pending_ui: ResMut<PendingUiIntent>,
    mut sim_res: ResMut<SimRes>,
    mut aux: LiveAuxParams,
) {
    if keys.just_pressed(KeyCode::KeyC) {
        drawer.open = !drawer.open;
    }
    if let Some(gp) = gamepads.iter().next() {
        if gp.just_pressed(GamepadButton::Start) {
            drawer.open = !drawer.open;
        }
        if drawer.open {
            if gp.just_pressed(GamepadButton::East) {
                drawer.open = false;
            }
            if gp.just_pressed(GamepadButton::LeftTrigger) {
                drawer.tab = drawer.tab.prev_visual();
                drawer.focused_row = 0;
            }
            if gp.just_pressed(GamepadButton::RightTrigger) {
                drawer.tab = drawer.tab.next_visual();
                drawer.focused_row = 0;
            }
            if gp.just_pressed(GamepadButton::DPadDown) {
                if drawer.tab == DrawerTab::Equipped {
                    drawer.selected_slot = (drawer.selected_slot + 1) % 8;
                } else {
                    drawer.focused_row = (drawer.focused_row + 1) % 8;
                }
            }
            if gp.just_pressed(GamepadButton::DPadUp) {
                if drawer.tab == DrawerTab::Equipped {
                    drawer.selected_slot = (drawer.selected_slot + 7) % 8;
                } else {
                    drawer.focused_row = (drawer.focused_row + 7) % 8;
                }
            }
            if gp.just_pressed(GamepadButton::DPadLeft) || gp.just_pressed(GamepadButton::DPadRight)
            {
                // Jump cleanly between Left 4 and Right 4 Tianlong Babu paperdoll wings!
                drawer.selected_slot = (drawer.selected_slot + 4) % 8;
            }
            if gp.just_pressed(GamepadButton::South) {
                let row = if drawer.tab == DrawerTab::Equipped {
                    drawer.selected_slot
                } else {
                    drawer.focused_row
                };
                trigger_drawer_row_action(&sim_res.0, &mut drawer, &mut pending_ui, row);
            }
            if gp.just_pressed(GamepadButton::West) {
                match drawer.tab {
                    DrawerTab::Gems => pending_ui.fuse_jades = true,
                    DrawerTab::Stash => pending_ui.salvage_oldest_stash = true,
                    _ => pending_ui.reforge_slot = Some(drawer.selected_slot as u8),
                }
            }
            if gp.just_pressed(GamepadButton::North) {
                if drawer.tab == DrawerTab::Skills {
                    pending_ui.cycle_meridian = true;
                } else {
                    pending_ui.cycle_uniform = true;
                }
            }
        }
    }
    if drawer.open && keys.just_pressed(KeyCode::Tab) {
        drawer.tab = drawer.tab.next_visual();
        drawer.focused_row = 0;
    }
    if drawer.open && keys.just_pressed(KeyCode::Escape) {
        drawer.open = false;
    }
    if keys.just_pressed(KeyCode::F3) {
        aux.dbg_state.visible = !aux.dbg_state.visible;
    }
    if keys.just_pressed(KeyCode::F12) {
        aux.anatomy_hud.open = !aux.anatomy_hud.open;
        aux.anatomy_hud.showcase_force = false;
    }
    if aux.anatomy_hud.open {
        if keys.just_pressed(KeyCode::BracketRight) {
            aux.anatomy_hud.next_tab();
        } else if keys.just_pressed(KeyCode::BracketLeft) {
            aux.anatomy_hud.prev_tab();
        }
        if keys.just_pressed(KeyCode::Period) {
            aux.anatomy_hud.next_resident();
        } else if keys.just_pressed(KeyCode::Comma) {
            aux.anatomy_hud.prev_resident();
        }
    }
    if keys.just_pressed(KeyCode::F7) {
        aux.m35_overlay.archviz_mode = !aux.m35_overlay.archviz_mode;
    }
    if keys.just_pressed(KeyCode::F9) {
        // M62 Live CinemaScope 2.39:1 cycle: Off -> CinemaScope + HUD -> Pure Theatrical CinemaScope -> Off
        if !aux.cinema.active {
            aux.cinema.active = true;
            aux.cinema.hud_clean = false;
        } else if !aux.cinema.hud_clean {
            aux.cinema.hud_clean = true;
        } else {
            aux.cinema.active = false;
            aux.cinema.hud_clean = false;
        }
    }
    if keys.just_pressed(KeyCode::F10) {
        *aux.cam_mode = match *aux.cam_mode {
            CameraMode::IsometricOrtho => CameraMode::ArchVizPerspective,
            CameraMode::ArchVizPerspective => CameraMode::IsometricOrtho,
        };
        rig.archviz_pose = None;
    }
    if keys.just_pressed(KeyCode::F11) {
        aux.locale.0 = aux.locale.0.next();
    }
    if !drawer.open && keys.just_pressed(KeyCode::Tab) {
        rig.lock_on_active = !rig.lock_on_active;
    }
    let sim = &mut sim_res.0;
    let dt = time.delta_secs().min(0.05);
    if dt > 0.0001 {
        aux.fps_res.fps = aux.fps_res.fps * 0.90 + (1.0 / dt) * 0.10;
    }
    if !pending_ui.map_open {
        for ev in wheel.read() {
            rig.target_zoom = (rig.target_zoom - ev.y * 0.12).clamp(0.55, 3.8);
        }
        let alt_now = keys.pressed(KeyCode::AltLeft) || keys.pressed(KeyCode::AltRight);
        if !drawer.open && !alt_now && keys.just_pressed(KeyCode::BracketLeft) {
            rig.target_orbit_rad -= std::f32::consts::FRAC_PI_4;
        }
        if !drawer.open && !alt_now && keys.just_pressed(KeyCode::BracketRight) {
            rig.target_orbit_rad += std::f32::consts::FRAC_PI_4;
        }
    } else {
        wheel.clear();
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
    if !pending_ui.map_open {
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
    if ui_act.cycle_locale {
        aux.locale.0 = aux.locale.0.next();
    }
    let ui_modal = drawer.open || ui_act.map_open;
    let mut trigger_held = mouse.pressed(MouseButton::Left) && !ui_modal;
    let mut guard_held = mouse.pressed(MouseButton::Right) && !ui_modal;
    let mut jump_pressed = keys.just_pressed(KeyCode::Space) && !ui_modal;
    let mut dash_pressed = keys.just_pressed(KeyCode::ShiftLeft) && !ui_modal;
    let mut cast_menpai_skill = if ui_modal {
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
    } else if keys.just_pressed(KeyCode::F1) {
        Some(6u8) // 逍遥派 · 凌波洛神阵
    } else if keys.just_pressed(KeyCode::F2) {
        Some(7u8) // 少林寺 · 达摩金钟掌
    } else if keys.just_pressed(KeyCode::F3) {
        Some(8u8) // 峨眉派 · 冰魄广寒莲
    } else if keys.just_pressed(KeyCode::F4) {
        Some(9u8) // 姑苏醉仙 · 落英醉仙舞
    } else if keys.just_pressed(KeyCode::Digit0)
        && !keys.pressed(KeyCode::AltLeft)
        && !keys.pressed(KeyCode::AltRight)
    {
        Some(10u8) // 武当神兽 · 苍龙破九霄
    } else {
        None
    };
    let toggle_mount = !ui_modal && keys.just_pressed(KeyCode::KeyR);
    let reset_tomb_dungeon = !ui_modal && keys.just_pressed(KeyCode::KeyG);
    let scout_pressed = !ui_modal && keys.just_pressed(KeyCode::F8);
    let cycle_weather = !ui_modal && keys.just_pressed(KeyCode::F4);
    let cycle_festival = !ui_modal && keys.just_pressed(KeyCode::F5);
    let cycle_menpai = (!ui_modal && keys.just_pressed(KeyCode::KeyP)) || ui_act.cycle_menpai;
    let mut cycle_weapon = !ui_modal && keys.just_pressed(KeyCode::KeyI);
    let alt_held = keys.pressed(KeyCode::AltLeft) || keys.pressed(KeyCode::AltRight);
    let trigger_activity = if ui_modal {
        None
    } else if alt_held && keys.just_pressed(KeyCode::Digit1) {
        Some(1u8) // Eat
    } else if alt_held && keys.just_pressed(KeyCode::Digit2) {
        Some(2u8) // Drink
    } else if alt_held && keys.just_pressed(KeyCode::Digit3) {
        Some(3u8) // Sleep
    } else if alt_held && keys.just_pressed(KeyCode::Digit4) {
        Some(4u8) // Purchased
    } else if alt_held && keys.just_pressed(KeyCode::Digit5) {
        Some(5u8) // Greeting
    } else if alt_held && keys.just_pressed(KeyCode::Digit6) {
        Some(6u8) // Chatting
    } else if alt_held && keys.just_pressed(KeyCode::Digit7) {
        Some(7u8) // Hostile
    } else if alt_held && keys.just_pressed(KeyCode::Digit8) {
        Some(8u8) // Humor
    } else if alt_held && keys.just_pressed(KeyCode::Digit9) {
        Some(9u8) // Steal
    } else if alt_held && keys.just_pressed(KeyCode::Digit0) {
        Some(10u8) // PickFruit
    } else if alt_held && keys.just_pressed(KeyCode::Minus) {
        Some(11u8) // Robbery
    } else if alt_held && keys.just_pressed(KeyCode::Equal) {
        Some(12u8) // Relax
    } else if alt_held && keys.just_pressed(KeyCode::BracketLeft) {
        Some(13u8) // Entertainment
    } else if keys.just_pressed(KeyCode::KeyY) {
        let cur = sim.player.active_activity as u8;
        Some((cur % 13) + 1)
    } else {
        None
    };
    let mut trigger_ultimate = keys.just_pressed(KeyCode::KeyF) && !ui_modal;
    let cycle_uniform =
        (!ui_act.map_open && keys.just_pressed(KeyCode::KeyU)) || ui_act.cycle_uniform;
    let mut cycle_meridian =
        (!ui_act.map_open && keys.just_pressed(KeyCode::KeyB)) || ui_act.cycle_meridian;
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
    let mut cook_recipe = ui_act.cook_recipe.or_else(|| {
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

    // Dual-stick gamepad + Soul Sacrifice Delta (PSV) Offering Switcher + Elden Ring 4-Slot Cross-HUD!
    aux.cross.pouch_held = false;
    aux.cross.shoulder_mod = 0;
    if !ui_modal && let Some(gp) = gamepads.iter().next() {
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
        let lb_held = gp.pressed(GamepadButton::LeftTrigger);
        let rb_held = gp.pressed(GamepadButton::RightTrigger);
        if rb_held {
            aux.cross.shoulder_mod = 2;
        } else if lb_held {
            aux.cross.shoulder_mod = 1;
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
            if rb_held {
                select_page_and_slot = Some((1, slot)); // Soul Sacrifice Delta: Hold RB + face -> direct Page II slot
            } else if lb_held {
                select_page_and_slot = Some((2, slot)); // Soul Sacrifice Delta: Hold LB + face -> direct Page III slot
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
        let lt_held = lt_val > 0.25 || gp.pressed(GamepadButton::LeftTrigger2);
        if lt_held {
            guard_held = true;
        }
        let pouch_mod = lt_held || gp.pressed(GamepadButton::North);
        aux.cross.pouch_held = pouch_mod;

        // Elden Ring 4-Slot Cross-HUD Switching (`↑ 绝学 / ← 经脉 / → 兵刃 / ↓ 丹食`)
        if gp.just_pressed(GamepadButton::DPadUp) {
            if pouch_mod {
                // Hold LT or Y + D-Pad Up -> immediately cast active Menpai Ultimate!
                cast_menpai_skill = Some(aux.cross.active_menpai_slot % 6);
            } else {
                // Tap D-Pad Up -> cycle Elden Ring top spell/Menpai Art slot & cast if ready!
                aux.cross.active_menpai_slot = (aux.cross.active_menpai_slot + 1) % 6;
                cast_menpai_skill = Some(aux.cross.active_menpai_slot);
            }
        }
        if gp.just_pressed(GamepadButton::DPadRight) {
            cycle_weapon = true; // Elden Ring Right-Hand Armament swap (`长剑/雁翎刀/打狗棒/铁扇...`)
        }
        if gp.just_pressed(GamepadButton::DPadLeft) {
            cycle_meridian = true; // Elden Ring Left-Hand Stance/Meridian swap (`衡脉/阳脉/阴脉`)
        }
        if gp.just_pressed(GamepadButton::DPadDown) {
            if pouch_mod {
                // Elden Ring Pouch (`Y/LT + ↓`): consume/cook active quick elixir/dish!
                let idx = (aux.cross.active_elixir_slot as usize) % 3;
                let rec = jianghu_core::RecipeId::ALL[idx];
                if sim.hero_build.pantry.can_cook(rec) {
                    cook_recipe = Some(idx as u8);
                }
            } else {
                aux.cross.active_elixir_slot = (aux.cross.active_elixir_slot + 1) % 4;
            }
        }

        if gp.just_pressed(GamepadButton::South) {
            jump_pressed = true;
        }
        if gp.just_pressed(GamepadButton::LeftThumb) {
            dash_pressed = true;
        }
        if gp.just_pressed(GamepadButton::RightThumb) {
            rig.lock_on_active = !rig.lock_on_active;
        }
        if (lb_held && gp.just_pressed(GamepadButton::RightTrigger))
            || (rb_held && gp.just_pressed(GamepadButton::LeftTrigger))
        {
            trigger_ultimate = true;
            page_delta = 0;
        }
    }

    if rig.lock_on_active {
        if let Some((tx, tz, _)) = sim.nearest_combat_target_mm(22_000) {
            let delta = Vec2::new(m(tx - sim.player.x_mm), m(tz - sim.player.z_mm));
            if delta.length_squared() > 0.04 {
                aim = delta.normalize();
            }
        } else {
            rig.lock_on_active = false;
        }
    }
    aux.m35_overlay.controller_badge = if rig.lock_on_active || gamepads.iter().next().is_some() {
        Some(if rig.lock_on_active {
            "手柄锁定 [R3/Tab] · LB/RB 翻页 · X/Y/B 择技 · RT 蓄力释放 · F7 验房模式".to_owned()
        } else {
            "手柄模式 [稳态定轴] · LS 移动 · RS 瞄准 · R3 锁敌 · RT 蓄力 · F7 验房".to_owned()
        })
    } else {
        None
    };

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
        cycle_weapon,
        attune_suit: None,
        trigger_activity,
        toggle_mount,
        reset_tomb_dungeon,
        scout_pressed,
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
        cook_song_dish: ui_act.cook_song_dish,
        biopic_action: ui_act.biopic_action,
        cycle_weather,
        set_weather: None,
        start_mountain_trial: None,
        launch_voyage: None,
        cycle_festival,
        set_festival: None,
        convoy_action: None,
        start_legend_duel: None,
        citadel_action: None,
        festival_action: None,
        tomb_mirror_action: None,
        companion_action: if !ui_modal && keys.just_pressed(KeyCode::KeyG) {
            Some(10 + ((sim.companion_squad.order as u8 + 1) % 4))
        } else if !ui_modal
            && (keys.pressed(KeyCode::AltLeft) || keys.pressed(KeyCode::AltRight))
            && keys.just_pressed(KeyCode::Digit1)
        {
            Some(20)
        } else if !ui_modal
            && (keys.pressed(KeyCode::AltLeft) || keys.pressed(KeyCode::AltRight))
            && keys.just_pressed(KeyCode::Digit2)
        {
            Some(21)
        } else if !ui_modal
            && (keys.pressed(KeyCode::AltLeft) || keys.pressed(KeyCode::AltRight))
            && keys.just_pressed(KeyCode::Digit3)
        {
            Some(22)
        } else {
            None
        },
        culinary_action: if !ui_modal && keys.just_pressed(KeyCode::KeyC) {
            Some(20) // Auto-advance 4-stage live Song wok-cooking / tasting loop!
        } else {
            None
        },
        banquet_action: if !ui_modal && keys.just_pressed(KeyCode::KeyB) {
            Some(20) // Auto-advance 3-course seasonal Song Banquet Tournament!
        } else {
            None
        },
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
            step_intent.cycle_weapon = false;
            step_intent.attune_suit = None;
            step_intent.trigger_activity = None;
            step_intent.scout_pressed = false;
            step_intent.select_slot = None;
            step_intent.select_page_and_slot = None;
            step_intent.trigger_ultimate = false;
            step_intent.cycle_uniform = false;
            step_intent.cycle_meridian = false;
            step_intent.reforge_slot = None;
            step_intent.fuse_jades = false;
            step_intent.interact_pressed = false;
            step_intent.tomb_mirror_action = None;
            step_intent.companion_action = None;
            step_intent.culinary_action = None;
            step_intent.banquet_action = None;
            step_intent.equip_stash_idx = None;
            step_intent.salvage_stash_idx = None;
            step_intent.reset_raids = false;
            step_intent.travel_region = None;
            step_intent.cook_recipe = None;
            step_intent.rest_at_inn = false;
            step_intent.sell_material = None;
            step_intent.ore_forge_slot = None;
            step_intent.cook_song_dish = None;
            step_intent.biopic_action = None;
            step_intent.citadel_action = None;
            step_intent.festival_action = None;
            step_intent.cycle_weather = false;
            step_intent.set_weather = None;
            step_intent.start_mountain_trial = None;
            step_intent.launch_voyage = None;
            step_intent.cycle_festival = false;
            step_intent.set_festival = None;
        }
        sim.step(step_intent);
        rig.accum_sec -= fixed;
        ran += 1;
        first = false;
    }
    aux.dt_step.seconds = ran as f32 * fixed;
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

#[allow(clippy::type_complexity)]
fn update_camera(
    sim_res: Res<SimRes>,
    cam_mode: Res<CameraMode>,
    mut rig: ResMut<CameraRig>,
    dt_step: Res<FrameSimDelta>,
    mut cam_q: Query<
        (&mut Transform, &mut Projection, &mut DistanceFog),
        (With<Camera3d>, With<IsDefaultUiCamera>),
    >,
) {
    let sim = &sim_res.0;
    let alpha = (dt_step.seconds * 8.5).clamp(0.08, 0.35);
    let focus_y = 0.9 + m(sim.player.elevation_mm);
    let desired_look_ahead = if rig.focus_override.is_some() {
        Vec2::ZERO
    } else if rig.lock_on_active {
        rig.aim_world_dir * 1.15
    } else if dt_step.move_requested {
        rig.aim_world_dir * 0.50
    } else {
        Vec2::ZERO
    };
    rig.look_ahead_xz = rig.look_ahead_xz.lerp(desired_look_ahead, alpha * 0.55);
    let target_focus = match rig.focus_override {
        Some(xz) => {
            if sim.active_tomb.active_inside {
                Vec3::new(xz.x, focus_y, xz.y)
            } else {
                let oy = 0.9
                    + m(sim
                        .scene
                        .terrain_height_at((xz.x * 1000.0) as i32, (xz.y * 1000.0) as i32, 30_000)
                        .0);
                Vec3::new(xz.x, oy.max(focus_y * 0.65), xz.y)
            }
        }
        None => Vec3::new(
            m(sim.player.x_mm) + rig.look_ahead_xz.x,
            focus_y,
            m(sim.player.z_mm) + rig.look_ahead_xz.y,
        ),
    };
    if rig.snap_camera || (rig.focus.y - target_focus.y).abs() > 6.0 {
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

    if let Ok((mut tf, mut proj, mut fog)) = cam_q.single_mut() {
        if *cam_mode == CameraMode::ArchVizPerspective {
            let (eye, look, fov_deg) = if let Some(pose) = rig.archviz_pose {
                (
                    Vec3::from_array(pose.eye_pos),
                    Vec3::from_array(pose.look_target),
                    pose.fov_deg.clamp(24.0, 82.0),
                )
            } else {
                // Interactive 26 mm Real-Estate ArchViz two-point eye-level camera (`1.55 m` eye height, `0°` pitch!)
                let dir = if rig.aim_world_dir.length_squared() > 0.01 {
                    rig.aim_world_dir.normalize()
                } else {
                    Vec2::new(0.0, -1.0)
                };
                let yaw_dir = (Quat::from_rotation_y(rig.orbit_rad) * Vec3::new(dir.x, 0.0, dir.y))
                    .normalize_or_zero();
                let eye_y = m(sim.player.elevation_mm) + 1.55;
                let eye = Vec3::new(
                    m(sim.player.x_mm) - yaw_dir.x * 2.1,
                    eye_y,
                    m(sim.player.z_mm) - yaw_dir.z * 2.1,
                );
                let look = Vec3::new(eye.x + yaw_dir.x * 12.0, eye_y, eye.z + yaw_dir.z * 12.0);
                (eye, look, 46.0)
            };
            tf.translation = eye;
            tf.look_at(look, Vec3::Y);
            let want_fov = fov_deg.to_radians();
            match proj.as_mut() {
                Projection::Perspective(p) => {
                    p.fov = want_fov;
                    p.near = 0.12;
                    p.far = 12_000.0;
                }
                _ => {
                    *proj = Projection::Perspective(PerspectiveProjection {
                        fov: want_fov,
                        near: 0.12,
                        far: 12_000.0,
                        ..default()
                    });
                }
            }
            fog.falloff = if sim.player.is_indoors || sim.active_tomb.active_inside {
                FogFalloff::Linear {
                    start: 800.0,
                    end: 4_800.0,
                }
            } else {
                FogFalloff::Linear {
                    start: 340.0,
                    end: 3_400.0,
                }
            };
            return;
        }

        let offset = Quat::from_rotation_y(rig.orbit_rad) * CAMERA_OFFSET;
        let focus = rig.focus + shake;
        tf.translation = focus + offset;
        tf.look_at(focus, Vec3::Y);
        let charge_tighten = 1.0 - sim.deck.charge_ratio() * 0.045;
        let ult_pulse = if sim.player.ultimate_iframe_ticks > 0 {
            let u = (f32::from(sim.player.ultimate_iframe_ticks) / 42.0).clamp(0.0, 1.0);
            1.0 - (u * std::f32::consts::PI).sin() * 0.11
        } else {
            1.0
        };
        let scale = rig.zoom * charge_tighten * ult_pulse;
        match proj.as_mut() {
            Projection::Orthographic(ortho) => {
                ortho.scale = scale;
            }
            _ => {
                *proj = Projection::Orthographic(OrthographicProjection {
                    scaling_mode: ScalingMode::FixedVertical {
                        viewport_height: VIEW_HEIGHT,
                    },
                    scale,
                    near: -400.0,
                    far: 900.0,
                    ..OrthographicProjection::default_3d()
                });
            }
        }
        fog.falloff = FogFalloff::Linear {
            start: 128.0,
            end: 465.0,
        };
    }
}

#[allow(clippy::too_many_arguments)]
fn record_lifetime_track_frame(
    sim_res: Res<SimRes>,
    dt_step: Res<FrameSimDelta>,
    tod: Res<TimeOfDay>,
    rig: Res<CameraRig>,
    fps_res: Res<PerfCounter>,
    world_map: Res<WorldMapState>,
    cap: Option<Res<OffscreenCapture>>,
    cam_q: Query<&Transform, (With<Camera3d>, With<IsDefaultUiCamera>)>,
    mut recorder: Option<ResMut<LifetimeTrackRecorder>>,
) {
    let Some(ref mut rec) = recorder else {
        return;
    };
    if let Some(ref c) = cap
        && c.finished
    {
        rec.finalize();
        return;
    }
    if dt_step.seconds <= 0.0 {
        return;
    }
    let frame = cap
        .as_ref()
        .map_or(rec.frames_logged, |c| c.captured_frames);
    let kf_stem = cap
        .as_ref()
        .and_then(|c| c.pending_keyframe.as_ref())
        .map(|(name, _)| name.strip_suffix(".png").unwrap_or(name.as_str()));
    let cam_pos = cam_q.single().map_or(Vec3::ZERO, |tf| tf.translation);
    rec.record_frame(
        frame,
        &sim_res.0,
        tod.phase,
        cam_pos,
        rig.zoom,
        rig.orbit_rad,
        fps_res.fps,
        dt_step.move_requested,
        world_map.open,
        kf_stem,
    );
}
