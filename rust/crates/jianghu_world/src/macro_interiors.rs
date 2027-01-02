//! M102 — Outer Macro-City Cutaway Interiors (`18/18` Regions `R14–R31`) &
//! Continent-PCG Macro Architectural Pad Pebble Suppression (`外域18城可入剖面室内与宏城台基碎石清理`).
//!
//! Closes Report-70 High Gap #2 (`WORLD_ATLAS_BREADTH`):
//! 1. Authors deterministic, walkable Northern Song *Yingzao Fashi* multi-room cutaway interior
//!    blueprints (`MacroCityInterior`, `CutawayRoomSpec`, `CutawayDoorway`, `InteriorPropPlacement`)
//!    for ALL **18 outer continent macro cities (`R14–R31`, Waves 1–5B)**.
//! 2. Enforces strict millimeter architectural clearances (`rooms >= 2`, `ceiling_mm >= 3_200`,
//!    `min_span_mm >= 3_600`, `doorway_width_mm >= 1_600`, `min_prop_clearance_mm >= 350`,
//!    `min_wall_clearance_mm >= 120`, zero wall clips, zero prop overlaps, zero blocked doors,
//!    100% BFS exterior-to-interior room reachability).
//! 3. Provides zero-allocation `MacroPadExclusionZone` registry (`suppresses_continent_pebble` and
//!    `filter_continent_pebbles`) hooked directly into `continent_pcg::generate_song_continent_chunk`
//!    so residual continent-PCG pebbles/boulders NEVER intrude inside any outer macro architectural
//!    pad or cutaway flagship building footprint.
//!
//! Pure deterministic integer/millimeter simulation code: zero SceneTree/Bevy dependencies,
//! zero floating-point transcendental math, zero global RNG.

use crate::{
    FloorStyle, PropKind, WorldRegionId,
    continent_pcg::{
        CONTINENT_CHUNK_M, generate_song_continent_chunk, sample_unsuppressed_continent_pebbles_mm,
    },
    regions::EXPANSION_MACRO_DESCRIPTORS,
    settlement_clusters::{
        RegionalClusterId, SettlementTier, regional_cluster_for_region, settlement_tier_for_region,
    },
};
use jianghu_core::{StateHash, isqrt_u64};
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

/// Exact count of outer `24 km × 24 km` continent macro regions (`R14–R31`).
pub const OUTER_MACRO_REGION_COUNT: usize = 18;
/// Minimum connected cutaway rooms required per outer macro city flagship building.
pub const MIN_CUTAWAY_ROOMS_PER_CITY: usize = 2;
/// Minimum clear floor-to-beam ceiling height in millimeters (`3.20 m`).
pub const MIN_CEILING_HEIGHT_MM: i32 = 3_200;
/// Minimum clear interior room span along X or Z in millimeters (`3.60 m`).
pub const MIN_ROOM_SPAN_MM: i32 = 3_600;
/// Minimum clear unobstructed doorway width in millimeters (`1.60 m`).
pub const MIN_DOORWAY_WIDTH_MM: i32 = 1_600;
/// Minimum doorway lintel clearance height in millimeters (`2.40 m`).
pub const MIN_DOORWAY_HEIGHT_MM: i32 = 2_400;
/// Minimum doorway threshold egress corridor depth in millimeters (`0.90 m`).
pub const MIN_DOORWAY_EGRESS_CLEARANCE_MM: i32 = 900;
/// Minimum edge-to-edge clearance between any two solid interior props in millimeters (`350 mm`).
pub const MIN_PROP_CLEARANCE_MM: i32 = 350;
/// Standard Northern Song *Yingzao Fashi* timber-plaster interior/exterior wall thickness (`280 mm`).
pub const WALL_THICKNESS_MM: i32 = 280;
/// Minimum clearance from any room interior wall face to a solid prop's bounding box (`120 mm`).
pub const MIN_WALL_INNER_CLEARANCE_MM: i32 = 120;
/// Plinth step height elevating flagship cutaway floors above the stone macro pad (`150 mm`).
pub const FLAGSHIP_PLINTH_MM: i32 = 150;
/// Protective outer skirt around each macro pad radius (`2.0 m`) preventing rim boulder overhang.
pub const PAD_RIM_GUARD_MM: i32 = 2_000;
/// Exterior stone apron clearance around every cutaway flagship building footprint (`3.0 m`).
pub const BUILDING_APRON_GUARD_MM: i32 = 3_000;

/// Functional role of an outer macro-city cutaway room.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum CutawayRoomRole {
    FrontHall = 0,
    GuildExchange = 1,
    LectureHall = 2,
    TeaPavilion = 3,
    CraftWorkshop = 4,
    InnerStudy = 5,
    SutraLibrary = 6,
    TreasuryVault = 7,
    GarrisonCommand = 8,
    CaravanDormitory = 9,
    RitualSanctuary = 10,
    BrineCountingRoom = 11,
    /// W20-6: Second-storey elevated Song balcony gallery / archive loft (`二楼雅阁`).
    UpperGallery = 12,
    /// W20-6: Segmented residential ward courtyard parlor (`民居堂屋`).
    ResidentialParlor = 13,
    /// W20-6: Walled residential kitchen & hearth room (`民居灶房`).
    KitchenHearth = 14,
    /// W20-6: Walled residential washroom & bathing chamber (`民居盥洗间`).
    WashroomBath = 15,
    /// W20-6: Walled private residential bedroom (`<= 2` beds, `私密卧室`).
    PrivateBedroom = 16,
    /// W20-6: Outer civic ward gatehouse guard / tally chamber (`坊门仪门`).
    CivicGatehouse = 17,
    /// W20-6: Satellite-town commercial market hall (`市集商肆`).
    MarketStallHall = 18,
    /// W20-6: Village/hamlet primary resource extraction or post-stable facility (`营生作场`).
    ResourceFacility = 19,
}

impl CutawayRoomRole {
    pub const fn label_en(self) -> &'static str {
        match self {
            Self::FrontHall => "Front Hall",
            Self::GuildExchange => "Guild Exchange",
            Self::LectureHall => "Lecture Hall",
            Self::TeaPavilion => "Tea Pavilion",
            Self::CraftWorkshop => "Craft Workshop",
            Self::InnerStudy => "Inner Study",
            Self::SutraLibrary => "Sutra Library",
            Self::TreasuryVault => "Treasury Vault",
            Self::GarrisonCommand => "Garrison Command",
            Self::CaravanDormitory => "Caravan Dormitory",
            Self::RitualSanctuary => "Ritual Sanctuary",
            Self::BrineCountingRoom => "Brine Counting Room",
            Self::UpperGallery => "Upper Gallery",
            Self::ResidentialParlor => "Residential Parlor",
            Self::KitchenHearth => "Kitchen Hearth",
            Self::WashroomBath => "Washroom & Bath",
            Self::PrivateBedroom => "Private Bedroom",
            Self::CivicGatehouse => "Civic Gatehouse",
            Self::MarketStallHall => "Market Stall Hall",
            Self::ResourceFacility => "Resource Facility",
        }
    }

    pub const fn label_zh(self) -> &'static str {
        match self {
            Self::FrontHall => "正厅大堂",
            Self::GuildExchange => "行会交子厅",
            Self::LectureHall => "明伦讲堂",
            Self::TeaPavilion => "品茗诗堂",
            Self::CraftWorkshop => "百工精作坊",
            Self::InnerStudy => "内轩书斋",
            Self::SutraLibrary => "藏经秘阁",
            Self::TreasuryVault => "官库账房",
            Self::GarrisonCommand => "镇边军械堂",
            Self::CaravanDormitory => "胡商驿舍",
            Self::RitualSanctuary => "礼圣祭殿",
            Self::BrineCountingRoom => "盐税司算室",
            Self::UpperGallery => "二楼雅阁",
            Self::ResidentialParlor => "民居堂屋",
            Self::KitchenHearth => "民居灶房",
            Self::WashroomBath => "民居盥洗间",
            Self::PrivateBedroom => "私密卧室",
            Self::CivicGatehouse => "坊门仪门",
            Self::MarketStallHall => "市集商肆",
            Self::ResourceFacility => "营生作场",
        }
    }
}

/// Orientation of the wall pierced by a `CutawayDoorway`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum DoorwayWallAxis {
    /// Opening along an East–West wall (passage runs North–South; clear span along X).
    EastWestWall = 0,
    /// Opening along a North–South wall (passage runs East–West; clear span along Z).
    NorthSouthWall = 1,
}

/// Deterministic walkable room specification inside a macro-city cutaway building.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CutawayRoomSpec {
    pub room_id: u8,
    pub code: String,
    pub name_en: String,
    pub name_zh: String,
    pub role: CutawayRoomRole,
    pub floor_level: u8,
    pub floor_y_mm: i32,
    /// Clear walkable interior West wall face in world millimeters.
    pub min_x_mm: i32,
    /// Clear walkable interior East wall face in world millimeters.
    pub max_x_mm: i32,
    /// Clear walkable interior North wall face in world millimeters.
    pub min_z_mm: i32,
    /// Clear walkable interior South wall face in world millimeters.
    pub max_z_mm: i32,
    /// Clear floor-to-beam ceiling height in millimeters (`>= 3_200`).
    pub ceiling_mm: i32,
    pub floor_style: FloorStyle,
    pub window_count: u8,
    pub cutaway_south_wall: bool,
}

impl CutawayRoomSpec {
    #[inline]
    pub const fn span_x_mm(&self) -> i32 {
        self.max_x_mm - self.min_x_mm
    }

    #[inline]
    pub const fn span_z_mm(&self) -> i32 {
        self.max_z_mm - self.min_z_mm
    }

    #[inline]
    pub const fn min_span_mm(&self) -> i32 {
        let sx = self.span_x_mm();
        let sz = self.span_z_mm();
        if sx < sz { sx } else { sz }
    }

    /// Exact integer floor area in square centimeters (`1 m² = 10_000 cm²`).
    #[inline]
    pub const fn area_cm2(&self) -> i64 {
        let sx = self.span_x_mm();
        let sz = self.span_z_mm();
        if sx <= 0 || sz <= 0 {
            0
        } else {
            (sx as i64 * sz as i64) / 100
        }
    }

    #[inline]
    pub const fn contains_point_mm(&self, x_mm: i32, z_mm: i32) -> bool {
        x_mm >= self.min_x_mm
            && x_mm <= self.max_x_mm
            && z_mm >= self.min_z_mm
            && z_mm <= self.max_z_mm
    }
}

/// Deterministic doorway opening linking exterior courtyard or adjacent cutaway rooms.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CutawayDoorway {
    pub doorway_id: u8,
    pub label_en: String,
    pub label_zh: String,
    /// `None` denotes an exterior courtyard entrance; `Some(id)` links two interior rooms.
    pub from_room_id: Option<u8>,
    pub to_room_id: u8,
    pub axis: DoorwayWallAxis,
    pub center_x_mm: i32,
    pub center_z_mm: i32,
    pub floor_y_mm: i32,
    /// Clear unobstructed opening width in millimeters (`>= 1_600`).
    pub width_mm: i32,
    /// Clear lintel height in millimeters (`>= 2_400`).
    pub height_mm: i32,
}

/// Grounded interior prop placement inside a cutaway room (pure millimeter AABB).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct InteriorPropPlacement {
    pub prop_id: u16,
    pub room_id: u8,
    pub kind: PropKind,
    pub label_en: String,
    pub label_zh: String,
    pub x_mm: i32,
    pub y_mm: i32,
    pub z_mm: i32,
    pub half_w_mm: i32,
    pub half_d_mm: i32,
    pub yaw_u16: u16,
    pub is_solid: bool,
}

/// Carved Song granite stone planter bed framing exterior courtyard bamboo/ornamental flora
/// (`竹影石砌花池`) on an outer macro-city hall apron so Phase-2 rendering (`W12-C`) grounds
/// courtyard bamboo inside a recessed soil bed rather than emerging from bare stone slabs.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CourtyardPlanterBed {
    pub planter_id: u8,
    pub flora_kind: PropKind,
    pub label_en: String,
    pub label_zh: String,
    pub x_mm: i32,
    pub y_mm: i32,
    pub z_mm: i32,
    /// Outer carved stone curb half-width along X (`mm`, e.g. `900` = `1.8 m` square curb).
    pub curb_half_w_mm: i32,
    /// Outer carved stone curb half-depth along Z (`mm`).
    pub curb_half_d_mm: i32,
    /// Inner recessed dark-soil bed half-width along X (`mm`, strictly `< curb_half_w_mm`).
    pub soil_half_w_mm: i32,
    /// Inner recessed dark-soil bed half-depth along Z (`mm`, strictly `< curb_half_d_mm`).
    pub soil_half_d_mm: i32,
    /// Carved stone rim height above plaza grade (`mm`, e.g. `320`).
    pub curb_height_mm: i32,
    pub yaw_u16: u16,
}

impl CourtyardPlanterBed {
    /// Axis-aligned outer stone-curb footprint `(min_x, max_x, min_z, max_z)` in millimeters.
    #[inline]
    pub const fn footprint_box_mm(&self) -> (i32, i32, i32, i32) {
        (
            self.x_mm - self.curb_half_w_mm,
            self.x_mm + self.curb_half_w_mm,
            self.z_mm - self.curb_half_d_mm,
            self.z_mm + self.curb_half_d_mm,
        )
    }
}

/// Six distinct Northern Song tier-authentic urban morphologies replacing the legacy 3 flat templates.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize,
)]
#[repr(u8)]
pub enum UrbanMorphologyKind {
    /// Tier 1 Metropolis: 2F grand courtyard flagship + guild hall + 2F segmented residential ward + civic gatehouse.
    MetropolisGrandCourtyard = 0,
    /// Tier 1 Metropolis (Maritime/River Hub): 2F wide customs/river flagship + trade guild + 2F residential ward + gatehouse.
    MetropolisMaritimeHub = 1,
    /// Tier 2 Satellite Town (Commercial/Artisan): 2F commercial flagship + market hall + artisan workshop + segmented townhome.
    #[default]
    SatelliteMarketTown = 2,
    /// Tier 2 Satellite Town (Academy/Caravanserai): 2F cloister/inn flagship + scholar/silk market + craft workshop + quarters.
    SatelliteAcademyTown = 3,
    /// Tier 3 Market Village / Resource Hamlet: 1F vernacular hall + segmented homestead + primary resource facility + threshing plaza.
    VillageHomesteadCluster = 4,
    /// Tier 3 Waystation / Frontier Pass: 1F bastion/relay hall + segmented courier quarters + post stable/armory depot + well plaza.
    WaystationPassCompound = 5,
}

impl UrbanMorphologyKind {
    pub const ALL: [Self; 6] = [
        Self::MetropolisGrandCourtyard,
        Self::MetropolisMaritimeHub,
        Self::SatelliteMarketTown,
        Self::SatelliteAcademyTown,
        Self::VillageHomesteadCluster,
        Self::WaystationPassCompound,
    ];

    pub const fn label_en(self) -> &'static str {
        match self {
            Self::MetropolisGrandCourtyard => "Metropolis Grand Courtyard (2F + Ward)",
            Self::MetropolisMaritimeHub => "Metropolis Maritime/River Hub (2F + Ward)",
            Self::SatelliteMarketTown => "Satellite Commercial Market Town (2F)",
            Self::SatelliteAcademyTown => "Satellite Academy/Caravan Town (2F)",
            Self::VillageHomesteadCluster => "Village Courtyard Homestead Cluster (1F)",
            Self::WaystationPassCompound => "Waystation Pass & Post Compound (1F)",
        }
    }

    pub const fn label_zh(self) -> &'static str {
        match self {
            Self::MetropolisGrandCourtyard => "大府重檐合院坊市",
            Self::MetropolisMaritimeHub => "通津水陆大坊都市",
            Self::SatelliteMarketTown => "卫星县镇市集工坊",
            Self::SatelliteAcademyTown => "州学驿市合院县镇",
            Self::VillageHomesteadCluster => "乡里农舍作场院落",
            Self::WaystationPassCompound => "雄关官驿军民大院",
        }
    }
}

/// Comfortable Northern Song timber staircase linking 1F and 2F rooms with verified slope (`<= 38 deg`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MacroStairSpec {
    pub stair_id: u8,
    pub label_en: String,
    pub label_zh: String,
    pub from_room_id: u8,
    pub to_room_id: u8,
    pub from_floor: u8,
    pub to_floor: u8,
    /// Reachable 1F lower landing center `(x_mm, z_mm)`.
    pub start_x_mm: i32,
    pub start_z_mm: i32,
    /// Reachable 2F upper landing center `(x_mm, z_mm)`.
    pub end_x_mm: i32,
    pub end_z_mm: i32,
    pub base_y_mm: i32,
    pub top_y_mm: i32,
    /// Effective horizontal run across straight or 2-flight Song *zheti* (`折梯`) stair (`mm`).
    pub horizontal_run_mm: i32,
    /// Clear stair tread width (`>= 1_400 mm`).
    pub width_mm: i32,
    /// Clear landing depth at bottom & top (`>= 1_200 mm`).
    pub landing_clearance_mm: i32,
}

impl MacroStairSpec {
    /// Pure-integer rise/run slope in permille (`tan(38 deg) = 781 permille`).
    #[inline]
    pub const fn slope_permille(&self) -> i32 {
        let rise = self.top_y_mm - self.base_y_mm;
        if self.horizontal_run_mm <= 0 {
            10_000
        } else {
            (rise * 1_000) / self.horizontal_run_mm
        }
    }
}

/// Functional archetype of a secondary urban compound building on an outer macro-city pad.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum ClusterBuildingKind {
    GuildHall = 0,
    ResidentialWardCourtyard = 1,
    CivicGatehouse = 2,
    CommercialMarketHall = 3,
    ArtisanWorkshop = 4,
    TownhomeInnQuarters = 5,
    CourtyardHomestead = 6,
    PrimaryResourceFacility = 7,
}

impl ClusterBuildingKind {
    pub const fn label_zh(self) -> &'static str {
        match self {
            Self::GuildHall => "行会公所",
            Self::ResidentialWardCourtyard => "安居坊合院民居",
            Self::CivicGatehouse => "坊门仪门",
            Self::CommercialMarketHall => "市集商肆",
            Self::ArtisanWorkshop => "百工精作坊",
            Self::TownhomeInnQuarters => "坊市客舍民居",
            Self::CourtyardHomestead => "乡里农舍院落",
            Self::PrimaryResourceFacility => "营生作场粮栈",
        }
    }
}

/// Walkable, walled, prop-furnished urban compound building placed cleanly on an outer city pad.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MacroClusterBuilding {
    pub building_id: u8,
    pub code: String,
    pub name_en: String,
    pub name_zh: String,
    pub kind: ClusterBuildingKind,
    pub storeys: u8,
    pub center_x_mm: i32,
    pub center_z_mm: i32,
    pub base_elev_mm: i32,
    pub footprint_min_x_mm: i32,
    pub footprint_max_x_mm: i32,
    pub footprint_min_z_mm: i32,
    pub footprint_max_z_mm: i32,
    pub rooms: Vec<CutawayRoomSpec>,
    pub doorways: Vec<CutawayDoorway>,
    pub props: Vec<InteriorPropPlacement>,
    pub stairs: Vec<MacroStairSpec>,
}

impl MacroClusterBuilding {
    #[inline]
    pub const fn footprint_box_mm(&self) -> (i32, i32, i32, i32) {
        (
            self.footprint_min_x_mm,
            self.footprint_max_x_mm,
            self.footprint_min_z_mm,
            self.footprint_max_z_mm,
        )
    }
}

/// Street and plaza surface category inside an outer macro-city urban cluster plan.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum MacroStreetKind {
    ArterialAvenue = 0,
    MarketStreet = 1,
    WardLane = 2,
    CivicPlaza = 3,
    ThreshingWellPlaza = 4,
}

/// Paved street, market avenue, lane, or plaza connecting buildings across an outer city pad.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MacroStreetSegment {
    pub segment_id: u8,
    pub kind: MacroStreetKind,
    pub label_zh: String,
    pub min_x_mm: i32,
    pub max_x_mm: i32,
    pub min_z_mm: i32,
    pub max_z_mm: i32,
    pub width_mm: i32,
}

/// Grounded urban civic utility fixture (potable well, night lantern, latrine corner) clear of lanes.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MacroUtilityFixture {
    pub fixture_id: u8,
    pub kind: PropKind,
    pub label_en: String,
    pub label_zh: String,
    pub x_mm: i32,
    pub y_mm: i32,
    pub z_mm: i32,
    pub half_w_mm: i32,
    pub half_d_mm: i32,
    pub yaw_u16: u16,
}

/// Complete walkable multi-room cutaway flagship interior for one outer macro city (`R14–R31`),
/// enriched in W20-6 with tier-authentic multi-storey upper floors, segmented residential/guild/
/// workshop/resource cluster compounds, paved street grid, and civic utility fixtures.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MacroCityInterior {
    pub region: WorldRegionId,
    /// Canonical 1-based Song Atlas region number (`14..=31`).
    pub region_index: u8,
    pub wave: u8,
    pub circuit_id: u8,
    pub region_code: String,
    pub region_name_en: String,
    pub region_name_zh: String,
    pub building_code: String,
    pub building_name_en: String,
    pub building_name_zh: String,
    pub anchor_x_mm: i32,
    pub anchor_z_mm: i32,
    pub base_elev_mm: i32,
    pub footprint_min_x_mm: i32,
    pub footprint_max_x_mm: i32,
    pub footprint_min_z_mm: i32,
    pub footprint_max_z_mm: i32,
    pub rooms: Vec<CutawayRoomSpec>,
    pub doorways: Vec<CutawayDoorway>,
    pub props: Vec<InteriorPropPlacement>,
    /// Wave-12 (`W12-B`): Carved stone courtyard soil beds framing flanking bamboo outside the hall.
    #[serde(default)]
    pub courtyard_planters: Vec<CourtyardPlanterBed>,
    /// W20-6: Settlement tier wired directly from `settlement_clusters.rs`.
    #[serde(default)]
    pub settlement_tier: SettlementTier,
    /// W20-6: Parent regional cluster from `settlement_clusters.rs`.
    #[serde(default)]
    pub cluster_id: RegionalClusterId,
    /// W20-6: Distinct tier-authentic urban spatial morphology (`6` morphologies across 18 cities).
    #[serde(default)]
    pub morphology: UrbanMorphologyKind,
    /// W20-6: Realized maximum storey count for this hub (`2` Metropolis/SatelliteTown, `1` Tier-3).
    #[serde(default)]
    pub max_storeys: u8,
    /// W20-6: Second-storey (`floor_level = 1`) flagship rooms for Metropolis & SatelliteTown hubs.
    #[serde(default)]
    pub upper_rooms: Vec<CutawayRoomSpec>,
    /// W20-6: Second-storey internal doorways linking `upper_rooms`.
    #[serde(default)]
    pub upper_doorways: Vec<CutawayDoorway>,
    /// W20-6: Grounded props on `upper_rooms` (`floor_level = 1`).
    #[serde(default)]
    pub upper_props: Vec<InteriorPropPlacement>,
    /// W20-6: Ergonomic timber stairs (`<= 38 deg`) linking 1F flagship to `upper_rooms`.
    #[serde(default)]
    pub stairs: Vec<MacroStairSpec>,
    /// W20-6: Tier-authentic urban compound buildings (guild hall, segmented residential ward/townhome/
    /// homestead, civic gatehouse, commercial market, artisan workshop, primary resource facility).
    #[serde(default)]
    pub cluster_compounds: Vec<MacroClusterBuilding>,
    /// W20-6: Paved arterial avenues, market streets, ward lanes, and plazas across the city pad.
    #[serde(default)]
    pub street_grid: Vec<MacroStreetSegment>,
    /// W20-6: Potable wells, night lanterns, and plaza utilities placed clear of walkways & buildings.
    #[serde(default)]
    pub civic_utilities: Vec<MacroUtilityFixture>,
}

/// Zero-allocation exclusion zone protecting an outer macro city's architectural pad AND
/// cutaway flagship building footprint from residual continent-PCG pebble/boulder scatter.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct MacroPadExclusionZone {
    pub region: WorldRegionId,
    pub region_index: u8,
    pub region_code: &'static str,
    pub pad_center_x_mm: i32,
    pub pad_center_z_mm: i32,
    /// Underlying flattened plateau radius in millimeters (`94_000..=100_000`).
    pub plateau_radius_mm: i32,
    /// Circular exclusion radius including rim boulder guard (`plateau_radius_mm + PAD_RIM_GUARD_MM`).
    pub pad_exclusion_radius_mm: i32,
    /// Exterior cutaway building footprint AABB expanded by `BUILDING_APRON_GUARD_MM`.
    pub building_min_x_mm: i32,
    pub building_max_x_mm: i32,
    pub building_min_z_mm: i32,
    pub building_max_z_mm: i32,
}

impl MacroPadExclusionZone {
    /// Returns `true` when `(x_mm, z_mm)` lies inside the guarded circular macro architectural pad.
    #[inline]
    pub const fn contains_pad_point_mm(&self, x_mm: i32, z_mm: i32) -> bool {
        let dx = x_mm as i64 - self.pad_center_x_mm as i64;
        let dz = z_mm as i64 - self.pad_center_z_mm as i64;
        let r = self.pad_exclusion_radius_mm as i64;
        dx * dx + dz * dz <= r * r
    }

    /// Returns `true` when `(x_mm, z_mm)` lies strictly inside the flat architectural plateau radius.
    #[inline]
    pub const fn contains_flat_plateau_mm(&self, x_mm: i32, z_mm: i32) -> bool {
        let dx = x_mm as i64 - self.pad_center_x_mm as i64;
        let dz = z_mm as i64 - self.pad_center_z_mm as i64;
        let r = self.plateau_radius_mm as i64;
        dx * dx + dz * dz <= r * r
    }

    /// Returns `true` when `(x_mm, z_mm)` lies inside the guarded cutaway building footprint AABB.
    #[inline]
    pub const fn contains_building_footprint_mm(&self, x_mm: i32, z_mm: i32) -> bool {
        x_mm >= self.building_min_x_mm
            && x_mm <= self.building_max_x_mm
            && z_mm >= self.building_min_z_mm
            && z_mm <= self.building_max_z_mm
    }

    /// Returns `true` when a continent-PCG pebble/boulder at `(x_mm, z_mm)` must be suppressed.
    #[inline]
    pub const fn suppresses_point_mm(&self, x_mm: i32, z_mm: i32) -> bool {
        self.contains_pad_point_mm(x_mm, z_mm) || self.contains_building_footprint_mm(x_mm, z_mm)
    }
}

/// Millimeter world coordinate of a continent-PCG pebble/boulder candidate.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PebbleCandidateMm {
    pub x_mm: i32,
    pub z_mm: i32,
}

/// Deterministic summary of continent-PCG pebble filtering against all 18 macro pad exclusion zones.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PadSuppressionResult {
    pub total_input: usize,
    pub suppressed_count: usize,
    pub retained_count: usize,
    pub pre_suppression_intrusions: usize,
    pub post_suppression_intrusions: usize,
    pub retained: Vec<PebbleCandidateMm>,
    pub suppressed_per_region: [usize; OUTER_MACRO_REGION_COUNT],
}

// =============================================================================
// 1. Single-Source-of-Truth Blueprint Metadata for All 18 Outer Macro Cities
// =============================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum FloorplanKind {
    /// Tier 1 Metropolis grand U-courtyard hall (`15.16 m × 10.76 m`, 3R/4D/16P + 2F gallery).
    MetropolisGrandCourtyard,
    /// Tier 1 Metropolis maritime customs hall (`15.56 m × 10.36 m`, 3R/4D/16P + 2F gallery).
    MetropolisMaritimeCourtyard,
    /// Tier 1 Metropolis river-bluff twin pavilion (`14.56 m × 7.96 m`, 2R/2D/11P + 2F gallery).
    MetropolisBluffTwin,
    /// Tier 2 Satellite commercial/academy courtyard (`14.76 m × 10.56 m`, 3R/4D/16P + 2F loft).
    SatelliteCourtyardHall,
    /// Tier 2 Satellite axial exchange / caravanserai (`12.96 m × 11.16 m`, 2R/2D/12P + 2F loft).
    SatelliteAxialHall,
    /// Tier 2 Satellite canal twin pavilion (`14.36 m × 8.36 m`, 2R/2D/11P + 2F loft).
    SatelliteCanalTwin,
    /// Tier 3 Village/Hamlet courtyard hall (`14.16 m × 10.16 m`, 3R/4D/16P, 1F cap).
    VillageCourtyardHall,
    /// Tier 3 Village/Waystation axial bastion/pilgrim hall (`12.36 m × 10.56 m`, 2R/2D/12P, 1F cap).
    VillageWaystationAxial,
    /// Tier 3 Hamlet/Waystation compact timber twin hall (`13.76 m × 7.56 m`, 2R/2D/11P, 1F cap).
    VillageWaystationTwin,
}

impl FloorplanKind {
    const fn exterior_bounds_offset(self) -> (i32, i32, i32, i32) {
        match self {
            Self::MetropolisGrandCourtyard => (-7_580, 7_580, -5_180, 5_580),
            Self::MetropolisMaritimeCourtyard => (-7_780, 7_780, -4_980, 5_380),
            Self::MetropolisBluffTwin => (-7_280, 7_280, -3_980, 3_980),
            Self::SatelliteCourtyardHall => (-7_380, 7_380, -5_080, 5_480),
            Self::SatelliteAxialHall => (-6_480, 6_480, -5_180, 5_980),
            Self::SatelliteCanalTwin => (-7_180, 7_180, -4_180, 4_180),
            Self::VillageCourtyardHall => (-7_080, 7_080, -4_880, 5_280),
            Self::VillageWaystationAxial => (-6_180, 6_180, -4_980, 5_580),
            Self::VillageWaystationTwin => (-6_880, 6_880, -3_780, 3_780),
        }
    }
}

#[derive(Clone, Copy)]
struct PropSeed {
    kind: PropKind,
    label_en: &'static str,
    label_zh: &'static str,
}

#[derive(Clone, Copy)]
struct MacroCitySeed {
    region: WorldRegionId,
    region_index: u8,
    wave: u8,
    circuit_id: u8,
    region_code: &'static str,
    region_name_en: &'static str,
    region_name_zh: &'static str,
    building_code: &'static str,
    building_name_en: &'static str,
    building_name_zh: &'static str,
    anchor_x_mm: i32,
    anchor_z_mm: i32,
    base_elev_mm: i32,
    plateau_radius_mm: i32,
    /// Offset of the cutaway flagship building center from `(anchor_x_mm, anchor_z_mm)`.
    building_offset_x_mm: i32,
    building_offset_z_mm: i32,
    floorplan: FloorplanKind,
    ceiling_mm: i32,
    floor_style_front: FloorStyle,
    floor_style_inner: FloorStyle,
    room0_code: &'static str,
    room0_en: &'static str,
    room0_zh: &'static str,
    room0_role: CutawayRoomRole,
    room1_code: &'static str,
    room1_en: &'static str,
    room1_zh: &'static str,
    room1_role: CutawayRoomRole,
    room2_code: &'static str,
    room2_en: &'static str,
    room2_zh: &'static str,
    room2_role: CutawayRoomRole,
    /// Five curated solid props for Room 0 (4 used on 2-room plans, 5 on 3-room plans).
    front_props: [PropSeed; 5],
    /// Five curated solid props for Room 1 (5 used on 2-room plans, 4 on 3-room plans).
    inner1_props: [PropSeed; 5],
    /// Four curated solid props for Room 2 (used on `ThreeRoomCourtyard`).
    inner2_props: [PropSeed; 4],
}

const fn ps(kind: PropKind, label_en: &'static str, label_zh: &'static str) -> PropSeed {
    PropSeed {
        kind,
        label_en,
        label_zh,
    }
}

/// Canonical Northern Song flagship cutaway blueprints for all 18 outer macro cities (`R14–R31`).
const OUTER_MACRO_CITY_SEEDS: [MacroCitySeed; OUTER_MACRO_REGION_COUNT] = [
    // R14 — Lin'an West Lake (Wave 1, Liangzhe Circuit)
    MacroCitySeed {
        region: WorldRegionId::LinanWestLake,
        region_index: 14,
        wave: 1,
        circuit_id: 12,
        region_code: "region.liangzhe.linan_westlake",
        region_name_en: "Lin'an West Lake · Su Causeway",
        region_name_zh: "临安西湖 · 苏堤烟柳",
        building_code: "bldg.linan.longjing_tea_pavilion",
        building_name_en: "West Lake Longjing Tea-Pavilion Hall",
        building_name_zh: "西湖龙井品茗正堂",
        anchor_x_mm: 1_850_000,
        anchor_z_mm: 2_200_000,
        base_elev_mm: 1_500,
        plateau_radius_mm: 96_000,
        building_offset_x_mm: 18_000,
        // W25-1: Seat West Lake flagship hall strictly on the dry southern bank (`BANKS[1]`,
        // `Z + 22_000..Z + 96_000`), clearing `CAUSEWAY`, `TERRACE`, `PAVILION` (`Z + 17_000`),
        // `Roaster` (`Z + 15_800`), and shoreline willows with zero roof/stall interpenetration!
        building_offset_z_mm: 32_500,
        floorplan: FloorplanKind::MetropolisGrandCourtyard,
        ceiling_mm: 4_000,
        floor_style_front: FloorStyle::CeladonParlorTile,
        floor_style_inner: FloorStyle::OakParlorPlank,
        room0_code: "room.linan.longjing_main_parlor",
        room0_en: "Longjing Tea Tasting Hall",
        room0_zh: "龙井品茗大堂",
        room0_role: CutawayRoomRole::TeaPavilion,
        room1_code: "room.linan.roasting_room",
        room1_en: "Spring-Leaf Tea Roasting Room",
        room1_zh: "春茶焙制工坊",
        room1_role: CutawayRoomRole::CraftWorkshop,
        room2_code: "room.linan.westlake_poetry_study",
        room2_en: "Su Causeway Guqin Poetry Study",
        room2_zh: "苏堤听琴诗轩",
        room2_role: CutawayRoomRole::InnerStudy,
        front_props: [
            ps(PropKind::TeaTable, "Celadon Tea Table West", "西青瓷茶案"),
            ps(
                PropKind::ServingCounter,
                "Longjing Tea Counter",
                "龙井点茶柜台",
            ),
            ps(
                PropKind::IncenseCenser,
                "Lotus Bronze Censer",
                "莲纹青铜香炉",
            ),
            ps(PropKind::TeaTable, "Celadon Tea Table East", "东青瓷茶案"),
            ps(PropKind::InkScreen, "West Lake Ink Screen", "西湖水墨屏风"),
        ],
        inner1_props: [
            ps(
                PropKind::TeaKettleStove,
                "Charcoal Kettle Stove",
                "银炭煮茶炉",
            ),
            ps(
                PropKind::HerbDryingRack,
                "Tea-Leaf Wither Rack",
                "新茶晾青架",
            ),
            ps(PropKind::WaterCistern, "Tiger-Spring Cistern", "虎跑泉水缸"),
            ps(PropKind::TimberCrate, "Sealed Tea Chest", "封铅贡茶箱"),
            ps(PropKind::WineJar, "Osmanthus Tea Caddy", "桂花茶罐"),
        ],
        inner2_props: [
            ps(PropKind::GuqinStand, "Lacquer Guqin Stand", "蕉叶古琴案"),
            ps(
                PropKind::ScrollBookshelf,
                "Song Poetry Scroll Rack",
                "宋词诗卷书架",
            ),
            ps(PropKind::TeaTable, "Scholar Viewing Table", "赏湖雅席"),
            ps(
                PropKind::JadeDisplayPedestal,
                "Longquan Celadon Vase",
                "龙泉青瓷花尊",
            ),
        ],
    },
    // R15 — Chengdu Brocade (Wave 1, Chengdufu Circuit)
    MacroCitySeed {
        region: WorldRegionId::ChengduBrocade,
        region_index: 15,
        wave: 1,
        circuit_id: 18,
        region_code: "region.chengdu.jinjiang_brocade",
        region_name_en: "Chengdu Brocade Market & Jiaozi Bureau",
        region_name_zh: "成都锦官 · 望江竹市",
        building_code: "bldg.chengdu.jiaozi_brocade_guild",
        building_name_en: "Yizhou Jiaozi Currency & Brocade Guild Hall",
        building_name_zh: "益州交子蜀锦公所",
        anchor_x_mm: -3_200_000,
        anchor_z_mm: 1_650_000,
        base_elev_mm: 3_200,
        plateau_radius_mm: 96_000,
        building_offset_x_mm: -16_000,
        building_offset_z_mm: -14_000,
        floorplan: FloorplanKind::MetropolisGrandCourtyard,
        ceiling_mm: 4_200,
        floor_style_front: FloorStyle::ImperialParquet,
        floor_style_inner: FloorStyle::WarmPinePlank,
        room0_code: "room.chengdu.jiaozi_exchange_hall",
        room0_en: "Jiaozi Note Exchange Hall",
        room0_zh: "交子兑换正厅",
        room0_role: CutawayRoomRole::GuildExchange,
        room1_code: "room.chengdu.brocade_loom_atelier",
        room1_en: "Shu-Brocade Silk Loom Atelier",
        room1_zh: "蜀锦提花织坊",
        room1_role: CutawayRoomRole::CraftWorkshop,
        room2_code: "room.chengdu.copperplate_vault",
        room2_en: "Woodblock & Copperplate Note Vault",
        room2_zh: "交子雕版秘库",
        room2_role: CutawayRoomRole::TreasuryVault,
        front_props: [
            ps(
                PropKind::ServingCounter,
                "Jiaozi Teller Counter",
                "交子核验柜台",
            ),
            ps(PropKind::TeaTable, "Merchant Ledger Table", "商贾核算茶桌"),
            ps(PropKind::BronzeBrazier, "Shu Copper Brazier", "蜀铜暖火盆"),
            ps(
                PropKind::ScrollBookshelf,
                "Currency Seal Archive",
                "官印券册书柜",
            ),
            ps(PropKind::InkScreen, "Jinjiang Silk Screen", "锦江彩绘屏风"),
        ],
        inner1_props: [
            ps(
                PropKind::SilkLoom,
                "Grand Shu-Brocade Loom",
                "大花楼蜀锦织机",
            ),
            ps(PropKind::SilkLoom, "Secondary Twill Loom", "小花织锦机"),
            ps(PropKind::CargoBale, "Dyed Mulberry Silk Bale", "桑蚕彩丝捆"),
            ps(
                PropKind::WaterCistern,
                "Madder Indigo Dye Vat",
                "茜草蓝靛染缸",
            ),
            ps(PropKind::TimberCrate, "Brocade Bolt Crate", "蜀锦贡匹木箱"),
        ],
        inner2_props: [
            ps(
                PropKind::ScrollBookshelf,
                "Printing Block Cabinet",
                "铜版木印架",
            ),
            ps(
                PropKind::TimberCrate,
                "Iron-Bound Reserve Chest",
                "铁箍钱引库箱",
            ),
            ps(
                PropKind::JadeDisplayPedestal,
                "Official Seal Pedestal",
                "交子务官印台",
            ),
            ps(PropKind::TeaTable, "Auditor Assay Desk", "监造司核对案"),
        ],
    },
    // R16 — Dunhuang Mogao (Wave 1, Qinfeng Circuit)
    MacroCitySeed {
        region: WorldRegionId::DunhuangMogao,
        region_index: 16,
        wave: 1,
        circuit_id: 9,
        region_code: "region.qinfeng.dunhuang_mogao",
        region_name_en: "Dunhuang Mogao Grottoes & Caravanserai",
        region_name_zh: "河西敦煌 · 鸣沙石窟",
        building_code: "bldg.dunhuang.mogao_caravan_inn",
        building_name_en: "Dunhuang Mogao Caravan Inn",
        building_name_zh: "敦煌莫高胡商驿馆",
        anchor_x_mm: -4_800_000,
        anchor_z_mm: -2_100_000,
        base_elev_mm: 6_400,
        plateau_radius_mm: 100_000,
        building_offset_x_mm: -18_000,
        building_offset_z_mm: 14_000,
        floorplan: FloorplanKind::SatelliteAxialHall,
        ceiling_mm: 3_800,
        floor_style_front: FloorStyle::CourtyardStone,
        floor_style_inner: FloorStyle::WarmPinePlank,
        room0_code: "room.dunhuang.caravan_hearth_hall",
        room0_en: "Silk-Road Caravan Hearth Hall",
        room0_zh: "丝路胡商炭火大堂",
        room0_role: CutawayRoomRole::FrontHall,
        room1_code: "room.dunhuang.oasis_lodging_chamber",
        room1_en: "Oasis Merchants Lodging & Spice Vault",
        room1_zh: "沙洲客舍与香料内室",
        room1_role: CutawayRoomRole::CaravanDormitory,
        room2_code: "",
        room2_en: "",
        room2_zh: "",
        room2_role: CutawayRoomRole::InnerStudy,
        front_props: [
            ps(
                PropKind::ServingCounter,
                "Caravanserai Tally Bar",
                "驿馆酒水柜台",
            ),
            ps(
                PropKind::BanquetTable,
                "Sogdian Merchant Table",
                "胡商长宴案",
            ),
            ps(
                PropKind::AmphoraCluster,
                "Hexi Grape-Wine Amphorae",
                "河西葡萄美酒坛",
            ),
            ps(
                PropKind::BronzeBrazier,
                "Desert Brass Hearth",
                "大漠青铜火盆",
            ),
            ps(PropKind::CargoBale, "Samarkand Carpet Bale", "西域氍毹货捆"),
        ],
        inner1_props: [
            ps(PropKind::InnBed, "West Caravan Canopy Bed", "西厢胡商木榻"),
            ps(PropKind::InnBed, "East Caravan Canopy Bed", "东厢旅商木榻"),
            ps(PropKind::IncenseCenser, "Frankincense Burner", "乳香铜熏炉"),
            ps(
                PropKind::TimberCrate,
                "Lapis & Jade Trade Chest",
                "青金玉石货箱",
            ),
            ps(
                PropKind::ScrollBookshelf,
                "Mogao Sutra Scroll Rack",
                "莫高写经卷柜",
            ),
        ],
        inner2_props: [
            ps(PropKind::TeaTable, "Unused", "占位"),
            ps(PropKind::TeaTable, "Unused", "占位"),
            ps(PropKind::TeaTable, "Unused", "占位"),
            ps(PropKind::TeaTable, "Unused", "占位"),
        ],
    },
    // R17 — Luoyang Longmen (Wave 2, Jingxibei Circuit)
    MacroCitySeed {
        region: WorldRegionId::LuoyangLongmen,
        region_index: 17,
        wave: 2,
        circuit_id: 3,
        region_code: "region.jingxibei.luoyang_longmen",
        region_name_en: "Luoyang Longmen & Peony Gardens",
        region_name_zh: "洛阳龙门 · 伊水石窟",
        building_code: "bldg.luoyang.longmen_sutra_library",
        building_name_en: "Luoyang Longmen Sutra Library",
        building_name_zh: "洛阳龙门藏经诗阁",
        anchor_x_mm: -1_450_000,
        anchor_z_mm: -1_600_000,
        base_elev_mm: 2_800,
        plateau_radius_mm: 94_000,
        // Placed strictly South of Yi River (`z > -1_594_000`) on the Royal Peony Terrace.
        building_offset_x_mm: -14_000,
        building_offset_z_mm: 20_000,
        floorplan: FloorplanKind::MetropolisGrandCourtyard,
        ceiling_mm: 4_400,
        floor_style_front: FloorStyle::JadeMarbleDais,
        floor_style_inner: FloorStyle::OakParlorPlank,
        room0_code: "room.luoyang.peony_reading_hall",
        room0_en: "Peony Terrace Reading & Rubbing Hall",
        room0_zh: "牡丹台拓碑阅览正堂",
        room0_role: CutawayRoomRole::FrontHall,
        room1_code: "room.luoyang.sutra_archive_wing",
        room1_en: "Longmen Stone-Rubbing Sutra Archive",
        room1_zh: "龙门石刻藏经西阁",
        room1_role: CutawayRoomRole::SutraLibrary,
        room2_code: "room.luoyang.literati_poetry_chamber",
        room2_en: "Western Capital Literati Poetry Room",
        room2_zh: "西京耆英诗社东轩",
        room2_role: CutawayRoomRole::InnerStudy,
        front_props: [
            ps(
                PropKind::ScrollBookshelf,
                "Stele Rubbing Shelf",
                "龙门造像拓片架",
            ),
            ps(
                PropKind::TeaTable,
                "Peony Reading Desk West",
                "西牡丹阅书案",
            ),
            ps(
                PropKind::IncenseCenser,
                "Sandalwood Tripod Censer",
                "檀香三足鼎炉",
            ),
            ps(
                PropKind::TeaTable,
                "Peony Reading Desk East",
                "东牡丹阅书案",
            ),
            ps(PropKind::InkScreen, "Yi River Ink Screen", "伊水石窟画屏"),
        ],
        inner1_props: [
            ps(
                PropKind::ScrollBookshelf,
                "Tripitaka Cedar Case North",
                "北柏木大藏经柜",
            ),
            ps(
                PropKind::ScrollBookshelf,
                "Tripitaka Cedar Case West",
                "西柏木经卷柜",
            ),
            ps(
                PropKind::ScrollBookshelf,
                "Calligraphy Folio Case",
                "碑帖善本柜",
            ),
            ps(
                PropKind::JadeDisplayPedestal,
                "Gilt Sutra Reliquary",
                "鎏金经函玉座",
            ),
            ps(PropKind::TeaTable, "Copyist Desk", "抄经长案"),
        ],
        inner2_props: [
            ps(PropKind::GuqinStand, "Luoyang Pine Guqin", "洛阳松纹古琴"),
            ps(PropKind::TeaTable, "Sima Guang Study Desk", "资治编修书案"),
            ps(
                PropKind::TeaKettleStove,
                "Scholar Tea Brazier",
                "煮茗红泥炉",
            ),
            ps(PropKind::InkScreen, "Peony Blossom Screen", "国色牡丹屏风"),
        ],
    },
    // R18 — Yangzhou Canal (Wave 2, Huainandong Circuit)
    MacroCitySeed {
        region: WorldRegionId::YangzhouCanal,
        region_index: 18,
        wave: 2,
        circuit_id: 10,
        region_code: "region.huainan.yangzhou_canal",
        region_name_en: "Yangzhou 24-Bridge Grand Canal Locks",
        region_name_zh: "扬州二十四桥 · 漕运盐坊",
        building_code: "bldg.yangzhou.lianghuai_salt_hall",
        building_name_en: "Lianghuai Grand Canal Salt-Commission Hall",
        building_name_zh: "两淮运河盐运司堂",
        anchor_x_mm: 2_100_000,
        anchor_z_mm: 650_000,
        base_elev_mm: 1_200,
        plateau_radius_mm: 94_000,
        building_offset_x_mm: 20_000,
        building_offset_z_mm: 14_000,
        floorplan: FloorplanKind::SatelliteCanalTwin,
        ceiling_mm: 4_000,
        floor_style_front: FloorStyle::CeladonParlorTile,
        floor_style_inner: FloorStyle::ConstableSlate,
        room0_code: "room.yangzhou.salt_guild_reception",
        room0_en: "Twenty-Four Bridge Salt-Guild Hall",
        room0_zh: "两淮盐商议事大堂",
        room0_role: CutawayRoomRole::GuildExchange,
        room1_code: "room.yangzhou.canal_tally_vault",
        room1_en: "Grand Canal Sluice & Salt-Voucher Vault",
        room1_zh: "漕运盐引核算库房",
        room1_role: CutawayRoomRole::BrineCountingRoom,
        room2_code: "",
        room2_en: "",
        room2_zh: "",
        room2_role: CutawayRoomRole::InnerStudy,
        front_props: [
            ps(
                PropKind::ServingCounter,
                "Salt-Voucher Counter",
                "盐引签发柜台",
            ),
            ps(
                PropKind::BanquetTable,
                "Guild Banquet Table",
                "扬州盐商长案",
            ),
            ps(
                PropKind::GuqinStand,
                "Moonlight Pipa & Guqin",
                "明月雅乐琴台",
            ),
            ps(
                PropKind::TeaKettleStove,
                "Yangzhou Green-Tea Stove",
                "绿杨春煮茶灶",
            ),
            ps(PropKind::InkScreen, "Canal Lock Map Screen", "真州复闸图屏"),
        ],
        inner1_props: [
            ps(
                PropKind::ScrollBookshelf,
                "Canal Manifest Archive",
                "漕船货单书架",
            ),
            ps(
                PropKind::TimberCrate,
                "Brine Assay Chest North",
                "北验盐官箱",
            ),
            ps(
                PropKind::TimberCrate,
                "Brine Assay Chest South",
                "南验盐官箱",
            ),
            ps(
                PropKind::WaterCistern,
                "Canal Salinity Test Vat",
                "卤水比重铜缸",
            ),
            ps(
                PropKind::JadeDisplayPedestal,
                "Salt Commissioner Seal",
                "盐运使印台",
            ),
        ],
        inner2_props: [
            ps(PropKind::TeaTable, "Unused", "占位"),
            ps(PropKind::TeaTable, "Unused", "占位"),
            ps(PropKind::TeaTable, "Unused", "占位"),
            ps(PropKind::TeaTable, "Unused", "占位"),
        ],
    },
    // R19 — Yanyun Pass (Wave 2, Hebei Circuit)
    MacroCitySeed {
        region: WorldRegionId::YanyunPass,
        region_index: 19,
        wave: 2,
        circuit_id: 6,
        region_code: "region.hebei.yanyun_pass",
        region_name_en: "Yanyun Frontier Pass & Horse Market",
        region_name_zh: "燕云雄关 · 居庸烽燧",
        building_code: "bldg.yanyun.juyong_garrison_hall",
        building_name_en: "Juyong Pass Frontier Garrison Command Hall",
        building_name_zh: "居庸雄关镇边军署",
        anchor_x_mm: -650_000,
        anchor_z_mm: -3_900_000,
        base_elev_mm: 9_800,
        plateau_radius_mm: 96_000,
        building_offset_x_mm: 16_000,
        building_offset_z_mm: 16_000,
        floorplan: FloorplanKind::VillageWaystationAxial,
        ceiling_mm: 3_800,
        floor_style_front: FloorStyle::FortressAshlar,
        floor_style_inner: FloorStyle::ConstableSlate,
        room0_code: "room.yanyun.garrison_war_room",
        room0_en: "Juyong Garrison War-Map Hall",
        room0_zh: "居庸镇边沙盘正堂",
        room0_role: CutawayRoomRole::GarrisonCommand,
        room1_code: "room.yanyun.frontier_armory_vault",
        room1_en: "Iron Armor & Signal-Beacon Armory",
        room1_zh: "玄甲兵械与烽火库",
        room1_role: CutawayRoomRole::TreasuryVault,
        room2_code: "",
        room2_en: "",
        room2_zh: "",
        room2_role: CutawayRoomRole::InnerStudy,
        front_props: [
            ps(
                PropKind::BanquetTable,
                "Frontier Sand-Table Desk",
                "边防堪舆公案",
            ),
            ps(PropKind::WarDrum, "Pass Alarm War Drum", "聚将牛皮战鼓"),
            ps(
                PropKind::WeaponRack,
                "Song Halberd Rack West",
                "西排宋制长戟架",
            ),
            ps(
                PropKind::BronzeBrazier,
                "Northern Coal Brazier",
                "边塞炭火铜盆",
            ),
            ps(PropKind::WeaponRack, "Crossbow Rack East", "东排神臂弓架"),
        ],
        inner1_props: [
            ps(PropKind::WeaponRack, "Heavy Polearm Rack", "重甲长矛架"),
            ps(PropKind::TimberCrate, "Arrow Quiver Crate", "羽箭军需箱"),
            ps(PropKind::ForgeAnvil, "Armorer Repair Anvil", "修甲精铁砧"),
            ps(
                PropKind::ScrollBookshelf,
                "Scout Dispatch Cabinet",
                "斥候军报档柜",
            ),
            ps(
                PropKind::OilPressVat,
                "Beacon Signal Oil Vat",
                "烽燧狼烟油缸",
            ),
        ],
        inner2_props: [
            ps(PropKind::TeaTable, "Unused", "占位"),
            ps(PropKind::TeaTable, "Unused", "占位"),
            ps(PropKind::TeaTable, "Unused", "占位"),
            ps(PropKind::TeaTable, "Unused", "占位"),
        ],
    },
    // R20 — Guangzhou Fanfang (Wave 3, Guangnandong Circuit)
    MacroCitySeed {
        region: WorldRegionId::GuangzhouFanfang,
        region_index: 20,
        wave: 3,
        circuit_id: 22,
        region_code: "region.guangnan.guangzhou_fanfang",
        region_name_en: "Guangzhou Fanfang Maritime Quarter",
        region_name_zh: "广州番坊 · 南海波斯市",
        building_code: "bldg.guangzhou.fanfang_spice_exchange",
        building_name_en: "Guangzhou Fanfang Maritime Spice Exchange",
        building_name_zh: "广州番坊市舶香料堂",
        anchor_x_mm: 1_600_000,
        anchor_z_mm: 4_600_000,
        base_elev_mm: 800,
        plateau_radius_mm: 96_000,
        // Strictly North of Pearl River quay (`z <= 4_602_000`).
        building_offset_x_mm: 16_000,
        building_offset_z_mm: -18_000,
        floorplan: FloorplanKind::MetropolisMaritimeCourtyard,
        ceiling_mm: 4_200,
        floor_style_front: FloorStyle::CourtyardStone,
        floor_style_inner: FloorStyle::CeladonParlorTile,
        room0_code: "room.guangzhou.maritime_customs_hall",
        room0_en: "Shibosi Maritime Customs & Spice Hall",
        room0_zh: "市舶司香料验税大堂",
        room0_role: CutawayRoomRole::GuildExchange,
        room1_code: "room.guangzhou.aromatics_vault",
        room1_en: "Frankincense & Agarwood Bonded Vault",
        room1_zh: "沉香乳香官仓西库",
        room1_role: CutawayRoomRole::TreasuryVault,
        room2_code: "room.guangzhou.persian_envoy_parlor",
        room2_en: "Nanhai Overseas Merchants Parlor",
        room2_zh: "南海蕃商迎客东阁",
        room2_role: CutawayRoomRole::TeaPavilion,
        front_props: [
            ps(
                PropKind::ServingCounter,
                "Shibosi Customs Counter",
                "市舶司抽分柜台",
            ),
            ps(
                PropKind::AmphoraCluster,
                "Persian Rosewater Amphorae",
                "波斯蔷薇露陶瓮",
            ),
            ps(
                PropKind::IncenseCenser,
                "Nanhai Agarwood Censer",
                "南海沉香青铜炉",
            ),
            ps(
                PropKind::CargoBale,
                "Clove & Pepper Spice Bale",
                "丁香胡椒货捆",
            ),
            ps(
                PropKind::InkScreen,
                "Monsoon Sea-Chart Screen",
                "南海季风海图屏",
            ),
        ],
        inner1_props: [
            ps(
                PropKind::TimberCrate,
                "Bonded Camphor Crate",
                "龙脑冰片封箱",
            ),
            ps(PropKind::AmphoraCluster, "Glazed Spice Jars", "青釉香料坛"),
            ps(
                PropKind::ApothecaryCabinet,
                "Rare Aromatic Drawer Wall",
                "百味番香药柜",
            ),
            ps(
                PropKind::CargoBale,
                "Ivory & Tortoiseshell Bale",
                "象牙玳瑁货包",
            ),
            ps(PropKind::TeaTable, "Assay Scale Desk", "称香验质案"),
        ],
        inner2_props: [
            ps(PropKind::TeaTable, "Merchants Tea Table", "番汉商谈茶案"),
            ps(
                PropKind::TeaKettleStove,
                "Canton Gongfu Tea Stove",
                "岭南工夫茶炉",
            ),
            ps(
                PropKind::JadeDisplayPedestal,
                "Export Celadon Ewer",
                "外销青瓷执壶台",
            ),
            ps(
                PropKind::ScrollBookshelf,
                "Maritime Charter Ledger",
                "海舶公凭案卷柜",
            ),
        ],
    },
    // R21 — Mount Tai Ascent (Wave 3, Jingdongdong Circuit)
    MacroCitySeed {
        region: WorldRegionId::TaishanAscent,
        region_index: 21,
        wave: 3,
        circuit_id: 0,
        region_code: "region.jingdong.taishan_ascent",
        region_name_en: "Mount Tai · Southern Gate of Heaven",
        region_name_zh: "东岳泰山 · 十八盘南天门",
        building_code: "bldg.taishan.fengshan_ritual_hall",
        building_name_en: "Mount Tai Southern-Gate Imperial Ritual Hall",
        building_name_zh: "东岳泰山封禅云殿",
        anchor_x_mm: 3_400_000,
        anchor_z_mm: -1_500_000,
        base_elev_mm: 18_500,
        plateau_radius_mm: 100_000,
        building_offset_x_mm: -16_000,
        building_offset_z_mm: 16_000,
        floorplan: FloorplanKind::VillageWaystationAxial,
        ceiling_mm: 4_600,
        floor_style_front: FloorStyle::JadeMarbleDais,
        floor_style_inner: FloorStyle::ImperialParquet,
        room0_code: "room.taishan.cloud_ritual_nave",
        room0_en: "Azure Cloud Imperial Ritual Hall",
        room0_zh: "碧霞封禅仪仗前殿",
        room0_role: CutawayRoomRole::RitualSanctuary,
        room1_code: "room.taishan.jade_slip_sanctum",
        room1_en: "Jade-Slip Stele & Daoist Alchemy Sanctum",
        room1_zh: "玉册石函丹道内殿",
        room1_role: CutawayRoomRole::InnerStudy,
        room2_code: "",
        room2_en: "",
        room2_zh: "",
        room2_role: CutawayRoomRole::InnerStudy,
        front_props: [
            ps(
                PropKind::BronzeBellStand,
                "Eastern Peak Ritual Bell",
                "东岳编钟青铜架",
            ),
            ps(
                PropKind::IncenseCenser,
                "Imperial Tripod Censer",
                "御赐三足香鼎",
            ),
            ps(
                PropKind::JadeDisplayPedestal,
                "Fengshan Jade Tablet",
                "封禅玉册礼台",
            ),
            ps(
                PropKind::BronzeBrazier,
                "Summit Pine-Charcoal Brazier",
                "云顶松炭暖盆",
            ),
            ps(
                PropKind::InkScreen,
                "Eighteen Bends Screen",
                "泰山十八盘屏风",
            ),
        ],
        inner1_props: [
            ps(
                PropKind::AlchemyFurnace,
                "Daoist Cinnabar Furnace",
                "泰山炼丹青铜炉",
            ),
            ps(
                PropKind::ScrollBookshelf,
                "Daoist Canon Cabinet",
                "道藏秘籍书架",
            ),
            ps(
                PropKind::JadeDisplayPedestal,
                "Taishan Stone Seal",
                "东岳镇山玉印",
            ),
            ps(
                PropKind::GuqinStand,
                "Cloud-Pine Ritual Guqin",
                "松风礼乐琴案",
            ),
            ps(
                PropKind::TeaKettleStove,
                "Mountain Spring Tea Stove",
                "天街山泉茶炉",
            ),
        ],
        inner2_props: [
            ps(PropKind::TeaTable, "Unused", "占位"),
            ps(PropKind::TeaTable, "Unused", "占位"),
            ps(PropKind::TeaTable, "Unused", "占位"),
            ps(PropKind::TeaTable, "Unused", "占位"),
        ],
    },
    // R22 — Hengshan Yuelu (Wave 4, Jinghunan Circuit)
    MacroCitySeed {
        region: WorldRegionId::HengshanYuelu,
        region_index: 22,
        wave: 4,
        circuit_id: 16,
        region_code: "region.jinghunan.hengshan_yuelu",
        region_name_en: "Mount Heng · Yuelu Academy",
        region_name_zh: "南岳衡山 · 岳麓书院",
        building_code: "bldg.hengshan.yuelu_lecture_hall",
        building_name_en: "Mount Heng Yuelu Academy Lecture Hall",
        building_name_zh: "南岳岳麓书院明伦堂",
        anchor_x_mm: -400_000,
        anchor_z_mm: 3_500_000,
        base_elev_mm: 11_400,
        plateau_radius_mm: 96_000,
        building_offset_x_mm: 16_000,
        building_offset_z_mm: -16_000,
        floorplan: FloorplanKind::SatelliteCourtyardHall,
        ceiling_mm: 4_200,
        floor_style_front: FloorStyle::OakParlorPlank,
        floor_style_inner: FloorStyle::WarmPinePlank,
        room0_code: "room.hengshan.yuelu_lecture_hall",
        room0_en: "Yuelu Academy Grand Lecture Hall",
        room0_zh: "岳麓书院讲学正堂",
        room0_role: CutawayRoomRole::LectureHall,
        room1_code: "room.hengshan.imperial_book_pavilion",
        room1_en: "Imperial-Bestowed Classics Library",
        room1_zh: "御书楼藏典西室",
        room1_role: CutawayRoomRole::SutraLibrary,
        room2_code: "room.hengshan.dean_debate_study",
        room2_en: "Headmaster Neo-Confucian Debate Study",
        room2_zh: "山长会讲东书轩",
        room2_role: CutawayRoomRole::InnerStudy,
        front_props: [
            ps(PropKind::TeaTable, "Scholar Desk West", "西厢学子书案"),
            ps(
                PropKind::WoodBench,
                "Lecture Listening Bench West",
                "西讲堂条凳",
            ),
            ps(
                PropKind::ServingCounter,
                "Master Lecture Rostrum",
                "山长主讲高案",
            ),
            ps(PropKind::TeaTable, "Scholar Desk East", "东厢学子书案"),
            ps(
                PropKind::InkScreen,
                "Academy Precepts Screen",
                "书院学规屏风",
            ),
        ],
        inner1_props: [
            ps(
                PropKind::ScrollBookshelf,
                "Nine Classics Bookcase West",
                "西九经书架",
            ),
            ps(
                PropKind::ScrollBookshelf,
                "Nine Classics Bookcase North",
                "北九经书架",
            ),
            ps(
                PropKind::ScrollBookshelf,
                "History Chronicles Case",
                "史传刻本柜",
            ),
            ps(
                PropKind::IncenseCenser,
                "Scholar Study Censer",
                "书斋博山炉",
            ),
            ps(PropKind::TeaTable, "Collation Table", "校勘书案"),
        ],
        inner2_props: [
            ps(
                PropKind::GuqinStand,
                "Xiang River Guqin Stand",
                "潇湘雅琴案",
            ),
            ps(PropKind::TeaTable, "Debate Tea Table", "会讲品茗桌"),
            ps(
                PropKind::TeaKettleStove,
                "Maple-Leaf Tea Brazier",
                "爱晚煮茶炉",
            ),
            ps(
                PropKind::JadeDisplayPedestal,
                "Song Imperial Plaque Stand",
                "御赐匾额玉座",
            ),
        ],
    },
    // R23 — Jianmen Pass (Wave 4, Lizhou Circuit)
    MacroCitySeed {
        region: WorldRegionId::JianmenPass,
        region_index: 23,
        wave: 4,
        circuit_id: 20,
        region_code: "region.lizhou.jianmen_pass",
        region_name_en: "Jianmen Pass · Shu Plank Road",
        region_name_zh: "剑门雄关 · 蜀道天梯",
        building_code: "bldg.jianmen.shu_garrison_armory",
        building_name_en: "Jianmen Pass Shu-Road Garrison Armory",
        building_name_zh: "剑门雄关金牛军械署",
        anchor_x_mm: -3_600_000,
        anchor_z_mm: -200_000,
        base_elev_mm: 14_800,
        plateau_radius_mm: 96_000,
        building_offset_x_mm: -16_000,
        building_offset_z_mm: 16_000,
        floorplan: FloorplanKind::VillageWaystationTwin,
        ceiling_mm: 3_600,
        floor_style_front: FloorStyle::FortressAshlar,
        floor_style_inner: FloorStyle::ForgeBrick,
        room0_code: "room.jianmen.pass_command_hall",
        room0_en: "Sword-Gate Pass Command Hall",
        room0_zh: "剑门守关军政厅",
        room0_role: CutawayRoomRole::GarrisonCommand,
        room1_code: "room.jianmen.cliff_smithy_armory",
        room1_en: "Shu-Road Smithy & Crossbow Armory",
        room1_zh: "蜀道铁匠军械坊",
        room1_role: CutawayRoomRole::CraftWorkshop,
        room2_code: "",
        room2_en: "",
        room2_zh: "",
        room2_role: CutawayRoomRole::InnerStudy,
        front_props: [
            ps(
                PropKind::ServingCounter,
                "Pass Transit Roster Desk",
                "通关勘合公案",
            ),
            ps(PropKind::WarDrum, "Cliff-Pass Signal Drum", "绝壁传令战鼓"),
            ps(
                PropKind::WeaponRack,
                "Shu Sword & Spear Rack",
                "巴蜀刀枪兵架",
            ),
            ps(
                PropKind::BronzeBrazier,
                "Mountain Garrison Brazier",
                "关城取暖铜盆",
            ),
            ps(
                PropKind::ScrollBookshelf,
                "Plank-Road Engineering Maps",
                "金牛栈道舆图柜",
            ),
        ],
        inner1_props: [
            ps(
                PropKind::ForgeAnvil,
                "Garrison Quench Anvil",
                "军械淬火铁砧",
            ),
            ps(
                PropKind::WeaponRack,
                "Repeating Crossbow Rack",
                "连弩军械架",
            ),
            ps(
                PropKind::WaterCistern,
                "Steel Quenching Trough",
                "淬火石水槽",
            ),
            ps(
                PropKind::TimberCrate,
                "Iron Bolt Supply Crate",
                "弩箭铁簇箱",
            ),
            ps(
                PropKind::FirewoodStack,
                "Charcoal & Timber Stack",
                "锻炉硬木薪柴",
            ),
        ],
        inner2_props: [
            ps(PropKind::TeaTable, "Unused", "占位"),
            ps(PropKind::TeaTable, "Unused", "占位"),
            ps(PropKind::TeaTable, "Unused", "占位"),
            ps(PropKind::TeaTable, "Unused", "占位"),
        ],
    },
    // R24 — Baidi Three Gorges (Wave 4, Kuizhou Circuit)
    MacroCitySeed {
        region: WorldRegionId::BaidiThreeGorges,
        region_index: 24,
        wave: 4,
        circuit_id: 21,
        region_code: "region.kuizhou.baidi_three_gorges",
        region_name_en: "Baidi Citadel · Qutang Three Gorges",
        region_name_zh: "白帝孤城 · 瞿塘夔门",
        building_code: "bldg.baidi.qutang_riverwatch_hall",
        building_name_en: "Baidi Citadel Qutang River-Watch Shrine Hall",
        building_name_zh: "白帝孤城托孤观澜堂",
        anchor_x_mm: -1_850_000,
        anchor_z_mm: 2_650_000,
        base_elev_mm: 6_200,
        plateau_radius_mm: 96_000,
        building_offset_x_mm: 16_000,
        building_offset_z_mm: -16_000,
        floorplan: FloorplanKind::VillageWaystationAxial,
        ceiling_mm: 4_000,
        floor_style_front: FloorStyle::QuarryHallStone,
        floor_style_inner: FloorStyle::OakParlorPlank,
        room0_code: "room.baidi.entrustment_hall",
        room0_en: "Baidi Memorial & River-Watch Hall",
        room0_zh: "白帝托孤观澜正堂",
        room0_role: CutawayRoomRole::RitualSanctuary,
        room1_code: "room.baidi.gorge_chain_chartroom",
        room1_en: "Qutang Chain-Boom & Poetry Study",
        room1_zh: "夔门锁江海图诗室",
        room1_role: CutawayRoomRole::InnerStudy,
        room2_code: "",
        room2_en: "",
        room2_zh: "",
        room2_role: CutawayRoomRole::InnerStudy,
        front_props: [
            ps(
                PropKind::BronzeBellStand,
                "Qutang Fog-Warning Bell",
                "瞿塘晓雾警钟",
            ),
            ps(
                PropKind::IncenseCenser,
                "Baidi Temple Bronze Censer",
                "白帝庙青铜香炉",
            ),
            ps(
                PropKind::InkScreen,
                "Three Gorges Rapids Screen",
                "三峡激流画屏",
            ),
            ps(
                PropKind::WeaponRack,
                "River-Guard Halberd Rack",
                "江防长戟兵架",
            ),
            ps(PropKind::TeaTable, "Gorge Overlook Tea Table", "观澜品茗案"),
        ],
        inner1_props: [
            ps(
                PropKind::ScrollBookshelf,
                "Yangtze Pilotage Charts",
                "川江水文航图架",
            ),
            ps(PropKind::GuqinStand, "Kuizhou Autumn Guqin", "夔州秋兴古琴"),
            ps(
                PropKind::TimberCrate,
                "Iron Chain Maintenance Chest",
                "锁江铁链工具箱",
            ),
            ps(
                PropKind::TeaKettleStove,
                "River-Mist Tea Stove",
                "江雾炭火茶炉",
            ),
            ps(
                PropKind::JadeDisplayPedestal,
                "Du Fu Poetry Stele Replica",
                "杜诗刻石玉座",
            ),
        ],
        inner2_props: [
            ps(PropKind::TeaTable, "Unused", "占位"),
            ps(PropKind::TeaTable, "Unused", "占位"),
            ps(PropKind::TeaTable, "Unused", "占位"),
            ps(PropKind::TeaTable, "Unused", "占位"),
        ],
    },
    // R25 — Jingdezhen Kilns (Wave 5A, Jiangnandong Circuit)
    MacroCitySeed {
        region: WorldRegionId::JingdezhenKiln,
        region_index: 25,
        wave: 5,
        circuit_id: 13,
        region_code: "region.jiangnandong.jingdezhen_kiln",
        region_name_en: "Jingdezhen Imperial Kilns",
        region_name_zh: "景德镇御窑 · 青白瓷坊",
        building_code: "bldg.jingdezhen.porcelain_guild_hall",
        building_name_en: "Jingdezhen Porcelain Guild Hall",
        building_name_zh: "景德镇御窑青白瓷行",
        anchor_x_mm: 3_600_000,
        anchor_z_mm: 2_400_000,
        base_elev_mm: 4_600,
        plateau_radius_mm: 96_000,
        building_offset_x_mm: 18_000,
        building_offset_z_mm: -14_000,
        floorplan: FloorplanKind::SatelliteCourtyardHall,
        ceiling_mm: 4_200,
        floor_style_front: FloorStyle::CeladonParlorTile,
        floor_style_inner: FloorStyle::ForgeBrick,
        room0_code: "room.jingdezhen.qingbai_showroom",
        room0_en: "Qingbai Imperial Porcelain Showroom",
        room0_zh: "景德青白瓷品鉴正堂",
        room0_role: CutawayRoomRole::GuildExchange,
        room1_code: "room.jingdezhen.glaze_throwing_workshop",
        room1_en: "Kaolin Glaze & Wheel-Throwing Workshop",
        room1_zh: "高岭土拉坯施釉作坊",
        room1_role: CutawayRoomRole::CraftWorkshop,
        room2_code: "room.jingdezhen.tribute_packing_vault",
        room2_en: "Imperial Tribute Kiln-Master Vault",
        room2_zh: "御窑贡瓷封检内库",
        room2_role: CutawayRoomRole::TreasuryVault,
        front_props: [
            ps(
                PropKind::JadeDisplayPedestal,
                "Shadow-Blue Lotus Vase",
                "影青莲瓣瓷瓶台",
            ),
            ps(
                PropKind::ServingCounter,
                "Porcelain Guild Assay Counter",
                "瓷行验货柜台",
            ),
            ps(
                PropKind::AmphoraCluster,
                "Qingbai Porcelain Jars",
                "青白釉瓷尊群",
            ),
            ps(PropKind::TeaTable, "Patron Commission Desk", "客商定烧茶案"),
            ps(
                PropKind::InkScreen,
                "Dragon-Kiln Firing Screen",
                "龙窑窑变画屏",
            ),
        ],
        inner1_props: [
            ps(
                PropKind::WaterCistern,
                "Kaolin Clay Levigation Vat",
                "高岭瓷泥澄浆缸",
            ),
            ps(
                PropKind::AlchemyFurnace,
                "Test-Glaze Assay Kiln",
                "试釉小窑炉",
            ),
            ps(
                PropKind::HerbDryingRack,
                "Unfired Greenware Rack",
                "素坯阴干木架",
            ),
            ps(
                PropKind::WineVat,
                "Mineral Glaze Slurry Vat",
                "青白釉料大缸",
            ),
            ps(PropKind::TimberCrate, "Sagger Clay Crate", "匣钵瓷泥木箱"),
        ],
        inner2_props: [
            ps(
                PropKind::TimberCrate,
                "Straw-Packed Tribute Crate",
                "稻草封包贡瓷箱",
            ),
            ps(
                PropKind::JadeDisplayPedestal,
                "Imperial Reign-Mark Bowl",
                "景德年制贡碗台",
            ),
            ps(
                PropKind::ScrollBookshelf,
                "Kiln Glaze Formula Archive",
                "窑方釉谱书柜",
            ),
            ps(PropKind::TeaTable, "Kiln-Master Ledger Desk", "窑主账簿案"),
        ],
    },
    // R26 — Wuchang Yellow Crane (Wave 5A, Jinghubei Circuit)
    MacroCitySeed {
        region: WorldRegionId::WuchangYellowCrane,
        region_index: 26,
        wave: 5,
        circuit_id: 15,
        region_code: "region.jinghubei.wuchang_yellow_crane",
        region_name_en: "Wuchang Yellow Crane Tower",
        region_name_zh: "武昌黄鹤楼 · 江汉诗渡",
        building_code: "bldg.wuchang.yellow_crane_tea_hall",
        building_name_en: "Wuchang Yellow Crane Tea Pavilion Hall",
        building_name_zh: "武昌黄鹤江汉茶诗楼",
        anchor_x_mm: -400_000,
        anchor_z_mm: 1_750_000,
        base_elev_mm: 8_400,
        plateau_radius_mm: 96_000,
        building_offset_x_mm: -16_000,
        building_offset_z_mm: -14_000,
        floorplan: FloorplanKind::MetropolisBluffTwin,
        ceiling_mm: 4_400,
        floor_style_front: FloorStyle::OakParlorPlank,
        floor_style_inner: FloorStyle::CeladonParlorTile,
        room0_code: "room.wuchang.jianghan_tea_hall",
        room0_en: "Jianghan Confluence Tea & Wine Hall",
        room0_zh: "江汉汇流品茗诗堂",
        room0_role: CutawayRoomRole::TeaPavilion,
        room1_code: "room.wuchang.crane_poetry_chamber",
        room1_en: "Yellow Crane Bronze-Bell Poetry Study",
        room1_zh: "黄鹤鸣钟题诗雅阁",
        room1_role: CutawayRoomRole::InnerStudy,
        room2_code: "",
        room2_en: "",
        room2_zh: "",
        room2_role: CutawayRoomRole::InnerStudy,
        front_props: [
            ps(
                PropKind::ServingCounter,
                "Wuchang Tea & Wine Bar",
                "江楼茗酒柜台",
            ),
            ps(
                PropKind::TeaTable,
                "Parrot-Isle View Table",
                "鹦鹉洲观景茶案",
            ),
            ps(
                PropKind::TeaKettleStove,
                "Yangtze Copper Tea Stove",
                "楚铜煮茶炭炉",
            ),
            ps(PropKind::WineVat, "Jingchu Yellow-Wine Vat", "荆楚黄酒大坛"),
            ps(
                PropKind::InkScreen,
                "Yellow Crane Cloud Screen",
                "黄鹤白云水墨屏",
            ),
        ],
        inner1_props: [
            ps(
                PropKind::BronzeBellStand,
                "Patinated Chu Bronze Bell",
                "楚制古铜鸣钟",
            ),
            ps(PropKind::GuqinStand, "River-Wind Guqin Stand", "江风古琴案"),
            ps(
                PropKind::ScrollBookshelf,
                "Cui Hao & Li Bai Folio Rack",
                "历代题壁诗卷架",
            ),
            ps(
                PropKind::IncenseCenser,
                "Crane-Neck Bronze Censer",
                "鹤颈博山香炉",
            ),
            ps(PropKind::TeaTable, "Calligraphy Brush Desk", "题诗挥毫书案"),
        ],
        inner2_props: [
            ps(PropKind::TeaTable, "Unused", "占位"),
            ps(PropKind::TeaTable, "Unused", "占位"),
            ps(PropKind::TeaTable, "Unused", "占位"),
            ps(PropKind::TeaTable, "Unused", "占位"),
        ],
    },
    // R27 — Lushan White Deer (Wave 5A, Jiangnanxi Circuit)
    MacroCitySeed {
        region: WorldRegionId::LushanWhiteDeer,
        region_index: 27,
        wave: 5,
        circuit_id: 14,
        region_code: "region.jiangnanxi.lushan_white_deer",
        region_name_en: "Lushan White Deer Academy",
        region_name_zh: "庐山白鹿洞 · 书院溪桥",
        building_code: "bldg.lushan.white_deer_lecture_hall",
        building_name_en: "Lushan White Deer Lecture Hall",
        building_name_zh: "庐山白鹿洞礼圣讲堂",
        anchor_x_mm: 3_400_000,
        anchor_z_mm: 4_200_000,
        base_elev_mm: 12_600,
        plateau_radius_mm: 96_000,
        building_offset_x_mm: -16_000,
        building_offset_z_mm: -14_000,
        floorplan: FloorplanKind::SatelliteCourtyardHall,
        ceiling_mm: 4_200,
        floor_style_front: FloorStyle::OakParlorPlank,
        floor_style_inner: FloorStyle::WarmPinePlank,
        room0_code: "room.lushan.lisheng_lecture_hall",
        room0_en: "White Deer Lisheng Ceremonial Lecture Hall",
        room0_zh: "白鹿洞礼圣讲堂",
        room0_role: CutawayRoomRole::LectureHall,
        room1_code: "room.lushan.five_elders_library",
        room1_en: "Five-Elders Peak Classics Library",
        room1_zh: "五老峰藏书西室",
        room1_role: CutawayRoomRole::SutraLibrary,
        room2_code: "room.lushan.cloud_herb_study",
        room2_en: "Lushan Cloud-Mist Tea & Apothecary Study",
        room2_zh: "庐山云雾茶药东斋",
        room2_role: CutawayRoomRole::InnerStudy,
        front_props: [
            ps(
                PropKind::TeaTable,
                "Disciple Reading Table West",
                "西排生徒书案",
            ),
            ps(PropKind::WoodBench, "Cedar Lecture Bench", "松木听讲长凳"),
            ps(
                PropKind::IncenseCenser,
                "Lisheng Ceremonial Censer",
                "礼圣青铜香炉",
            ),
            ps(
                PropKind::TeaTable,
                "Disciple Reading Table East",
                "东排生徒书案",
            ),
            ps(
                PropKind::InkScreen,
                "White Deer Articles Screen",
                "白鹿洞教条屏风",
            ),
        ],
        inner1_props: [
            ps(
                PropKind::ScrollBookshelf,
                "Imperial Woodblock Shelf North",
                "北官刻经史书架",
            ),
            ps(
                PropKind::ScrollBookshelf,
                "Imperial Woodblock Shelf West",
                "西官刻子集书架",
            ),
            ps(
                PropKind::ScrollBookshelf,
                "Academy Lecture Notes Case",
                "讲义手抄本柜",
            ),
            ps(PropKind::TeaTable, "Librarian Catalogue Desk", "典籍编目案"),
            ps(
                PropKind::BronzeBrazier,
                "Mountain Study Brazier",
                "山斋暖手炭盆",
            ),
        ],
        inner2_props: [
            ps(
                PropKind::ApothecaryCabinet,
                "Lushan Mountain Herb Cabinet",
                "庐山百草药柜",
            ),
            ps(
                PropKind::TeaKettleStove,
                "Cloud-Mist Tea Kettle",
                "庐山云雾烹茶炉",
            ),
            ps(
                PropKind::HerbDryingRack,
                "Alpine Herb Drying Frame",
                "山药阴干木架",
            ),
            ps(
                PropKind::GuqinStand,
                "Stream-Bridge Guqin Stand",
                "贯道溪听琴案",
            ),
        ],
    },
    // R28 — Bianhe Canal Lock (Wave 5B, Jingdongxi Circuit)
    MacroCitySeed {
        region: WorldRegionId::BianheCanalLock,
        region_index: 28,
        wave: 5,
        circuit_id: 2,
        region_code: "region.jingdongxi.bianhe_canal_lock",
        region_name_en: "Bianhe Grand Canal Lock",
        region_name_zh: "汴河运河大闸 · 漕运水关",
        building_code: "bldg.bianhe.lockmaster_tally_hall",
        building_name_en: "Bianhe Grand Canal Lock-Master Tally Hall",
        building_name_zh: "汴河复闸发运司署",
        anchor_x_mm: 1_450_000,
        anchor_z_mm: -1_600_000,
        base_elev_mm: 2_400,
        plateau_radius_mm: 96_000,
        building_offset_x_mm: -16_000,
        building_offset_z_mm: 14_000,
        floorplan: FloorplanKind::VillageWaystationTwin,
        ceiling_mm: 3_800,
        floor_style_front: FloorStyle::ConstableSlate,
        floor_style_inner: FloorStyle::FlagstoneStreet,
        room0_code: "room.bianhe.grain_tally_office",
        room0_en: "Imperial Grain-Barge Tally Hall",
        room0_zh: "发运司漕粮验核堂",
        room0_role: CutawayRoomRole::GuildExchange,
        room1_code: "room.bianhe.sluice_winch_storehouse",
        room1_en: "Pound-Lock Gear & Dispatch Vault",
        room1_zh: "复闸机括与粮票库",
        room1_role: CutawayRoomRole::TreasuryVault,
        room2_code: "",
        room2_en: "",
        room2_zh: "",
        room2_role: CutawayRoomRole::InnerStudy,
        front_props: [
            ps(
                PropKind::ServingCounter,
                "Lock-Master Toll Counter",
                "闸口验票柜台",
            ),
            ps(
                PropKind::TeaTable,
                "Barge Captain Briefing Desk",
                "船头核单公案",
            ),
            ps(
                PropKind::TeaKettleStove,
                "Boatmen Hot-Tea Stove",
                "纤夫热茶铜炉",
            ),
            ps(
                PropKind::ScrollBookshelf,
                "Bianhe Water-Level Log",
                "汴河水则日志架",
            ),
            ps(
                PropKind::BronzeBrazier,
                "Canal Watch Brazier",
                "水关守夜火盆",
            ),
        ],
        inner1_props: [
            ps(
                PropKind::TimberCrate,
                "Grain Sample Seal Chest North",
                "北漕粮验样箱",
            ),
            ps(
                PropKind::TimberCrate,
                "Grain Sample Seal Chest South",
                "南漕粮验样箱",
            ),
            ps(PropKind::CargoBale, "Hemp Tow-Rope Coil", "大闸麻绳缆捆"),
            ps(
                PropKind::WaterCistern,
                "Canal Silt Gauge Cistern",
                "泥沙测验水缸",
            ),
            ps(
                PropKind::ForgeAnvil,
                "Sluice Gate Iron-Pin Anvil",
                "修闸铁销砧",
            ),
        ],
        inner2_props: [
            ps(PropKind::TeaTable, "Unused", "占位"),
            ps(PropKind::TeaTable, "Unused", "占位"),
            ps(PropKind::TeaTable, "Unused", "占位"),
            ps(PropKind::TeaTable, "Unused", "占位"),
        ],
    },
    // R29 — Cangzhou Salt Granary (Wave 5B, Hebeidong Circuit)
    MacroCitySeed {
        region: WorldRegionId::CangzhouSaltGranary,
        region_index: 29,
        wave: 5,
        circuit_id: 5,
        region_code: "region.hebeidong.cangzhou_salt_granary",
        region_name_en: "Cangzhou Imperial Salt Granary",
        region_name_zh: "沧州御河盐仓 · 铁狮官署",
        building_code: "bldg.cangzhou.salt_customs_counting_house",
        building_name_en: "Cangzhou Salt Customs Counting-House",
        building_name_zh: "沧州御河盐税算署",
        anchor_x_mm: 1_550_000,
        anchor_z_mm: -3_750_000,
        base_elev_mm: 3_200,
        plateau_radius_mm: 96_000,
        building_offset_x_mm: 16_000,
        building_offset_z_mm: 14_000,
        floorplan: FloorplanKind::SatelliteAxialHall,
        ceiling_mm: 3_800,
        floor_style_front: FloorStyle::ConstableSlate,
        floor_style_inner: FloorStyle::QuarryHallStone,
        room0_code: "room.cangzhou.salt_tax_hall",
        room0_en: "Changlu Sea-Salt Customs Counting Hall",
        room0_zh: "长芦海盐验税大堂",
        room0_role: CutawayRoomRole::BrineCountingRoom,
        room1_code: "room.cangzhou.imperial_salt_vault",
        room1_en: "Imperial Granary Assay & Seal Vault",
        room1_zh: "御河盐仓封引内库",
        room1_role: CutawayRoomRole::TreasuryVault,
        room2_code: "",
        room2_en: "",
        room2_zh: "",
        room2_role: CutawayRoomRole::InnerStudy,
        front_props: [
            ps(
                PropKind::ServingCounter,
                "Salt-Tax Abacus Counter",
                "盐税算盘长柜",
            ),
            ps(PropKind::TeaTable, "Merchant Permit Desk", "盐引核发案"),
            ps(
                PropKind::BronzeBrazier,
                "Bohai Wind Charcoal Brazier",
                "渤海御风炭盆",
            ),
            ps(
                PropKind::WeaponRack,
                "Salt-Patrol Halberd Rack",
                "巡盐官兵械架",
            ),
            ps(
                PropKind::ScrollBookshelf,
                "Changlu Tax Ledger Rack",
                "长芦盐课册柜",
            ),
        ],
        inner1_props: [
            ps(
                PropKind::TimberCrate,
                "Refined Sea-Salt Chest West",
                "西精选海盐箱",
            ),
            ps(
                PropKind::TimberCrate,
                "Refined Sea-Salt Chest East",
                "东精选海盐箱",
            ),
            ps(
                PropKind::WaterCistern,
                "Brine Purity Assay Vat",
                "卤水验净铜缸",
            ),
            ps(
                PropKind::JadeDisplayPedestal,
                "Iron-Lion Customs Seal",
                "沧州铁狮官印座",
            ),
            ps(PropKind::CargoBale, "Woven Salt-Sack Stack", "芦席盐袋垛"),
        ],
        inner2_props: [
            ps(PropKind::TeaTable, "Unused", "占位"),
            ps(PropKind::TeaTable, "Unused", "占位"),
            ps(PropKind::TeaTable, "Unused", "占位"),
            ps(PropKind::TeaTable, "Unused", "占位"),
        ],
    },
    // R30 — Luzhou Tea Post (Wave 5B, Huainanxi Circuit)
    MacroCitySeed {
        region: WorldRegionId::LuzhouTeaPost,
        region_index: 30,
        wave: 5,
        circuit_id: 11,
        region_code: "region.huainanxi.luzhou_tea_post",
        region_name_en: "Luzhou Tea-Horse Imperial Post",
        region_name_zh: "庐州茶马驿城 · 徽商官道",
        building_code: "bldg.luzhou.tea_horse_post_hall",
        building_name_en: "Luzhou Tea-Horse Post Hall",
        building_name_zh: "庐州茶马官驿正堂",
        anchor_x_mm: 4_100_000,
        anchor_z_mm: 500_000,
        base_elev_mm: 5_400,
        plateau_radius_mm: 96_000,
        building_offset_x_mm: -16_000,
        building_offset_z_mm: -14_000,
        floorplan: FloorplanKind::VillageWaystationTwin,
        ceiling_mm: 3_800,
        floor_style_front: FloorStyle::WarmPinePlank,
        floor_style_inner: FloorStyle::CourtyardStone,
        room0_code: "room.luzhou.courier_tea_hall",
        room0_en: "Huizhou Brick-Tea & Courier Hall",
        room0_zh: "徽商砖茶递铺正堂",
        room0_role: CutawayRoomRole::TeaPavilion,
        room1_code: "room.luzhou.horse_dispatch_depot",
        room1_en: "Imperial Relay Dispatch & Tea-Bale Depot",
        room1_zh: "茶马驿递与茶砖库",
        room1_role: CutawayRoomRole::CaravanDormitory,
        room2_code: "",
        room2_en: "",
        room2_zh: "",
        room2_role: CutawayRoomRole::InnerStudy,
        front_props: [
            ps(
                PropKind::ServingCounter,
                "Post-Station Relay Desk",
                "官驿勘合柜台",
            ),
            ps(
                PropKind::TeaTable,
                "Lu'an Guapian Tasting Table",
                "六安瓜片品茗桌",
            ),
            ps(
                PropKind::TeaKettleStove,
                "Huainan Hearth Kettle",
                "淮南铜壶煮茶灶",
            ),
            ps(
                PropKind::CargoBale,
                "Pressed Brick-Tea Bale",
                "紧压砖茶货捆",
            ),
            ps(
                PropKind::InkScreen,
                "Tea-Horse Road Map Screen",
                "茶马官道舆图屏",
            ),
        ],
        inner1_props: [
            ps(
                PropKind::InnBed,
                "Express Courier Rest Bunk",
                "急脚递铺客榻",
            ),
            ps(
                PropKind::TimberCrate,
                "Sealed Frontier Tea Crate",
                "封铅边茶木箱",
            ),
            ps(
                PropKind::CargoBale,
                "Saddle & Tack Supply Bale",
                "驿马鞍具捆",
            ),
            ps(
                PropKind::ScrollBookshelf,
                "Post-Road Relay Register",
                "递铺文书档架",
            ),
            ps(
                PropKind::WaterCistern,
                "Courier Wash & Water Vat",
                "驿舍净水缸",
            ),
        ],
        inner2_props: [
            ps(PropKind::TeaTable, "Unused", "占位"),
            ps(PropKind::TeaTable, "Unused", "占位"),
            ps(PropKind::TeaTable, "Unused", "占位"),
            ps(PropKind::TeaTable, "Unused", "占位"),
        ],
    },
    // R31 — Zigong Salt Well (Wave 5B, Zizhou Circuit)
    MacroCitySeed {
        region: WorldRegionId::ZigongSaltWell,
        region_index: 31,
        wave: 5,
        circuit_id: 19,
        region_code: "region.zizhou.zigong_salt_well",
        region_name_en: "Zigong Zhuotong Bamboo Salt Well",
        region_name_zh: "自贡卓筒盐井 · 蜀南竹涧",
        building_code: "bldg.zigong.brine_master_courtyard_hall",
        building_name_en: "Zigong Brine-Master Courtyard Hall",
        building_name_zh: "自贡卓筒盐井工坊堂",
        anchor_x_mm: -3_400_000,
        anchor_z_mm: 3_600_000,
        base_elev_mm: 7_600,
        plateau_radius_mm: 96_000,
        building_offset_x_mm: 16_000,
        building_offset_z_mm: -14_000,
        floorplan: FloorplanKind::VillageCourtyardHall,
        ceiling_mm: 4_000,
        floor_style_front: FloorStyle::QuarryHallStone,
        floor_style_inner: FloorStyle::ForgeBrick,
        room0_code: "room.zigong.brine_guild_hall",
        room0_en: "Zhuotong Salt-Well Masters Hall",
        room0_zh: "卓筒井盐东家正堂",
        room0_role: CutawayRoomRole::BrineCountingRoom,
        room1_code: "room.zigong.bamboo_drill_workshop",
        room1_en: "Deep-Bore Bamboo Pipe & Iron-Bit Workshop",
        room1_zh: "竹筒凿井铁锉作坊",
        room1_role: CutawayRoomRole::CraftWorkshop,
        room2_code: "room.zigong.brine_evaporation_room",
        room2_en: "Natural-Gas Brine Assay & Crystal Vault",
        room2_zh: "火井熬盐验晶东库",
        room2_role: CutawayRoomRole::TreasuryVault,
        front_props: [
            ps(
                PropKind::ServingCounter,
                "Well-Share Ledger Counter",
                "盐井股册柜台",
            ),
            ps(
                PropKind::TeaTable,
                "Shu-Bamboo Tea Table West",
                "西竹涧茶桌",
            ),
            ps(
                PropKind::WaterCistern,
                "Deep-Well Brine Sample Vat",
                "深井黄卤验缸",
            ),
            ps(
                PropKind::TeaTable,
                "Shu-Bamboo Tea Table East",
                "东竹涧茶桌",
            ),
            ps(
                PropKind::InkScreen,
                "Zhuotong Derrick Diagram",
                "卓筒天车图屏",
            ),
        ],
        inner1_props: [
            ps(
                PropKind::ForgeAnvil,
                "Drill-Bit Tempering Anvil",
                "凿井铁锉锻砧",
            ),
            ps(
                PropKind::TimberCrate,
                "Bamboo Valve-Tube Crate",
                "楠竹取卤筒箱",
            ),
            ps(
                PropKind::FirewoodStack,
                "Seasoned Bamboo Pipe Stack",
                "油浸楠竹管垛",
            ),
            ps(PropKind::WeaponRack, "Bore-Rod & Wrench Rack", "井具铁钎架"),
            ps(PropKind::WaterCistern, "Cooling Trough", "淬火冷却石槽"),
        ],
        inner2_props: [
            ps(
                PropKind::AlchemyFurnace,
                "Brine Crystallization Hearth",
                "火井煎盐小灶",
            ),
            ps(
                PropKind::TimberCrate,
                "Snow-White Salt Crystal Box",
                "巴蜀雪花盐箱",
            ),
            ps(PropKind::OilPressVat, "Brine Decanting Vat", "澄卤过滤大缸"),
            ps(
                PropKind::ScrollBookshelf,
                "Zizhou Well-Depth Logs",
                "梓州盐井钻探录",
            ),
        ],
    },
];

// =============================================================================
// 2. Zero-Allocation Const MacroPadExclusionZone Registry & Pebble Suppression
// =============================================================================

const fn build_pad_zone(seed: &MacroCitySeed) -> MacroPadExclusionZone {
    let (ox0, ox1, oz0, oz1) = seed.floorplan.exterior_bounds_offset();
    let bx = seed.anchor_x_mm + seed.building_offset_x_mm;
    let bz = seed.anchor_z_mm + seed.building_offset_z_mm;
    MacroPadExclusionZone {
        region: seed.region,
        region_index: seed.region_index,
        region_code: seed.region_code,
        pad_center_x_mm: seed.anchor_x_mm,
        pad_center_z_mm: seed.anchor_z_mm,
        plateau_radius_mm: seed.plateau_radius_mm,
        pad_exclusion_radius_mm: seed.plateau_radius_mm + PAD_RIM_GUARD_MM,
        building_min_x_mm: bx + ox0 - BUILDING_APRON_GUARD_MM,
        building_max_x_mm: bx + ox1 + BUILDING_APRON_GUARD_MM,
        building_min_z_mm: bz + oz0 - BUILDING_APRON_GUARD_MM,
        building_max_z_mm: bz + oz1 + BUILDING_APRON_GUARD_MM,
    }
}

const fn build_all_pad_zones() -> [MacroPadExclusionZone; OUTER_MACRO_REGION_COUNT] {
    [
        build_pad_zone(&OUTER_MACRO_CITY_SEEDS[0]),
        build_pad_zone(&OUTER_MACRO_CITY_SEEDS[1]),
        build_pad_zone(&OUTER_MACRO_CITY_SEEDS[2]),
        build_pad_zone(&OUTER_MACRO_CITY_SEEDS[3]),
        build_pad_zone(&OUTER_MACRO_CITY_SEEDS[4]),
        build_pad_zone(&OUTER_MACRO_CITY_SEEDS[5]),
        build_pad_zone(&OUTER_MACRO_CITY_SEEDS[6]),
        build_pad_zone(&OUTER_MACRO_CITY_SEEDS[7]),
        build_pad_zone(&OUTER_MACRO_CITY_SEEDS[8]),
        build_pad_zone(&OUTER_MACRO_CITY_SEEDS[9]),
        build_pad_zone(&OUTER_MACRO_CITY_SEEDS[10]),
        build_pad_zone(&OUTER_MACRO_CITY_SEEDS[11]),
        build_pad_zone(&OUTER_MACRO_CITY_SEEDS[12]),
        build_pad_zone(&OUTER_MACRO_CITY_SEEDS[13]),
        build_pad_zone(&OUTER_MACRO_CITY_SEEDS[14]),
        build_pad_zone(&OUTER_MACRO_CITY_SEEDS[15]),
        build_pad_zone(&OUTER_MACRO_CITY_SEEDS[16]),
        build_pad_zone(&OUTER_MACRO_CITY_SEEDS[17]),
    ]
}

/// Canonical zero-allocation exclusion zones covering all 18 outer macro architectural pads
/// and flagship cutaway building footprints (`R14–R31`).
pub const MACRO_PAD_EXCLUSION_ZONES: [MacroPadExclusionZone; OUTER_MACRO_REGION_COUNT] =
    build_all_pad_zones();

/// Returns the static slice of all 18 outer macro pad exclusion zones.
#[inline]
pub const fn macro_pad_exclusion_zones()
-> &'static [MacroPadExclusionZone; OUTER_MACRO_REGION_COUNT] {
    &MACRO_PAD_EXCLUSION_ZONES
}

/// Returns the index (`0..18`) and zone reference if `(x_mm, z_mm)` intrudes into any
/// outer macro architectural pad or cutaway building footprint.
#[inline]
pub fn matching_macro_pad_zone(
    x_mm: i32,
    z_mm: i32,
) -> Option<(usize, &'static MacroPadExclusionZone)> {
    for (idx, zone) in MACRO_PAD_EXCLUSION_ZONES.iter().enumerate() {
        if zone.suppresses_point_mm(x_mm, z_mm) {
            return Some((idx, zone));
        }
    }
    None
}

/// Zero-allocation predicate hooked directly into `continent_pcg::generate_song_continent_chunk`.
/// Returns `true` when a continent-PCG pebble/boulder at `(x_mm, z_mm)` falls inside any of
/// the 18 outer macro architectural pads or cutaway building aprons and MUST be suppressed.
#[inline]
pub fn suppresses_continent_pebble(x_mm: i32, z_mm: i32) -> bool {
    for zone in &MACRO_PAD_EXCLUSION_ZONES {
        if zone.suppresses_point_mm(x_mm, z_mm) {
            return true;
        }
    }
    false
}

/// Counts how many pebble candidates intrude inside any macro pad exclusion zone.
pub fn count_pad_pebble_intrusions(pebbles: &[PebbleCandidateMm]) -> usize {
    pebbles
        .iter()
        .filter(|p| suppresses_continent_pebble(p.x_mm, p.z_mm))
        .count()
}

/// Filters a batch of continent-PCG pebble candidates against all 18 `MacroPadExclusionZone`s,
/// independently measuring pre-suppression and post-suppression pad intrusion counts.
pub fn filter_continent_pebbles(pebbles: &[PebbleCandidateMm]) -> PadSuppressionResult {
    let pre_suppression_intrusions = count_pad_pebble_intrusions(pebbles);
    let mut retained = Vec::with_capacity(pebbles.len());
    let mut suppressed_per_region = [0usize; OUTER_MACRO_REGION_COUNT];
    let mut suppressed_count = 0usize;

    for &pebble in pebbles {
        if let Some((zone_idx, _)) = matching_macro_pad_zone(pebble.x_mm, pebble.z_mm) {
            suppressed_count += 1;
            suppressed_per_region[zone_idx] += 1;
        } else {
            retained.push(pebble);
        }
    }

    let post_suppression_intrusions = count_pad_pebble_intrusions(&retained);
    let retained_count = retained.len();

    PadSuppressionResult {
        total_input: pebbles.len(),
        suppressed_count,
        retained_count,
        pre_suppression_intrusions,
        post_suppression_intrusions,
        retained,
        suppressed_per_region,
    }
}

// =============================================================================
// 3. Deterministic Multi-Room Cutaway Interior Builder (`18/18` Outer Cities)
// =============================================================================

/// Exact conservative millimeter half-extents `(half_w_mm, half_d_mm)` for interior cutaway props.
#[inline]
pub const fn interior_prop_half_extents_mm(kind: PropKind) -> (i32, i32) {
    match kind {
        PropKind::ServingCounter => (680, 420),
        PropKind::BanquetTable => (720, 460),
        PropKind::TeaTable => (540, 440),
        PropKind::WoodBench => (460, 260),
        PropKind::ScrollBookshelf => (560, 340),
        PropKind::InkScreen => (620, 220),
        PropKind::GuqinStand => (560, 320),
        PropKind::InnBed => (680, 480),
        PropKind::SilkLoom => (640, 460),
        PropKind::ApothecaryCabinet => (580, 360),
        PropKind::HerbDryingRack => (560, 340),
        PropKind::WeaponRack => (540, 300),
        PropKind::BronzeBellStand => (520, 460),
        PropKind::AlchemyFurnace => (480, 480),
        PropKind::ForgeAnvil => (440, 360),
        PropKind::WarDrum => (480, 480),
        PropKind::WaterCistern | PropKind::OilPressVat | PropKind::WineVat => (440, 440),
        PropKind::AmphoraCluster => (460, 420),
        PropKind::CargoBale | PropKind::TimberCrate | PropKind::FirewoodStack => (460, 400),
        PropKind::JadeDisplayPedestal => (400, 400),
        PropKind::TeaKettleStove => (400, 400),
        PropKind::BronzeBrazier | PropKind::IncenseCenser => (380, 380),
        PropKind::WineJar => (300, 300),
        PropKind::HangingLantern => (240, 240),
        PropKind::TimberLatrineStall => (640, 560),
        PropKind::BathSteamTub => (840, 620),
        PropKind::WashBasinStand => (440, 440),
        PropKind::WatermillStone => (920, 920),
        PropKind::GranarySackStack => (600, 520),
        PropKind::ClothBoltRack => (620, 420),
        PropKind::TheaterBenchRow => (600, 320),
        PropKind::NightsoilWaterYoke => (460, 420),
        _ => (420, 420),
    }
}

fn push_solid_prop(
    props: &mut Vec<InteriorPropPlacement>,
    next_id: &mut u16,
    room_id: u8,
    seed: PropSeed,
    pos_mm: [i32; 3],
    yaw_u16: u16,
) {
    let (half_w_mm, half_d_mm) = interior_prop_half_extents_mm(seed.kind);
    let prop_id = *next_id;
    *next_id += 1;
    props.push(InteriorPropPlacement {
        prop_id,
        room_id,
        kind: seed.kind,
        label_en: seed.label_en.to_owned(),
        label_zh: seed.label_zh.to_owned(),
        x_mm: pos_mm[0],
        y_mm: pos_mm[1],
        z_mm: pos_mm[2],
        half_w_mm,
        half_d_mm,
        yaw_u16,
        is_solid: true,
    });
}

fn push_ceiling_lantern(
    props: &mut Vec<InteriorPropPlacement>,
    next_id: &mut u16,
    room: &CutawayRoomSpec,
) {
    let prop_id = *next_id;
    *next_id += 1;
    let cx = (room.min_x_mm + room.max_x_mm) / 2;
    let cz = (room.min_z_mm + room.max_z_mm) / 2;
    let (half_w_mm, half_d_mm) = interior_prop_half_extents_mm(PropKind::HangingLantern);
    props.push(InteriorPropPlacement {
        prop_id,
        room_id: room.room_id,
        kind: PropKind::HangingLantern,
        label_en: format!("{} Silk Lantern", room.name_en),
        label_zh: format!("{}纱灯", room.name_zh),
        x_mm: cx,
        y_mm: room.floor_y_mm + room.ceiling_mm - 500,
        z_mm: cz,
        half_w_mm,
        half_d_mm,
        yaw_u16: 0,
        is_solid: false,
    });
}

fn urban_morphology_for_region(region: WorldRegionId, tier: SettlementTier) -> UrbanMorphologyKind {
    match (tier, region) {
        (
            SettlementTier::Metropolis,
            WorldRegionId::GuangzhouFanfang | WorldRegionId::WuchangYellowCrane,
        ) => UrbanMorphologyKind::MetropolisMaritimeHub,
        (SettlementTier::Metropolis, _) => UrbanMorphologyKind::MetropolisGrandCourtyard,
        (
            SettlementTier::SatelliteTown,
            WorldRegionId::HengshanYuelu
            | WorldRegionId::LushanWhiteDeer
            | WorldRegionId::DunhuangMogao,
        ) => UrbanMorphologyKind::SatelliteAcademyTown,
        (SettlementTier::SatelliteTown, _) => UrbanMorphologyKind::SatelliteMarketTown,
        (SettlementTier::MarketVillage | SettlementTier::ResourceHamlet, _) => {
            UrbanMorphologyKind::VillageHomesteadCluster
        }
        (SettlementTier::WaystationPost, _) => UrbanMorphologyKind::WaystationPassCompound,
    }
}

fn build_city_from_seed(seed: &MacroCitySeed) -> MacroCityInterior {
    let bx = seed.anchor_x_mm + seed.building_offset_x_mm;
    let bz = seed.anchor_z_mm + seed.building_offset_z_mm;
    let floor_y_mm = seed.base_elev_mm + FLAGSHIP_PLINTH_MM;
    let (ox0, ox1, oz0, oz1) = seed.floorplan.exterior_bounds_offset();
    let settlement_tier = settlement_tier_for_region(seed.region);
    let cluster_id = regional_cluster_for_region(seed.region);
    let morphology = urban_morphology_for_region(seed.region, settlement_tier);

    let mut rooms = Vec::new();
    let mut doorways = Vec::new();
    let mut props = Vec::new();
    let mut next_prop_id = 1u16;

    // Guaranteed clear 1F stair lower-landing coordinates inside Room 0 (for Tier-1/2 multi-storey).
    let stair_start_1f: (i32, i32);

    match seed.floorplan {
        FloorplanKind::SatelliteAxialHall | FloorplanKind::VillageWaystationAxial => {
            let (hx, z_n, z_s) = match seed.floorplan {
                FloorplanKind::SatelliteAxialHall => (6_200, -4_900, 5_700),
                _ => (5_900, -4_700, 5_300),
            };
            stair_start_1f = (bx + 2_200, bz + 3_100);
            rooms.push(CutawayRoomSpec {
                room_id: 0,
                code: seed.room0_code.to_owned(),
                name_en: seed.room0_en.to_owned(),
                name_zh: seed.room0_zh.to_owned(),
                role: seed.room0_role,
                floor_level: 0,
                floor_y_mm,
                min_x_mm: bx - hx,
                max_x_mm: bx + hx,
                min_z_mm: bz + 400,
                max_z_mm: bz + z_s,
                ceiling_mm: seed.ceiling_mm,
                floor_style: seed.floor_style_front,
                window_count: 4,
                cutaway_south_wall: true,
            });
            rooms.push(CutawayRoomSpec {
                room_id: 1,
                code: seed.room1_code.to_owned(),
                name_en: seed.room1_en.to_owned(),
                name_zh: seed.room1_zh.to_owned(),
                role: seed.room1_role,
                floor_level: 0,
                floor_y_mm,
                min_x_mm: bx - hx,
                max_x_mm: bx + hx,
                min_z_mm: bz + z_n,
                max_z_mm: bz + 120,
                ceiling_mm: seed.ceiling_mm - 200,
                floor_style: seed.floor_style_inner,
                window_count: 3,
                cutaway_south_wall: false,
            });
            doorways.push(CutawayDoorway {
                doorway_id: 0,
                label_en: "South Courtyard Main Portal".to_owned(),
                label_zh: "南院正门".to_owned(),
                from_room_id: None,
                to_room_id: 0,
                axis: DoorwayWallAxis::EastWestWall,
                center_x_mm: bx,
                center_z_mm: bz + z_s,
                floor_y_mm,
                width_mm: 2_200,
                height_mm: 2_800,
            });
            doorways.push(CutawayDoorway {
                doorway_id: 1,
                label_en: "Inner Hall Connecting Archway".to_owned(),
                label_zh: "内堂拱门".to_owned(),
                from_room_id: Some(0),
                to_room_id: 1,
                axis: DoorwayWallAxis::EastWestWall,
                center_x_mm: bx,
                center_z_mm: bz + 260,
                floor_y_mm,
                width_mm: 1_800,
                height_mm: 2_600,
            });

            let r0_slots: [(i32, i32, u16); 5] = [
                (-4_300, 2_100, 0),
                (-4_300, 4_000, 16_384),
                (4_300, 2_100, 32_768),
                (4_300, 4_000, 49_152),
                (-2_200, 3_050, 0),
            ];
            for (slot, prop_seed) in r0_slots.iter().zip(seed.front_props.iter()) {
                push_solid_prop(
                    &mut props,
                    &mut next_prop_id,
                    0,
                    *prop_seed,
                    [bx + slot.0, floor_y_mm, bz + slot.1],
                    slot.2,
                );
            }

            let r1_slots: [(i32, i32, u16); 5] = [
                (-4_200, -3_400, 0),
                (-4_200, -1_200, 16_384),
                (0, -3_450, 0),
                (4_200, -3_400, 32_768),
                (4_200, -1_200, 49_152),
            ];
            for (slot, prop_seed) in r1_slots.iter().zip(seed.inner1_props.iter()) {
                push_solid_prop(
                    &mut props,
                    &mut next_prop_id,
                    1,
                    *prop_seed,
                    [bx + slot.0, floor_y_mm, bz + slot.1],
                    slot.2,
                );
            }
        }
        FloorplanKind::MetropolisGrandCourtyard
        | FloorplanKind::MetropolisMaritimeCourtyard
        | FloorplanKind::SatelliteCourtyardHall
        | FloorplanKind::VillageCourtyardHall => {
            let (hx, z_n, z_s) = match seed.floorplan {
                FloorplanKind::MetropolisGrandCourtyard => (7_300, -4_900, 5_300),
                FloorplanKind::MetropolisMaritimeCourtyard => (7_500, -4_700, 5_100),
                FloorplanKind::SatelliteCourtyardHall => (7_100, -4_800, 5_200),
                _ => (6_800, -4_600, 5_000),
            };
            stair_start_1f = (bx + 3_500, bz + 4_100);
            rooms.push(CutawayRoomSpec {
                room_id: 0,
                code: seed.room0_code.to_owned(),
                name_en: seed.room0_en.to_owned(),
                name_zh: seed.room0_zh.to_owned(),
                role: seed.room0_role,
                floor_level: 0,
                floor_y_mm,
                min_x_mm: bx - hx,
                max_x_mm: bx + hx,
                min_z_mm: bz + 400,
                max_z_mm: bz + z_s,
                ceiling_mm: seed.ceiling_mm,
                floor_style: seed.floor_style_front,
                window_count: 4,
                cutaway_south_wall: true,
            });
            rooms.push(CutawayRoomSpec {
                room_id: 1,
                code: seed.room1_code.to_owned(),
                name_en: seed.room1_en.to_owned(),
                name_zh: seed.room1_zh.to_owned(),
                role: seed.room1_role,
                floor_level: 0,
                floor_y_mm,
                min_x_mm: bx - hx,
                max_x_mm: bx - 140,
                min_z_mm: bz + z_n,
                max_z_mm: bz + 120,
                ceiling_mm: seed.ceiling_mm - 200,
                floor_style: seed.floor_style_inner,
                window_count: 3,
                cutaway_south_wall: false,
            });
            rooms.push(CutawayRoomSpec {
                room_id: 2,
                code: seed.room2_code.to_owned(),
                name_en: seed.room2_en.to_owned(),
                name_zh: seed.room2_zh.to_owned(),
                role: seed.room2_role,
                floor_level: 0,
                floor_y_mm,
                min_x_mm: bx + 140,
                max_x_mm: bx + hx,
                min_z_mm: bz + z_n,
                max_z_mm: bz + 120,
                ceiling_mm: seed.ceiling_mm - 200,
                floor_style: seed.floor_style_inner,
                window_count: 3,
                cutaway_south_wall: false,
            });
            doorways.push(CutawayDoorway {
                doorway_id: 0,
                label_en: "South Grand Courtyard Gate".to_owned(),
                label_zh: "南院大门".to_owned(),
                from_room_id: None,
                to_room_id: 0,
                axis: DoorwayWallAxis::EastWestWall,
                center_x_mm: bx,
                center_z_mm: bz + z_s,
                floor_y_mm,
                width_mm: 2_400,
                height_mm: 2_900,
            });
            doorways.push(CutawayDoorway {
                doorway_id: 1,
                label_en: "West Wing Connecting Doorway".to_owned(),
                label_zh: "西厢过门".to_owned(),
                from_room_id: Some(0),
                to_room_id: 1,
                axis: DoorwayWallAxis::EastWestWall,
                center_x_mm: bx - 3_500,
                center_z_mm: bz + 260,
                floor_y_mm,
                width_mm: 1_800,
                height_mm: 2_600,
            });
            doorways.push(CutawayDoorway {
                doorway_id: 2,
                label_en: "East Wing Connecting Doorway".to_owned(),
                label_zh: "东厢过门".to_owned(),
                from_room_id: Some(0),
                to_room_id: 2,
                axis: DoorwayWallAxis::EastWestWall,
                center_x_mm: bx + 3_500,
                center_z_mm: bz + 260,
                floor_y_mm,
                width_mm: 1_800,
                height_mm: 2_600,
            });
            doorways.push(CutawayDoorway {
                doorway_id: 3,
                label_en: "Inner Cloister Passage".to_owned(),
                label_zh: "内廊穿门".to_owned(),
                from_room_id: Some(1),
                to_room_id: 2,
                axis: DoorwayWallAxis::NorthSouthWall,
                center_x_mm: bx,
                center_z_mm: bz - 2_300,
                floor_y_mm,
                width_mm: 1_800,
                height_mm: 2_600,
            });

            let r0_slots: [(i32, i32, u16); 5] = [
                (-5_700, 2_750, 16_384),
                (-2_100, 2_750, 0),
                (0, 2_200, 0),
                (2_100, 2_750, 0),
                (5_700, 2_750, 49_152),
            ];
            for (slot, prop_seed) in r0_slots.iter().zip(seed.front_props.iter()) {
                push_solid_prop(
                    &mut props,
                    &mut next_prop_id,
                    0,
                    *prop_seed,
                    [bx + slot.0, floor_y_mm, bz + slot.1],
                    slot.2,
                );
            }

            let r1_slots: [(i32, i32, u16); 4] = [
                (-5_650, -3_550, 0),
                (-3_550, -3_650, 0),
                (-5_650, -1_400, 16_384),
                (-1_750, -3_850, 32_768),
            ];
            for (slot, prop_seed) in r1_slots.iter().zip(seed.inner1_props.iter()) {
                push_solid_prop(
                    &mut props,
                    &mut next_prop_id,
                    1,
                    *prop_seed,
                    [bx + slot.0, floor_y_mm, bz + slot.1],
                    slot.2,
                );
            }

            let r2_slots: [(i32, i32, u16); 4] = [
                (5_650, -3_550, 0),
                (3_550, -3_650, 0),
                (5_650, -1_400, 49_152),
                (1_750, -3_850, 32_768),
            ];
            for (slot, prop_seed) in r2_slots.iter().zip(seed.inner2_props.iter()) {
                push_solid_prop(
                    &mut props,
                    &mut next_prop_id,
                    2,
                    *prop_seed,
                    [bx + slot.0, floor_y_mm, bz + slot.1],
                    slot.2,
                );
            }
        }
        FloorplanKind::MetropolisBluffTwin
        | FloorplanKind::SatelliteCanalTwin
        | FloorplanKind::VillageWaystationTwin => {
            let (hx, hz) = match seed.floorplan {
                FloorplanKind::MetropolisBluffTwin => (7_000, 3_700),
                FloorplanKind::SatelliteCanalTwin => (6_900, 3_900),
                _ => (6_600, 3_500),
            };
            stair_start_1f = (bx - 3_400, bz);
            rooms.push(CutawayRoomSpec {
                room_id: 0,
                code: seed.room0_code.to_owned(),
                name_en: seed.room0_en.to_owned(),
                name_zh: seed.room0_zh.to_owned(),
                role: seed.room0_role,
                floor_level: 0,
                floor_y_mm,
                min_x_mm: bx - hx,
                max_x_mm: bx - 140,
                min_z_mm: bz - hz,
                max_z_mm: bz + hz,
                ceiling_mm: seed.ceiling_mm,
                floor_style: seed.floor_style_front,
                window_count: 4,
                cutaway_south_wall: true,
            });
            rooms.push(CutawayRoomSpec {
                room_id: 1,
                code: seed.room1_code.to_owned(),
                name_en: seed.room1_en.to_owned(),
                name_zh: seed.room1_zh.to_owned(),
                role: seed.room1_role,
                floor_level: 0,
                floor_y_mm,
                min_x_mm: bx + 140,
                max_x_mm: bx + hx,
                min_z_mm: bz - hz,
                max_z_mm: bz + hz,
                ceiling_mm: seed.ceiling_mm - 150,
                floor_style: seed.floor_style_inner,
                window_count: 4,
                cutaway_south_wall: true,
            });
            doorways.push(CutawayDoorway {
                doorway_id: 0,
                label_en: "West Hall South Entrance".to_owned(),
                label_zh: "西厅南大门".to_owned(),
                from_room_id: None,
                to_room_id: 0,
                axis: DoorwayWallAxis::EastWestWall,
                center_x_mm: bx - 3_400,
                center_z_mm: bz + hz,
                floor_y_mm,
                width_mm: 2_000,
                height_mm: 2_700,
            });
            doorways.push(CutawayDoorway {
                doorway_id: 1,
                label_en: "Central Twin-Pavilion Archway".to_owned(),
                label_zh: "中轴穿堂拱门".to_owned(),
                from_room_id: Some(0),
                to_room_id: 1,
                axis: DoorwayWallAxis::NorthSouthWall,
                center_x_mm: bx,
                center_z_mm: bz,
                floor_y_mm,
                width_mm: 2_000,
                height_mm: 2_700,
            });

            let r0_slots: [(i32, i32, u16); 4] = [
                (-5_450, -2_250, 0),
                (-5_450, 1_300, 16_384),
                (-2_200, -2_250, 0),
                (-1_650, 2_000, 49_152),
            ];
            for (slot, prop_seed) in r0_slots.iter().zip(seed.front_props.iter()) {
                push_solid_prop(
                    &mut props,
                    &mut next_prop_id,
                    0,
                    *prop_seed,
                    [bx + slot.0, floor_y_mm, bz + slot.1],
                    slot.2,
                );
            }

            let r1_slots: [(i32, i32, u16); 5] = [
                (5_300, -2_250, 0),
                (5_300, 0, 49_152),
                (5_300, 2_250, 32_768),
                (2_200, -2_250, 0),
                (2_200, 2_250, 32_768),
            ];
            for (slot, prop_seed) in r1_slots.iter().zip(seed.inner1_props.iter()) {
                push_solid_prop(
                    &mut props,
                    &mut next_prop_id,
                    1,
                    *prop_seed,
                    [bx + slot.0, floor_y_mm, bz + slot.1],
                    slot.2,
                );
            }
        }
    }

    // Hang one warm Song silk lantern in every cutaway room for interior lighting & depth.
    for room in &rooms {
        push_ceiling_lantern(&mut props, &mut next_prop_id, room);
    }

    let fp_min_x = bx + ox0;
    let fp_max_x = bx + ox1;
    let fp_min_z = bz + oz0;
    let fp_max_z = bz + oz1;
    let courtyard_planters =
        build_courtyard_planters_for_hall(seed, fp_min_x, fp_max_x, fp_min_z, fp_max_z, &doorways);

    let (upper_rooms, upper_doorways, upper_props, stairs, max_storeys) =
        build_flagship_upper_floor(
            seed,
            settlement_tier,
            bx,
            fp_min_x,
            fp_max_x,
            fp_min_z,
            fp_max_z,
            floor_y_mm,
            stair_start_1f,
        );

    let (cluster_compounds, street_grid, civic_utilities) = build_urban_cluster_layout(
        seed,
        settlement_tier,
        (fp_min_x, fp_max_x, fp_min_z, fp_max_z),
        &courtyard_planters,
    );

    MacroCityInterior {
        region: seed.region,
        region_index: seed.region_index,
        wave: seed.wave,
        circuit_id: seed.circuit_id,
        region_code: seed.region_code.to_owned(),
        region_name_en: seed.region_name_en.to_owned(),
        region_name_zh: seed.region_name_zh.to_owned(),
        building_code: seed.building_code.to_owned(),
        building_name_en: seed.building_name_en.to_owned(),
        building_name_zh: seed.building_name_zh.to_owned(),
        anchor_x_mm: seed.anchor_x_mm,
        anchor_z_mm: seed.anchor_z_mm,
        base_elev_mm: seed.base_elev_mm,
        footprint_min_x_mm: fp_min_x,
        footprint_max_x_mm: fp_max_x,
        footprint_min_z_mm: fp_min_z,
        footprint_max_z_mm: fp_max_z,
        rooms,
        doorways,
        props,
        courtyard_planters,
        settlement_tier,
        cluster_id,
        morphology,
        max_storeys,
        upper_rooms,
        upper_doorways,
        upper_props,
        stairs,
        cluster_compounds,
        street_grid,
        civic_utilities,
    }
}

/// Builds 2 deterministic flanking carved stone courtyard bamboo planter beds (`竹影石砌花池`)
/// outside an outer macro flagship hall, clearing exterior doorways (`>= 1.4 m`), hall outer walls
/// (`>= 0.6 m`), civic annexes (`>= 1.5 m`), water planes (`>= 1.0 m`), and plateau rims.
fn build_courtyard_planters_for_hall(
    seed: &MacroCitySeed,
    fp_min_x: i32,
    fp_max_x: i32,
    fp_min_z: i32,
    fp_max_z: i32,
    doorways: &[CutawayDoorway],
) -> Vec<CourtyardPlanterBed> {
    const CURB_HALF_W_MM: i32 = 900;
    const CURB_HALF_D_MM: i32 = 900;
    const SOIL_HALF_W_MM: i32 = 720;
    const SOIL_HALF_D_MM: i32 = 720;
    const CURB_HEIGHT_MM: i32 = 320;
    // W25-1: Prioritized eave-safe clearance tiers (`>= 2.1 m` wall gap / `>= 2.3 m` doorway gap)
    // so tall courtyard bamboo clumps (e.g. Jingdezhen Guild Hall `行会交子厅`) NEVER grow through
    // front stone thresholds, doorways, or overhanging Song roof fascias!
    const CLEARANCE_TIERS: [(i32, i32); 3] = [(2_100, 2_300), (1_550, 1_900), (750, 1_450)];

    let entry = doorways
        .iter()
        .find(|d| d.from_room_id.is_none())
        .or_else(|| doorways.first());
    let (door_x, door_half_w) = entry.map_or(((fp_min_x + fp_max_x) / 2, 1_100), |d| {
        (d.center_x_mm, d.width_mm / 2)
    });
    let annexes = build_macro_civic_annexes_for_region(seed.region);

    let aabb_gap = |a: (i32, i32, i32, i32), b: (i32, i32, i32, i32)| -> i32 {
        let gx = (a.0 - b.1).max(b.0 - a.1).max(0);
        let gz = (a.2 - b.3).max(b.2 - a.3).max(0);
        gx.max(gz)
    };

    let candidate_valid = |cx: i32, cz: i32, min_wall_gap: i32, min_door_gap: i32| -> bool {
        let pb = (
            cx - CURB_HALF_W_MM,
            cx + CURB_HALF_W_MM,
            cz - CURB_HALF_D_MM,
            cz + CURB_HALF_D_MM,
        );
        // Must clear outer hall footprint & overhanging roof fascia.
        if aabb_gap(pb, (fp_min_x, fp_max_x, fp_min_z, fp_max_z)) < min_wall_gap {
            return false;
        }
        // Must clear exterior doorway opening horizontally & across front threshold apron.
        if let Some(d) = entry
            && (cz - d.center_z_mm).abs() < 4_500
        {
            let door_box = (
                d.center_x_mm - d.width_mm / 2,
                d.center_x_mm + d.width_mm / 2,
                d.center_z_mm - 200,
                d.center_z_mm + 200,
            );
            if aabb_gap(pb, door_box) < min_door_gap {
                return false;
            }
        }
        // Inside plateau rim with >= 2.0 m margin.
        for &(kx, kz) in &[(pb.0, pb.2), (pb.1, pb.2), (pb.0, pb.3), (pb.1, pb.3)] {
            let dx = i64::from(kx - seed.anchor_x_mm);
            let dz = i64::from(kz - seed.anchor_z_mm);
            let dist = isqrt_u64((dx * dx + dz * dz) as u64) as i32;
            if dist > seed.plateau_radius_mm - 2_000 {
                return false;
            }
            if seed.region == WorldRegionId::LinanWestLake
                && crate::linan::support(kx, kz).is_none()
            {
                return false;
            }
        }
        // Must clear macro water boxes by >= 1.0 m.
        for &(wx0, wx1, wz0, wz1) in macro_city_water_boxes_mm() {
            if aabb_gap(pb, (wx0, wx1, wz0, wz1)) < 1_000 {
                return false;
            }
        }
        // Must clear all 3 exterior civic annexes by >= 1.5 m.
        for annex in &annexes {
            if aabb_gap(pb, annex.footprint_box_mm()) < 1_500 {
                return false;
            }
        }
        true
    };

    let mut chosen_pair_opt: Option<[(i32, i32); 2]> = None;
    for (wall_gap_mm, door_clear_mm) in CLEARANCE_TIERS {
        let min_wall = wall_gap_mm.clamp(600, 1_850);
        let min_door = door_clear_mm.clamp(1_400, 2_100);
        let flank_dx = door_half_w + door_clear_mm + CURB_HALF_W_MM;
        let south_z = fp_max_z + wall_gap_mm + CURB_HALF_D_MM;
        let south_bank_z = south_z + 1_500;
        let north_z = fp_min_z - wall_gap_mm - CURB_HALF_D_MM;
        let mid_z = (fp_min_z + fp_max_z) / 2;
        let candidates = [
            [(door_x - flank_dx, south_z), (door_x + flank_dx, south_z)],
            [
                (door_x - flank_dx, south_bank_z),
                (door_x + flank_dx, south_bank_z),
            ],
            [(door_x - flank_dx, north_z), (door_x + flank_dx, north_z)],
            [
                (fp_min_x - wall_gap_mm - CURB_HALF_W_MM, mid_z),
                (fp_max_x + wall_gap_mm + CURB_HALF_W_MM, mid_z),
            ],
        ];
        if let Some(pair) = candidates.into_iter().find(|pair| {
            pair.iter()
                .all(|&(cx, cz)| candidate_valid(cx, cz, min_wall, min_door))
        }) {
            chosen_pair_opt = Some(pair);
            break;
        }
    }
    let chosen_pair = chosen_pair_opt.unwrap_or_else(|| {
        let mid_z = (fp_min_z + fp_max_z) / 2;
        [
            (fp_min_x - 1_550 - CURB_HALF_W_MM, mid_z),
            (fp_max_x + 1_550 + CURB_HALF_W_MM, mid_z),
        ]
    });

    let labels = [
        (
            "Courtyard Bamboo Stone Planter West",
            "竹影石砌花池甲",
            0u16,
        ),
        (
            "Courtyard Bamboo Stone Planter East",
            "竹影石砌花池乙",
            16_384u16,
        ),
    ];

    chosen_pair
        .into_iter()
        .zip(labels)
        .enumerate()
        .map(
            |(idx, ((x_mm, z_mm), (label_en, label_zh, yaw_u16)))| CourtyardPlanterBed {
                planter_id: idx as u8,
                flora_kind: PropKind::BambooClump,
                label_en: label_en.to_owned(),
                label_zh: label_zh.to_owned(),
                x_mm,
                y_mm: seed.base_elev_mm,
                z_mm,
                curb_half_w_mm: CURB_HALF_W_MM,
                curb_half_d_mm: CURB_HALF_D_MM,
                soil_half_w_mm: SOIL_HALF_W_MM,
                soil_half_d_mm: SOIL_HALF_D_MM,
                curb_height_mm: CURB_HEIGHT_MM,
                yaw_u16,
            },
        )
        .collect()
}

/// Returns the deterministic carved stone courtyard bamboo planter beds for an outer macro city
/// (`R14–R31`), or empty `Vec` for core hub regions (`R01–R13`).
pub fn build_courtyard_planter_beds_for_region(region: WorldRegionId) -> Vec<CourtyardPlanterBed> {
    build_macro_city_interior(region)
        .map(|interior| interior.courtyard_planters)
        .unwrap_or_default()
}

/// Builds all 18 outer macro-city walkable cutaway interiors (`R14–R31`) deterministically.
pub fn build_all_macro_city_interiors() -> Vec<MacroCityInterior> {
    OUTER_MACRO_CITY_SEEDS
        .iter()
        .map(build_city_from_seed)
        .collect()
}

/// Builds the walkable cutaway interior for a single outer macro `WorldRegionId` (`R14–R31`).
pub fn build_macro_city_interior(region: WorldRegionId) -> Option<MacroCityInterior> {
    OUTER_MACRO_CITY_SEEDS
        .iter()
        .find(|s| s.region == region)
        .map(build_city_from_seed)
}

// =============================================================================
// 4. Pure-Integer Millimeter Architectural Auditor & Anti-Tautology Controls
// =============================================================================

/// Concrete architectural clearance or topology violation detected by `audit_macro_city_interior`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct InteriorAuditDefect {
    pub code: &'static str,
    pub room_id: Option<u8>,
    pub detail_en: String,
    pub detail_zh: String,
}

/// Strict deterministic per-city audit result for one outer macro cutaway interior.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct MacroCityInteriorAudit {
    pub region: WorldRegionId,
    pub region_index: u8,
    pub wave: u8,
    pub region_name_en: String,
    pub region_name_zh: String,
    pub building_name_en: String,
    pub building_name_zh: String,
    pub room_count: usize,
    pub reachable_room_count: usize,
    pub doorway_count: usize,
    pub solid_prop_count: usize,
    pub total_prop_count: usize,
    pub min_ceiling_mm: i32,
    pub min_span_mm: i32,
    pub min_doorway_width_mm: i32,
    pub min_prop_clearance_mm: i32,
    pub min_wall_clearance_mm: i32,
    pub narrow_doorways: usize,
    pub blocked_doorways: usize,
    pub wall_clips: usize,
    pub prop_overlaps: usize,
    pub prop_clearance_violations: usize,
    pub ungrounded_props: usize,
    pub room_overlaps: usize,
    pub pad_bound_violations: usize,
    pub passed: bool,
    pub defects: Vec<InteriorAuditDefect>,
}

/// Exact integer millimeter edge-to-edge Euclidean distance between two axis-aligned prop boxes.
/// Returns negative penetration depth when the two AABBs physically overlap.
#[inline]
pub fn prop_aabb_clearance_mm(a: &InteriorPropPlacement, b: &InteriorPropPlacement) -> i32 {
    let gap_x = (a.x_mm - b.x_mm).abs() - (a.half_w_mm + b.half_w_mm);
    let gap_z = (a.z_mm - b.z_mm).abs() - (a.half_d_mm + b.half_d_mm);
    if gap_x < 0 && gap_z < 0 {
        gap_x.max(gap_z)
    } else {
        let dx = i64::from(gap_x.max(0));
        let dz = i64::from(gap_z.max(0));
        isqrt_u64((dx * dx + dz * dz) as u64) as i32
    }
}

/// Returns `true` when `prop`'s solid AABB intrudes into `doorway`'s unobstructed egress corridor.
#[inline]
fn prop_blocks_doorway(prop: &InteriorPropPlacement, doorway: &CutawayDoorway) -> bool {
    let (egress_half_x, egress_half_z) = match doorway.axis {
        DoorwayWallAxis::EastWestWall => {
            (doorway.width_mm / 2 + 150, MIN_DOORWAY_EGRESS_CLEARANCE_MM)
        }
        DoorwayWallAxis::NorthSouthWall => {
            (MIN_DOORWAY_EGRESS_CLEARANCE_MM, doorway.width_mm / 2 + 150)
        }
    };
    let overlap_x = (prop.x_mm - doorway.center_x_mm).abs() < (prop.half_w_mm + egress_half_x);
    let overlap_z = (prop.z_mm - doorway.center_z_mm).abs() < (prop.half_d_mm + egress_half_z);
    overlap_x && overlap_z
}

fn doorway_aligned_to_room(doorway: &CutawayDoorway, room: &CutawayRoomSpec) -> bool {
    let half_w = doorway.width_mm / 2;
    let wall_tol = WALL_THICKNESS_MM + 40;
    match doorway.axis {
        DoorwayWallAxis::EastWestWall => {
            let on_north = (doorway.center_z_mm - room.min_z_mm).abs() <= wall_tol;
            let on_south = (doorway.center_z_mm - room.max_z_mm).abs() <= wall_tol;
            let spans_x = doorway.center_x_mm - half_w >= room.min_x_mm
                && doorway.center_x_mm + half_w <= room.max_x_mm;
            (on_north || on_south) && spans_x
        }
        DoorwayWallAxis::NorthSouthWall => {
            let on_west = (doorway.center_x_mm - room.min_x_mm).abs() <= wall_tol;
            let on_east = (doorway.center_x_mm - room.max_x_mm).abs() <= wall_tol;
            let spans_z = doorway.center_z_mm - half_w >= room.min_z_mm
                && doorway.center_z_mm + half_w <= room.max_z_mm;
            (on_west || on_east) && spans_z
        }
    }
}

/// Audits a single `MacroCityInterior` against every M102 millimeter clearance, grounding,
/// wall-clip, prop-overlap, doorway-width, doorway-egress, BFS-connectivity, and pad-bound rule.
pub fn audit_macro_city_interior(interior: &MacroCityInterior) -> MacroCityInteriorAudit {
    let mut defects = Vec::new();
    let mut min_ceiling_mm = i32::MAX;
    let mut min_span_mm = i32::MAX;
    let mut min_doorway_width_mm = i32::MAX;
    let mut min_prop_clearance_mm = i32::MAX;
    let mut min_wall_clearance_mm = i32::MAX;
    let mut narrow_doorways = 0usize;
    let mut blocked_doorways = 0usize;
    let mut wall_clips = 0usize;
    let mut prop_overlaps = 0usize;
    let mut prop_clearance_violations = 0usize;
    let mut ungrounded_props = 0usize;
    let mut room_overlaps = 0usize;
    let mut pad_bound_violations = 0usize;

    // 1. Minimum multi-room requirement.
    if interior.rooms.len() < MIN_CUTAWAY_ROOMS_PER_CITY {
        defects.push(InteriorAuditDefect {
            code: "INSUFFICIENT_ROOMS",
            room_id: None,
            detail_en: format!(
                "{} has only {} room(s) (requires >= {})",
                interior.building_name_en,
                interior.rooms.len(),
                MIN_CUTAWAY_ROOMS_PER_CITY
            ),
            detail_zh: format!(
                "{} 仅含 {} 间房（须 >= {} 间）",
                interior.building_name_zh,
                interior.rooms.len(),
                MIN_CUTAWAY_ROOMS_PER_CITY
            ),
        });
    }

    // 2. Verify building footprint sits strictly inside its flattened macro pad plateau.
    if let Some(zone) = MACRO_PAD_EXCLUSION_ZONES
        .iter()
        .find(|z| z.region == interior.region)
    {
        let corners = [
            (interior.footprint_min_x_mm, interior.footprint_min_z_mm),
            (interior.footprint_max_x_mm, interior.footprint_min_z_mm),
            (interior.footprint_min_x_mm, interior.footprint_max_z_mm),
            (interior.footprint_max_x_mm, interior.footprint_max_z_mm),
        ];
        for (cx, cz) in corners {
            if !zone.contains_flat_plateau_mm(cx, cz) {
                pad_bound_violations += 1;
                defects.push(InteriorAuditDefect {
                    code: "BUILDING_OUTSIDE_MACRO_PAD",
                    room_id: None,
                    detail_en: format!(
                        "Footprint corner ({cx}, {cz}) mm extends past flat macro plateau radius {} mm",
                        zone.plateau_radius_mm
                    ),
                    detail_zh: format!(
                        "建筑角点 ({cx}, {cz}) mm 超出宏城平整台基半径 {} mm",
                        zone.plateau_radius_mm
                    ),
                });
            }
        }
    } else {
        pad_bound_violations += 1;
        defects.push(InteriorAuditDefect {
            code: "MISSING_MACRO_PAD_ZONE",
            room_id: None,
            detail_en: format!(
                "Region {:?} has no registered MacroPadExclusionZone",
                interior.region
            ),
            detail_zh: format!("区域 {:?} 缺少 MacroPadExclusionZone 登记", interior.region),
        });
    }

    // 3. Per-room span, ceiling, footprint containment, and non-empty staging checks.
    for room in &interior.rooms {
        let span = room.min_span_mm();
        min_span_mm = min_span_mm.min(span);
        min_ceiling_mm = min_ceiling_mm.min(room.ceiling_mm);

        if room.ceiling_mm < MIN_CEILING_HEIGHT_MM {
            defects.push(InteriorAuditDefect {
                code: "LOW_CEILING",
                room_id: Some(room.room_id),
                detail_en: format!(
                    "Room '{}' ceiling {} mm < {} mm",
                    room.name_en, room.ceiling_mm, MIN_CEILING_HEIGHT_MM
                ),
                detail_zh: format!(
                    "房间「{}」层高 {} mm < {} mm",
                    room.name_zh, room.ceiling_mm, MIN_CEILING_HEIGHT_MM
                ),
            });
        }
        if span < MIN_ROOM_SPAN_MM {
            defects.push(InteriorAuditDefect {
                code: "NARROW_ROOM_SPAN",
                room_id: Some(room.room_id),
                detail_en: format!(
                    "Room '{}' min span {} mm < {} mm",
                    room.name_en, span, MIN_ROOM_SPAN_MM
                ),
                detail_zh: format!(
                    "房间「{}」最窄净宽 {} mm < {} mm",
                    room.name_zh, span, MIN_ROOM_SPAN_MM
                ),
            });
        }
        if room.min_x_mm < interior.footprint_min_x_mm
            || room.max_x_mm > interior.footprint_max_x_mm
            || room.min_z_mm < interior.footprint_min_z_mm
            || room.max_z_mm > interior.footprint_max_z_mm
        {
            defects.push(InteriorAuditDefect {
                code: "ROOM_OUTSIDE_FOOTPRINT",
                room_id: Some(room.room_id),
                detail_en: format!("Room '{}' exceeds outer building footprint", room.name_en),
                detail_zh: format!("房间「{}」超出建筑外廓", room.name_zh),
            });
        }

        let solid_in_room = interior
            .props
            .iter()
            .filter(|p| p.room_id == room.room_id && p.is_solid)
            .count();
        if solid_in_room < 2 {
            defects.push(InteriorAuditDefect {
                code: "SPARSE_ROOM_STAGING",
                room_id: Some(room.room_id),
                detail_en: format!(
                    "Room '{}' has only {} solid prop(s) (requires >= 2)",
                    room.name_en, solid_in_room
                ),
                detail_zh: format!(
                    "房间「{}」实体陈设仅 {} 件（须 >= 2 件）",
                    room.name_zh, solid_in_room
                ),
            });
        }
    }

    // 4. Room-to-room interior non-overlap check on same floor level.
    for i in 0..interior.rooms.len() {
        for j in (i + 1)..interior.rooms.len() {
            let a = &interior.rooms[i];
            let b = &interior.rooms[j];
            if a.floor_level != b.floor_level {
                continue;
            }
            let overlap_x = a.min_x_mm < b.max_x_mm && b.min_x_mm < a.max_x_mm;
            let overlap_z = a.min_z_mm < b.max_z_mm && b.min_z_mm < a.max_z_mm;
            if overlap_x && overlap_z {
                room_overlaps += 1;
                defects.push(InteriorAuditDefect {
                    code: "ROOM_OVERLAP",
                    room_id: Some(a.room_id),
                    detail_en: format!("Room '{}' overlaps room '{}'", a.name_en, b.name_en),
                    detail_zh: format!("房间「{}」与「{}」重叠", a.name_zh, b.name_zh),
                });
            }
        }
    }

    // 5. Doorway width, height, alignment, and exterior-to-all-rooms BFS connectivity.
    for dw in &interior.doorways {
        min_doorway_width_mm = min_doorway_width_mm.min(dw.width_mm);
        if dw.width_mm < MIN_DOORWAY_WIDTH_MM {
            narrow_doorways += 1;
            defects.push(InteriorAuditDefect {
                code: "NARROW_DOORWAY",
                room_id: Some(dw.to_room_id),
                detail_en: format!(
                    "Doorway '{}' width {} mm < {} mm minimum",
                    dw.label_en, dw.width_mm, MIN_DOORWAY_WIDTH_MM
                ),
                detail_zh: format!(
                    "门洞「{}」净宽 {} mm < 最小门宽 {} mm",
                    dw.label_zh, dw.width_mm, MIN_DOORWAY_WIDTH_MM
                ),
            });
        }
        if dw.height_mm < MIN_DOORWAY_HEIGHT_MM {
            defects.push(InteriorAuditDefect {
                code: "LOW_DOORWAY",
                room_id: Some(dw.to_room_id),
                detail_en: format!(
                    "Doorway '{}' lintel height {} mm < {} mm",
                    dw.label_en, dw.height_mm, MIN_DOORWAY_HEIGHT_MM
                ),
                detail_zh: format!(
                    "门洞「{}」净高 {} mm < {} mm",
                    dw.label_zh, dw.height_mm, MIN_DOORWAY_HEIGHT_MM
                ),
            });
        }
        if let Some(to_room) = interior.rooms.iter().find(|r| r.room_id == dw.to_room_id) {
            if !doorway_aligned_to_room(dw, to_room) {
                defects.push(InteriorAuditDefect {
                    code: "DOORWAY_MISALIGNED",
                    room_id: Some(dw.to_room_id),
                    detail_en: format!(
                        "Doorway '{}' does not sit cleanly on room '{}' boundary wall",
                        dw.label_en, to_room.name_en
                    ),
                    detail_zh: format!(
                        "门洞「{}」未准确落在「{}」墙体边界",
                        dw.label_zh, to_room.name_zh
                    ),
                });
            }
        } else {
            defects.push(InteriorAuditDefect {
                code: "DANGLING_DOORWAY",
                room_id: Some(dw.to_room_id),
                detail_en: format!(
                    "Doorway '{}' references unknown room {}",
                    dw.label_en, dw.to_room_id
                ),
                detail_zh: format!(
                    "门洞「{}」引用了不存在的房间 {}",
                    dw.label_zh, dw.to_room_id
                ),
            });
        }
        if let Some(from_id) = dw.from_room_id
            && let Some(from_room) = interior.rooms.iter().find(|r| r.room_id == from_id)
            && !doorway_aligned_to_room(dw, from_room)
        {
            defects.push(InteriorAuditDefect {
                code: "DOORWAY_MISALIGNED",
                room_id: Some(from_id),
                detail_en: format!(
                    "Doorway '{}' does not sit cleanly on source room '{}' boundary wall",
                    dw.label_en, from_room.name_en
                ),
                detail_zh: format!(
                    "门洞「{}」未准确落在源房间「{}」墙体边界",
                    dw.label_zh, from_room.name_zh
                ),
            });
        }
    }

    // BFS reachability from exterior courtyard portals (`from_room_id == None`) over passable doorways.
    let mut visited = vec![false; interior.rooms.len()];
    let mut queue = VecDeque::new();
    for dw in &interior.doorways {
        if dw.from_room_id.is_none()
            && dw.width_mm >= MIN_DOORWAY_WIDTH_MM
            && let Some(pos) = interior
                .rooms
                .iter()
                .position(|r| r.room_id == dw.to_room_id)
            && !visited[pos]
        {
            visited[pos] = true;
            queue.push_back(dw.to_room_id);
        }
    }
    while let Some(curr_id) = queue.pop_front() {
        for dw in &interior.doorways {
            if dw.width_mm < MIN_DOORWAY_WIDTH_MM {
                continue;
            }
            let neighbor = match dw.from_room_id {
                Some(a) if a == curr_id => Some(dw.to_room_id),
                Some(a) if dw.to_room_id == curr_id => Some(a),
                _ => None,
            };
            if let Some(next_id) = neighbor
                && let Some(pos) = interior.rooms.iter().position(|r| r.room_id == next_id)
                && !visited[pos]
            {
                visited[pos] = true;
                queue.push_back(next_id);
            }
        }
    }
    let reachable_room_count = visited.iter().filter(|&&v| v).count();
    if reachable_room_count < interior.rooms.len() {
        defects.push(InteriorAuditDefect {
            code: "UNREACHABLE_ROOM",
            room_id: None,
            detail_en: format!(
                "Only {}/{} rooms are reachable from exterior entrance via >= {} mm doorways",
                reachable_room_count,
                interior.rooms.len(),
                MIN_DOORWAY_WIDTH_MM
            ),
            detail_zh: format!(
                "仅 {}/{} 间房可经 >= {} mm 门洞从室外可达",
                reachable_room_count,
                interior.rooms.len(),
                MIN_DOORWAY_WIDTH_MM
            ),
        });
    }

    // 6. Grounded props, wall-clip check, pairwise prop clearance/overlap, and doorway blockage.
    let solid_props: Vec<&InteriorPropPlacement> =
        interior.props.iter().filter(|p| p.is_solid).collect();

    for p in &solid_props {
        let Some(room) = interior.rooms.iter().find(|r| r.room_id == p.room_id) else {
            defects.push(InteriorAuditDefect {
                code: "ORPHAN_PROP",
                room_id: Some(p.room_id),
                detail_en: format!(
                    "Prop '{}' assigned to missing room {}",
                    p.label_en, p.room_id
                ),
                detail_zh: format!("陈设「{}」归属不存在的房间 {}", p.label_zh, p.room_id),
            });
            continue;
        };

        if p.y_mm != room.floor_y_mm {
            ungrounded_props += 1;
            defects.push(InteriorAuditDefect {
                code: "UNGROUNDED_PROP",
                room_id: Some(room.room_id),
                detail_en: format!(
                    "Prop '{}' y={} mm != room floor {} mm",
                    p.label_en, p.y_mm, room.floor_y_mm
                ),
                detail_zh: format!(
                    "陈设「{}」高度 {} mm 与地面 {} mm 未贴地",
                    p.label_zh, p.y_mm, room.floor_y_mm
                ),
            });
        }

        let west_clr = (p.x_mm - p.half_w_mm) - room.min_x_mm;
        let east_clr = room.max_x_mm - (p.x_mm + p.half_w_mm);
        let north_clr = (p.z_mm - p.half_d_mm) - room.min_z_mm;
        let south_clr = room.max_z_mm - (p.z_mm + p.half_d_mm);
        let wall_clr = west_clr.min(east_clr).min(north_clr).min(south_clr);
        min_wall_clearance_mm = min_wall_clearance_mm.min(wall_clr);

        if wall_clr < MIN_WALL_INNER_CLEARANCE_MM {
            wall_clips += 1;
            defects.push(InteriorAuditDefect {
                code: "WALL_CLIP",
                room_id: Some(room.room_id),
                detail_en: format!(
                    "Prop '{}' clips/crowds wall of '{}' (clearance {} mm < {} mm)",
                    p.label_en, room.name_en, wall_clr, MIN_WALL_INNER_CLEARANCE_MM
                ),
                detail_zh: format!(
                    "陈设「{}」侵入「{}」墙体净空（{} mm < {} mm）",
                    p.label_zh, room.name_zh, wall_clr, MIN_WALL_INNER_CLEARANCE_MM
                ),
            });
        }

        for dw in &interior.doorways {
            let touches_room =
                dw.to_room_id == room.room_id || dw.from_room_id == Some(room.room_id);
            if touches_room && prop_blocks_doorway(p, dw) {
                blocked_doorways += 1;
                defects.push(InteriorAuditDefect {
                    code: "DOORWAY_BLOCKED",
                    room_id: Some(room.room_id),
                    detail_en: format!(
                        "Prop '{}' intrudes into doorway '{}' egress zone",
                        p.label_en, dw.label_en
                    ),
                    detail_zh: format!("陈设「{}」阻塞门洞「{}」动线", p.label_zh, dw.label_zh),
                });
            }
        }
    }

    // Pairwise solid prop overlap & minimum clearance (`>= 350 mm`) per room.
    for i in 0..solid_props.len() {
        for j in (i + 1)..solid_props.len() {
            let a = solid_props[i];
            let b = solid_props[j];
            if a.room_id != b.room_id {
                continue;
            }
            let clr = prop_aabb_clearance_mm(a, b);
            min_prop_clearance_mm = min_prop_clearance_mm.min(clr);
            if clr < 0 {
                prop_overlaps += 1;
                prop_clearance_violations += 1;
                defects.push(InteriorAuditDefect {
                    code: "PROP_OVERLAP",
                    room_id: Some(a.room_id),
                    detail_en: format!(
                        "Props '{}' and '{}' overlap by {} mm",
                        a.label_en, b.label_en, -clr
                    ),
                    detail_zh: format!(
                        "陈设「{}」与「{}」重叠 {} mm",
                        a.label_zh, b.label_zh, -clr
                    ),
                });
            } else if clr < MIN_PROP_CLEARANCE_MM {
                prop_clearance_violations += 1;
                defects.push(InteriorAuditDefect {
                    code: "PROP_CLEARANCE_VIOLATION",
                    room_id: Some(a.room_id),
                    detail_en: format!(
                        "Props '{}' and '{}' clearance {} mm < {} mm",
                        a.label_en, b.label_en, clr, MIN_PROP_CLEARANCE_MM
                    ),
                    detail_zh: format!(
                        "陈设「{}」与「{}」间距 {} mm < {} mm",
                        a.label_zh, b.label_zh, clr, MIN_PROP_CLEARANCE_MM
                    ),
                });
            }
        }
    }

    if min_ceiling_mm == i32::MAX {
        min_ceiling_mm = 0;
    }
    if min_span_mm == i32::MAX {
        min_span_mm = 0;
    }
    if min_doorway_width_mm == i32::MAX {
        min_doorway_width_mm = 0;
    }
    if min_prop_clearance_mm == i32::MAX {
        min_prop_clearance_mm = 0;
    }
    if min_wall_clearance_mm == i32::MAX {
        min_wall_clearance_mm = 0;
    }

    let passed = defects.is_empty();

    MacroCityInteriorAudit {
        region: interior.region,
        region_index: interior.region_index,
        wave: interior.wave,
        region_name_en: interior.region_name_en.clone(),
        region_name_zh: interior.region_name_zh.clone(),
        building_name_en: interior.building_name_en.clone(),
        building_name_zh: interior.building_name_zh.clone(),
        room_count: interior.rooms.len(),
        reachable_room_count,
        doorway_count: interior.doorways.len(),
        solid_prop_count: solid_props.len(),
        total_prop_count: interior.props.len(),
        min_ceiling_mm,
        min_span_mm,
        min_doorway_width_mm,
        min_prop_clearance_mm,
        min_wall_clearance_mm,
        narrow_doorways,
        blocked_doorways,
        wall_clips,
        prop_overlaps,
        prop_clearance_violations,
        ungrounded_props,
        room_overlaps,
        pad_bound_violations,
        passed,
        defects,
    }
}

/// Summary of the mandatory M102 anti-tautology negative-control checks.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct M102NegativeControlSummary {
    /// Negative Control (a1): narrowing a doorway to `900 mm < 1_600 mm` MUST fail audit.
    pub narrow_doorway_rejected: bool,
    pub narrow_doorway_count_detected: usize,
    /// Negative Control (a2): pushing a solid prop into an interior wall MUST fail audit.
    pub wall_clip_prop_rejected: bool,
    pub wall_clip_count_detected: usize,
    /// Negative Control (b): injecting pebbles directly inside all 18 macro pads MUST detect
    /// pre-suppression intrusions and reduce them to `0` post-suppression.
    pub injected_pebbles_total: usize,
    pub injected_pre_intrusions: usize,
    pub injected_suppressed: usize,
    pub injected_post_intrusions: usize,
    pub injected_pad_suppression_passed: bool,
    pub all_passed: bool,
}

/// Runs all three anti-tautology negative-control probes deterministically.
pub fn run_m102_negative_controls() -> M102NegativeControlSummary {
    // (a1) Narrow doorway (`900 mm < 1_600 mm`) on Jingdezhen Porcelain Guild Hall.
    let mut jingdezhen = build_macro_city_interior(WorldRegionId::JingdezhenKiln)
        .expect("Jingdezhen outer macro interior must exist");
    jingdezhen.doorways[1].width_mm = 900;
    let narrow_audit = audit_macro_city_interior(&jingdezhen);
    let narrow_doorway_rejected = !narrow_audit.passed && narrow_audit.narrow_doorways == 1;

    // (a2) Wall-clipping interior prop on Dunhuang Mogao Caravan Inn.
    let mut dunhuang = build_macro_city_interior(WorldRegionId::DunhuangMogao)
        .expect("Dunhuang outer macro interior must exist");
    let west_wall_x = dunhuang.rooms[0].min_x_mm;
    let solid_prop = dunhuang
        .props
        .iter_mut()
        .find(|p| p.room_id == 0 && p.is_solid)
        .expect("Dunhuang Room 0 must have solid props");
    // Place prop center 100 mm inside West wall so its half_w_mm (> 350 mm) deeply penetrates the wall.
    solid_prop.x_mm = west_wall_x + 100;
    let clip_audit = audit_macro_city_interior(&dunhuang);
    let wall_clip_prop_rejected = !clip_audit.passed && clip_audit.wall_clips >= 1;

    // (b) Inject 36 pad pebbles (2 inside each of the 18 macro pads: pad center + cutaway interior)
    //     plus 18 legitimate wilderness pebbles outside all pads (`+350 m` east of each pad center).
    let mut synthetic_pebbles = Vec::with_capacity(OUTER_MACRO_REGION_COUNT * 3);
    for zone in &MACRO_PAD_EXCLUSION_ZONES {
        // Intruder #1: dead center of macro architectural pad.
        synthetic_pebbles.push(PebbleCandidateMm {
            x_mm: zone.pad_center_x_mm,
            z_mm: zone.pad_center_z_mm,
        });
        // Intruder #2: center of flagship cutaway building footprint.
        synthetic_pebbles.push(PebbleCandidateMm {
            x_mm: (zone.building_min_x_mm + zone.building_max_x_mm) / 2,
            z_mm: (zone.building_min_z_mm + zone.building_max_z_mm) / 2,
        });
        // Legitimate wilderness pebble strictly outside all macro pads (+350 m east).
        synthetic_pebbles.push(PebbleCandidateMm {
            x_mm: zone.pad_center_x_mm + 350_000,
            z_mm: zone.pad_center_z_mm,
        });
    }
    let sup = filter_continent_pebbles(&synthetic_pebbles);
    let expected_intruders = OUTER_MACRO_REGION_COUNT * 2;
    let injected_pad_suppression_passed = sup.pre_suppression_intrusions == expected_intruders
        && sup.suppressed_count == expected_intruders
        && sup.retained_count == OUTER_MACRO_REGION_COUNT
        && sup.post_suppression_intrusions == 0;

    let all_passed =
        narrow_doorway_rejected && wall_clip_prop_rejected && injected_pad_suppression_passed;

    M102NegativeControlSummary {
        narrow_doorway_rejected,
        narrow_doorway_count_detected: narrow_audit.narrow_doorways,
        wall_clip_prop_rejected,
        wall_clip_count_detected: clip_audit.wall_clips,
        injected_pebbles_total: sup.total_input,
        injected_pre_intrusions: sup.pre_suppression_intrusions,
        injected_suppressed: sup.suppressed_count,
        injected_post_intrusions: sup.post_suppression_intrusions,
        injected_pad_suppression_passed,
        all_passed,
    }
}

/// Complete M102 master audit report covering all 18 outer macro cutaway interiors, live
/// `continent_pcg` chunk pebble suppression across all 18 macro pads, anti-tautology negative
/// controls, and canonical deterministic `StateHash`.
#[derive(Clone, Debug)]
pub struct M102MacroInteriorsAuditReport {
    pub continent_seed: u64,
    pub outer_regions_total: usize,
    pub outer_regions_passed: usize,
    pub total_rooms: usize,
    pub total_reachable_rooms: usize,
    pub total_doorways: usize,
    pub total_solid_props: usize,
    pub total_props: usize,
    pub global_min_ceiling_mm: i32,
    pub global_min_span_mm: i32,
    pub global_min_doorway_width_mm: i32,
    pub global_min_prop_clearance_mm: i32,
    pub global_min_wall_clearance_mm: i32,
    pub total_narrow_doorways: usize,
    pub total_blocked_doorways: usize,
    pub total_wall_clips: usize,
    pub total_prop_overlaps: usize,
    pub total_prop_clearance_violations: usize,
    pub pad_exclusion_zone_count: usize,
    pub chunks_scanned: usize,
    pub pad_suppression: PadSuppressionResult,
    pub live_chunk_pebble_intrusions: usize,
    pub live_chunk_tree_intrusions: usize,
    pub negative_controls: M102NegativeControlSummary,
    pub city_audits: Vec<MacroCityInteriorAudit>,
    pub all_passed: bool,
    pub state_hash: StateHash,
}

/// Computes the canonical deterministic BLAKE3 `StateHash` over all 18 outer macro city
/// interiors, pad exclusion zones, pebble suppression telemetry, and negative-control outcomes.
pub fn compute_m102_state_hash(
    interiors: &[MacroCityInterior],
    city_audits: &[MacroCityInteriorAudit],
    pad_suppression: &PadSuppressionResult,
    live_chunk_pebble_intrusions: usize,
    live_chunk_tree_intrusions: usize,
    neg: &M102NegativeControlSummary,
    continent_seed: u64,
) -> StateHash {
    let mut hb = StateHash::builder();
    hb.bytes(b"M102_MACRO_INTERIORS_V1");
    hb.u64(continent_seed);
    hb.u32(interiors.len() as u32);

    for (interior, audit) in interiors.iter().zip(city_audits.iter()) {
        hb.u8(interior.region as u8);
        hb.u8(interior.region_index);
        hb.u8(interior.wave);
        hb.u8(interior.circuit_id);
        hb.u8(interior.settlement_tier as u8);
        hb.u8(interior.cluster_id as u8);
        hb.u8(interior.morphology as u8);
        hb.u8(interior.max_storeys);
        hb.u32(interior.upper_rooms.len() as u32);
        hb.u32(interior.cluster_compounds.len() as u32);
        hb.u32(interior.street_grid.len() as u32);
        hb.u32(interior.civic_utilities.len() as u32);
        hb.bytes(interior.building_code.as_bytes());
        hb.i32(interior.anchor_x_mm);
        hb.i32(interior.anchor_z_mm);
        hb.i32(interior.base_elev_mm);
        hb.i32(interior.footprint_min_x_mm);
        hb.i32(interior.footprint_max_x_mm);
        hb.i32(interior.footprint_min_z_mm);
        hb.i32(interior.footprint_max_z_mm);
        hb.u32(interior.rooms.len() as u32);
        for r in &interior.rooms {
            hb.u8(r.room_id);
            hb.u8(r.role as u8);
            hb.i32(r.floor_y_mm);
            hb.i32(r.min_x_mm);
            hb.i32(r.max_x_mm);
            hb.i32(r.min_z_mm);
            hb.i32(r.max_z_mm);
            hb.i32(r.ceiling_mm);
        }
        hb.u32(interior.doorways.len() as u32);
        for d in &interior.doorways {
            hb.u8(d.doorway_id);
            hb.u8(d.from_room_id.unwrap_or(255));
            hb.u8(d.to_room_id);
            hb.u8(d.axis as u8);
            hb.i32(d.center_x_mm);
            hb.i32(d.center_z_mm);
            hb.i32(d.width_mm);
            hb.i32(d.height_mm);
        }
        hb.u32(interior.props.len() as u32);
        for p in &interior.props {
            hb.u32(u32::from(p.prop_id));
            hb.u8(p.room_id);
            hb.i32(p.x_mm);
            hb.i32(p.y_mm);
            hb.i32(p.z_mm);
            hb.i32(p.half_w_mm);
            hb.i32(p.half_d_mm);
            hb.u8(u8::from(p.is_solid));
        }
        hb.u32(interior.courtyard_planters.len() as u32);
        for bed in &interior.courtyard_planters {
            hb.u8(bed.planter_id);
            hb.i32(bed.x_mm);
            hb.i32(bed.y_mm);
            hb.i32(bed.z_mm);
            hb.i32(bed.curb_half_w_mm);
            hb.i32(bed.curb_half_d_mm);
            hb.i32(bed.soil_half_w_mm);
            hb.i32(bed.soil_half_d_mm);
            hb.i32(bed.curb_height_mm);
            hb.u32(u32::from(bed.yaw_u16));
        }
        hb.u8(u8::from(audit.passed));
        hb.i32(audit.min_prop_clearance_mm);
        hb.i32(audit.min_wall_clearance_mm);
        hb.i32(audit.min_doorway_width_mm);
    }

    for zone in &MACRO_PAD_EXCLUSION_ZONES {
        hb.u8(zone.region as u8);
        hb.i32(zone.pad_center_x_mm);
        hb.i32(zone.pad_center_z_mm);
        hb.i32(zone.pad_exclusion_radius_mm);
        hb.i32(zone.building_min_x_mm);
        hb.i32(zone.building_max_x_mm);
        hb.i32(zone.building_min_z_mm);
        hb.i32(zone.building_max_z_mm);
    }

    hb.u64(pad_suppression.total_input as u64);
    hb.u64(pad_suppression.suppressed_count as u64);
    hb.u64(pad_suppression.retained_count as u64);
    hb.u64(pad_suppression.pre_suppression_intrusions as u64);
    hb.u64(pad_suppression.post_suppression_intrusions as u64);
    for &c in &pad_suppression.suppressed_per_region {
        hb.u64(c as u64);
    }
    hb.u64(live_chunk_pebble_intrusions as u64);
    hb.u64(live_chunk_tree_intrusions as u64);
    hb.u8(u8::from(neg.narrow_doorway_rejected));
    hb.u8(u8::from(neg.wall_clip_prop_rejected));
    hb.u8(u8::from(neg.injected_pad_suppression_passed));
    hb.u64(neg.injected_suppressed as u64);

    hb.finish()
}

/// Executes the full M102 audit across all 18 outer macro cities, live `continent_pcg` chunk
/// footprints overlapping all 18 macro pads, and all anti-tautology negative controls.
pub fn run_m102_macro_interiors_audit(continent_seed: u64) -> M102MacroInteriorsAuditReport {
    let interiors = build_all_macro_city_interiors();
    let city_audits: Vec<MacroCityInteriorAudit> =
        interiors.iter().map(audit_macro_city_interior).collect();

    // Scan every 24 m continent chunk overlapping all 18 macro architectural pads (`±(radius + 24 m)`).
    let chunk_mm = CONTINENT_CHUNK_M * 1_000;
    let mut chunks_scanned = 0usize;
    let mut raw_pebble_candidates = Vec::new();
    let mut live_chunk_pebble_intrusions = 0usize;
    let mut live_chunk_tree_intrusions = 0usize;

    for zone in &MACRO_PAD_EXCLUSION_ZONES {
        let span_mm = zone.pad_exclusion_radius_mm + chunk_mm;
        let min_cx = (zone.pad_center_x_mm - span_mm).div_euclid(chunk_mm);
        let max_cx = (zone.pad_center_x_mm + span_mm).div_euclid(chunk_mm);
        let min_cz = (zone.pad_center_z_mm - span_mm).div_euclid(chunk_mm);
        let max_cz = (zone.pad_center_z_mm + span_mm).div_euclid(chunk_mm);

        for cz in min_cz..=max_cz {
            for cx in min_cx..=max_cx {
                chunks_scanned += 1;
                let raw = sample_unsuppressed_continent_pebbles_mm(continent_seed, cx, cz);
                raw_pebble_candidates.extend(raw);

                let live_chunk = generate_song_continent_chunk(continent_seed, cx, cz);
                for rk in &live_chunk.rocks {
                    let rx_mm = (rk.x_m * 1_000.0).round() as i32;
                    let rz_mm = (rk.z_m * 1_000.0).round() as i32;
                    if suppresses_continent_pebble(rx_mm, rz_mm) {
                        live_chunk_pebble_intrusions += 1;
                    }
                }
                for tr in &live_chunk.trees {
                    let tx_mm = (tr.x_m * 1_000.0).round() as i32;
                    let tz_mm = (tr.z_m * 1_000.0).round() as i32;
                    if suppresses_continent_pebble(tx_mm, tz_mm) {
                        live_chunk_tree_intrusions += 1;
                    }
                }
            }
        }
    }

    let pad_suppression = filter_continent_pebbles(&raw_pebble_candidates);
    let negative_controls = run_m102_negative_controls();

    let outer_regions_total = city_audits.len();
    let outer_regions_passed = city_audits.iter().filter(|a| a.passed).count();
    let total_rooms = city_audits.iter().map(|a| a.room_count).sum();
    let total_reachable_rooms = city_audits.iter().map(|a| a.reachable_room_count).sum();
    let total_doorways = city_audits.iter().map(|a| a.doorway_count).sum();
    let total_solid_props = city_audits.iter().map(|a| a.solid_prop_count).sum();
    let total_props = city_audits.iter().map(|a| a.total_prop_count).sum();
    let global_min_ceiling_mm = city_audits
        .iter()
        .map(|a| a.min_ceiling_mm)
        .min()
        .unwrap_or(0);
    let global_min_span_mm = city_audits.iter().map(|a| a.min_span_mm).min().unwrap_or(0);
    let global_min_doorway_width_mm = city_audits
        .iter()
        .map(|a| a.min_doorway_width_mm)
        .min()
        .unwrap_or(0);
    let global_min_prop_clearance_mm = city_audits
        .iter()
        .map(|a| a.min_prop_clearance_mm)
        .min()
        .unwrap_or(0);
    let global_min_wall_clearance_mm = city_audits
        .iter()
        .map(|a| a.min_wall_clearance_mm)
        .min()
        .unwrap_or(0);
    let total_narrow_doorways = city_audits.iter().map(|a| a.narrow_doorways).sum();
    let total_blocked_doorways = city_audits.iter().map(|a| a.blocked_doorways).sum();
    let total_wall_clips = city_audits.iter().map(|a| a.wall_clips).sum();
    let total_prop_overlaps = city_audits.iter().map(|a| a.prop_overlaps).sum();
    let total_prop_clearance_violations = city_audits
        .iter()
        .map(|a| a.prop_clearance_violations)
        .sum();

    let registry_aligned = EXPANSION_MACRO_DESCRIPTORS.len() == OUTER_MACRO_REGION_COUNT
        && interiors
            .iter()
            .zip(EXPANSION_MACRO_DESCRIPTORS.iter())
            .all(|(interior, desc)| {
                desc.world_region == Some(interior.region)
                    && desc.anchor_mm == (interior.anchor_x_mm, interior.anchor_z_mm)
                    && desc.base_elev_mm == interior.base_elev_mm
            });

    let annex_issues = audit_macro_civic_annex_clearances();
    let all_passed = registry_aligned
        && outer_regions_total == OUTER_MACRO_REGION_COUNT
        && outer_regions_passed == OUTER_MACRO_REGION_COUNT
        && total_reachable_rooms == total_rooms
        && pad_suppression.pre_suppression_intrusions > 0
        && pad_suppression.post_suppression_intrusions == 0
        && live_chunk_pebble_intrusions == 0
        && live_chunk_tree_intrusions == 0
        && negative_controls.all_passed
        && annex_issues.is_empty();

    let state_hash = compute_m102_state_hash(
        &interiors,
        &city_audits,
        &pad_suppression,
        live_chunk_pebble_intrusions,
        live_chunk_tree_intrusions,
        &negative_controls,
        continent_seed,
    );

    M102MacroInteriorsAuditReport {
        continent_seed,
        outer_regions_total,
        outer_regions_passed,
        total_rooms,
        total_reachable_rooms,
        total_doorways,
        total_solid_props,
        total_props,
        global_min_ceiling_mm,
        global_min_span_mm,
        global_min_doorway_width_mm,
        global_min_prop_clearance_mm,
        global_min_wall_clearance_mm,
        total_narrow_doorways,
        total_blocked_doorways,
        total_wall_clips,
        total_prop_overlaps,
        total_prop_clearance_violations,
        pad_exclusion_zone_count: MACRO_PAD_EXCLUSION_ZONES.len(),
        chunks_scanned,
        pad_suppression,
        live_chunk_pebble_intrusions,
        live_chunk_tree_intrusions,
        negative_controls,
        city_audits,
        all_passed,
        state_hash,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::continent_pcg::{SONG_HERO_STAMPS, StampKind};

    #[test]
    fn all_18_outer_macro_regions_match_world_region_id_descriptors_and_hero_stamps() {
        let outer_ids: Vec<WorldRegionId> = WorldRegionId::ALL
            .iter()
            .copied()
            .filter(|r| r.is_continent_macro())
            .collect();
        assert_eq!(outer_ids.len(), OUTER_MACRO_REGION_COUNT);
        assert_eq!(EXPANSION_MACRO_DESCRIPTORS.len(), OUTER_MACRO_REGION_COUNT);

        let macro_stamps: Vec<_> = SONG_HERO_STAMPS
            .iter()
            .filter(|s| s.kind == StampKind::MacroExpansionRegion)
            .collect();
        assert_eq!(macro_stamps.len(), OUTER_MACRO_REGION_COUNT);

        let interiors = build_all_macro_city_interiors();
        assert_eq!(interiors.len(), OUTER_MACRO_REGION_COUNT);

        for idx in 0..OUTER_MACRO_REGION_COUNT {
            let interior = &interiors[idx];
            let desc = &EXPANSION_MACRO_DESCRIPTORS[idx];
            let stamp = macro_stamps[idx];
            let zone = &MACRO_PAD_EXCLUSION_ZONES[idx];

            assert_eq!(interior.region, outer_ids[idx]);
            assert_eq!(desc.world_region, Some(interior.region));
            assert_eq!(interior.region_index, (14 + idx) as u8);
            assert_eq!((interior.anchor_x_mm, interior.anchor_z_mm), desc.anchor_mm);
            assert_eq!(interior.base_elev_mm, desc.base_elev_mm);
            assert_eq!(
                interior.anchor_x_mm,
                (stamp.center_x_m * 1_000.0).round() as i32
            );
            assert_eq!(
                interior.anchor_z_mm,
                (stamp.center_z_m * 1_000.0).round() as i32
            );
            assert_eq!(
                zone.plateau_radius_mm,
                (stamp.plateau_radius_m * 1_000.0).round() as i32
            );
            assert!(zone.building_min_x_mm <= interior.footprint_min_x_mm);
            assert!(zone.building_max_x_mm >= interior.footprint_max_x_mm);
            assert!(zone.building_min_z_mm <= interior.footprint_min_z_mm);
            assert!(zone.building_max_z_mm >= interior.footprint_max_z_mm);
        }
    }

    #[test]
    fn all_18_outer_macro_city_interiors_pass_strict_millimeter_archviz_audit() {
        let interiors = build_all_macro_city_interiors();
        assert_eq!(interiors.len(), OUTER_MACRO_REGION_COUNT);

        let mut total_rooms = 0usize;
        for interior in &interiors {
            let audit = audit_macro_city_interior(interior);
            assert!(
                audit.passed,
                "Outer macro city R{} {} failed audit: {:?}",
                audit.region_index, audit.building_name_en, audit.defects
            );
            assert!(audit.room_count >= MIN_CUTAWAY_ROOMS_PER_CITY);
            assert_eq!(audit.reachable_room_count, audit.room_count);
            assert!(audit.min_ceiling_mm >= MIN_CEILING_HEIGHT_MM);
            assert!(audit.min_span_mm >= MIN_ROOM_SPAN_MM);
            assert!(audit.min_doorway_width_mm >= MIN_DOORWAY_WIDTH_MM);
            assert!(audit.min_prop_clearance_mm >= MIN_PROP_CLEARANCE_MM);
            assert!(audit.min_wall_clearance_mm >= MIN_WALL_INNER_CLEARANCE_MM);
            assert_eq!(audit.narrow_doorways, 0);
            assert_eq!(audit.blocked_doorways, 0);
            assert_eq!(audit.wall_clips, 0);
            assert_eq!(audit.prop_overlaps, 0);
            assert_eq!(audit.prop_clearance_violations, 0);
            assert_eq!(audit.ungrounded_props, 0);
            assert_eq!(audit.room_overlaps, 0);
            assert_eq!(audit.pad_bound_violations, 0);
            total_rooms += audit.room_count;
        }
        assert!(
            total_rooms >= OUTER_MACRO_REGION_COUNT * 2,
            "Expected >= 36 cutaway rooms across 18 cities, got {total_rooms}"
        );
    }

    #[test]
    fn negative_control_a_narrow_doorway_and_wall_clipping_prop_must_fail_audit() {
        // (a1) Narrow doorway (`900 mm < 1_600 mm`) MUST fail audit.
        let mut narrow_city = build_macro_city_interior(WorldRegionId::JingdezhenKiln).unwrap();
        assert!(audit_macro_city_interior(&narrow_city).passed);
        narrow_city.doorways[1].width_mm = 900;
        let narrow_res = audit_macro_city_interior(&narrow_city);
        assert!(
            !narrow_res.passed,
            "Anti-tautology failure: 900 mm doorway MUST fail audit_macro_city_interior"
        );
        assert_eq!(narrow_res.narrow_doorways, 1);
        assert!(
            narrow_res
                .defects
                .iter()
                .any(|d| d.code == "NARROW_DOORWAY")
        );

        // (a2) Wall-clipping interior prop MUST fail audit.
        let mut clipped_city = build_macro_city_interior(WorldRegionId::DunhuangMogao).unwrap();
        assert!(audit_macro_city_interior(&clipped_city).passed);
        let wall_min_x = clipped_city.rooms[0].min_x_mm;
        let p = clipped_city
            .props
            .iter_mut()
            .find(|p| p.room_id == 0 && p.is_solid)
            .unwrap();
        p.x_mm = wall_min_x + 80;
        let clip_res = audit_macro_city_interior(&clipped_city);
        assert!(
            !clip_res.passed,
            "Anti-tautology failure: wall-clipping prop MUST fail audit_macro_city_interior"
        );
        assert!(clip_res.wall_clips >= 1);
        assert!(clip_res.defects.iter().any(|d| d.code == "WALL_CLIP"));
    }

    #[test]
    fn negative_control_b_injected_macro_pad_pebbles_detected_and_suppressed_to_zero() {
        let mut pebbles = Vec::new();
        for zone in &MACRO_PAD_EXCLUSION_ZONES {
            // Injected inside circular pad + inside cutaway building footprint
            pebbles.push(PebbleCandidateMm {
                x_mm: zone.pad_center_x_mm + 1_500,
                z_mm: zone.pad_center_z_mm - 1_500,
            });
            pebbles.push(PebbleCandidateMm {
                x_mm: (zone.building_min_x_mm + zone.building_max_x_mm) / 2,
                z_mm: (zone.building_min_z_mm + zone.building_max_z_mm) / 2,
            });
            // Valid wilderness rock well outside all macro pads
            pebbles.push(PebbleCandidateMm {
                x_mm: zone.pad_center_x_mm + 400_000,
                z_mm: zone.pad_center_z_mm + 400_000,
            });
        }

        let res = filter_continent_pebbles(&pebbles);
        assert_eq!(res.total_input, OUTER_MACRO_REGION_COUNT * 3);
        assert_eq!(
            res.pre_suppression_intrusions,
            OUTER_MACRO_REGION_COUNT * 2,
            "All 36 injected pad pebbles MUST be detected prior to suppression"
        );
        assert_eq!(res.suppressed_count, OUTER_MACRO_REGION_COUNT * 2);
        assert_eq!(res.retained_count, OUTER_MACRO_REGION_COUNT);
        assert_eq!(
            res.post_suppression_intrusions, 0,
            "Post-suppression pad intrusions MUST drop to exactly 0"
        );
        for (idx, &sup_cnt) in res.suppressed_per_region.iter().enumerate() {
            assert_eq!(
                sup_cnt,
                2,
                "Region index {} must suppress both injected pad pebbles",
                14 + idx
            );
        }
    }

    #[test]
    fn master_m102_audit_is_bit_exact_deterministic_and_zero_live_pad_pebble_intrusions() {
        let r1 = run_m102_macro_interiors_audit(42);
        let r2 = run_m102_macro_interiors_audit(42);
        assert!(r1.all_passed, "M102 master audit must pass all invariants");
        assert_eq!(r1.state_hash, r2.state_hash);
        assert_eq!(r1.outer_regions_passed, OUTER_MACRO_REGION_COUNT);
        assert!(
            r1.pad_suppression.pre_suppression_intrusions > 0,
            "Raw continent-PCG chunks over 18 macro pads must contain real pebbles before suppression"
        );
        assert_eq!(r1.pad_suppression.post_suppression_intrusions, 0);
        assert_eq!(r1.live_chunk_pebble_intrusions, 0);
        assert_eq!(r1.live_chunk_tree_intrusions, 0);
        assert!(r1.negative_controls.all_passed);
    }

    #[test]
    fn w7_w2_all_18_outer_macro_cities_have_disjoint_civic_annexes_clear_of_halls_pagodas_and_water()
     {
        let interiors = build_all_macro_city_interiors();
        let annexes = build_all_macro_civic_annexes();
        assert_eq!(
            annexes.len(),
            OUTER_MACRO_REGION_COUNT * 3,
            "all 18 outer macro cities must emit exactly 3 civic annexes (54 total)"
        );

        let aabb_gap = |a: (i32, i32, i32, i32), b: (i32, i32, i32, i32)| -> i32 {
            let gx = (a.0 - b.1).max(b.0 - a.1).max(0);
            let gz = (a.2 - b.3).max(b.2 - a.3).max(0);
            gx.max(gz)
        };

        for interior in &interiors {
            let city_annexes: Vec<&MacroCivicAnnex> = annexes
                .iter()
                .filter(|a| a.region == interior.region)
                .collect();
            assert_eq!(
                city_annexes.len(),
                3,
                "{:?} must have Sanitation, SupplyDepot, and LeisureStage annexes",
                interior.region
            );
            let hall_box = (
                interior.footprint_min_x_mm,
                interior.footprint_max_x_mm,
                interior.footprint_min_z_mm,
                interior.footprint_max_z_mm,
            );
            let zone = MACRO_PAD_EXCLUSION_ZONES
                .iter()
                .find(|z| z.region == interior.region)
                .expect("macro pad zone");
            let monument_box = (
                interior.anchor_x_mm - 9_000,
                interior.anchor_x_mm + 9_000,
                interior.anchor_z_mm - 9_000,
                interior.anchor_z_mm + 9_000,
            );

            for (i, a) in city_annexes.iter().enumerate() {
                assert!(
                    a.props.len() >= 4,
                    "{} must carry >= 4 curated civic props",
                    a.code
                );
                let ab = a.footprint_box_mm();

                // 1. Inside flat architectural plateau with rim margin
                for &(cx, cz) in &[(ab.0, ab.2), (ab.1, ab.2), (ab.0, ab.3), (ab.1, ab.3)] {
                    let dx = i64::from(cx - zone.pad_center_x_mm);
                    let dz = i64::from(cz - zone.pad_center_z_mm);
                    let dist = isqrt_u64((dx * dx + dz * dz) as u64) as i32;
                    assert!(
                        dist <= zone.plateau_radius_mm - 2_000,
                        "{} corner ({cx}, {cz}) exceeded plateau rim ({dist} > {})",
                        a.code,
                        zone.plateau_radius_mm - 2_000
                    );
                }

                // 2. >= 3.0 m disjoint from M102 cutaway flagship hall
                let hall_gap = aabb_gap(ab, hall_box);
                assert!(
                    hall_gap >= MACRO_CIVIC_ANNEX_CLEARANCE_MM,
                    "{} too close to M102 hall (gap={hall_gap} mm < 3000 mm)",
                    a.code
                );

                // 3. >= 3.0 m disjoint from centerpiece monument (and Wuchang Yellow Crane pagoda!)
                let mon_gap = aabb_gap(ab, monument_box);
                assert!(
                    mon_gap >= MACRO_CIVIC_ANNEX_CLEARANCE_MM,
                    "{} too close to centerpiece monument (gap={mon_gap} mm < 3000 mm)",
                    a.code
                );
                if interior.region == WorldRegionId::WuchangYellowCrane {
                    let pagoda_real = (-422_500, -400_500, 1_710_500, 1_732_500);
                    let pagoda_proxy = (-422_500, -400_500, 1_721_500, 1_743_500);
                    assert!(
                        aabb_gap(ab, pagoda_real) >= MACRO_CIVIC_ANNEX_CLEARANCE_MM
                            && aabb_gap(ab, pagoda_proxy) >= MACRO_CIVIC_ANNEX_CLEARANCE_MM,
                        "{} collided with Wuchang Yellow Crane Pagoda footprint",
                        a.code
                    );
                }

                // 4. >= 3.0 m disjoint from ALL macro-city water planes (and dry West Lake bank!)
                for &(wmin_x, wmax_x, wmin_z, wmax_z) in macro_city_water_boxes_mm() {
                    let wgap = aabb_gap(ab, (wmin_x, wmax_x, wmin_z, wmax_z));
                    assert!(
                        wgap >= MACRO_CIVIC_ANNEX_CLEARANCE_MM,
                        "{} too close to macro water plane (gap={wgap} mm < 3000 mm)",
                        a.code
                    );
                }
                if interior.region == WorldRegionId::LinanWestLake {
                    assert!(
                        crate::linan::support(a.center_x_mm, a.center_z_mm).is_some(),
                        "{} must stand on a dry West Lake bank",
                        a.code
                    );
                }

                // 5. >= 3.0 m disjoint from sibling annexes in the same city
                for b in &city_annexes[(i + 1)..] {
                    let sib_gap = aabb_gap(ab, b.footprint_box_mm());
                    assert!(
                        sib_gap >= MACRO_CIVIC_ANNEX_CLEARANCE_MM,
                        "{} and {} overlapped (gap={sib_gap} mm < 3000 mm)",
                        a.code,
                        b.code
                    );
                }

                // 6. Static `&'static str` annex label matches `annex.name_zh` byte-for-byte
                assert_eq!(
                    macro_civic_annex_label_zh(a.region, a.kind),
                    a.name_zh.as_str(),
                    "macro_civic_annex_label_zh must match annex.name_zh for {}",
                    a.code
                );
            }
        }

        // 7. Wave-8 (`ODY-S6`): All 54/54 annexes clear M106 outer boss arenas (`r + 4.0 m`)
        //    and secret crypt entrances/shortcuts (`>= 8.0 m`).
        let annex_issues = audit_macro_civic_annex_clearances();
        assert!(
            annex_issues.is_empty(),
            "Outer macro civic annex clearance audit failed ({} issues):\n{}",
            annex_issues.len(),
            annex_issues.join("\n")
        );
    }

    #[test]
    fn w12_macro_courtyard_bamboo_planter_beds_clear_doorways_annexes_and_water() {
        let interiors = build_all_macro_city_interiors();
        assert_eq!(interiors.len(), OUTER_MACRO_REGION_COUNT);
        assert!(
            build_courtyard_planter_beds_for_region(WorldRegionId::QingheTown).is_empty(),
            "Qinghe core hub should return empty macro planter list"
        );

        let aabb_gap = |a: (i32, i32, i32, i32), b: (i32, i32, i32, i32)| -> i32 {
            let gx = (a.0 - b.1).max(b.0 - a.1).max(0);
            let gz = (a.2 - b.3).max(b.2 - a.3).max(0);
            gx.max(gz)
        };

        for interior in &interiors {
            assert_eq!(
                interior.courtyard_planters.len(),
                2,
                "{:?}: expected 2 flanking stone courtyard bamboo planters",
                interior.region
            );
            assert_eq!(
                build_courtyard_planter_beds_for_region(interior.region),
                interior.courtyard_planters,
                "{:?}: helper must match MacroCityInterior::courtyard_planters deterministically",
                interior.region
            );

            let hall_box = (
                interior.footprint_min_x_mm,
                interior.footprint_max_x_mm,
                interior.footprint_min_z_mm,
                interior.footprint_max_z_mm,
            );
            let zone = MACRO_PAD_EXCLUSION_ZONES
                .iter()
                .find(|z| z.region == interior.region)
                .expect("macro pad zone");
            let annexes = build_macro_civic_annexes_for_region(interior.region);
            let entry = interior
                .doorways
                .iter()
                .find(|d| d.from_room_id.is_none())
                .expect("exterior doorway");

            for bed in &interior.courtyard_planters {
                assert_eq!(bed.flora_kind, PropKind::BambooClump);
                assert!(bed.curb_half_w_mm > bed.soil_half_w_mm && bed.soil_half_w_mm > 0);
                assert!(bed.curb_half_d_mm > bed.soil_half_d_mm && bed.soil_half_d_mm > 0);
                assert!(bed.curb_height_mm >= 250);

                let pb = bed.footprint_box_mm();
                let wall_gap = aabb_gap(pb, hall_box);
                assert!(
                    wall_gap >= 600,
                    "{:?} planter {} clipped hall wall (gap={wall_gap} mm)",
                    interior.region,
                    bed.planter_id
                );
                let door_box = (
                    entry.center_x_mm - entry.width_mm / 2,
                    entry.center_x_mm + entry.width_mm / 2,
                    entry.center_z_mm - 200,
                    entry.center_z_mm + 200,
                );
                let door_gap = aabb_gap(pb, door_box);
                assert!(
                    door_gap >= 1_400,
                    "{:?} planter {} too close to entrance doorway (gap={door_gap} mm)",
                    interior.region,
                    bed.planter_id
                );
                for &(kx, kz) in &[(pb.0, pb.2), (pb.1, pb.2), (pb.0, pb.3), (pb.1, pb.3)] {
                    let dx = i64::from(kx - zone.pad_center_x_mm);
                    let dz = i64::from(kz - zone.pad_center_z_mm);
                    let dist = isqrt_u64((dx * dx + dz * dz) as u64) as i32;
                    assert!(
                        dist <= zone.plateau_radius_mm - 2_000,
                        "{:?} planter corner exceeded plateau rim",
                        interior.region
                    );
                    if interior.region == WorldRegionId::LinanWestLake {
                        assert!(
                            crate::linan::support(kx, kz).is_some(),
                            "Lin'an planter corner ({kx},{kz}) must rest on dry bank"
                        );
                    }
                }
                for &(wx0, wx1, wz0, wz1) in macro_city_water_boxes_mm() {
                    let wgap = aabb_gap(pb, (wx0, wx1, wz0, wz1));
                    assert!(
                        wgap >= 1_000,
                        "{:?} planter {} too close to water plane (gap={wgap} mm)",
                        interior.region,
                        bed.planter_id
                    );
                }
                for annex in &annexes {
                    let agap = aabb_gap(pb, annex.footprint_box_mm());
                    assert!(
                        agap >= 1_500,
                        "{:?} planter {} collided with annex {} (gap={agap} mm)",
                        interior.region,
                        bed.planter_id,
                        annex.code
                    );
                }
            }

            // Wave-12 (`W12-B`): Verify outer macro `LeisureTeaStage` `StorytellerStage` faces
            // south (`+Z`) toward audience `TheaterBenchRow` benches (`yaw_u16 == 32_768`).
            let tea_stage = annexes
                .iter()
                .find(|a| a.kind == MacroAnnexKind::LeisureTeaStage)
                .expect("LeisureTeaStage annex");
            let stage_prop = tea_stage
                .props
                .iter()
                .find(|p| p.kind == PropKind::StorytellerStage)
                .expect("StorytellerStage prop");
            assert_eq!(
                stage_prop.yaw_u16, 32_768,
                "{:?} LeisureTeaStage StorytellerStage must face +Z audience benches (yaw_u16=32768)",
                interior.region
            );
        }
    }

    #[test]
    fn w20_clusters_all_18_outer_hubs_differentiate_by_tier_with_zero_sealed_props_and_overlaps() {
        let report = run_w20_tiered_clusters_audit();
        assert!(
            report.all_passed,
            "W20-6 outer macro tiered cluster audit failed ({} passed / {} total):\n{:#?}",
            report.cities_passed,
            report.cities_total,
            report
                .city_audits
                .iter()
                .filter(|c| !c.passed)
                .map(|c| (&c.region_name_en, &c.defects))
                .collect::<Vec<_>>()
        );
        assert_eq!(report.cities_total, OUTER_MACRO_REGION_COUNT);
        assert_eq!(report.cities_passed, OUTER_MACRO_REGION_COUNT);
        assert!(
            report.distinct_morphologies >= 6,
            "Expected >= 6 distinct spatial morphologies (must exceed legacy 3), got {}",
            report.distinct_morphologies
        );
        assert_eq!(report.total_sealed_props, 0);
        assert_eq!(report.total_overlaps, 0);
        assert!(
            report.min_floor_reachability_bps >= 9_500,
            "Minimum 20cm flood-fill reachability {} bps < 9500 bps (95%)",
            report.min_floor_reachability_bps
        );
        assert!(
            report.min_corridor_width_mm >= 1_000,
            "Minimum corridor width {} mm < 1000 mm",
            report.min_corridor_width_mm
        );
    }

    #[test]
    fn w20_clusters_metropolis_satellite_and_village_have_tier_authentic_storeys_and_segmented_housing()
     {
        let interiors = build_all_macro_city_interiors();
        let mut metro_count = 0usize;
        let mut sat_count = 0usize;
        let mut tier3_count = 0usize;

        for city in &interiors {
            let expected_tier = settlement_tier_for_region(city.region);
            assert_eq!(city.settlement_tier, expected_tier);

            // Every outer hub must contain a properly segmented residential dwelling (Parlor + Kitchen + Washroom + Bedroom <= 2 beds)
            let housing = city
                .cluster_compounds
                .iter()
                .find(|b| {
                    matches!(
                        b.kind,
                        ClusterBuildingKind::ResidentialWardCourtyard
                            | ClusterBuildingKind::TownhomeInnQuarters
                            | ClusterBuildingKind::CourtyardHomestead
                    )
                })
                .expect("every outer hub must contain a segmented residential compound");
            assert!(
                housing
                    .rooms
                    .iter()
                    .any(|r| r.role == CutawayRoomRole::ResidentialParlor)
            );
            assert!(
                housing
                    .rooms
                    .iter()
                    .any(|r| r.role == CutawayRoomRole::KitchenHearth)
            );
            assert!(
                housing
                    .rooms
                    .iter()
                    .any(|r| r.role == CutawayRoomRole::WashroomBath)
            );
            let bedrooms: Vec<&CutawayRoomSpec> = housing
                .rooms
                .iter()
                .filter(|r| r.role == CutawayRoomRole::PrivateBedroom)
                .collect();
            assert!(!bedrooms.is_empty());
            for br in bedrooms {
                let beds_in_room = housing
                    .props
                    .iter()
                    .filter(|p| p.room_id == br.room_id && p.kind == PropKind::InnBed)
                    .count();
                assert!(
                    (1..=2).contains(&beds_in_room),
                    "{:?} bedroom {} must hold 1..=2 beds, got {beds_in_room}",
                    city.region,
                    br.name_en
                );
            }

            // Every outer hub must have paved streets/plazas and a potable well + night lanterns
            assert!(!city.street_grid.is_empty());
            assert!(
                city.civic_utilities
                    .iter()
                    .any(|u| u.kind == PropKind::StoneWell)
            );
            assert!(
                city.civic_utilities
                    .iter()
                    .any(|u| matches!(u.kind, PropKind::StreetLantern | PropKind::StoneLantern))
            );

            match city.settlement_tier {
                SettlementTier::Metropolis => {
                    metro_count += 1;
                    assert_eq!(city.max_storeys, 2);
                    assert_eq!(city.upper_rooms.len(), 2);
                    assert!(!city.stairs.is_empty());
                    assert_eq!(city.cluster_compounds.len(), 3);
                    assert!(
                        city.cluster_compounds
                            .iter()
                            .any(|b| b.kind == ClusterBuildingKind::GuildHall)
                    );
                    assert!(
                        city.cluster_compounds
                            .iter()
                            .any(|b| b.kind == ClusterBuildingKind::ResidentialWardCourtyard
                                && b.storeys == 2)
                    );
                    assert!(
                        city.cluster_compounds
                            .iter()
                            .any(|b| b.kind == ClusterBuildingKind::CivicGatehouse)
                    );
                }
                SettlementTier::SatelliteTown => {
                    sat_count += 1;
                    assert_eq!(city.max_storeys, 2);
                    assert_eq!(city.upper_rooms.len(), 1);
                    assert!(!city.stairs.is_empty());
                    assert_eq!(city.cluster_compounds.len(), 3);
                    assert!(
                        city.cluster_compounds
                            .iter()
                            .any(|b| b.kind == ClusterBuildingKind::CommercialMarketHall)
                    );
                    assert!(
                        city.cluster_compounds
                            .iter()
                            .any(|b| b.kind == ClusterBuildingKind::ArtisanWorkshop)
                    );
                    assert!(
                        city.cluster_compounds
                            .iter()
                            .any(|b| b.kind == ClusterBuildingKind::TownhomeInnQuarters)
                    );
                }
                SettlementTier::MarketVillage
                | SettlementTier::ResourceHamlet
                | SettlementTier::WaystationPost => {
                    tier3_count += 1;
                    assert_eq!(city.max_storeys, 1);
                    assert!(city.upper_rooms.is_empty());
                    assert!(city.stairs.is_empty());
                    assert_eq!(city.cluster_compounds.len(), 2);
                    assert!(
                        city.cluster_compounds
                            .iter()
                            .any(|b| b.kind == ClusterBuildingKind::CourtyardHomestead)
                    );
                    assert!(
                        city.cluster_compounds
                            .iter()
                            .any(|b| b.kind == ClusterBuildingKind::PrimaryResourceFacility)
                    );
                }
            }
        }
        assert_eq!(metro_count, 5);
        assert_eq!(sat_count, 6);
        assert_eq!(tier3_count, 7);
    }

    #[test]
    fn w20_clusters_negative_control_sealed_prop_fails_20cm_floodfill_audit() {
        let mut city = build_macro_city_interior(WorldRegionId::LinanWestLake).unwrap();
        assert!(audit_macro_urban_cluster(&city).passed);

        // Seal a solid prop inside a narrow walled barricade ring in Room 0 so 20 cm flood-fill cannot reach it
        let room0 = &city.rooms[0];
        let trap_x = room0.min_x_mm + 900;
        let trap_z = room0.min_z_mm + 900;
        city.props.push(InteriorPropPlacement {
            prop_id: 901,
            room_id: 0,
            kind: PropKind::WineJar,
            label_en: "Trapped Corner Jar".to_owned(),
            label_zh: "死角酒坛".to_owned(),
            x_mm: trap_x,
            y_mm: room0.floor_y_mm,
            z_mm: trap_z,
            half_w_mm: 300,
            half_d_mm: 300,
            yaw_u16: 0,
            is_solid: true,
        });
        // Place thick solid blocking counters sealing off the NW corner completely
        city.props.push(InteriorPropPlacement {
            prop_id: 902,
            room_id: 0,
            kind: PropKind::ServingCounter,
            label_en: "Sealing Counter East".to_owned(),
            label_zh: "封堵柜台东".to_owned(),
            x_mm: room0.min_x_mm + 2_200,
            y_mm: room0.floor_y_mm,
            z_mm: room0.min_z_mm + 1_100,
            half_w_mm: 500,
            half_d_mm: 1_100,
            yaw_u16: 0,
            is_solid: true,
        });
        city.props.push(InteriorPropPlacement {
            prop_id: 903,
            room_id: 0,
            kind: PropKind::ServingCounter,
            label_en: "Sealing Counter South".to_owned(),
            label_zh: "封堵柜台南".to_owned(),
            x_mm: room0.min_x_mm + 1_100,
            y_mm: room0.floor_y_mm,
            z_mm: room0.min_z_mm + 2_200,
            half_w_mm: 1_100,
            half_d_mm: 500,
            yaw_u16: 0,
            is_solid: true,
        });

        let bad = audit_macro_urban_cluster(&city);
        assert!(
            !bad.passed && bad.sealed_props >= 1,
            "Anti-tautology failure: sealed corner prop MUST be caught by 20 cm flood-fill (got sealed={})",
            bad.sealed_props
        );
    }
}

// =============================================================================
// 6. Wave-7 (`W2`): Exterior Civic Annexes (`净房井台`, `官仓货栈`, `茶歇戏坪`)
//    Across All 18 Outer Macro Cities (`R14–R31`)
// =============================================================================

/// Minimum AABB separation (`3.0 m`) between any outer macro-city civic annex and M102 halls,
/// centerpiece pagodas, water planes, or sibling annexes.
pub const MACRO_CIVIC_ANNEX_CLEARANCE_MM: i32 = 3_000;
/// Minimum extra margin (`4.0 m`) beyond an M106 outer boss's `arena_clearance_radius_mm`.
pub const MACRO_ANNEX_BOSS_CLEARANCE_MM: i32 = 4_000;
/// Minimum clearance (`8.0 m`) from an M106 secret crypt entrance or exit shortcut.
pub const MACRO_ANNEX_CRYPT_CLEARANCE_MM: i32 = 8_000;

/// Functional archetype of an exterior Northern Song civic annex on an outer macro-city pad.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum MacroAnnexKind {
    /// Privacy-screened public latrine stalls + wash-well + nightsoil yoke (`净房井台`).
    SanitationWellPavilion = 0,
    /// Grain/commodity granary & carrier cargo depot (`官仓货栈`).
    SupplyGranaryDepot = 1,
    /// Open-air storyteller stage, opera benches & tea kettle corner (`茶歇戏坪`).
    LeisureTeaStage = 2,
}

impl MacroAnnexKind {
    pub const fn code_suffix(self) -> &'static str {
        match self {
            Self::SanitationWellPavilion => "sanitation_well",
            Self::SupplyGranaryDepot => "supply_granary",
            Self::LeisureTeaStage => "leisure_stage",
        }
    }

    pub const fn label_zh(self) -> &'static str {
        match self {
            Self::SanitationWellPavilion => "净房井台",
            Self::SupplyGranaryDepot => "官仓货栈",
            Self::LeisureTeaStage => "茶歇戏坪",
        }
    }

    pub const fn half_extents_mm(self) -> (i32, i32) {
        match self {
            Self::SanitationWellPavilion => (3_000, 2_600),
            Self::SupplyGranaryDepot => (3_200, 2_600),
            Self::LeisureTeaStage => (3_200, 2_600),
        }
    }
}

/// Deterministic exterior fixture inside a `MacroCivicAnnex`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct MacroAnnexProp {
    pub kind: PropKind,
    pub label_zh: &'static str,
    pub x_mm: i32,
    pub y_mm: i32,
    pub z_mm: i32,
    pub yaw_u16: u16,
    pub is_solid: bool,
}

/// Pad-verified exterior Northern Song civic annex spawned on each of the 18 outer macro cities.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct MacroCivicAnnex {
    pub region: WorldRegionId,
    pub region_index: u8,
    pub kind: MacroAnnexKind,
    pub code: String,
    pub name_zh: String,
    pub center_x_mm: i32,
    pub center_z_mm: i32,
    pub base_elev_mm: i32,
    pub half_w_mm: i32,
    pub half_d_mm: i32,
    pub entry_x_mm: i32,
    pub entry_z_mm: i32,
    pub props: Vec<MacroAnnexProp>,
}

impl MacroCivicAnnex {
    #[inline]
    pub const fn footprint_box_mm(&self) -> (i32, i32, i32, i32) {
        (
            self.center_x_mm - self.half_w_mm,
            self.center_x_mm + self.half_w_mm,
            self.center_z_mm - self.half_d_mm,
            self.center_z_mm + self.half_d_mm,
        )
    }
}

/// Shared SSOT of local harbor/river/canal/lake water-plane AABBs across outer macro pads (`mm`).
pub const fn macro_city_water_boxes_mm() -> &'static [(i32, i32, i32, i32)] {
    &[
        // R14 Lin'an West Lake `linan::WATER`
        (
            crate::linan::WATER.left,
            crate::linan::WATER.right,
            crate::linan::WATER.north,
            crate::linan::WATER.south,
        ),
        // R15 Chengdu Jinjiang River
        (-3_298_000, -3_102_000, 1_671_000, 1_699_000),
        // R16 Dunhuang Crescent Oasis
        (-4_791_000, -4_765_000, -2_106_000, -2_086_000),
        // R17 Luoyang Yi River
        (-1_486_000, -1_414_000, -1_606_000, -1_594_000),
        // R18 Yangzhou Grand Canal
        (2_089_000, 2_111_000, 609_000, 691_000),
        // R20 Guangzhou Pearl River Harbor
        (1_559_000, 1_641_000, 4_602_000, 4_648_000),
        // R24 Baidi Three Gorges Yangtze
        (-1_930_000, -1_770_000, 2_659_000, 2_729_000),
        // R25 Jingdezhen Chang River
        (3_522_000, 3_678_000, 2_422_000, 2_480_000),
        // R26 Wuchang Yangtze-Han Confluence
        (-482_000, -318_000, 1_765_000, 1_832_000),
        // R28 Bianhe Canal Lock
        (1_369_000, 1_531_000, -1_669_000, -1_609_000),
        // R29 Cangzhou Yuhe Canal
        (1_469_000, 1_631_000, -3_820_000, -3_760_000),
    ]
}

/// Verified per-city dry-plaza offsets `(dx_mm, dz_mm)` from `(anchor_x_mm, anchor_z_mm)` for
/// `[SanitationWellPavilion, SupplyGranaryDepot, LeisureTeaStage]`, keeping `>= 3.0 m` clearance
/// from all M102 halls, centerpiece pagodas (including Wuchang `(-411.5, 1721.5)`), and water planes.
const fn macro_annex_offsets_mm(region: WorldRegionId) -> [(i32, i32); 3] {
    match region {
        // R14 Lin'an: Dry North Bank (z <= -40m) & South Bank (z >= +22m), clearing `linan::WATER` & M102 (+18, +16)
        WorldRegionId::LinanWestLake => [(-36_000, -56_000), (36_000, -56_000), (-36_000, 50_000)],
        // R15 Chengdu: River south (z in +21..+49m), M102 NW (-16, -14) -> North/East dry terrace
        WorldRegionId::ChengduBrocade => [(36_000, -30_000), (48_000, -10_000), (-44_000, -26_000)],
        // R16 Dunhuang: Oasis (+9..+35, -6..+14), M102 SW (-18, +14) -> NW/NE/SE dry plaza
        WorldRegionId::DunhuangMogao => [(42_000, -30_000), (-42_000, -28_000), (42_000, 32_000)],
        // R17 Luoyang: Yi River (-36..+36, -6..+6), M102 SW (-14, +20) -> NE/NW/SE dry banks
        WorldRegionId::LuoyangLongmen => [(40_000, -28_000), (-40_000, -28_000), (40_000, 28_000)],
        // R18 Yangzhou: Canal (-11..+11, -41..+41), M102 SE (+20, +14) -> West bank & NE bank
        WorldRegionId::YangzhouCanal => [(-36_000, -28_000), (-36_000, 28_000), (40_000, -28_000)],
        // R19 Yanyun: Dry frontier garrison, M102 SE (+16, +16)
        WorldRegionId::YanyunPass => [(-38_000, -28_000), (38_000, -28_000), (-38_000, 28_000)],
        // R20 Guangzhou: Pearl Harbor south (+2..+48m), M102 NE (+16, -18) -> North/NW/NE terrace
        WorldRegionId::GuangzhouFanfang => [(-38_000, -32_000), (42_000, -32_000), (0, -48_000)],
        // R21 Taishan: Dry summit plaza, M102 SW (-16, +16)
        WorldRegionId::TaishanAscent => [(38_000, -28_000), (-38_000, -28_000), (38_000, 28_000)],
        // R22 Hengshan: Dry academy terrace, M102 NE (+16, -16), Boss SW (-30, +28 r=14m), Crypt SE (+36, +34)
        WorldRegionId::HengshanYuelu => [(-38_000, -28_000), (-8_000, -48_000), (46_000, -2_000)],
        // R23 Jianmen: Dry mountain pass, M102 SW (-16, +16), Boss NE (+32, -28 r=14.5m), Crypt NW (-38, -34)
        WorldRegionId::JianmenPass => [(12_000, 48_000), (-48_000, -2_000), (38_000, 28_000)],
        // R24 Baidi: Yangtze south (+9..+79m), M102 NE (+16, -16) -> North bluff
        WorldRegionId::BaidiThreeGorges => [(-40_000, -32_000), (42_000, -32_000), (0, -48_000)],
        // R25 Jingdezhen: Chang River south (+22..+80m), M102 NE (+18, -14) -> North & NW kiln terrace
        WorldRegionId::JingdezhenKiln => [(-40_000, -32_000), (44_000, -32_000), (-40_000, -8_000)],
        // R26 Wuchang: Yangtze south (+15..+82m), M102 NW (-16, -14), Pagoda (-11.5, -28.5/-17.5)
        // -> East dry promenade & Far-West dry terrace (zero overlap with pagoda, M102 hall, or Yangtze!)
        WorldRegionId::WuchangYellowCrane => {
            [(34_000, -24_000), (34_000, -4_000), (-46_000, -24_000)]
        }
        // R27 Lushan: Dry mountain academy, M102 NW (-16, -14), Boss SE (+30, +30 r=13m), Crypt SW (-34, +38)
        WorldRegionId::LushanWhiteDeer => [(38_000, -28_000), (10_000, -48_000), (-48_000, 6_000)],
        // R28 Bianhe: Canal north (-69..-9m), M102 SW (-16, +14) -> South bank
        WorldRegionId::BianheCanalLock => [(36_000, 26_000), (-42_000, 26_000), (10_000, 46_000)],
        // R29 Cangzhou: Canal north (-70..-10m), M102 SE (+16, +14) -> South bank
        WorldRegionId::CangzhouSaltGranary => {
            [(-38_000, 26_000), (42_000, 26_000), (-10_000, 46_000)]
        }
        // R30 Luzhou: Dry tea-horse post, M102 NW (-16, -14), Boss SE (+30, +30 r=12.8m), Crypt SW (-36, +34)
        WorldRegionId::LuzhouTeaPost => [(38_000, -28_000), (10_000, -48_000), (-48_000, 4_000)],
        // R31 Zigong: Dry brine-well terrace, M102 SE (+16, +14), Boss SW (-34, +30 r=15.5m), Crypt SE (+36, +36)
        WorldRegionId::ZigongSaltWell => [(-38_000, -28_000), (38_000, -28_000), (0, -48_000)],
        _ => [(36_000, -28_000), (-36_000, -28_000), (36_000, 28_000)],
    }
}

fn build_annex_props(kind: MacroAnnexKind, cx: i32, cz: i32, y_mm: i32) -> Vec<MacroAnnexProp> {
    match kind {
        MacroAnnexKind::SanitationWellPavilion => vec![
            MacroAnnexProp {
                kind: PropKind::InkScreen,
                label_zh: "砖砌影壁屏",
                x_mm: cx,
                y_mm,
                z_mm: cz + 1_350,
                yaw_u16: 0,
                is_solid: true,
            },
            MacroAnnexProp {
                kind: PropKind::TimberLatrineStall,
                label_zh: "木格净房甲",
                x_mm: cx - 1_250,
                y_mm,
                z_mm: cz - 1_050,
                yaw_u16: 0,
                is_solid: true,
            },
            MacroAnnexProp {
                kind: PropKind::TimberLatrineStall,
                label_zh: "木格净房乙",
                x_mm: cx + 1_250,
                y_mm,
                z_mm: cz - 1_050,
                yaw_u16: 0,
                is_solid: true,
            },
            MacroAnnexProp {
                kind: PropKind::StoneWell,
                label_zh: "青石净手井台",
                x_mm: cx - 1_850,
                y_mm,
                z_mm: cz + 1_550,
                yaw_u16: 0,
                is_solid: true,
            },
            MacroAnnexProp {
                kind: PropKind::WashBasinStand,
                label_zh: "铜盆净手架",
                x_mm: cx + 1_750,
                y_mm,
                z_mm: cz + 1_550,
                yaw_u16: 0,
                is_solid: true,
            },
            MacroAnnexProp {
                kind: PropKind::NightsoilWaterYoke,
                label_zh: "倾脚挑水担",
                x_mm: cx + 2_250,
                y_mm,
                z_mm: cz - 150,
                yaw_u16: 16_384,
                is_solid: true,
            },
        ],
        MacroAnnexKind::SupplyGranaryDepot => vec![
            MacroAnnexProp {
                kind: PropKind::GranarySackStack,
                label_zh: "官仓粮袋垛甲",
                x_mm: cx - 1_650,
                y_mm,
                z_mm: cz - 1_050,
                yaw_u16: 0,
                is_solid: true,
            },
            MacroAnnexProp {
                kind: PropKind::GranarySackStack,
                label_zh: "官仓粮袋垛乙",
                x_mm: cx + 1_650,
                y_mm,
                z_mm: cz - 1_050,
                yaw_u16: 0,
                is_solid: true,
            },
            MacroAnnexProp {
                kind: PropKind::ServingCounter,
                label_zh: "货栈司算柜台",
                x_mm: cx,
                y_mm,
                z_mm: cz - 1_250,
                yaw_u16: 0,
                is_solid: true,
            },
            MacroAnnexProp {
                kind: PropKind::TimberCrate,
                label_zh: "漕运商货木箱",
                x_mm: cx - 1_750,
                y_mm,
                z_mm: cz + 1_150,
                yaw_u16: 0,
                is_solid: true,
            },
            MacroAnnexProp {
                kind: PropKind::CargoBale,
                label_zh: "茶丝货捆",
                x_mm: cx + 1_750,
                y_mm,
                z_mm: cz + 1_150,
                yaw_u16: 16_384,
                is_solid: true,
            },
        ],
        MacroAnnexKind::LeisureTeaStage => vec![
            MacroAnnexProp {
                kind: PropKind::StorytellerStage,
                label_zh: "说书戏台",
                x_mm: cx,
                y_mm,
                z_mm: cz - 1_200,
                // Wave-12 (`W12-B`): `storyteller_stage.glb` local `-Z` is audience front; rotate
                // 180 deg (`32_768`) so front steps & plaque face `+Z` benches at `cz + 1_300`.
                yaw_u16: 32_768,
                is_solid: true,
            },
            MacroAnnexProp {
                kind: PropKind::TheaterBenchRow,
                label_zh: "看戏长凳甲",
                x_mm: cx - 1_450,
                y_mm,
                z_mm: cz + 1_300,
                yaw_u16: 0,
                is_solid: true,
            },
            MacroAnnexProp {
                kind: PropKind::TheaterBenchRow,
                label_zh: "看戏长凳乙",
                x_mm: cx + 1_450,
                y_mm,
                z_mm: cz + 1_300,
                yaw_u16: 0,
                is_solid: true,
            },
            MacroAnnexProp {
                kind: PropKind::TeaKettleStove,
                label_zh: "茶歇铜壶炉",
                x_mm: cx - 2_350,
                y_mm,
                z_mm: cz - 100,
                yaw_u16: 0,
                is_solid: true,
            },
            MacroAnnexProp {
                kind: PropKind::StoneLantern,
                label_zh: "戏坪石灯",
                x_mm: cx + 2_350,
                y_mm,
                z_mm: cz - 100,
                yaw_u16: 0,
                is_solid: true,
            },
        ],
    }
}

/// Builds the 3 deterministic exterior civic annexes (`净房井台`, `官仓货栈`, `茶歇戏坪`)
/// for one outer macro city (`R14–R31`). Returns empty `Vec` for core hub regions (`R01–R13`).
pub fn build_macro_civic_annexes_for_region(region: WorldRegionId) -> Vec<MacroCivicAnnex> {
    let Some(seed) = OUTER_MACRO_CITY_SEEDS.iter().find(|s| s.region == region) else {
        return Vec::new();
    };
    let offsets = macro_annex_offsets_mm(region);
    let kinds = [
        MacroAnnexKind::SanitationWellPavilion,
        MacroAnnexKind::SupplyGranaryDepot,
        MacroAnnexKind::LeisureTeaStage,
    ];
    let mut out = Vec::with_capacity(3);
    for (idx, kind) in kinds.into_iter().enumerate() {
        let (dx, dz) = offsets[idx];
        let cx = seed.anchor_x_mm + dx;
        let cz = seed.anchor_z_mm + dz;
        let (half_w_mm, half_d_mm) = kind.half_extents_mm();
        let code = format!("annex.{}.{}", seed.region_code, kind.code_suffix());
        let name_zh = format!("{} · {}", seed.region_name_zh, kind.label_zh());
        out.push(MacroCivicAnnex {
            region: seed.region,
            region_index: seed.region_index,
            kind,
            code,
            name_zh,
            center_x_mm: cx,
            center_z_mm: cz,
            base_elev_mm: seed.base_elev_mm,
            half_w_mm,
            half_d_mm,
            entry_x_mm: cx,
            entry_z_mm: cz + half_d_mm + 900,
            props: build_annex_props(kind, cx, cz, seed.base_elev_mm),
        });
    }
    out
}

/// Builds all `54` deterministic exterior civic annexes (`3` per city × `18` outer macro cities).
pub fn build_all_macro_civic_annexes() -> Vec<MacroCivicAnnex> {
    let mut out = Vec::with_capacity(OUTER_MACRO_REGION_COUNT * 3);
    for seed in &OUTER_MACRO_CITY_SEEDS {
        out.extend(build_macro_civic_annexes_for_region(seed.region));
    }
    out
}

/// Static zero-allocation label (`&'static str`) matching `MacroCivicAnnex::name_zh` byte-for-byte
/// across all `54/54` outer macro-city annexes for `SettlementScene::room_label_at_floor`.
pub const fn macro_civic_annex_label_zh(
    region: WorldRegionId,
    kind: MacroAnnexKind,
) -> &'static str {
    use MacroAnnexKind as K;
    use WorldRegionId as R;
    match (region, kind) {
        (R::LinanWestLake, K::SanitationWellPavilion) => "临安西湖 · 苏堤烟柳 · 净房井台",
        (R::LinanWestLake, K::SupplyGranaryDepot) => "临安西湖 · 苏堤烟柳 · 官仓货栈",
        (R::LinanWestLake, K::LeisureTeaStage) => "临安西湖 · 苏堤烟柳 · 茶歇戏坪",
        (R::ChengduBrocade, K::SanitationWellPavilion) => "成都锦官 · 望江竹市 · 净房井台",
        (R::ChengduBrocade, K::SupplyGranaryDepot) => "成都锦官 · 望江竹市 · 官仓货栈",
        (R::ChengduBrocade, K::LeisureTeaStage) => "成都锦官 · 望江竹市 · 茶歇戏坪",
        (R::DunhuangMogao, K::SanitationWellPavilion) => "河西敦煌 · 鸣沙石窟 · 净房井台",
        (R::DunhuangMogao, K::SupplyGranaryDepot) => "河西敦煌 · 鸣沙石窟 · 官仓货栈",
        (R::DunhuangMogao, K::LeisureTeaStage) => "河西敦煌 · 鸣沙石窟 · 茶歇戏坪",
        (R::LuoyangLongmen, K::SanitationWellPavilion) => "洛阳龙门 · 伊水石窟 · 净房井台",
        (R::LuoyangLongmen, K::SupplyGranaryDepot) => "洛阳龙门 · 伊水石窟 · 官仓货栈",
        (R::LuoyangLongmen, K::LeisureTeaStage) => "洛阳龙门 · 伊水石窟 · 茶歇戏坪",
        (R::YangzhouCanal, K::SanitationWellPavilion) => "扬州二十四桥 · 漕运盐坊 · 净房井台",
        (R::YangzhouCanal, K::SupplyGranaryDepot) => "扬州二十四桥 · 漕运盐坊 · 官仓货栈",
        (R::YangzhouCanal, K::LeisureTeaStage) => "扬州二十四桥 · 漕运盐坊 · 茶歇戏坪",
        (R::YanyunPass, K::SanitationWellPavilion) => "燕云雄关 · 居庸烽燧 · 净房井台",
        (R::YanyunPass, K::SupplyGranaryDepot) => "燕云雄关 · 居庸烽燧 · 官仓货栈",
        (R::YanyunPass, K::LeisureTeaStage) => "燕云雄关 · 居庸烽燧 · 茶歇戏坪",
        (R::GuangzhouFanfang, K::SanitationWellPavilion) => "广州番坊 · 南海波斯市 · 净房井台",
        (R::GuangzhouFanfang, K::SupplyGranaryDepot) => "广州番坊 · 南海波斯市 · 官仓货栈",
        (R::GuangzhouFanfang, K::LeisureTeaStage) => "广州番坊 · 南海波斯市 · 茶歇戏坪",
        (R::TaishanAscent, K::SanitationWellPavilion) => "东岳泰山 · 十八盘南天门 · 净房井台",
        (R::TaishanAscent, K::SupplyGranaryDepot) => "东岳泰山 · 十八盘南天门 · 官仓货栈",
        (R::TaishanAscent, K::LeisureTeaStage) => "东岳泰山 · 十八盘南天门 · 茶歇戏坪",
        (R::HengshanYuelu, K::SanitationWellPavilion) => "南岳衡山 · 岳麓书院 · 净房井台",
        (R::HengshanYuelu, K::SupplyGranaryDepot) => "南岳衡山 · 岳麓书院 · 官仓货栈",
        (R::HengshanYuelu, K::LeisureTeaStage) => "南岳衡山 · 岳麓书院 · 茶歇戏坪",
        (R::JianmenPass, K::SanitationWellPavilion) => "剑门雄关 · 蜀道天梯 · 净房井台",
        (R::JianmenPass, K::SupplyGranaryDepot) => "剑门雄关 · 蜀道天梯 · 官仓货栈",
        (R::JianmenPass, K::LeisureTeaStage) => "剑门雄关 · 蜀道天梯 · 茶歇戏坪",
        (R::BaidiThreeGorges, K::SanitationWellPavilion) => "白帝孤城 · 瞿塘夔门 · 净房井台",
        (R::BaidiThreeGorges, K::SupplyGranaryDepot) => "白帝孤城 · 瞿塘夔门 · 官仓货栈",
        (R::BaidiThreeGorges, K::LeisureTeaStage) => "白帝孤城 · 瞿塘夔门 · 茶歇戏坪",
        (R::JingdezhenKiln, K::SanitationWellPavilion) => "景德镇御窑 · 青白瓷坊 · 净房井台",
        (R::JingdezhenKiln, K::SupplyGranaryDepot) => "景德镇御窑 · 青白瓷坊 · 官仓货栈",
        (R::JingdezhenKiln, K::LeisureTeaStage) => "景德镇御窑 · 青白瓷坊 · 茶歇戏坪",
        (R::WuchangYellowCrane, K::SanitationWellPavilion) => "武昌黄鹤楼 · 江汉诗渡 · 净房井台",
        (R::WuchangYellowCrane, K::SupplyGranaryDepot) => "武昌黄鹤楼 · 江汉诗渡 · 官仓货栈",
        (R::WuchangYellowCrane, K::LeisureTeaStage) => "武昌黄鹤楼 · 江汉诗渡 · 茶歇戏坪",
        (R::LushanWhiteDeer, K::SanitationWellPavilion) => "庐山白鹿洞 · 书院溪桥 · 净房井台",
        (R::LushanWhiteDeer, K::SupplyGranaryDepot) => "庐山白鹿洞 · 书院溪桥 · 官仓货栈",
        (R::LushanWhiteDeer, K::LeisureTeaStage) => "庐山白鹿洞 · 书院溪桥 · 茶歇戏坪",
        (R::BianheCanalLock, K::SanitationWellPavilion) => "汴河运河大闸 · 漕运水关 · 净房井台",
        (R::BianheCanalLock, K::SupplyGranaryDepot) => "汴河运河大闸 · 漕运水关 · 官仓货栈",
        (R::BianheCanalLock, K::LeisureTeaStage) => "汴河运河大闸 · 漕运水关 · 茶歇戏坪",
        (R::CangzhouSaltGranary, K::SanitationWellPavilion) => "沧州御河盐仓 · 铁狮官署 · 净房井台",
        (R::CangzhouSaltGranary, K::SupplyGranaryDepot) => "沧州御河盐仓 · 铁狮官署 · 官仓货栈",
        (R::CangzhouSaltGranary, K::LeisureTeaStage) => "沧州御河盐仓 · 铁狮官署 · 茶歇戏坪",
        (R::LuzhouTeaPost, K::SanitationWellPavilion) => "庐州茶马驿城 · 徽商官道 · 净房井台",
        (R::LuzhouTeaPost, K::SupplyGranaryDepot) => "庐州茶马驿城 · 徽商官道 · 官仓货栈",
        (R::LuzhouTeaPost, K::LeisureTeaStage) => "庐州茶马驿城 · 徽商官道 · 茶歇戏坪",
        (R::ZigongSaltWell, K::SanitationWellPavilion) => "自贡卓筒盐井 · 蜀南竹涧 · 净房井台",
        (R::ZigongSaltWell, K::SupplyGranaryDepot) => "自贡卓筒盐井 · 蜀南竹涧 · 官仓货栈",
        (R::ZigongSaltWell, K::LeisureTeaStage) => "自贡卓筒盐井 · 蜀南竹涧 · 茶歇戏坪",
        (_, K::SanitationWellPavilion) => "净房井台",
        (_, K::SupplyGranaryDepot) => "官仓货栈",
        (_, K::LeisureTeaStage) => "茶歇戏坪",
    }
}

/// Wave-8 (`ODY-S6`): Audits all `54/54` outer macro-city civic annexes for strict clearance from
/// plateau rims, M102 flagship halls, centerpiece monuments/pagodas, water planes, sibling annexes,
/// M106 outer boss arenas (`arena_clearance_radius_mm + 4.0 m`), and M106 secret crypt entrances
/// and exit shortcuts (`>= 8.0 m`). Returns empty `Vec` iff every invariant passes.
pub fn audit_macro_civic_annex_clearances() -> Vec<String> {
    let interiors = build_all_macro_city_interiors();
    let annexes = build_all_macro_civic_annexes();
    let mut issues = Vec::new();

    let aabb_gap = |a: (i32, i32, i32, i32), b: (i32, i32, i32, i32)| -> i32 {
        let gx = (a.0 - b.1).max(b.0 - a.1).max(0);
        let gz = (a.2 - b.3).max(b.2 - a.3).max(0);
        gx.max(gz)
    };

    for interior in &interiors {
        let city_annexes: Vec<&MacroCivicAnnex> = annexes
            .iter()
            .filter(|a| a.region == interior.region)
            .collect();
        if city_annexes.len() != 3 {
            issues.push(format!(
                "{:?}: expected 3 civic annexes, got {}",
                interior.region,
                city_annexes.len()
            ));
        }
        let hall_box = (
            interior.footprint_min_x_mm,
            interior.footprint_max_x_mm,
            interior.footprint_min_z_mm,
            interior.footprint_max_z_mm,
        );
        let monument_box = (
            interior.anchor_x_mm - 9_000,
            interior.anchor_x_mm + 9_000,
            interior.anchor_z_mm - 9_000,
            interior.anchor_z_mm + 9_000,
        );
        let zone = MACRO_PAD_EXCLUSION_ZONES
            .iter()
            .find(|z| z.region == interior.region);
        let boss = crate::outer_bosses_crypts::outer_boss_spec_for_region(interior.region);
        let crypt = crate::outer_bosses_crypts::secret_crypt_entrance_for_region(interior.region);

        for (i, a) in city_annexes.iter().enumerate() {
            let ab = a.footprint_box_mm();
            if let Some(z) = zone {
                for &(cx, cz) in &[(ab.0, ab.2), (ab.1, ab.2), (ab.0, ab.3), (ab.1, ab.3)] {
                    let dx = i64::from(cx - z.pad_center_x_mm);
                    let dz = i64::from(cz - z.pad_center_z_mm);
                    let dist = isqrt_u64((dx * dx + dz * dz) as u64) as i32;
                    if dist > z.plateau_radius_mm - 2_000 {
                        issues.push(format!(
                            "{} corner ({cx},{cz}) exceeded plateau rim ({dist} > {})",
                            a.code,
                            z.plateau_radius_mm - 2_000
                        ));
                    }
                }
            }
            if aabb_gap(ab, hall_box) < MACRO_CIVIC_ANNEX_CLEARANCE_MM {
                issues.push(format!("{} too close to M102 hall", a.code));
            }
            if aabb_gap(ab, monument_box) < MACRO_CIVIC_ANNEX_CLEARANCE_MM {
                issues.push(format!("{} too close to centerpiece monument", a.code));
            }
            for &(wx0, wx1, wz0, wz1) in macro_city_water_boxes_mm() {
                if aabb_gap(ab, (wx0, wx1, wz0, wz1)) < MACRO_CIVIC_ANNEX_CLEARANCE_MM {
                    issues.push(format!("{} too close to macro water plane", a.code));
                }
            }
            for b in &city_annexes[(i + 1)..] {
                if aabb_gap(ab, b.footprint_box_mm()) < MACRO_CIVIC_ANNEX_CLEARANCE_MM {
                    issues.push(format!("{} overlapped sibling annex {}", a.code, b.code));
                }
            }
            if let Some(ref bs) = boss {
                let edge_dist = crate::outer_bosses_crypts::point_to_aabb_dist_mm(
                    bs.arena_center_x_mm,
                    bs.arena_center_z_mm,
                    ab.0,
                    ab.1,
                    ab.2,
                    ab.3,
                );
                let min_req = bs.arena_clearance_radius_mm + MACRO_ANNEX_BOSS_CLEARANCE_MM;
                if edge_dist < min_req {
                    issues.push(format!(
                        "{} intrudes on {:?} boss arena (edge_dist={edge_dist} mm < {min_req} mm)",
                        a.code, interior.region
                    ));
                }
            }
            if let Some(ref cr) = crypt {
                let ent_dist = crate::outer_bosses_crypts::point_to_aabb_dist_mm(
                    cr.entrance_x_mm,
                    cr.entrance_z_mm,
                    ab.0,
                    ab.1,
                    ab.2,
                    ab.3,
                );
                if ent_dist < MACRO_ANNEX_CRYPT_CLEARANCE_MM {
                    issues.push(format!(
                        "{} too close to {:?} crypt entrance (edge_dist={ent_dist} mm < {} mm)",
                        a.code, interior.region, MACRO_ANNEX_CRYPT_CLEARANCE_MM
                    ));
                }
                let exit_dist = crate::outer_bosses_crypts::point_to_aabb_dist_mm(
                    cr.exit_shortcut_x_mm,
                    cr.exit_shortcut_z_mm,
                    ab.0,
                    ab.1,
                    ab.2,
                    ab.3,
                );
                if exit_dist < MACRO_ANNEX_CRYPT_CLEARANCE_MM {
                    issues.push(format!(
                        "{} too close to {:?} crypt exit shortcut (edge_dist={exit_dist} mm < {} mm)",
                        a.code, interior.region, MACRO_ANNEX_CRYPT_CLEARANCE_MM
                    ));
                }
            }
        }
    }

    issues
}

// =============================================================================
// 7. W20-6: Multi-Storey Flagship 2F, Tiered Urban Cluster Compounds, Street Grid,
//    Civic Utilities & 20 cm Flood-Fill Reachability / Sealed-Prop Auditor
// =============================================================================

/// Maximum comfortable Northern Song stair slope in permille (`tan(38 deg) = 781 permille`).
pub const MAX_MACRO_STAIR_SLOPE_PERMILLE: i32 = 781;
/// Minimum walkable floor reachability across every floor in basis points (`95.0%`).
pub const MIN_FLOOR_REACHABILITY_BPS: u32 = 9_500;
/// Minimum human-scale urban/interior passage width in millimeters (`1.0 m`).
pub const MIN_HUMAN_CORRIDOR_MM: i32 = 1_000;
/// Pure-integer flood-fill grid cell pitch (`200 mm = 20 cm`).
const FLOOD_CELL_MM: i32 = 200;
/// Human actor capsule radius used in 20 cm flood-fill walkability verification (`350 mm`).
const FLOOD_ACTOR_RADIUS_MM: i32 = 350;

#[inline]
fn aabb_gap_2d(a: (i32, i32, i32, i32), b: (i32, i32, i32, i32)) -> i32 {
    let gx = (a.0 - b.1).max(b.0 - a.1).max(0);
    let gz = (a.2 - b.3).max(b.2 - a.3).max(0);
    gx.max(gz)
}

#[allow(clippy::too_many_arguments)]
fn build_flagship_upper_floor(
    seed: &MacroCitySeed,
    tier: SettlementTier,
    bx: i32,
    fp_min_x: i32,
    fp_max_x: i32,
    fp_min_z: i32,
    fp_max_z: i32,
    ground_floor_y_mm: i32,
    stair_start_1f: (i32, i32),
) -> (
    Vec<CutawayRoomSpec>,
    Vec<CutawayDoorway>,
    Vec<InteriorPropPlacement>,
    Vec<MacroStairSpec>,
    u8,
) {
    if matches!(
        tier,
        SettlementTier::MarketVillage
            | SettlementTier::ResourceHamlet
            | SettlementTier::WaystationPost
    ) {
        return (Vec::new(), Vec::new(), Vec::new(), Vec::new(), 1);
    }

    let upper_floor_y = ground_floor_y_mm + seed.ceiling_mm + 220;
    let mid_z = (fp_min_z + fp_max_z) / 2;
    let mut upper_rooms = Vec::new();
    let mut upper_doorways = Vec::new();
    let mut upper_props = Vec::new();
    let mut stairs = Vec::new();
    let mut next_prop_id = 500u16;

    if tier == SettlementTier::Metropolis {
        let u_hx = ((fp_max_x - fp_min_x) / 2 - WALL_THICKNESS_MM).max(5_800);
        let u_hz = 3_300;
        let r10 = CutawayRoomSpec {
            room_id: 10,
            code: format!("{}.2f_west_gallery", seed.building_code),
            name_en: format!("{} 2F West Overlook Gallery", seed.building_name_en),
            name_zh: format!("{}二楼西雅阁", seed.building_name_zh),
            role: CutawayRoomRole::UpperGallery,
            floor_level: 1,
            floor_y_mm: upper_floor_y,
            min_x_mm: bx - u_hx,
            max_x_mm: bx - 140,
            min_z_mm: mid_z - u_hz,
            max_z_mm: mid_z + u_hz,
            ceiling_mm: 3_600,
            floor_style: FloorStyle::ImperialParquet,
            window_count: 4,
            cutaway_south_wall: true,
        };
        let r11 = CutawayRoomSpec {
            room_id: 11,
            code: format!("{}.2f_east_archive", seed.building_code),
            name_en: format!("{} 2F East Scholar Archive", seed.building_name_en),
            name_zh: format!("{}二楼东秘阁", seed.building_name_zh),
            role: CutawayRoomRole::InnerStudy,
            floor_level: 1,
            floor_y_mm: upper_floor_y,
            min_x_mm: bx + 140,
            max_x_mm: bx + u_hx,
            min_z_mm: mid_z - u_hz,
            max_z_mm: mid_z + u_hz,
            ceiling_mm: 3_600,
            floor_style: FloorStyle::OakParlorPlank,
            window_count: 4,
            cutaway_south_wall: true,
        };
        upper_doorways.push(CutawayDoorway {
            doorway_id: 10,
            label_en: "2F Upper Gallery Connecting Archway".to_owned(),
            label_zh: "二楼雅阁过门".to_owned(),
            from_room_id: Some(10),
            to_room_id: 11,
            axis: DoorwayWallAxis::NorthSouthWall,
            center_x_mm: bx,
            center_z_mm: mid_z,
            floor_y_mm: upper_floor_y,
            width_mm: 1_800,
            height_mm: 2_600,
        });
        stairs.push(MacroStairSpec {
            stair_id: 0,
            label_en: "Main Hall Two-Flight Timber Stair".to_owned(),
            label_zh: "正堂二层折梯".to_owned(),
            from_room_id: 0,
            to_room_id: 10,
            from_floor: 0,
            to_floor: 1,
            start_x_mm: stair_start_1f.0,
            start_z_mm: stair_start_1f.1,
            end_x_mm: bx - 3_400,
            end_z_mm: mid_z,
            base_y_mm: ground_floor_y_mm,
            top_y_mm: upper_floor_y,
            horizontal_run_mm: 6_400,
            width_mm: 1_600,
            landing_clearance_mm: 1_500,
        });

        let r10_props: [(i32, i32, PropSeed, u16); 3] = [
            (
                -5_200,
                -2_100,
                ps(PropKind::GuqinStand, "Upper Gallery Guqin", "二楼雅乐琴案"),
                0,
            ),
            (
                -5_200,
                2_100,
                ps(PropKind::TeaTable, "Balcony Tea Table", "临窗品茗案"),
                16_384,
            ),
            (
                -2_200,
                -2_100,
                ps(PropKind::InkScreen, "Painted Cloud Screen", "云水屏风"),
                0,
            ),
        ];
        for (dx, dz, pseed, yaw) in r10_props {
            push_solid_prop(
                &mut upper_props,
                &mut next_prop_id,
                10,
                pseed,
                [bx + dx, upper_floor_y, mid_z + dz],
                yaw,
            );
        }
        let r11_props: [(i32, i32, PropSeed, u16); 3] = [
            (
                5_200,
                -2_100,
                ps(
                    PropKind::ScrollBookshelf,
                    "Prefecture Ledger Rack",
                    "大府典籍书柜",
                ),
                0,
            ),
            (
                5_200,
                2_100,
                ps(
                    PropKind::JadeDisplayPedestal,
                    "Song Celadon Pedestal",
                    "青瓷玉尊台",
                ),
                49_152,
            ),
            (
                2_200,
                2_100,
                ps(PropKind::TeaTable, "Master Assay Desk", "东阁议事案"),
                32_768,
            ),
        ];
        for (dx, dz, pseed, yaw) in r11_props {
            push_solid_prop(
                &mut upper_props,
                &mut next_prop_id,
                11,
                pseed,
                [bx + dx, upper_floor_y, mid_z + dz],
                yaw,
            );
        }
        push_ceiling_lantern(&mut upper_props, &mut next_prop_id, &r10);
        push_ceiling_lantern(&mut upper_props, &mut next_prop_id, &r11);
        upper_rooms.push(r10);
        upper_rooms.push(r11);
    } else {
        // Tier 2 SatelliteTown: spacious single-room 2F loft gallery / scholar archive
        let u_hx = ((fp_max_x - fp_min_x) / 2 - WALL_THICKNESS_MM).min(5_200);
        let u_hz = ((fp_max_z - fp_min_z) / 2 - WALL_THICKNESS_MM).min(3_000);
        let r10 = CutawayRoomSpec {
            room_id: 10,
            code: format!("{}.2f_loft_gallery", seed.building_code),
            name_en: format!("{} 2F Upper Loft Gallery", seed.building_name_en),
            name_zh: format!("{}二楼轩阁", seed.building_name_zh),
            role: CutawayRoomRole::UpperGallery,
            floor_level: 1,
            floor_y_mm: upper_floor_y,
            min_x_mm: bx - u_hx,
            max_x_mm: bx + u_hx,
            min_z_mm: mid_z - u_hz,
            max_z_mm: mid_z + u_hz,
            ceiling_mm: 3_500,
            floor_style: FloorStyle::WarmPinePlank,
            window_count: 4,
            cutaway_south_wall: true,
        };
        stairs.push(MacroStairSpec {
            stair_id: 0,
            label_en: "Hall Timber Loft Stair".to_owned(),
            label_zh: "厅堂二层木梯".to_owned(),
            from_room_id: 0,
            to_room_id: 10,
            from_floor: 0,
            to_floor: 1,
            start_x_mm: stair_start_1f.0,
            start_z_mm: stair_start_1f.1,
            end_x_mm: bx,
            end_z_mm: mid_z,
            base_y_mm: ground_floor_y_mm,
            top_y_mm: upper_floor_y,
            horizontal_run_mm: 6_200,
            width_mm: 1_500,
            landing_clearance_mm: 1_400,
        });
        let px = (u_hx - 1_400).max(2_600);
        let pz = (u_hz - 1_100).max(1_500);
        let loft_props: [(i32, i32, PropSeed, u16); 4] = [
            (
                -px,
                -pz,
                ps(
                    PropKind::ScrollBookshelf,
                    "County Register Shelf",
                    "县镇图籍书架",
                ),
                0,
            ),
            (
                px,
                -pz,
                ps(PropKind::TeaTable, "Merchant Viewing Desk", "轩阁品茗案"),
                32_768,
            ),
            (
                -px,
                pz,
                ps(PropKind::IncenseCenser, "Loft Bronze Censer", "轩阁青铜炉"),
                16_384,
            ),
            (
                px,
                pz,
                ps(PropKind::TimberCrate, "Upper Archive Chest", "二楼官档箱"),
                49_152,
            ),
        ];
        for (dx, dz, pseed, yaw) in loft_props {
            push_solid_prop(
                &mut upper_props,
                &mut next_prop_id,
                10,
                pseed,
                [bx + dx, upper_floor_y, mid_z + dz],
                yaw,
            );
        }
        push_ceiling_lantern(&mut upper_props, &mut next_prop_id, &r10);
        upper_rooms.push(r10);
    }

    (upper_rooms, upper_doorways, upper_props, stairs, 2)
}

/// Zero-recursion M106 Wave 4–5B boss arena & secret crypt avoidance offsets `(boss_dx, boss_dz, boss_r, crypt_dx, crypt_dz)`
/// relative to pad center `(anchor_x_mm, anchor_z_mm)`, independently cross-checked in `audit_macro_urban_cluster`.
const fn outer_boss_crypt_avoidance(region: WorldRegionId) -> Option<(i32, i32, i32, i32, i32)> {
    match region {
        WorldRegionId::HengshanYuelu => Some((-30_000, 28_000, 14_000, 36_000, 34_000)),
        WorldRegionId::JianmenPass => Some((32_000, -28_000, 14_500, -38_000, -34_000)),
        WorldRegionId::BaidiThreeGorges => Some((-34_000, 26_000, 15_000, 38_000, 32_000)),
        WorldRegionId::JingdezhenKiln => Some((-30_000, 30_000, 13_500, 36_000, 36_000)),
        WorldRegionId::WuchangYellowCrane => Some((32_000, 28_000, 14_000, -36_000, 36_000)),
        WorldRegionId::LushanWhiteDeer => Some((30_000, 30_000, 13_000, -34_000, 38_000)),
        WorldRegionId::BianheCanalLock => Some((32_000, -28_000, 13_500, -36_000, -34_000)),
        WorldRegionId::CangzhouSaltGranary => Some((-32_000, -28_000, 14_500, 38_000, -34_000)),
        WorldRegionId::LuzhouTeaPost => Some((30_000, 30_000, 12_800, -36_000, 34_000)),
        WorldRegionId::ZigongSaltWell => Some((-34_000, 30_000, 15_500, 36_000, 36_000)),
        _ => None,
    }
}

/// Checks whether a candidate axis-aligned box `(min_x, max_x, min_z, max_z)` clears EVERY fixed
/// obstacle on an outer macro pad with at least `min_gap_mm`.
#[allow(clippy::too_many_arguments)]
fn pad_box_is_clear(
    seed: &MacroCitySeed,
    cand: (i32, i32, i32, i32),
    min_gap_mm: i32,
    flagship_box: (i32, i32, i32, i32),
    planters: &[CourtyardPlanterBed],
    annexes: &[MacroCivicAnnex],
    placed_boxes: &[(i32, i32, i32, i32)],
) -> bool {
    let corners = [
        (cand.0, cand.2),
        (cand.1, cand.2),
        (cand.0, cand.3),
        (cand.1, cand.3),
    ];
    for &(kx, kz) in &corners {
        let dx = i64::from(kx - seed.anchor_x_mm);
        let dz = i64::from(kz - seed.anchor_z_mm);
        let dist = isqrt_u64((dx * dx + dz * dz) as u64) as i32;
        if dist > seed.plateau_radius_mm - 3_500 {
            return false;
        }
    }
    if aabb_gap_2d(cand, flagship_box) < min_gap_mm {
        return false;
    }
    let monument_box = (
        seed.anchor_x_mm - 9_500,
        seed.anchor_x_mm + 9_500,
        seed.anchor_z_mm - 9_500,
        seed.anchor_z_mm + 9_500,
    );
    if aabb_gap_2d(cand, monument_box) < min_gap_mm {
        return false;
    }
    if seed.region == WorldRegionId::WuchangYellowCrane {
        let pagoda_real = (-422_500, -400_500, 1_710_500, 1_732_500);
        let pagoda_proxy = (-422_500, -400_500, 1_721_500, 1_743_500);
        if aabb_gap_2d(cand, pagoda_real) < min_gap_mm
            || aabb_gap_2d(cand, pagoda_proxy) < min_gap_mm
        {
            return false;
        }
    }
    if seed.region == WorldRegionId::JingdezhenKiln {
        let bamboo_well = (
            seed.anchor_x_mm - 30_500,
            seed.anchor_x_mm - 25_500,
            seed.anchor_z_mm + 5_500,
            seed.anchor_z_mm + 10_500,
        );
        if aabb_gap_2d(cand, bamboo_well) < min_gap_mm {
            return false;
        }
    }
    if seed.region == WorldRegionId::LinanWestLake {
        for &(kx, kz) in &corners {
            if crate::linan::support(kx, kz).is_none() {
                return false;
            }
        }
        if crate::linan::support((cand.0 + cand.1) / 2, (cand.2 + cand.3) / 2).is_none() {
            return false;
        }
        let linan_protected = [
            (
                crate::linan::CAUSEWAY.rect.left,
                crate::linan::CAUSEWAY.rect.right,
                crate::linan::CAUSEWAY.rect.north,
                crate::linan::CAUSEWAY.rect.south,
            ),
            (
                crate::linan::FORECOURT.rect.left,
                crate::linan::FORECOURT.rect.right,
                crate::linan::FORECOURT.rect.north,
                crate::linan::FORECOURT.rect.south,
            ),
            (
                crate::linan::PIER.rect.left,
                crate::linan::PIER.rect.right,
                crate::linan::PIER.rect.north,
                crate::linan::PIER.rect.south,
            ),
            (
                crate::linan::TERRACE.rect.left,
                crate::linan::TERRACE.rect.right,
                crate::linan::TERRACE.rect.north,
                crate::linan::TERRACE.rect.south,
            ),
            (
                crate::linan::WEST_COURT.0 - 12_000,
                crate::linan::WEST_COURT.0 + 12_000,
                crate::linan::WEST_COURT.1 - 12_000,
                crate::linan::WEST_COURT.1 + 12_000,
            ),
        ];
        for pbox in linan_protected {
            if aabb_gap_2d(cand, pbox) < 2_500 {
                return false;
            }
        }
    }
    for &(wx0, wx1, wz0, wz1) in macro_city_water_boxes_mm() {
        if aabb_gap_2d(cand, (wx0, wx1, wz0, wz1)) < min_gap_mm {
            return false;
        }
    }
    for bed in planters {
        if aabb_gap_2d(cand, bed.footprint_box_mm()) < 2_000 {
            return false;
        }
    }
    for annex in annexes {
        if aabb_gap_2d(cand, annex.footprint_box_mm()) < min_gap_mm {
            return false;
        }
    }
    if let Some((bdx, bdz, br, cdx, cdz)) = outer_boss_crypt_avoidance(seed.region) {
        let edge_dist = crate::outer_bosses_crypts::point_to_aabb_dist_mm(
            seed.anchor_x_mm + bdx,
            seed.anchor_z_mm + bdz,
            cand.0,
            cand.1,
            cand.2,
            cand.3,
        );
        if edge_dist < br + MACRO_ANNEX_BOSS_CLEARANCE_MM {
            return false;
        }
        let ent_x = seed.anchor_x_mm + cdx;
        let ent_z = seed.anchor_z_mm + cdz;
        let ent_dist = crate::outer_bosses_crypts::point_to_aabb_dist_mm(
            ent_x, ent_z, cand.0, cand.1, cand.2, cand.3,
        );
        let exit_dist = crate::outer_bosses_crypts::point_to_aabb_dist_mm(
            ent_x + 4_500,
            ent_z - 3_200,
            cand.0,
            cand.1,
            cand.2,
            cand.3,
        );
        if ent_dist < MACRO_ANNEX_CRYPT_CLEARANCE_MM || exit_dist < MACRO_ANNEX_CRYPT_CLEARANCE_MM {
            return false;
        }
    }
    for &sib in placed_boxes {
        if aabb_gap_2d(cand, sib) < min_gap_mm {
            return false;
        }
    }
    true
}

/// Deterministic integer pad-slot solver selecting the closest valid dry-plaza coordinate to
/// `(pref_dx_mm, pref_dz_mm)` on the city plateau with zero overlaps.
#[allow(clippy::too_many_arguments)]
fn find_clear_pad_slot(
    seed: &MacroCitySeed,
    pref_dx_mm: i32,
    pref_dz_mm: i32,
    half_w_mm: i32,
    half_d_mm: i32,
    min_gap_mm: i32,
    flagship_box: (i32, i32, i32, i32),
    planters: &[CourtyardPlanterBed],
    annexes: &[MacroCivicAnnex],
    placed_boxes: &[(i32, i32, i32, i32)],
) -> (i32, i32) {
    let mut best: Option<(i64, i32, i32)> = None;
    let mut dz = -76_000i32;
    while dz <= 76_000 {
        let mut dx = -76_000i32;
        while dx <= 76_000 {
            let cx = seed.anchor_x_mm + dx;
            let cz = seed.anchor_z_mm + dz;
            let cand = (
                cx - half_w_mm,
                cx + half_w_mm,
                cz - half_d_mm,
                cz + half_d_mm,
            );
            if pad_box_is_clear(
                seed,
                cand,
                min_gap_mm,
                flagship_box,
                planters,
                annexes,
                placed_boxes,
            ) {
                let ex = i64::from(dx - pref_dx_mm);
                let ez = i64::from(dz - pref_dz_mm);
                let score = ex * ex + ez * ez;
                if best.is_none_or(|(bs, _, _)| score < bs) {
                    best = Some((score, cx, cz));
                }
            }
            dx += 4_000;
        }
        dz += 4_000;
    }
    let (_, cx, cz) = best.expect("outer macro plateau must have clear urban compound slot");
    (cx, cz)
}

/// Builds a segmented Song residential courtyard building (`堂屋` + walled `灶房` + walled `盥洗间`
/// + walled `卧室` with `<= 2` beds/room; plus 2F private bedrooms when `with_upper_floor = true`).
#[allow(clippy::too_many_arguments)]
fn build_segmented_residential_compound(
    building_id: u8,
    seed: &MacroCitySeed,
    kind: ClusterBuildingKind,
    name_en: String,
    name_zh: String,
    cx: i32,
    cz: i32,
    with_upper_floor: bool,
) -> MacroClusterBuilding {
    let floor_y = seed.base_elev_mm + FLAGSHIP_PLINTH_MM;
    let half_w = 6_140;
    let half_d = 4_840;
    let mut rooms = Vec::new();
    let mut doorways = Vec::new();
    let mut props = Vec::new();
    let mut stairs = Vec::new();
    let mut next_prop = 1u16;

    // Room 0: Segmented Parlor (`堂屋`)
    rooms.push(CutawayRoomSpec {
        room_id: 0,
        code: format!("{}.res_parlor", seed.region_code),
        name_en: "Courtyard Family Parlor".to_owned(),
        name_zh: "合院堂屋".to_owned(),
        role: CutawayRoomRole::ResidentialParlor,
        floor_level: 0,
        floor_y_mm: floor_y,
        min_x_mm: cx - 5_860,
        max_x_mm: cx + 5_860,
        min_z_mm: cz + 260,
        max_z_mm: cz + 4_560,
        ceiling_mm: 3_600,
        floor_style: FloorStyle::WarmPinePlank,
        window_count: 4,
        cutaway_south_wall: true,
    });
    // Room 1: Walled Kitchen (`灶房`)
    rooms.push(CutawayRoomSpec {
        room_id: 1,
        code: format!("{}.res_kitchen", seed.region_code),
        name_en: "Walled Courtyard Kitchen".to_owned(),
        name_zh: "隔墙灶房".to_owned(),
        role: CutawayRoomRole::KitchenHearth,
        floor_level: 0,
        floor_y_mm: floor_y,
        min_x_mm: cx - 5_860,
        max_x_mm: cx - 2_140,
        min_z_mm: cz - 4_560,
        max_z_mm: cz - 20,
        ceiling_mm: 3_400,
        floor_style: FloorStyle::CourtyardStone,
        window_count: 2,
        cutaway_south_wall: false,
    });
    // Room 2: Walled Washroom (`盥洗间`)
    rooms.push(CutawayRoomSpec {
        room_id: 2,
        code: format!("{}.res_washroom", seed.region_code),
        name_en: "Walled Bath & Washroom".to_owned(),
        name_zh: "隔墙盥洗间".to_owned(),
        role: CutawayRoomRole::WashroomBath,
        floor_level: 0,
        floor_y_mm: floor_y,
        min_x_mm: cx - 1_860,
        max_x_mm: cx + 1_860,
        min_z_mm: cz - 4_560,
        max_z_mm: cz - 20,
        ceiling_mm: 3_400,
        floor_style: FloorStyle::CeladonParlorTile,
        window_count: 1,
        cutaway_south_wall: false,
    });
    // Room 3: Walled Private Bedroom (`卧室甲`, 2 beds max)
    rooms.push(CutawayRoomSpec {
        room_id: 3,
        code: format!("{}.res_bedroom_1f", seed.region_code),
        name_en: "East Private Bedroom".to_owned(),
        name_zh: "东厢私密卧室".to_owned(),
        role: CutawayRoomRole::PrivateBedroom,
        floor_level: 0,
        floor_y_mm: floor_y,
        min_x_mm: cx + 2_140,
        max_x_mm: cx + 5_860,
        min_z_mm: cz - 4_560,
        max_z_mm: cz - 20,
        ceiling_mm: 3_400,
        floor_style: FloorStyle::OakParlorPlank,
        window_count: 2,
        cutaway_south_wall: false,
    });

    doorways.push(CutawayDoorway {
        doorway_id: 0,
        label_en: "Courtyard Residence Entry".to_owned(),
        label_zh: "宅院南门".to_owned(),
        from_room_id: None,
        to_room_id: 0,
        axis: DoorwayWallAxis::EastWestWall,
        center_x_mm: cx,
        center_z_mm: cz + 4_560,
        floor_y_mm: floor_y,
        width_mm: 2_000,
        height_mm: 2_600,
    });
    doorways.push(CutawayDoorway {
        doorway_id: 1,
        label_en: "Kitchen Partition Door".to_owned(),
        label_zh: "灶房过门".to_owned(),
        from_room_id: Some(0),
        to_room_id: 1,
        axis: DoorwayWallAxis::EastWestWall,
        center_x_mm: cx - 4_000,
        center_z_mm: cz + 120,
        floor_y_mm: floor_y,
        width_mm: 1_600,
        height_mm: 2_500,
    });
    doorways.push(CutawayDoorway {
        doorway_id: 2,
        label_en: "Washroom Partition Door".to_owned(),
        label_zh: "盥洗间过门".to_owned(),
        from_room_id: Some(0),
        to_room_id: 2,
        axis: DoorwayWallAxis::EastWestWall,
        center_x_mm: cx,
        center_z_mm: cz + 120,
        floor_y_mm: floor_y,
        width_mm: 1_600,
        height_mm: 2_500,
    });
    doorways.push(CutawayDoorway {
        doorway_id: 3,
        label_en: "East Bedroom Partition Door".to_owned(),
        label_zh: "卧室过门".to_owned(),
        from_room_id: Some(0),
        to_room_id: 3,
        axis: DoorwayWallAxis::EastWestWall,
        center_x_mm: cx + 4_000,
        center_z_mm: cz + 120,
        floor_y_mm: floor_y,
        width_mm: 1_600,
        height_mm: 2_500,
    });

    // Parlor props (leaving wide >= 1.3 m spine linking entry to all 3 north rooms)
    push_solid_prop(
        &mut props,
        &mut next_prop,
        0,
        ps(PropKind::TeaTable, "Family Dining Table", "堂屋八仙桌"),
        [cx - 4_400, floor_y, cz + 3_200],
        0,
    );
    push_solid_prop(
        &mut props,
        &mut next_prop,
        0,
        ps(PropKind::WoodBench, "Parlor Timber Bench", "堂屋条凳"),
        [cx - 2_300, floor_y, cz + 3_200],
        0,
    );
    push_solid_prop(
        &mut props,
        &mut next_prop,
        0,
        ps(
            PropKind::InkScreen,
            "Household Privacy Screen",
            "堂屋木屏风",
        ),
        [cx + 2_400, floor_y, cz + 3_200],
        0,
    );
    push_solid_prop(
        &mut props,
        &mut next_prop,
        0,
        ps(
            PropKind::ScrollBookshelf,
            "Family Sideboard Cabinet",
            "堂屋博古架",
        ),
        [cx + 4_500, floor_y, cz + 3_200],
        49_152,
    );

    // Kitchen props
    push_solid_prop(
        &mut props,
        &mut next_prop,
        1,
        ps(
            PropKind::TeaKettleStove,
            "Brick Hearth Cookstove",
            "砖砌炊灶",
        ),
        [cx - 5_000, floor_y, cz - 3_700],
        0,
    );
    push_solid_prop(
        &mut props,
        &mut next_prop,
        1,
        ps(
            PropKind::WaterCistern,
            "Kitchen Fresh-Water Vat",
            "灶房蓄水缸",
        ),
        [cx - 3_000, floor_y, cz - 3_700],
        0,
    );
    push_solid_prop(
        &mut props,
        &mut next_prop,
        1,
        ps(PropKind::TimberCrate, "Grain & Firewood Bin", "米面薪柴箱"),
        [cx - 5_000, floor_y, cz - 2_000],
        16_384,
    );

    // Washroom props
    push_solid_prop(
        &mut props,
        &mut next_prop,
        2,
        ps(PropKind::BathSteamTub, "Cedar Bathing Tub", "柏木浴桶"),
        [cx - 700, floor_y, cz - 3_500],
        0,
    );
    push_solid_prop(
        &mut props,
        &mut next_prop,
        2,
        ps(
            PropKind::WashBasinStand,
            "Bronze Wash-Basin Stand",
            "铜盆盥洗架",
        ),
        [cx + 1_100, floor_y, cz - 3_500],
        0,
    );
    push_solid_prop(
        &mut props,
        &mut next_prop,
        2,
        ps(PropKind::WaterCistern, "Warm Bath Water Vat", "温水铜缸"),
        [cx + 1_100, floor_y, cz - 1_850],
        0,
    );

    // East Private Bedroom props (`<= 2` beds)
    push_solid_prop(
        &mut props,
        &mut next_prop,
        3,
        ps(PropKind::InnBed, "Carved Timber Bed West", "西雕花木榻"),
        [cx + 3_050, floor_y, cz - 3_750],
        0,
    );
    push_solid_prop(
        &mut props,
        &mut next_prop,
        3,
        ps(PropKind::InnBed, "Carved Timber Bed East", "东雕花木榻"),
        [cx + 4_950, floor_y, cz - 3_750],
        0,
    );
    push_solid_prop(
        &mut props,
        &mut next_prop,
        3,
        ps(PropKind::TeaTable, "Bedroom Side Desk", "卧房茶几"),
        [cx + 4_950, floor_y, cz - 2_000],
        49_152,
    );

    let storeys = if with_upper_floor {
        let floor_2f = floor_y + 3_820;
        rooms.push(CutawayRoomSpec {
            room_id: 4,
            code: format!("{}.res_2f_west_bedroom", seed.region_code),
            name_en: "2F West Private Suite".to_owned(),
            name_zh: "二楼西私密卧室".to_owned(),
            role: CutawayRoomRole::PrivateBedroom,
            floor_level: 1,
            floor_y_mm: floor_2f,
            min_x_mm: cx - 5_860,
            max_x_mm: cx - 140,
            min_z_mm: cz - 3_600,
            max_z_mm: cz + 3_600,
            ceiling_mm: 3_400,
            floor_style: FloorStyle::OakParlorPlank,
            window_count: 3,
            cutaway_south_wall: true,
        });
        rooms.push(CutawayRoomSpec {
            room_id: 5,
            code: format!("{}.res_2f_east_bedroom", seed.region_code),
            name_en: "2F East Private Suite".to_owned(),
            name_zh: "二楼东私密卧室".to_owned(),
            role: CutawayRoomRole::PrivateBedroom,
            floor_level: 1,
            floor_y_mm: floor_2f,
            min_x_mm: cx + 140,
            max_x_mm: cx + 5_860,
            min_z_mm: cz - 3_600,
            max_z_mm: cz + 3_600,
            ceiling_mm: 3_400,
            floor_style: FloorStyle::OakParlorPlank,
            window_count: 3,
            cutaway_south_wall: true,
        });
        doorways.push(CutawayDoorway {
            doorway_id: 4,
            label_en: "2F Suite Connecting Door".to_owned(),
            label_zh: "二楼雅间过门".to_owned(),
            from_room_id: Some(4),
            to_room_id: 5,
            axis: DoorwayWallAxis::NorthSouthWall,
            center_x_mm: cx,
            center_z_mm: cz,
            floor_y_mm: floor_2f,
            width_mm: 1_600,
            height_mm: 2_500,
        });
        stairs.push(MacroStairSpec {
            stair_id: 0,
            label_en: "Courtyard Residential Timber Stair".to_owned(),
            label_zh: "民居二层折梯".to_owned(),
            from_room_id: 0,
            to_room_id: 4,
            from_floor: 0,
            to_floor: 1,
            start_x_mm: cx - 1_200,
            start_z_mm: cz + 1_900,
            end_x_mm: cx - 2_800,
            end_z_mm: cz,
            base_y_mm: floor_y,
            top_y_mm: floor_2f,
            horizontal_run_mm: 5_600,
            width_mm: 1_450,
            landing_clearance_mm: 1_300,
        });
        push_solid_prop(
            &mut props,
            &mut next_prop,
            4,
            ps(PropKind::InnBed, "2F West Bed North", "二楼西厢北榻"),
            [cx - 4_750, floor_2f, cz - 2_400],
            0,
        );
        push_solid_prop(
            &mut props,
            &mut next_prop,
            4,
            ps(PropKind::InnBed, "2F West Bed South", "二楼西厢南榻"),
            [cx - 4_750, floor_2f, cz + 2_400],
            0,
        );
        push_solid_prop(
            &mut props,
            &mut next_prop,
            4,
            ps(PropKind::TeaTable, "2F West Study Desk", "二楼西书案"),
            [cx - 1_800, floor_2f, cz - 2_400],
            0,
        );
        push_solid_prop(
            &mut props,
            &mut next_prop,
            5,
            ps(PropKind::InnBed, "2F East Bed North", "二楼东厢北榻"),
            [cx + 4_750, floor_2f, cz - 2_400],
            0,
        );
        push_solid_prop(
            &mut props,
            &mut next_prop,
            5,
            ps(PropKind::InnBed, "2F East Bed South", "二楼东厢南榻"),
            [cx + 4_750, floor_2f, cz + 2_400],
            0,
        );
        push_solid_prop(
            &mut props,
            &mut next_prop,
            5,
            ps(
                PropKind::ScrollBookshelf,
                "2F East Linen Cabinet",
                "二楼东衣柜",
            ),
            [cx + 1_800, floor_2f, cz + 2_400],
            32_768,
        );
        2
    } else {
        1
    };

    for room in &rooms {
        push_ceiling_lantern(&mut props, &mut next_prop, room);
    }

    MacroClusterBuilding {
        building_id,
        code: format!("{}.compound_{building_id}", seed.region_code),
        name_en,
        name_zh,
        kind,
        storeys,
        center_x_mm: cx,
        center_z_mm: cz,
        base_elev_mm: seed.base_elev_mm,
        footprint_min_x_mm: cx - half_w,
        footprint_max_x_mm: cx + half_w,
        footprint_min_z_mm: cz - half_d,
        footprint_max_z_mm: cz + half_d,
        rooms,
        doorways,
        props,
        stairs,
    }
}

/// Builds a 2-room commercial/guild/workshop/resource compound (`10.56 m × 8.56 m`).
#[allow(clippy::too_many_arguments)]
fn build_two_room_compound(
    building_id: u8,
    seed: &MacroCitySeed,
    kind: ClusterBuildingKind,
    name_en: String,
    name_zh: String,
    cx: i32,
    cz: i32,
    r0_role: CutawayRoomRole,
    r1_role: CutawayRoomRole,
    r0_props: [PropSeed; 3],
    r1_props: [PropSeed; 3],
) -> MacroClusterBuilding {
    let floor_y = seed.base_elev_mm + FLAGSHIP_PLINTH_MM;
    let half_w = 5_280;
    let half_d = 4_280;
    let mut rooms = Vec::with_capacity(2);
    let mut doorways = Vec::with_capacity(2);
    let mut props = Vec::with_capacity(8);
    let mut next_prop = 1u16;

    rooms.push(CutawayRoomSpec {
        room_id: 0,
        code: format!("{}.c{building_id}_front", seed.region_code),
        name_en: format!("{name_en} Front Hall"),
        name_zh: format!("{name_zh}前堂"),
        role: r0_role,
        floor_level: 0,
        floor_y_mm: floor_y,
        min_x_mm: cx - 5_000,
        max_x_mm: cx + 5_000,
        min_z_mm: cz + 260,
        max_z_mm: cz + 4_000,
        ceiling_mm: 3_600,
        floor_style: FloorStyle::CourtyardStone,
        window_count: 3,
        cutaway_south_wall: true,
    });
    rooms.push(CutawayRoomSpec {
        room_id: 1,
        code: format!("{}.c{building_id}_inner", seed.region_code),
        name_en: format!("{name_en} Inner Chamber"),
        name_zh: format!("{name_zh}内室"),
        role: r1_role,
        floor_level: 0,
        floor_y_mm: floor_y,
        min_x_mm: cx - 5_000,
        max_x_mm: cx + 5_000,
        min_z_mm: cz - 4_000,
        max_z_mm: cz - 20,
        ceiling_mm: 3_500,
        floor_style: FloorStyle::WarmPinePlank,
        window_count: 2,
        cutaway_south_wall: false,
    });

    doorways.push(CutawayDoorway {
        doorway_id: 0,
        label_en: "Compound Main Entrance".to_owned(),
        label_zh: "正门".to_owned(),
        from_room_id: None,
        to_room_id: 0,
        axis: DoorwayWallAxis::EastWestWall,
        center_x_mm: cx,
        center_z_mm: cz + 4_000,
        floor_y_mm: floor_y,
        width_mm: 2_000,
        height_mm: 2_600,
    });
    doorways.push(CutawayDoorway {
        doorway_id: 1,
        label_en: "Compound Inner Archway".to_owned(),
        label_zh: "内堂拱门".to_owned(),
        from_room_id: Some(0),
        to_room_id: 1,
        axis: DoorwayWallAxis::EastWestWall,
        center_x_mm: cx,
        center_z_mm: cz + 120,
        floor_y_mm: floor_y,
        width_mm: 1_800,
        height_mm: 2_500,
    });

    let front_slots: [(i32, i32, u16); 3] = [
        (-3_900, 2_150, 0),
        (-2_050, 2_150, 0),
        (3_800, 2_150, 32_768),
    ];
    for (slot, pseed) in front_slots.iter().zip(r0_props.iter()) {
        push_solid_prop(
            &mut props,
            &mut next_prop,
            0,
            *pseed,
            [cx + slot.0, floor_y, cz + slot.1],
            slot.2,
        );
    }
    let back_slots: [(i32, i32, u16); 3] =
        [(-3_800, -2_850, 0), (0, -2_950, 0), (3_800, -2_850, 32_768)];
    for (slot, pseed) in back_slots.iter().zip(r1_props.iter()) {
        push_solid_prop(
            &mut props,
            &mut next_prop,
            1,
            *pseed,
            [cx + slot.0, floor_y, cz + slot.1],
            slot.2,
        );
    }
    for room in &rooms {
        push_ceiling_lantern(&mut props, &mut next_prop, room);
    }

    MacroClusterBuilding {
        building_id,
        code: format!("{}.compound_{building_id}", seed.region_code),
        name_en,
        name_zh,
        kind,
        storeys: 1,
        center_x_mm: cx,
        center_z_mm: cz,
        base_elev_mm: seed.base_elev_mm,
        footprint_min_x_mm: cx - half_w,
        footprint_max_x_mm: cx + half_w,
        footprint_min_z_mm: cz - half_d,
        footprint_max_z_mm: cz + half_d,
        rooms,
        doorways,
        props,
        stairs: Vec::new(),
    }
}

/// Builds a Tier-1 Metropolis outer civic gatehouse (`坊门仪门`, `12.16 m × 4.56 m`) with twin
/// guard/tally chambers flanking a `2.80 m` wide central arterial portal.
fn build_civic_gatehouse_compound(
    building_id: u8,
    seed: &MacroCitySeed,
    cx: i32,
    cz: i32,
) -> MacroClusterBuilding {
    let floor_y = seed.base_elev_mm + FLAGSHIP_PLINTH_MM;
    let half_w = 6_080;
    let half_d = 2_280;
    let mut rooms = Vec::with_capacity(2);
    let mut doorways = Vec::with_capacity(2);
    let mut props = Vec::with_capacity(6);
    let mut next_prop = 1u16;

    rooms.push(CutawayRoomSpec {
        room_id: 0,
        code: format!("{}.gatehouse_west", seed.region_code),
        name_en: "Ward Gatehouse West Guardroom".to_owned(),
        name_zh: "坊门西值守房".to_owned(),
        role: CutawayRoomRole::CivicGatehouse,
        floor_level: 0,
        floor_y_mm: floor_y,
        min_x_mm: cx - 5_800,
        max_x_mm: cx - 1_400,
        min_z_mm: cz - 2_000,
        max_z_mm: cz + 2_000,
        ceiling_mm: 3_600,
        floor_style: FloorStyle::FortressAshlar,
        window_count: 2,
        cutaway_south_wall: true,
    });
    rooms.push(CutawayRoomSpec {
        room_id: 1,
        code: format!("{}.gatehouse_east", seed.region_code),
        name_en: "Ward Gatehouse East Tally Room".to_owned(),
        name_zh: "坊门东司算房".to_owned(),
        role: CutawayRoomRole::CivicGatehouse,
        floor_level: 0,
        floor_y_mm: floor_y,
        min_x_mm: cx + 1_400,
        max_x_mm: cx + 5_800,
        min_z_mm: cz - 2_000,
        max_z_mm: cz + 2_000,
        ceiling_mm: 3_600,
        floor_style: FloorStyle::FortressAshlar,
        window_count: 2,
        cutaway_south_wall: true,
    });

    doorways.push(CutawayDoorway {
        doorway_id: 0,
        label_en: "West Guardroom Portal".to_owned(),
        label_zh: "西值守房门".to_owned(),
        from_room_id: None,
        to_room_id: 0,
        axis: DoorwayWallAxis::NorthSouthWall,
        center_x_mm: cx - 1_400,
        center_z_mm: cz,
        floor_y_mm: floor_y,
        width_mm: 1_600,
        height_mm: 2_600,
    });
    doorways.push(CutawayDoorway {
        doorway_id: 1,
        label_en: "East Tally Room Portal".to_owned(),
        label_zh: "东司算房门".to_owned(),
        from_room_id: None,
        to_room_id: 1,
        axis: DoorwayWallAxis::NorthSouthWall,
        center_x_mm: cx + 1_400,
        center_z_mm: cz,
        floor_y_mm: floor_y,
        width_mm: 1_600,
        height_mm: 2_600,
    });

    push_solid_prop(
        &mut props,
        &mut next_prop,
        0,
        ps(
            PropKind::WeaponRack,
            "Ward Patrol Halberd Rack",
            "坊门巡逻戟架",
        ),
        [cx - 4_500, floor_y, cz - 1_050],
        0,
    );
    push_solid_prop(
        &mut props,
        &mut next_prop,
        0,
        ps(
            PropKind::BronzeBrazier,
            "Night-Watch Brazier",
            "更夫守夜炭盆",
        ),
        [cx - 4_500, floor_y, cz + 1_050],
        0,
    );
    push_solid_prop(
        &mut props,
        &mut next_prop,
        1,
        ps(PropKind::WarDrum, "Curfew Signal Drum", "坊门晨昏鼓"),
        [cx + 4_500, floor_y, cz - 1_050],
        0,
    );
    push_solid_prop(
        &mut props,
        &mut next_prop,
        1,
        ps(
            PropKind::ServingCounter,
            "Gate Toll & Pass Desk",
            "入城验引案",
        ),
        [cx + 4_500, floor_y, cz + 1_050],
        32_768,
    );
    for room in &rooms {
        push_ceiling_lantern(&mut props, &mut next_prop, room);
    }

    MacroClusterBuilding {
        building_id,
        code: format!("{}.civic_gatehouse", seed.region_code),
        name_en: format!("{} Civic Ward Gatehouse", seed.region_name_en),
        name_zh: format!("{} · 坊门仪门", seed.region_name_zh),
        kind: ClusterBuildingKind::CivicGatehouse,
        storeys: 1,
        center_x_mm: cx,
        center_z_mm: cz,
        base_elev_mm: seed.base_elev_mm,
        footprint_min_x_mm: cx - half_w,
        footprint_max_x_mm: cx + half_w,
        footprint_min_z_mm: cz - half_d,
        footprint_max_z_mm: cz + half_d,
        rooms,
        doorways,
        props,
        stairs: Vec::new(),
    }
}

fn build_urban_cluster_layout(
    seed: &MacroCitySeed,
    tier: SettlementTier,
    flagship_box: (i32, i32, i32, i32),
    planters: &[CourtyardPlanterBed],
) -> (
    Vec<MacroClusterBuilding>,
    Vec<MacroStreetSegment>,
    Vec<MacroUtilityFixture>,
) {
    let annexes = build_macro_civic_annexes_for_region(seed.region);
    let mut compounds = Vec::new();
    let mut placed_boxes: Vec<(i32, i32, i32, i32)> = Vec::new();

    // Align urban ward compounds, utilities, and street avenues to the flagship's dry bank so
    // riverside/lakeside towns never split their residential ward across water without a bridge.
    let same_bank_z_sign = if seed.building_offset_z_mm < 0 { -1 } else { 1 };
    let opp_bank_z_sign = -same_bank_z_sign;
    let has_water_near = macro_city_water_boxes_mm()
        .iter()
        .any(|&(wx0, wx1, wz0, wz1)| {
            let rx0 = wx0 - seed.anchor_x_mm;
            let rx1 = wx1 - seed.anchor_x_mm;
            let rz0 = wz0 - seed.anchor_z_mm;
            let rz1 = wz1 - seed.anchor_z_mm;
            rx1 >= -96_000 && rx0 <= 96_000 && rz1 >= -96_000 && rz0 <= 96_000
        });
    let res_z = if has_water_near {
        same_bank_z_sign * 46_000
    } else {
        opp_bank_z_sign * 48_000
    };
    let gate_z = same_bank_z_sign * 66_000;

    match tier {
        SettlementTier::Metropolis => {
            // 1. Specialized Guild Hall
            let (gx, gz) = find_clear_pad_slot(
                seed,
                -26_000,
                same_bank_z_sign * 44_000,
                5_280,
                4_280,
                3_500,
                flagship_box,
                planters,
                &annexes,
                &placed_boxes,
            );
            let guild = build_two_room_compound(
                0,
                seed,
                ClusterBuildingKind::GuildHall,
                format!("{} Merchant Guild Hall", seed.region_name_en),
                format!("{}行会公所", seed.region_name_zh),
                gx,
                gz,
                CutawayRoomRole::GuildExchange,
                CutawayRoomRole::TreasuryVault,
                [
                    ps(
                        PropKind::ServingCounter,
                        "Guild Brokerage Counter",
                        "行会牙行柜台",
                    ),
                    ps(PropKind::TeaTable, "Merchant Contract Table", "商契茶案"),
                    ps(PropKind::InkScreen, "Guild Charter Screen", "行规屏风"),
                ],
                [
                    ps(
                        PropKind::ScrollBookshelf,
                        "Guild Seal Archive",
                        "行会印册柜",
                    ),
                    ps(PropKind::TimberCrate, "Silver Ingot Chest", "官银库箱"),
                    ps(
                        PropKind::JadeDisplayPedestal,
                        "Guild Standard Weight",
                        "行会法码台",
                    ),
                ],
            );
            placed_boxes.push(guild.footprint_box_mm());
            compounds.push(guild);

            // 2. Segmented 2F Residential Ward Courtyard (Parlor + Kitchen + Washroom + Bedrooms)
            let (rx, rz) = find_clear_pad_slot(
                seed,
                26_000,
                res_z,
                6_140,
                4_840,
                3_500,
                flagship_box,
                planters,
                &annexes,
                &placed_boxes,
            );
            let res = build_segmented_residential_compound(
                1,
                seed,
                ClusterBuildingKind::ResidentialWardCourtyard,
                format!("{} Residential Ward Courtyard", seed.region_name_en),
                format!("{}安居坊合院", seed.region_name_zh),
                rx,
                rz,
                true,
            );
            placed_boxes.push(res.footprint_box_mm());
            compounds.push(res);

            // 3. Outer Civic Gatehouse & Ward Arch
            let (px, pz) = find_clear_pad_slot(
                seed,
                0,
                gate_z,
                6_080,
                2_280,
                3_500,
                flagship_box,
                planters,
                &annexes,
                &placed_boxes,
            );
            let gate = build_civic_gatehouse_compound(2, seed, px, pz);
            placed_boxes.push(gate.footprint_box_mm());
            compounds.push(gate);
        }
        SettlementTier::SatelliteTown => {
            // 1. Commercial Market Hall
            let (mx, mz) = find_clear_pad_slot(
                seed,
                -24_000,
                same_bank_z_sign * 42_000,
                5_280,
                4_280,
                3_500,
                flagship_box,
                planters,
                &annexes,
                &placed_boxes,
            );
            let market = build_two_room_compound(
                0,
                seed,
                ClusterBuildingKind::CommercialMarketHall,
                format!("{} Commercial Market Hall", seed.region_name_en),
                format!("{}市集商肆", seed.region_name_zh),
                mx,
                mz,
                CutawayRoomRole::MarketStallHall,
                CutawayRoomRole::TreasuryVault,
                [
                    ps(PropKind::ServingCounter, "Market Tally Counter", "市集货柜"),
                    ps(
                        PropKind::ClothBoltRack,
                        "Silk & Cloth Bolt Rack",
                        "绸缎布匹架",
                    ),
                    ps(PropKind::TeaTable, "Town Trader Desk", "商客洽谈案"),
                ],
                [
                    ps(
                        PropKind::GranarySackStack,
                        "Wholesale Grain Sacks",
                        "趸卖粮垛",
                    ),
                    ps(PropKind::TimberCrate, "Dry-Goods Crate", "杂货商箱"),
                    ps(PropKind::CargoBale, "Wrapped Commodity Bale", "打包商货"),
                ],
            );
            placed_boxes.push(market.footprint_box_mm());
            compounds.push(market);

            // 2. Artisan Workshop
            let (wx, wz) = find_clear_pad_slot(
                seed,
                26_000,
                same_bank_z_sign * 42_000,
                5_280,
                4_280,
                3_500,
                flagship_box,
                planters,
                &annexes,
                &placed_boxes,
            );
            let workshop = build_two_room_compound(
                1,
                seed,
                ClusterBuildingKind::ArtisanWorkshop,
                format!("{} Artisan Guild Workshop", seed.region_name_en),
                format!("{}百工精作坊", seed.region_name_zh),
                wx,
                wz,
                CutawayRoomRole::CraftWorkshop,
                CutawayRoomRole::CraftWorkshop,
                [
                    ps(PropKind::ForgeAnvil, "Master Artisan Bench", "百工铁砧台"),
                    ps(PropKind::WaterCistern, "Workshop Quench Vat", "工坊浸料缸"),
                    ps(
                        PropKind::HerbDryingRack,
                        "Finished Goods Drying Rack",
                        "成品晾晒架",
                    ),
                ],
                [
                    ps(PropKind::AlchemyFurnace, "Artisan Assay Kiln", "工坊窑炉"),
                    ps(PropKind::TimberCrate, "Raw Material Crate", "原料木箱"),
                    ps(
                        PropKind::FirewoodStack,
                        "Charcoal & Fuel Stack",
                        "工坊薪炭垛",
                    ),
                ],
            );
            placed_boxes.push(workshop.footprint_box_mm());
            compounds.push(workshop);

            // 3. Segmented Townhome & Inn Quarters (Parlor + Kitchen + Washroom + Bedroom)
            let (rx, rz) = find_clear_pad_slot(
                seed,
                0,
                same_bank_z_sign * 56_000,
                6_140,
                4_840,
                3_500,
                flagship_box,
                planters,
                &annexes,
                &placed_boxes,
            );
            let quarters = build_segmented_residential_compound(
                2,
                seed,
                ClusterBuildingKind::TownhomeInnQuarters,
                format!("{} Townhome & Inn Quarters", seed.region_name_en),
                format!("{}坊市客舍民居", seed.region_name_zh),
                rx,
                rz,
                false,
            );
            placed_boxes.push(quarters.footprint_box_mm());
            compounds.push(quarters);
        }
        SettlementTier::MarketVillage
        | SettlementTier::ResourceHamlet
        | SettlementTier::WaystationPost => {
            // 1. Segmented 1F Courtyard Homestead (Parlor + Kitchen + Washroom + Bedroom)
            let (hx, hz) = find_clear_pad_slot(
                seed,
                -20_000,
                same_bank_z_sign * 44_000,
                6_140,
                4_840,
                3_500,
                flagship_box,
                planters,
                &annexes,
                &placed_boxes,
            );
            let homestead = build_segmented_residential_compound(
                0,
                seed,
                ClusterBuildingKind::CourtyardHomestead,
                format!("{} Courtyard Homestead", seed.region_name_en),
                format!("{}农舍合院", seed.region_name_zh),
                hx,
                hz,
                false,
            );
            placed_boxes.push(homestead.footprint_box_mm());
            compounds.push(homestead);

            // 2. Primary Resource / Post Facility (granary/kiln/dock/tea terrace/post stable)
            let (fx, fz) = find_clear_pad_slot(
                seed,
                22_000,
                same_bank_z_sign * 44_000,
                5_280,
                4_280,
                3_500,
                flagship_box,
                planters,
                &annexes,
                &placed_boxes,
            );
            let (fac_en, fac_zh, p0, p1) = match tier {
                SettlementTier::WaystationPost => (
                    format!("{} Courier Stable & Ration Store", seed.region_name_en),
                    format!("{}驿厩粮械房", seed.region_name_zh),
                    [
                        ps(PropKind::CargoBale, "Saddle & Hay Bale", "驿马草料捆"),
                        ps(
                            PropKind::WaterCistern,
                            "Horse Watering Trough",
                            "饮马石水槽",
                        ),
                        ps(PropKind::WeaponRack, "Escort Spear Rack", "驿卒护卫架"),
                    ],
                    [
                        ps(
                            PropKind::GranarySackStack,
                            "Ration Grain Sacks",
                            "军驿粮袋垛",
                        ),
                        ps(PropKind::TimberCrate, "Relay Mail Seal Chest", "急递封箱"),
                        ps(PropKind::OilPressVat, "Beacon Oil Vessel", "烽燧油缸"),
                    ],
                ),
                SettlementTier::ResourceHamlet => (
                    format!("{} Extraction Yard & Granary", seed.region_name_en),
                    format!("{}营生作场粮栈", seed.region_name_zh),
                    [
                        ps(
                            PropKind::WaterCistern,
                            "Brine / Wash Settling Vat",
                            "澄浆蓄水缸",
                        ),
                        ps(PropKind::ForgeAnvil, "Tool Repair Anvil", "农矿修具砧"),
                        ps(PropKind::FirewoodStack, "Kiln & Hearth Timber", "作场柴垛"),
                    ],
                    [
                        ps(
                            PropKind::GranarySackStack,
                            "Harvest Export Sacks",
                            "土产粮袋垛",
                        ),
                        ps(PropKind::TimberCrate, "Bulk Commodity Crate", "外运货箱"),
                        ps(PropKind::CargoBale, "Bundled Raw Material", "原料捆包"),
                    ],
                ),
                _ => (
                    format!("{} Village Granary & Tea Shed", seed.region_name_en),
                    format!("{}乡里粮仓茶棚", seed.region_name_zh),
                    [
                        ps(PropKind::TeaTable, "Village Tea Bench", "村口品茗桌"),
                        ps(
                            PropKind::TeaKettleStove,
                            "Mountain Spring Stove",
                            "乡里茶灶",
                        ),
                        ps(
                            PropKind::HerbDryingRack,
                            "Tea & Herb Drying Rack",
                            "山茶晾晒架",
                        ),
                    ],
                    [
                        ps(
                            PropKind::GranarySackStack,
                            "Communal Reserve Grain",
                            "义仓粮袋垛",
                        ),
                        ps(PropKind::TimberCrate, "Market Produce Crate", "山货木箱"),
                        ps(PropKind::WineJar, "Village Brew Jar", "村酿米酒坛"),
                    ],
                ),
            };
            let facility = build_two_room_compound(
                1,
                seed,
                ClusterBuildingKind::PrimaryResourceFacility,
                fac_en,
                fac_zh,
                fx,
                fz,
                CutawayRoomRole::ResourceFacility,
                CutawayRoomRole::ResourceFacility,
                p0,
                p1,
            );
            placed_boxes.push(facility.footprint_box_mm());
            compounds.push(facility);
        }
    }

    // Build tier-authentic paved street grid & plazas linking flagship -> compounds
    let mut street_grid = Vec::new();
    let (primary_street_kind, street_w, plaza_kind, plaza_zh) = match tier {
        SettlementTier::Metropolis => (
            MacroStreetKind::ArterialAvenue,
            3_800,
            MacroStreetKind::CivicPlaza,
            "大府仪门广场",
        ),
        SettlementTier::SatelliteTown => (
            MacroStreetKind::MarketStreet,
            3_200,
            MacroStreetKind::CivicPlaza,
            "县镇市集广场",
        ),
        _ => (
            MacroStreetKind::WardLane,
            2_400,
            MacroStreetKind::ThreshingWellPlaza,
            "乡里晒谷井坪",
        ),
    };
    let flag_cx = (flagship_box.0 + flagship_box.1) / 2;
    let flag_plaza_z = if same_bank_z_sign < 0 {
        flagship_box.2 - 2_800
    } else {
        flagship_box.3 + 2_800
    };
    let mut next_seg = 0u8;
    street_grid.push(MacroStreetSegment {
        segment_id: next_seg,
        kind: plaza_kind,
        label_zh: plaza_zh.to_owned(),
        min_x_mm: flag_cx - 4_600,
        max_x_mm: flag_cx + 4_600,
        min_z_mm: flag_plaza_z - 2_000,
        max_z_mm: flag_plaza_z + 2_000,
        width_mm: 4_000,
    });
    next_seg += 1;

    let half_w = street_w / 2;
    for comp in &compounds {
        let comp_edge_z = if comp.center_z_mm < flag_plaza_z {
            comp.footprint_max_z_mm + 1_200
        } else {
            comp.footprint_min_z_mm - 1_200
        };
        // Orthogonal East-West avenue strip of exact `street_w` width
        if (comp.center_x_mm - flag_cx).abs() >= 1_500 {
            street_grid.push(MacroStreetSegment {
                segment_id: next_seg,
                kind: primary_street_kind,
                label_zh: format!("{}横街", comp.name_zh),
                min_x_mm: flag_cx.min(comp.center_x_mm) - half_w,
                max_x_mm: flag_cx.max(comp.center_x_mm) + half_w,
                min_z_mm: flag_plaza_z - half_w,
                max_z_mm: flag_plaza_z + half_w,
                width_mm: street_w,
            });
            next_seg += 1;
        }
        // Orthogonal North-South spur strip of exact `street_w` width
        if (comp_edge_z - flag_plaza_z).abs() >= 1_500 {
            street_grid.push(MacroStreetSegment {
                segment_id: next_seg,
                kind: primary_street_kind,
                label_zh: format!("{}纵巷", comp.name_zh),
                min_x_mm: comp.center_x_mm - half_w,
                max_x_mm: comp.center_x_mm + half_w,
                min_z_mm: flag_plaza_z.min(comp_edge_z),
                max_z_mm: flag_plaza_z.max(comp_edge_z),
                width_mm: street_w,
            });
            next_seg += 1;
        }
    }

    // Place potable well + night lanterns (+ utility latrine for SatelliteTowns) strictly obstacle-free
    let mut civic_utilities = Vec::new();
    let mut utility_boxes = placed_boxes.clone();
    let mut next_util = 0u8;

    let mut add_utility =
        |kind: PropKind, label_en: &str, label_zh: &str, pref_dx: i32, pref_dz: i32| {
            let (hw, hd) = interior_prop_half_extents_mm(kind);
            let (ux, uz) = find_clear_pad_slot(
                seed,
                pref_dx,
                pref_dz,
                hw,
                hd,
                2_000,
                flagship_box,
                planters,
                &annexes,
                &utility_boxes,
            );
            utility_boxes.push((ux - hw, ux + hw, uz - hd, uz + hd));
            civic_utilities.push(MacroUtilityFixture {
                fixture_id: next_util,
                kind,
                label_en: label_en.to_owned(),
                label_zh: label_zh.to_owned(),
                x_mm: ux,
                y_mm: seed.base_elev_mm,
                z_mm: uz,
                half_w_mm: hw,
                half_d_mm: hd,
                yaw_u16: 0,
            });
            next_util += 1;
        };

    // Dedicated potable well near residential / plaza core on the dry civic bank
    add_utility(
        PropKind::StoneWell,
        "Neighborhood Potable Stone Well",
        "坊里青石古井",
        0,
        same_bank_z_sign * 30_000,
    );
    // Night lanterns flanking arterial / market / plaza approaches on the dry civic bank
    let lantern_prefs: [(i32, i32); 4] = [
        (-16_000, same_bank_z_sign * 28_000),
        (16_000, same_bank_z_sign * 28_000),
        (-16_000, same_bank_z_sign * 48_000),
        (16_000, same_bank_z_sign * 48_000),
    ];
    let lantern_count = match tier {
        SettlementTier::Metropolis => 4,
        SettlementTier::SatelliteTown => 3,
        _ => 2,
    };
    let lantern_kind = if tier == SettlementTier::Metropolis {
        PropKind::StreetLantern
    } else {
        PropKind::StoneLantern
    };
    for (idx, &(ldx, ldz)) in lantern_prefs[..lantern_count].iter().enumerate() {
        add_utility(
            lantern_kind,
            &format!("Urban Night Lantern #{}", idx + 1),
            &format!("街坊夜灯{}", idx + 1),
            ldx,
            ldz,
        );
    }
    if tier == SettlementTier::SatelliteTown {
        add_utility(
            PropKind::TimberLatrineStall,
            "Market Quarter Utility Latrine",
            "市坊便民净房",
            28_000,
            same_bank_z_sign * 28_000,
        );
    }

    (compounds, street_grid, civic_utilities)
}

/// Per-city W20-6 20 cm grid flood-fill reachability, overlap, corridor & tier-morphology audit.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct MacroUrbanClusterAudit {
    pub region: WorldRegionId,
    pub region_name_en: String,
    pub tier: SettlementTier,
    pub morphology: UrbanMorphologyKind,
    pub storeys: u8,
    pub compound_count: usize,
    pub total_rooms_all_buildings: usize,
    pub min_floor_reachability_bps: u32,
    pub min_corridor_width_mm: i32,
    pub sealed_props: usize,
    pub overlaps: usize,
    pub stair_defects: usize,
    pub passed: bool,
    pub defects: Vec<String>,
}

/// Master W20-6 report spanning all 18 outer macro cities.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct W20TieredClustersAuditReport {
    pub cities_total: usize,
    pub cities_passed: usize,
    pub distinct_morphologies: usize,
    pub total_sealed_props: usize,
    pub total_overlaps: usize,
    pub min_floor_reachability_bps: u32,
    pub min_corridor_width_mm: i32,
    pub city_audits: Vec<MacroUrbanClusterAudit>,
    pub all_passed: bool,
}

/// Pure-integer 20 cm (`200 mm`) grid BFS flood-fill (`r = 350 mm`) verifying floor reachability
/// (`>= 95%`) and zero sealed/unreachable solid props across one connected floor level.
fn flood_fill_floor_level(
    rooms: &[&CutawayRoomSpec],
    doorways: &[&CutawayDoorway],
    props: &[&InteriorPropPlacement],
    extra_seed_points: &[(u8, i32, i32)],
) -> (u32, usize, i32) {
    if rooms.is_empty() {
        return (10_000, 0, MIN_DOORWAY_WIDTH_MM);
    }

    let mut min_corridor_mm = i32::MAX;
    for d in doorways {
        min_corridor_mm = min_corridor_mm.min(d.width_mm);
    }

    // Build per-room 20 cm grids
    struct RoomGrid {
        room_id: u8,
        min_x: i32,
        min_z: i32,
        nx: usize,
        nz: usize,
        walkable: Vec<bool>,
        visited: Vec<bool>,
    }

    let mut grids: Vec<RoomGrid> = Vec::with_capacity(rooms.len());
    let mut total_walkable = 0usize;

    for r in rooms {
        let nx = ((r.max_x_mm - r.min_x_mm) / FLOOD_CELL_MM).max(1) as usize;
        let nz = ((r.max_z_mm - r.min_z_mm) / FLOOD_CELL_MM).max(1) as usize;
        let mut walkable = vec![false; nx * nz];

        for iz in 0..nz {
            let cz = r.min_z_mm + (iz as i32) * FLOOD_CELL_MM + FLOOD_CELL_MM / 2;
            for ix in 0..nx {
                let cx = r.min_x_mm + (ix as i32) * FLOOD_CELL_MM + FLOOD_CELL_MM / 2;
                let inside_walls = cx >= r.min_x_mm + FLOOD_ACTOR_RADIUS_MM
                    && cx <= r.max_x_mm - FLOOD_ACTOR_RADIUS_MM
                    && cz >= r.min_z_mm + FLOOD_ACTOR_RADIUS_MM
                    && cz <= r.max_z_mm - FLOOD_ACTOR_RADIUS_MM;
                if !inside_walls {
                    continue;
                }
                let blocked_by_prop = props.iter().any(|p| {
                    p.is_solid
                        && p.room_id == r.room_id
                        && (cx - p.x_mm).abs() < p.half_w_mm + FLOOD_ACTOR_RADIUS_MM
                        && (cz - p.z_mm).abs() < p.half_d_mm + FLOOD_ACTOR_RADIUS_MM
                });
                if !blocked_by_prop {
                    walkable[iz * nx + ix] = true;
                    total_walkable += 1;
                }
            }
        }
        grids.push(RoomGrid {
            room_id: r.room_id,
            min_x: r.min_x_mm,
            min_z: r.min_z_mm,
            nx,
            nz,
            walkable,
            visited: vec![false; nx * nz],
        });
    }

    let seed_point_into_room = |grids: &mut [RoomGrid],
                                queue: &mut VecDeque<(usize, usize, usize)>,
                                room_id: u8,
                                px: i32,
                                pz: i32| {
        let Some(gi) = grids.iter().position(|g| g.room_id == room_id) else {
            return;
        };
        let g = &mut grids[gi];
        let mut best: Option<(i64, usize, usize)> = None;
        for iz in 0..g.nz {
            let cz = g.min_z + (iz as i32) * FLOOD_CELL_MM + FLOOD_CELL_MM / 2;
            for ix in 0..g.nx {
                if !g.walkable[iz * g.nx + ix] {
                    continue;
                }
                let cx = g.min_x + (ix as i32) * FLOOD_CELL_MM + FLOOD_CELL_MM / 2;
                let dx = i64::from(cx - px);
                let dz = i64::from(cz - pz);
                let d2 = dx * dx + dz * dz;
                if d2 <= 900 * 900 && best.is_none_or(|(bd, _, _)| d2 < bd) {
                    best = Some((d2, ix, iz));
                }
            }
        }
        if let Some((_, ix, iz)) = best {
            let idx = iz * g.nx + ix;
            if !g.visited[idx] {
                g.visited[idx] = true;
                queue.push_back((gi, ix, iz));
            }
        }
    };

    let mut queue: VecDeque<(usize, usize, usize)> = VecDeque::new();
    for d in doorways {
        if d.from_room_id.is_none() && d.width_mm >= MIN_DOORWAY_WIDTH_MM {
            seed_point_into_room(
                &mut grids,
                &mut queue,
                d.to_room_id,
                d.center_x_mm,
                d.center_z_mm,
            );
        }
    }
    for &(rid, sx, sz) in extra_seed_points {
        seed_point_into_room(&mut grids, &mut queue, rid, sx, sz);
    }

    // Standard 4-connected BFS with doorway transitions whenever BFS reaches a room's doorway threshold
    let mut visited_count = 0usize;
    while let Some((gi, ix, iz)) = queue.pop_front() {
        visited_count += 1;
        let (rid, cx, cz, nx, nz) = {
            let g = &grids[gi];
            (
                g.room_id,
                g.min_x + (ix as i32) * FLOOD_CELL_MM + FLOOD_CELL_MM / 2,
                g.min_z + (iz as i32) * FLOOD_CELL_MM + FLOOD_CELL_MM / 2,
                g.nx,
                g.nz,
            )
        };
        let neighbors = [
            (ix.wrapping_sub(1), iz),
            (ix + 1, iz),
            (ix, iz.wrapping_sub(1)),
            (ix, iz + 1),
        ];
        for (nix, niz) in neighbors {
            if nix < nx && niz < nz {
                let idx = niz * nx + nix;
                if grids[gi].walkable[idx] && !grids[gi].visited[idx] {
                    grids[gi].visited[idx] = true;
                    queue.push_back((gi, nix, niz));
                }
            }
        }
        // Traverse connecting doorways whose threshold sits within 900 mm of this reachable cell
        for d in doorways {
            if d.width_mm < MIN_DOORWAY_WIDTH_MM {
                continue;
            }
            let other_rid = match d.from_room_id {
                Some(a) if a == rid => Some(d.to_room_id),
                Some(a) if d.to_room_id == rid => Some(a),
                _ => None,
            };
            if let Some(target_rid) = other_rid {
                let dx = i64::from(cx - d.center_x_mm);
                let dz = i64::from(cz - d.center_z_mm);
                if dx * dx + dz * dz <= 900 * 900 {
                    seed_point_into_room(
                        &mut grids,
                        &mut queue,
                        target_rid,
                        d.center_x_mm,
                        d.center_z_mm,
                    );
                }
            }
        }
    }

    // Check every solid prop has >= 1 reachable walkable cell within 750 mm of its AABB
    let mut sealed_props = 0usize;
    for p in props {
        if !p.is_solid {
            continue;
        }
        let Some(g) = grids.iter().find(|g| g.room_id == p.room_id) else {
            sealed_props += 1;
            continue;
        };
        let mut reachable_adj = false;
        for iz in 0..g.nz {
            let cz = g.min_z + (iz as i32) * FLOOD_CELL_MM + FLOOD_CELL_MM / 2;
            let gap_z = ((cz - p.z_mm).abs() - p.half_d_mm).max(0);
            if gap_z > 750 {
                continue;
            }
            for ix in 0..g.nx {
                if !g.visited[iz * g.nx + ix] {
                    continue;
                }
                let cx = g.min_x + (ix as i32) * FLOOD_CELL_MM + FLOOD_CELL_MM / 2;
                let gap_x = ((cx - p.x_mm).abs() - p.half_w_mm).max(0);
                if gap_x <= 750
                    && i64::from(gap_x) * i64::from(gap_x) + i64::from(gap_z) * i64::from(gap_z)
                        <= 750 * 750
                {
                    reachable_adj = true;
                    break;
                }
            }
            if reachable_adj {
                break;
            }
        }
        if !reachable_adj {
            sealed_props += 1;
        }
    }

    let reach_bps = if total_walkable == 0 {
        0
    } else {
        ((visited_count as u64 * 10_000) / total_walkable as u64) as u32
    };
    if min_corridor_mm == i32::MAX {
        min_corridor_mm = MIN_DOORWAY_WIDTH_MM;
    }
    (reach_bps, sealed_props, min_corridor_mm)
}

/// Independently audits one outer macro city's full W20-6 tiered urban cluster plan:
/// 20 cm flood-fill reachability (`>= 95%`), `0` sealed props, `0` building/annex/water/boss/crypt
/// overlaps, stair ergonomics (`<= 38 deg`), and crisp human-scale corridors (`>= 1.0 m`).
pub fn audit_macro_urban_cluster(interior: &MacroCityInterior) -> MacroUrbanClusterAudit {
    let mut defects = Vec::new();
    let mut min_reach_bps = 10_000u32;
    let mut min_corridor_mm = i32::MAX;
    let mut sealed_props = 0usize;
    let mut overlaps = 0usize;
    let mut stair_defects = 0usize;

    // 1. Flagship 1F 20 cm flood-fill
    let f1_rooms: Vec<&CutawayRoomSpec> = interior.rooms.iter().collect();
    let f1_doors: Vec<&CutawayDoorway> = interior.doorways.iter().collect();
    let f1_props: Vec<&InteriorPropPlacement> = interior.props.iter().collect();
    let (r1_bps, r1_sealed, r1_corr) = flood_fill_floor_level(&f1_rooms, &f1_doors, &f1_props, &[]);
    min_reach_bps = min_reach_bps.min(r1_bps);
    min_corridor_mm = min_corridor_mm.min(r1_corr);
    sealed_props += r1_sealed;
    if r1_bps < MIN_FLOOR_REACHABILITY_BPS {
        defects.push(format!(
            "Flagship 1F reachability {r1_bps} bps < {MIN_FLOOR_REACHABILITY_BPS}"
        ));
    }
    if r1_sealed > 0 {
        defects.push(format!("Flagship 1F has {r1_sealed} sealed prop(s)"));
    }

    // 2. Flagship 2F & stairs (when present)
    for st in &interior.stairs {
        if st.width_mm < 1_400
            || st.landing_clearance_mm < 1_200
            || st.slope_permille() > MAX_MACRO_STAIR_SLOPE_PERMILLE
        {
            stair_defects += 1;
            defects.push(format!(
                "Flagship stair {} ergonomics out of range (w={}, landing={}, slope={}‰)",
                st.label_en,
                st.width_mm,
                st.landing_clearance_mm,
                st.slope_permille()
            ));
        }
    }
    if !interior.upper_rooms.is_empty() {
        let u_rooms: Vec<&CutawayRoomSpec> = interior.upper_rooms.iter().collect();
        let u_doors: Vec<&CutawayDoorway> = interior.upper_doorways.iter().collect();
        let u_props: Vec<&InteriorPropPlacement> = interior.upper_props.iter().collect();
        let seeds: Vec<(u8, i32, i32)> = interior
            .stairs
            .iter()
            .map(|s| (s.to_room_id, s.end_x_mm, s.end_z_mm))
            .collect();
        let (ru_bps, ru_sealed, ru_corr) =
            flood_fill_floor_level(&u_rooms, &u_doors, &u_props, &seeds);
        min_reach_bps = min_reach_bps.min(ru_bps);
        min_corridor_mm = min_corridor_mm.min(ru_corr);
        sealed_props += ru_sealed;
        if ru_bps < MIN_FLOOR_REACHABILITY_BPS {
            defects.push(format!(
                "Flagship 2F reachability {ru_bps} bps < {MIN_FLOOR_REACHABILITY_BPS}"
            ));
        }
        if ru_sealed > 0 {
            defects.push(format!("Flagship 2F has {ru_sealed} sealed prop(s)"));
        }
    }

    // 3. Every cluster compound: 1F & 2F flood-fill, room/prop clearances, and pad overlap audit
    let flagship_box = (
        interior.footprint_min_x_mm,
        interior.footprint_max_x_mm,
        interior.footprint_min_z_mm,
        interior.footprint_max_z_mm,
    );
    let annexes = build_macro_civic_annexes_for_region(interior.region);
    let monument_box = (
        interior.anchor_x_mm - 9_000,
        interior.anchor_x_mm + 9_000,
        interior.anchor_z_mm - 9_000,
        interior.anchor_z_mm + 9_000,
    );
    let mut total_rooms_all = interior.rooms.len() + interior.upper_rooms.len();

    for (ci, comp) in interior.cluster_compounds.iter().enumerate() {
        total_rooms_all += comp.rooms.len();
        let cb = comp.footprint_box_mm();

        // Check pad clearances against flagship, monument, water, annexes, siblings
        if aabb_gap_2d(cb, flagship_box) < MACRO_CIVIC_ANNEX_CLEARANCE_MM {
            overlaps += 1;
            defects.push(format!(
                "Compound {} overlaps/crowds flagship hall",
                comp.code
            ));
        }
        if aabb_gap_2d(cb, monument_box) < MACRO_CIVIC_ANNEX_CLEARANCE_MM {
            overlaps += 1;
            defects.push(format!("Compound {} overlaps/crowds monument", comp.code));
        }
        for &(wx0, wx1, wz0, wz1) in macro_city_water_boxes_mm() {
            if aabb_gap_2d(cb, (wx0, wx1, wz0, wz1)) < MACRO_CIVIC_ANNEX_CLEARANCE_MM {
                overlaps += 1;
                defects.push(format!(
                    "Compound {} overlaps/crowds water plane",
                    comp.code
                ));
            }
        }
        for annex in &annexes {
            if aabb_gap_2d(cb, annex.footprint_box_mm()) < MACRO_CIVIC_ANNEX_CLEARANCE_MM {
                overlaps += 1;
                defects.push(format!(
                    "Compound {} overlaps annex {}",
                    comp.code, annex.code
                ));
            }
        }
        if let Some(boss) = crate::outer_bosses_crypts::outer_boss_spec_for_region(interior.region)
        {
            let edge_dist = crate::outer_bosses_crypts::point_to_aabb_dist_mm(
                boss.arena_center_x_mm,
                boss.arena_center_z_mm,
                cb.0,
                cb.1,
                cb.2,
                cb.3,
            );
            if edge_dist < boss.arena_clearance_radius_mm + MACRO_ANNEX_BOSS_CLEARANCE_MM {
                overlaps += 1;
                defects.push(format!(
                    "Compound {} intrudes on live M106 boss arena ({edge_dist} mm)",
                    comp.code
                ));
            }
        }
        if let Some(crypt) =
            crate::outer_bosses_crypts::secret_crypt_entrance_for_region(interior.region)
        {
            let ent_dist = crate::outer_bosses_crypts::point_to_aabb_dist_mm(
                crypt.entrance_x_mm,
                crypt.entrance_z_mm,
                cb.0,
                cb.1,
                cb.2,
                cb.3,
            );
            let exit_dist = crate::outer_bosses_crypts::point_to_aabb_dist_mm(
                crypt.exit_shortcut_x_mm,
                crypt.exit_shortcut_z_mm,
                cb.0,
                cb.1,
                cb.2,
                cb.3,
            );
            if ent_dist < MACRO_ANNEX_CRYPT_CLEARANCE_MM
                || exit_dist < MACRO_ANNEX_CRYPT_CLEARANCE_MM
            {
                overlaps += 1;
                defects.push(format!(
                    "Compound {} intrudes on live M106 crypt ({ent_dist}/{exit_dist} mm)",
                    comp.code
                ));
            }
        }
        for sib in &interior.cluster_compounds[(ci + 1)..] {
            if aabb_gap_2d(cb, sib.footprint_box_mm()) < MACRO_CIVIC_ANNEX_CLEARANCE_MM {
                overlaps += 1;
                defects.push(format!(
                    "Compound {} overlaps sibling {}",
                    comp.code, sib.code
                ));
            }
        }

        // Check 1F & 2F rooms inside this compound via 20 cm flood-fill
        for floor in 0..=1u8 {
            let fl_rooms: Vec<&CutawayRoomSpec> = comp
                .rooms
                .iter()
                .filter(|r| r.floor_level == floor)
                .collect();
            if fl_rooms.is_empty() {
                continue;
            }
            let fl_room_ids: Vec<u8> = fl_rooms.iter().map(|r| r.room_id).collect();
            let fl_doors: Vec<&CutawayDoorway> = comp
                .doorways
                .iter()
                .filter(|d| fl_room_ids.contains(&d.to_room_id))
                .collect();
            let fl_props: Vec<&InteriorPropPlacement> = comp
                .props
                .iter()
                .filter(|p| fl_room_ids.contains(&p.room_id))
                .collect();
            let seeds: Vec<(u8, i32, i32)> = if floor == 1 {
                comp.stairs
                    .iter()
                    .filter(|s| s.to_floor == 1)
                    .map(|s| (s.to_room_id, s.end_x_mm, s.end_z_mm))
                    .collect()
            } else {
                Vec::new()
            };
            let (bps, sealed, corr) =
                flood_fill_floor_level(&fl_rooms, &fl_doors, &fl_props, &seeds);
            min_reach_bps = min_reach_bps.min(bps);
            min_corridor_mm = min_corridor_mm.min(corr);
            sealed_props += sealed;
            if bps < MIN_FLOOR_REACHABILITY_BPS {
                defects.push(format!(
                    "Compound {} floor {floor} reachability {bps} bps < {MIN_FLOOR_REACHABILITY_BPS}",
                    comp.code
                ));
            }
            if sealed > 0 {
                defects.push(format!(
                    "Compound {} floor {floor} has {sealed} sealed prop(s)",
                    comp.code
                ));
            }
        }
        for st in &comp.stairs {
            if st.width_mm < 1_400
                || st.landing_clearance_mm < 1_200
                || st.slope_permille() > MAX_MACRO_STAIR_SLOPE_PERMILLE
            {
                stair_defects += 1;
                defects.push(format!(
                    "Compound {} stair {} ergonomics failed (slope={}‰)",
                    comp.code,
                    st.label_en,
                    st.slope_permille()
                ));
            }
        }
    }

    // 4. Street segments must meet human-scale width (`>= 2.0 m`) and utilities must never overlap buildings
    for st in &interior.street_grid {
        min_corridor_mm = min_corridor_mm.min(st.width_mm);
        if st.width_mm < MIN_HUMAN_CORRIDOR_MM {
            defects.push(format!(
                "Street {} width {} mm < {MIN_HUMAN_CORRIDOR_MM}",
                st.label_zh, st.width_mm
            ));
        }
    }
    for (ui, u) in interior.civic_utilities.iter().enumerate() {
        let ub = (
            u.x_mm - u.half_w_mm,
            u.x_mm + u.half_w_mm,
            u.z_mm - u.half_d_mm,
            u.z_mm + u.half_d_mm,
        );
        if aabb_gap_2d(ub, flagship_box) < 1_000 {
            overlaps += 1;
            defects.push(format!("Utility {} overlaps flagship", u.label_en));
        }
        for comp in &interior.cluster_compounds {
            if aabb_gap_2d(ub, comp.footprint_box_mm()) < 1_000 {
                overlaps += 1;
                defects.push(format!(
                    "Utility {} overlaps compound {}",
                    u.label_en, comp.code
                ));
            }
        }
        for other in &interior.civic_utilities[(ui + 1)..] {
            let ob = (
                other.x_mm - other.half_w_mm,
                other.x_mm + other.half_w_mm,
                other.z_mm - other.half_d_mm,
                other.z_mm + other.half_d_mm,
            );
            if aabb_gap_2d(ub, ob) < 1_000 {
                overlaps += 1;
                defects.push(format!(
                    "Utility {} overlaps utility {}",
                    u.label_en, other.label_en
                ));
            }
        }
    }

    if min_corridor_mm == i32::MAX {
        min_corridor_mm = 0;
    }

    let passed = defects.is_empty()
        && sealed_props == 0
        && overlaps == 0
        && stair_defects == 0
        && min_reach_bps >= MIN_FLOOR_REACHABILITY_BPS
        && min_corridor_mm >= MIN_HUMAN_CORRIDOR_MM;

    MacroUrbanClusterAudit {
        region: interior.region,
        region_name_en: interior.region_name_en.clone(),
        tier: interior.settlement_tier,
        morphology: interior.morphology,
        storeys: interior.max_storeys,
        compound_count: interior.cluster_compounds.len(),
        total_rooms_all_buildings: total_rooms_all,
        min_floor_reachability_bps: min_reach_bps,
        min_corridor_width_mm: min_corridor_mm,
        sealed_props,
        overlaps,
        stair_defects,
        passed,
        defects,
    }
}

/// Runs the complete W20-6 tiered urban cluster audit across all 18 outer macro hubs (`R14–R31`).
pub fn run_w20_tiered_clusters_audit() -> W20TieredClustersAuditReport {
    let interiors = build_all_macro_city_interiors();
    let city_audits: Vec<MacroUrbanClusterAudit> =
        interiors.iter().map(audit_macro_urban_cluster).collect();

    let mut seen_morph = [false; 6];
    for c in &city_audits {
        seen_morph[c.morphology as usize] = true;
    }
    let distinct_morphologies = seen_morph.iter().filter(|&&b| b).count();
    let cities_total = city_audits.len();
    let cities_passed = city_audits.iter().filter(|c| c.passed).count();
    let total_sealed_props = city_audits.iter().map(|c| c.sealed_props).sum();
    let total_overlaps = city_audits.iter().map(|c| c.overlaps).sum();
    let min_floor_reachability_bps = city_audits
        .iter()
        .map(|c| c.min_floor_reachability_bps)
        .min()
        .unwrap_or(0);
    let min_corridor_width_mm = city_audits
        .iter()
        .map(|c| c.min_corridor_width_mm)
        .min()
        .unwrap_or(0);

    let all_passed = cities_total == OUTER_MACRO_REGION_COUNT
        && cities_passed == OUTER_MACRO_REGION_COUNT
        && distinct_morphologies > 3
        && total_sealed_props == 0
        && total_overlaps == 0
        && min_floor_reachability_bps >= MIN_FLOOR_REACHABILITY_BPS
        && min_corridor_width_mm >= MIN_HUMAN_CORRIDOR_MM;

    W20TieredClustersAuditReport {
        cities_total,
        cities_passed,
        distinct_morphologies,
        total_sealed_props,
        total_overlaps,
        min_floor_reachability_bps,
        min_corridor_width_mm,
        city_audits,
        all_passed,
    }
}

#[cfg(test)]
mod w25_placement_tests {
    use super::*;

    #[test]
    fn w25_jingdezhen_bamboo_and_linan_hall_clear_roofs_doorways_and_causeway() {
        let interiors = build_all_macro_city_interiors();

        // 1. Jingdezhen Guild Hall courtyard bamboo planters stay well clear of walls, eaves & doorway!
        let jdz = interiors
            .iter()
            .find(|m| m.region == WorldRegionId::JingdezhenKiln)
            .expect("Jingdezhen macro interior");
        assert!(
            !jdz.courtyard_planters.is_empty(),
            "Jingdezhen Guild Hall must retain decorative courtyard planters"
        );
        let front_door = jdz
            .doorways
            .iter()
            .find(|d| d.from_room_id.is_none())
            .expect("Jingdezhen exterior doorway");
        for pl in &jdz.courtyard_planters {
            let min_x = pl.x_mm - pl.curb_half_w_mm;
            let max_x = pl.x_mm + pl.curb_half_w_mm;
            let min_z = pl.z_mm - pl.curb_half_d_mm;
            let max_z = pl.z_mm + pl.curb_half_d_mm;
            let out_x = if max_x <= jdz.footprint_min_x_mm {
                jdz.footprint_min_x_mm - max_x
            } else if min_x >= jdz.footprint_max_x_mm {
                min_x - jdz.footprint_max_x_mm
            } else {
                0
            };
            let out_z = if max_z <= jdz.footprint_min_z_mm {
                jdz.footprint_min_z_mm - max_z
            } else if min_z >= jdz.footprint_max_z_mm {
                min_z - jdz.footprint_max_z_mm
            } else {
                0
            };
            assert!(
                out_x.max(out_z) >= 1_500,
                "Jingdezhen planter {:?} too close to hall walls/eaves (clear_x={out_x}, clear_z={out_z})",
                pl
            );
            let door_dx = (pl.x_mm - front_door.center_x_mm).abs();
            let door_dz = (pl.z_mm - front_door.center_z_mm).abs();
            assert!(
                door_dx.max(door_dz) >= 1_900,
                "Jingdezhen planter clipped front doorway (dx={door_dx}, dz={door_dz})"
            );
        }

        // 2. Lin'an West Lake flagship hall sits strictly on dry south bank clearing CAUSEWAY, TERRACE, Pavilion & Roaster!
        let linan_hall = interiors
            .iter()
            .find(|m| m.region == WorldRegionId::LinanWestLake)
            .expect("Lin'an West Lake macro interior");
        let south_bank = crate::linan::BANKS[1].rect;
        assert!(
            linan_hall.footprint_min_x_mm >= south_bank.left
                && linan_hall.footprint_max_x_mm <= south_bank.right
                && linan_hall.footprint_min_z_mm >= south_bank.north
                && linan_hall.footprint_max_z_mm <= south_bank.south,
            "Lin'an hall [{},{} x {},{}] must sit strictly on dry south bank {:?}",
            linan_hall.footprint_min_x_mm,
            linan_hall.footprint_max_x_mm,
            linan_hall.footprint_min_z_mm,
            linan_hall.footprint_max_z_mm,
            south_bank
        );
        for (name, r) in [
            ("CAUSEWAY", crate::linan::CAUSEWAY.rect),
            ("TERRACE", crate::linan::TERRACE.rect),
        ] {
            let overlaps = linan_hall.footprint_max_x_mm > r.left
                && linan_hall.footprint_min_x_mm < r.right
                && linan_hall.footprint_max_z_mm > r.north
                && linan_hall.footprint_min_z_mm < r.south;
            assert!(
                !overlaps,
                "Lin'an flagship hall must not overlap {name} ({r:?})"
            );
        }
        assert!(
            linan_hall.footprint_min_z_mm >= crate::linan::Z + 22_000,
            "Lin'an flagship hall must sit strictly south of shoreline pavilion/roaster (min_z={})",
            linan_hall.footprint_min_z_mm
        );
    }
}
