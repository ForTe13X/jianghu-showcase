//! Northern Song Dynasty regional world generator (~2.82M km²) and seamless indoor/outdoor
//! *Yingzao Fashi* multi-district settlement, garden, farmland, terrain, and biome compiler.

pub mod atlas;
pub mod audit;
pub mod citadel_graph;
pub mod city_arch_critic;
pub mod continent_pcg;
pub mod dungeon;
pub mod geology;
pub mod regions;
pub mod settlement;
pub mod streaming;
pub mod survey_dem;

pub use atlas::{
    BiomeKind, CircuitInfo, CountyInfo, QINGHE_COUNTY_ID, QINGHE_ORIGIN_CHUNK, REGION_AREA_KM2,
    REGION_CHUNKS_PER_AXIS, REGION_SPAN_KM, SONG_CIRCUITS, SongRegionAtlas,
};
pub use audit::{
    ArchvizDefect, ArchvizReport, ArchvizRoomInspection, OpenWorldSongAuditReport,
    SongSurveyComplianceReport, UrbanCs2Report, UrbanMetric, audit_interior_archviz,
    audit_open_world_songshard, audit_song_survey_compliance, audit_urban_planning_cs2,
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
pub use continent_pcg::{
    CONTINENT_CHUNK_GRID, CONTINENT_CHUNK_M, CONTINENT_CHUNK_SUBDIV, CONTINENT_PLAYABLE_HALF_MM,
    ChunkRoadSlab, ChunkRockPlacement, ChunkStructureKind, ChunkStructurePlacement,
    ChunkTravelerPlacement, ChunkTreePlacement, ContinentChunkSpec, HERO_HUB_HALF_M, HeroStampDef,
    SONG_HERO_STAMPS, StampKind, east_west_imperial_road_z, generate_song_continent_chunk,
    is_chunk_inside_hero_hub, macro_expansion_pad_elev, nearest_regional_stamp,
    north_south_imperial_road_x, sample_continent_ground_height_m,
    sample_continent_ground_height_mm, sample_imperial_road,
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
    SongMacroGeologySample, river_center_z, river_half_width, sample_song_macro_geology,
};
pub use regions::{
    BIANJING_VENUE_ANCHORS, CHENGDU_VENUE_ANCHORS, CORE_HUB_DESCRIPTORS, CulturalArchetype,
    DUNHUANG_VENUE_ANCHORS, EXPANSION_MACRO_DESCRIPTORS, GUANGZHOU_VENUE_ANCHORS,
    LINAN_VENUE_ANCHORS, LUOYANG_VENUE_ANCHORS, QUANZHOU_VENUE_ANCHORS, RegionPackDescriptor,
    RegionRegistry, RegionVenueAnchor, RegionalClimate, SHAOLIN_VENUE_ANCHORS,
    SUZHOU_VENUE_ANCHORS, TAISHAN_VENUE_ANCHORS, VenueArchetype, YANGZHOU_VENUE_ANCHORS,
    YANYUN_VENUE_ANCHORS,
};
pub use settlement::{
    BoatDef, BreakableWindowDef, BridgeDef, BuildingDef, BuildingId, CatenaryLanternDef, ChestDef,
    ClueNodeDef, ColumnDef, CoveBankDef, CropPatchDef, CropStyle, CurbStripDef, DistrictDef,
    DistrictPolicy, FenceDef, FloorStyle, FloorZone, GazeboDef, GroundCoverDef, GroundCoverKind,
    HorseMountDef, LandmarkGateDef, LanternLightDef, MazeGateDef, MazeLeverDef, MilestoneSteleDef,
    PathSegmentDef, PierDef, PondDef, PressurePlateDef, PromenadeLampDef, PropDef, PropKind,
    PropMaterial, RaidSiteDef, RaidSiteKind, ResourceNodeDef, RockDef, RoomDef, RuralFarmhouseDef,
    SettlementScene, SignalBeaconDef, StairDef, StallDef, SubstanceKind, SubstanceProps,
    TeaShedDef, TerrainMoundDef, TerrainMoundStyle, TerrainPlatformDef, TerrainRampDef, TreeDef,
    TreeKind, UpperRoomDef, WallDef, WallTurretDef, WatchtowerDef, WaterfallDef, WaypostDef,
    WoodlandCreekDef, WorldRegionId,
};
pub use streaming::{ActiveChunkWindow, STREAM_RADIUS_CHUNKS, StreamedChunkSummary};
pub use survey_dem::{DemSample, SongChinaDem};
