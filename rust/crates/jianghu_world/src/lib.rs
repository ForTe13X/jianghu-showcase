//! Northern Song Dynasty regional world generator (~2.82M km²) and seamless indoor/outdoor
//! *Yingzao Fashi* multi-district settlement, garden, farmland, terrain, and biome compiler.

pub mod atlas;
pub mod settlement;
pub mod streaming;

pub use atlas::{
    BiomeKind, CircuitInfo, CountyInfo, QINGHE_COUNTY_ID, QINGHE_ORIGIN_CHUNK, REGION_AREA_KM2,
    REGION_CHUNKS_PER_AXIS, REGION_SPAN_KM, SONG_CIRCUITS, SongRegionAtlas,
};
pub use settlement::{
    BoatDef, BreakableWindowDef, BridgeDef, BuildingDef, BuildingId, ChestDef, ClueNodeDef,
    ColumnDef, CoveBankDef, CropPatchDef, CropStyle, CurbStripDef, DistrictDef, DistrictPolicy,
    FenceDef, FloorStyle, FloorZone, GazeboDef, GroundCoverDef, GroundCoverKind, LandmarkGateDef,
    LanternLightDef, MazeGateDef, MazeLeverDef, PathSegmentDef, PierDef, PondDef, PromenadeLampDef,
    PropDef, PropKind, PropMaterial, RaidSiteDef, RaidSiteKind, ResourceNodeDef, RockDef, RoomDef,
    SettlementScene, StairDef, StallDef, TerrainMoundDef, TerrainMoundStyle, TerrainPlatformDef,
    TerrainRampDef, TreeDef, TreeKind, UpperRoomDef, WallDef, WatchtowerDef, WaterfallDef,
    WaypostDef, WorldRegionId,
};
pub use streaming::{ActiveChunkWindow, STREAM_RADIUS_CHUNKS, StreamedChunkSummary};
