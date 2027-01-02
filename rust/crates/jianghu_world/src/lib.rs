//! Northern Song Dynasty regional world generator (~2.82M km²) and seamless indoor/outdoor
//! *Yingzao Fashi* multi-district settlement, garden, farmland, terrain, and biome compiler.

pub mod atlas;
pub mod audit;
pub mod citadel_graph;
pub mod city_arch_critic;
mod clearance;
pub use clearance::people_clear;
pub mod climb_surfaces;
pub mod continent_pcg;
pub mod dungeon;
pub mod geology;
pub mod horizon_waygraph;
pub mod linan;
pub mod macro_interiors;
pub mod outer_bosses_crypts;
mod prop_boundaries;
pub use prop_boundaries::CourtyardBounds;
mod prop_grid;
pub use prop_grid::{MAX_DESTRUCTIBLE_BODIES, PropGrid};
pub mod qinghe;
pub mod regions;
pub mod secret_dungeons;
pub mod settlement;
pub mod settlement_clusters;
pub mod site_nav;
pub mod spec_plane;
pub mod streaming;
pub mod survey_dem;
pub mod zeroclip_crowd;
pub mod zeroclip_v15;

pub use atlas::{
    BiomeKind, CircuitInfo, CountyInfo, QINGHE_COUNTY_ID, QINGHE_ORIGIN_CHUNK, REGION_AREA_KM2,
    REGION_CHUNKS_PER_AXIS, REGION_SPAN_KM, SONG_CIRCUITS, SongRegionAtlas,
};
pub use audit::{
    ArchvizDefect, ArchvizReport, ArchvizRoomInspection, CivicInfrastructureAuditReport,
    OpenWorldSongAuditReport, SongSurveyComplianceReport, UrbanCs2Report, UrbanMetric,
    audit_interior_archviz, audit_living_civic_infrastructure, audit_open_world_songshard,
    audit_song_survey_compliance, audit_urban_planning_cs2,
};
pub use citadel_graph::{
    SpatialEdge, SpatialEdgeKind, SpatialGraph, SpatialGraphAudit, SpatialZone,
    tomb_dungeon_spatial_graph, windcliff_peak_castle_graph,
};
pub use city_arch_critic::{
    BvhBox, CityArchAxis, CityArchAxisResult, CityArchCriticReport, MetricScaleSpec, SceneBvh,
    StructuralFemResult, TrussMember, TrussNode, WAVE1_METRIC_SCALE_SPECS,
    audit_metric_scale_specs, evaluate_song_structural_fem, run_city_arch_critic, solve_dsm_truss,
};
pub use climb_surfaces::{
    CANONICAL_PAGODA_LANDMARKS, ClimbSurfaceKind, ClimbWallHit, ElevatedSurfaceHit,
    MACRO_BUILDING_STOREY_MM, PagodaLandmarkDef, RURAL_FARMHOUSE_WALL_MM, SweptQinggongCollision,
    TERRAIN_CLIMB_MIN_SLOPE_BPS, building_roof_metrics_mm, building_roof_surface_y_mm,
    extended_rooftop_surface_at, query_climb_wall, resolve_qinggong_swept_collision,
    watchtower_roof_surface_y_mm, watchtower_tier_frustums_mm, watchtower_tier_roof_envelopes_mm,
    water_surface_y_at,
};
pub use continent_pcg::{
    CONTINENT_CHUNK_GRID, CONTINENT_CHUNK_M, CONTINENT_CHUNK_SUBDIV, CONTINENT_PLAYABLE_HALF_MM,
    ChunkRoadSlab, ChunkRockPlacement, ChunkSecretLandmark, ChunkShrubKind, ChunkShrubPlacement,
    ChunkStructureKind, ChunkStructurePlacement, ChunkTravelerPlacement, ChunkTreePlacement,
    ChunkVergeKind, ChunkVergeZone, ContinentChunkSpec, HERO_HUB_HALF_M, HeroStampDef,
    SONG_HERO_STAMPS, StampKind, continent_chunk_structure_aabbs_mm, east_west_imperial_road_z,
    generate_song_continent_chunk, is_chunk_inside_hero_hub, macro_expansion_pad_elev,
    nearest_regional_stamp, north_south_imperial_road_x, sample_continent_ground_height_m,
    sample_continent_ground_height_mm, sample_continent_vertex, sample_imperial_road,
    sample_unsuppressed_continent_pebbles_mm, secret_landmarks_in_chunk,
};
pub use dungeon::{
    BOSS_DROP_TIERS, BossDropTierSpec, TOMB_FLOOR_Y_MM, TOMB_WALL_H_MM, TombBossKind,
    TombBossProfile, TombChestDef, TombDungeonLayout, TombGateDef, TombLightBeamPuzzle,
    TombLightSegment, TombMirrorRelay, TombMobSpawn, TombPillarDef, TombPropPlacement,
    TombPuzzleKind, TombPuzzleNode, TombRoomDef, TombRoomRole, TombSiteId, TombSiteMeta,
    TombTrapGrate,
};
pub use geology::{
    GEO_CELL_M, GEO_GRID_N, GEO_MAX_X_M, GEO_MAX_Z_M, GEO_MIN_X_M, GEO_MIN_Z_M, GEO_OASIS_CX_M,
    GEO_OASIS_CZ_M, GEO_OASIS_WATER_Y_M, GEO_RIVER_WATER_Y_M, GeoBiome, GeoEcologyMetrics,
    GeoTerrainField, HERO_HUB_STAMP_RADIUS_M, SONG_CONTINENT_HALF_M, SongLithology, SongMacroBiome,
    SongMacroGeologySample, pick_song_biome_tree_kind, river_center_z, river_half_width,
    sample_forest_grove_density_bps, sample_song_macro_geology,
};
pub use horizon_waygraph::{
    ContinentBridgeSpan, ContinentWaygraph, HighwaySpurDef, HorizonRoutePlan, SpurRoadSample,
    WaygraphNode, apply_parted_sightline_corridors, continent_highway_bridges,
    continent_highway_bridges_for_seed, continent_waygraph, plan_long_horizon_route_mm,
    sample_spur_road,
};
pub use macro_interiors::{
    BUILDING_APRON_GUARD_MM, CourtyardPlanterBed, CutawayDoorway, CutawayRoomRole, CutawayRoomSpec,
    DoorwayWallAxis, FLAGSHIP_PLINTH_MM, InteriorAuditDefect, InteriorPropPlacement,
    M102MacroInteriorsAuditReport, M102NegativeControlSummary, MACRO_CIVIC_ANNEX_CLEARANCE_MM,
    MACRO_PAD_EXCLUSION_ZONES, MIN_CEILING_HEIGHT_MM, MIN_CUTAWAY_ROOMS_PER_CITY,
    MIN_DOORWAY_EGRESS_CLEARANCE_MM, MIN_DOORWAY_HEIGHT_MM, MIN_DOORWAY_WIDTH_MM,
    MIN_PROP_CLEARANCE_MM, MIN_ROOM_SPAN_MM, MIN_WALL_INNER_CLEARANCE_MM, MacroAnnexKind,
    MacroAnnexProp, MacroCityInterior, MacroCityInteriorAudit, MacroCivicAnnex,
    MacroPadExclusionZone, OUTER_MACRO_REGION_COUNT, PAD_RIM_GUARD_MM, PadSuppressionResult,
    PebbleCandidateMm, WALL_THICKNESS_MM, audit_macro_city_interior,
    build_all_macro_city_interiors, build_all_macro_civic_annexes,
    build_courtyard_planter_beds_for_region, build_macro_city_interior,
    build_macro_civic_annexes_for_region, compute_m102_state_hash, count_pad_pebble_intrusions,
    filter_continent_pebbles, interior_prop_half_extents_mm, macro_city_water_boxes_mm,
    macro_pad_exclusion_zones, matching_macro_pad_zone, prop_aabb_clearance_mm,
    run_m102_macro_interiors_audit, run_m102_negative_controls, suppresses_continent_pebble,
};
pub use outer_bosses_crypts::{
    BossCounterWeakness, BossPhaseSpec, BossTelegraphArchetype,
    CRITICAL_BOSS_ARENA_RADIUS_FLOOR_MM, CombatantSkillProfile, CryptDiscoveryTrigger,
    CryptEntranceValidation, CryptRoomRole, CryptSubRoomSpec, DIFFICULTY_CURVE_BOUTS,
    DestructibleCryptProp, DifficultyCurveReport, M106_CANONICAL_AUDIT_SEED,
    M106NegativeControlReport, MAX_NOVICE_WIN_RATE_BPS, MIN_BOSS_ARENA_RADIUS_MM,
    MIN_CRYPT_CEILING_MM, MIN_CRYPT_DEPTH_MM, MIN_CRYPT_DESTRUCTIBLE_PROPS,
    MIN_CRYPT_DOORWAY_SEPARATION_MM, MIN_CRYPT_ROOM_SPAN_MM, MIN_CRYPT_SUB_ROOMS,
    MIN_SKILL_SEPARATION_BPS, MIN_SKILLED_WIN_RATE_BPS, OUTER_WAVE4_5B_CITY_COUNT,
    OUTER_WAVE4_5B_REGIONS, OuterBossCryptAuditReport, OuterBossCryptDefect, OuterBossSpec,
    OuterBossValidation, OuterCityAuditEntry, OuterCityBossCryptPair, SecretCryptEntranceSpec,
    build_all_outer_bosses_and_crypts, dist_2d_mm, evaluate_difficulty_curve,
    outer_boss_spec_for_region, point_to_aabb_dist_mm, run_m106_negative_controls,
    run_m106_outer_bosses_crypts_audit, secret_crypt_entrance_for_region, validate_crypt_entrance,
    validate_outer_boss,
};
pub use regions::{
    BIANJING_VENUE_ANCHORS, CHENGDU_VENUE_ANCHORS, CORE_HUB_DESCRIPTORS, CulturalArchetype,
    DUNHUANG_VENUE_ANCHORS, EXPANSION_MACRO_DESCRIPTORS, GUANGZHOU_VENUE_ANCHORS,
    LINAN_VENUE_ANCHORS, LUOYANG_VENUE_ANCHORS, QUANZHOU_VENUE_ANCHORS, RegionPackDescriptor,
    RegionRegistry, RegionVenueAnchor, RegionalClimate, SHAOLIN_VENUE_ANCHORS,
    SUZHOU_VENUE_ANCHORS, TAISHAN_VENUE_ANCHORS, VenueArchetype, YANGZHOU_VENUE_ANCHORS,
    YANYUN_VENUE_ANCHORS,
};
pub use secret_dungeons::{
    DiscoveryStage, EnvironmentalTellKind, SECRET_REALM_BASE_Y_MM, SECRET_REALM_COUNT,
    SECRET_REALM_FLOOR_STEP_MM, SECRET_REALM_ORIGIN_Z_MM, SECRET_REALM_SPECS,
    SECRET_REALM_STRIDE_X_MM, SECRET_REALM_WALK_RADIUS_MM, SecretBridgeDef, SecretCityServiceKind,
    SecretCityServiceNode, SecretClueNodeDef, SecretCorridorDef, SecretEntranceKind,
    SecretPillarDef, SecretPropDef, SecretPuzzleKind, SecretRealmArchetype, SecretRealmBfsProof,
    SecretRealmId, SecretRealmLayout, SecretRealmSpec, SecretRoomDef, SecretRoomRole,
    SecretShortcutLever, SecretTrapDef, SecretTrapKind, SecretTreasureAlcove,
};
pub use settlement::{
    BoatDef, BreakableWindowDef, BridgeDef, BuildingDef, BuildingId, CatenaryLanternDef, ChestDef,
    ClueNodeDef, ColumnDef, CoveBankDef, CropPatchDef, CropStyle, CurbStripDef, DistrictDef,
    DistrictPolicy, FenceDef, FloorStyle, FloorZone, GazeboDef, GroundCoverDef, GroundCoverKind,
    HorseMountDef, LandmarkGateDef, LanternLightDef, MazeGateDef, MazeLeverDef, MilestoneSteleDef,
    PathSegmentDef, PierDef, PondDef, PressurePlateDef, PromenadeLampDef, PropDef, PropKind,
    PropMaterial, RaidSiteDef, RaidSiteKind, ResourceNodeDef, RockDef, RoomDef, RuralFarmhouseDef,
    SettlementScene, SignalBeaconDef, StairDef, StallDef, StaticWorldObstacle, SubstanceKind,
    SubstanceProps, TeaShedDef, TerrainMoundDef, TerrainMoundStyle, TerrainPlatformDef,
    TerrainRampDef, TreeDef, TreeKind, UpperRoomDef, WallDef, WallTurretDef, WatchtowerDef,
    WaterfallDef, WaypostDef, WoodlandCreekDef, WorldRegionId, push_circle_out_of_disc,
};
pub use site_nav::{
    CivicVenueAnchor, CivicVenueKind, NavEdge, SettlementNavGraph, SettlementPathPlan,
    SettlementWaypointMm, SiteCapability, SiteNode, SiteNodeKind, build_civic_venue_registry,
    plan_settlement_path_mm, prop_kind_capability,
};
pub use spec_plane::{
    BANNED_SPEC_TOKENS, MAX_ANATOMY_TAB, MAX_EYE_Y_MM, MAX_FOV_DEG_X10, MAX_ISO_ZOOM_BPS,
    MAX_REGION_ID, MAX_TIME_OF_DAY_BPS, MAX_WEATHER_ID, MIN_EYE_Y_MM, MIN_FOV_DEG_X10,
    MIN_ISO_ZOOM_BPS, SPEC_LATENCY_BUDGET_US, SPEC_MAX_BYTES, SPEC_MAX_JSON_DEPTH,
    SPEC_SCHEMA_VERSION, SpecBlocklistProbeResult, SpecCameraPreset, SpecError, SpecHotReloadCache,
    SpecNegControlSummary, SpecPlaneDoc, SpecReloadOutcome, SpecRuleId, SpecShowcaseBeat,
    SpecViewMode, SpecViolation, find_banned_token, fnv1a_64, is_valid_snake_case,
    load_and_validate_spec_bytes, load_and_validate_spec_str, parse_spec_doc_bytes,
    parse_spec_doc_str, run_spec_plane_negative_controls, validate_spec_doc,
};
pub use streaming::{ActiveChunkWindow, STREAM_RADIUS_CHUNKS, StreamedChunkSummary};
pub use survey_dem::{DemSample, SongChinaDem};
pub use zeroclip_crowd::{
    CROWD_CLOTH_MIN_CLEARANCE_MM, CROWD_LIMB_MIN_CLEARANCE_MM, CROWD_SOLE_MIN_CLEARANCE_MM,
    CROWD_ZEROCLIP_BUDGET_US, CrowdActorInput, CrowdActorPosture, CrowdActorResolution,
    CrowdNegControlAudit, CrowdZeroClipConfig, CrowdZeroClipFrameMetrics, CrowdZeroClipScene,
    CrowdZeroClipSceneBuilder, CrowdZeroClipSolver, MAX_STREAM_VERTICES, ProbeOverlap,
    SkinnedVertexKind, SkinnedVertexSample, SkinnedVertexStream, WorldDiningSet,
    run_crowd_zeroclip_negative_control,
};
pub use zeroclip_v15::{
    Aabb3, BvhSignedQueryHit, DinerPoseFrame, FurnAffordanceSDF, LegacyProxyAuditResult,
    LegacyThreeCapsuleProxy, OGC_MIN_CLEARANCE_FLOOR_MM, OGC_OUTWARD_HEMISPHERE_DOT,
    OgcClothResult, OgcWorkspace, ProxyVsBvhAudit, Quat, SdfObstacle, SdfObstacleKind,
    SettledProp6DofResult, SitTrajectoryAudit, SlopePropSpec, SweptCcdResult, SwivelIkResult,
    TerrainSlopeSurface, TriangleBvh, TriangleMesh, TriangleOverlapReport, Vec3 as ZeroClipVec3,
    ZeroClipV15AuditReport, compute_ogc_safety_bubbles, evaluate_naive_sit_trajectory,
    evaluate_zeroclip_sit_trajectory, ipc_barrier, ogc_resolve_single_sided_cloth, ray_triangle_mt,
    run_proxy_vs_bvh_negative_control, run_zeroclip_v15_audit, segment_segment_distance,
    settle_prop_6dof_on_slope, solve_swivel_sdf_ik, solve_twostage_zeroclip_arm_ik,
    swept_capsule_ccd_4x, triangles_intersect_exact,
};
