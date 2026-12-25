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
mod bounty_render;
mod capture;
mod character_ui;
mod chargen_v2;
mod chunk_stream;
mod companion_render;
mod confectionery;
mod crowd_vat;
mod culinary_render;
mod distant_lod;
mod empire_transit_render;
mod foliage_arch;
mod guoman_story_ui;
mod guoman_style;
mod hud;
mod interior_gi_m87;
mod joinery;
mod ktx2_runtime;
mod live_input;
mod m76_atmosphere_wildlife;
mod macro_streaming;
mod open_road_render;
mod options_menu;
mod particles;
mod playtest_recorder;
mod raid_render;
mod showcase;
mod sku_anim_sfx;
mod sku_vfx_cgi;
mod sky_clouds;
mod song_cloth;
mod spec_playback;
mod textures;
mod tomb_render;
mod track_qa;
mod ui_icons;
mod vfx;
mod wave1_render;
mod wave2_render;
mod wave3_render;
mod wave4_render;
mod wave5a_render;
mod wave5b_render;
mod willow;
mod world_map;
mod world_render;
mod wuxia_mythos;
mod wuxia_overlay;
mod zeroclip_runtime;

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
    audio::{AudioPlugin, AudioSource, GlobalVolume, PlaybackSettings, Volume},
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
use hud::{ActiveUiLocale, HudDebugState, QuickBar, spawn_hud};
use jianghu_core::ContentRegistry;
use jianghu_sim::{DEFAULT_POPULATION, RAGE_MAX_BPS, SimWorld};
use m76_atmosphere_wildlife::{
    spawn_m76_atmosphere_and_core_wildlife, sync_m76_atmosphere_and_wildlife,
    sync_m82_song_festivals,
};
use macro_streaming::{MacroRegionStreamer, sync_dynamic_macro_region_streaming};
use open_road_render::{spawn_open_road_world, sync_open_road_world};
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
    LivingActivityTagsState, spawn_wuxia_overlay, update_buff_tray, update_cinemascope_overlay,
    update_living_activity_tags, update_world_nameplates_and_popups,
};

#[derive(Component)]
struct BgmTrackPlayer;

/// Exact isometric-oblique octant angle inherited from sibling `E:\Dev\Bevy\survival-lab-audit`.
pub(crate) const CAMERA_OFFSET: Vec3 = Vec3::new(36.0, 43.0, 40.0);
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
    initial_horizon_chase: bool,
    cli_view_mode_override: Option<CameraMode>,
    cli_art_style_override: Option<jianghu_core::user_options::ArtStyleOption>,
    story_encounter_id: Option<String>,
    guoman_story_shot: Option<PathBuf>,
    guoman_world_shot: Option<PathBuf>,
    options_file: PathBuf,
    options_file_explicit: bool,
    spec_file: Option<PathBuf>,
    spec_play: bool,
    record_playtest: Option<PathBuf>,
    cinematic_start: bool,
    show_hud: bool,
    review_controls: bool,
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
            initial_horizon_chase: false,
            cli_view_mode_override: None,
            cli_art_style_override: None,
            story_encounter_id: None,
            guoman_story_shot: None,
            guoman_world_shot: None,
            options_file: PathBuf::from(jianghu_core::DEFAULT_OPTIONS_FILE_PATH),
            options_file_explicit: false,
            spec_file: None,
            spec_play: false,
            record_playtest: None,
            cinematic_start: false,
            show_hud: false,
            review_controls: false,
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
                "--m94-wave5a-cities" => cfg.showcase = Some(ShowcaseKind::Wave5ACitiesM94),
                "--m95-bounty-board" => cfg.showcase = Some(ShowcaseKind::BountyBoardM95),
                "--m96-wave5b-empire" => cfg.showcase = Some(ShowcaseKind::Wave5BEmpire100M96),
                "--m97-dual-view-gaps" => cfg.showcase = Some(ShowcaseKind::DualViewGapEvalM97),
                "--west-lake-review" => cfg.showcase = Some(ShowcaseKind::WestLakePassage),
                "--west-lake-resident" => cfg.showcase = Some(ShowcaseKind::WestLakeResident),
                "--qinghe-shop-play" => cfg.showcase = Some(ShowcaseKind::QinghePlay),
                "--qinghe-shop-review" => cfg.showcase = Some(ShowcaseKind::QingheReview),
                "--qinghe-shop-study" => cfg.showcase = Some(ShowcaseKind::QingheStudy),
                "--qinghe-shop-return" => cfg.showcase = Some(ShowcaseKind::QingheReturn),
                "--show-hud" => cfg.show_hud = true,
                "--review-controls" => {
                    cfg.show_hud = true;
                    cfg.review_controls = true;
                }
                "--world-map-coverage-shot" => {
                    cfg.showcase = Some(ShowcaseKind::WorldMapCoverageAtlas)
                }
                "--long-exploration-tour" => {
                    cfg.showcase = Some(ShowcaseKind::LongExplorationOdyssey)
                }
                "--horizon-odyssey-tour" => {
                    cfg.showcase = Some(ShowcaseKind::HorizonOdyssey);
                    cfg.show_hud = true;
                }
                "--living-day-tour" => {
                    cfg.showcase = Some(ShowcaseKind::LivingDayEcosystem);
                    cfg.show_hud = true;
                }
                "--showcase-sota-combat-vfx" => {
                    cfg.showcase = Some(ShowcaseKind::SotaCombatVfx);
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
                "--camera-mode" | "--view-mode" => {
                    if let Some(v) = args.next() {
                        let lower = v.to_ascii_lowercase();
                        let parsed = match lower.as_str() {
                            "horizon" | "chase" | "horizon-chase" => {
                                cfg.initial_horizon_chase = true;
                                CameraMode::ArchVizPerspective
                            }
                            "archviz" | "perspective" | "realestate" | "dev" | "showcase" => {
                                cfg.initial_horizon_chase = false;
                                CameraMode::ArchVizPerspective
                            }
                            _ => {
                                cfg.initial_horizon_chase = false;
                                CameraMode::IsometricOrtho
                            }
                        };
                        cfg.initial_camera_mode = parsed;
                        cfg.cli_view_mode_override = Some(parsed);
                    }
                }
                "--options-file" => {
                    if let Some(v) = args.next() {
                        cfg.options_file = PathBuf::from(v);
                        cfg.options_file_explicit = true;
                    }
                }
                "--spec-file" => {
                    if let Some(v) = args.next() {
                        cfg.spec_file = Some(PathBuf::from(v));
                    }
                }
                "--spec-play" => {
                    cfg.spec_play = true;
                }
                "--record-playtest" => {
                    if let Some(v) = args.next() {
                        cfg.record_playtest = Some(PathBuf::from(v));
                    }
                }
                "--art-style" => {
                    if let Some(v) = args.next() {
                        let norm = v.trim().to_ascii_lowercase();
                        let parsed = match norm.as_str() {
                            "guoman_huijuan" | "guoman" => {
                                Some(jianghu_core::user_options::ArtStyleOption::GuomanHuijuan)
                            }
                            "song_photoreal" | "photoreal" => {
                                Some(jianghu_core::user_options::ArtStyleOption::SongPhotoreal)
                            }
                            _ => jianghu_core::user_options::ArtStyleOption::from_id(&norm).ok(),
                        };
                        if let Some(style) = parsed {
                            cfg.cli_art_style_override = Some(style);
                        } else {
                            eprintln!(
                                "[jianghu_client] warning: ignoring unknown --art-style `{v}` (expected guoman_huijuan or song_photoreal)"
                            );
                        }
                    }
                }
                "--story-encounter" => {
                    if let Some(v) = args.next() {
                        cfg.story_encounter_id = Some(v);
                    }
                }
                "--guoman-story-shot" => {
                    if let Some(v) = args.next() {
                        cfg.guoman_story_shot = Some(PathBuf::from(v));
                    }
                }
                "--guoman-world-shot" => {
                    if let Some(v) = args.next() {
                        cfg.guoman_world_shot = Some(PathBuf::from(v));
                    }
                }
                _ => {}
            }
        }
        if cfg.showcase.is_some_and(ShowcaseKind::tick_by_tick) {
            cfg.record_fps = 60;
        }
        cfg
    }

    fn is_guoman_shot(&self) -> bool {
        self.guoman_story_shot.is_some() || self.guoman_world_shot.is_some()
    }

    fn offscreen(&self) -> bool {
        (self.showcase.is_some() && self.record_mp4.is_some()) || self.is_guoman_shot()
    }
}

#[derive(Resource)]
pub(crate) struct CameraRig {
    focus: Vec3,
    counter_view: confectionery::lens::StreetView,
    pub(crate) focus_override: Option<Vec2>,
    pub(crate) archviz_pose: Option<ArchVizPose>,
    pub(crate) snap_camera: bool,
    pub(crate) zoom: f32,
    pub(crate) target_zoom: f32,
    pub(crate) orbit_rad: f32,
    pub(crate) target_orbit_rad: f32,
    pub(crate) archviz_eye_offset_y: f32,
    archviz_pitch_deg: f32,
    pub(crate) archviz_fov_deg: f32,
    pub(crate) horizon_chase_active: bool,
    chase_heading_xz: Vec2,
    indoor_blend: f32,
    chase_arm_m: f32,
    chase_lateral_slide_m: f32,
    indoor_clamp_offset: Vec3,
    aim_world_dir: Vec2,
    look_ahead_xz: Vec2,
    lock_on_active: bool,
    // Accumulate 60 times the elapsed nanoseconds. One full tick costs 1e9 units.
    tick_units: u64,
}

impl CameraRig {
    pub(crate) fn new(focus: Vec3) -> Self {
        Self {
            focus,
            counter_view: default(),
            focus_override: None,
            archviz_pose: None,
            snap_camera: false,
            zoom: 1.15,
            target_zoom: 1.0,
            orbit_rad: 0.0,
            target_orbit_rad: 0.0,
            archviz_eye_offset_y: 0.0,
            archviz_pitch_deg: 0.0,
            archviz_fov_deg: f32::from(jianghu_core::ARCHVIZ_FOV_DEFAULT_DEG),
            horizon_chase_active: false,
            chase_heading_xz: Vec2::Y,
            indoor_blend: 0.0,
            chase_arm_m: HORIZON_CHASE_BACK_M,
            chase_lateral_slide_m: 0.0,
            indoor_clamp_offset: Vec3::ZERO,
            aim_world_dir: Vec2::X,
            look_ahead_xz: Vec2::ZERO,
            lock_on_active: false,
            tick_units: 0,
        }
    }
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

/// Wave U1 ordered `Update` phase sets unlocking Bevy's multi-core `TaskPool` for
/// independent visual/world/VFX/crowd/HUD readers while preserving deterministic causal order.
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
enum ClientUpdatePhase {
    SimStep,
    ActorTransformSync,
    CameraAndCutaway,
    ParallelVisualReaders,
    HudAndUi,
}

fn main() -> AppExit {
    let cfg = LaunchConfig::parse();
    let content = ContentRegistry::load_or_empty(&cfg.repo_root);
    let mut sim = SimWorld::new(cfg.seed, cfg.population, cfg.visible_crowd, &content);
    if cfg.showcase == Some(ShowcaseKind::WestLakePassage) {
        showcase::review::arrive_west_lake(&mut sim);
    } else if cfg.showcase == Some(ShowcaseKind::WestLakeResident) {
        showcase::review::arrive_for_resident(&mut sim);
    } else if cfg.showcase == Some(ShowcaseKind::InteractiveFestivalsM84) {
        showcase::review::prepare_festival_trip(&mut sim, cfg.record_fps);
    }
    let (dna_bytes, rig_joints, facs_ch) = chargen_v2::chargen_v2_spec_summary();
    println!(
        "[jianghu_client] Seed={} | Pop={} (T0={} T1={} T2={}) | JSON skills={} tiles={} items={} | Backend={} | CharGenV2={}B/{}J/{}FACS",
        cfg.seed,
        sim.agents.len(),
        sim.agents.tier0_count,
        sim.agents.tier1_count(),
        sim.agents.tier2_count(),
        sim.skills_loaded_count,
        sim.tiles_loaded_count,
        sim.items_loaded_count,
        jianghu_sim::active_backend().label(),
        dna_bytes,
        rig_joints,
        facs_ch
    );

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
                // A new projection specializes the material passes.
                // Asynchronous compilation could leave actors headless
                // despite a detailed background. Finish on the bounded
                // render job before admitting any offscreen exposure.
                .set(bevy::render::RenderPlugin {
                    synchronous_pipeline_compilation: true,
                    ..default()
                })
                // Wave-11 (`RC-2.1`): Enable multi-core worker pool (`available_parallelism().min(8)`)
                // instead of starving ECS/render extraction on a single CPU thread!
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
        eprintln!(
            "[capture] Bevy workers I/O={} compute={} async={}",
            bevy::tasks::IoTaskPool::get().thread_num(),
            bevy::tasks::ComputeTaskPool::get().thread_num(),
            bevy::tasks::AsyncComputeTaskPool::get().thread_num()
        );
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
    let art_style_library =
        guoman_style::GuomanArtStyleLibrary::load_from_repo_or_embedded(&cfg.repo_root);
    let startup_options =
        if (cfg.showcase.is_some() || cfg.is_guoman_shot()) && !cfg.options_file_explicit {
            let mut opts = jianghu_core::UserOptions::default();
            if let Some(cli_cam) = cfg.cli_view_mode_override {
                opts.view_mode = options_menu::camera_to_view_mode(cli_cam);
            }
            if cfg.showcase.is_some() && !cfg.is_guoman_shot() {
                // Preserve archival Northern Song photoreal baseline for legacy regression showcases
                // unless `--art-style` is explicitly requested.
                opts.art_style = cfg
                    .cli_art_style_override
                    .unwrap_or(jianghu_core::user_options::ArtStyleOption::SongPhotoreal);
            } else if let Some(cli_style) = cfg.cli_art_style_override {
                opts.art_style = cli_style;
            }
            if cfg.cinematic_start {
                opts.cinemascope_239 = true;
            }
            options_menu::UserOptionsState::from_options(opts, cfg.options_file.clone())
        } else {
            options_menu::load_startup_options(
                &cfg.options_file,
                cfg.cli_view_mode_override,
                cfg.cli_art_style_override,
                cfg.cinematic_start,
            )
        };
    let initial_art_style = guoman_style::ActiveArtStyle::new(startup_options.options.art_style);
    let initial_camera_mode = if cfg.initial_horizon_chase {
        CameraMode::ArchVizPerspective
    } else {
        options_menu::view_mode_to_camera(startup_options.options.view_mode)
    };
    let initial_cinema_active = startup_options.options.cinemascope_239;
    let mut initial_rig = CameraRig::new(start_focus);
    initial_rig.horizon_chase_active = cfg.initial_horizon_chase;
    if cfg.showcase.is_none() {
        let init_z = f32::from(startup_options.options.iso_zoom_bps) / 10_000.0;
        initial_rig.zoom = init_z;
        initial_rig.target_zoom = init_z;
        initial_rig.archviz_fov_deg = f32::from(startup_options.options.archviz_fov_deg);
        initial_rig.archviz_eye_offset_y =
            startup_options.options.archviz_eye_preset.eye_offset_mm() as f32 * 0.001;
    }
    let initial_audio_gain = startup_options.effective_audio_gain();
    let playtest_recorder_state = playtest_recorder::PlaytestRecorderState::from_launch(
        &cfg.repo_root,
        cfg.record_playtest.as_deref(),
        offscreen,
        startup_options.options.locale,
    );
    app.add_plugins((
        MaterialPlugin::<SongWaterMaterial>::default(),
        MaterialPlugin::<WuxiaVfxMaterial>::default(),
        MaterialPlugin::<GeoTerrainMaterial>::default(),
        MaterialPlugin::<SongLatticeWindowMaterial>::default(),
        MaterialPlugin::<SongWetPavementMaterial>::default(),
        MaterialPlugin::<SongWeatheredFacadeMaterial>::default(),
        MaterialPlugin::<SongMacroTerrainMaterial>::default(),
        MaterialPlugin::<BotaniqWindMaterial>::default(),
        MaterialPlugin::<willow::Leaves>::default(),
        MaterialPlugin::<actors::skin::Skin>::default(),
        MaterialPlugin::<interior_gi_m87::SongVolumetricShaftMaterial>::default(),
        SongCrowdVatPlugin,
        SongClothPlugin,
    ))
    .add_plugins(zeroclip_runtime::ZeroClipRuntimePlugin)
    .init_resource::<ActiveRegionResidency>()
    .insert_resource(SimRes(sim))
    .insert_resource(GlobalVolume::new(Volume::Linear(initial_audio_gain)))
    .insert_resource(art_style_library)
    .insert_resource(initial_art_style)
    .insert_resource(guoman_style::ArtStyleMaterialBaselines::default())
    .insert_resource(startup_options)
    .insert_resource(initial_camera_mode)
    .insert_resource(CinemaScopeState {
        active: initial_cinema_active,
        hud_clean: false,
        dof_focal_override: None,
        title_card: None,
    })
    .init_resource::<SkyCloudDomeState>()
    .insert_resource(DirectionalLightShadowMap { size: 2048 })
    .insert_resource(UiScale((cfg.height as f32 / 760.0).clamp(1.0, 2.5)))
    .insert_resource(ClearColor(Color::srgb(0.46, 0.58, 0.70)))
    .insert_resource(GlobalAmbientLight {
        color: Color::srgb(0.64, 0.79, 0.97),
        brightness: 128.0,
        ..default()
    })
    .insert_resource(initial_rig)
    .insert_resource(FrameSimDelta::default())
    .insert_resource(TimeOfDay::default())
    .insert_resource(PerfCounter::default());

    if let Some(kind) = cfg.showcase {
        app.insert_resource(ShowcaseDirector::new(kind));
    }
    let spec_playback_state = spec_playback::SpecPlaybackState::from_launch(
        &cfg.repo_root,
        cfg.spec_file.as_deref(),
        cfg.spec_play && cfg.showcase.is_none(),
    );
    app.insert_resource(spec_playback_state);
    let auto_track = cfg.track_log.clone().or_else(|| {
        (cfg.showcase.is_some() && cfg.record_mp4.is_some())
            .then(|| cfg.frames_dir.join("track_log.jsonl"))
    });
    if let Some(track_path) = auto_track {
        match LifetimeTrackRecorder::open(
            track_path,
            &app.world().resource::<SimRes>().0.scene.geo_field.metrics,
        ) {
            Ok(rec) => {
                app.insert_resource(rec);
            }
            Err(err) if offscreen => {
                eprintln!("[jianghu_track_qa] cannot open required track: {err}");
                return AppExit::error();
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
    let is_guoman_shot = cfg.is_guoman_shot();
    app.insert_resource(cfg);
    app.insert_resource(init_anatomy);
    app.insert_resource(playtest_recorder_state);
    app.init_resource::<ktx2_runtime::Ktx2PbrRegistry>();
    app.init_resource::<ktx2_runtime::Ktx2PbrTelemetry>();
    app.init_resource::<MacroRegionStreamer>();
    app.init_resource::<biomech_v11::SongBiomechV11Telemetry>();
    app.init_resource::<chargen_v2::CharGenV2Telemetry>();
    app.init_resource::<interior_gi_m87::AfterlightGiState>();
    app.init_resource::<sku_anim_sfx::SkuAnimStateCache>();
    app.init_resource::<sku_anim_sfx::LiveSkuAudioCursor>();
    app.init_resource::<sku_vfx_cgi::SkuVfxCgiCursor>();

    app.add_systems(Startup, setup_scene);

    app.add_systems(
        Update,
        (
            confectionery::lens::scale_shadows.after(update_camera),
            willow::follow.after(update_camera),
            confectionery::reflected_light.after(guoman_style::apply_art_style_preset),
        ),
    );
    app.add_systems(Update, actors::fabric::filter_costumes);
    app.add_systems(
        Update,
        (
            actors::skin::attach.after(actors::headwear::fit_headwear),
            actors::skin::refresh.after(actors::fabric::filter_costumes),
        ),
    );
    app.add_systems(
        Update,
        actors::headwear::fit_headwear.before(chargen_v2::sync_chargen_v2_residents),
    );
    app.add_systems(
        Update,
        actors::presence::lake_faces.after(sync_wave1_regional_citizens),
    );
    app.add_systems(
        Update,
        actors::presence::lake_hero.after(sync_player_and_telegraph),
    );
    app.add_systems(PostUpdate, wave1_render::west_lake::update_water_fill);
    // Use this frame's lens at a cut. Submit flight transforms before
    // visibility and hierarchy propagation in both review and live play.
    app.add_systems(
        PostUpdate,
        sync_festival_sky_lanterns
            .before(bevy::transform::TransformSystems::Propagate)
            .before(bevy::camera::visibility::VisibilitySystems::VisibilityPropagate),
    );
    app.add_systems(
        PostUpdate,
        wave1_render::west_lake::skiff::reveal_gate
            .before(bevy::camera::visibility::VisibilitySystems::VisibilityPropagate),
    );
    app.add_systems(
        PostUpdate,
        wave1_render::west_lake::skiff::reveal_passenger
            .before(bevy::camera::visibility::VisibilitySystems::VisibilityPropagate),
    );
    app.add_systems(
        PostUpdate,
        actors::presence::pose_gaze
            .after(actors::footing::plant_lake_feet)
            .before(bevy::transform::TransformSystems::Propagate),
    );
    app.add_systems(
        PostUpdate,
        confectionery::lens::focus_portrait.after(bevy::transform::TransformSystems::Propagate),
    );
    app.add_systems(
        PreUpdate,
        (actors::sleeves::restore, restore_dof_slot_for_update),
    );
    app.add_systems(
        PostUpdate,
        (
            strip_idle_dof_for_extract,
            cull_distant_point_lights.after(bevy::transform::TransformSystems::Propagate),
        ),
    );
    app.add_systems(
        PostUpdate,
        (
            actors::sleeves::bind,
            confectionery::performance::perform,
            actors::sleeves::fit,
            actors::sleeves::flow::follow,
            confectionery::show_serving,
        )
            .chain()
            .after(actors::presence::pose_gaze)
            .before(bevy::transform::TransformSystems::Propagate)
            .before(bevy::camera::visibility::VisibilitySystems::VisibilityPropagate),
    );
    app.add_systems(
        PostUpdate,
        actors::trim_hm08_gait
            .after(bevy::animation::advance_animations)
            .before(bevy::animation::animate_targets),
    );
    app.add_systems(
        PostUpdate,
        actors::footing::plant_lake_feet
            .after(bevy::app::AnimationSystems)
            .before(bevy::transform::TransformSystems::Propagate),
    );
    app.add_systems(
        PostUpdate,
        actors::footing::contact::place
            .after(confectionery::show_serving)
            .before(bevy::transform::TransformSystems::Propagate)
            .before(bevy::camera::visibility::VisibilitySystems::VisibilityPropagate),
    );
    app.add_systems(
        PostUpdate,
        wave1_render::west_lake::update_gangway
            .before(bevy::transform::TransformSystems::Propagate),
    );
    app.configure_sets(
        Update,
        (
            ClientUpdatePhase::SimStep,
            ClientUpdatePhase::ActorTransformSync,
            ClientUpdatePhase::CameraAndCutaway,
            ClientUpdatePhase::ParallelVisualReaders,
            ClientUpdatePhase::HudAndUi,
        )
            .chain(),
    );
    if offscreen && is_guoman_shot {
        app.add_systems(
            Update,
            (
                (
                    guoman_story_ui::step_guoman_shot_offscreen,
                    drain_and_spawn_vfx,
                    sync_settlement_state,
                    sync_raid_zones_and_chests,
                    sync_m3_atmosphere_and_traffic,
                    sync_dynamic_macro_region_streaming,
                    sync_active_region_residency,
                    sync_wave1_regional_citizens,
                    sync_empire_transit_convoys,
                    sync_convoy_ambush_raiders,
                    sync_player_and_telegraph,
                    sync_mountain_trial_bosses_and_rim_light,
                    sync_wuxia_legend_bosses,
                    sync_m81_squads_and_lair_props,
                    sync_hero_uniform_and_aura,
                    sync_hero_skinned_animation,
                    (
                        sku_anim_sfx::sync_sku_anim_state,
                        sync_hero_activity_bones_and_weapons,
                    )
                        .chain(),
                    sync_boss_skinned_animations,
                    sync_hm08_facs_and_npc_clips,
                )
                    .chain(),
                (
                    (
                        sync_m85_biomech_v11_and_hand_props,
                        chargen_v2::sync_chargen_v2_residents,
                    )
                        .chain(),
                    interior_gi_m87::sync_m87_afterlight_gi_and_shafts,
                    companion_render::sync_m89_companions_and_auras,
                    culinary_render::sync_m90_culinary_aroma,
                    (
                        banquet_render::sync_m92_banquet_celebration,
                        bounty_render::sync_m95_bounty_seal_halo,
                    ),
                    sync_npcs_and_projectiles,
                    sync_boss_telegraphs,
                    sync_hero_sword_trail,
                    (
                        sku_vfx_cgi::sync_sku_vfx_and_cgi_props,
                        tick_vfx_and_pools,
                        tick_particle_pool,
                    )
                        .chain(),
                    (
                        update_camera,
                        guoman_style::apply_art_style_preset,
                        macro_streaming::macro_interior_render::sync_macro_interior_cutaway,
                    )
                        .chain(),
                    sync_sky_cloud_dome,
                    sync_continent_chunk_streamer,
                    (sync_horizon_beacon_target, sync_distant_lod).chain(),
                    sync_botaniq_wind_and_seasons,
                    sync_m76_atmosphere_and_wildlife,
                    sync_m82_song_festivals,
                    sync_m83_citadel_raid,
                    sync_song_crowd_vat,
                    sync_character_preview_studio,
                )
                    .chain(),
                (
                    hud::systems(),
                    guoman_story_ui::update_story_overlay_ui,
                    sync_resource_nodes,
                    sync_maze_mechanisms,
                    sync_clue_nodes,
                    sync_m18_ambient_vfx,
                )
                    .chain(),
                (
                    update_buff_tray,
                    update_world_nameplates_and_popups,
                    update_living_activity_tags,
                    update_character_paperdoll,
                    update_character_drawer_left,
                    update_character_drawer_right,
                    update_world_map_ui,
                    sync_m35_overlays,
                    sync_open_road_world,
                    update_cinemascope_overlay,
                    anatomy_hud::sync_song_anatomy_hud,
                    options_menu::update_options_menu_ui,
                    ktx2_runtime::bind_wave5_ktx2_materials,
                    playtest_recorder::sync_playtest_recorder,
                )
                    .chain(),
                (
                    sync_m20_world_dynamics,
                    sync_feilong_orbit_sentries,
                    sync_substance_pools,
                    sync_horse_mounts,
                    sync_articulated_npc_and_creature_limbs,
                    sync_tomb_dungeon_scene,
                )
                    .chain(),
            )
                .chain(),
        );
        app.add_systems(
            PostUpdate,
            (
                capture::sync_animation_time.before(bevy::app::AnimationSystems),
                guoman_story_ui::request_guoman_shot_frame,
            ),
        );
    } else if offscreen {
        // Wave U1: Ordered phase sets replacing the serial 60-system `.chain()`, unlocking
        // parallel execution across independent visual, VFX, crowd, atmosphere, and UI readers.
        app.add_systems(
            Update,
            (
                step_showcase_offscreen,
                drain_and_spawn_vfx,
                sync_settlement_state,
                sync_raid_zones_and_chests,
                sync_m3_atmosphere_and_traffic,
                sync_dynamic_macro_region_streaming,
                sync_active_region_residency,
            )
                .chain()
                .in_set(ClientUpdatePhase::SimStep),
        );
        app.add_systems(
            Update,
            (
                (
                    sync_player_and_telegraph,
                    sync_hero_uniform_and_aura,
                    sync_hero_skinned_animation,
                    sku_anim_sfx::sync_sku_anim_state,
                    sync_hero_activity_bones_and_weapons,
                    sync_hero_sword_trail,
                )
                    .chain(),
                (
                    sync_wave1_regional_citizens,
                    sync_empire_transit_convoys,
                    sync_convoy_ambush_raiders,
                    sync_mountain_trial_bosses_and_rim_light,
                    sync_wuxia_legend_bosses,
                    sync_m81_squads_and_lair_props,
                    sync_boss_skinned_animations,
                    sync_hm08_facs_and_npc_clips,
                    sync_m85_biomech_v11_and_hand_props,
                    chargen_v2::sync_chargen_v2_residents,
                    sync_npcs_and_projectiles,
                    sync_boss_telegraphs,
                )
                    .chain(),
            )
                .in_set(ClientUpdatePhase::ActorTransformSync),
        );
        app.add_systems(
            Update,
            (
                update_camera,
                guoman_style::apply_art_style_preset,
                macro_streaming::macro_interior_render::sync_macro_interior_cutaway,
            )
                .chain()
                .in_set(ClientUpdatePhase::CameraAndCutaway),
        );
        app.add_systems(
            Update,
            (
                (
                    sku_vfx_cgi::sync_sku_vfx_and_cgi_props,
                    tick_vfx_and_pools,
                    tick_particle_pool,
                )
                    .chain(),
                interior_gi_m87::sync_m87_afterlight_gi_and_shafts,
                companion_render::sync_m89_companions_and_auras,
                culinary_render::sync_m90_culinary_aroma,
                banquet_render::sync_m92_banquet_celebration,
                bounty_render::sync_m95_bounty_seal_halo,
                sync_sky_cloud_dome,
                sync_continent_chunk_streamer,
                (sync_horizon_beacon_target, sync_distant_lod).chain(),
                sync_botaniq_wind_and_seasons,
                sync_m76_atmosphere_and_wildlife,
                sync_m82_song_festivals,
                sync_m83_citadel_raid,
                sync_song_crowd_vat,
                sync_character_preview_studio,
            )
                .in_set(ClientUpdatePhase::ParallelVisualReaders),
        );
        app.add_systems(
            Update,
            (
                sync_resource_nodes,
                sync_maze_mechanisms,
                sync_clue_nodes,
                sync_m18_ambient_vfx,
                sync_m35_overlays,
                sync_open_road_world,
                ktx2_runtime::bind_wave5_ktx2_materials,
                sync_m20_world_dynamics,
                sync_feilong_orbit_sentries,
                sync_substance_pools,
                sync_horse_mounts,
                sync_articulated_npc_and_creature_limbs,
                sync_tomb_dungeon_scene,
            )
                .in_set(ClientUpdatePhase::ParallelVisualReaders),
        );
        app.add_systems(
            Update,
            (
                hud::systems(),
                guoman_story_ui::update_story_overlay_ui,
                update_buff_tray,
                update_world_nameplates_and_popups,
                update_living_activity_tags,
                update_character_paperdoll,
                update_character_drawer_left,
                update_character_drawer_right,
                update_world_map_ui,
                update_cinemascope_overlay,
                anatomy_hud::sync_song_anatomy_hud,
                options_menu::update_options_menu_ui,
                playtest_recorder::sync_playtest_recorder,
            )
                .in_set(ClientUpdatePhase::HudAndUi),
        );
        app.add_systems(
            PostUpdate,
            (
                capture::sync_animation_time.before(bevy::app::AnimationSystems),
                (
                    track_qa::sample_regional_animation
                        .after(bevy::camera::visibility::VisibilitySystems::CheckVisibility)
                        .after(bevy::transform::TransformSystems::Propagate),
                    track_qa::sample_counter.after(confectionery::lens::focus_portrait),
                    record_lifetime_track_frame,
                    request_capture_frame,
                )
                    .chain(),
            ),
        );
    } else {
        // Wave U1: Interactive phase sets preserving exact input/sim/hotkey ordering while
        // unlocking multi-core parallel visual/world/VFX/HUD readers.
        app.add_systems(
            Update,
            (
                handle_world_map_input,
                handle_character_drawer_clicks,
                options_menu::handle_options_menu_input,
                guoman_story_ui::handle_story_overlay_input,
                options_menu::sync_options_to_live_systems,
                step_interactive_live,
                options_menu::sync_live_hotkeys_to_options,
                spec_playback::sync_spec_hot_reload_and_playback,
                play_live_audio_queue,
                drain_and_spawn_vfx,
                sync_settlement_state,
                sync_m20_world_dynamics,
                sync_raid_zones_and_chests,
                sync_m3_atmosphere_and_traffic,
                sync_dynamic_macro_region_streaming,
                sync_active_region_residency,
            )
                .chain()
                .in_set(ClientUpdatePhase::SimStep),
        );
        app.add_systems(
            Update,
            (
                (
                    sync_player_and_telegraph,
                    sync_hero_uniform_and_aura,
                    sync_hero_skinned_animation,
                    sku_anim_sfx::sync_sku_anim_state,
                    sync_hero_activity_bones_and_weapons,
                    sync_hero_sword_trail,
                )
                    .chain(),
                (
                    sync_wave1_regional_citizens,
                    sync_empire_transit_convoys,
                    sync_convoy_ambush_raiders,
                    sync_mountain_trial_bosses_and_rim_light,
                    sync_wuxia_legend_bosses,
                    sync_m81_squads_and_lair_props,
                    sync_boss_skinned_animations,
                    sync_hm08_facs_and_npc_clips,
                    sync_m85_biomech_v11_and_hand_props,
                    chargen_v2::sync_chargen_v2_residents,
                    sync_npcs_and_projectiles,
                    sync_boss_telegraphs,
                )
                    .chain(),
            )
                .in_set(ClientUpdatePhase::ActorTransformSync),
        );
        app.add_systems(
            Update,
            (
                update_camera,
                guoman_style::apply_art_style_preset,
                macro_streaming::macro_interior_render::sync_macro_interior_cutaway,
            )
                .chain()
                .in_set(ClientUpdatePhase::CameraAndCutaway),
        );
        app.add_systems(
            Update,
            (
                (
                    sku_vfx_cgi::sync_sku_vfx_and_cgi_props,
                    tick_vfx_and_pools,
                    tick_particle_pool,
                )
                    .chain(),
                interior_gi_m87::sync_m87_afterlight_gi_and_shafts,
                companion_render::sync_m89_companions_and_auras,
                culinary_render::sync_m90_culinary_aroma,
                banquet_render::sync_m92_banquet_celebration,
                bounty_render::sync_m95_bounty_seal_halo,
                sync_sky_cloud_dome,
                sync_continent_chunk_streamer,
                (sync_horizon_beacon_target, sync_distant_lod).chain(),
                sync_botaniq_wind_and_seasons,
                sync_m76_atmosphere_and_wildlife,
                sync_m82_song_festivals,
                sync_m83_citadel_raid,
                (
                    sync_song_crowd_vat,
                    options_menu::apply_crowd_budget_visibility,
                )
                    .chain(),
                sync_character_preview_studio,
            )
                .in_set(ClientUpdatePhase::ParallelVisualReaders),
        );
        app.add_systems(
            Update,
            (
                sync_resource_nodes,
                sync_maze_mechanisms,
                sync_clue_nodes,
                sync_m18_ambient_vfx,
                sync_m35_overlays,
                sync_open_road_world,
                ktx2_runtime::bind_wave5_ktx2_materials,
                sync_feilong_orbit_sentries,
                sync_substance_pools,
                sync_horse_mounts,
                sync_articulated_npc_and_creature_limbs,
                sync_tomb_dungeon_scene,
            )
                .in_set(ClientUpdatePhase::ParallelVisualReaders),
        );
        app.add_systems(
            Update,
            (
                hud::systems(),
                guoman_story_ui::update_story_overlay_ui,
                update_buff_tray,
                update_world_nameplates_and_popups,
                update_living_activity_tags,
                update_character_paperdoll,
                update_character_drawer_left,
                update_character_drawer_right,
                update_world_map_ui,
                update_cinemascope_overlay,
                anatomy_hud::sync_song_anatomy_hud,
                options_menu::update_options_menu_ui,
                playtest_recorder::sync_playtest_recorder,
            )
                .in_set(ClientUpdatePhase::HudAndUi),
        );
    }

    app.run()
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
    willow_materials: ResMut<'w, Assets<willow::Leaves>>,
    wuxia_materials: ResMut<'w, Assets<WuxiaVfxMaterial>>,
    shaft_materials: ResMut<'w, Assets<interior_gi_m87::SongVolumetricShaftMaterial>>,
}

// In the pinned 0.20.1 sectional colour shader the lower transition
// starts on the highlights vector, although the interval immediately
// below it uses shadows. Different endpoints make a step at linear 0.1
// in the default range. Keep those endpoints equal for a continuous
// grade through the cheeks, painted timber, clothing and water.
fn outdoor_grade() -> ColorGrading {
    let mut grade = ColorGrading::default();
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
    grade
}

#[test]
fn qinghe_dusk_grade_is_continuous_at_the_lower_transition() {
    let grade = outdoor_grade();
    assert_eq!(grade.shadows, grade.highlights);
    assert!(grade.shadows.saturation < grade.midtones.saturation);
}

#[allow(clippy::too_many_arguments)]
fn setup_scene(
    mut commands: Commands,
    cfg: Res<LaunchConfig>,
    options_state: Res<options_menu::UserOptionsState>,
    art_style_lib: Res<guoman_style::GuomanArtStyleLibrary>,
    adapter: Res<bevy::render::renderer::RenderAdapterInfo>,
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
    mut exit: MessageWriter<AppExit>,
) {
    if cfg.offscreen() {
        let requested = std::env::var("WGPU_ADAPTER_NAME").ok();
        capture::verify_adapter(&adapter.name, requested.as_deref())
            .expect("offscreen adapter check failed before scene setup");
        println!(
            "[capture] Renderer {} ({:?})",
            adapter.name, adapter.backend
        );
    }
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
    ktx2_runtime::init_ktx2_pbr_registry(&mut commands, &cfg.repo_root, &asset_server);
    let (tex, model_loads) = ProceduralTextures::build(&asset_server, &mut images, cfg.offscreen());
    spawn_settlement(
        &mut commands,
        &mut meshes,
        &mut materials,
        &mut ext_mats.water_materials,
        &mut ext_mats.geo_materials,
        &mut ext_mats.window_materials,
        &mut ext_mats.wet_materials,
        &mut ext_mats.facade_materials,
        &mut ext_mats.willow_materials,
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
    bounty_render::spawn_m95_bounty_plazas(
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
    sku_vfx_cgi::init_sku_vfx_cgi(&mut commands, &mut meshes, &mut materials, &tex);
    let preview_hero_glb = tex.glb_m38_hero_xingzhe.clone();
    commands.insert_resource(tex);

    let render_target = if let Some(shot_path) = cfg
        .guoman_story_shot
        .as_ref()
        .or(cfg.guoman_world_shot.as_ref())
    {
        let shot = guoman_story_ui::GuomanShotCapture::start(
            &mut images,
            shot_path.clone(),
            cfg.width,
            cfg.height,
            cfg.guoman_story_shot.is_some(),
        )
        .expect("initialize Guoman offscreen PNG capture");
        let handle = shot.target.clone();
        commands.insert_resource(shot);
        RenderTarget::Image(handle.into())
    } else if let (Some(mp4), Some(dir)) = (&cfg.record_mp4, &director) {
        let mut cap = capture::start_client_capture(
            &mut images,
            mp4.clone(),
            cfg.frames_dir.clone(),
            cfg.width,
            cfg.height,
            cfg.record_fps,
            dir.total_frames,
        )
        .expect("initialize offscreen FFmpeg capture");
        if let Err(error) = model_loads {
            exit.write(cap.abort(&error));
        }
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
    let grading = outdoor_grade();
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
                mode: DepthOfFieldMode::Gaussian,
                focal_distance: 16.0,
                aperture_f_stops: 64.0,
                max_circle_of_confusion_diameter: 0.0,
                max_depth: 140.0,
                ..default()
            },
            VolumetricFog {
                ambient_color: Color::srgb(0.84, 0.88, 0.94),
                ambient_intensity: 0.055,
                jitter: 0.0,
                step_count: 24,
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
            preset: SmaaPreset::High,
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
            quality_level: ScreenSpaceAmbientOcclusionQualityLevel::High,
            radius: 0.68,
            constant_object_thickness: 0.22,
        },
        ContactShadows {
            linear_steps: 12,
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
    spawn_hud(
        &mut commands,
        &asset_server,
        &mut images,
        &sim.scene,
        &icons,
        director
            .as_ref()
            .is_some_and(|d| !d.kind.at_counter() && !cfg.show_hud),
    );
    if director.is_none() {
        commands.insert_resource(ActiveUiLocale(options_state.options.locale));
        commands.insert_resource(HudDebugState {
            visible: options_state.options.show_debug_hud,
        });
    }
    spawn_wuxia_overlay(&mut commands, &asset_server, &mut images);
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
    spawn_m35_overlays(
        &mut commands,
        &asset_server,
        &sim.scene,
        if director.is_some() {
            cfg.initial_camera_mode.is_archviz()
        } else {
            options_state.options.should_show_archviz_card()
        },
        director.is_some(),
    );
    anatomy_hud::spawn_song_anatomy_hud(&mut commands, &asset_server);
    options_menu::spawn_options_menu(&mut commands, &asset_server, &options_state);
    let mut initial_story = guoman_story_ui::StoryOverlayState::default();
    if cfg.guoman_story_shot.is_some() {
        let enc_id = cfg
            .story_encounter_id
            .as_deref()
            .unwrap_or("enc_qinghe_hearth_oath");
        if !initial_story.open_by_id(&art_style_lib, enc_id) {
            initial_story.open_encounter(0, art_style_lib.encounters().len());
        }
        initial_story.force_shot_open = true;
    } else if let Some(ref enc_id) = cfg.story_encounter_id {
        let _ = initial_story.open_by_id(&art_style_lib, enc_id);
    }
    guoman_story_ui::spawn_story_ui(&mut commands, &asset_server, &art_style_lib, initial_story);
}

#[derive(bevy::ecs::system::SystemParam)]
struct ShowcaseUiAux<'w> {
    bar: ResMut<'w, QuickBar>,
    m35_overlay: ResMut<'w, M35OverlayState>,
    locale: ResMut<'w, ActiveUiLocale>,
    cinema: ResMut<'w, CinemaScopeState>,
    anatomy_hud: ResMut<'w, anatomy_hud::SongAnatomyHudState>,
    living_tags: ResMut<'w, LivingActivityTagsState>,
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

    if cap.in_flight.is_some() || cap.finished || !cap.scene_ready || cap.waiting_for_view() {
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
    if frame == 0
        && (director.kind.at_counter()
            || matches!(
                director.kind,
                ShowcaseKind::WestLakePassage
                    | ShowcaseKind::WestLakeResident
                    | ShowcaseKind::LongExplorationOdyssey
                    | ShowcaseKind::HorizonOdyssey
                    | ShowcaseKind::LivingDayEcosystem
            ))
    {
        cap.start_review_view();
    }
    let mut step = director.evaluate(frame, sim);
    if let Some(loc) = director.locale_override {
        ui_aux.locale.0 = loc;
    }
    if let Some(cin) = &director.cinema_override {
        *ui_aux.cinema = cin.clone();
    } else if !cfg.cinematic_start {
        *ui_aux.cinema = CinemaScopeState::default();
    }
    if cfg.show_hud {
        ui_aux.cinema.hud_clean = false;
    }
    // Opt-in presentation rehearsal. The director's intent and the
    // simulation are untouched. This does not test physical hardware.
    if cfg.review_controls {
        let seconds = frame / cap.fps.max(1);
        ui_aux.bar.guide = seconds < 2 || seconds == 4;
        ui_aux.bar.pad = (2..11).contains(&seconds);
        ui_aux.bar.pouch_held = seconds == 2;
        ui_aux.bar.shoulder_mod = if seconds == 3 { 2 } else { 0 };
        ui_aux.locale.0 = if (4..11).contains(&seconds) {
            jianghu_core::UiLocale::En
        } else {
            jianghu_core::UiLocale::Bilingual
        };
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
    if !director.kind.at_counter() {
        sim.set_solar_clock(step.day_number, step.time_of_day);
    }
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
            world_map.pinned_landmark = world_map::regional_landmark_region(msel);
        }
        if let Some((tf_u8, show_q, q_sel)) = director.world_map_extras {
            world_map.tier_filter = world_map::CoverageTierFilter::from_u8(tf_u8);
            world_map.show_quests = show_q;
            world_map.selected_quest = q_sel;
        }
    } else {
        world_map.open = false;
    }
    if let Some(pin_opt) = director.pinned_horizon_override {
        world_map.pinned_landmark = pin_opt;
    }
    if step.intent.pin_horizon_landmark.is_none()
        && sim.horizon_nav.active_target != world_map.pinned_landmark
    {
        step.intent.pin_horizon_landmark = Some(world_map.pinned_landmark);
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
        sim.player.elevation_mm = if let Some(idx) = sim.outer_bosses_crypts.active_crypt_idx {
            sim.outer_bosses_crypts
                .crypts
                .get(usize::from(idx))
                .map_or(jianghu_world::TOMB_FLOOR_Y_MM, |c| c.floor_elev_mm)
        } else if sim.active_tomb.active_inside {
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
    ui_aux.living_tags.showcase_active = director.kind == ShowcaseKind::LivingDayEcosystem;
    rig.focus_override = step.camera_focus_override.map(Vec2::from_array);
    rig.archviz_pose = step.archviz_pose;
    rig.horizon_chase_active = director.horizon_chase_override;
    *cam_mode = if step.archviz_pose.is_some() || director.horizon_chase_override {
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
    let substeps = director.exact_substeps_override.map_or_else(
        || (60 / cap.fps).max(1) * speed_mult,
        |n| u32::from(n.max(1)),
    );
    let max_disp_mm = director.max_frame_disp_mm_override;
    let start_pos_mm = (sim.player.x_mm, sim.player.z_mm);
    let mut prev_tick_pos_mm = start_pos_mm;
    for sub in 0..substeps {
        if sub > 0
            && let Some(cap_mm) = max_disp_mm
            && showcase::would_exceed_frame_disp_cap(
                start_pos_mm,
                (sim.player.x_mm, sim.player.z_mm),
                prev_tick_pos_mm,
                cap_mm,
            )
        {
            break;
        }
        prev_tick_pos_mm = (sim.player.x_mm, sim.player.z_mm);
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
            sub_intent = sub_intent.held_only();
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
        cap.audio.record_acoustics(tick, sim);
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
        cap.audio.record_sku_fx(tick, sim);
    }
    if matches!(
        director.kind,
        ShowcaseKind::QingheReview | ShowcaseKind::QingheReturn
    ) && let Some(lens) = confectionery::lens::counter_pose(sim)
    {
        rig.archviz_pose = Some(lens);
        ui_aux.cinema.dof_focal_override =
            Some(Vec3::from_array(lens.eye_pos).distance(Vec3::from_array(lens.look_target)));
    }
    dt_step.seconds = substeps as f32 / 60.0;
    dt_step.move_requested =
        (i32::from(step.intent.move_x).abs() + i32::from(step.intent.move_z).abs()) > 400;
    if let Some(name) = step.keyframe_name {
        cap.pending_keyframe = Some((name, frame));
    }
}

#[derive(bevy::ecs::system::SystemParam)]
struct LiveAuxParams<'w, 's> {
    input: Local<'s, live_input::InputBuffer>,
    preview: Option<ResMut<'w, spec_playback::SpecPlaybackState>>,
    feedback: ResMut<'w, hud::Feedback>,
    conversation: Local<'s, confectionery::lens::Conversation>,
    dbg_state: ResMut<'w, HudDebugState>,
    m35_overlay: ResMut<'w, M35OverlayState>,
    cam_mode: ResMut<'w, CameraMode>,
    cinema: ResMut<'w, CinemaScopeState>,
    dt_step: ResMut<'w, FrameSimDelta>,
    fps_res: ResMut<'w, PerfCounter>,
    cross: ResMut<'w, QuickBar>,
    locale: ResMut<'w, ActiveUiLocale>,
    anatomy_hud: ResMut<'w, anatomy_hud::SongAnatomyHudState>,
    active_art_style: Option<ResMut<'w, guoman_style::ActiveArtStyle>>,
    story_overlay: Option<Res<'w, guoman_story_ui::StoryOverlayState>>,
    options_state: Option<Res<'w, options_menu::UserOptionsState>>,
    world_map: Option<Res<'w, WorldMapState>>,
    last_pushed_horizon_pin: Local<'s, Option<Option<jianghu_world::WorldRegionId>>>,
    view_mode_btn_q: Query<
        'w,
        's,
        (
            &'static ComputedNode,
            &'static UiGlobalTransform,
            &'static InheritedVisibility,
        ),
        With<hud::HudViewModeBtn>,
    >,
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
    cam_q: Query<(&Camera, &GlobalTransform), PlayCamera>,
    mut rig: ResMut<CameraRig>,
    mut tod: ResMut<TimeOfDay>,
    mut drawer: ResMut<CharacterDrawerState>,
    mut pending_ui: ResMut<PendingUiIntent>,
    mut sim_res: ResMut<SimRes>,
    mut aux: LiveAuxParams,
) {
    use live_input::Context;
    let focused = window_q.single().is_ok_and(|win| win.focused);
    let pad = gamepads.iter().next();
    let plain = live_input::unmodified(&keys);
    let options_modal = aux
        .options_state
        .as_deref()
        .is_some_and(options_menu::UserOptionsState::is_modal_blocking);
    let story_modal = aux
        .story_overlay
        .as_deref()
        .is_some_and(guoman_story_ui::StoryOverlayState::is_modal_blocking);
    let was_open = drawer.open;
    if focused && !pending_ui.map_open && !options_modal && !story_modal {
        if plain && keys.just_pressed(KeyCode::KeyC)
            || pad.is_some_and(|gp| gp.just_pressed(GamepadButton::Start))
        {
            drawer.open = !drawer.open;
        } else if keys.just_pressed(KeyCode::Escape)
            || pad.is_some_and(|gp| gp.just_pressed(GamepadButton::East))
        {
            drawer.open = false;
        }
    }
    let context = if options_modal || story_modal {
        Context::Blocked
    } else {
        Context::resolve(focused, pending_ui.map_open, was_open, drawer.open)
    };
    let ui_modal = context != Context::Play;
    aux.cross.observe(pad, &keys, &mouse, !ui_modal);
    if context == Context::Drawer {
        if let Some(gp) = pad {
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
                    DrawerTab::Stash => pending_ui.salvage_focused_stash = true,
                    DrawerTab::Equipped => {
                        pending_ui.reforge_slot = u8::try_from(drawer.selected_slot).ok()
                    }
                    _ => {}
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
        if keys.just_pressed(KeyCode::Tab) {
            drawer.tab = drawer.tab.next_visual();
            drawer.focused_row = 0;
        }
    }
    if keys.just_pressed(KeyCode::F3) {
        aux.dbg_state.visible = !aux.dbg_state.visible;
    }
    if live_input::unmodified_no_shift(&keys) && keys.just_pressed(KeyCode::F12) {
        aux.anatomy_hud.open = !aux.anatomy_hud.open;
        aux.anatomy_hud.showcase_force = false;
    }
    if !ui_modal && aux.anatomy_hud.open {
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
    if focused
        && live_input::ctrl_only(&keys)
        && !options_modal
        && !story_modal
        && keys.just_pressed(KeyCode::F8)
        && let Some(ref mut style_res) = aux.active_art_style
    {
        let next_style = style_res.toggle();
        let msg = match aux.locale.0 {
            jianghu_core::UiLocale::En => {
                format!("Art Style · {}", next_style.label(aux.locale.0))
            }
            jianghu_core::UiLocale::Bilingual => {
                format!("画风切换 · {}", next_style.label(aux.locale.0))
            }
            jianghu_core::UiLocale::Zh => {
                format!("画风已切换 · {}", next_style.label(aux.locale.0))
            }
        };
        aux.feedback.post((msg, false));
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
    let mut consumed_hud_click = false;
    let alt_held = keys.pressed(KeyCode::AltLeft) || keys.pressed(KeyCode::AltRight);
    let toggle_horizon_chase = keys.just_pressed(KeyCode::F10) && alt_held;
    let mut toggle_view_mode = keys.just_pressed(KeyCode::F10) && !alt_held;
    if toggle_horizon_chase {
        rig.counter_view.dismiss();
        rig.archviz_pose = None;
        rig.horizon_chase_active = !rig.horizon_chase_active;
        if rig.horizon_chase_active {
            let base = rig.aim_world_dir.normalize_or(Vec2::Y);
            let seeded_3d = Quat::from_rotation_y(rig.orbit_rad) * Vec3::new(base.x, 0.0, base.y);
            rig.chase_heading_xz = Vec2::new(seeded_3d.x, seeded_3d.z).normalize_or(Vec2::Y);
        }
        *aux.cam_mode = if rig.horizon_chase_active {
            CameraMode::ArchVizPerspective
        } else {
            CameraMode::IsometricOrtho
        };
        aux.m35_overlay.archviz_mode = false;
    }
    if !ui_modal
        && !aux.cinema.hud_clean
        && !aux.anatomy_hud.open
        && sim_res.0.counter.phase == jianghu_sim::sim::confection::Sale::Ready
        && mouse.just_pressed(MouseButton::Left)
        && let Ok(win) = window_q.single()
        && let Some(c) = win.cursor_position()
    {
        let pc = c * win.scale_factor();
        for (node, tf, visible) in &aux.view_mode_btn_q {
            if visible.get() && node.contains_point(*tf, pc) {
                toggle_view_mode = true;
                consumed_hud_click = true;
                break;
            }
        }
    }
    if toggle_view_mode {
        rig.counter_view.dismiss();
        rig.horizon_chase_active = false;
        *aux.cam_mode = aux.cam_mode.toggle();
        rig.archviz_pose = None;
        // Coordinated M97/M104A Dual-Mode preset honoring `UserOptions::archviz_card_policy`:
        // - Default `AutoInArchViz`: clean ISO gameplay cutaway, ArchViz inspection card in Dev view.
        // - `AlwaysOn` / `Hidden`: strictly persists user policy across mode switches!
        let next_view = options_menu::camera_to_view_mode(*aux.cam_mode);
        let card_policy = aux
            .options_state
            .as_deref()
            .map_or(jianghu_core::ArchVizCardPolicy::AutoInArchViz, |s| {
                s.options.archviz_card_policy
            });
        aux.m35_overlay.archviz_mode = card_policy.should_show_card(next_view);
    }
    if aux.cam_mode.is_archviz() && !ui_modal {
        let dt_cam = time.delta_secs().min(0.05);
        if keys.pressed(KeyCode::PageUp) {
            rig.archviz_eye_offset_y = (rig.archviz_eye_offset_y + dt_cam * 6.5).clamp(-0.8, 32.0);
        }
        if keys.pressed(KeyCode::PageDown) {
            rig.archviz_eye_offset_y = (rig.archviz_eye_offset_y - dt_cam * 6.5).clamp(-0.8, 32.0);
        }
        if keys.pressed(KeyCode::ArrowUp) {
            rig.archviz_pitch_deg = (rig.archviz_pitch_deg + dt_cam * 38.0).clamp(-42.0, 32.0);
        }
        if keys.pressed(KeyCode::ArrowDown) {
            rig.archviz_pitch_deg = (rig.archviz_pitch_deg - dt_cam * 38.0).clamp(-42.0, 32.0);
        }
        if keys.just_pressed(KeyCode::Home) {
            let (eye_mm, fov_deg) = aux.options_state.as_deref().map_or(
                (0, jianghu_core::ARCHVIZ_FOV_DEFAULT_DEG),
                |s| {
                    (
                        s.options.archviz_eye_preset.eye_offset_mm(),
                        s.options.archviz_fov_deg,
                    )
                },
            );
            rig.archviz_eye_offset_y = eye_mm as f32 * 0.001;
            rig.archviz_pitch_deg = 0.0;
            rig.archviz_fov_deg = f32::from(fov_deg);
        }
    }
    if keys.just_pressed(KeyCode::F11) {
        aux.locale.0 = aux.locale.0.next();
    }
    if !ui_modal && plain && keys.just_pressed(KeyCode::Tab) {
        rig.lock_on_active = !rig.lock_on_active;
    }
    let sim = &mut sim_res.0;
    let dt = time.delta_secs().min(0.05);
    if time.delta_secs() > 0.0001 {
        aux.fps_res.fps = aux.fps_res.fps * 0.90 + (1.0 / time.delta_secs()) * 0.10;
    }
    if !ui_modal {
        for ev in wheel.read() {
            aux.cross.pad = false;
            rig.counter_view.dismiss();
            if aux.cam_mode.is_archviz() {
                rig.archviz_fov_deg = (rig.archviz_fov_deg - ev.y * 2.5).clamp(28.0, 72.0);
            } else {
                rig.target_zoom = (rig.target_zoom - ev.y * 0.12).clamp(0.55, 3.8);
            }
        }
        let can_orbit = plain && !aux.anatomy_hud.open;
        if can_orbit && keys.just_pressed(KeyCode::BracketLeft) {
            rig.counter_view.dismiss();
            rig.target_orbit_rad -= std::f32::consts::FRAC_PI_4;
        }
        if can_orbit && keys.just_pressed(KeyCode::BracketRight) {
            rig.counter_view.dismiss();
            rig.target_orbit_rad += std::f32::consts::FRAC_PI_4;
        }
    } else {
        wheel.clear();
    }
    if !ui_modal && plain && keys.just_pressed(KeyCode::KeyT) {
        tod.target_phase = if tod.target_phase < 0.25 {
            0.55
        } else if tod.target_phase < 0.75 {
            0.92
        } else {
            0.0
        };
    }
    tod.phase += (tod.target_phase - tod.phase) * (dt * 2.8).min(1.0);

    // Build screen-relative planar basis from active over-shoulder horizon chase or isometric orbit
    let forward = if rig.horizon_chase_active && aux.cam_mode.is_archviz() {
        rig.chase_heading_xz.normalize_or(Vec2::NEG_Y)
    } else {
        let offset = Quat::from_rotation_y(rig.counter_view.bearing(rig.orbit_rad)) * CAMERA_OFFSET;
        Vec2::new(-offset.x, -offset.z).normalize_or_zero()
    };
    let right = Vec2::new(-forward.y, forward.x);

    let mut raw_move = Vec2::ZERO;
    if !ui_modal {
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

    let live_horizon_chase = rig.horizon_chase_active && aux.cam_mode.is_archviz();
    let mut aim = if live_horizon_chase {
        resolve_horizon_chase_live_aim(raw_move, forward, rig.aim_world_dir, rig.orbit_rad).0
    } else {
        rig.aim_world_dir
    };
    if !ui_modal
        && !live_horizon_chase
        && let (Ok(win), Ok((cam, cam_tf))) = (window_q.single(), cam_q.single())
        && let Some(cursor) = win.cursor_position()
        && let Ok(ray) = cam.viewport_to_world(cam_tf, cursor)
        && let Some(hit_dir) = resolve_cursor_ground_aim(
            ray.origin,
            ray.direction.as_vec3(),
            Vec2::new(m(sim.player.x_mm), m(sim.player.z_mm)),
            m(sim.player.elevation_mm),
        )
    {
        aim = hit_dir;
    }

    let ui_act = std::mem::take(&mut *pending_ui);
    if context == Context::Drawer && ui_act.cycle_locale {
        aux.locale.0 = aux.locale.0.next();
    }
    let mut sample = live_input::keyboard(
        &keys,
        context,
        &mut drawer,
        ui_act,
        aux.anatomy_hud.open,
        &sim.hero_build.stash_gear,
    );
    let intent = &mut sample.intent;
    sample.trigger_pressed = mouse.just_pressed(MouseButton::Left)
        || pad.is_some_and(|gp| gp.just_pressed(GamepadButton::RightTrigger2));
    sample.guard_pressed = mouse.just_pressed(MouseButton::Right)
        || pad.is_some_and(|gp| gp.just_pressed(GamepadButton::LeftTrigger2));
    // Read physical holds through the closing frame, so a button held over the UI
    // cannot start a cast on the first frame back in play.
    intent.trigger_held = mouse.pressed(MouseButton::Left)
        || pad.is_some_and(|gp| {
            gp.get(GamepadButton::RightTrigger2).unwrap_or_default() > 0.25
                || gp.pressed(GamepadButton::RightTrigger2)
        });
    let lt_held = pad.is_some_and(|gp| {
        gp.get(GamepadButton::LeftTrigger2).unwrap_or_default() > 0.25
            || gp.pressed(GamepadButton::LeftTrigger2)
    });
    intent.guard_held = mouse.pressed(MouseButton::Right) || lt_held;

    // Presses go through the same fixed-step buffer as keyboard actions.
    let play_pad = if ui_modal { None } else { pad };
    aux.input
        .deck_buttons(play_pad, &mut aux.cross, intent, lt_held);
    if let Some(gp) = play_pad {
        intent.interact_pressed |= gp.just_pressed(GamepadButton::Select);
        if [
            GamepadButton::DPadRight,
            GamepadButton::DPadUp,
            GamepadButton::DPadLeft,
            GamepadButton::DPadDown,
        ]
        .into_iter()
        .any(|b| gp.just_pressed(b))
        {
            aux.cross.show_tools_until = sim.tick.saturating_add(120);
        }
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
        let pouch_mod = aux.cross.pouch_held;

        if gp.just_pressed(GamepadButton::DPadUp) {
            let skill = aux.cross.offered_skill();
            aux.cross.active_menpai_slot = skill as u8;
            intent.cast_menpai_skill = Some(skill as u8);
        }
        if gp.just_pressed(GamepadButton::DPadRight) {
            intent.cycle_weapon = true;
        }
        if gp.just_pressed(GamepadButton::DPadLeft) {
            intent.cycle_meridian = true;
        }
        if gp.just_pressed(GamepadButton::DPadDown) {
            if pouch_mod {
                // Labels and actions both come from the selected recipe.
                let rec = aux.cross.recipe();
                if sim.hero_build.pantry.can_cook(rec) {
                    intent.cook_recipe = Some(rec as u8);
                }
            } else {
                aux.cross.active_recipe_slot = aux.cross.offered_recipe() as u8;
            }
        }

        if gp.just_pressed(GamepadButton::South) {
            intent.jump_pressed = true;
        }
        if gp.just_pressed(GamepadButton::LeftThumb) {
            intent.dash_pressed = true;
        }
        if gp.just_pressed(GamepadButton::RightThumb) {
            rig.lock_on_active = !rig.lock_on_active;
        }
    }

    if !ui_modal && rig.lock_on_active {
        if let Some((tx, tz, _)) = sim.nearest_combat_target_mm(22_000) {
            let delta = Vec2::new(m(tx - sim.player.x_mm), m(tz - sim.player.z_mm));
            if delta.length_squared() > 0.04 {
                aim = delta.normalize();
            }
        } else {
            rig.lock_on_active = false;
        }
    }
    // The HUD owns prompt source and target-lock feedback.
    aux.m35_overlay.controller_badge = None;

    if raw_move.length_squared() > 1.0 {
        raw_move = raw_move.normalize();
    }
    if live_horizon_chase {
        rig.aim_world_dir =
            resolve_horizon_chase_live_aim(raw_move, forward, rig.aim_world_dir, rig.orbit_rad).1;
    } else {
        rig.aim_world_dir = aim;
    }
    if !ui_modal {
        intent.move_x = (raw_move.x * 1000.0) as i16;
        intent.move_z = (raw_move.y * 1000.0) as i16;
        intent.aim_x = (aim.x * 1000.0) as i16;
        intent.aim_z = (aim.y * 1000.0) as i16;
    }
    let pinned_horizon = aux.world_map.as_deref().and_then(|m| m.pinned_landmark);
    if pinned_horizon != sim.horizon_nav.active_target
        && *aux.last_pushed_horizon_pin != Some(pinned_horizon)
    {
        intent.pin_horizon_landmark = Some(pinned_horizon);
        *aux.last_pushed_horizon_pin = Some(pinned_horizon);
    }
    if !ui_modal
        && plain
        && keys.just_pressed(KeyCode::KeyH)
        && (pinned_horizon.is_some() || sim.horizon_nav.active_target.is_some())
    {
        intent.toggle_horizon_pathfollow = true;
    }
    if !aux.input.sample(sample, context, consumed_hud_click) {
        sim.push_log("【输入繁忙】本次操作未执行", [0.98, 0.44, 0.34]);
    }

    // A zero-tick press already belongs to this location. Release an old
    // preview before the seller chooses a lens, including the first frame.
    if let Some(preview) = aux.preview.as_deref_mut() {
        preview.reserve_live_frame(
            sim,
            aux.input.has_route_request(),
            &mut rig,
            &mut aux.anatomy_hud,
        );
    }

    // Cap backlog at 50 ms, including stalls. Never spin to repay an arbitrarily long pause.
    rig.tick_units += time.delta().as_nanos().min(50_000_000) as u64 * 60;
    let mut ran = 0u32;
    while rig.tick_units >= 1_000_000_000 {
        aux.input.step(sim, &cfg.repo_root);
        if let Some(reply) = aux.input.reply.take() {
            aux.feedback.post(reply);
        }
        rig.tick_units -= 1_000_000_000;
        ran += 1;
    }
    if ran > 0 {
        *aux.last_pushed_horizon_pin = None;
    }
    aux.dt_step.seconds = ran as f32 / 60.0;
    aux.dt_step.move_requested = raw_move.length_squared() > 0.16;
    let shot = if ui_modal {
        None
    } else {
        confectionery::lens::counter_pose(sim)
    };
    aux.conversation.update(
        &mut rig.archviz_pose,
        &mut aux.cam_mode,
        &mut aux.cinema,
        shot,
        toggle_view_mode,
    );
}

#[allow(clippy::too_many_arguments)]
fn play_live_audio_queue(
    mut commands: Commands,
    mut sim_res: ResMut<SimRes>,
    tod: Res<TimeOfDay>,
    bank: Option<ResMut<LiveAudioBank>>,
    sources: Option<ResMut<Assets<AudioSource>>>,
    mut sku_cursor: Option<ResMut<sku_anim_sfx::LiveSkuAudioCursor>>,
    bgm_q: Query<Entity, With<BgmTrackPlayer>>,
    boat_lap_q: Query<Entity, With<audio_synth::BoatWaterLapAmbiencePlayer>>,
) {
    let sim = &mut sim_res.0;
    let drained: Vec<_> = sim.audio_queue.drain(..).collect();
    let desired_theme = ZoneTheme::pick_for_region(
        sim.active_region,
        m(sim.player.x_mm),
        m(sim.player.z_mm),
        tod.phase,
        sim.player.combo_timer > 0,
    );
    if let Some(mut bank) = bank {
        if let Some(mut sources) = sources {
            bank.poll_deferred_assets(&mut sources, 8);
        }
        audio_synth::sync_live_boat_water_lap(&mut commands, sim, &mut bank, &boat_lap_q);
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
        if let Some(ref mut sc) = sku_cursor {
            bank.dispatch_live_sku_fx(&mut commands, sim, sc);
        }
    }
}

type PlayCamera = (With<Camera3d>, With<IsDefaultUiCamera>);

/// Chase-camera exponential damping rate `k` (`1/s`) for frame-rate-independent `1 - exp(-k * dt)`.
pub const CAMERA_DAMP_RATE: f32 = 8.5;
/// Subtle horizontal camera dead-zone radius (`0.42 m`, `~1.9%` of 22 m ortho view height, `< 15%`)
/// suppressing micro-jiggle while preserving responsive locomotion tracking.
pub const CAMERA_DEAD_ZONE_RADIUS_M: f32 = 0.42;
/// ArchViz perspective near clip (`0.15 m`) and far clip (`4_500 m`) keeping depth ratio
/// `far / near = 30_000:1 <= 40_000:1` (`ADV-06`).
pub const ARCHVIZ_PERSP_NEAR_M: f32 = 0.15;
pub const ARCHVIZ_PERSP_FAR_M: f32 = 4_500.0;

/// Over-Shoulder Horizon Chase Perspective depth & framing constants (`B3` / `ADV-06`):
/// `near = 0.20 m`, `far = 6_000.0 m` (`far / near = 30_000:1 <= 40_000:1`),
/// `eye = focus - fwd * 4.8 m + up * 2.35 m`, `+3°` skyline pitch, `5_800 m` atmospheric haze.
pub const HORIZON_CHASE_NEAR_M: f32 = 0.20;
pub const HORIZON_CHASE_FAR_M: f32 = 6_000.0;
pub const HORIZON_CHASE_FOG_START_M: f32 = 420.0;
pub const HORIZON_CHASE_FOG_END_M: f32 = 5_800.0;
pub const HORIZON_CHASE_BACK_M: f32 = 4.8;
pub const HORIZON_CHASE_UP_M: f32 = 2.35;
pub const HORIZON_CHASE_SHOULDER_RIGHT_M: f32 = 0.36;
pub const HORIZON_CHASE_PITCH_DEG: f32 = 3.0;
pub const HORIZON_CHASE_FOV_DEG: f32 = 52.0;
/// Wave-11 (`P1.2`): Wider indoor Horizon Chase FOV (`58°`) blended smoothly with `indoor_blend`.
pub const HORIZON_CHASE_INDOOR_FOV_DEG: f32 = 58.0;
/// Wave-6b (`V2`/`V3`) + Wave-11 (`P1.2`): Smooth indoor boom targets (`2.35 m`), room interior
/// clamp margins, and outdoor spring-arm minimum pull-in distance (`0` hard cuts).
pub const HORIZON_CHASE_INDOOR_BACK_M: f32 = 2.35;
pub const HORIZON_CHASE_INDOOR_UP_M: f32 = 1.12;
pub const HORIZON_CHASE_INDOOR_PITCH_DEG: f32 = -5.5;
pub const HORIZON_CHASE_INDOOR_ROOM_INSET_M: f32 = 0.55;
pub const HORIZON_CHASE_INDOOR_MAX_CEIL_OFFSET_M: f32 = 2.45;
pub const HORIZON_CHASE_MIN_ARM_M: f32 = 1.75;
/// Wave-11 (`P1.2`): Wider Song roof eave margin (`1.50 m`, synced with W11-2 upturned eaves)
/// and indoor minimum horizontal pullback (`1.35 m`) preventing doorway-wall shoulder pin.
pub const HORIZON_CHASE_EAVE_MARGIN_M: f32 = 1.50;
pub const HORIZON_CHASE_INDOOR_MIN_HORIZ_M: f32 = 1.35;
pub const HORIZON_CHASE_INDOOR_MAX_DOWN_PITCH_DEG: f32 = 26.0;
/// Wave-11 (`RC-2.2`): Maximum active scene `PointLight`s kept lit near the active camera/hero.
pub const MAX_ACTIVE_POINT_LIGHTS: usize = 20;
const POINT_LIGHT_CULL_MAX_DIST_M: f32 = 58.0;

/// Wave-11 (`RC-2.2`): Restores a minimal zero-CoC `DepthOfField` slot onto the main camera in
/// `PreUpdate` whenever `strip_idle_dof_for_extract` stripped it on the previous frame so
/// `world_render::sync_m3_atmosphere_and_traffic` continues updating exposure/fog/DoF cleanly.
#[allow(clippy::type_complexity)]
fn restore_dof_slot_for_update(
    mut commands: Commands,
    cam_q: Query<
        Entity,
        (
            With<Camera3d>,
            With<IsDefaultUiCamera>,
            Without<DepthOfField>,
        ),
    >,
) {
    for cam_ent in &cam_q {
        commands.entity(cam_ent).insert(DepthOfField {
            mode: DepthOfFieldMode::Gaussian,
            focal_distance: 16.0,
            aperture_f_stops: 64.0,
            max_circle_of_confusion_diameter: 0.0,
            max_depth: 140.0,
            ..default()
        });
    }
}

/// Wave-11 (`RC-2.2`): Physically strips `DepthOfField` in `PostUpdate` (before `ExtractSchedule`)
/// whenever `max_circle_of_confusion_diameter <= 0.0` so idle gameplay pays ZERO full-screen DoF
/// GPU passes or auxiliary render targets, while preserving active CinemaScope bokeh!
#[allow(clippy::type_complexity)]
fn strip_idle_dof_for_extract(
    mut commands: Commands,
    cam_q: Query<(Entity, &DepthOfField), (With<Camera3d>, With<IsDefaultUiCamera>)>,
) {
    for (cam_ent, dof) in &cam_q {
        if dof.max_circle_of_confusion_diameter <= 0.0 {
            commands.entity(cam_ent).remove::<DepthOfField>();
        }
    }
}

/// Wave-11 (`RC-2.2`): Distance-culls active world `PointLight`s to the nearest `<= 20` within
/// `58 m` of the hero/camera (exempting `HeroRimLight` & layer-1 character preview studio lights),
/// restoring exact original intensities automatically when moving back into range.
#[allow(clippy::type_complexity)]
pub(crate) fn cull_distant_point_lights(
    sim_res: Res<SimRes>,
    cam_q: Query<&GlobalTransform, (With<Camera3d>, With<IsDefaultUiCamera>)>,
    mut lights_q: Query<
        (
            Entity,
            &GlobalTransform,
            &mut PointLight,
            Has<actors::HeroRimLight>,
            Option<&bevy::camera::visibility::RenderLayers>,
        ),
        Without<Camera3d>,
    >,
    mut saved_intensities: Local<rustc_hash::FxHashMap<Entity, f32>>,
) {
    let focus = cam_q.iter().next().map_or_else(
        || {
            Vec3::new(
                m(sim_res.0.player.x_mm),
                m(sim_res.0.player.elevation_mm) + 1.4,
                m(sim_res.0.player.z_mm),
            )
        },
        GlobalTransform::translation,
    );
    let max_dist_sq = POINT_LIGHT_CULL_MAX_DIST_M * POINT_LIGHT_CULL_MAX_DIST_M;

    // 1. Collect active world PointLights (skipping off-layer UI preview studio lights).
    let mut candidates: Vec<(bool, f32, u64, Entity, f32)> = Vec::with_capacity(64);
    for (ent, gtf, light, is_rim, layers) in &lights_q {
        if layers.is_some_and(|l| !l.intersects(&bevy::camera::visibility::RenderLayers::layer(0)))
        {
            continue;
        }
        let base_intensity = if light.intensity > 0.0 {
            if let Some(prev) = saved_intensities.get_mut(&ent) {
                *prev = light.intensity;
            }
            light.intensity
        } else if let Some(&saved) = saved_intensities.get(&ent) {
            saved
        } else {
            continue;
        };
        let dist_sq = gtf.translation().distance_squared(focus);
        candidates.push((is_rim, dist_sq, ent.to_bits(), ent, base_intensity));
    }

    // 2. Deterministic priority order: HeroRimLight first, then nearest squared distance.
    candidates.sort_by(|a, b| {
        b.0.cmp(&a.0)
            .then_with(|| a.1.total_cmp(&b.1))
            .then_with(|| a.2.cmp(&b.2))
    });

    // 3. Keep nearest `<= MAX_ACTIVE_POINT_LIGHTS` within range lit; zero & save the rest.
    let mut kept = 0usize;
    for (is_rim, dist_sq, _, ent, base_intensity) in candidates {
        let keep = is_rim || (kept < MAX_ACTIVE_POINT_LIGHTS && dist_sq <= max_dist_sq);
        if let Ok((_, _, mut light, _, _)) = lights_q.get_mut(ent) {
            if keep {
                kept += 1;
                if saved_intensities.remove(&ent).is_some() || light.intensity == 0.0 {
                    light.intensity = base_intensity;
                }
            } else {
                saved_intensities.insert(ent, base_intensity);
                if light.intensity != 0.0 {
                    light.intensity = 0.0;
                }
            }
        }
    }

    // Prune despawned entities periodically so the saved map stays bounded.
    if saved_intensities.len() > 256 {
        saved_intensities.retain(|&e, _| lights_q.contains(e));
    }
}

/// Computes the playable Over-Shoulder Horizon Chase camera `(eye, look_target, fov_deg)`
/// with smooth outdoor-to-indoor boom blending (`indoor_blend in 0..=1`), `zoom`, and
/// ray-aligned spring-arm pull factor `arm_pull_scale in 0.25..=1.0` (`V2`/`V3`).
#[inline]
pub fn eval_horizon_chase_pose_blended(
    focus: Vec3,
    forward_xz: Vec2,
    indoor_blend: f32,
    zoom: f32,
    arm_pull_scale: f32,
) -> (Vec3, Vec3, f32) {
    let dir2 = if forward_xz.length_squared() > 1e-4 {
        forward_xz.normalize()
    } else {
        Vec2::new(0.0, 1.0)
    };
    let t = indoor_blend.clamp(0.0, 1.0);
    let dist_scale = zoom.clamp(0.75, 1.45);
    let fwd = Vec3::new(dir2.x, 0.0, dir2.y);
    let right = Vec3::new(-dir2.y, 0.0, dir2.x);
    let base_back_m =
        HORIZON_CHASE_BACK_M * dist_scale * (1.0 - t) + HORIZON_CHASE_INDOOR_BACK_M * t;
    let base_up_m = HORIZON_CHASE_UP_M + (HORIZON_CHASE_INDOOR_UP_M - HORIZON_CHASE_UP_M) * t;
    let base_shoulder_m = HORIZON_CHASE_SHOULDER_RIGHT_M * (1.0 - 0.35 * t);
    let pitch_deg =
        HORIZON_CHASE_PITCH_DEG + (HORIZON_CHASE_INDOOR_PITCH_DEG - HORIZON_CHASE_PITCH_DEG) * t;
    let pull = arm_pull_scale.clamp(0.25, 1.0);
    let eye = focus + (-fwd * base_back_m + right * base_shoulder_m + Vec3::Y * base_up_m) * pull;
    let pitch_rad = pitch_deg.to_radians();
    let look_dist = 48.0;
    let look = eye + fwd * (look_dist * pitch_rad.cos()) + Vec3::Y * (look_dist * pitch_rad.sin());
    let fov_deg =
        HORIZON_CHASE_FOV_DEG + (HORIZON_CHASE_INDOOR_FOV_DEG - HORIZON_CHASE_FOV_DEG) * t;
    (eye, look, fov_deg)
}

/// Computes the playable Over-Shoulder Horizon Chase camera `(eye, look_target, fov_deg)`
/// from damped hero `focus`, smoothed `forward_xz`, and `zoom` (`B3`).
#[inline]
pub fn eval_horizon_chase_pose(focus: Vec3, forward_xz: Vec2, zoom: f32) -> (Vec3, Vec3, f32) {
    eval_horizon_chase_pose_blended(focus, forward_xz, 0.0, zoom, 1.0)
}

/// Resolves the inset `(min_b, max_b)` interior AABB (in world meters) for the active M102
/// macro-city room or core-hub building containing the player, clamping the ceiling below
/// hanging lanterns (`floor_y + 2.45 m`) and inset `0.55 m` from interior walls (`V2`).
pub fn active_indoor_camera_bounds_m(
    scene: &jianghu_world::SettlementScene,
    player_x_mm: i32,
    player_z_mm: i32,
    player_elev_mm: i32,
    active_building: Option<u8>,
) -> Option<(Vec3, Vec3)> {
    let inset = HORIZON_CHASE_INDOOR_ROOM_INSET_M;
    let make_clamped = |min_x: f32,
                        max_x: f32,
                        min_z: f32,
                        max_z: f32,
                        floor_y: f32,
                        ceil_m: f32|
     -> (Vec3, Vec3) {
        let (x0, x1) = if min_x + inset <= max_x - inset {
            (min_x + inset, max_x - inset)
        } else {
            let mid = (min_x + max_x) * 0.5;
            (mid, mid)
        };
        let (z0, z1) = if min_z + inset <= max_z - inset {
            (min_z + inset, max_z - inset)
        } else {
            let mid = (min_z + max_z) * 0.5;
            (mid, mid)
        };
        let y0 = floor_y + 0.85;
        let y1 = (floor_y + HORIZON_CHASE_INDOOR_MAX_CEIL_OFFSET_M)
            .min(floor_y + ceil_m - 0.60)
            .max(y0);
        (Vec3::new(x0, y0, z0), Vec3::new(x1, y1, z1))
    };

    // 1. Check all 18 outer-region M102 cutaway rooms first (exact match, then doorway threshold)
    for tol in [0i32, 350i32] {
        for mi in &scene.macro_interiors {
            if player_x_mm < mi.footprint_min_x_mm - 500
                || player_x_mm > mi.footprint_max_x_mm + 500
                || player_z_mm < mi.footprint_min_z_mm - 500
                || player_z_mm > mi.footprint_max_z_mm + 500
            {
                continue;
            }
            for room in &mi.rooms {
                if player_x_mm >= room.min_x_mm - tol
                    && player_x_mm <= room.max_x_mm + tol
                    && player_z_mm >= room.min_z_mm - tol
                    && player_z_mm <= room.max_z_mm + tol
                {
                    return Some(make_clamped(
                        m(room.min_x_mm),
                        m(room.max_x_mm),
                        m(room.min_z_mm),
                        m(room.max_z_mm),
                        m(room.floor_y_mm),
                        m(room.ceiling_mm),
                    ));
                }
            }
        }
    }

    // 2. Fallback to Core Hub buildings (Qinghe, Suzhou, Bianjing, etc.), clamping strictly inside
    //    the active interior room (`upper_rooms` on 2F+ or `rooms` on 1F) when available so interior
    //    partition walls never occlude the Horizon Chase indoor boom.
    let b_opt = active_building
        .and_then(|bid| scene.buildings.iter().find(|b| b.id == bid))
        .or_else(|| scene.building_containing(player_x_mm, player_z_mm));
    if let Some(b) = b_opt {
        let floor_y = m(player_elev_mm);
        let ceil_m = m(b.wall_height_mm.max(3_200));
        if player_elev_mm >= 2_400 {
            for tol in [0i32, 350i32] {
                if let Some(ur) = scene.upper_rooms.iter().find(|r| {
                    r.building_id == b.id
                        && player_x_mm >= r.min_x - tol
                        && player_x_mm <= r.max_x + tol
                        && player_z_mm >= r.min_z - tol
                        && player_z_mm <= r.max_z + tol
                }) {
                    return Some(make_clamped(
                        m(ur.min_x),
                        m(ur.max_x),
                        m(ur.min_z),
                        m(ur.max_z),
                        floor_y,
                        ceil_m,
                    ));
                }
            }
        } else {
            for tol in [0i32, 350i32] {
                if let Some(r) = scene.rooms.iter().find(|r| {
                    r.building_id == b.id
                        && player_x_mm >= r.min_x - tol
                        && player_x_mm <= r.max_x + tol
                        && player_z_mm >= r.min_z - tol
                        && player_z_mm <= r.max_z + tol
                }) {
                    return Some(make_clamped(
                        m(r.min_x),
                        m(r.max_x),
                        m(r.min_z),
                        m(r.max_z),
                        floor_y,
                        ceil_m,
                    ));
                }
            }
        }
        return Some(make_clamped(
            m(b.min_x),
            m(b.max_x),
            m(b.min_z),
            m(b.max_z),
            floor_y,
            ceil_m,
        ));
    }
    None
}

/// Clamps an indoor Horizon Chase `eye` strictly inside the active room AABB `[min_b, max_b]`
/// and shifts laterally along the open interior axis whenever a wall compresses horizontal boom
/// distance `< 1.35 m`, lowering `eye.y` (`focus.y + 0.55..0.95 m`) and bounding downward pitch
/// (`<= 26°`) so doorway/wall clamping never aims `-75°` straight down onto the hero's scalp (`W7b`).
#[inline]
pub fn clamp_horizon_chase_eye_indoors(
    eye: Vec3,
    look: Vec3,
    focus: Vec3,
    min_b: Vec3,
    max_b: Vec3,
) -> (Vec3, Vec3) {
    let mut clamped_eye = eye.clamp(min_b, max_b);
    let wall_clamped = (clamped_eye - eye).length_squared() > 1e-4;

    // When clamping against a room wall compresses horizontal pullback `< 1.35 m`, shift laterally
    // toward the room's wider open interior side inside `[min_b, max_b]` for clean 3/4 framing.
    let horiz = Vec2::new(clamped_eye.x - focus.x, clamped_eye.z - focus.z);
    let mut horiz_dist = horiz.length();
    if horiz_dist < HORIZON_CHASE_INDOOR_MIN_HORIZ_M {
        let desired_r = HORIZON_CHASE_INDOOR_MIN_HORIZ_M + 0.12;
        let orig_back = Vec2::new(eye.x - focus.x, eye.z - focus.z);
        let pin_z = orig_back.y.abs() >= orig_back.x.abs();
        if pin_z {
            let need_x = (desired_r * desired_r - horiz.y * horiz.y).max(0.0).sqrt();
            let space_pos = (max_b.x - focus.x).max(0.0);
            let space_neg = (focus.x - min_b.x).max(0.0);
            let target_x = if space_pos >= space_neg {
                (focus.x + need_x).min(max_b.x)
            } else {
                (focus.x - need_x).max(min_b.x)
            };
            clamped_eye.x = target_x.clamp(min_b.x, max_b.x);
        } else {
            let need_z = (desired_r * desired_r - horiz.x * horiz.x).max(0.0).sqrt();
            let space_pos = (max_b.z - focus.z).max(0.0);
            let space_neg = (focus.z - min_b.z).max(0.0);
            let target_z = if space_pos >= space_neg {
                (focus.z + need_z).min(max_b.z)
            } else {
                (focus.z - need_z).max(min_b.z)
            };
            clamped_eye.z = target_z.clamp(min_b.z, max_b.z);
        }
        horiz_dist = Vec2::new(clamped_eye.x - focus.x, clamped_eye.z - focus.z).length();
    }

    // Keep indoor eye lower when close to hero (`focus.y + 0.55..0.95 m`) so we never tower over scalp.
    if wall_clamped || horiz_dist < HORIZON_CHASE_INDOOR_MIN_HORIZ_M + 0.45 {
        let t = ((horiz_dist - 0.55) / 1.25).clamp(0.0, 1.0);
        let max_above_focus = 0.55 + 0.40 * t;
        clamped_eye.y = clamped_eye
            .y
            .min(focus.y + max_above_focus)
            .clamp(min_b.y, max_b.y);
    }

    if (clamped_eye - eye).length_squared() <= 1e-4 {
        return (clamped_eye, look);
    }

    let orig_fwd_xz = Vec2::new(look.x - eye.x, look.z - eye.z).normalize_or_zero();
    let aim_target = focus + Vec3::Y * 0.42 + Vec3::new(orig_fwd_xz.x, 0.0, orig_fwd_xz.y) * 2.2;
    let raw_dir = (aim_target - clamped_eye).normalize_or((look - eye).normalize_or(Vec3::Z));
    let min_dir_y = -HORIZON_CHASE_INDOOR_MAX_DOWN_PITCH_DEG.to_radians().sin();
    let look_dir = if raw_dir.y < min_dir_y {
        let xz =
            Vec2::new(raw_dir.x, raw_dir.z).normalize_or(if orig_fwd_xz.length_squared() > 1e-4 {
                orig_fwd_xz
            } else {
                Vec2::Y
            });
        let cos_p = (1.0 - min_dir_y * min_dir_y).max(0.0).sqrt();
        Vec3::new(xz.x * cos_p, min_dir_y, xz.y * cos_p)
    } else {
        raw_dir
    };
    (clamped_eye, clamped_eye + look_dir * 12.0)
}

#[inline]
fn ray_aabb_enter_t(origin: Vec3, dir: Vec3, min_b: Vec3, max_b: Vec3, max_t: f32) -> Option<f32> {
    if origin.x >= min_b.x
        && origin.x <= max_b.x
        && origin.y >= min_b.y
        && origin.y <= max_b.y
        && origin.z >= min_b.z
        && origin.z <= max_b.z
    {
        return None;
    }
    let mut tmin = 0.0f32;
    let mut tmax = max_t;
    for (o, d, lo, hi) in [
        (origin.x, dir.x, min_b.x, max_b.x),
        (origin.y, dir.y, min_b.y, max_b.y),
        (origin.z, dir.z, min_b.z, max_b.z),
    ] {
        if d.abs() < 1e-6 {
            if o < lo || o > hi {
                return None;
            }
        } else {
            let inv = 1.0 / d;
            let mut t1 = (lo - o) * inv;
            let mut t2 = (hi - o) * inv;
            if t1 > t2 {
                std::mem::swap(&mut t1, &mut t2);
            }
            tmin = tmin.max(t1);
            tmax = tmax.min(t2);
            if tmin > tmax {
                return None;
            }
        }
    }
    (tmin > 0.0 && tmin < max_t).then_some(tmin)
}

#[inline]
fn ray_sphere_enter_t(
    origin: Vec3,
    dir: Vec3,
    center: Vec3,
    radius: f32,
    max_t: f32,
) -> Option<f32> {
    let oc = origin - center;
    let b = oc.dot(dir);
    let c = oc.length_squared() - radius * radius;
    let disc = b * b - c;
    if disc < 0.0 {
        return None;
    }
    let s = disc.sqrt();
    let t0 = -b - s;
    let t1 = -b + s;
    if t0 > 0.0 && t0 < max_t {
        Some(t0)
    } else if t0 <= 0.0 && t1 > 0.0 {
        // Ray starts inside or eye lands inside canopy sphere — pull in to minimum arm
        Some(0.0)
    } else {
        None
    }
}

/// Evaluates outdoor Horizon Chase spring-arm pull-in distance (`min_arm_m..=desired_len`) using a
/// 5-ray conical frustum whisker bundle (`center`, `±0.52 m` lat, `+0.38/-0.20 m` vert) against
/// `scene.buildings`, `scene.walls` (`h >= 1.5 m`), exterior `scene.macro_interiors`, `scene.stalls`,
/// street archways, `scene.trees`, `BambooClump` props, and Botaniq hero willows/bamboo (`V3`/`ODY-V11`).
///
/// Wave-11 (`P1.2`): Also computes a smooth lateral shoulder-slide offset (`-0.45..=+0.45 m`)
/// pushing away from a single-sided wall/bamboo/eave whisker hit toward the clearer side!
pub fn resolve_horizon_chase_spring_arm_and_slide(
    scene: &jianghu_world::SettlementScene,
    focus: Vec3,
    desired_eye: Vec3,
    min_arm_m: f32,
) -> (f32, f32) {
    let arm_vec = desired_eye - focus;
    let desired_len = arm_vec.length();
    if desired_len <= min_arm_m + 1e-4 {
        return (desired_len, 0.0);
    }
    let dir = arm_vec / desired_len;
    let right = dir.cross(Vec3::Y).normalize_or(Vec3::X);
    let up = right.cross(dir).normalize_or(Vec3::Y);

    // 5-ray frustum whisker bundle fanning from near-focus to camera plane (`ODY-V11`):
    // catches walls, eaves, willows & bamboo grazing the left/right/top/bottom 30% of the lens!
    let whisker_offsets = [
        Vec3::ZERO,
        right * 0.52,
        -right * 0.52,
        up * 0.38,
        -up * 0.20,
    ];
    let rays: [(Vec3, Vec3, f32); 5] = whisker_offsets.map(|off| {
        let orig = focus + off * 0.12;
        let end = desired_eye + off;
        let seg = end - orig;
        let len = seg.length().max(1e-4);
        (orig, seg / len, len)
    });

    let mut best_t = desired_len;
    let mut right_whisker_t = desired_len;
    let mut left_whisker_t = desired_len;
    let pad_xz = desired_len + 5.6;

    let test_aabb = |best_t: &mut f32,
                     right_t: &mut f32,
                     left_t: &mut f32,
                     min_b: Vec3,
                     max_b: Vec3,
                     clearance: f32| {
        for (ri, &(orig, rdir, rlen)) in rays.iter().enumerate() {
            let max_ray_t = rlen.min(desired_len + 0.85);
            if let Some(hit_t) = ray_aabb_enter_t(orig, rdir, min_b, max_b, max_ray_t) {
                let hit_pt = orig + rdir * hit_t;
                let proj_t = ((hit_pt - focus).dot(dir) - clearance).max(min_arm_m);
                *best_t = (*best_t).min(proj_t);
                if ri == 1 {
                    *right_t = (*right_t).min(proj_t);
                } else if ri == 2 {
                    *left_t = (*left_t).min(proj_t);
                }
            }
        }
    };
    let test_sphere = |best_t: &mut f32,
                       right_t: &mut f32,
                       left_t: &mut f32,
                       center: Vec3,
                       radius: f32,
                       clearance: f32| {
        for (ri, &(orig, rdir, rlen)) in rays.iter().enumerate() {
            let max_ray_t = rlen.min(desired_len + 0.85);
            if let Some(hit_t) = ray_sphere_enter_t(orig, rdir, center, radius, max_ray_t) {
                let hit_pt = orig + rdir * hit_t;
                let proj_t = ((hit_pt - focus).dot(dir) - clearance).max(min_arm_m);
                *best_t = (*best_t).min(proj_t);
                if ri == 1 {
                    *right_t = (*right_t).min(proj_t);
                } else if ri == 2 {
                    *left_t = (*left_t).min(proj_t);
                }
            }
        }
    };

    // 1. Core Hub building AABBs (`+1.50 m` Song eave margin)
    let eave = HORIZON_CHASE_EAVE_MARGIN_M;
    for b in &scene.buildings {
        let min_x = m(b.min_x) - eave;
        let max_x = m(b.max_x) + eave;
        let min_z = m(b.min_z) - eave;
        let max_z = m(b.max_z) + eave;
        if focus.x < min_x - pad_xz
            || focus.x > max_x + pad_xz
            || focus.z < min_z - pad_xz
            || focus.z > max_z + pad_xz
        {
            continue;
        }
        let base_y = m(scene.building_base_y_mm(b.id));
        let top_y = base_y + m(b.ridge_height_mm.max(b.wall_height_mm)) + eave;
        test_aabb(
            &mut best_t,
            &mut right_whisker_t,
            &mut left_whisker_t,
            Vec3::new(min_x, base_y, min_z),
            Vec3::new(max_x, top_y, max_z),
            0.18,
        );
    }

    // 1b. Courtyard, garden, fortress & masonry walls (`height >= 1.5 m`, `ODY-V11`)
    for w in &scene.walls {
        if w.height_mm < 1_500 {
            continue;
        }
        let min_x = m(w.min_x) - 0.30;
        let max_x = m(w.max_x) + 0.30;
        let min_z = m(w.min_z) - 0.30;
        let max_z = m(w.max_z) + 0.30;
        if focus.x < min_x - pad_xz
            || focus.x > max_x + pad_xz
            || focus.z < min_z - pad_xz
            || focus.z > max_z + pad_xz
        {
            continue;
        }
        let base_y = m(w.base_y_mm);
        let top_y = base_y + m(w.height_mm) + 0.25;
        test_aabb(
            &mut best_t,
            &mut right_whisker_t,
            &mut left_whisker_t,
            Vec3::new(min_x, base_y, min_z),
            Vec3::new(max_x, top_y, max_z),
            0.22,
        );
    }

    // 2. Outer macro-city building exterior shells (`+1.50 m` Song eave margin)
    for mi in &scene.macro_interiors {
        let min_x = m(mi.footprint_min_x_mm) - eave;
        let max_x = m(mi.footprint_max_x_mm) + eave;
        let min_z = m(mi.footprint_min_z_mm) - eave;
        let max_z = m(mi.footprint_max_z_mm) + eave;
        if focus.x < min_x - pad_xz
            || focus.x > max_x + pad_xz
            || focus.z < min_z - pad_xz
            || focus.z > max_z + pad_xz
        {
            continue;
        }
        let base_y = m(mi.base_elev_mm);
        test_aabb(
            &mut best_t,
            &mut right_whisker_t,
            &mut left_whisker_t,
            Vec3::new(min_x, base_y, min_z),
            Vec3::new(max_x, base_y + 6.5, max_z),
            0.18,
        );
    }

    // 2b. Market stall awnings (`scene.stalls`, overhead canvas canopies `base_y + 1.75..3.85 m`)
    for st in &scene.stalls {
        let min_x = m(st.x_mm - st.half_w_mm) - 0.50;
        let max_x = m(st.x_mm + st.half_w_mm) + 0.50;
        let min_z = m(st.z_mm - st.half_d_mm) - 0.50;
        let max_z = m(st.z_mm + st.half_d_mm) + 0.50;
        if focus.x < min_x - pad_xz
            || focus.x > max_x + pad_xz
            || focus.z < min_z - pad_xz
            || focus.z > max_z + pad_xz
        {
            continue;
        }
        let base_y = m(scene.ground_height_mm(st.x_mm, st.z_mm));
        test_aabb(
            &mut best_t,
            &mut right_whisker_t,
            &mut left_whisker_t,
            Vec3::new(min_x, base_y + 1.75, min_z),
            Vec3::new(max_x, base_y + 3.85, max_z),
            0.22,
        );
    }

    // 2c. Festive street archways (`glb_m47_lantern_arch`, incl. Hongqiao North `ARCH` `(-4.4, 10.8)`
    //     & South Arch `(-4.2, 20.6)`) overhead lintel/roof canopy AABBs (`y = base_y + 2.55..7.20 m`).
    let arch_north = jianghu_world::qinghe::layout::ARCH;
    for (ax, az, half_w, half_d) in [
        (m(arch_north.0), m(arch_north.1), 3.45f32, 1.35f32),
        (-4.2f32, 20.6f32, 3.45f32, 1.35f32),
        (0.0f32, 162.8f32, 3.45f32, 1.35f32),
        (111.0f32, 95.8f32, 3.95f32, 1.55f32),
    ] {
        if (ax - focus.x).abs() > pad_xz + half_w || (az - focus.z).abs() > pad_xz + half_d {
            continue;
        }
        let base_y = m(scene.ground_height_mm((ax * 1000.0) as i32, (az * 1000.0) as i32));
        test_aabb(
            &mut best_t,
            &mut right_whisker_t,
            &mut left_whisker_t,
            Vec3::new(ax - half_w, base_y + 2.55, az - half_d),
            Vec3::new(ax + half_w, base_y + 7.20, az + half_d),
            0.25,
        );
    }

    // 3. Roadside & village tree canopy spheres (plus lower drooping willow trunk/curtain sphere, `ODY-V11`)
    for tree in &scene.trees {
        let tx = m(tree.x_mm);
        let tz = m(tree.z_mm);
        if (tx - focus.x).abs() > pad_xz || (tz - focus.z).abs() > pad_xz {
            continue;
        }
        let sc = (tree.scale_bps as f32 * 0.0001).clamp(0.75, 1.55);
        let base_y = m(scene.ground_height_mm(tree.x_mm, tree.z_mm));
        test_sphere(
            &mut best_t,
            &mut right_whisker_t,
            &mut left_whisker_t,
            Vec3::new(tx, base_y + 3.4 * sc, tz),
            2.4 * sc,
            0.25,
        );
        test_sphere(
            &mut best_t,
            &mut right_whisker_t,
            &mut left_whisker_t,
            Vec3::new(tx, base_y + 2.3 * sc, tz),
            1.9 * sc,
            0.25,
        );
        if tree.kind == jianghu_world::TreeKind::Willow {
            test_sphere(
                &mut best_t,
                &mut right_whisker_t,
                &mut left_whisker_t,
                Vec3::new(tx, base_y + 1.45 * sc, tz),
                1.45 * sc,
                0.25,
            );
        }
    }

    // 3b. Dense `BambooClump` props (`scene.props`) that can occlude low horse-height lenses (`ODY-V11`)
    for prop in &scene.props {
        if prop.kind != jianghu_world::PropKind::BambooClump {
            continue;
        }
        let bx = m(prop.x_mm);
        let bz = m(prop.z_mm);
        if (bx - focus.x).abs() > pad_xz || (bz - focus.z).abs() > pad_xz {
            continue;
        }
        let base_y = m(scene.ground_height_mm(prop.x_mm, prop.z_mm));
        test_sphere(
            &mut best_t,
            &mut right_whisker_t,
            &mut left_whisker_t,
            Vec3::new(bx, base_y + 1.6, bz),
            1.35,
            0.25,
        );
        test_sphere(
            &mut best_t,
            &mut right_whisker_t,
            &mut left_whisker_t,
            Vec3::new(bx, base_y + 3.1, bz),
            1.45,
            0.25,
        );
    }

    // 3c. Surviving Qinghe Botaniq hero weeping willows & bamboo groves (`ODY-V11`)
    if focus.x.abs() <= 72.0 && focus.z.abs() <= 72.0 {
        for (bx, bz, sc, is_bamboo) in
            crate::botaniq_flora::qinghe_botaniq_camera_occluders(&scene.buildings)
        {
            if (bx - focus.x).abs() > pad_xz || (bz - focus.z).abs() > pad_xz {
                continue;
            }
            let base_y = m(scene.ground_height_mm((bx * 1000.0) as i32, (bz * 1000.0) as i32));
            if is_bamboo {
                for (cy_off, rad) in [
                    (1.6 * sc, 1.75 * sc),
                    (3.2 * sc, 1.95 * sc),
                    (4.6 * sc, 1.95 * sc),
                ] {
                    test_sphere(
                        &mut best_t,
                        &mut right_whisker_t,
                        &mut left_whisker_t,
                        Vec3::new(bx, base_y + cy_off, bz),
                        rad,
                        0.25,
                    );
                }
            } else {
                for (cy_off, rad) in [
                    (1.35 * sc, 1.45 * sc),
                    (2.2 * sc, 2.05 * sc),
                    (3.4 * sc, 2.45 * sc),
                ] {
                    test_sphere(
                        &mut best_t,
                        &mut right_whisker_t,
                        &mut left_whisker_t,
                        Vec3::new(bx, base_y + cy_off, bz),
                        rad,
                        0.25,
                    );
                }
            }
        }
    }

    // Smooth lateral shoulder slide (`-0.45..=+0.45 m`) away from asymmetric wall/bamboo graze.
    let asym = left_whisker_t - right_whisker_t;
    let lateral_slide = if asym.abs() > 0.30 {
        let sign = if asym > 0.0 { -1.0 } else { 1.0 }; // right blocked -> slide left (-right)
        let mag = ((asym.abs() - 0.30) / desired_len.max(1.0)).clamp(0.0, 1.0) * 0.45;
        sign * mag
    } else {
        0.0
    };
    (best_t.clamp(min_arm_m, desired_len), lateral_slide)
}

/// Evaluates the spring-arm pullback distance (`m`) from the 5-ray conical frustum whisker bundle.
pub fn resolve_horizon_chase_spring_arm_m(
    scene: &jianghu_world::SettlementScene,
    focus: Vec3,
    desired_eye: Vec3,
    min_arm_m: f32,
) -> f32 {
    resolve_horizon_chase_spring_arm_and_slide(scene, focus, desired_eye, min_arm_m).0
}

/// Intersects a cursor viewport ray with the hero's waist ground plane (`0.9 + player_elev_m`),
/// strictly rejecting upward/behind-camera intersections (`hit_t <= 0.0`) so sky cursors never
/// flip aim 180° backward.
#[inline]
pub fn resolve_cursor_ground_aim(
    ray_origin: Vec3,
    ray_dir: Vec3,
    player_pos_xz: Vec2,
    player_elev_m: f32,
) -> Option<Vec2> {
    if ray_dir.y.abs() <= 1e-4 {
        return None;
    }
    let plane_y = 0.9 + player_elev_m;
    let hit_t = (plane_y - ray_origin.y) / ray_dir.y;
    if hit_t <= 0.0 || !hit_t.is_finite() {
        return None;
    }
    let hit = ray_origin + ray_dir * hit_t;
    let delta = Vec2::new(hit.x - player_pos_xz.x, hit.z - player_pos_xz.y);
    (delta.length_squared() > 0.04).then(|| delta.normalize())
}

/// Resolves live Horizon Chase `(intent_aim_xz, next_aim_world_dir)` from WASD `raw_move`,
/// current chase `forward`, stored `current_aim_world`, and `orbit_rad`. When moving, stores the
/// un-orbited movement direction into `aim_world_dir` so `update_camera`'s `+orbit_rad` rotation
/// produces zero double-rotation or runaway spin; when idle, preserves `current_aim_world` so
/// `[` / `]` orbits cleanly around the hero.
#[inline]
pub fn resolve_horizon_chase_live_aim(
    raw_move: Vec2,
    forward: Vec2,
    current_aim_world: Vec2,
    orbit_rad: f32,
) -> (Vec2, Vec2) {
    if raw_move.length_squared() > 0.04 {
        let move_dir = raw_move.normalize();
        let unorbited_3d =
            Quat::from_rotation_y(-orbit_rad) * Vec3::new(move_dir.x, 0.0, move_dir.y);
        let unorbited = Vec2::new(unorbited_3d.x, unorbited_3d.z).normalize_or(move_dir);
        (move_dir, unorbited)
    } else {
        (forward.normalize_or(current_aim_world), current_aim_world)
    }
}

/// Computes exact frame-rate-independent exponential smoothing factor `1 - exp(-rate * dt)`.
/// Returns `0.0` when `dt_s <= 0.0` or `rate <= 0.0` so held-tick readbacks stay frozen.
#[inline]
pub fn exp_damp_alpha(rate: f32, dt_s: f32) -> f32 {
    if dt_s <= 0.0 || rate <= 0.0 {
        return 0.0;
    }
    (1.0 - (-rate * dt_s).exp()).clamp(0.0, 1.0)
}

/// Applies a subtle horizontal dead-zone around `current` on XZ: micro-offsets strictly within
/// `dead_zone_radius_m` do not pull the camera horizontally, while larger locomotion smoothly
/// tracks the dead-zone boundary (vertical elevation tracks directly).
#[inline]
pub fn apply_camera_dead_zone_xz(current: Vec3, target: Vec3, dead_zone_radius_m: f32) -> Vec3 {
    let dz = dead_zone_radius_m.max(0.0);
    let delta_xz = Vec2::new(target.x - current.x, target.z - current.z);
    let dist = delta_xz.length();
    if dist <= dz || dist <= 1e-6 {
        return Vec3::new(current.x, target.y, current.z);
    }
    let pulled = delta_xz * ((dist - dz) / dist);
    Vec3::new(current.x + pulled.x, target.y, current.z + pulled.y)
}

/// Steps chase-camera focus using frame-rate-independent exponential damping and an optional
/// horizontal dead-zone (`dead_zone_radius_m > 0.0`).
#[inline]
pub fn step_camera_focus_damped(
    current: Vec3,
    target: Vec3,
    rate: f32,
    dt_s: f32,
    dead_zone_radius_m: f32,
) -> Vec3 {
    let alpha = exp_damp_alpha(rate, dt_s);
    if alpha <= 0.0 {
        return current;
    }
    let effective_target = apply_camera_dead_zone_xz(current, target, dead_zone_radius_m);
    current.lerp(effective_target, alpha)
}

/// Evaluates quadratic (`trauma²`) smooth multi-frequency translation and subtle roll shake.
///
/// Exposed as a pure helper so `UserOptions` (`screen_shake_pct`, `reduce_motion`) can wire
/// directly into `update_camera` at a single call site.
#[inline]
pub fn eval_trauma_shake_offset(
    trauma: f32,
    time_s: f32,
    shake_scale_pct: u8,
    reduce_motion: bool,
) -> (Vec3, f32) {
    if reduce_motion || shake_scale_pct == 0 {
        return (Vec3::ZERO, 0.0);
    }
    let t_clamped = trauma.clamp(0.0, 1.0);
    let scale = f32::from(shake_scale_pct.min(100)) * 0.01;
    let intensity = t_clamped * t_clamped * scale;
    if intensity <= 1e-6 {
        return (Vec3::ZERO, 0.0);
    }
    // Smooth multi-frequency incommensurate sinusoid blend (organic camera trauma without snaps)
    let nx = 0.62 * (time_s * 17.3).sin() + 0.38 * (time_s * 29.7 + 1.13).cos();
    let ny = 0.58 * (time_s * 19.1 + 0.71).cos() + 0.42 * (time_s * 31.3 + 2.41).sin();
    let nz = 0.60 * (time_s * 15.7 + 1.87).sin() + 0.40 * (time_s * 26.9 + 0.47).cos();
    let nroll = 0.65 * (time_s * 13.9 + 0.53).sin() + 0.35 * (time_s * 23.1 + 2.09).cos();
    let max_pos_m = 0.52;
    let max_roll_rad = 0.022;
    let offset = Vec3::new(
        nx * max_pos_m * intensity,
        ny * max_pos_m * 0.45 * intensity,
        nz * max_pos_m * intensity,
    );
    let roll_rad = nroll * max_roll_rad * intensity;
    (offset, roll_rad)
}

#[test]
fn qinghe_readback_does_not_chase_the_player_or_consume_camera_input() {
    let mut world = World::new();
    let sim = jianghu_sim::SimWorld::new(42, 512, 96, &ContentRegistry::default());
    let p = &sim.player;
    let focus = Vec3::new(m(p.x_mm) - 1., 0.9 + m(p.elevation_mm), m(p.z_mm));
    let mut rig = CameraRig::new(focus);
    rig.target_orbit_rad = 0.8;
    world.insert_resource(rig);
    world.insert_resource(SimRes(sim));
    world.insert_resource(FrameSimDelta {
        seconds: 1. / 60.,
        move_requested: true,
    });
    world.init_resource::<CameraMode>();
    let pose = |w: &World| {
        let cam = w.resource::<CameraRig>();
        (cam.focus, cam.look_ahead_xz, cam.zoom, cam.orbit_rad)
    };
    let initial = pose(&world);
    world.run_system_cached(update_camera).unwrap();
    let in_motion = pose(&world);
    assert_ne!(initial.0, in_motion.0);
    assert_ne!(initial.1, in_motion.1);
    assert_ne!(initial.2, in_motion.2);
    assert_ne!(initial.3, in_motion.3);
    world.resource_mut::<FrameSimDelta>().seconds = 0.;
    for _ in 0..13 {
        world.run_system_cached(update_camera).unwrap();
        assert_eq!(pose(&world), in_motion);
    }
}

#[test]
fn adv04_camera_exponential_damping_is_framerate_invariant() {
    let start = Vec3::new(0.0, 1.0, 0.0);
    let target = Vec3::new(6.0, 2.5, -4.0);

    for dead_zone in [0.0, CAMERA_DEAD_ZONE_RADIUS_M] {
        let mut pos_60 = start;
        for _ in 0..5 {
            pos_60 =
                step_camera_focus_damped(pos_60, target, CAMERA_DAMP_RATE, 1.0 / 60.0, dead_zone);
        }
        let mut pos_120 = start;
        for _ in 0..10 {
            pos_120 =
                step_camera_focus_damped(pos_120, target, CAMERA_DAMP_RATE, 1.0 / 120.0, dead_zone);
        }
        let err = (pos_60 - pos_120).length();
        assert!(
            err < 1e-3,
            "10x(1/120s) must match 5x(1/60s) within 1e-3 m (dead_zone={dead_zone}, err={err:.6})"
        );
    }
    assert_eq!(exp_damp_alpha(CAMERA_DAMP_RATE, 0.0), 0.0);
}

#[test]
fn adv04_camera_dead_zone_suppresses_micro_jiggle_and_tracks_locomotion() {
    const {
        assert!(
            CAMERA_DEAD_ZONE_RADIUS_M / VIEW_HEIGHT < 0.15,
            "dead-zone must stay strictly below 15% of viewport height"
        );
    }
    let origin = Vec3::new(10.0, 1.0, -5.0);
    // Micro-jiggle inside dead-zone does not move horizontal focus
    let jitter_target = origin + Vec3::new(0.18, 0.0, -0.14);
    let after_jitter = step_camera_focus_damped(
        origin,
        jitter_target,
        CAMERA_DAMP_RATE,
        1.0 / 60.0,
        CAMERA_DEAD_ZONE_RADIUS_M,
    );
    assert!(
        (after_jitter.xz() - origin.xz()).length() < 1e-6,
        "micro-jiggle within dead-zone must not shift camera XZ"
    );

    // Sustained locomotion beyond dead-zone smoothly tracks target
    let walk_target = origin + Vec3::new(4.0, 0.0, 0.0);
    let mut pos = origin;
    for _ in 0..30 {
        pos = step_camera_focus_damped(
            pos,
            walk_target,
            CAMERA_DAMP_RATE,
            1.0 / 60.0,
            CAMERA_DEAD_ZONE_RADIUS_M,
        );
    }
    assert!(
        pos.x > origin.x + 3.0 && pos.x <= walk_target.x - CAMERA_DEAD_ZONE_RADIUS_M + 1e-3,
        "camera must smoothly track sustained locomotion to dead-zone rim (x={})",
        pos.x
    );
}

#[test]
fn adv04_trauma_squared_shake_scales_quadratically_and_honors_reduce_motion() {
    let sample_t = 0.73;
    let (light_off, light_roll) = eval_trauma_shake_offset(0.3, sample_t, 100, false);
    let (heavy_off, heavy_roll) = eval_trauma_shake_offset(0.8, sample_t, 100, false);
    assert!(
        heavy_off.length() > 1e-3,
        "heavy hit must produce visible shake"
    );
    assert!(
        heavy_roll.abs() > 1e-4,
        "heavy hit must produce subtle roll"
    );

    let pos_ratio = light_off.length() / heavy_off.length();
    let roll_ratio = light_roll.abs() / heavy_roll.abs();
    assert!(
        pos_ratio <= 0.15 && (pos_ratio - (0.09 / 0.64)).abs() < 1e-4,
        "light(0.3)^2 / heavy(0.8)^2 must equal 0.09/0.64 <= 0.15 (got {pos_ratio:.5})"
    );
    assert!(
        roll_ratio <= 0.15 && (roll_ratio - (0.09 / 0.64)).abs() < 1e-4,
        "roll trauma^2 ratio must equal 0.09/0.64 <= 0.15 (got {roll_ratio:.5})"
    );

    // Accessibility controls: reduce_motion or scale_pct=0 yield exact zero
    assert_eq!(
        eval_trauma_shake_offset(1.0, sample_t, 100, true),
        (Vec3::ZERO, 0.0)
    );
    assert_eq!(
        eval_trauma_shake_offset(1.0, sample_t, 0, false),
        (Vec3::ZERO, 0.0)
    );
    let (half_off, half_roll) = eval_trauma_shake_offset(0.8, sample_t, 50, false);
    assert!(((half_off.length() / heavy_off.length()) - 0.5).abs() < 1e-4);
    assert!(((half_roll / heavy_roll) - 0.5).abs() < 1e-4);
}

#[test]
fn adv06_archviz_perspective_depth_ratio_within_40000_limit() {
    const {
        assert!(ARCHVIZ_PERSP_NEAR_M >= 0.15);
    }
    let ratio = ARCHVIZ_PERSP_FAR_M / ARCHVIZ_PERSP_NEAR_M;
    assert!(
        ratio <= 40_000.0,
        "ArchViz perspective far/near ratio {ratio:.1} must stay <= 40000:1"
    );

    let mut world = World::new();
    let sim = jianghu_sim::SimWorld::new(42, 512, 96, &ContentRegistry::default());
    let p = &sim.player;
    let rig = CameraRig::new(Vec3::new(m(p.x_mm), 0.9 + m(p.elevation_mm), m(p.z_mm)));
    world.insert_resource(rig);
    world.insert_resource(SimRes(sim));
    world.insert_resource(FrameSimDelta {
        seconds: 1. / 60.,
        move_requested: false,
    });
    world.insert_resource(CameraMode::ArchVizPerspective);
    let cam_ent = world
        .spawn((
            Camera3d::default(),
            IsDefaultUiCamera,
            Transform::default(),
            Projection::default(),
            DistanceFog::default(),
        ))
        .id();
    world.run_system_cached(update_camera).unwrap();
    match world.get::<Projection>(cam_ent).unwrap() {
        Projection::Perspective(persp) => {
            assert!((persp.near - ARCHVIZ_PERSP_NEAR_M).abs() < 1e-5);
            assert!((persp.far - ARCHVIZ_PERSP_FAR_M).abs() < 1e-3);
            assert!(persp.far / persp.near <= 40_000.0);
        }
        other => panic!("expected Perspective projection in ArchViz mode, got {other:?}"),
    }
}

#[test]
fn adv06_horizon_chase_perspective_depth_ratio_30000_and_zero_mounted_snap() {
    const {
        assert!(HORIZON_CHASE_NEAR_M >= 0.15);
    }
    let ratio = HORIZON_CHASE_FAR_M / HORIZON_CHASE_NEAR_M;
    assert!(
        (ratio - 30_000.0).abs() < 1e-3 && ratio <= 40_000.0,
        "Horizon Chase far/near ratio {ratio:.1} must equal 30,000 <= 40,000:1"
    );

    let focus = Vec3::new(0.0, 1.8, 15.7);
    let (eye, look, fov_deg) = eval_horizon_chase_pose(focus, Vec2::new(0.0, 1.0), 1.0);
    assert!((fov_deg - HORIZON_CHASE_FOV_DEG).abs() < 1e-4);
    assert!(
        (eye.z - (15.7 - HORIZON_CHASE_BACK_M)).abs() < 1e-4
            && (eye.y - (1.8 + HORIZON_CHASE_UP_M)).abs() < 1e-4,
        "unexpected over-shoulder eye offset: {eye:?}"
    );
    let view_vec = (look - eye).normalize();
    let pitch_deg = view_vec.y.asin().to_degrees();
    assert!(
        (pitch_deg - HORIZON_CHASE_PITCH_DEG).abs() < 0.05,
        "expected +3 deg skyline pitch, got {pitch_deg:.3} deg"
    );

    let mut world = World::new();
    let mut sim = jianghu_sim::SimWorld::new(42, 512, 96, &ContentRegistry::default());
    // Move hero 18 m ahead (exceeds legacy 12 m threshold, must NOT snap in Horizon Chase!)
    let init_focus = Vec3::new(0.0, 0.9, 6.0);
    sim.player.x_mm = 0;
    sim.player.z_mm = 24_000;
    sim.player.mounted_horse_idx = Some(1);
    let mut rig = CameraRig::new(init_focus);
    rig.horizon_chase_active = true;
    world.insert_resource(rig);
    world.insert_resource(SimRes(sim));
    world.insert_resource(FrameSimDelta {
        seconds: 1. / 30.,
        move_requested: true,
    });
    world.insert_resource(CameraMode::ArchVizPerspective);
    let cam_ent = world
        .spawn((
            Camera3d::default(),
            IsDefaultUiCamera,
            Transform::default(),
            Projection::default(),
            DistanceFog::default(),
        ))
        .id();
    world.run_system_cached(update_camera).unwrap();
    let damped_focus = world.resource::<CameraRig>().focus;
    assert!(
        damped_focus.z > 6.0 && damped_focus.z < 23.5,
        "Horizon Chase mounted focus must damp smoothly without 12 m snap (got z={:.3})",
        damped_focus.z
    );
    match world.get::<Projection>(cam_ent).unwrap() {
        Projection::Perspective(persp) => {
            assert!((persp.near - HORIZON_CHASE_NEAR_M).abs() < 1e-5);
            assert!((persp.far - HORIZON_CHASE_FAR_M).abs() < 1e-3);
            assert!((persp.far / persp.near - 30_000.0).abs() < 1.0);
        }
        other => panic!("expected Perspective projection in Horizon Chase mode, got {other:?}"),
    }
    match &world.get::<DistanceFog>(cam_ent).unwrap().falloff {
        FogFalloff::Linear { start, end } => {
            assert!((*start - HORIZON_CHASE_FOG_START_M).abs() < 1e-3);
            assert!((*end - HORIZON_CHASE_FOG_END_M).abs() < 1e-3);
        }
        other => panic!("expected 5800 m linear horizon haze, got {other:?}"),
    }
}

/// Synchronizes `[M]` World Map's `WorldMapState::pinned_landmark` with W6-5's 3D Horizon
/// Beacon Spire / `引路灵风` target (`distant_lod::ActiveHorizonBeaconTarget`) before
/// `sync_distant_lod` runs each frame.
pub(crate) fn sync_horizon_beacon_target(
    world_map: Res<WorldMapState>,
    mut beacon: Option<ResMut<distant_lod::ActiveHorizonBeaconTarget>>,
) {
    if let Some(ref mut b) = beacon
        && b.0 != world_map.pinned_landmark
    {
        b.0 = world_map.pinned_landmark;
    }
}

#[test]
fn w6_glue_horizon_beacon_target_syncs_with_world_map_pinned_landmark() {
    use jianghu_world::WorldRegionId;

    let mut world = World::new();
    world.insert_resource(WorldMapState::default());
    world.init_resource::<distant_lod::ActiveHorizonBeaconTarget>();

    world
        .run_system_cached(sync_horizon_beacon_target)
        .expect("initial beacon sync");
    assert_eq!(
        world.resource::<distant_lod::ActiveHorizonBeaconTarget>().0,
        None
    );

    world.resource_mut::<WorldMapState>().pinned_landmark = Some(WorldRegionId::WuchangYellowCrane);
    world
        .run_system_cached(sync_horizon_beacon_target)
        .expect("locked beacon sync");
    assert_eq!(
        world.resource::<distant_lod::ActiveHorizonBeaconTarget>().0,
        Some(WorldRegionId::WuchangYellowCrane)
    );

    world.resource_mut::<WorldMapState>().pinned_landmark = None;
    world
        .run_system_cached(sync_horizon_beacon_target)
        .expect("cleared beacon sync");
    assert_eq!(
        world.resource::<distant_lod::ActiveHorizonBeaconTarget>().0,
        None
    );
}

#[test]
fn w6_horizon_chase_live_aim_and_sky_raycast_prevent_180_flip_and_orbit_spin() {
    // 1. Sky ray (`ray_dir.y > 0`) above Horizon Chase camera (`eye.y = 3.25 m`) must return None (never flip 180°!)
    assert_eq!(
        resolve_cursor_ground_aim(
            Vec3::new(0.0, 3.25, 0.0),
            Vec3::new(0.0, 0.12, 1.0).normalize(),
            Vec2::new(0.0, 4.8),
            0.0,
        ),
        None
    );
    // Downward ray at Wuchang elevation (+8.4 m) hits accurately ahead of the player
    let hit = resolve_cursor_ground_aim(
        Vec3::new(0.0, 11.65, 0.0),
        Vec3::new(0.0, -0.25, 1.0).normalize(),
        Vec2::new(0.0, 4.8),
        8.4,
    )
    .expect("downward ray on +8.4 m Wuchang plateau must resolve forward");
    assert!(
        hit.y > 0.99 && hit.x.abs() < 1e-4,
        "expected +Z aim, got {hit:?}"
    );

    // 2. Un-orbited WASD with non-zero `orbit_rad` produces zero runaway drift across 60 frames
    let mut world = World::new();
    let sim = jianghu_sim::SimWorld::new(42, 64, 8, &ContentRegistry::default());
    let mut rig = CameraRig::new(Vec3::new(0.0, 0.9, 6.0));
    rig.horizon_chase_active = true;
    rig.orbit_rad = std::f32::consts::FRAC_PI_4;
    rig.target_orbit_rad = std::f32::consts::FRAC_PI_4;
    let init_fwd = Vec2::new(0.0, 1.0);
    rig.chase_heading_xz = init_fwd;
    rig.aim_world_dir =
        resolve_horizon_chase_live_aim(init_fwd, init_fwd, Vec2::X, rig.orbit_rad).1;
    world.insert_resource(rig);
    world.insert_resource(SimRes(sim));
    world.insert_resource(FrameSimDelta {
        seconds: 1. / 60.,
        move_requested: true,
    });
    world.insert_resource(CameraMode::ArchVizPerspective);
    world.spawn((
        Camera3d::default(),
        IsDefaultUiCamera,
        Transform::default(),
        Projection::default(),
        DistanceFog::default(),
    ));

    for _ in 0..60 {
        {
            let mut r = world.resource_mut::<CameraRig>();
            let fwd = r.chase_heading_xz.normalize_or(Vec2::Y);
            let (_, next_aim_world) =
                resolve_horizon_chase_live_aim(fwd, fwd, r.aim_world_dir, r.orbit_rad);
            r.aim_world_dir = next_aim_world;
        }
        world.run_system_cached(update_camera).unwrap();
    }
    let after_move = world.resource::<CameraRig>().chase_heading_xz;
    assert!(
        after_move.dot(init_fwd) > 0.9999,
        "steady W press with non-zero orbit_rad must not drift or spin (got {after_move:?})"
    );

    // 3. Releasing WASD and pressing `]` (+45 deg orbit) smoothly converges to rotated heading with zero spin
    world.resource_mut::<CameraRig>().target_orbit_rad += std::f32::consts::FRAC_PI_4;
    world.resource_mut::<FrameSimDelta>().move_requested = false;
    for _ in 0..120 {
        {
            let mut r = world.resource_mut::<CameraRig>();
            let fwd = r.chase_heading_xz.normalize_or(Vec2::Y);
            let (_, next_aim_world) =
                resolve_horizon_chase_live_aim(Vec2::ZERO, fwd, r.aim_world_dir, r.orbit_rad);
            r.aim_world_dir = next_aim_world;
        }
        world.run_system_cached(update_camera).unwrap();
    }
    let orbited = world.resource::<CameraRig>().chase_heading_xz;
    let expected_3d =
        Quat::from_rotation_y(std::f32::consts::FRAC_PI_4) * Vec3::new(init_fwd.x, 0.0, init_fwd.y);
    let expected = Vec2::new(expected_3d.x, expected_3d.z).normalize();
    assert!(
        orbited.dot(expected) > 0.995,
        "idle +45 deg orbit must converge cleanly to {expected:?}, got {orbited:?}"
    );
}

#[test]
fn w6b_horizon_chase_indoor_boom_clamps_inside_wuchang_room_aabb() {
    use jianghu_world::{WorldRegionId, build_macro_city_interior};

    let mut world = World::new();
    let mut sim = jianghu_sim::SimWorld::new(42, 64, 8, &ContentRegistry::default());
    let spec = build_macro_city_interior(WorldRegionId::WuchangYellowCrane)
        .expect("WuchangYellowCrane M102 interior must exist");
    let room1 = &spec.rooms[1]; // `内轩书斋`
    let cx = (room1.min_x_mm + room1.max_x_mm) / 2;
    let cz = (room1.min_z_mm + room1.max_z_mm) / 2;
    sim.active_region = WorldRegionId::WuchangYellowCrane;
    sim.player.x_mm = cx;
    sim.player.z_mm = cz;
    sim.player.elevation_mm = room1.floor_y_mm;
    sim.player.is_indoors = true;

    let (min_b, max_b) = active_indoor_camera_bounds_m(
        &sim.scene,
        sim.player.x_mm,
        sim.player.z_mm,
        sim.player.elevation_mm,
        sim.player.active_building,
    )
    .expect("active_indoor_camera_bounds_m must resolve Wuchang 内轩书斋 room AABB");
    assert!(
        min_b.x >= m(room1.min_x_mm) + 0.54 && max_b.x <= m(room1.max_x_mm) - 0.54,
        "room X inset mismatch: [{}, {}] vs [{}, {}]",
        min_b.x,
        max_b.x,
        m(room1.min_x_mm),
        m(room1.max_x_mm)
    );
    assert!(
        max_b.y <= m(room1.floor_y_mm) + HORIZON_CHASE_INDOOR_MAX_CEIL_OFFSET_M + 1e-4,
        "indoor ceiling clamp must stay below hanging lanterns (max_y={})",
        max_b.y
    );

    let mut rig = CameraRig::new(Vec3::new(m(cx), m(room1.floor_y_mm) + 0.9, m(cz)));
    rig.horizon_chase_active = true;
    rig.chase_heading_xz = Vec2::new(0.7, 0.7).normalize();
    rig.aim_world_dir = rig.chase_heading_xz;
    world.insert_resource(rig);
    world.insert_resource(SimRes(sim));
    world.insert_resource(FrameSimDelta {
        seconds: 1. / 30.,
        move_requested: false,
    });
    world.insert_resource(CameraMode::ArchVizPerspective);
    let cam = world
        .spawn((
            Camera3d::default(),
            IsDefaultUiCamera,
            Transform::default(),
            Projection::default(),
            DistanceFog::default(),
        ))
        .id();

    let mut prev_eye: Option<Vec3> = None;
    let mut max_frame_step_m = 0.0f32;
    for _ in 0..45 {
        world.run_system_cached(update_camera).unwrap();
        let cur_eye = world.get::<Transform>(cam).unwrap().translation;
        if let Some(p) = prev_eye {
            max_frame_step_m = max_frame_step_m.max((cur_eye - p).length());
        }
        prev_eye = Some(cur_eye);
    }
    let eye = world.get::<Transform>(cam).unwrap().translation;
    let rig_after = world.resource::<CameraRig>();
    assert!(
        max_frame_step_m < 1.25,
        "outdoor->indoor Horizon Chase transition must be C1 smooth with 0 hard cuts (max_step={max_frame_step_m:.3} m)"
    );
    assert!(
        rig_after.indoor_blend > 0.95
            && (rig_after.chase_arm_m - HORIZON_CHASE_INDOOR_BACK_M).abs() <= 0.20,
        "indoor Horizon Chase boom must smoothly damp toward {:.2} m (blend={:.3}, arm={:.3})",
        HORIZON_CHASE_INDOOR_BACK_M,
        rig_after.indoor_blend,
        rig_after.chase_arm_m
    );
    assert!(
        eye.x >= min_b.x - 1e-2
            && eye.x <= max_b.x + 1e-2
            && eye.z >= min_b.z - 1e-2
            && eye.z <= max_b.z + 1e-2
            && eye.y <= max_b.y + 1e-2,
        "indoor Horizon Chase eye {eye:?} must stay strictly inside Wuchang room [{min_b:?}..{max_b:?}]"
    );
}

#[test]
fn w6b_horizon_chase_outdoor_spring_arm_pulls_in_around_canopy_and_building() {
    let sim = jianghu_sim::SimWorld::new(42, 64, 8, &ContentRegistry::default());

    // 1. Wide-open sky/field returns full 4.8 m boom
    let open_focus = Vec3::new(-400.0, 9.3, 1_760.0);
    let open_eye = open_focus + Vec3::new(0.0, 2.35, -HORIZON_CHASE_BACK_M);
    let open_arm = resolve_horizon_chase_spring_arm_m(
        &sim.scene,
        open_focus,
        open_eye,
        HORIZON_CHASE_MIN_ARM_M,
    );
    assert!(
        (open_arm - (open_eye - open_focus).length()).abs() < 1e-3,
        "unobstructed open space must keep full boom, got {open_arm:.3}"
    );

    // 2. Blocking tree canopy sphere along `focus -> eye` pulls spring-arm in cleanly (`>= 1.75 m`)
    let tree = &sim.scene.trees[0];
    let tx = m(tree.x_mm);
    let tz = m(tree.z_mm);
    let ty = m(sim.scene.ground_height_mm(tree.x_mm, tree.z_mm));
    let tree_focus = Vec3::new(tx, ty + 1.0, tz + 3.6);
    let tree_eye = Vec3::new(tx, ty + 3.35, tz - 1.2);
    let tree_arm = resolve_horizon_chase_spring_arm_m(
        &sim.scene,
        tree_focus,
        tree_eye,
        HORIZON_CHASE_MIN_ARM_M,
    );
    assert!(
        tree_arm >= HORIZON_CHASE_MIN_ARM_M && tree_arm < (tree_eye - tree_focus).length() - 0.8,
        "blocking tree canopy must pull spring-arm in cleanly (>= 1.75 m), got {tree_arm:.3}"
    );

    // 3. Blocking building AABB (`清河酒楼`) along `focus -> eye` pulls spring-arm in cleanly (`>= 1.75 m`)
    let b = &sim.scene.buildings[0];
    let bx = (m(b.min_x) + m(b.max_x)) * 0.5;
    let bldg_focus = Vec3::new(bx, 1.0, m(b.max_z) + 2.8);
    let bldg_eye = Vec3::new(bx, 3.35, m(b.max_z) - 2.0);
    let bldg_arm = resolve_horizon_chase_spring_arm_m(
        &sim.scene,
        bldg_focus,
        bldg_eye,
        HORIZON_CHASE_MIN_ARM_M,
    );
    assert!(
        bldg_arm >= HORIZON_CHASE_MIN_ARM_M && bldg_arm < (bldg_eye - bldg_focus).length() - 0.8,
        "blocking building AABB must pull spring-arm in cleanly (>= 1.75 m), got {bldg_arm:.3}"
    );

    // 4. Wave-7b (`#436`): Widened 0.95 m building eave, market stall canopy (`scene.stalls`),
    //    and Hongqiao North `ARCH` (`(-4.4, 10.8)`) all pull spring-arm in cleanly.
    let eave_focus = Vec3::new(m(b.min_x) - 0.75, 1.0, m(b.max_z) + 2.8);
    let eave_eye = Vec3::new(m(b.min_x) - 0.75, 3.35, m(b.max_z) - 2.0);
    let eave_arm = resolve_horizon_chase_spring_arm_m(
        &sim.scene,
        eave_focus,
        eave_eye,
        HORIZON_CHASE_MIN_ARM_M,
    );
    assert!(
        eave_arm < (eave_eye - eave_focus).length() - 0.5,
        "0.95 m building eave overhang must pull spring-arm in cleanly, got {eave_arm:.3}"
    );

    let st = sim.scene.stalls.first().expect("Qinghe must have stalls");
    let sx = m(st.x_mm);
    let sz = m(st.z_mm);
    let sy = m(sim.scene.ground_height_mm(st.x_mm, st.z_mm));
    let stall_focus = Vec3::new(sx, sy + 0.9, sz + m(st.half_d_mm) + 1.8);
    let stall_eye = Vec3::new(sx, sy + 3.25, sz - 0.8);
    let stall_arm = resolve_horizon_chase_spring_arm_m(
        &sim.scene,
        stall_focus,
        stall_eye,
        HORIZON_CHASE_MIN_ARM_M,
    );
    assert!(
        stall_arm >= HORIZON_CHASE_MIN_ARM_M
            && stall_arm < (stall_eye - stall_focus).length() - 0.5,
        "market stall awning must pull spring-arm in cleanly, got {stall_arm:.3}"
    );

    let arch = jianghu_world::qinghe::layout::ARCH;
    let arch_focus = Vec3::new(m(arch.0), 2.55, m(arch.1) + 4.9);
    let arch_eye = Vec3::new(m(arch.0) - 0.3, 4.90, m(arch.1));
    let arch_arm = resolve_horizon_chase_spring_arm_m(
        &sim.scene,
        arch_focus,
        arch_eye,
        HORIZON_CHASE_MIN_ARM_M,
    );
    assert!(
        arch_arm >= HORIZON_CHASE_MIN_ARM_M && arch_arm < (arch_eye - arch_focus).length() - 0.5,
        "Hongqiao North ARCH lintel must pull spring-arm in cleanly, got {arch_arm:.3}"
    );

    // 5. Wave-7b (`#436`): Indoor doorway-wall clamp shifts laterally (`horiz >= 1.30 m`), keeps eye low,
    //    and bounds downward pitch strictly >= -28° (never -75° straight down onto scalp!).
    let room_min = Vec3::new(47.75, 0.90, -10.65);
    let room_max = Vec3::new(52.65, 2.50, -2.75);
    let door_focus = Vec3::new(50.70, 0.95, -3.25); // 1.05 m inside south doorway wall
    let (raw_eye, raw_look, _) =
        eval_horizon_chase_pose_blended(door_focus, Vec2::new(0.0, -1.0), 1.0, 1.0, 1.0);
    let (ceye, clook) =
        clamp_horizon_chase_eye_indoors(raw_eye, raw_look, door_focus, room_min, room_max);
    let hdist = Vec2::new(ceye.x - door_focus.x, ceye.z - door_focus.z).length();
    let pitch_deg = (clook - ceye).normalize().y.asin().to_degrees();
    assert!(
        hdist >= 1.30,
        "doorway wall clamp must shift laterally to keep horizontal distance >= 1.30 m (got {hdist:.3})"
    );
    assert!(
        ceye.y <= door_focus.y + 0.96,
        "clamped indoor eye must stay lower than focus+0.96 m (got y={:.3})",
        ceye.y
    );
    assert!(
        pitch_deg >= -28.0,
        "clamped indoor doorway camera must never pitch -75° down onto scalp (got {pitch_deg:.1}°)"
    );

    // 6. Wave-8 (`ODY-V11`): 5-ray frustum whisker bundle catches off-center building eaves,
    //    courtyard `scene.walls` (`h >= 1.5 m`), and surviving Botaniq hero willows & bamboo groves!
    // (a) Off-center lateral whisker (`±0.52 m`) catches a wall/eave grazing the edge of the lens
    //     even when the center ray runs `0.35 m` outside the eave AABB (`living_02`/`living_17`).
    let graze_x = m(b.min_x) - HORIZON_CHASE_EAVE_MARGIN_M - 0.30;
    let graze_focus = Vec3::new(graze_x, 1.2, m(b.max_z) + 2.8);
    let graze_eye = Vec3::new(graze_x, 3.0, m(b.max_z) - 2.0);
    let graze_arm = resolve_horizon_chase_spring_arm_m(
        &sim.scene,
        graze_focus,
        graze_eye,
        HORIZON_CHASE_MIN_ARM_M,
    );
    assert!(
        graze_arm < (graze_eye - graze_focus).length() - 0.5,
        "5-ray lateral whisker must catch side-grazing building eave, got {graze_arm:.3}"
    );

    // (b) Standalone courtyard wall (`height_mm >= 1_500`, `odyssey_03`/`odyssey_06`) pulls spring-arm in
    let garden_wall = sim
        .scene
        .walls
        .iter()
        .find(|w| w.height_mm >= 1_500 && w.is_garden_wall && (w.max_z - w.min_z) > 4_000)
        .expect("Qinghe/Suzhou must include tall garden courtyard wall");
    let wx = (m(garden_wall.min_x) + m(garden_wall.max_x)) * 0.5;
    let wz = (m(garden_wall.min_z) + m(garden_wall.max_z)) * 0.5;
    let wy = m(garden_wall.base_y_mm);
    let wall_focus = Vec3::new(wx - 2.2, wy + 1.0, wz);
    let wall_eye = Vec3::new(wx + 2.6, wy + 2.1, wz);
    let wall_arm = resolve_horizon_chase_spring_arm_m(
        &sim.scene,
        wall_focus,
        wall_eye,
        HORIZON_CHASE_MIN_ARM_M,
    );
    assert!(
        wall_arm >= HORIZON_CHASE_MIN_ARM_M && wall_arm < (wall_eye - wall_focus).length() - 0.8,
        "tall courtyard wall must pull spring-arm in cleanly, got {wall_arm:.3}"
    );

    // (c) Surviving Botaniq hero weeping willow & bamboo grove pull spring-arm in (`ODY-V11`)
    let occluders = crate::botaniq_flora::qinghe_botaniq_camera_occluders(&sim.scene.buildings);
    let (wil_x, wil_z, _, _) = occluders
        .iter()
        .copied()
        .find(|&(_, _, _, is_bamboo)| !is_bamboo)
        .expect("surviving Botaniq hero weeping willow");
    let wil_y = m(sim
        .scene
        .ground_height_mm((wil_x * 1000.0) as i32, (wil_z * 1000.0) as i32));
    let wil_focus = Vec3::new(wil_x, wil_y + 1.1, wil_z + 3.6);
    let wil_eye = Vec3::new(wil_x, wil_y + 2.9, wil_z - 1.2);
    let wil_arm =
        resolve_horizon_chase_spring_arm_m(&sim.scene, wil_focus, wil_eye, HORIZON_CHASE_MIN_ARM_M);
    assert!(
        wil_arm >= HORIZON_CHASE_MIN_ARM_M && wil_arm < (wil_eye - wil_focus).length() - 0.8,
        "Botaniq hero weeping willow must pull spring-arm in cleanly, got {wil_arm:.3}"
    );

    let (bam_x, bam_z, _, _) = occluders
        .iter()
        .copied()
        .find(|&(_, _, _, is_bamboo)| is_bamboo)
        .expect("surviving Botaniq hero bamboo grove");
    let bam_y = m(sim
        .scene
        .ground_height_mm((bam_x * 1000.0) as i32, (bam_z * 1000.0) as i32));
    let bam_focus = Vec3::new(bam_x, bam_y + 1.1, bam_z + 3.6);
    let bam_eye = Vec3::new(bam_x, bam_y + 2.8, bam_z - 1.2);
    let bam_arm =
        resolve_horizon_chase_spring_arm_m(&sim.scene, bam_focus, bam_eye, HORIZON_CHASE_MIN_ARM_M);
    assert!(
        bam_arm >= HORIZON_CHASE_MIN_ARM_M && bam_arm < (bam_eye - bam_focus).length() - 0.8,
        "Botaniq hero bamboo grove must pull spring-arm in cleanly, got {bam_arm:.3}"
    );
}

#[test]
fn w7_ecs_schedule_initializes_hud_overlay_anatomy_camera_with_zero_b0001_conflicts() {
    let mut world = World::new();
    let sim = jianghu_sim::SimWorld::new(42, 64, 8, &ContentRegistry::default());
    world.insert_resource(CameraRig::new(Vec3::new(0.0, 0.9, 6.0)));
    world.insert_resource(SimRes(sim));
    world.insert_resource(FrameSimDelta {
        seconds: 1.0 / 60.0,
        move_requested: false,
    });
    world.insert_resource(CameraMode::ArchVizPerspective);
    world.insert_resource(hud::Presentation::default());
    world.insert_resource(hud::ActiveUiLocale::default());
    world.insert_resource(hud::QuickBar::default());
    world.insert_resource(hud::Feedback::default());
    world.insert_resource(hud::HudDebugState::default());
    world.insert_resource(hud::HudHpEaseState::default());
    world.insert_resource(UiScale(1.0));
    world.insert_resource(Assets::<Image>::default());
    world.insert_resource(wuxia_overlay::PopupPool::default());
    world.insert_resource(LivingActivityTagsState::default());
    world.insert_resource(anatomy_hud::SongAnatomyHudState::default());
    world.insert_resource(biomech_v11::SongBiomechV11Telemetry::default());
    world.insert_resource(character_ui::CharacterDrawerState::default());
    world.insert_resource(WorldMapState::default());
    world.insert_resource(CinemaScopeState::default());

    let mut schedule = Schedule::default();
    schedule.add_systems(
        (
            update_camera,
            hud::systems(),
            update_world_nameplates_and_popups,
            update_living_activity_tags,
            anatomy_hud::sync_song_anatomy_hud,
        )
            .chain(),
    );
    schedule
        .initialize(&mut world)
        .expect("Wave-7 UI/HUD/Overlay/Camera schedule must initialize with 0 B0001 conflicts");
}

#[test]
fn w10_ecs_schedule_sku_anim_and_audio_initializes_with_zero_b0001_conflicts() {
    let mut world = World::new();
    let sim = jianghu_sim::SimWorld::new(42, 64, 8, &ContentRegistry::default());
    world.insert_resource(SimRes(sim));
    world.insert_resource(FrameSimDelta {
        seconds: 1.0 / 60.0,
        move_requested: false,
    });
    world.insert_resource(TimeOfDay::default());
    world.insert_resource(sku_anim_sfx::SkuAnimStateCache::default());
    world.insert_resource(sku_anim_sfx::LiveSkuAudioCursor::default());
    world.insert_resource(sku_vfx_cgi::SkuVfxCgiCursor::default());
    world.insert_resource(audio_synth::LiveAudioCursor::default());
    let mut audio_sources = Assets::<AudioSource>::default();
    let bank = LiveAudioBank::build(&mut audio_sources);
    world.insert_resource(audio_sources);
    world.insert_resource(bank);
    world.insert_resource(Assets::<Mesh>::default());
    world.insert_resource(Assets::<StandardMaterial>::default());
    world.insert_resource(Assets::<Image>::default());
    world.insert_resource(Assets::<WuxiaVfxMaterial>::default());
    world.insert_resource(biomech_v11::SongBiomechV11Telemetry::default());
    world.insert_resource(chargen_v2::CharGenV2Telemetry::default());
    world.insert_resource(particles::ParticlePool::headless_default());

    let mut schedule = Schedule::default();
    schedule.add_systems(
        (
            sku_anim_sfx::sync_sku_anim_state,
            sync_hero_activity_bones_and_weapons,
            chargen_v2::sync_chargen_v2_residents,
            audio_synth::sync_live_audio_readonly,
            (
                sku_vfx_cgi::sync_sku_vfx_and_cgi_props,
                tick_vfx_and_pools,
                tick_particle_pool,
            )
                .chain(),
        )
            .chain(),
    );
    schedule
        .initialize(&mut world)
        .expect("Wave-10 SKU Anim+SFX+VFX+CGI schedule must initialize with 0 B0001 conflicts");
}

#[test]
fn w11_ecs_schedule_cutaway_point_lights_and_horizon_chase_zero_b0001() {
    // 1. Verify Horizon Chase W11 eave margin (`1.50 m`), indoor FOV (`58°`), indoor boom (`2.35 m`).
    const {
        assert!(HORIZON_CHASE_EAVE_MARGIN_M >= 1.50);
        assert!(HORIZON_CHASE_INDOOR_BACK_M >= 2.35);
        assert!(HORIZON_CHASE_INDOOR_FOV_DEG >= 58.0);
    }
    let (_, _, out_fov) = eval_horizon_chase_pose_blended(Vec3::ZERO, Vec2::Y, 0.0, 1.0, 1.0);
    let (_, _, in_fov) = eval_horizon_chase_pose_blended(Vec3::ZERO, Vec2::Y, 1.0, 1.0, 1.0);
    assert!((out_fov - HORIZON_CHASE_FOV_DEG).abs() < 1e-3);
    assert!((in_fov - HORIZON_CHASE_INDOOR_FOV_DEG).abs() < 1e-3);

    // 2. Verify `sync_macro_interior_cutaway`, `cull_distant_point_lights`, `strip_idle_dof_for_extract`,
    //    and `restore_dof_slot_for_update` initialize with 0 B0001 conflicts AND enforce `<= 20` PointLights!
    let mut world = World::new();
    let sim = jianghu_sim::SimWorld::new(42, 64, 8, &ContentRegistry::default());
    world.insert_resource(CameraRig::new(Vec3::new(0.0, 0.9, 6.0)));
    world.insert_resource(SimRes(sim));
    world.insert_resource(FrameSimDelta {
        seconds: 1.0 / 60.0,
        move_requested: false,
    });
    world.insert_resource(CameraMode::ArchVizPerspective);
    world.spawn((
        Camera3d::default(),
        IsDefaultUiCamera,
        GlobalTransform::from_xyz(0.0, 2.0, 6.0),
        DepthOfField {
            mode: DepthOfFieldMode::Gaussian,
            max_circle_of_confusion_diameter: 0.0,
            ..default()
        },
    ));
    let mut light_ents = Vec::new();
    for i in 0..36usize {
        let e = world
            .spawn((
                PointLight {
                    intensity: 4_000.0,
                    range: 12.0,
                    ..default()
                },
                GlobalTransform::from_xyz(i as f32 * 2.5, 2.0, 6.0),
            ))
            .id();
        light_ents.push(e);
    }

    let mut update_sched = Schedule::default();
    update_sched.add_systems(
        (
            update_camera,
            macro_streaming::macro_interior_render::sync_macro_interior_cutaway,
        )
            .chain(),
    );
    update_sched
        .initialize(&mut world)
        .expect("W11 camera + cutaway schedule must have 0 B0001 conflicts");
    update_sched.run(&mut world);

    let mut post_sched = Schedule::default();
    post_sched.add_systems((strip_idle_dof_for_extract, cull_distant_point_lights));
    post_sched.initialize(&mut world).expect(
        "W11 PostUpdate DoF strip + PointLight culling schedule must have 0 B0001 conflicts",
    );
    post_sched.run(&mut world);

    let active_lights = light_ents
        .iter()
        .filter(|&&e| world.get::<PointLight>(e).unwrap().intensity > 0.0)
        .count();
    assert!(
        active_lights <= MAX_ACTIVE_POINT_LIGHTS && active_lights > 0,
        "PointLight culling must keep 1..=20 nearest active lights (got {active_lights})"
    );
    assert_eq!(
        world.query::<&DepthOfField>().iter(&world).count(),
        0,
        "idle zero-CoC DepthOfField must be stripped before ExtractSchedule"
    );
}

fn update_camera(
    sim_res: Res<SimRes>,
    cam_mode: Res<CameraMode>,
    options_state: Option<Res<options_menu::UserOptionsState>>,
    mut rig: ResMut<CameraRig>,
    dt_step: Res<FrameSimDelta>,
    mut cam_q: Query<(&mut Transform, &mut Projection, &mut DistanceFog), PlayCamera>,
) {
    let sim = &sim_res.0;
    // Re-rendering a held tick must not advance the chase camera; live steps use exact
    // frame-rate-independent exponential damping `1 - exp(-k * dt)` (`ADV-04`).
    let alpha = exp_damp_alpha(CAMERA_DAMP_RATE, dt_step.seconds);
    let look_ahead_alpha = exp_damp_alpha(CAMERA_DAMP_RATE * 0.55, dt_step.seconds);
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
    rig.look_ahead_xz = rig.look_ahead_xz.lerp(desired_look_ahead, look_ahead_alpha);
    let target_focus = match rig.focus_override {
        Some(xz) => {
            if tomb_render::is_subterranean_active(sim) {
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
    // Reacquire the focus at a discrete change of support. Never sweep
    // through the lake, or across the whole continent after fast-travel, while keeping
    // high-speed mounted & Horizon Chase rides 100% free of 12 m camera focus snaps (`B9`).
    let high_speed_chase = rig.horizon_chase_active || sim.player.mounted_horse_idx.is_some();
    let snap_xz_m = if high_speed_chase { 96.0 } else { 12.0 };
    let snap_y_m = if high_speed_chase { 28.0 } else { 6.0 };
    let snapped_now = rig.snap_camera
        || (rig.focus.y - target_focus.y).abs() > snap_y_m
        || (rig.focus.xz() - target_focus.xz()).length_squared() > snap_xz_m * snap_xz_m;
    if snapped_now {
        rig.focus = target_focus;
        rig.counter_view = default();
        rig.zoom = rig.target_zoom;
        rig.orbit_rad = rig.target_orbit_rad;
        rig.indoor_blend = if sim.player.is_indoors { 1.0 } else { 0.0 };
        rig.chase_arm_m = if sim.player.is_indoors {
            HORIZON_CHASE_INDOOR_BACK_M
        } else {
            HORIZON_CHASE_BACK_M * rig.zoom.clamp(0.75, 1.45)
        };
        rig.indoor_clamp_offset = Vec3::ZERO;
        if rig.aim_world_dir.length_squared() > 0.01 {
            rig.chase_heading_xz = rig.aim_world_dir.normalize();
        }
        rig.snap_camera = false;
    } else {
        let dead_zone = if rig.focus_override.is_some() || rig.horizon_chase_active {
            0.0
        } else {
            CAMERA_DEAD_ZONE_RADIUS_M
        };
        let damp_rate = if rig.horizon_chase_active {
            CAMERA_DAMP_RATE * 2.2
        } else {
            CAMERA_DAMP_RATE
        };
        rig.focus = step_camera_focus_damped(
            rig.focus,
            target_focus,
            damp_rate,
            dt_step.seconds,
            dead_zone,
        );
        rig.zoom += (rig.target_zoom - rig.zoom) * alpha;
        rig.orbit_rad += (rig.target_orbit_rad - rig.orbit_rad) * alpha;
    }
    if rig.horizon_chase_active {
        let vel_dir = Vec2::new(sim.player.vel_x_mm as f32, sim.player.vel_z_mm as f32);
        let desired_dir = if rig.aim_world_dir.length_squared() > 0.04 {
            rig.aim_world_dir.normalize()
        } else if vel_dir.length_squared() > 25_000.0 {
            vel_dir.normalize()
        } else {
            rig.chase_heading_xz
        };
        let rot = Quat::from_rotation_y(rig.orbit_rad);
        let orbited_3d = rot * Vec3::new(desired_dir.x, 0.0, desired_dir.y);
        let orbited = Vec2::new(orbited_3d.x, orbited_3d.z).normalize_or(rig.chase_heading_xz);
        let heading_alpha = exp_damp_alpha(4.2, dt_step.seconds);
        rig.chase_heading_xz = rig
            .chase_heading_xz
            .lerp(orbited, heading_alpha)
            .normalize_or(orbited);
    }

    let (shake_scale_pct, reduce_motion) = options_state
        .as_deref()
        .map(|st| (st.options.screen_shake_pct, st.options.reduce_motion))
        .unwrap_or((100, false));
    let trauma = (sim.screen_shake_bps as f32 / 10_000.0).clamp(0.0, 1.0);
    let (shake, shake_roll) = eval_trauma_shake_offset(
        trauma,
        sim.tick as f32 / 60.0,
        shake_scale_pct,
        reduce_motion,
    );

    if let Ok((mut tf, mut proj, mut fog)) = cam_q.single_mut() {
        let phase = sim.counter.phase;
        let focus = rig.focus;
        let zoom = rig.zoom;
        let (focus, zoom) = if rig.focus_override.is_none() && !cam_mode.is_archviz() {
            rig.counter_view.frame(phase, dt_step.seconds, focus, zoom)
        } else {
            rig.counter_view = default();
            (focus, zoom)
        };
        if *cam_mode == CameraMode::ArchVizPerspective
            && rig.horizon_chase_active
            && rig.archviz_pose.is_none()
        {
            // Wave-6b (`V2`/`V3`): Smooth C¹ indoor boom blend + ray-aligned outdoor spring-arm pull-in
            let target_indoor = if sim.player.is_indoors { 1.0 } else { 0.0 };
            if snapped_now {
                rig.indoor_blend = target_indoor;
            } else {
                rig.indoor_blend +=
                    (target_indoor - rig.indoor_blend) * exp_damp_alpha(6.5, dt_step.seconds);
            }
            let base_arm = HORIZON_CHASE_BACK_M * zoom.clamp(0.75, 1.45) * (1.0 - rig.indoor_blend)
                + HORIZON_CHASE_INDOOR_BACK_M * rig.indoor_blend;
            let focus_shaken = focus + shake * 0.45;
            let (safe_arm, target_slide) =
                if sim.player.is_indoors || tomb_render::is_subterranean_active(sim) {
                    (base_arm, 0.0)
                } else {
                    let (probe_eye, _, _) = eval_horizon_chase_pose_blended(
                        focus_shaken,
                        rig.chase_heading_xz,
                        rig.indoor_blend,
                        zoom,
                        1.0,
                    );
                    let probe_len = (probe_eye - focus_shaken).length();
                    if probe_len > 1e-4 {
                        let (safe_len, slide_m) = resolve_horizon_chase_spring_arm_and_slide(
                            &sim.scene,
                            focus_shaken,
                            probe_eye,
                            HORIZON_CHASE_MIN_ARM_M,
                        );
                        (
                            (base_arm * (safe_len / probe_len))
                                .clamp(HORIZON_CHASE_MIN_ARM_M.min(base_arm), base_arm),
                            slide_m,
                        )
                    } else {
                        (base_arm, 0.0)
                    }
                };
            if snapped_now {
                rig.chase_arm_m = safe_arm;
                rig.chase_lateral_slide_m = target_slide;
            } else {
                let arm_rate = if safe_arm < rig.chase_arm_m {
                    18.0
                } else {
                    5.0
                };
                rig.chase_arm_m +=
                    (safe_arm - rig.chase_arm_m) * exp_damp_alpha(arm_rate, dt_step.seconds);
                rig.chase_lateral_slide_m += (target_slide - rig.chase_lateral_slide_m)
                    * exp_damp_alpha(10.0, dt_step.seconds);
            }
            let pull_scale = if base_arm > 1e-4 {
                (rig.chase_arm_m / base_arm).clamp(0.25, 1.0)
            } else {
                1.0
            };
            let (mut eye, mut look, fov_deg) = eval_horizon_chase_pose_blended(
                focus_shaken,
                rig.chase_heading_xz,
                rig.indoor_blend,
                zoom,
                pull_scale,
            );
            if rig.chase_lateral_slide_m.abs() > 1e-4 && !sim.player.is_indoors {
                let fwd2 = rig.chase_heading_xz.normalize_or(Vec2::Y);
                let slide_right = Vec3::new(-fwd2.y, 0.0, fwd2.x);
                let slide_vec = slide_right * rig.chase_lateral_slide_m;
                eye += slide_vec;
                look += slide_vec * 0.45;
            }
            if !tomb_render::is_subterranean_active(sim) && !sim.player.is_indoors {
                let cam_ground_m = m(sim
                    .scene
                    .terrain_height_at(
                        (eye.x * 1000.0) as i32,
                        (eye.z * 1000.0) as i32,
                        ((eye.y * 1000.0) as i32 + 12_000).max(50_000),
                    )
                    .0);
                let outdoor_clearance = (1.85 * pull_scale).max(1.15);
                let min_clearance =
                    outdoor_clearance * (1.0 - rig.indoor_blend) + 0.85 * rig.indoor_blend;
                if eye.y < cam_ground_m + min_clearance {
                    let lift = (cam_ground_m + min_clearance) - eye.y;
                    eye.y += lift;
                    look.y += lift * 0.72;
                }
            }
            let target_clamp_offset = if sim.player.is_indoors
                && let Some((min_b, max_b)) = active_indoor_camera_bounds_m(
                    &sim.scene,
                    sim.player.x_mm,
                    sim.player.z_mm,
                    sim.player.elevation_mm,
                    sim.player.active_building,
                ) {
                let (clamped_eye, _) =
                    clamp_horizon_chase_eye_indoors(eye, look, focus_shaken, min_b, max_b);
                clamped_eye - eye
            } else {
                Vec3::ZERO
            };
            if snapped_now {
                rig.indoor_clamp_offset = target_clamp_offset;
            } else {
                rig.indoor_clamp_offset = rig
                    .indoor_clamp_offset
                    .lerp(target_clamp_offset, exp_damp_alpha(14.0, dt_step.seconds));
            }
            if rig.indoor_clamp_offset.length_squared() > 1e-6 {
                let clamped_eye = eye + rig.indoor_clamp_offset;
                let reaim_alpha = (rig.indoor_clamp_offset.length() / 0.35).clamp(0.0, 1.0);
                let fwd_xz = rig.chase_heading_xz.normalize_or(Vec2::Y);
                let aim_target =
                    focus_shaken + Vec3::Y * 0.42 + Vec3::new(fwd_xz.x, 0.0, fwd_xz.y) * 2.2;
                let raw_dir =
                    (aim_target - clamped_eye).normalize_or(Vec3::new(fwd_xz.x, -0.15, fwd_xz.y));
                let min_dir_y = -HORIZON_CHASE_INDOOR_MAX_DOWN_PITCH_DEG.to_radians().sin();
                let safe_dir = if raw_dir.y < min_dir_y {
                    let xz = Vec2::new(raw_dir.x, raw_dir.z).normalize_or(fwd_xz);
                    let cos_p = (1.0 - min_dir_y * min_dir_y).max(0.0).sqrt();
                    Vec3::new(xz.x * cos_p, min_dir_y, xz.y * cos_p)
                } else {
                    raw_dir
                };
                let reaim_look = clamped_eye + safe_dir * 12.0;
                look = (look + rig.indoor_clamp_offset).lerp(reaim_look, reaim_alpha);
                eye = clamped_eye;
            }
            tf.translation = eye;
            tf.look_at(look, Vec3::Y);
            if shake_roll.abs() > 1e-6 {
                tf.rotate_local_z(shake_roll * 0.5);
            }
            let want_fov = fov_deg.to_radians();
            match proj.as_mut() {
                Projection::Perspective(p) => {
                    p.fov = want_fov;
                    p.near = HORIZON_CHASE_NEAR_M;
                    p.far = HORIZON_CHASE_FAR_M;
                }
                _ => {
                    *proj = Projection::Perspective(PerspectiveProjection {
                        fov: want_fov,
                        near: HORIZON_CHASE_NEAR_M,
                        far: HORIZON_CHASE_FAR_M,
                        ..default()
                    });
                }
            }
            fog.falloff = if tomb_render::is_subterranean_active(sim) {
                FogFalloff::Linear {
                    start: 800.0,
                    end: 3_600.0,
                }
            } else {
                FogFalloff::Linear {
                    start: HORIZON_CHASE_FOG_START_M,
                    end: HORIZON_CHASE_FOG_END_M,
                }
            };
            return;
        }
        if *cam_mode == CameraMode::ArchVizPerspective {
            let minimum = if phase == jianghu_sim::sim::confection::Sale::Ready {
                24.
            } else {
                20.
            };
            let (eye, look, fov_deg) = if let Some(pose) = rig.archviz_pose {
                (
                    Vec3::from_array(pose.eye_pos),
                    Vec3::from_array(pose.look_target),
                    pose.fov_deg.clamp(minimum, 82.0),
                )
            } else {
                // Interactive ArchViz Dev / Maintenance Perspective Camera (default 26 mm / 46° eye-level 0° pitch,
                // interactively adjustable via PageUp/PageDown elevation, ArrowUp/Down pitch, Wheel FOV, Home reset!)
                let dir = if rig.aim_world_dir.length_squared() > 0.01 {
                    rig.aim_world_dir.normalize()
                } else {
                    Vec2::new(0.0, -1.0)
                };
                let yaw_dir = (Quat::from_rotation_y(rig.orbit_rad) * Vec3::new(dir.x, 0.0, dir.y))
                    .normalize_or_zero();
                let eye_y = m(sim.player.elevation_mm) + 1.55 + rig.archviz_eye_offset_y;
                let eye = Vec3::new(
                    m(sim.player.x_mm) - yaw_dir.x * 2.1,
                    eye_y,
                    m(sim.player.z_mm) - yaw_dir.z * 2.1,
                );
                let pitch_rad = rig.archviz_pitch_deg.to_radians();
                let look_horiz = 12.0 * pitch_rad.cos();
                let look_dy = 12.0 * pitch_rad.sin();
                let look = Vec3::new(
                    eye.x + yaw_dir.x * look_horiz,
                    eye_y + look_dy,
                    eye.z + yaw_dir.z * look_horiz,
                );
                (eye, look, rig.archviz_fov_deg)
            };
            tf.translation = eye;
            tf.look_at(look, Vec3::Y);
            let want_fov = fov_deg.to_radians();
            match proj.as_mut() {
                Projection::Perspective(p) => {
                    p.fov = want_fov;
                    p.near = ARCHVIZ_PERSP_NEAR_M;
                    p.far = ARCHVIZ_PERSP_FAR_M;
                }
                _ => {
                    *proj = Projection::Perspective(PerspectiveProjection {
                        fov: want_fov,
                        near: ARCHVIZ_PERSP_NEAR_M,
                        far: ARCHVIZ_PERSP_FAR_M,
                        ..default()
                    });
                }
            }
            fog.falloff = if sim.player.is_indoors || tomb_render::is_subterranean_active(sim) {
                FogFalloff::Linear {
                    start: 800.0,
                    end: 3_600.0,
                }
            } else if jianghu_world::linan::SITE.contains(sim.player.x_mm, sim.player.z_mm) {
                FogFalloff::Linear {
                    start: 10.0,
                    end: 127.0,
                }
            } else {
                FogFalloff::Linear {
                    start: 340.0,
                    end: 3_400.0,
                }
            };
            return;
        }

        let offset = Quat::from_rotation_y(rig.counter_view.bearing(rig.orbit_rad)) * CAMERA_OFFSET;
        let focus = focus + shake;
        tf.translation = focus + offset;
        tf.look_at(focus, Vec3::Y);
        if shake_roll.abs() > 1e-6 {
            tf.rotate_local_z(shake_roll);
        }
        let charge_tighten = 1.0 - sim.deck.charge_ratio() * 0.045;
        let ult_pulse = if sim.player.ultimate_iframe_ticks > 0 {
            let u = (f32::from(sim.player.ultimate_iframe_ticks) / 42.0).clamp(0.0, 1.0);
            1.0 - (u * std::f32::consts::PI).sin() * 0.11
        } else {
            1.0
        };
        let scale = zoom * charge_tighten * ult_pulse;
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
    mut cap: Option<ResMut<OffscreenCapture>>,
    cam_q: Query<(&Transform, &Projection), PlayCamera>,
    mut recorder: Option<ResMut<LifetimeTrackRecorder>>,
    mut exit: MessageWriter<AppExit>,
) {
    let Some(ref mut rec) = recorder else {
        return;
    };
    if cap.as_ref().is_some_and(|c| c.finished) {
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
    let (cam_pos, view_scale) = cam_q.single().map_or((Vec3::ZERO, rig.zoom), |(tf, proj)| {
        (
            tf.translation,
            match proj {
                Projection::Orthographic(view) => view.scale,
                _ => rig.zoom,
            },
        )
    });
    if let Err(error) = rec.record_frame(
        frame,
        &sim_res.0,
        tod.phase,
        cam_pos,
        view_scale,
        rig.counter_view.bearing(rig.orbit_rad),
        fps_res.fps,
        dt_step.move_requested,
        world_map.open,
        kf_stem,
    ) {
        if let Some(capture) = cap.as_mut() {
            exit.write(capture.abort(&error));
        } else {
            eprintln!("[jianghu_track_qa] {error}");
        }
    }
}
