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

/// Complete walkable multi-room cutaway flagship interior for one outer macro city (`R14–R31`).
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
    /// Two-room axial South-to-North hall + inner chamber (`12.56 m × 10.96 m` exterior).
    TwoRoomAxial,
    /// Three-room courtyard flagship: South grand hall + NW wing + NE wing (`14.96 m × 10.56 m`).
    ThreeRoomCourtyard,
    /// Two-room side-by-side twin-pavilion: West front hall + East inner workshop (`14.16 m × 7.76 m`).
    TwoRoomTwinPavilion,
}

impl FloorplanKind {
    const fn exterior_bounds_offset(self) -> (i32, i32, i32, i32) {
        match self {
            Self::TwoRoomAxial => (-6_280, 6_280, -5_080, 5_880),
            Self::ThreeRoomCourtyard => (-7_480, 7_480, -5_080, 5_480),
            Self::TwoRoomTwinPavilion => (-7_080, 7_080, -3_880, 3_880),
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
        building_offset_z_mm: 16_000,
        floorplan: FloorplanKind::ThreeRoomCourtyard,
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
        floorplan: FloorplanKind::ThreeRoomCourtyard,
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
        floorplan: FloorplanKind::TwoRoomAxial,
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
        floorplan: FloorplanKind::ThreeRoomCourtyard,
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
        floorplan: FloorplanKind::TwoRoomTwinPavilion,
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
        floorplan: FloorplanKind::TwoRoomAxial,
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
        floorplan: FloorplanKind::ThreeRoomCourtyard,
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
        floorplan: FloorplanKind::TwoRoomAxial,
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
        floorplan: FloorplanKind::ThreeRoomCourtyard,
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
        floorplan: FloorplanKind::TwoRoomTwinPavilion,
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
        floorplan: FloorplanKind::TwoRoomAxial,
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
        floorplan: FloorplanKind::ThreeRoomCourtyard,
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
        floorplan: FloorplanKind::TwoRoomTwinPavilion,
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
        floorplan: FloorplanKind::ThreeRoomCourtyard,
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
        floorplan: FloorplanKind::TwoRoomTwinPavilion,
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
        floorplan: FloorplanKind::TwoRoomAxial,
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
        floorplan: FloorplanKind::TwoRoomTwinPavilion,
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
        floorplan: FloorplanKind::ThreeRoomCourtyard,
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

fn build_city_from_seed(seed: &MacroCitySeed) -> MacroCityInterior {
    let bx = seed.anchor_x_mm + seed.building_offset_x_mm;
    let bz = seed.anchor_z_mm + seed.building_offset_z_mm;
    let floor_y_mm = seed.base_elev_mm + FLAGSHIP_PLINTH_MM;
    let (ox0, ox1, oz0, oz1) = seed.floorplan.exterior_bounds_offset();

    let mut rooms = Vec::new();
    let mut doorways = Vec::new();
    let mut props = Vec::new();
    let mut next_prop_id = 1u16;

    match seed.floorplan {
        FloorplanKind::TwoRoomAxial => {
            rooms.push(CutawayRoomSpec {
                room_id: 0,
                code: seed.room0_code.to_owned(),
                name_en: seed.room0_en.to_owned(),
                name_zh: seed.room0_zh.to_owned(),
                role: seed.room0_role,
                floor_level: 0,
                floor_y_mm,
                min_x_mm: bx - 6_000,
                max_x_mm: bx + 6_000,
                min_z_mm: bz + 400,
                max_z_mm: bz + 5_600,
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
                min_x_mm: bx - 6_000,
                max_x_mm: bx + 6_000,
                min_z_mm: bz - 4_800,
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
                center_z_mm: bz + 5_600,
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

            // Room 0 grounded props (clear of central N-S corridor x in [-1_250, +1_250]).
            let r0_slots: [(i32, i32, u16); 5] = [
                (-4_300, 2_100, 0),
                (-4_300, 4_200, 16_384),
                (4_300, 2_100, 32_768),
                (4_300, 4_200, 49_152),
                (-2_200, 3_100, 0),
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

            // Room 1 grounded props (West bay, East bay, and North centerpiece).
            let r1_slots: [(i32, i32, u16); 5] = [
                (-4_200, -3_400, 0),
                (-4_200, -1_200, 16_384),
                (0, -3_500, 0),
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
        FloorplanKind::ThreeRoomCourtyard => {
            rooms.push(CutawayRoomSpec {
                room_id: 0,
                code: seed.room0_code.to_owned(),
                name_en: seed.room0_en.to_owned(),
                name_zh: seed.room0_zh.to_owned(),
                role: seed.room0_role,
                floor_level: 0,
                floor_y_mm,
                min_x_mm: bx - 7_200,
                max_x_mm: bx + 7_200,
                min_z_mm: bz + 400,
                max_z_mm: bz + 5_200,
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
                min_x_mm: bx - 7_200,
                max_x_mm: bx - 140,
                min_z_mm: bz - 4_800,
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
                max_x_mm: bx + 7_200,
                min_z_mm: bz - 4_800,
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
                center_z_mm: bz + 5_200,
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
                center_x_mm: bx - 3_600,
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
                center_x_mm: bx + 3_600,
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
                center_z_mm: bz - 2_400,
                floor_y_mm,
                width_mm: 1_800,
                height_mm: 2_600,
            });

            // Room 0 grounded props (generous clearances from South entry & both wing doors).
            let r0_slots: [(i32, i32, u16); 5] = [
                (-5_900, 2_800, 16_384),
                (-2_200, 2_800, 0),
                (0, 2_300, 0),
                (2_200, 2_800, 0),
                (5_900, 2_800, 49_152),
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

            // Room 1 grounded props (West wing: clear of South wing door & East cloister door).
            let r1_slots: [(i32, i32, u16); 4] = [
                (-5_900, -3_600, 0),
                (-3_600, -3_700, 0),
                (-5_900, -1_400, 16_384),
                (-1_750, -4_050, 32_768),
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

            // Room 2 grounded props (East wing: symmetric mirror of Room 1).
            let r2_slots: [(i32, i32, u16); 4] = [
                (5_900, -3_600, 0),
                (3_600, -3_700, 0),
                (5_900, -1_400, 49_152),
                (1_750, -4_050, 32_768),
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
        FloorplanKind::TwoRoomTwinPavilion => {
            rooms.push(CutawayRoomSpec {
                room_id: 0,
                code: seed.room0_code.to_owned(),
                name_en: seed.room0_en.to_owned(),
                name_zh: seed.room0_zh.to_owned(),
                role: seed.room0_role,
                floor_level: 0,
                floor_y_mm,
                min_x_mm: bx - 6_800,
                max_x_mm: bx - 140,
                min_z_mm: bz - 3_600,
                max_z_mm: bz + 3_600,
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
                max_x_mm: bx + 6_800,
                min_z_mm: bz - 3_600,
                max_z_mm: bz + 3_600,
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
                center_x_mm: bx - 3_500,
                center_z_mm: bz + 3_600,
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

            // Room 0 grounded props (clear of South entry & East archway).
            let r0_slots: [(i32, i32, u16); 4] = [
                (-5_500, -2_300, 0),
                (-5_500, 1_300, 16_384),
                (-2_200, -2_300, 0),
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

            // Room 1 grounded props (clear of West archway at x = 0, z in [-1_150, +1_150]).
            let r1_slots: [(i32, i32, u16); 5] = [
                (5_400, -2_300, 0),
                (5_400, 0, 49_152),
                (5_400, 2_300, 32_768),
                (2_200, -2_300, 0),
                (2_200, 2_300, 32_768),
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
    const WALL_GAP_MM: i32 = 750;
    const DOOR_CLEAR_MM: i32 = 1_450;

    let entry = doorways
        .iter()
        .find(|d| d.from_room_id.is_none())
        .or_else(|| doorways.first());
    let (door_x, door_half_w) = entry.map_or(((fp_min_x + fp_max_x) / 2, 1_100), |d| {
        (d.center_x_mm, d.width_mm / 2)
    });
    let flank_dx = door_half_w + DOOR_CLEAR_MM + CURB_HALF_W_MM;
    let annexes = build_macro_civic_annexes_for_region(seed.region);

    let aabb_gap = |a: (i32, i32, i32, i32), b: (i32, i32, i32, i32)| -> i32 {
        let gx = (a.0 - b.1).max(b.0 - a.1).max(0);
        let gz = (a.2 - b.3).max(b.2 - a.3).max(0);
        gx.max(gz)
    };

    let candidate_valid = |cx: i32, cz: i32| -> bool {
        let pb = (
            cx - CURB_HALF_W_MM,
            cx + CURB_HALF_W_MM,
            cz - CURB_HALF_D_MM,
            cz + CURB_HALF_D_MM,
        );
        // Must clear outer hall footprint by >= 600 mm.
        if aabb_gap(pb, (fp_min_x, fp_max_x, fp_min_z, fp_max_z)) < 600 {
            return false;
        }
        // Must clear exterior doorway opening by >= 1_400 mm horizontally if on south facade.
        if let Some(d) = entry
            && (cz - d.center_z_mm).abs() < 3_000
        {
            let door_box = (
                d.center_x_mm - d.width_mm / 2,
                d.center_x_mm + d.width_mm / 2,
                d.center_z_mm - 200,
                d.center_z_mm + 200,
            );
            if aabb_gap(pb, door_box) < 1_400 {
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

    let south_z = fp_max_z + WALL_GAP_MM + CURB_HALF_D_MM;
    let south_bank_z = south_z + 1_500;
    let north_z = fp_min_z - WALL_GAP_MM - CURB_HALF_D_MM;
    let south_pair = [(door_x - flank_dx, south_z), (door_x + flank_dx, south_z)];
    let south_bank_pair = [
        (door_x - flank_dx, south_bank_z),
        (door_x + flank_dx, south_bank_z),
    ];
    let north_pair = [(door_x - flank_dx, north_z), (door_x + flank_dx, north_z)];
    let chosen_pair = if south_pair.iter().all(|&(cx, cz)| candidate_valid(cx, cz)) {
        south_pair
    } else if south_bank_pair
        .iter()
        .all(|&(cx, cz)| candidate_valid(cx, cz))
    {
        south_bank_pair
    } else if north_pair.iter().all(|&(cx, cz)| candidate_valid(cx, cz)) {
        north_pair
    } else {
        // Fallback: flank East/West facades mid-depth.
        let mid_z = (fp_min_z + fp_max_z) / 2;
        [
            (fp_min_x - WALL_GAP_MM - CURB_HALF_W_MM, mid_z),
            (fp_max_x + WALL_GAP_MM + CURB_HALF_W_MM, mid_z),
        ]
    };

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
