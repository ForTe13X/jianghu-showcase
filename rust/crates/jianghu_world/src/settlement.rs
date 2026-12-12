//! Procedural multi-district Northern Song *Yingzao Fashi* cutaway world compiler anchored at
//! Qinghe Town (`236 m × 236 m` dense playable zone inside the `2.82M km²` 23-circuit atlas).
//!
//! Includes 7 distinct contiguous districts/biomes and 4 seamless GTA-style cutaway buildings:
//! 0. `清河酒楼` (2-storey Winehouse: `酒楼大堂` + `听竹雅间`)
//! 1. `六扇门巡亭` (Six Doors Patrol Hall + outdoor martial training yard)
//! 2. `回春堂药坊` (Huichun Apothecary + medicinal herb garden)
//! 3. `玄铁打铁铺` (Xuantie Blacksmith Smithy + glowing brick forge hearth)
//!
//! Plus: `栖霞书院` lotus-pond scholar garden & octagonal gazebo, 3 canal bridges & timber cargo
//! docks with moored `wupeng chuan` sampan boats, 3-storey `清河更楼` watchtower landmark,
//! bamboo forest & ruined `paifang` shrine, golden wheat & terraced tea fields, raised terrain
//! mounds, 5-species mixed forest, and 360+ groundcover reed/fern/wildflower/grass clusters.

use jianghu_core::{RngService, RngStreamId};
use serde::{Deserialize, Serialize};

pub type BuildingId = u8;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum FloorStyle {
    FlagstoneStreet,
    CourtyardStone,
    ClaySettsLane,
    WarmPinePlank,
    OakParlorPlank,
    CeladonParlorTile,
    ConstableSlate,
    ForgeBrick,
    BridgeStone,
    BridgeTimber,
    GravelGarden,
    RiverApron,
    ManicuredLawn,
    WoodlandFloor,
    DirtTrail,
    FarmlandSoil,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum PropMaterial {
    Ceramic,
    LacquerWood,
    PaperScreen,
    Bamboo,
    IronBrazier,
    SilkLantern,
    TimberCrate,
    WeaponRack,
    TimberDoor,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum PropKind {
    WineJar,
    WineVat,
    TeaTable,
    WoodBench,
    ServingCounter,
    InkScreen,
    BambooClump,
    BronzeBrazier,
    HangingLantern,
    StreetLantern,
    TimberCrate,
    WeaponRack,
    DoorLeaf,
    StoneLantern,
    StallTable,
    WarDrum,
    ApothecaryCabinet,
    ForgeAnvil,
    TrainingDummy,
    ArcheryTarget,
    Haystack,
    MerchantCart,
    CargoBale,
    PowderKeg,
    InnBed,
}

impl PropKind {
    pub const fn material(self) -> PropMaterial {
        match self {
            Self::WineJar | Self::WineVat => PropMaterial::Ceramic,
            Self::TeaTable
            | Self::WoodBench
            | Self::ServingCounter
            | Self::StallTable
            | Self::WarDrum
            | Self::ApothecaryCabinet
            | Self::MerchantCart
            | Self::InnBed => PropMaterial::LacquerWood,
            Self::InkScreen => PropMaterial::PaperScreen,
            Self::BambooClump | Self::TrainingDummy => PropMaterial::Bamboo,
            Self::BronzeBrazier | Self::StoneLantern | Self::ForgeAnvil => {
                PropMaterial::IronBrazier
            }
            Self::HangingLantern | Self::StreetLantern => PropMaterial::SilkLantern,
            Self::TimberCrate
            | Self::ArcheryTarget
            | Self::Haystack
            | Self::CargoBale
            | Self::PowderKeg => PropMaterial::TimberCrate,
            Self::WeaponRack => PropMaterial::WeaponRack,
            Self::DoorLeaf => PropMaterial::TimberDoor,
        }
    }

    pub const fn max_hp(self) -> i16 {
        match self {
            Self::PowderKeg => 22,
            Self::WineJar | Self::HangingLantern => 28,
            Self::InkScreen | Self::BambooClump | Self::WoodBench | Self::ArcheryTarget => 36,
            Self::DoorLeaf | Self::Haystack | Self::CargoBale => 40,
            Self::TeaTable | Self::TimberCrate | Self::StallTable | Self::StreetLantern => 48,
            Self::TrainingDummy => 58,
            Self::WineVat | Self::WeaponRack | Self::BronzeBrazier | Self::MerchantCart => 64,
            Self::WarDrum => 78,
            Self::ApothecaryCabinet | Self::StoneLantern | Self::InnBed => 95,
            Self::ServingCounter => 110,
            Self::ForgeAnvil => 160,
        }
    }

    pub const fn radius_mm(self) -> i32 {
        match self {
            Self::WineJar => 320,
            Self::WineVat => 480,
            Self::TeaTable => 700,
            Self::WoodBench => 460,
            Self::ServingCounter => 950,
            Self::InkScreen => 820,
            Self::BambooClump => 420,
            Self::BronzeBrazier => 460,
            Self::HangingLantern | Self::StreetLantern => 280,
            Self::TimberCrate | Self::CargoBale => 480,
            Self::PowderKeg => 420,
            Self::WeaponRack => 660,
            Self::DoorLeaf => 800,
            Self::StoneLantern => 440,
            Self::StallTable => 820,
            Self::WarDrum => 620,
            Self::ApothecaryCabinet => 720,
            Self::ForgeAnvil => 520,
            Self::TrainingDummy => 380,
            Self::ArcheryTarget => 500,
            Self::Haystack => 880,
            Self::MerchantCart => 920,
            Self::InnBed => 840,
        }
    }

    pub const fn crime_heat_on_break(self) -> i32 {
        match self {
            Self::BambooClump | Self::TrainingDummy | Self::ArcheryTarget | Self::PowderKeg => 0,
            Self::TimberCrate | Self::WineJar | Self::Haystack | Self::CargoBale => 200,
            Self::WoodBench | Self::HangingLantern | Self::StreetLantern => 300,
            Self::TeaTable
            | Self::InkScreen
            | Self::StallTable
            | Self::WineVat
            | Self::MerchantCart => 460,
            Self::DoorLeaf | Self::ApothecaryCabinet | Self::InnBed => 600,
            Self::BronzeBrazier | Self::ServingCounter | Self::ForgeAnvil => 560,
            Self::WeaponRack | Self::WarDrum => 1_050,
            Self::StoneLantern => 400,
        }
    }

    pub const fn is_solid(self) -> bool {
        !matches!(self, Self::HangingLantern)
    }
}

#[derive(Clone, Debug)]
pub struct BuildingDef {
    pub id: BuildingId,
    pub name_zh: &'static str,
    pub district_zh: &'static str,
    pub banner_text: &'static str,
    pub min_x: i32,
    pub max_x: i32,
    pub min_z: i32,
    pub max_z: i32,
    pub wall_height_mm: i32,
    pub ridge_height_mm: i32,
    pub has_upper_gallery: bool,
    pub is_background_shell: bool,
    pub use_slate_roof: bool,
    pub has_forge_hearth: bool,
    pub roof_tint: [f32; 3],
    pub plaster_tint: [f32; 3],
    pub trim_tint: [f32; 3],
}

impl BuildingDef {
    #[inline]
    pub const fn contains_cutaway(&self, x_mm: i32, z_mm: i32) -> bool {
        if self.is_background_shell {
            return false;
        }
        x_mm >= self.min_x - 350
            && x_mm <= self.max_x + 350
            && z_mm >= self.min_z - 350
            && z_mm <= self.max_z + 950
    }
}

#[derive(Clone, Debug)]
pub struct RoomDef {
    pub building_id: BuildingId,
    pub name_zh: &'static str,
    pub min_x: i32,
    pub max_x: i32,
    pub min_z: i32,
    pub max_z: i32,
}

#[derive(Clone, Debug)]
pub struct UpperRoomDef {
    pub building_id: BuildingId,
    pub floor_level: u8,
    pub name_zh: &'static str,
    pub min_x: i32,
    pub max_x: i32,
    pub min_z: i32,
    pub max_z: i32,
}

#[derive(Clone, Copy, Debug)]
pub struct StairDef {
    pub building_id: BuildingId,
    pub min_x: i32,
    pub max_x: i32,
    pub min_z: i32,
    pub max_z: i32,
    pub from_floor: u8,
    pub to_floor: u8,
    pub base_y_mm: i32,
    pub top_y_mm: i32,
    /// Axis along which walking ascends: `0` = +X, `1` = -X, `2` = +Z, `3` = -Z.
    pub ascend_axis: u8,
}

#[derive(Clone, Debug)]
pub struct FloorZone {
    pub building_id: Option<BuildingId>,
    pub floor_level: u8,
    pub min_x: i32,
    pub max_x: i32,
    pub min_z: i32,
    pub max_z: i32,
    pub y_mm: i32,
    pub style: FloorStyle,
}

#[derive(Clone, Debug)]
pub struct WallDef {
    pub id: u16,
    pub building_id: Option<BuildingId>,
    pub floor_level: u8,
    pub base_y_mm: i32,
    pub min_x: i32,
    pub max_x: i32,
    pub min_z: i32,
    pub max_z: i32,
    pub height_mm: i32,
    pub cutaway_front: bool,
    pub is_partition: bool,
    pub has_lattice_window: bool,
    pub is_stone_parapet: bool,
    pub is_garden_wall: bool,
}

#[derive(Clone, Debug)]
pub struct StallDef {
    pub x_mm: i32,
    pub z_mm: i32,
    pub half_w_mm: i32,
    pub half_d_mm: i32,
    pub canopy_rgb: [f32; 3],
    pub stripe_rgb: [f32; 3],
    pub label: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TreeKind {
    Willow,
    Pine,
    Maple,
    Ginkgo,
    Birch,
}

#[derive(Clone, Debug)]
pub struct TreeDef {
    pub x_mm: i32,
    pub z_mm: i32,
    pub scale_bps: i32,
    pub kind: TreeKind,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GroundCoverKind {
    LawnTuft,
    RiverReed,
    WoodlandFern,
    WildflowerGold,
    WildflowerWhite,
    WildflowerIndigo,
    LotusPad,
    LotusBloom,
}

#[derive(Clone, Debug)]
pub struct GroundCoverDef {
    pub x_mm: i32,
    pub z_mm: i32,
    pub y_mm: i32,
    pub scale_bps: i32,
    pub yaw_u16: u16,
    pub kind: GroundCoverKind,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TerrainMoundStyle {
    MeadowKnoll,
    ForestRidge,
    LoessSlope,
    GardenBerm,
}

#[derive(Clone, Debug)]
pub struct TerrainMoundDef {
    pub x_mm: i32,
    pub z_mm: i32,
    pub rx_mm: i32,
    pub rz_mm: i32,
    pub height_mm: i32,
    pub style: TerrainMoundStyle,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CropStyle {
    GoldenWheat,
    TeaHedge,
    MedicinalHerb,
}

#[derive(Clone, Debug)]
pub struct CropPatchDef {
    pub min_x: i32,
    pub max_x: i32,
    pub min_z: i32,
    pub max_z: i32,
    pub style: CropStyle,
    pub rows: u8,
}

#[derive(Clone, Debug)]
pub struct BridgeDef {
    pub min_x: i32,
    pub max_x: i32,
    pub is_timber: bool,
}

#[derive(Clone, Debug)]
pub struct PierDef {
    pub min_x: i32,
    pub max_x: i32,
    pub min_z: i32,
    pub max_z: i32,
}

#[derive(Clone, Debug)]
pub struct BoatDef {
    pub x_mm: i32,
    pub z_mm: i32,
    pub yaw_u16: u16,
    pub phase: f32,
}

#[derive(Clone, Debug)]
pub struct PondDef {
    pub min_x: i32,
    pub max_x: i32,
    pub min_z: i32,
    pub max_z: i32,
}

#[derive(Clone, Debug)]
pub struct GazeboDef {
    pub x_mm: i32,
    pub z_mm: i32,
    pub radius_mm: i32,
}

#[derive(Clone, Debug)]
pub struct WatchtowerDef {
    pub x_mm: i32,
    pub z_mm: i32,
    pub half_span_mm: i32,
}

#[derive(Clone, Debug)]
pub struct LandmarkGateDef {
    pub x_mm: i32,
    pub z_mm: i32,
    pub yaw_u16: u16,
}

#[derive(Clone, Debug)]
pub struct RockDef {
    pub x_mm: i32,
    pub z_mm: i32,
    pub scale_bps: i32,
    pub yaw_u16: u16,
    pub is_taihu: bool,
}

#[derive(Clone, Debug)]
pub struct FenceDef {
    pub x0_mm: i32,
    pub z0_mm: i32,
    pub x1_mm: i32,
    pub z1_mm: i32,
    pub is_bamboo: bool,
}

#[derive(Clone, Debug)]
pub struct PropDef {
    pub id: u16,
    pub kind: PropKind,
    pub building_id: Option<BuildingId>,
    pub floor_level: u8,
    pub x_mm: i32,
    pub z_mm: i32,
    pub y_mm: i32,
    pub yaw_u16: u16,
    pub hp: i16,
    pub max_hp: i16,
    pub hit_flash: u8,
    pub is_destroyed: bool,
    pub width_mm: i32,
    pub depth_mm: i32,
}

#[derive(Clone, Debug)]
pub struct ColumnDef {
    pub building_id: Option<BuildingId>,
    pub floor_level: u8,
    pub base_y_mm: i32,
    pub x_mm: i32,
    pub z_mm: i32,
    pub height_mm: i32,
    pub radius_mm: i32,
    pub cutaway_front: bool,
}

#[derive(Clone, Debug)]
pub struct LanternLightDef {
    pub prop_id: u16,
    pub x_mm: i32,
    pub y_mm: i32,
    pub z_mm: i32,
    pub rgb: [f32; 3],
    pub intensity: f32,
    pub range_m: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct CurbStripDef {
    pub min_x: i32,
    pub max_x: i32,
    pub min_z: i32,
    pub max_z: i32,
    pub height_mm: i32,
    pub is_bollard: bool,
}

#[derive(Clone, Copy, Debug)]
pub struct PromenadeLampDef {
    pub x_mm: i32,
    pub z_mm: i32,
    pub y_mm: i32,
    pub emit_point_light: bool,
}

#[derive(Clone, Copy, Debug)]
pub struct PathSegmentDef {
    pub cx_mm: i32,
    pub cz_mm: i32,
    pub y_mm: i32,
    pub length_mm: i32,
    pub width_mm: i32,
    pub yaw_u16: u16,
    pub is_curbed: bool,
}

#[derive(Clone, Copy, Debug)]
pub struct CoveBankDef {
    pub cx_mm: i32,
    pub cz_mm: i32,
    pub rx_mm: i32,
    pub rz_mm: i32,
}

/// Deterministic ward policy flags (*fang* 坊 rules) governing freight routing, watch response & vibe.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DistrictPolicy {
    pub allow_heavy_carts: bool,
    pub pedestrian_priority: bool,
    pub curfew_night_watch: bool,
    pub artisan_smoke_tier: u8,
    pub six_doors_response_bps: u16,
    pub market_density_bps: u16,
}

#[derive(Clone, Debug)]
pub struct DistrictDef {
    pub id: &'static str,
    pub name_zh: &'static str,
    pub min_x: i32,
    pub max_x: i32,
    pub min_z: i32,
    pub max_z: i32,
    pub policy: DistrictPolicy,
}

impl DistrictDef {
    pub const fn policy_badge_zh(&self) -> &'static str {
        if !self.policy.allow_heavy_carts && self.policy.pedestrian_priority {
            "禁重车·步行"
        } else if self.policy.curfew_night_watch {
            "严巡·宵禁"
        } else if self.policy.artisan_smoke_tier >= 2 {
            "车马·工坊"
        } else if self.policy.market_density_bps >= 7_500 {
            "市井·车马"
        } else {
            "农桑·通衢"
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RaidSiteKind {
    Outpost,
    Fortress,
    UndergroundPalace,
}

#[derive(Clone, Debug)]
pub struct RaidSiteDef {
    pub kind: RaidSiteKind,
    pub name_zh: &'static str,
    pub subtitle_zh: &'static str,
    pub min_x: i32,
    pub max_x: i32,
    pub min_z: i32,
    pub max_z: i32,
    pub altar_x_mm: i32,
    pub altar_z_mm: i32,
}

#[derive(Clone, Debug)]
pub struct ChestDef {
    pub id: u8,
    pub provenance_zh: &'static str,
    pub label_zh: &'static str,
    pub x_mm: i32,
    pub z_mm: i32,
    pub yaw_u16: u16,
    pub min_stars: u8,
    pub is_imperial: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum WorldRegionId {
    #[default]
    QingheTown = 0,
    HerbValley = 1,
    SouthFishery = 2,
    NorthernFrontier = 3,
    /// Region 5: `武当山 · 紫霄仙观` — multi-tier sacred mountain Taoist martial sect requiring mountain ascent.
    WudangPeak = 4,
    /// Region 6: `汴京御街 · 樊楼坊市` — grand Northern Song imperial capital avenue & high-rise rooftop skyline.
    BianjingMetro = 5,
    /// Region 7: `听风悬城 · 绝壁雄关` — Stormveil-inspired 4-tier vertically interconnected cliffside Song citadel.
    WindcliffCitadel = 6,
}

impl WorldRegionId {
    pub const ALL: [Self; 7] = [
        Self::QingheTown,
        Self::HerbValley,
        Self::SouthFishery,
        Self::NorthernFrontier,
        Self::WudangPeak,
        Self::BianjingMetro,
        Self::WindcliffCitadel,
    ];

    #[inline]
    pub const fn from_u8(v: u8) -> Self {
        match v {
            1 => Self::HerbValley,
            2 => Self::SouthFishery,
            3 => Self::NorthernFrontier,
            4 => Self::WudangPeak,
            5 => Self::BianjingMetro,
            6 => Self::WindcliffCitadel,
            _ => Self::QingheTown,
        }
    }

    #[inline]
    pub const fn next(self) -> Self {
        Self::from_u8(((self as u8) + 1) % 7)
    }

    #[inline]
    pub const fn name_zh(self) -> &'static str {
        match self {
            Self::QingheTown => "清河镇",
            Self::HerbValley => "西山药谷",
            Self::SouthFishery => "南岸渔港",
            Self::NorthernFrontier => "北境关隘",
            Self::WudangPeak => "武当山",
            Self::BianjingMetro => "汴京御街",
            Self::WindcliffCitadel => "听风悬城",
        }
    }

    #[inline]
    pub const fn circuit_zh(self) -> &'static str {
        match self {
            Self::QingheTown => "京东东路 · 漕市",
            Self::HerbValley => "西山药谷 · 翠篁",
            Self::SouthFishery => "碧波苇荡 · 渔埠",
            Self::NorthernFrontier => "伏牛关隘 · 险寨",
            Self::WudangPeak => "京西南路 · 紫霄仙观",
            Self::BianjingMetro => "开封府 · 樊楼天街",
            Self::WindcliffCitadel => "河东路 · 绝壁雄关",
        }
    }

    #[inline]
    pub const fn atmosphere_tint_rgb(self) -> [f32; 3] {
        match self {
            Self::QingheTown => [1.0, 1.0, 1.0],
            Self::HerbValley => [0.92, 1.03, 0.96],
            Self::SouthFishery => [0.94, 1.01, 1.05],
            Self::NorthernFrontier => [1.06, 0.96, 0.89],
            Self::WudangPeak => [0.93, 0.99, 1.06],
            Self::BianjingMetro => [1.05, 0.99, 0.92],
            Self::WindcliffCitadel => [0.92, 0.96, 1.05],
        }
    }
}

#[derive(Clone, Debug)]
pub struct WaypostDef {
    pub region: WorldRegionId,
    pub name_zh: &'static str,
    pub x_mm: i32,
    pub z_mm: i32,
}

/// Gatherable wild herb, food material, or mineral ore node placed across the 4 Song regions.
#[derive(Clone, Copy, Debug)]
pub struct ResourceNodeDef {
    pub id: u8,
    /// Maps 1:1 to `jianghu_core::MaterialKind as u8`.
    pub material_u8: u8,
    pub region: WorldRegionId,
    pub x_mm: i32,
    pub z_mm: i32,
    pub y_mm: i32,
}

/// Interactive mechanical stone/bronze maze lever (`机关掣`) inside a stronghold labyrinth.
#[derive(Clone, Copy, Debug)]
pub struct MazeLeverDef {
    pub id: u8,
    pub building_id: BuildingId,
    pub label_zh: &'static str,
    pub x_mm: i32,
    pub z_mm: i32,
    pub y_mm: i32,
}

/// Retractable iron portcullis gate (`玄铁闸门`) sealing an inner stronghold vault until solved.
#[derive(Clone, Copy, Debug)]
pub struct MazeGateDef {
    pub id: u8,
    pub building_id: BuildingId,
    pub min_x: i32,
    pub max_x: i32,
    pub min_z: i32,
    pub max_z: i32,
    pub height_mm: i32,
}

/// Interactive historical Song-dynasty clue plinth (`勘察证物`) belonging to a multi-clue case chain.
#[derive(Clone, Copy, Debug)]
pub struct ClueNodeDef {
    pub id: u8,
    pub case_id: u8,
    pub title_zh: &'static str,
    pub summary_zh: &'static str,
    pub region: WorldRegionId,
    pub x_mm: i32,
    pub z_mm: i32,
    pub y_mm: i32,
    pub floor_level: u8,
}

/// Walkable elevated rocky mountain cliff terrace or metropolitan sky-gallery cornice bridge.
#[derive(Clone, Copy, Debug)]
pub struct TerrainPlatformDef {
    pub id: u8,
    pub name_zh: &'static str,
    pub region: WorldRegionId,
    pub min_x: i32,
    pub max_x: i32,
    pub min_z: i32,
    pub max_z: i32,
    pub top_y_mm: i32,
    pub style: FloorStyle,
    pub is_mountain_cliff: bool,
}

/// Walkable outdoor stepped stone mountain stairway linking cliff elevation tiers.
#[derive(Clone, Copy, Debug)]
pub struct TerrainRampDef {
    pub id: u8,
    pub min_x: i32,
    pub max_x: i32,
    pub min_z: i32,
    pub max_z: i32,
    pub base_y_mm: i32,
    pub top_y_mm: i32,
    /// `0 = +X`, `1 = -X`, `2 = +Z`, `3 = -Z`.
    pub ascend_axis: u8,
    pub step_count: u8,
}

/// Breakable upper-storey carved Song lattice window allowing mid-air `轻功破窗` entry into high-rises.
#[derive(Clone, Copy, Debug)]
pub struct BreakableWindowDef {
    pub id: u8,
    pub building_id: BuildingId,
    pub floor_level: u8,
    pub x_mm: i32,
    pub z_mm: i32,
    pub base_y_mm: i32,
    pub width_mm: i32,
    pub height_mm: i32,
    /// `true` = window lies along X wall (north/south facade); `false` = along Z wall (east/west).
    pub along_x: bool,
    pub inward_x: i8,
    pub inward_z: i8,
    pub is_broken: bool,
}

/// Cascading mountain cliff waterfall sheet (visual dressing for Wudang Peak tiers).
#[derive(Clone, Copy, Debug)]
pub struct WaterfallDef {
    pub x_mm: i32,
    pub z_mm: i32,
    pub top_y_mm: i32,
    pub bottom_y_mm: i32,
    pub width_mm: i32,
}

#[derive(Clone, Debug)]
pub struct SettlementScene {
    pub buildings: Vec<BuildingDef>,
    pub rooms: Vec<RoomDef>,
    pub upper_rooms: Vec<UpperRoomDef>,
    pub stairs: Vec<StairDef>,
    pub wayposts: Vec<WaypostDef>,
    pub resource_nodes: Vec<ResourceNodeDef>,
    pub maze_levers: Vec<MazeLeverDef>,
    pub maze_gates: Vec<MazeGateDef>,
    pub clue_nodes: Vec<ClueNodeDef>,
    pub terrain_platforms: Vec<TerrainPlatformDef>,
    pub terrain_ramps: Vec<TerrainRampDef>,
    pub breakable_windows: Vec<BreakableWindowDef>,
    pub waterfalls: Vec<WaterfallDef>,
    pub floors: Vec<FloorZone>,
    pub walls: Vec<WallDef>,
    pub columns: Vec<ColumnDef>,
    pub stalls: Vec<StallDef>,
    pub trees: Vec<TreeDef>,
    pub ground_cover: Vec<GroundCoverDef>,
    pub mounds: Vec<TerrainMoundDef>,
    pub crops: Vec<CropPatchDef>,
    pub bridges: Vec<BridgeDef>,
    pub piers: Vec<PierDef>,
    pub boats: Vec<BoatDef>,
    pub curbs: Vec<CurbStripDef>,
    pub promenade_lamps: Vec<PromenadeLampDef>,
    pub curved_paths: Vec<PathSegmentDef>,
    pub cove_banks: Vec<CoveBankDef>,
    pub districts: Vec<DistrictDef>,
    pub raid_sites: Vec<RaidSiteDef>,
    pub chests: Vec<ChestDef>,
    pub pond: PondDef,
    pub gazebos: Vec<GazeboDef>,
    pub watchtowers: Vec<WatchtowerDef>,
    pub gates: Vec<LandmarkGateDef>,
    pub rocks: Vec<RockDef>,
    pub fences: Vec<FenceDef>,
    pub props: Vec<PropDef>,
    pub lights: Vec<LanternLightDef>,
    pub canal_min_z: i32,
    pub canal_max_z: i32,
    pub arena_half_extent_mm: i32,
}

impl SettlementScene {
    pub fn build_qinghe(rng: &mut RngService) -> Self {
        let mut s = Self {
            buildings: Vec::new(),
            rooms: Vec::new(),
            upper_rooms: Vec::new(),
            stairs: Vec::new(),
            wayposts: Vec::new(),
            resource_nodes: Vec::new(),
            maze_levers: Vec::new(),
            maze_gates: Vec::new(),
            clue_nodes: Vec::new(),
            terrain_platforms: Vec::new(),
            terrain_ramps: Vec::new(),
            breakable_windows: Vec::new(),
            waterfalls: Vec::new(),
            floors: Vec::new(),
            walls: Vec::new(),
            columns: Vec::new(),
            stalls: Vec::new(),
            trees: Vec::new(),
            ground_cover: Vec::new(),
            mounds: Vec::new(),
            crops: Vec::new(),
            bridges: vec![
                BridgeDef {
                    min_x: -36_400,
                    max_x: -31_800,
                    is_timber: true,
                },
                BridgeDef {
                    min_x: -7_000,
                    max_x: -1_800,
                    is_timber: false,
                },
                BridgeDef {
                    min_x: 21_600,
                    max_x: 26_200,
                    is_timber: true,
                },
            ],
            piers: vec![
                PierDef {
                    min_x: 3_600,
                    max_x: 9_800,
                    min_z: 11_700,
                    max_z: 14_300,
                },
                PierDef {
                    min_x: -18_200,
                    max_x: -12_600,
                    min_z: 11_700,
                    max_z: 14_200,
                },
                PierDef {
                    min_x: 12_800,
                    max_x: 17_800,
                    min_z: 17_200,
                    max_z: 19_600,
                },
            ],
            // Moored pier/bank sampans tucked clear of the central z = 14.3..17.3 m cruising channel
            boats: vec![
                BoatDef {
                    x_mm: 12_600,
                    z_mm: 13_050,
                    yaw_u16: 650,
                    phase: 0.0,
                },
                BoatDef {
                    x_mm: -21_200,
                    z_mm: 13_050,
                    yaw_u16: 32_100,
                    phase: 1.7,
                },
                BoatDef {
                    x_mm: 36_400,
                    z_mm: 18_350,
                    yaw_u16: 64_900,
                    phase: 3.1,
                },
                BoatDef {
                    x_mm: -47_200,
                    z_mm: 18_350,
                    yaw_u16: 900,
                    phase: 4.4,
                },
                BoatDef {
                    x_mm: 9_800,
                    z_mm: 18_350,
                    yaw_u16: 33_100,
                    phase: 2.3,
                },
            ],
            curbs: Vec::new(),
            promenade_lamps: Vec::new(),
            curved_paths: Vec::new(),
            cove_banks: Vec::new(),
            districts: Self::default_districts(),
            pond: PondDef {
                min_x: 11_500,
                max_x: 27_500,
                min_z: 27_500,
                max_z: 40_500,
            },
            gazebos: vec![
                GazeboDef {
                    x_mm: 19_500,
                    z_mm: 34_000,
                    radius_mm: 3_300,
                },
                GazeboDef {
                    x_mm: -29_500,
                    z_mm: -19_000,
                    radius_mm: 2_800,
                },
            ],
            watchtowers: vec![WatchtowerDef {
                x_mm: 8_200,
                z_mm: -26_800,
                half_span_mm: 2_900,
            }],
            gates: vec![
                LandmarkGateDef {
                    x_mm: -13_800,
                    z_mm: 5_900,
                    yaw_u16: 16_384,
                },
                LandmarkGateDef {
                    x_mm: -4_400,
                    z_mm: 21_400,
                    yaw_u16: 0,
                },
                LandmarkGateDef {
                    x_mm: -20_800,
                    z_mm: -11_800,
                    yaw_u16: 0,
                },
                LandmarkGateDef {
                    x_mm: 19_500,
                    z_mm: 22_000,
                    yaw_u16: 0,
                },
            ],
            rocks: Vec::new(),
            fences: Vec::new(),
            props: Vec::new(),
            lights: Vec::new(),
            raid_sites: Vec::new(),
            chests: Vec::new(),
            canal_min_z: 11_800,
            canal_max_z: 19_600,
            arena_half_extent_mm: 168_000,
        };

        // =====================================================================
        // 1. BIOME BASE CARPETS & STREET / ALLEY / LAWN / TRAIL NETWORK
        // =====================================================================
        // Western bamboo woodland mossy forest floor
        s.floor(
            -108_000,
            -13_500,
            -82_000,
            10_600,
            3,
            FloorStyle::WoodlandFloor,
        );
        // Southwest deep forest litter zone (wolf pack biome)
        s.floor(
            -108_000,
            -34_000,
            20_600,
            96_000,
            3,
            FloorStyle::WoodlandFloor,
        );
        // Southeast manicured emerald scholar-garden lawn (*栖霞书院园林草坪*)
        s.floor(2_000, 56_000, 20_800, 62_000, 6, FloorStyle::ManicuredLawn);
        // Southern gentle meadow terrace lawn beside farmhouse (deer habitat)
        s.floor(-32_000, 1_500, 20_800, 46_000, 4, FloorStyle::ManicuredLawn);
        // Farmland cultivated dirt belts south-west of south road
        s.floor(-35_000, -9_500, 46_500, 72_000, 5, FloorStyle::FarmlandSoil);
        // Medicinal herb lawn behind Huichun Apothecary
        s.floor(
            22_000,
            44_000,
            -29_000,
            -14_000,
            6,
            FloorStyle::ManicuredLawn,
        );
        // Northeast outer woodland belt
        s.floor(
            54_000,
            108_000,
            -82_000,
            10_600,
            3,
            FloorStyle::WoodlandFloor,
        );
        s.floor(
            58_000,
            108_000,
            20_600,
            96_000,
            3,
            FloorStyle::WoodlandFloor,
        );

        // Grand east-west flagstone market street (spanning whole district fabric)
        s.floor(
            -106_000,
            106_000,
            1_200,
            10_600,
            14,
            FloorStyle::FlagstoneStreet,
        );
        // Riparian stone pedestrian aprons lining north & south canal quays
        s.floor(
            -106_000,
            106_000,
            10_600,
            12_100,
            28,
            FloorStyle::RiverApron,
        );
        s.floor(
            -106_000,
            106_000,
            19_300,
            20_900,
            28,
            FloorStyle::RiverApron,
        );
        // South grand post-road promenade across Qinghe stone bridge
        s.floor(
            -7_400,
            -1_400,
            20_800,
            104_000,
            14,
            FloorStyle::FlagstoneStreet,
        );
        // East-west south garden boulevard
        s.floor(
            -88_000,
            88_000,
            41_800,
            45_800,
            12,
            FloorStyle::ClaySettsLane,
        );
        // Secondary north-south lanes separating town blocks
        s.floor(6_200, 10_300, -74_000, 1_400, 12, FloorStyle::ClaySettsLane);
        s.floor(
            20_000,
            23_600,
            -64_000,
            1_400,
            12,
            FloorStyle::ClaySettsLane,
        );
        s.floor(
            42_500,
            46_200,
            -62_000,
            1_400,
            11,
            FloorStyle::ClaySettsLane,
        );
        // East-west northern artisan boulevard behind Winehouse & Yamen
        s.floor(
            -44_000,
            66_000,
            -23_200,
            -19_000,
            12,
            FloorStyle::ClaySettsLane,
        );
        // Scholar garden gravel loop walks connecting to lotus pond gazebo bridge
        s.floor(17_700, 21_300, 20_800, 27_700, 15, FloorStyle::GravelGarden);
        s.floor(2_800, 11_700, 32_600, 35_400, 15, FloorStyle::GravelGarden);
        s.floor(27_300, 39_500, 32_600, 35_400, 15, FloorStyle::GravelGarden);
        s.floor(17_700, 21_300, 40_200, 48_500, 15, FloorStyle::GravelGarden);
        // Stepping causeway linking south/north banks right into the lotus pond octagonal gazebo
        s.floor(
            18_100,
            20_900,
            27_300,
            40_700,
            115,
            FloorStyle::BridgeTimber,
        );
        // Dirt woodland footpaths winding into western bamboo forest & ruined shrine
        s.floor(-46_000, -13_500, -7_200, -4_200, 10, FloorStyle::DirtTrail);
        s.floor(-35_400, -32_800, -34_000, 10_800, 10, FloorStyle::DirtTrail);
        s.floor(-35_400, -32_800, 20_800, 56_000, 10, FloorStyle::DirtTrail);
        // Northern service courtyard behind Winehouse
        s.floor(
            -13_200,
            6_400,
            -19_200,
            -12_400,
            10,
            FloorStyle::CourtyardStone,
        );
        // Winehouse veranda deck apron
        s.floor(-12_800, 6_800, 300, 1_600, 36, FloorStyle::CourtyardStone);
        // Six Doors Yamen & outdoor martial training yard forecourt
        s.floor(
            10_200,
            20_200,
            -2_600,
            1_400,
            30,
            FloorStyle::ConstableSlate,
        );
        s.floor(
            10_300,
            20_200,
            -18_800,
            -10_400,
            18,
            FloorStyle::ConstableSlate,
        );
        // Apothecary & Smithy front lane apron
        s.floor(23_400, 42_500, -2_800, 1_400, 22, FloorStyle::ClaySettsLane);
        // Bamboo shrine gravel terrace west of Winehouse
        s.floor(
            -24_400,
            -13_800,
            -12_200,
            -200,
            12,
            FloorStyle::GravelGarden,
        );
        // Ruined shrine upper terrace further northwest
        s.floor(
            -34_200,
            -24_800,
            -23_600,
            -14_400,
            18,
            FloorStyle::CourtyardStone,
        );

        // --- Canal Bridges & Parapets (central crossing uses bespoke arched *Hongqiao* GLB) ---
        let bridges_copy = s.bridges.clone();
        for br in bridges_copy {
            if br.is_timber {
                s.floor(
                    br.min_x,
                    br.max_x,
                    11_600,
                    19_800,
                    190,
                    FloorStyle::BridgeTimber,
                );
                s.wall(
                    None,
                    br.min_x - 220,
                    br.min_x + 160,
                    11_600,
                    19_800,
                    880,
                    false,
                    false,
                    false,
                    true,
                    false,
                );
                s.wall(
                    None,
                    br.max_x - 160,
                    br.max_x + 220,
                    11_600,
                    19_800,
                    880,
                    false,
                    false,
                    false,
                    true,
                    false,
                );
                for &(lx, lz) in &[
                    (br.min_x, 11_950),
                    (br.max_x, 11_950),
                    (br.min_x, 19_450),
                    (br.max_x, 19_450),
                ] {
                    s.prop(None, PropKind::StoneLantern, lx, lz, 190, 0);
                }
            }
        }
        // Timber canal mooring piers
        let piers_copy = s.piers.clone();
        for pier in piers_copy {
            s.floor(
                pier.min_x,
                pier.max_x,
                pier.min_z,
                pier.max_z,
                120,
                FloorStyle::BridgeTimber,
            );
        }
        // Cargo stacks on mooring piers
        for &(px, pz, kind) in &[
            (4_500, 12_700, PropKind::TimberCrate),
            (5_500, 12_650, PropKind::CargoBale),
            (8_700, 12_850, PropKind::WineVat),
            (4_650, 13_600, PropKind::CargoBale),
            (-17_100, 12_650, PropKind::TimberCrate),
            (-16_100, 12_800, PropKind::WineVat),
            (-13_600, 12_750, PropKind::CargoBale),
            (13_800, 18_450, PropKind::WineJar),
            (16_600, 18_350, PropKind::TimberCrate),
        ] {
            s.prop(None, kind, px, pz, 120, 0);
        }

        // =====================================================================
        // 2. PLAYABLE SEAMLESS CUTAWAY BUILDINGS (4 FULL FURNISHED INTERIORS)
        // =====================================================================
        let t = 340;

        // --- Cutaway Building 0: 清河酒楼 (2-storey Flagship Winehouse: 大堂 + 听竹雅间) ---
        let inn = 0u8;
        s.buildings.push(BuildingDef {
            id: inn,
            name_zh: "清河酒楼",
            district_zh: "长街坊",
            banner_text: "清河酒楼",
            min_x: -12_000,
            max_x: 6_000,
            min_z: -12_500,
            max_z: 500,
            wall_height_mm: 3_450,
            ridge_height_mm: 6_350,
            has_upper_gallery: true,
            is_background_shell: false,
            use_slate_roof: false,
            has_forge_hearth: false,
            roof_tint: [0.30, 0.34, 0.40],
            plaster_tint: [0.92, 0.87, 0.77],
            trim_tint: [0.58, 0.15, 0.12],
        });
        s.rooms.push(RoomDef {
            building_id: inn,
            name_zh: "酒楼大堂",
            min_x: -12_000,
            max_x: 500,
            min_z: -12_500,
            max_z: 500,
        });
        s.rooms.push(RoomDef {
            building_id: inn,
            name_zh: "听竹雅间",
            min_x: 500,
            max_x: 6_000,
            min_z: -12_500,
            max_z: 500,
        });
        s.floor(-11_850, 500, -12_350, 350, 50, FloorStyle::WarmPinePlank);
        s.floor(500, 5_850, -12_350, 350, 55, FloorStyle::CeladonParlorTile);
        let h = 3_450;
        s.wall(
            Some(inn),
            -12_000,
            -6_000,
            -12_500,
            -12_500 + t,
            h,
            false,
            false,
            true,
            false,
            false,
        );
        s.wall(
            Some(inn),
            -3_000,
            6_000,
            -12_500,
            -12_500 + t,
            h,
            false,
            false,
            true,
            false,
            false,
        );
        s.wall(
            Some(inn),
            -12_000,
            -12_000 + t,
            -12_500,
            500,
            h,
            false,
            false,
            true,
            false,
            false,
        );
        s.wall(
            Some(inn),
            -12_000,
            -6_200,
            500 - t,
            500,
            h,
            true,
            false,
            true,
            false,
            false,
        );
        s.wall(
            Some(inn),
            -2_600,
            6_000,
            500 - t,
            500,
            h,
            true,
            false,
            true,
            false,
            false,
        );
        s.wall(
            Some(inn),
            6_000 - t,
            6_000,
            -12_500,
            500,
            h,
            true,
            false,
            true,
            false,
            false,
        );
        s.wall(
            Some(inn),
            380,
            620,
            -12_200,
            -8_200,
            2_850,
            true,
            true,
            false,
            false,
            false,
        );
        s.wall(
            Some(inn),
            380,
            620,
            -3_800,
            200,
            2_850,
            true,
            true,
            false,
            false,
            false,
        );
        s.prop_sized(
            Some(inn),
            PropKind::DoorLeaf,
            -5_300,
            340,
            50,
            0,
            1_720,
            200,
        );
        s.prop_sized(
            Some(inn),
            PropKind::DoorLeaf,
            -3_500,
            340,
            50,
            0,
            1_720,
            200,
        );
        for &cx in &[-11_900, -9_000, -6_200, -2_600, 500, 3_250, 5_900] {
            s.column(Some(inn), cx, -12_350, h + 150, 175, false);
            s.column(Some(inn), cx, 350, h + 150, 175, true);
        }
        for &cz in &[-8_200, -3_800] {
            s.column(Some(inn), -11_850, cz, h + 150, 175, false);
            s.column(Some(inn), 5_850, cz, h + 150, 175, true);
            s.column(Some(inn), 500, cz, 3_050, 145, true);
        }
        s.prop_with_light(
            Some(inn),
            PropKind::HangingLantern,
            -6_450,
            1_120,
            2_450,
            0,
            [1.0, 0.48, 0.20],
            95_000.0,
            11.0,
        );
        s.prop_with_light(
            Some(inn),
            PropKind::HangingLantern,
            -2_350,
            1_120,
            2_450,
            0,
            [1.0, 0.48, 0.20],
            95_000.0,
            11.0,
        );
        s.prop_sized(
            Some(inn),
            PropKind::ServingCounter,
            -9_200,
            -10_400,
            50,
            0,
            3_400,
            920,
        );
        for &(jx, jz, vat) in &[
            (-10_900, -11_400, true),
            (-9_800, -11_450, true),
            (-8_600, -11_450, true),
            (-7_450, -11_400, false),
            (-11_150, -9_200, false),
            (-11_150, -8_400, false),
            (-7_100, -9_900, false),
            (-1_100, -11_300, true),
            (-200, -11_200, false),
        ] {
            s.prop(
                Some(inn),
                if vat {
                    PropKind::WineVat
                } else {
                    PropKind::WineJar
                },
                jx,
                jz,
                50,
                0,
            );
        }
        for &(tx, tz) in &[
            (-8_800, -6_400),
            (-8_800, -2_800),
            (-2_200, -8_600),
            (-2_200, -4_800),
            (-5_400, -6_600),
        ] {
            s.prop(Some(inn), PropKind::TeaTable, tx, tz, 50, 0);
            s.prop(Some(inn), PropKind::WoodBench, tx - 1_120, tz, 50, 16_384);
            s.prop(Some(inn), PropKind::WoodBench, tx + 1_120, tz, 50, 16_384);
            s.prop(Some(inn), PropKind::WineJar, tx + 300, tz - 240, 815, 0);
        }
        s.prop_with_light(
            Some(inn),
            PropKind::BronzeBrazier,
            -6_800,
            -2_100,
            50,
            0,
            [1.0, 0.56, 0.22],
            148_000.0,
            13.0,
        );
        s.prop_with_light(
            Some(inn),
            PropKind::BronzeBrazier,
            -1_400,
            -10_400,
            50,
            0,
            [1.0, 0.58, 0.25],
            128_000.0,
            12.0,
        );
        s.prop_sized(
            Some(inn),
            PropKind::InkScreen,
            -6_900,
            -8_500,
            50,
            0,
            2_200,
            180,
        );
        s.prop_sized(
            Some(inn),
            PropKind::InkScreen,
            3_200,
            -10_200,
            50,
            0,
            2_600,
            180,
        );
        s.prop_sized(
            Some(inn),
            PropKind::InkScreen,
            4_600,
            -5_600,
            50,
            16_384,
            2_300,
            180,
        );
        s.prop(Some(inn), PropKind::TeaTable, 3_100, -6_100, 55, 0);
        s.prop(Some(inn), PropKind::WoodBench, 2_000, -6_100, 55, 16_384);
        s.prop(Some(inn), PropKind::WoodBench, 4_200, -6_100, 55, 16_384);
        s.prop(Some(inn), PropKind::TeaTable, 3_100, -2_300, 55, 0);
        s.prop(Some(inn), PropKind::WineJar, 1_450, -1_150, 55, 0);
        s.prop(Some(inn), PropKind::WineJar, 2_100, -1_050, 55, 0);
        s.prop_with_light(
            Some(inn),
            PropKind::BronzeBrazier,
            1_550,
            -9_800,
            55,
            0,
            [1.0, 0.62, 0.28],
            115_000.0,
            11.0,
        );

        // --- Cutaway Building 1: 六扇门巡亭 (Six Doors Patrol Hall) ---
        let post = 1u8;
        s.buildings.push(BuildingDef {
            id: post,
            name_zh: "六扇门巡亭",
            district_zh: "衙署校场",
            banner_text: "六扇门",
            min_x: 10_500,
            max_x: 19_500,
            min_z: -10_500,
            max_z: -2_500,
            wall_height_mm: 3_250,
            ridge_height_mm: 5_550,
            has_upper_gallery: false,
            is_background_shell: false,
            use_slate_roof: true,
            has_forge_hearth: false,
            roof_tint: [0.24, 0.28, 0.36],
            plaster_tint: [0.86, 0.85, 0.80],
            trim_tint: [0.18, 0.24, 0.36],
        });
        // *Never Too Small* 3-zone spatial segmentation inside compact Six Doors Patrol Hall:
        // front duty reception + stepped west interrogation/records room + east weapons locker.
        s.rooms.push(RoomDef {
            building_id: post,
            name_zh: "巡捕前厅",
            min_x: 10_500,
            max_x: 19_500,
            min_z: -6_400,
            max_z: -2_500,
        });
        s.rooms.push(RoomDef {
            building_id: post,
            name_zh: "卷宗审讯室",
            min_x: 10_500,
            max_x: 15_200,
            min_z: -10_500,
            max_z: -6_400,
        });
        s.rooms.push(RoomDef {
            building_id: post,
            name_zh: "兵器暗库",
            min_x: 15_200,
            max_x: 19_500,
            min_z: -10_500,
            max_z: -6_400,
        });
        s.floor(
            10_650,
            19_350,
            -6_400,
            -2_650,
            50,
            FloorStyle::ConstableSlate,
        );
        s.floor(
            10_650,
            15_200,
            -10_350,
            -6_400,
            56,
            FloorStyle::OakParlorPlank,
        );
        s.floor(15_200, 19_350, -10_350, -6_400, 56, FloorStyle::ForgeBrick);
        let ph = 3_250;
        s.wall(
            Some(post),
            10_500,
            19_500,
            -10_500,
            -10_500 + t,
            ph,
            false,
            false,
            true,
            false,
            false,
        );
        s.wall(
            Some(post),
            10_500,
            10_500 + t,
            -10_500,
            -2_500,
            ph,
            false,
            false,
            true,
            false,
            false,
        );
        s.wall(
            Some(post),
            10_500,
            13_400,
            -2_500 - t,
            -2_500,
            ph,
            true,
            false,
            true,
            false,
            false,
        );
        s.wall(
            Some(post),
            16_600,
            19_500,
            -2_500 - t,
            -2_500,
            ph,
            true,
            false,
            true,
            false,
            false,
        );
        s.wall(
            Some(post),
            19_500 - t,
            19_500,
            -10_500,
            -2_500,
            ph,
            true,
            false,
            true,
            false,
            false,
        );
        // Interior *Never Too Small* cutaway timber partitions carving the two rear chambers
        s.wall(
            Some(post),
            10_840,
            12_200,
            -6_520,
            -6_280,
            2_650,
            true,
            true,
            false,
            false,
            false,
        );
        s.wall(
            Some(post),
            14_200,
            16_300,
            -6_520,
            -6_280,
            2_650,
            true,
            true,
            false,
            false,
            false,
        );
        s.wall(
            Some(post),
            18_200,
            19_160,
            -6_520,
            -6_280,
            2_650,
            true,
            true,
            false,
            false,
            false,
        );
        s.wall(
            Some(post),
            15_080,
            15_320,
            -10_160,
            -6_400,
            2_650,
            true,
            true,
            false,
            false,
            false,
        );
        // Welcoming swung-open front timber doors flush with jambs for seamless walk-in access
        s.prop_sized(
            Some(post),
            PropKind::DoorLeaf,
            13_540,
            -2_980,
            50,
            16_384,
            1_080,
            180,
        );
        s.prop_sized(
            Some(post),
            PropKind::DoorLeaf,
            16_460,
            -2_980,
            50,
            16_384,
            1_080,
            180,
        );
        for &cx in &[10_650, 13_400, 16_600, 19_350] {
            s.column(Some(post), cx, -10_350, ph + 120, 160, false);
            s.column(Some(post), cx, -2_650, ph + 120, 160, true);
        }
        // West records/interrogation alcove + east armory locker + front duty hall
        s.prop_sized(
            Some(post),
            PropKind::InkScreen,
            12_900,
            -9_700,
            56,
            0,
            2_100,
            160,
        );
        s.prop(Some(post), PropKind::TeaTable, 12_900, -8_200, 56, 0);
        s.prop(Some(post), PropKind::WoodBench, 11_550, -8_200, 56, 16_384);
        s.prop(Some(post), PropKind::WeaponRack, 17_400, -9_500, 56, 0);
        s.prop(Some(post), PropKind::WeaponRack, 18_300, -7_800, 56, 16_384);
        s.prop(Some(post), PropKind::TimberCrate, 16_200, -9_400, 56, 0);
        s.prop(Some(post), PropKind::TimberCrate, 11_900, -4_600, 50, 0);
        s.prop(Some(post), PropKind::TimberCrate, 18_100, -4_600, 50, 0);
        s.prop_with_light(
            Some(post),
            PropKind::BronzeBrazier,
            15_000,
            -4_400,
            50,
            0,
            [1.0, 0.54, 0.24],
            115_000.0,
            11.0,
        );
        s.prop(None, PropKind::WarDrum, 12_200, -1_250, 30, 0);
        s.prop(None, PropKind::WeaponRack, 17_900, -1_350, 30, 0);
        // Six Doors rear martial training yard: wooden dummies & archery targets!
        for &dx in &[12_000, 14_400, 16_800, 19_000] {
            s.prop(None, PropKind::TrainingDummy, dx, -12_800, 18, 0);
        }
        for &ax in &[12_200, 15_200, 18_200] {
            s.prop(None, PropKind::ArcheryTarget, ax, -17_200, 18, 0);
        }
        s.prop(None, PropKind::WeaponRack, 11_400, -15_200, 18, 16_384);

        // --- Cutaway Building 2: 回春堂药坊 (Huichun Apothecary — Artisan Lane) ---
        let apoth = 2u8;
        s.buildings.push(BuildingDef {
            id: apoth,
            name_zh: "回春堂药坊",
            district_zh: "百工巷",
            banner_text: "回春堂",
            min_x: 24_200,
            max_x: 32_800,
            min_z: -11_200,
            max_z: -2_400,
            wall_height_mm: 3_200,
            ridge_height_mm: 5_400,
            has_upper_gallery: false,
            is_background_shell: false,
            use_slate_roof: false,
            has_forge_hearth: false,
            roof_tint: [0.24, 0.34, 0.32],
            plaster_tint: [0.90, 0.90, 0.83],
            trim_tint: [0.18, 0.38, 0.30],
        });
        // *Never Too Small* 3-zone apothecary interior: front reception + celadon herb dispensary
        // behind the timber counter + screened east decoction & pulse-diagnosis alcove.
        s.rooms.push(RoomDef {
            building_id: apoth,
            name_zh: "问诊前堂",
            min_x: 24_200,
            max_x: 28_800,
            min_z: -6_800,
            max_z: -2_400,
        });
        s.rooms.push(RoomDef {
            building_id: apoth,
            name_zh: "百草配伍间",
            min_x: 24_200,
            max_x: 32_800,
            min_z: -11_200,
            max_z: -6_800,
        });
        s.rooms.push(RoomDef {
            building_id: apoth,
            name_zh: "煎药静室",
            min_x: 28_800,
            max_x: 32_800,
            min_z: -6_800,
            max_z: -2_400,
        });
        s.floor(
            24_350,
            28_800,
            -6_800,
            -2_550,
            50,
            FloorStyle::OakParlorPlank,
        );
        s.floor(
            24_350,
            32_650,
            -11_050,
            -6_800,
            55,
            FloorStyle::CeladonParlorTile,
        );
        s.floor(
            28_800,
            32_650,
            -6_800,
            -2_550,
            56,
            FloorStyle::WarmPinePlank,
        );
        s.wall(
            Some(apoth),
            24_200,
            32_800,
            -11_200,
            -11_200 + t,
            3_200,
            false,
            false,
            true,
            false,
            false,
        );
        s.wall(
            Some(apoth),
            24_200,
            24_200 + t,
            -11_200,
            -2_400,
            3_200,
            false,
            false,
            true,
            false,
            false,
        );
        s.wall(
            Some(apoth),
            24_200,
            27_100,
            -2_400 - t,
            -2_400,
            3_200,
            true,
            false,
            true,
            false,
            false,
        );
        s.wall(
            Some(apoth),
            29_900,
            32_800,
            -2_400 - t,
            -2_400,
            3_200,
            true,
            false,
            true,
            false,
            false,
        );
        s.wall(
            Some(apoth),
            32_800 - t,
            32_800,
            -11_200,
            -2_400,
            3_200,
            true,
            false,
            true,
            false,
            false,
        );
        // Compact cutaway partition dividing the consultation hall from the east decoction room
        s.wall(
            Some(apoth),
            28_700,
            28_920,
            -6_800,
            -4_900,
            2_600,
            true,
            true,
            false,
            false,
            false,
        );
        s.wall(
            Some(apoth),
            28_800,
            30_600,
            -6_900,
            -6_680,
            2_600,
            true,
            true,
            false,
            false,
            false,
        );
        // Welcoming swung-open apothecary shop doors flush with jambs for seamless walk-in access
        s.prop_sized(
            Some(apoth),
            PropKind::DoorLeaf,
            27_240,
            -2_880,
            50,
            16_384,
            1_040,
            180,
        );
        s.prop_sized(
            Some(apoth),
            PropKind::DoorLeaf,
            29_760,
            -2_880,
            50,
            16_384,
            1_040,
            180,
        );
        for &cx in &[24_350, 27_100, 29_900, 32_650] {
            s.column(Some(apoth), cx, -11_050, 3_320, 155, false);
            s.column(Some(apoth), cx, -2_550, 3_320, 155, true);
        }
        // Signature Blender-baked *baizigui* medicine cabinets along the celadon dispensary wall
        s.prop(
            Some(apoth),
            PropKind::ApothecaryCabinet,
            26_100,
            -10_200,
            55,
            0,
        );
        s.prop(
            Some(apoth),
            PropKind::ApothecaryCabinet,
            29_200,
            -10_200,
            55,
            0,
        );
        s.prop_sized(
            Some(apoth),
            PropKind::ServingCounter,
            26_800,
            -7_350,
            55,
            0,
            3_100,
            780,
        );
        s.prop(Some(apoth), PropKind::TeaTable, 26_100, -4_700, 50, 0);
        s.prop(Some(apoth), PropKind::WoodBench, 25_050, -4_700, 50, 16_384);
        s.prop(Some(apoth), PropKind::WineJar, 31_400, -9_400, 55, 0);
        s.prop(Some(apoth), PropKind::WineJar, 31_400, -8_300, 55, 0);
        s.prop_sized(
            Some(apoth),
            PropKind::InkScreen,
            30_800,
            -6_100,
            56,
            0,
            1_750,
            150,
        );
        s.prop(Some(apoth), PropKind::WineVat, 31_300, -4_400, 56, 0);
        s.prop(Some(apoth), PropKind::WoodBench, 30_200, -3_600, 56, 0);
        s.prop_with_light(
            Some(apoth),
            PropKind::BronzeBrazier,
            27_900,
            -4_600,
            50,
            0,
            [0.95, 0.78, 0.36],
            112_000.0,
            11.0,
        );
        s.prop_with_light(
            Some(apoth),
            PropKind::HangingLantern,
            26_850,
            -1_800,
            2_350,
            0,
            [0.58, 0.96, 0.68],
            64_000.0,
            9.0,
        );

        // --- Cutaway Building 3: 玄铁打铁铺 (Xuantie Blacksmith Smithy) ---
        let smith = 3u8;
        s.buildings.push(BuildingDef {
            id: smith,
            name_zh: "玄铁打铁铺",
            district_zh: "百工巷",
            banner_text: "打铁铺",
            min_x: 34_200,
            max_x: 42_000,
            min_z: -10_800,
            max_z: -2_400,
            wall_height_mm: 3_150,
            ridge_height_mm: 5_200,
            has_upper_gallery: false,
            is_background_shell: false,
            use_slate_roof: true,
            has_forge_hearth: true,
            roof_tint: [0.34, 0.27, 0.24],
            plaster_tint: [0.76, 0.71, 0.65],
            trim_tint: [0.34, 0.20, 0.14],
        });
        // *Never Too Small* 2-zone artisan smithy: glowing forge hearth bay + slate quenching/stock nook
        s.rooms.push(RoomDef {
            building_id: smith,
            name_zh: "锻造炉间",
            min_x: 34_200,
            max_x: 39_100,
            min_z: -10_800,
            max_z: -2_400,
        });
        s.rooms.push(RoomDef {
            building_id: smith,
            name_zh: "淬火料阁",
            min_x: 39_100,
            max_x: 42_000,
            min_z: -10_800,
            max_z: -2_400,
        });
        s.floor(34_350, 39_100, -10_650, -2_550, 50, FloorStyle::ForgeBrick);
        s.floor(
            39_100,
            41_850,
            -10_650,
            -2_550,
            55,
            FloorStyle::ConstableSlate,
        );
        s.wall(
            Some(smith),
            34_200,
            42_000,
            -10_800,
            -10_800 + t,
            3_150,
            false,
            false,
            false,
            false,
            false,
        );
        s.wall(
            Some(smith),
            34_200,
            34_200 + t,
            -10_800,
            -2_400,
            3_150,
            false,
            false,
            true,
            false,
            false,
        );
        s.wall(
            Some(smith),
            34_200,
            36_200,
            -2_400 - t,
            -2_400,
            3_150,
            true,
            false,
            false,
            false,
            false,
        );
        s.wall(
            Some(smith),
            40_000,
            42_000,
            -2_400 - t,
            -2_400,
            3_150,
            true,
            false,
            false,
            false,
            false,
        );
        s.wall(
            Some(smith),
            42_000 - t,
            42_000,
            -10_800,
            -2_400,
            3_150,
            true,
            false,
            true,
            false,
            false,
        );
        // Cutaway interior partition framing the east quenching & steel-stock bay
        s.wall(
            Some(smith),
            39_000,
            39_220,
            -10_460,
            -7_500,
            2_550,
            true,
            true,
            false,
            false,
            false,
        );
        s.wall(
            Some(smith),
            39_000,
            39_220,
            -4_400,
            -2_740,
            2_550,
            true,
            true,
            false,
            false,
            false,
        );
        s.prop(Some(smith), PropKind::ForgeAnvil, 37_200, -6_400, 50, 0);
        s.prop(
            Some(smith),
            PropKind::WeaponRack,
            35_600,
            -5_200,
            50,
            16_384,
        );
        s.prop(
            Some(smith),
            PropKind::WeaponRack,
            40_600,
            -5_400,
            55,
            16_384,
        );
        s.prop(Some(smith), PropKind::WineVat, 40_500, -7_400, 55, 0);
        s.prop(Some(smith), PropKind::TimberCrate, 35_600, -8_600, 50, 0);
        s.prop(Some(smith), PropKind::TimberCrate, 40_500, -9_200, 55, 0);
        s.prop_with_light(
            Some(smith),
            PropKind::BronzeBrazier,
            37_200,
            -9_100,
            50,
            0,
            [1.0, 0.42, 0.12],
            195_000.0,
            13.5,
        );
        s.prop(None, PropKind::MerchantCart, 39_600, -600, 22, 4_000);

        // =====================================================================
        // 3. SCHOLAR GARDEN WALLS, GAZEBO FURNISHINGS & TAIHU ROCKERIES
        // =====================================================================
        // Low picturesque whitewashed courtyard wall enclosing Qixia Lotus Garden (moon-gate on north & south)
        s.wall(
            None, 5_800, 16_800, 22_200, 22_620, 1_550, false, false, false, false, true,
        );
        s.wall(
            None, 22_200, 36_200, 22_200, 22_620, 1_550, false, false, false, false, true,
        );
        s.wall(
            None, 5_800, 6_220, 22_200, 32_200, 1_550, false, false, false, false, true,
        );
        s.wall(
            None, 5_800, 6_220, 35_800, 42_000, 1_550, false, false, false, false, true,
        );
        s.wall(
            None, 35_800, 36_220, 22_200, 32_200, 1_550, false, false, false, false, true,
        );
        s.wall(
            None, 35_800, 36_220, 35_800, 42_000, 1_550, false, false, false, false, true,
        );
        // Gazebo stone tea table + pagoda lanterns
        s.prop(None, PropKind::TeaTable, 19_500, 34_000, 260, 0);
        s.prop(None, PropKind::StoneLantern, 10_200, 26_200, 12, 0);
        s.prop(None, PropKind::StoneLantern, 29_000, 26_200, 12, 0);
        s.prop(None, PropKind::StoneLantern, 10_200, 39_800, 12, 0);
        s.prop(None, PropKind::StoneLantern, 29_000, 39_800, 12, 0);
        // Northwest ruined shrine centerpiece: ceremonial bronze ding cauldron!
        s.prop_with_light(
            None,
            PropKind::BronzeBrazier,
            -29_500,
            -19_000,
            260,
            0,
            [1.0, 0.60, 0.24],
            130_000.0,
            12.0,
        );
        s.prop(None, PropKind::StoneLantern, -32_800, -15_400, 18, 0);
        s.prop(None, PropKind::StoneLantern, -26_200, -15_400, 18, 0);

        // Ornamental Taihu garden scholar stones & mossy wilderness boulders
        for &(rx, rz, sc, yaw, taihu) in &[
            (9_200, 29_500, 13_500, 4_200, true),
            (30_400, 30_200, 15_000, 19_400, true),
            (13_800, 25_000, 11_000, 9_800, true),
            (25_600, 25_200, 12_200, 41_200, true),
            (31_600, 38_400, 14_200, 28_000, true),
            (8_800, 37_800, 11_800, 52_000, true),
            (-21_500, -2_800, 12_500, 11_000, true),
            (-26_400, -8_600, 15_500, 22_000, false),
            (-38_500, -12_200, 19_000, 31_000, false),
            (-44_200, -4_800, 16_000, 8_400, false),
            (-48_000, 28_000, 21_000, 14_000, false),
            (-56_000, 38_500, 24_000, 43_000, false),
            (-41_000, 49_000, 17_500, 6_000, false),
            (-18_500, 31_200, 11_000, 37_000, false),
            (46_800, 29_500, 16_000, 26_000, false),
            (58_200, -18_000, 22_000, 15_000, false),
        ] {
            s.rocks.push(RockDef {
                x_mm: rx,
                z_mm: rz,
                scale_bps: sc,
                yaw_u16: yaw,
                is_taihu: taihu,
            });
        }

        // =====================================================================
        // 4. BAZAAR STALLS, CARTS & OUTDOOR DESTRUCTIBLE PROPS
        // =====================================================================
        for &(sx, sz, hw, hd, canopy, stripe, label) in &[
            (
                2_600,
                4_100,
                2_300,
                1_250,
                [0.68, 0.21, 0.14],
                [0.88, 0.72, 0.36],
                "瓷酒摊",
            ),
            (
                -10_400,
                4_200,
                2_200,
                1_250,
                [0.19, 0.43, 0.46],
                [0.86, 0.84, 0.74],
                "清茶摊",
            ),
            (
                13_400,
                4_400,
                2_200,
                1_250,
                [0.72, 0.51, 0.19],
                [0.56, 0.16, 0.12],
                "丝帛摊",
            ),
            (
                27_800,
                4_200,
                2_250,
                1_250,
                [0.22, 0.47, 0.31],
                [0.88, 0.82, 0.64],
                "药材摊",
            ),
            (
                37_400,
                4_300,
                2_150,
                1_250,
                [0.46, 0.25, 0.18],
                [0.80, 0.56, 0.24],
                "铁器摊",
            ),
            (
                -22_800,
                4_200,
                2_200,
                1_250,
                [0.24, 0.32, 0.52],
                [0.88, 0.84, 0.72],
                "书画摊",
            ),
        ] {
            s.stalls.push(StallDef {
                x_mm: sx,
                z_mm: sz,
                half_w_mm: hw,
                half_d_mm: hd,
                canopy_rgb: canopy,
                stripe_rgb: stripe,
                label,
            });
        }
        for &(px, pz, kind) in &[
            (800, 4_200, PropKind::WineVat),
            (1_550, 4_700, PropKind::WineJar),
            (2_200, 4_750, PropKind::WineJar),
            (1_900, 5_350, PropKind::WineJar),
            (2_600, 4_050, PropKind::StallTable),
            (3_800, 4_550, PropKind::WineJar),
            (4_400, 4_200, PropKind::WineVat),
            (5_050, 4_850, PropKind::TimberCrate),
            (5_750, 5_100, PropKind::TimberCrate),
            (5_400, 4_150, PropKind::CargoBale),
            (-10_400, 4_150, PropKind::StallTable),
            (-11_400, 5_300, PropKind::WoodBench),
            (-9_400, 5_300, PropKind::WoodBench),
            (-8_100, 4_450, PropKind::WineJar),
            (-8_650, 4_950, PropKind::WineJar),
            (-7_600, 5_100, PropKind::TimberCrate),
            (13_400, 4_350, PropKind::StallTable),
            (11_400, 4_750, PropKind::TimberCrate),
            (12_150, 5_200, PropKind::WineJar),
            (15_200, 4_650, PropKind::CargoBale),
            (15_950, 4_250, PropKind::WineVat),
            (19_200, 4_600, PropKind::MerchantCart),
            (27_800, 4_150, PropKind::StallTable),
            (25_800, 4_800, PropKind::WineJar),
            (29_700, 4_750, PropKind::TimberCrate),
            (30_500, 4_300, PropKind::CargoBale),
            (37_400, 4_250, PropKind::StallTable),
            (35_400, 4_900, PropKind::WeaponRack),
            (39_400, 4_850, PropKind::TimberCrate),
            (-22_800, 4_150, PropKind::StallTable),
            (-24_800, 4_850, PropKind::WineJar),
            (-20_600, 4_950, PropKind::MerchantCart),
            // Northern service yard cargo behind winehouse
            (-10_600, -15_800, PropKind::TimberCrate),
            (-9_500, -15_800, PropKind::CargoBale),
            (-8_400, -16_200, PropKind::WineVat),
            (-1_200, -15_400, PropKind::TimberCrate),
            (-200, -15_800, PropKind::WineVat),
            (1_000, -15_600, PropKind::WineJar),
            (2_200, -16_100, PropKind::TimberCrate),
            (-5_800, -16_800, PropKind::MerchantCart),
            // South farmhouse rustic haystacks & crates
            (-13_600, 49_200, PropKind::Haystack),
            (-11_800, 50_600, PropKind::Haystack),
            (-15_200, 51_400, PropKind::Haystack),
            (-28_400, 48_800, PropKind::Haystack),
            (-29_800, 50_200, PropKind::MerchantCart),
            (-16_400, 48_600, PropKind::TimberCrate),
        ] {
            s.prop(None, kind, px, pz, 14, 0);
        }
        // Street crimson pole lanterns & braziers along the grand avenue
        for &(lx, lz) in &[
            (-29_000i32, 9_600i32),
            (-13_600, 9_600),
            (-400, 9_600),
            (8_400, 9_600),
            (19_600, 9_600),
            (31_800, 9_600),
            (43_200, 9_600),
        ] {
            if lx.abs() <= 22_000 {
                s.prop_with_light(
                    None,
                    PropKind::StreetLantern,
                    lx,
                    lz,
                    14,
                    0,
                    [1.0, 0.62, 0.26],
                    62_000.0,
                    9.0,
                );
            } else {
                s.prop(None, PropKind::StreetLantern, lx, lz, 14, 0);
            }
        }
        s.prop_with_light(
            None,
            PropKind::BronzeBrazier,
            7_600,
            2_200,
            14,
            0,
            [1.0, 0.52, 0.18],
            82_000.0,
            9.5,
        );
        s.prop_with_light(
            None,
            PropKind::BronzeBrazier,
            -12_600,
            1_800,
            14,
            0,
            [1.0, 0.52, 0.18],
            76_000.0,
            9.0,
        );

        // =====================================================================
        // 5. AGRICULTURAL TERRACES (GOLDEN WHEAT, TEA ROWS, HERB BEDS) & FENCES
        // =====================================================================
        s.crops.push(CropPatchDef {
            min_x: -33_200,
            max_x: -18_200,
            min_z: 53_200,
            max_z: 61_200,
            style: CropStyle::GoldenWheat,
            rows: 7,
        });
        s.crops.push(CropPatchDef {
            min_x: -33_200,
            max_x: -18_200,
            min_z: 62_800,
            max_z: 70_400,
            style: CropStyle::GoldenWheat,
            rows: 7,
        });
        s.crops.push(CropPatchDef {
            min_x: -16_200,
            max_x: -9_800,
            min_z: 54_000,
            max_z: 69_600,
            style: CropStyle::TeaHedge,
            rows: 9,
        });
        s.crops.push(CropPatchDef {
            min_x: -56_000,
            max_x: -39_000,
            min_z: 51_500,
            max_z: 63_500,
            style: CropStyle::TeaHedge,
            rows: 8,
        });
        s.crops.push(CropPatchDef {
            min_x: 24_000,
            max_x: 33_200,
            min_z: -18_200,
            max_z: -12_600,
            style: CropStyle::MedicinalHerb,
            rows: 5,
        });
        s.crops.push(CropPatchDef {
            min_x: 34_600,
            max_x: 42_000,
            min_z: -18_200,
            max_z: -12_600,
            style: CropStyle::MedicinalHerb,
            rows: 5,
        });
        // Rustic bamboo & pasture timber fences
        for &(x0, z0, x1, z1, bam) in &[
            (-34_600, 46_800, -10_000, 46_800, false),
            (-34_600, 46_800, -34_600, 71_600, false),
            (-9_600, 46_800, -9_600, 71_600, false),
            (-24_400, -200, -13_800, -200, true),
            (23_600, -18_600, 42_400, -18_600, true),
            (-30_500, 22_000, -10_200, 22_000, false),
        ] {
            s.fences.push(FenceDef {
                x0_mm: x0,
                z0_mm: z0,
                x1_mm: x1,
                z1_mm: z1,
                is_bamboo: bam,
            });
        }

        // =====================================================================
        // 6. ELEVATED UNDULATING TERRAIN MOUNDS & OUTER LOW RIDGES
        // =====================================================================
        for &(mx, mz, rx, rz, mh, style) in &[
            (
                -64_000,
                -32_000,
                22_000,
                17_000,
                3_600,
                TerrainMoundStyle::ForestRidge,
            ),
            (
                -76_000,
                -6_000,
                20_000,
                18_000,
                4_200,
                TerrainMoundStyle::LoessSlope,
            ),
            (
                -72_000,
                48_000,
                24_000,
                19_000,
                3_800,
                TerrainMoundStyle::ForestRidge,
            ),
            (
                -54_000,
                76_000,
                26_000,
                16_000,
                3_200,
                TerrainMoundStyle::MeadowKnoll,
            ),
            (
                18_000,
                76_000,
                28_000,
                16_000,
                2_900,
                TerrainMoundStyle::MeadowKnoll,
            ),
            (
                74_000,
                48_000,
                24_000,
                20_000,
                3_900,
                TerrainMoundStyle::ForestRidge,
            ),
            (
                78_000,
                -26_000,
                23_000,
                19_000,
                4_400,
                TerrainMoundStyle::LoessSlope,
            ),
            (
                -18_000,
                -68_000,
                28_000,
                16_000,
                3_600,
                TerrainMoundStyle::LoessSlope,
            ),
            (
                42_000,
                -66_000,
                26_000,
                17_000,
                3_400,
                TerrainMoundStyle::ForestRidge,
            ),
            (
                44_500,
                34_000,
                7_800,
                9_500,
                1_150,
                TerrainMoundStyle::GardenBerm,
            ),
            (
                -22_000,
                31_500,
                8_200,
                6_400,
                780,
                TerrainMoundStyle::MeadowKnoll,
            ),
        ] {
            s.mounds.push(TerrainMoundDef {
                x_mm: mx,
                z_mm: mz,
                rx_mm: rx,
                rz_mm: rz,
                height_mm: mh,
                style,
            });
        }

        // =====================================================================
        // 7. DENSE BAMBOO FOREST (72+ SLICEABLE BAMBOO CLUMPS)
        // =====================================================================
        let trng = rng.stream(RngStreamId::Tile);
        s.prop_with_light(
            None,
            PropKind::StoneLantern,
            -18_600,
            -5_600,
            12,
            0,
            [0.95, 0.80, 0.45],
            60_000.0,
            9.0,
        );
        // Primary ambush grove immediately west of 清河酒楼
        for row in 0..7 {
            for col in 0..7 {
                let bx = -26_800 + col * 2_050 + trng.range_i32(-420, 420);
                let bz = -13_400 + row * 2_250 + trng.range_i32(-420, 420);
                if (bx + 18_600).abs() < 2_200 && (bz + 5_600).abs() < 2_100 {
                    continue;
                }
                if bz > -6_800 && bz < -4_400 && bx < -20_500 {
                    continue; // keep dirt path passable
                }
                if bz > 600 {
                    continue;
                }
                s.prop(
                    None,
                    PropKind::BambooClump,
                    bx,
                    bz,
                    0,
                    (trng.next_u32() & 0xFFFF) as u16,
                );
            }
        }
        // Deep northwest bamboo sea framing the ruined paifang shrine
        for _ in 0..32 {
            let bx = trng.range_i32(-54_000, -16_000);
            let bz = trng.range_i32(-38_000, -14_000);
            if bx > -35_500 && bx < -24_000 && bz > -24_500 && bz < -13_500 {
                continue;
            }
            if (bx + 34_100).abs() < 2_200 {
                continue;
            }
            s.prop(
                None,
                PropKind::BambooClump,
                bx,
                bz,
                0,
                (trng.next_u32() & 0xFFFF) as u16,
            );
        }
        // Scholar garden & south bridge decorative emerald bamboo accents
        for &(bx, bz) in &[
            (-10_600, 22_800),
            (-12_100, 24_200),
            (-9_400, 25_100),
            (1_600, 22_600),
            (3_100, 24_100),
            (2_200, 25_600),
            (7_400, 23_800),
            (8_200, 24_900),
            (34_200, 24_000),
            (33_400, 25_400),
            (7_600, 40_400),
            (34_100, 40_200),
        ] {
            s.prop(
                None,
                PropKind::BambooClump,
                bx,
                bz,
                0,
                (trng.next_u32() & 0xFFFF) as u16,
            );
        }

        // =====================================================================
        // 8. DENSE SURROUNDING SONG DISTRICT ARCHITECTURE (22 DIVERSE SHELLS)
        //    Shop-flats, courtyard siheyuan halls, Qixia academy, warehouses, farm cottages
        // =====================================================================
        // Six former oversized monolithic rectangles are replaced by multi-wing walled courtyard
        // compounds (*heyuan* 合院) below so zoomed-out panoramas show authentic Song urban grain.
        #[allow(clippy::type_complexity)]
        let shells: &[(
            i32,
            i32,
            i32,
            i32,
            i32,
            bool,
            bool,
            [f32; 3],
            [f32; 3],
            [f32; 3],
        )] = &[
            (
                31_600,
                42_200,
                -39_200,
                -25_800,
                3_200,
                true,
                false,
                [0.28, 0.34, 0.33],
                [0.89, 0.87, 0.80],
                [0.24, 0.36, 0.28],
            ),
            (
                -15_200,
                -2_600,
                -56_000,
                -43_000,
                3_300,
                false,
                true,
                [0.26, 0.30, 0.36],
                [0.86, 0.82, 0.74],
                [0.42, 0.24, 0.16],
            ),
            (
                1_200,
                17_800,
                -56_500,
                -43_200,
                3_450,
                true,
                false,
                [0.32, 0.34, 0.39],
                [0.91, 0.86, 0.77],
                [0.54, 0.18, 0.14],
            ),
            (
                22_000,
                40_500,
                -55_800,
                -43_000,
                3_250,
                false,
                false,
                [0.35, 0.29, 0.25],
                [0.87, 0.83, 0.75],
                [0.40, 0.24, 0.16],
            ),
            // Eastern commercial & artisan extension
            (
                47_400,
                63_200,
                -35_500,
                -22_200,
                3_200,
                false,
                true,
                [0.24, 0.29, 0.35],
                [0.85, 0.83, 0.77],
                [0.26, 0.30, 0.36],
            ),
            (
                66_000,
                81_000,
                -13_600,
                -1_400,
                3_300,
                false,
                false,
                [0.34, 0.30, 0.27],
                [0.88, 0.84, 0.76],
                [0.44, 0.22, 0.15],
            ),
            // Western avenue edge inn/shops
            (
                -49_500,
                -37_800,
                -10_600,
                -1_200,
                3_300,
                true,
                false,
                [0.28, 0.32, 0.38],
                [0.88, 0.84, 0.75],
                [0.46, 0.21, 0.15],
            ),
            (
                -64_500,
                -52_200,
                -11_200,
                -1_400,
                3_150,
                false,
                true,
                [0.26, 0.31, 0.34],
                [0.85, 0.82, 0.74],
                [0.32, 0.26, 0.20],
            ),
            // Qixia Scholar Academy (*栖霞书院*) east auxiliary wing (main hall upgraded in M13 to playable 3-storey compound!)
            (
                38_600,
                52_600,
                47_800,
                58_200,
                3_300,
                false,
                true,
                [0.25, 0.31, 0.36],
                [0.90, 0.88, 0.82],
                [0.24, 0.32, 0.34],
            ),
            // Outer southeast residence replaced in M14 by playable Region 3 (`南岸渔港 · 碧波苇荡`)!
            // Rustic farmhouse cottages beside wheat & tea terraces
            (
                -26_600,
                -17_800,
                47_600,
                52_200,
                2_750,
                false,
                false,
                [0.48, 0.36, 0.24],
                [0.84, 0.79, 0.69],
                [0.38, 0.24, 0.14],
            ),
            (
                -47_800,
                -38_400,
                46_800,
                51_000,
                2_700,
                false,
                false,
                [0.46, 0.35, 0.24],
                [0.83, 0.78, 0.68],
                [0.36, 0.22, 0.14],
            ),
            // South promenade post-station inn
            (
                -6_800,
                5_600,
                62_200,
                73_000,
                3_350,
                true,
                false,
                [0.29, 0.33, 0.38],
                [0.90, 0.85, 0.76],
                [0.52, 0.20, 0.14],
            ),
        ];
        for (
            idx,
            &(min_x, max_x, min_z, max_z, wh, gallery, slate, roof_tint, plaster_tint, trim_tint),
        ) in shells.iter().enumerate()
        {
            let bid = (4 + idx) as u8;
            s.buildings.push(BuildingDef {
                id: bid,
                name_zh: "坊舍民居",
                district_zh: "外坊",
                banner_text: "",
                min_x,
                max_x,
                min_z,
                max_z,
                wall_height_mm: wh,
                ridge_height_mm: wh + 2_350,
                has_upper_gallery: gallery,
                is_background_shell: true,
                use_slate_roof: slate,
                has_forge_hearth: false,
                roof_tint,
                plaster_tint,
                trim_tint,
            });
            s.wall(
                Some(bid),
                min_x,
                max_x,
                min_z,
                max_z,
                wh,
                false,
                false,
                false,
                false,
                false,
            );
        }

        // 8b. M3 Velora-inspired District Makeover: 6 walled Song courtyard compounds (*heyuan*)
        s.build_m3_urbanism(trng);

        // =====================================================================
        // 9. FIVE-SPECIES MIXED FOREST & CANAL WILLOWS (~122 TREES)
        // =====================================================================
        for &(tx, tz, sc, kind) in &[
            // Weeping willows lining north & south Qinghe canal aprons
            (-42_500, 10_900, 12_200, TreeKind::Willow),
            (-27_500, 11_000, 12_000, TreeKind::Willow),
            (-16_500, 10_900, 11_200, TreeKind::Willow),
            (10_800, 11_000, 11_400, TreeKind::Willow),
            (18_400, 10_950, 11_800, TreeKind::Willow),
            (29_200, 11_000, 12_400, TreeKind::Willow),
            (40_600, 10_900, 11_800, TreeKind::Willow),
            (54_000, 11_100, 12_800, TreeKind::Willow),
            (-41_000, 20_400, 12_400, TreeKind::Willow),
            (-25_200, 20_350, 11_600, TreeKind::Willow),
            (-12_200, 20_300, 11_800, TreeKind::Willow),
            (5_200, 20_400, 11_500, TreeKind::Willow),
            (28_600, 20_400, 12_000, TreeKind::Willow),
            (42_200, 20_300, 12_200, TreeKind::Willow),
            // Qixia Scholar Garden ornamental crimson maples & golden ginkgos
            (8_600, 26_800, 11_800, TreeKind::Maple),
            (31_800, 26_600, 12_200, TreeKind::Maple),
            (9_400, 36_800, 12_400, TreeKind::Ginkgo),
            (32_400, 36_400, 11_600, TreeKind::Ginkgo),
            (14_600, 24_200, 10_600, TreeKind::Willow),
            (24_800, 41_000, 11_000, TreeKind::Maple),
            (3_800, 30_200, 11_400, TreeKind::Ginkgo),
            (3_600, 48_200, 12_800, TreeKind::Ginkgo),
            (34_600, 52_600, 12_200, TreeKind::Maple),
            // Courtyard & landmark accent trees
            (-14_500, -18_500, 11_000, TreeKind::Maple),
            (8_400, -17_400, 10_800, TreeKind::Ginkgo),
            (21_800, -13_800, 11_200, TreeKind::Pine),
            (44_200, -12_400, 12_000, TreeKind::Ginkgo),
            (3_200, -26_400, 11_600, TreeKind::Maple),
            (13_200, -25_400, 11_200, TreeKind::Ginkgo),
            (-10_600, 38_200, 11_800, TreeKind::Birch),
            (-16_800, 39_600, 12_400, TreeKind::Birch),
            (-24_400, 37_200, 11_400, TreeKind::Ginkgo),
            (-29_600, 39_200, 12_000, TreeKind::Maple),
        ] {
            s.trees.push(TreeDef {
                x_mm: tx,
                z_mm: tz,
                scale_bps: sc,
                kind,
            });
        }
        // Procedural wild mixed forests framing west, southwest (wolf woods), north, and east rims
        let forest_zones: &[(i32, i32, i32, i32, usize)] = &[
            (-92_000, -40_000, 24_000, 82_000, 62), // Southwest mixed forest (deer & wolf pack!)
            (-92_000, -42_000, -58_000, 8_000, 48), // Western highland woods beyond bamboo sea
            (58_000, 94_000, -56_000, 8_000, 40),   // Northeast ridge forest
            (60_000, 94_000, 36_000, 82_000, 40),   // Southeast forest beyond academy
            (-42_000, 48_000, -78_000, -56_000, 36), // Northern mountain screen
            (-28_000, 44_000, 70_000, 92_000, 34),  // Far southern meadow fringe
        ];
        let kinds = [
            TreeKind::Pine,
            TreeKind::Pine,
            TreeKind::Birch,
            TreeKind::Maple,
            TreeKind::Ginkgo,
            TreeKind::Willow,
        ];
        for &(x0, x1, z0, z1, count) in forest_zones {
            for _ in 0..count {
                let tx = trng.range_i32(x0, x1);
                let tz = trng.range_i32(z0, z1);
                // Keep clear of buildings, trails & crop patches
                if s.buildings.iter().any(|b| {
                    tx > b.min_x - 2_600
                        && tx < b.max_x + 2_600
                        && tz > b.min_z - 2_600
                        && tz < b.max_z + 2_600
                }) {
                    continue;
                }
                if (tx > -10_000 && tx < 0) || (tz > -2_000 && tz < 23_000) {
                    continue;
                }
                if s.crops.iter().any(|c| {
                    tx > c.min_x - 1_600
                        && tx < c.max_x + 1_600
                        && tz > c.min_z - 1_600
                        && tz < c.max_z + 1_600
                }) {
                    continue;
                }
                let kind = kinds[(trng.next_u32() as usize) % kinds.len()];
                let sc = trng.range_i32(9_400, 14_600);
                s.trees.push(TreeDef {
                    x_mm: tx,
                    z_mm: tz,
                    scale_bps: sc,
                    kind,
                });
            }
        }

        // =====================================================================
        // 10. RICH GROUNDCOVER: RIVER REEDS, LOTUS PADS/BLOOMS, FERNS, LAWN & FLOWERS
        // =====================================================================
        // Shoreline reeds hugging north & south canal embankments (skipping bridges & piers)
        for i in 0..88 {
            let rx = -78_000 + i * 1_800 + trng.range_i32(-380, 380);
            let north_side = i % 2 == 0;
            let rz = if north_side { 12_180 } else { 19_220 };
            if s.bridges
                .iter()
                .any(|b| rx > b.min_x - 900 && rx < b.max_x + 900)
            {
                continue;
            }
            if s.piers.iter().any(|p| {
                rx > p.min_x - 500
                    && rx < p.max_x + 500
                    && rz >= p.min_z - 400
                    && rz <= p.max_z + 400
            }) {
                continue;
            }
            s.ground_cover.push(GroundCoverDef {
                x_mm: rx,
                z_mm: rz,
                y_mm: -190,
                scale_bps: trng.range_i32(8_200, 13_400),
                yaw_u16: (trng.next_u32() & 0xFFFF) as u16,
                kind: GroundCoverKind::RiverReed,
            });
        }
        // Floating emerald lotus pads & pink crimson lotus blooms on Qixia scholar pond
        for _ in 0..56 {
            let lx = trng.range_i32(s.pond.min_x + 850, s.pond.max_x - 850);
            let lz = trng.range_i32(s.pond.min_z + 850, s.pond.max_z - 850);
            let dx = lx - 19_500;
            let dz = lz - 34_000;
            if dx * dx + dz * dz < 3_900 * 3_900 || (lx > 17_600 && lx < 21_400) {
                continue;
            }
            let bloom = trng.chance_bps(3_200);
            s.ground_cover.push(GroundCoverDef {
                x_mm: lx,
                z_mm: lz,
                y_mm: -135,
                scale_bps: trng.range_i32(7_800, 13_500),
                yaw_u16: (trng.next_u32() & 0xFFFF) as u16,
                kind: if bloom {
                    GroundCoverKind::LotusBloom
                } else {
                    GroundCoverKind::LotusPad
                },
            });
        }
        // Meadow lawn tufts, blooming wildflower clusters & woodland ferns
        for _ in 0..520 {
            let gx = trng.range_i32(-68_000, 68_000);
            let gz = trng.range_i32(-48_000, 72_000);
            if gz > 10_000 && gz < 21_400 {
                continue;
            }
            if gz > 800 && gz < 11_000 {
                continue;
            }
            if gx > -8_200 && gx < -600 && gz > 20_000 {
                continue;
            }
            if gx > s.pond.min_x - 600
                && gx < s.pond.max_x + 600
                && gz > s.pond.min_z - 600
                && gz < s.pond.max_z + 600
            {
                continue;
            }
            if s.buildings.iter().any(|b| {
                gx > b.min_x - 1_200
                    && gx < b.max_x + 1_200
                    && gz > b.min_z - 1_200
                    && gz < b.max_z + 1_200
            }) {
                continue;
            }
            if gx > 6_000 && gx < 43_000 && gz > -20_000 && gz < 2_000 {
                continue;
            }
            let kind = if gx < -14_000 && gz < 10_000 {
                if trng.chance_bps(6_800) {
                    GroundCoverKind::WoodlandFern
                } else {
                    GroundCoverKind::LawnTuft
                }
            } else {
                match trng.range_i32(0, 8) {
                    0..=4 => GroundCoverKind::LawnTuft,
                    5 => GroundCoverKind::WildflowerGold,
                    6 => GroundCoverKind::WildflowerWhite,
                    7 => GroundCoverKind::WildflowerIndigo,
                    _ => GroundCoverKind::WoodlandFern,
                }
            };
            s.ground_cover.push(GroundCoverDef {
                x_mm: gx,
                z_mm: gz,
                y_mm: 10,
                scale_bps: trng.range_i32(7_200, 13_800),
                yaw_u16: (trng.next_u32() & 0xFFFF) as u16,
                kind,
            });
        }

        s.apply_m7_raid_zones();
        s.apply_m13_multistorey_complexes();
        s.apply_m14_regions_and_post_stations();
        s.apply_m20_wudang_and_bianjing();
        s.apply_m22_windcliff_citadel();
        s
    }

    /// Resolves which of the 7 playable Northern Song biome regions covers `(x_mm, z_mm)`.
    pub fn region_at(&self, x_mm: i32, z_mm: i32) -> WorldRegionId {
        if x_mm <= -86_000 && z_mm <= -70_000 {
            return WorldRegionId::WindcliffCitadel;
        }
        if x_mm <= -78_000 && z_mm >= 46_000 {
            return WorldRegionId::WudangPeak;
        }
        if x_mm >= 74_000 && z_mm >= 48_000 {
            return WorldRegionId::BianjingMetro;
        }
        if z_mm < -22_000 && !(-18_000..=32_000).contains(&x_mm)
            || z_mm < -42_000
            || self
                .district_at(x_mm, z_mm)
                .id
                .starts_with("district.raid.")
        {
            return WorldRegionId::NorthernFrontier;
        }
        if x_mm >= 36_000 && (12_000..=46_000).contains(&z_mm) {
            return WorldRegionId::SouthFishery;
        }
        if x_mm <= -16_500 && (-23_500..=11_500).contains(&z_mm) {
            return WorldRegionId::HerbValley;
        }
        WorldRegionId::QingheTown
    }

    /// Base ground elevation (`mm`) beneath `building_id` (`0` for lowland buildings, `10_800` for Wudang Summit Hall).
    pub fn building_base_y_mm(&self, bid: BuildingId) -> i32 {
        self.floors
            .iter()
            .filter(|f| f.building_id == Some(bid) && f.floor_level == 0)
            .map(|f| (f.y_mm - 50).max(0))
            .min()
            .unwrap_or(0)
    }

    /// Samples outdoor terrain height (`mm`) including Hongqiao camber, stepped Wudang mountain stairways,
    /// elevated mountain cliff terraces, and Bianjing sky-gallery bridges reachable from `cur_elev_mm`.
    pub fn terrain_height_at(
        &self,
        x_mm: i32,
        z_mm: i32,
        cur_elev_mm: i32,
    ) -> (i32, Option<&'static str>) {
        let mut best_y = self.ground_height_mm(x_mm, z_mm);
        let mut best_lbl: Option<&'static str> = None;
        for r in &self.terrain_ramps {
            if x_mm >= r.min_x && x_mm <= r.max_x && z_mm >= r.min_z && z_mm <= r.max_z {
                let sx = (r.max_x - r.min_x).max(1);
                let sz = (r.max_z - r.min_z).max(1);
                let t_bps: i64 = match r.ascend_axis {
                    0 => i64::from(x_mm - r.min_x) * 10_000 / i64::from(sx),
                    1 => i64::from(r.max_x - x_mm) * 10_000 / i64::from(sx),
                    2 => i64::from(z_mm - r.min_z) * 10_000 / i64::from(sz),
                    _ => i64::from(r.max_z - z_mm) * 10_000 / i64::from(sz),
                }
                .clamp(0, 10_000);
                let y =
                    r.base_y_mm + ((i64::from(r.top_y_mm - r.base_y_mm) * t_bps) / 10_000) as i32;
                if y <= cur_elev_mm + 1_100 && y >= best_y {
                    best_y = y;
                    best_lbl = Some("青石登仙台阶");
                }
            }
        }
        for p in &self.terrain_platforms {
            if x_mm >= p.min_x
                && x_mm <= p.max_x
                && z_mm >= p.min_z
                && z_mm <= p.max_z
                && p.top_y_mm <= cur_elev_mm + 950
                && p.top_y_mm >= best_y
            {
                best_y = p.top_y_mm;
                best_lbl = Some(p.name_zh);
            }
        }
        (best_y, best_lbl)
    }

    /// Evaluates walkable rooftop eaves/ridge elevation (`mm`) at `(x_mm, z_mm)` for `轻功 · 飞檐走壁`.
    pub fn rooftop_surface_at(
        &self,
        x_mm: i32,
        z_mm: i32,
        cur_elev_mm: i32,
    ) -> Option<(BuildingId, i32, &'static str)> {
        let mut best: Option<(BuildingId, i32, &'static str)> = None;
        for b in &self.buildings {
            if x_mm < b.min_x - 450
                || x_mm > b.max_x + 450
                || z_mm < b.min_z - 450
                || z_mm > b.max_z + 450
            {
                continue;
            }
            let base_y = self.building_base_y_mm(b.id);
            let floors = self.building_floors_count(b.id);
            let eaves_y = base_y
                + if floors >= 3 {
                    b.wall_height_mm * 2 + 3_020
                } else if floors == 2 {
                    b.wall_height_mm + 3_120
                } else if b.has_upper_gallery {
                    b.wall_height_mm + 2_650
                } else {
                    b.wall_height_mm + 160
                };
            // Smooth pitched hip-roof ridge slope (`+1.25 m` toward center spine)
            let cx = (b.min_x + b.max_x) / 2;
            let cz = (b.min_z + b.max_z) / 2;
            let hw = ((b.max_x - b.min_x) / 2).max(1);
            let hd = ((b.max_z - b.min_z) / 2).max(1);
            let nx = ((x_mm - cx).abs() * 10_000 / hw).clamp(0, 10_000);
            let nz = ((z_mm - cz).abs() * 10_000 / hd).clamp(0, 10_000);
            let rim = nx.max(nz);
            let pitch = ((10_000 - rim) * 1_250) / 10_000;
            let roof_y = eaves_y + pitch;
            if cur_elev_mm + 780 >= roof_y && best.is_none_or(|(_, by, _)| roof_y > by) {
                best = Some((b.id, roof_y, b.name_zh));
            }
        }
        best
    }

    /// Blocks walking horizontally through vertical mountain cliff faces taller than `cur_elev_mm + 950`
    /// unless currently climbing a connecting `TerrainRampDef` stone staircase.
    pub fn resolve_cliff_wall_collision(
        &self,
        x_mm: &mut i32,
        z_mm: &mut i32,
        radius_mm: i32,
        cur_elev_mm: i32,
    ) {
        let on_ramp = self.terrain_ramps.iter().any(|r| {
            *x_mm >= r.min_x - 250
                && *x_mm <= r.max_x + 250
                && *z_mm >= r.min_z - 650
                && *z_mm <= r.max_z + 650
        });
        if on_ramp {
            return;
        }
        for p in &self.terrain_platforms {
            if !p.is_mountain_cliff || p.top_y_mm <= cur_elev_mm + 950 {
                continue;
            }
            push_circle_out_of_aabb(x_mm, z_mm, radius_mm, p.min_x, p.max_x, p.min_z, p.max_z);
        }
    }

    /// Airborne / rooftop 3D wall collision: skips water, low fences, and lower walls below `cur_elev_mm`,
    /// while solid tall upper-storey walls still block horizontally unless breached through a window!
    pub fn resolve_airborne_collision(
        &self,
        x_mm: &mut i32,
        z_mm: &mut i32,
        radius_mm: i32,
        cur_elev_mm: i32,
    ) {
        let limit = self.arena_half_extent_mm - radius_mm;
        *x_mm = (*x_mm).clamp(-limit, limit);
        *z_mm = (*z_mm).clamp(-limit, limit);
        for w in &self.walls {
            let wall_top = w.base_y_mm + w.height_mm;
            if wall_top <= cur_elev_mm + 350 || w.base_y_mm >= cur_elev_mm + 1_650 {
                continue;
            }
            // If standing at a broken high-rise window opening, allow soaring freely through!
            let in_broken_win = self.breakable_windows.iter().any(|bw| {
                bw.is_broken
                    && bw.building_id == w.building_id.unwrap_or(255)
                    && bw.floor_level == w.floor_level
                    && (*x_mm - bw.x_mm).abs() <= bw.width_mm / 2 + 450
                    && (*z_mm - bw.z_mm).abs() <= bw.width_mm / 2 + 450
            });
            if in_broken_win {
                continue;
            }
            push_circle_out_of_aabb(x_mm, z_mm, radius_mm, w.min_x, w.max_x, w.min_z, w.max_z);
        }
        self.resolve_cliff_wall_collision(x_mm, z_mm, radius_mm, cur_elev_mm);
    }

    /// Number of walkable storeys (`1`, `2`, or `3`) inside `building_id`.
    pub fn building_floors_count(&self, bid: BuildingId) -> u8 {
        self.stairs
            .iter()
            .filter(|st| st.building_id == bid)
            .map(|st| st.to_floor.saturating_add(1))
            .max()
            .unwrap_or(1)
    }

    /// Samples walkable staircase transitions and vertical elevation (`mm`) for an actor at
    /// `(x_mm, z_mm)` on `cur_floor`. Returns `(new_floor, elevation_mm, on_stair)`.
    pub fn sample_stair_and_elevation(
        &self,
        active_building: Option<BuildingId>,
        x_mm: i32,
        z_mm: i32,
        cur_floor: u8,
    ) -> (u8, i32, bool) {
        let Some(bid) = active_building else {
            return (0, 0, false);
        };
        let mut floor = cur_floor.min(self.building_floors_count(bid).saturating_sub(1));
        for st in &self.stairs {
            if st.building_id != bid {
                continue;
            }
            if x_mm >= st.min_x
                && x_mm <= st.max_x
                && z_mm >= st.min_z
                && z_mm <= st.max_z
                && (floor == st.from_floor || floor == st.to_floor)
            {
                let span_x = (st.max_x - st.min_x).max(1);
                let span_z = (st.max_z - st.min_z).max(1);
                let t_bps: i64 = match st.ascend_axis {
                    0 => i64::from(x_mm - st.min_x) * 10_000 / i64::from(span_x),
                    1 => i64::from(st.max_x - x_mm) * 10_000 / i64::from(span_x),
                    2 => i64::from(z_mm - st.min_z) * 10_000 / i64::from(span_z),
                    _ => i64::from(st.max_z - z_mm) * 10_000 / i64::from(span_z),
                }
                .clamp(0, 10_000);
                if floor == st.from_floor && t_bps >= 5_600 {
                    floor = st.to_floor;
                } else if floor == st.to_floor && t_bps <= 4_400 {
                    floor = st.from_floor;
                }
                let elev = st.base_y_mm
                    + ((i64::from(st.top_y_mm - st.base_y_mm) * t_bps) / 10_000) as i32;
                return (floor, elev, true);
            }
        }
        let elev = if floor == 0 {
            self.building_base_y_mm(bid)
        } else {
            self.building_base_y_mm(bid) + i32::from(floor) * 3_450 + 50
        };
        (floor, elev, false)
    }

    pub fn building_containing(&self, x_mm: i32, z_mm: i32) -> Option<&BuildingDef> {
        self.buildings
            .iter()
            .find(|b| b.contains_cutaway(x_mm, z_mm))
    }

    pub fn room_label_at(&self, x_mm: i32, z_mm: i32) -> (&'static str, bool) {
        self.room_label_at_floor(x_mm, z_mm, 0)
    }

    pub fn room_label_at_floor(
        &self,
        x_mm: i32,
        z_mm: i32,
        floor_level: u8,
    ) -> (&'static str, bool) {
        if floor_level > 0 {
            for r in &self.upper_rooms {
                if r.floor_level == floor_level
                    && x_mm >= r.min_x
                    && x_mm <= r.max_x
                    && z_mm >= r.min_z
                    && z_mm <= r.max_z
                {
                    return (r.name_zh, true);
                }
            }
        }
        for r in &self.rooms {
            if x_mm >= r.min_x && x_mm <= r.max_x && z_mm >= r.min_z && z_mm <= r.max_z {
                return (r.name_zh, true);
            }
        }
        if x_mm <= -78_000 && z_mm >= 46_000 {
            return ("武当山门 · 遇真坊", false);
        }
        if x_mm >= 74_000 && z_mm >= 48_000 {
            return ("汴京御街 · 樊楼天街", false);
        }
        if z_mm >= self.canal_min_z && z_mm <= self.canal_max_z {
            if self
                .piers
                .iter()
                .any(|p| x_mm >= p.min_x && x_mm <= p.max_x)
            {
                return ("漕运码头", false);
            }
            return (
                if x_mm > 15_000 {
                    "柳堤木桥"
                } else if x_mm < -20_000 {
                    "西渡木桥"
                } else {
                    "清河虹桥"
                },
                false,
            );
        }
        if x_mm <= -86_000 && z_mm <= -70_000 {
            return (
                if z_mm > -86_000 {
                    "听风关驿 · 城门坪"
                } else if z_mm > -102_000 && (-140_000..=-108_000).contains(&x_mm) {
                    "瓮城杀阵"
                } else {
                    "听风悬城 · 绝壁关道"
                },
                false,
            );
        }
        if (38_000..=78_000).contains(&x_mm) && (17_000..=42_000).contains(&z_mm) {
            return ("碧波渔港 · 鲜鱼集市", false);
        }
        if (5_800..=38_000).contains(&x_mm) && (22_000..=66_000).contains(&z_mm) {
            return (
                if z_mm >= 48_000 {
                    "栖霞书院前庭"
                } else {
                    "栖霞园林"
                },
                false,
            );
        }
        if (-36_000..=-9_000).contains(&x_mm) && (46_000..=72_000).contains(&z_mm) {
            return ("南郊麦茶田", false);
        }
        if x_mm < -34_000 && z_mm > 22_000 {
            return ("荒郊苍林", false);
        }
        if x_mm < -13_500 && z_mm < 1_000 {
            return (
                if z_mm < -13_500 {
                    "幽篁古刹"
                } else {
                    "西隅竹海"
                },
                false,
            );
        }
        if (23_000..=44_000).contains(&x_mm) && z_mm < 1_500 {
            return ("百工坊巷", false);
        }
        if x_mm > 9_500 && x_mm < 23_000 && z_mm < 1_500 {
            return (
                if z_mm < -10_500 {
                    "六扇门校场"
                } else {
                    "六扇门前坪"
                },
                false,
            );
        }
        if z_mm < -12_500 {
            return ("北坊更楼街", false);
        }
        if z_mm > self.canal_max_z {
            return ("南岸草甸", false);
        }
        ("清河长街", false)
    }

    /// Slides a planar circle `(x_mm, z_mm, radius_mm)` outside walls, canal water, lotus pond,
    /// and intact solid props on `floor_level == 0`. Returns the index of any bumped `DoorLeaf`.
    pub fn resolve_circle_collision(
        &self,
        x_mm: &mut i32,
        z_mm: &mut i32,
        radius_mm: i32,
        ignore_doors: bool,
    ) -> Option<usize> {
        self.resolve_circle_collision_at_floor(x_mm, z_mm, radius_mm, ignore_doors, 0, None)
    }

    /// Floor-aware collision resolution supporting walkable multi-storey upper galleries (`floor_level >= 1`).
    pub fn resolve_circle_collision_at_floor(
        &self,
        x_mm: &mut i32,
        z_mm: &mut i32,
        radius_mm: i32,
        ignore_doors: bool,
        floor_level: u8,
        active_building: Option<BuildingId>,
    ) -> Option<usize> {
        let limit = self.arena_half_extent_mm - radius_mm;
        *x_mm = (*x_mm).clamp(-limit, limit);
        *z_mm = (*z_mm).clamp(-limit, limit);

        if floor_level == 0 {
            let on_bridge = self
                .bridges
                .iter()
                .any(|b| *x_mm >= b.min_x + radius_mm && *x_mm <= b.max_x - radius_mm);
            let on_pier = self.piers.iter().any(|p| {
                *x_mm >= p.min_x + radius_mm
                    && *x_mm <= p.max_x - radius_mm
                    && *z_mm >= p.min_z - radius_mm
                    && *z_mm <= p.max_z - radius_mm
            });
            if !on_bridge && !on_pier {
                let water_top = self.canal_min_z - radius_mm;
                let water_bot = self.canal_max_z + radius_mm;
                if *z_mm > water_top && *z_mm < water_bot {
                    if (*z_mm - water_top) <= (water_bot - *z_mm) {
                        *z_mm = water_top;
                    } else {
                        *z_mm = water_bot;
                    }
                }
            }

            // Keep actors out of the recessed lotus pond except on the boardwalk & octagonal gazebo pad.
            let on_causeway = *x_mm >= 18_100 + radius_mm && *x_mm <= 20_900 - radius_mm;
            let gdx = i64::from(*x_mm - 19_500);
            let gdz = i64::from(*z_mm - 34_000);
            let on_gazebo = gdx * gdx + gdz * gdz <= 3_150 * 3_150;
            if !on_causeway && !on_gazebo {
                push_circle_out_of_aabb(
                    x_mm,
                    z_mm,
                    radius_mm,
                    self.pond.min_x,
                    self.pond.max_x,
                    self.pond.min_z,
                    self.pond.max_z,
                );
            }

            // Watchtower stone podium collision
            for wt in &self.watchtowers {
                push_circle_out_of_aabb(
                    x_mm,
                    z_mm,
                    radius_mm,
                    wt.x_mm - wt.half_span_mm,
                    wt.x_mm + wt.half_span_mm,
                    wt.z_mm - wt.half_span_mm,
                    wt.z_mm + wt.half_span_mm,
                );
            }
        } else if let Some(bid) = active_building
            && let Some(b) = self.buildings.iter().find(|b| b.id == bid)
        {
            // Keep actors safely within the upper-storey gallery/terrace guardrails!
            let inset = if floor_level >= 2 { 1_250 } else { 420 };
            *x_mm = (*x_mm).clamp(b.min_x + inset + radius_mm, b.max_x - inset - radius_mm);
            *z_mm = (*z_mm).clamp(b.min_z + inset + radius_mm, b.max_z - inset - radius_mm);
        }

        for w in &self.walls {
            if w.floor_level != floor_level {
                continue;
            }
            push_circle_out_of_aabb(x_mm, z_mm, radius_mm, w.min_x, w.max_x, w.min_z, w.max_z);
        }

        let mut bumped_door = None;
        for (idx, p) in self.props.iter().enumerate() {
            if p.is_destroyed || !p.kind.is_solid() || p.floor_level != floor_level {
                continue;
            }
            if p.kind == PropKind::DoorLeaf {
                let hw = p.width_mm / 2;
                let hd = p.depth_mm / 2 + 120;
                if *x_mm + radius_mm > p.x_mm - hw
                    && *x_mm - radius_mm < p.x_mm + hw
                    && *z_mm + radius_mm > p.z_mm - hd
                    && *z_mm - radius_mm < p.z_mm + hd
                {
                    bumped_door = Some(idx);
                    if !ignore_doors {
                        push_circle_out_of_aabb(
                            x_mm,
                            z_mm,
                            radius_mm,
                            p.x_mm - hw,
                            p.x_mm + hw,
                            p.z_mm - p.depth_mm / 2,
                            p.z_mm + p.depth_mm / 2,
                        );
                    }
                }
                continue;
            }
            let floor_base_y = i32::from(floor_level) * 3_450;
            if p.y_mm > floor_base_y + 400 {
                continue;
            }
            let pr = p.kind.radius_mm();
            let dx = *x_mm - p.x_mm;
            let dz = *z_mm - p.z_mm;
            let min_d = radius_mm + pr;
            let d2 = i64::from(dx) * i64::from(dx) + i64::from(dz) * i64::from(dz);
            let min_d2 = i64::from(min_d) * i64::from(min_d);
            if d2 < min_d2 {
                let d = jianghu_core::isqrt_u64(d2.max(1) as u64) as i32;
                let push = min_d - d;
                if d > 0 {
                    *x_mm += (dx * push) / d;
                    *z_mm += (dz * push) / d;
                } else {
                    *x_mm += push;
                }
            }
        }
        bumped_door
    }

    /// Blocks movement through retractable iron portcullis gates based on per-gate unlock mask
    /// (`bit g.id == 1` means gate `g` is unlocked/raised).
    pub fn resolve_maze_gate_collision_mask(
        &self,
        x_mm: &mut i32,
        z_mm: &mut i32,
        radius_mm: i32,
        unlocked_mask: u8,
    ) {
        for g in &self.maze_gates {
            if (unlocked_mask & (1u8 << (g.id & 7))) != 0 {
                continue;
            }
            push_circle_out_of_aabb(x_mm, z_mm, radius_mm, g.min_x, g.max_x, g.min_z, g.max_z);
        }
    }

    pub fn point_hits_wall(&self, x_mm: i32, z_mm: i32) -> bool {
        self.walls.iter().any(|w| {
            w.floor_level == 0
                && !w.is_stone_parapet
                && !w.is_garden_wall
                && x_mm >= w.min_x
                && x_mm <= w.max_x
                && z_mm >= w.min_z
                && z_mm <= w.max_z
        })
    }

    pub fn intact_prop_count(&self) -> usize {
        self.props.iter().filter(|p| !p.is_destroyed).count()
    }

    pub fn destroyed_prop_count(&self) -> usize {
        self.props.iter().filter(|p| p.is_destroyed).count()
    }

    fn floor(
        &mut self,
        min_x: i32,
        max_x: i32,
        min_z: i32,
        max_z: i32,
        y_mm: i32,
        style: FloorStyle,
    ) {
        self.floors.push(FloorZone {
            building_id: None,
            floor_level: 0,
            min_x,
            max_x,
            min_z,
            max_z,
            y_mm,
            style,
        });
    }

    #[allow(clippy::too_many_arguments)]
    fn floor_on(
        &mut self,
        building_id: BuildingId,
        floor_level: u8,
        min_x: i32,
        max_x: i32,
        min_z: i32,
        max_z: i32,
        y_mm: i32,
        style: FloorStyle,
    ) {
        self.floors.push(FloorZone {
            building_id: Some(building_id),
            floor_level,
            min_x,
            max_x,
            min_z,
            max_z,
            y_mm,
            style,
        });
    }

    #[allow(clippy::too_many_arguments)]
    fn wall(
        &mut self,
        building_id: Option<BuildingId>,
        min_x: i32,
        max_x: i32,
        min_z: i32,
        max_z: i32,
        height_mm: i32,
        cutaway_front: bool,
        is_partition: bool,
        has_lattice_window: bool,
        is_stone_parapet: bool,
        is_garden_wall: bool,
    ) {
        self.wall_on(
            building_id,
            0,
            0,
            min_x,
            max_x,
            min_z,
            max_z,
            height_mm,
            cutaway_front,
            is_partition,
            has_lattice_window,
            is_stone_parapet,
            is_garden_wall,
        );
    }

    #[allow(clippy::too_many_arguments)]
    fn wall_on(
        &mut self,
        building_id: Option<BuildingId>,
        floor_level: u8,
        base_y_mm: i32,
        min_x: i32,
        max_x: i32,
        min_z: i32,
        max_z: i32,
        height_mm: i32,
        cutaway_front: bool,
        is_partition: bool,
        has_lattice_window: bool,
        is_stone_parapet: bool,
        is_garden_wall: bool,
    ) {
        let id = self.walls.len() as u16;
        self.walls.push(WallDef {
            id,
            building_id,
            floor_level,
            base_y_mm,
            min_x,
            max_x,
            min_z,
            max_z,
            height_mm,
            cutaway_front,
            is_partition,
            has_lattice_window,
            is_stone_parapet,
            is_garden_wall,
        });
    }

    fn column(
        &mut self,
        building_id: Option<BuildingId>,
        x_mm: i32,
        z_mm: i32,
        height_mm: i32,
        radius_mm: i32,
        cutaway_front: bool,
    ) {
        self.columns.push(ColumnDef {
            building_id,
            floor_level: 0,
            base_y_mm: 0,
            x_mm,
            z_mm,
            height_mm,
            radius_mm,
            cutaway_front,
        });
    }

    #[allow(clippy::too_many_arguments)]
    fn column_on(
        &mut self,
        building_id: BuildingId,
        floor_level: u8,
        base_y_mm: i32,
        x_mm: i32,
        z_mm: i32,
        height_mm: i32,
        radius_mm: i32,
        cutaway_front: bool,
    ) {
        self.columns.push(ColumnDef {
            building_id: Some(building_id),
            floor_level,
            base_y_mm,
            x_mm,
            z_mm,
            height_mm,
            radius_mm,
            cutaway_front,
        });
    }

    fn prop(
        &mut self,
        building_id: Option<BuildingId>,
        kind: PropKind,
        x_mm: i32,
        z_mm: i32,
        y_mm: i32,
        yaw_u16: u16,
    ) -> u16 {
        let d = kind.radius_mm() * 2;
        self.prop_sized(building_id, kind, x_mm, z_mm, y_mm, yaw_u16, d, d)
    }

    #[allow(clippy::too_many_arguments)]
    fn prop_on(
        &mut self,
        building_id: BuildingId,
        floor_level: u8,
        kind: PropKind,
        x_mm: i32,
        z_mm: i32,
        y_mm: i32,
        yaw_u16: u16,
    ) -> u16 {
        let d = kind.radius_mm() * 2;
        self.prop_sized_on(
            Some(building_id),
            floor_level,
            kind,
            x_mm,
            z_mm,
            y_mm,
            yaw_u16,
            d,
            d,
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn prop_sized(
        &mut self,
        building_id: Option<BuildingId>,
        kind: PropKind,
        x_mm: i32,
        z_mm: i32,
        y_mm: i32,
        yaw_u16: u16,
        width_mm: i32,
        depth_mm: i32,
    ) -> u16 {
        self.prop_sized_on(
            building_id,
            0,
            kind,
            x_mm,
            z_mm,
            y_mm,
            yaw_u16,
            width_mm,
            depth_mm,
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn prop_sized_on(
        &mut self,
        building_id: Option<BuildingId>,
        floor_level: u8,
        kind: PropKind,
        x_mm: i32,
        z_mm: i32,
        y_mm: i32,
        yaw_u16: u16,
        width_mm: i32,
        depth_mm: i32,
    ) -> u16 {
        let id = self.props.len() as u16;
        let max_hp = kind.max_hp();
        self.props.push(PropDef {
            id,
            kind,
            building_id,
            floor_level,
            x_mm,
            z_mm,
            y_mm,
            yaw_u16,
            hp: max_hp,
            max_hp,
            hit_flash: 0,
            is_destroyed: false,
            width_mm,
            depth_mm,
        });
        id
    }

    #[allow(clippy::too_many_arguments)]
    fn prop_with_light(
        &mut self,
        building_id: Option<BuildingId>,
        kind: PropKind,
        x_mm: i32,
        z_mm: i32,
        y_mm: i32,
        yaw_u16: u16,
        rgb: [f32; 3],
        intensity: f32,
        range_m: f32,
    ) {
        let id = self.prop(building_id, kind, x_mm, z_mm, y_mm, yaw_u16);
        let light_y = match kind {
            PropKind::StreetLantern => y_mm + 2_650,
            PropKind::StoneLantern => y_mm + 1_420,
            PropKind::BronzeBrazier => y_mm + 1_040,
            _ => y_mm + 150,
        };
        self.lights.push(LanternLightDef {
            prop_id: id,
            x_mm,
            y_mm: light_y,
            z_mm,
            rgb,
            intensity,
            range_m,
        });
    }
}

fn push_circle_out_of_aabb(
    cx: &mut i32,
    cz: &mut i32,
    r: i32,
    min_x: i32,
    max_x: i32,
    min_z: i32,
    max_z: i32,
) {
    let qx = (*cx).clamp(min_x, max_x);
    let qz = (*cz).clamp(min_z, max_z);
    let dx = *cx - qx;
    let dz = *cz - qz;
    let d2 = i64::from(dx) * i64::from(dx) + i64::from(dz) * i64::from(dz);
    let r2 = i64::from(r) * i64::from(r);
    if d2 >= r2 {
        return;
    }
    if d2 > 0 {
        let d = jianghu_core::isqrt_u64(d2 as u64) as i32;
        let push = r - d;
        *cx += (dx * push) / d;
        *cz += (dz * push) / d;
    } else {
        let dl = (*cx - min_x).abs();
        let dr = (max_x - *cx).abs();
        let dt = (*cz - min_z).abs();
        let db = (max_z - *cz).abs();
        let m = dl.min(dr).min(dt).min(db);
        if m == dl {
            *cx = min_x - r;
        } else if m == dr {
            *cx = max_x + r;
        } else if m == dt {
            *cz = min_z - r;
        } else {
            *cz = max_z + r;
        }
    }
}

impl SettlementScene {
    fn default_districts() -> Vec<DistrictDef> {
        vec![
            DistrictDef {
                id: "district.raid.funiu_fortress",
                name_zh: "伏牛山寨 · 黑风堡",
                min_x: 46_000,
                max_x: 106_000,
                min_z: -76_000,
                max_z: -41_000,
                policy: DistrictPolicy {
                    allow_heavy_carts: false,
                    pedestrian_priority: false,
                    curfew_night_watch: true,
                    artisan_smoke_tier: 2,
                    six_doors_response_bps: 1_200,
                    market_density_bps: 0,
                },
            },
            DistrictDef {
                id: "district.raid.zhaoling_palace",
                name_zh: "昭陵秘窟 · 玄宫",
                min_x: -106_000,
                max_x: -44_000,
                min_z: -76_000,
                max_z: -41_000,
                policy: DistrictPolicy {
                    allow_heavy_carts: false,
                    pedestrian_priority: false,
                    curfew_night_watch: true,
                    artisan_smoke_tier: 0,
                    six_doors_response_bps: 500,
                    market_density_bps: 0,
                },
            },
            DistrictDef {
                id: "district.raid.blackwind_outpost",
                name_zh: "黑风外哨",
                min_x: -72_000,
                max_x: -24_000,
                min_z: -42_000,
                max_z: -18_000,
                policy: DistrictPolicy {
                    allow_heavy_carts: false,
                    pedestrian_priority: false,
                    curfew_night_watch: true,
                    artisan_smoke_tier: 1,
                    six_doors_response_bps: 2_000,
                    market_density_bps: 0,
                },
            },
            DistrictDef {
                id: "district.qinghe.qixia_garden",
                name_zh: "栖霞园林",
                min_x: 5_800,
                max_x: 38_000,
                min_z: 22_000,
                max_z: 59_000,
                policy: DistrictPolicy {
                    allow_heavy_carts: false,
                    pedestrian_priority: true,
                    curfew_night_watch: false,
                    artisan_smoke_tier: 0,
                    six_doors_response_bps: 7_000,
                    market_density_bps: 1_500,
                },
            },
            DistrictDef {
                id: "district.qinghe.bamboo_shrine",
                name_zh: "幽篁古刹",
                min_x: -112_000,
                max_x: -13_500,
                min_z: -112_000,
                max_z: 1_000,
                policy: DistrictPolicy {
                    allow_heavy_carts: false,
                    pedestrian_priority: true,
                    curfew_night_watch: false,
                    artisan_smoke_tier: 0,
                    six_doors_response_bps: 3_500,
                    market_density_bps: 500,
                },
            },
            DistrictDef {
                id: "district.qinghe.six_doors",
                name_zh: "六扇门坊",
                min_x: 9_500,
                max_x: 23_000,
                min_z: -24_000,
                max_z: 1_500,
                policy: DistrictPolicy {
                    allow_heavy_carts: false,
                    pedestrian_priority: false,
                    curfew_night_watch: true,
                    artisan_smoke_tier: 0,
                    six_doors_response_bps: 10_000,
                    market_density_bps: 2_000,
                },
            },
            DistrictDef {
                id: "district.qinghe.artisan_lane",
                name_zh: "百工坊巷",
                min_x: 23_000,
                max_x: 84_000,
                min_z: -24_000,
                max_z: 10_600,
                policy: DistrictPolicy {
                    allow_heavy_carts: true,
                    pedestrian_priority: false,
                    curfew_night_watch: false,
                    artisan_smoke_tier: 2,
                    six_doors_response_bps: 7_500,
                    market_density_bps: 7_200,
                },
            },
            DistrictDef {
                id: "district.qinghe.canal_quay",
                name_zh: "清河水岸",
                min_x: -112_000,
                max_x: 112_000,
                min_z: 10_600,
                max_z: 20_900,
                policy: DistrictPolicy {
                    allow_heavy_carts: true,
                    pedestrian_priority: true,
                    curfew_night_watch: false,
                    artisan_smoke_tier: 0,
                    six_doors_response_bps: 8_000,
                    market_density_bps: 8_000,
                },
            },
            DistrictDef {
                id: "district.qinghe.south_farmland",
                name_zh: "南郊麦茶田",
                min_x: -54_000,
                max_x: -1_400,
                min_z: 42_000,
                max_z: 86_000,
                policy: DistrictPolicy {
                    allow_heavy_carts: true,
                    pedestrian_priority: false,
                    curfew_night_watch: false,
                    artisan_smoke_tier: 0,
                    six_doors_response_bps: 4_500,
                    market_density_bps: 3_000,
                },
            },
            DistrictDef {
                id: "district.qinghe.south_meadow",
                name_zh: "南岸草甸",
                min_x: -112_000,
                max_x: 5_800,
                min_z: 20_900,
                max_z: 42_000,
                policy: DistrictPolicy {
                    allow_heavy_carts: false,
                    pedestrian_priority: true,
                    curfew_night_watch: false,
                    artisan_smoke_tier: 0,
                    six_doors_response_bps: 5_000,
                    market_density_bps: 2_000,
                },
            },
            DistrictDef {
                id: "district.qinghe.market_street",
                name_zh: "酒楼市坊",
                min_x: -112_000,
                max_x: 112_000,
                min_z: -112_000,
                max_z: 112_000,
                policy: DistrictPolicy {
                    allow_heavy_carts: true,
                    pedestrian_priority: false,
                    curfew_night_watch: false,
                    artisan_smoke_tier: 1,
                    six_doors_response_bps: 9_000,
                    market_density_bps: 9_500,
                },
            },
        ]
    }

    pub fn district_at(&self, x_mm: i32, z_mm: i32) -> &DistrictDef {
        self.districts
            .iter()
            .find(|d| (d.min_x..=d.max_x).contains(&x_mm) && (d.min_z..=d.max_z).contains(&z_mm))
            .unwrap_or(&self.districts[self.districts.len() - 1])
    }

    /// Deterministic ground elevation matching the central arched *Hongqiao* rainbow bridge camber.
    #[inline]
    pub fn ground_height_mm(&self, x_mm: i32, z_mm: i32) -> i32 {
        if (-7_000..=-1_800).contains(&x_mm) && (11_250..=20_150).contains(&z_mm) {
            let dy = i64::from(z_mm - 15_700).abs().min(4_450);
            let span = 4_450i64;
            let num = (span * span - dy * dy) * 1_560;
            return 115 + (num / (span * span)) as i32;
        }
        0
    }

    #[allow(clippy::too_many_arguments)]
    fn add_heyuan_compound(
        &mut self,
        min_x: i32,
        max_x: i32,
        min_z: i32,
        max_z: i32,
        gallery_main: bool,
        use_slate: bool,
        roof_tint: [f32; 3],
        wing_roof_tint: [f32; 3],
        plaster_tint: [f32; 3],
        trim_tint: [f32; 3],
        tree_a: TreeKind,
        tree_b: TreeKind,
    ) {
        let w = max_x - min_x;
        let d = max_z - min_z;
        let main_d = (d * 38) / 100;
        let wing_w = (w * 25) / 100;
        let wing_z0 = min_z + main_d + 450;
        let wing_z1 = max_z - 2_300;
        let cx = (min_x + max_x) / 2;
        let cy = (wing_z0 + max_z) / 2;

        // Inner paved courtyard stone ground + perimeter low tiled garden enclosure wall
        self.floor(
            min_x + 200,
            max_x - 200,
            min_z + 200,
            max_z - 200,
            14,
            FloorStyle::CourtyardStone,
        );
        self.wall(
            None,
            min_x,
            cx - 1_550,
            max_z - 420,
            max_z,
            1_850,
            false,
            false,
            false,
            false,
            true,
        );
        self.wall(
            None,
            cx + 1_550,
            max_x,
            max_z - 420,
            max_z,
            1_850,
            false,
            false,
            false,
            false,
            true,
        );
        self.wall(
            None,
            min_x,
            min_x + 400,
            wing_z1,
            max_z,
            1_850,
            false,
            false,
            false,
            false,
            true,
        );
        self.wall(
            None,
            max_x - 400,
            max_x,
            wing_z1,
            max_z,
            1_850,
            false,
            false,
            false,
            false,
            true,
        );

        let wings = [
            // Main northern hall (*zhengfang*)
            (
                min_x,
                max_x,
                min_z,
                min_z + main_d,
                3_350,
                gallery_main,
                use_slate,
                roof_tint,
            ),
            // West wing (*xi xiangfang*)
            (
                min_x,
                min_x + wing_w,
                wing_z0,
                wing_z1,
                2_720,
                false,
                !use_slate,
                wing_roof_tint,
            ),
            // East wing (*dong xiangfang*)
            (
                max_x - wing_w,
                max_x,
                wing_z0,
                wing_z1,
                2_720,
                false,
                !use_slate,
                wing_roof_tint,
            ),
            // Compact covered vermilion south gatehouse (*chuihuamen*)
            (
                cx - 1_650,
                cx + 1_650,
                max_z - 950,
                max_z + 180,
                2_380,
                false,
                false,
                roof_tint,
            ),
        ];
        for (x0, x1, z0, z1, wh, gal, slate, rt) in wings {
            let bid = self.buildings.len().min(254) as u8;
            self.buildings.push(BuildingDef {
                id: bid,
                name_zh: "宋韵合院",
                district_zh: "合院坊",
                banner_text: "",
                min_x: x0,
                max_x: x1,
                min_z: z0,
                max_z: z1,
                wall_height_mm: wh,
                ridge_height_mm: wh + if gal { 2_350 } else { 1_650 },
                has_upper_gallery: gal,
                is_background_shell: true,
                use_slate_roof: slate,
                has_forge_hearth: false,
                roof_tint: rt,
                plaster_tint,
                trim_tint,
            });
            self.wall(
                Some(bid),
                x0,
                x1,
                z0,
                z1,
                wh,
                false,
                false,
                false,
                false,
                false,
            );
        }

        // Lush inner courtyard ornamental trees seated cleanly clear of wing eaves
        let tx_off = (w / 9).clamp(1_150, 1_850);
        self.trees.push(TreeDef {
            x_mm: cx - tx_off,
            z_mm: cy - 180,
            scale_bps: 6_800,
            kind: tree_a,
        });
        self.trees.push(TreeDef {
            x_mm: cx + tx_off,
            z_mm: cy + 280,
            scale_bps: 6_400,
            kind: tree_b,
        });
        self.rocks.push(RockDef {
            x_mm: cx + 700,
            z_mm: cy - 750,
            scale_bps: 8_600,
            yaw_u16: (cx as u16).wrapping_mul(17),
            is_taihu: true,
        });
        self.prop(None, PropKind::StoneLantern, cx - 800, cy + 500, 14, 0);
        self.prop(
            None,
            PropKind::WineVat,
            min_x + wing_w + 850,
            min_z + main_d + 900,
            14,
            0,
        );
    }

    #[allow(clippy::too_many_arguments)]
    fn add_curved_path(
        &mut self,
        p0: (i32, i32),
        p1: (i32, i32),
        p2: (i32, i32),
        steps: usize,
        width_mm: i32,
        y_mm: i32,
        is_curbed: bool,
    ) {
        let eval = |i: usize| -> (i32, i32) {
            let t = i as i64;
            let n = steps as i64;
            let u = n - t;
            let denom = n * n;
            let x =
                (u * u * i64::from(p0.0) + 2 * u * t * i64::from(p1.0) + t * t * i64::from(p2.0))
                    / denom;
            let z =
                (u * u * i64::from(p0.1) + 2 * u * t * i64::from(p1.1) + t * t * i64::from(p2.1))
                    / denom;
            (x as i32, z as i32)
        };
        for i in 0..steps {
            let (x0, z0) = eval(i);
            let (x1, z1) = eval(i + 1);
            let dx = x1 - x0;
            let dz = z1 - z0;
            let d2 = (i64::from(dx) * i64::from(dx) + i64::from(dz) * i64::from(dz)) as u64;
            let len = jianghu_core::isqrt_u64(d2) as i32 + 420;
            let yaw = jianghu_core::atan2_u16(dz, dx);
            self.curved_paths.push(PathSegmentDef {
                cx_mm: (x0 + x1) / 2,
                cz_mm: (z0 + z1) / 2,
                y_mm,
                length_mm: len,
                width_mm,
                yaw_u16: yaw,
                is_curbed,
            });
        }
    }

    fn build_m3_urbanism(&mut self, trng: &mut jianghu_core::RngStream) {
        // 1. Replace 6 formerly monolithic rectangles with multi-wing walled *heyuan* compounds
        self.add_heyuan_compound(
            -30_600,
            -13_400,
            22_800,
            34_400,
            false,
            false,
            [0.33, 0.30, 0.27],
            [0.26, 0.32, 0.34],
            [0.89, 0.85, 0.77],
            [0.46, 0.22, 0.14],
            TreeKind::Maple,
            TreeKind::Ginkgo,
        );
        self.add_heyuan_compound(
            -15_400,
            4_200,
            -40_200,
            -25_200,
            true,
            false,
            [0.28, 0.33, 0.40],
            [0.31, 0.35, 0.34],
            [0.91, 0.87, 0.78],
            [0.52, 0.20, 0.14],
            TreeKind::Ginkgo,
            TreeKind::Maple,
        );
        self.add_heyuan_compound(
            12_600,
            29_400,
            -40_000,
            -25_600,
            false,
            true,
            [0.24, 0.30, 0.37],
            [0.32, 0.29, 0.26],
            [0.88, 0.85, 0.79],
            [0.22, 0.29, 0.38],
            TreeKind::Pine,
            TreeKind::Ginkgo,
        );
        self.add_heyuan_compound(
            47_200,
            63_400,
            -14_800,
            -1_400,
            true,
            false,
            [0.34, 0.28, 0.25],
            [0.26, 0.31, 0.37],
            [0.90, 0.86, 0.78],
            [0.50, 0.20, 0.14],
            TreeKind::Maple,
            TreeKind::Birch,
        );
        // Southeast waterfront compound (39.2..55.4, 22.2..34.4) replaced in M14 by playable Region 3 (`南岸渔港 · 碧波苇荡`)!
        self.add_heyuan_compound(
            -53_000,
            -37_600,
            23_400,
            35_600,
            false,
            true,
            [0.27, 0.30, 0.34],
            [0.38, 0.31, 0.24],
            [0.86, 0.82, 0.74],
            [0.38, 0.24, 0.16],
            TreeKind::Birch,
            TreeKind::Maple,
        );

        // 2. Organic grassy willow cove promontories softening parallel outer canal banks
        //    (positioned strictly outside the central z = 14.3..17.3 m boat shipping channel)
        for &(cx, cz, rx, rz) in &[
            (-25_400, 19_250, 4_200, 1_450),
            (30_800, 12_200, 4_000, 1_350),
            (46_400, 19_150, 4_600, 1_450),
            (-45_200, 12_300, 4_500, 1_400),
        ] {
            self.cove_banks.push(CoveBankDef {
                cx_mm: cx,
                cz_mm: cz,
                rx_mm: rx,
                rz_mm: rz,
            });
            self.trees.push(TreeDef {
                x_mm: cx,
                z_mm: cz,
                scale_bps: 10_200,
                kind: TreeKind::Willow,
            });
            self.rocks.push(RockDef {
                x_mm: cx + rx / 2,
                z_mm: cz,
                scale_bps: 9_800,
                yaw_u16: (cx as u16).wrapping_mul(31),
                is_taihu: false,
            });
            for k in -2..=2 {
                self.ground_cover.push(GroundCoverDef {
                    x_mm: cx + k * 950,
                    z_mm: cz + if cz > 15_000 { -980 } else { 980 },
                    y_mm: -180,
                    scale_bps: 11_200,
                    yaw_u16: ((k + 4) as u16) * 9_100,
                    kind: GroundCoverKind::RiverReed,
                });
            }
        }

        // 3. Composite dressed-granite curb edging strips & canal mooring bollards
        let bridges_snap = self.bridges.clone();
        let crosses_bridge = |x0: i32, x1: i32| {
            bridges_snap
                .iter()
                .any(|b| x1 > b.min_x - 300 && x0 < b.max_x + 300)
        };
        let mut x = -76_000;
        while x < 76_000 {
            let x1 = (x + 3_800).min(76_000);
            if !crosses_bridge(x, x1) {
                // Raised granite quay lip lining north & south canal embankments
                self.curbs.push(CurbStripDef {
                    min_x: x,
                    max_x: x1,
                    min_z: 11_820,
                    max_z: 12_080,
                    height_mm: 145,
                    is_bollard: false,
                });
                self.curbs.push(CurbStripDef {
                    min_x: x,
                    max_x: x1,
                    min_z: 19_320,
                    max_z: 19_580,
                    height_mm: 145,
                    is_bollard: false,
                });
                // Street-to-promenade transition curb along north RiverApron edge
                self.curbs.push(CurbStripDef {
                    min_x: x,
                    max_x: x1,
                    min_z: 10_460,
                    max_z: 10_680,
                    height_mm: 88,
                    is_bollard: false,
                });
                self.curbs.push(CurbStripDef {
                    min_x: x,
                    max_x: x1,
                    min_z: 20_740,
                    max_z: 20_960,
                    height_mm: 88,
                    is_bollard: false,
                });
                // Rhythmic carved granite mooring bollards every other segment
                if ((x + 76_000) / 3_800) % 2 == 0 {
                    let bx = (x + x1) / 2;
                    for bz in [11_950, 19_450] {
                        self.curbs.push(CurbStripDef {
                            min_x: bx - 110,
                            max_x: bx + 110,
                            min_z: bz - 110,
                            max_z: bz + 110,
                            height_mm: 520,
                            is_bollard: true,
                        });
                    }
                }
            }
            x += 4_000;
        }
        // South grand post-road granite side curbing (skipping east-west garden boulevard)
        for &(z0, z1) in &[(21_200, 41_600), (46_000, 74_000)] {
            for &cx in &[-7_480, -1_520] {
                self.curbs.push(CurbStripDef {
                    min_x: cx,
                    max_x: cx + 240,
                    min_z: z0,
                    max_z: z1,
                    height_mm: 92,
                    is_bollard: false,
                });
            }
        }
        // Northern artisan boulevard side curbing
        for &(bx0, bx1) in &[(-26_000, 5_900), (10_600, 19_800), (23_900, 42_200)] {
            self.curbs.push(CurbStripDef {
                min_x: bx0,
                max_x: bx1,
                min_z: -23_300,
                max_z: -23_080,
                height_mm: 86,
                is_bollard: false,
            });
            self.curbs.push(CurbStripDef {
                min_x: bx0,
                max_x: bx1,
                min_z: -19_120,
                max_z: -18_900,
                height_mm: 86,
                is_bollard: false,
            });
        }

        // 4. Integrated quay/promenade lantern posts (`promenade_lamp.glb`) — video's night-lit path look
        let lamp_xs = [
            -52_000, -41_200, -28_000, -19_400, -10_200, 1_400, 10_600, 18_200, 29_200, 38_400,
            49_200,
        ];
        for (i, &lx) in lamp_xs.iter().enumerate() {
            let hero_zone = (-22_000..=32_000).contains(&lx);
            self.promenade_lamps.push(PromenadeLampDef {
                x_mm: lx,
                z_mm: 10_920,
                y_mm: 28,
                emit_point_light: hero_zone && i.is_multiple_of(2),
            });
            self.promenade_lamps.push(PromenadeLampDef {
                x_mm: lx + 1_600,
                z_mm: 20_420,
                y_mm: 28,
                emit_point_light: hero_zone && !i.is_multiple_of(2),
            });
        }
        // Flanking lamps along south post-road, Qixia moon-gate entry, Artisan Lane & watchtower plaza
        for &(lx, lz, lit) in &[
            (-7_600, 27_400, false),
            (-1_200, 27_400, true),
            (-7_600, 35_800, true),
            (-1_200, 35_800, false),
            (-7_600, 48_800, false),
            (-1_200, 48_800, false),
            (16_600, 24_200, true),
            (22_400, 24_200, false),
            (16_600, 41_400, false),
            (22_400, 41_400, true),
            (24_800, -1_200, true),
            (33_600, -1_200, true),
            (42_800, -1_200, false),
            (5_000, -24_000, true),
            (11_400, -24_000, true),
            (-16_400, -4_000, true),
        ] {
            self.promenade_lamps.push(PromenadeLampDef {
                x_mm: lx,
                z_mm: lz,
                y_mm: 16,
                emit_point_light: lit,
            });
        }

        // 5. Sweeping curved stone-curbed scenic park & meadow promenades (breaking strict grid lines)
        self.add_curved_path(
            (-7_500, 26_200),
            (-14_500, 36_800),
            (-29_800, 39_600),
            14,
            1_950,
            15,
            true,
        );
        self.add_curved_path(
            (-14_500, 36_800),
            (-11_200, 39_800),
            (-14_200, 42_600),
            6,
            1_650,
            15,
            true,
        );
        self.add_curved_path(
            (21_000, 24_000),
            (34_200, 27_200),
            (31_600, 38_800),
            12,
            1_550,
            16,
            true,
        );
        self.add_curved_path(
            (17_800, 24_000),
            (7_200, 27_800),
            (9_400, 39_400),
            12,
            1_550,
            16,
            true,
        );
        self.add_curved_path(
            (-23_800, -1_800),
            (-29_800, -6_200),
            (-29_400, -14_200),
            9,
            1_650,
            13,
            false,
        );

        // 6. Loaded Blender spoked `oxcart.glb` props parked strictly in heavy-cart-permitted districts
        for &(cx, cz, yaw) in &[
            (25_200, 2_100, 2_200u16),
            (47_800, 2_300, 31_400),
            (6_200, 10_950, 64_400),
            (-11_800, 46_200, 15_800),
        ] {
            if self.district_at(cx, cz).policy.allow_heavy_carts {
                self.prop(None, PropKind::MerchantCart, cx, cz, 18, yaw);
            }
        }

        // 7. Hybrid "Two Trees Per Person" landscaping: structured avenue rows + organic pocket clusters
        for (i, &ax) in [-58_000, -49_000, -23_200, 35_200, 48_400, 59_600]
            .iter()
            .enumerate()
        {
            let kind = if i.is_multiple_of(2) {
                TreeKind::Willow
            } else {
                TreeKind::Ginkgo
            };
            self.trees.push(TreeDef {
                x_mm: ax,
                z_mm: 10_850,
                scale_bps: 10_600,
                kind,
            });
            self.trees.push(TreeDef {
                x_mm: ax + 2_400,
                z_mm: 20_550,
                scale_bps: 10_800,
                kind: TreeKind::Willow,
            });
        }
        // Formal golden-ginkgo & birch axial boulevard lining the south post-road & garden avenue
        for &(tx, tz, kind) in &[
            (-9_000, 25_600, TreeKind::Ginkgo),
            (200, 25_600, TreeKind::Ginkgo),
            (-9_000, 33_400, TreeKind::Birch),
            (200, 33_400, TreeKind::Ginkgo),
            (-9_000, 41_000, TreeKind::Ginkgo),
            (200, 41_000, TreeKind::Maple),
            (-9_000, 50_600, TreeKind::Birch),
            (200, 55_400, TreeKind::Ginkgo),
            (11_400, 46_400, TreeKind::Maple),
            (28_400, 46_400, TreeKind::Ginkgo),
            (36_800, 46_400, TreeKind::Birch),
            (45_400, 40_400, TreeKind::Maple),
            (45_400, 10_600, TreeKind::Ginkgo),
            (54_800, -18_200, TreeKind::Maple),
            (37_800, -22_800, TreeKind::Ginkgo),
            (-6_800, -22_600, TreeKind::Ginkgo),
            (-18_200, -22_600, TreeKind::Maple),
            (21_800, -15_800, TreeKind::Ginkgo),
            (46_600, -16_200, TreeKind::Maple),
            (44_400, -22_600, TreeKind::Pine),
        ] {
            self.trees.push(TreeDef {
                x_mm: tx,
                z_mm: tz,
                scale_bps: 9_800,
                kind,
            });
        }
        // Seeded randomized organic urban pocket clusters threading through seams & greenbelt edges
        let pocket_kinds = [
            TreeKind::Maple,
            TreeKind::Ginkgo,
            TreeKind::Birch,
            TreeKind::Willow,
            TreeKind::Pine,
        ];
        for &(cx, cz, radius, count) in &[
            (-28_000, 42_500, 6_500, 6),
            (48_000, 39_000, 6_000, 6),
            (4_000, 56_000, 5_500, 5),
            (-34_000, -28_000, 7_000, 7),
            (46_000, -42_000, 8_000, 7),
            (-22_000, -42_000, 7_500, 7),
            (36_000, 64_000, 8_500, 8),
            (-42_000, 62_000, 8_000, 8),
        ] {
            for _ in 0..count {
                let tx = cx + trng.range_i32(-radius, radius);
                let tz = cz + trng.range_i32(-radius, radius);
                if self.buildings.iter().any(|b| {
                    tx > b.min_x - 2_200
                        && tx < b.max_x + 2_200
                        && tz > b.min_z - 2_200
                        && tz < b.max_z + 2_200
                }) {
                    continue;
                }
                if self.crops.iter().any(|c| {
                    tx > c.min_x - 1_500
                        && tx < c.max_x + 1_500
                        && tz > c.min_z - 1_500
                        && tz < c.max_z + 1_500
                }) {
                    continue;
                }
                let kind = pocket_kinds[(trng.next_u32() as usize) % pocket_kinds.len()];
                self.trees.push(TreeDef {
                    x_mm: tx,
                    z_mm: tz,
                    scale_bps: trng.range_i32(8_600, 12_800),
                    kind,
                });
            }
        }

        // M7 raid zones are applied at the end of `build_qinghe` after outer woodland/ground-cover generation.
    }

    fn push_raid_wall(&mut self, min_x: i32, max_x: i32, min_z: i32, max_z: i32, height_mm: i32) {
        let id = self.walls.len() as u16;
        self.walls.push(WallDef {
            id,
            building_id: None,
            floor_level: 0,
            base_y_mm: 0,
            min_x,
            max_x,
            min_z,
            max_z,
            height_mm,
            cutaway_front: false,
            is_partition: false,
            has_lattice_window: false,
            is_stone_parapet: true,
            is_garden_wall: false,
        });
    }

    fn clear_raid_footprint(&mut self, min_x: i32, max_x: i32, min_z: i32, max_z: i32) {
        self.trees.retain(|t| {
            !(t.x_mm >= min_x - 2_800
                && t.x_mm <= max_x + 4_600
                && t.z_mm >= min_z - 2_800
                && t.z_mm <= max_z + 5_600)
        });
        self.mounds.retain(|m| {
            !(m.x_mm + m.rx_mm >= min_x
                && m.x_mm - m.rx_mm <= max_x
                && m.z_mm + m.rz_mm >= min_z
                && m.z_mm - m.rz_mm <= max_z)
        });
        self.ground_cover.retain(|g| {
            !(g.x_mm >= min_x && g.x_mm <= max_x && g.z_mm >= min_z && g.z_mm <= max_z)
        });
        let mut removed_bids = Vec::new();
        self.buildings.retain(|b| {
            let remove = b.is_background_shell
                && b.max_x >= min_x - 1_500
                && b.min_x <= max_x + 1_500
                && b.max_z >= min_z - 1_500
                && b.min_z <= max_z + 1_500;
            if remove {
                removed_bids.push(b.id);
            }
            !remove
        });
        if !removed_bids.is_empty() {
            self.walls
                .retain(|w| !w.building_id.is_some_and(|id| removed_bids.contains(&id)));
        }
        self.rocks.retain(|r| {
            !(r.x_mm >= min_x && r.x_mm <= max_x && r.z_mm >= min_z && r.z_mm <= max_z)
        });
        // Clear stray outdoor bamboo clumps that would clip cutaway stronghold/labyrinth interiors
        self.props.retain(|p| {
            p.kind != PropKind::BambooClump
                || !(p.x_mm >= min_x - 1_500
                    && p.x_mm <= max_x + 2_400
                    && p.z_mm >= min_z - 1_500
                    && p.z_mm <= max_z + 2_800)
        });
        for (i, p) in self.props.iter_mut().enumerate() {
            p.id = i as u16;
        }
    }

    /// Compiles 3 seamless zero-P2W raid zones connected along the northern frontier:
    /// 1. `伏牛山寨 · 黑风堡` (NE walled stone fortress keep & warlord dais)
    /// 2. `昭陵秘窟 · 玄宫` (NW sunken ancient underground palace colonnade & altar)
    /// 3. `黑风外哨` (West bandit stockade outpost bridging the bamboo shrine north)
    ///
    /// Plus 6 deterministic treasure chests (`珍品` / `绝品` / `传世`).
    fn apply_m7_raid_zones(&mut self) {
        // --- 1. Northeast Stone Fortress: 伏牛山寨 · 黑风堡 (x: 48..80 m, z: -74..-44 m) ---
        self.clear_raid_footprint(48_000, 104_500, -74_000, -44_000);
        let armory_id = self
            .buildings
            .iter()
            .map(|b| b.id)
            .max()
            .map_or(0, |m| m.saturating_add(1));
        self.raid_sites.push(RaidSiteDef {
            kind: RaidSiteKind::Fortress,
            name_zh: "伏牛山寨",
            subtitle_zh: "黑风堡 · 孤堡秘境",
            min_x: 48_000,
            max_x: 80_000,
            min_z: -74_000,
            max_z: -44_000,
            altar_x_mm: 64_000,
            altar_z_mm: -60_000,
        });
        // Flagstone approach spur linking northern artisan boulevard north into the gatehouse
        self.floor(61_200, 66_800, -44_000, -21_000, 14, FloorStyle::DirtTrail);
        self.floor(
            48_200,
            79_800,
            -73_800,
            -44_200,
            20,
            FloorStyle::ConstableSlate,
        );
        self.floor(
            54_000,
            74_000,
            -71_500,
            -63_500,
            28,
            FloorStyle::FlagstoneStreet,
        );
        self.floor(
            60_800,
            67_200,
            -63_500,
            -44_400,
            26,
            FloorStyle::ClaySettsLane,
        );
        // Perimeter stone ramparts (north/west tall battlements; east parapet opens a 5.6 m archway
        // into cutaway `黑风堡 · 军械议事厅`, south parapet stays low for clear isometric view)
        self.push_raid_wall(48_000, 80_000, -74_200, -72_800, 3_600);
        self.push_raid_wall(47_800, 49_200, -74_000, -44_000, 3_400);
        self.push_raid_wall(78_800, 80_200, -74_000, -62_300, 1_550);
        self.push_raid_wall(78_800, 80_200, -56_700, -44_000, 1_550);
        self.push_raid_wall(48_000, 60_800, -45_200, -43_800, 1_550);
        self.push_raid_wall(67_200, 80_000, -45_200, -43_800, 1_550);
        // Inner timber bailey props, braziers, war drums, powder kegs & destructible garrison crates
        for &(bx, bz) in &[
            (59_800, -46_600),
            (68_200, -46_600),
            (56_500, -55_000),
            (71_500, -55_000),
            (56_500, -64_800),
            (71_500, -64_800),
            (60_400, -69_600),
            (67_600, -69_600),
        ] {
            self.prop(None, PropKind::BronzeBrazier, bx, bz, 26, 0);
        }
        for &(wx, wz, yaw) in &[
            (52_200, -50_200, 0u16),
            (52_200, -54_600, 0),
            (75_800, -50_200, 32_768),
            (75_800, -54_600, 32_768),
            (53_800, -69_200, 16_384),
            (74_200, -69_200, 16_384),
        ] {
            self.prop(None, PropKind::WeaponRack, wx, wz, 24, yaw);
        }
        for &(dx, dz) in &[(58_600, -62_400), (69_400, -62_400)] {
            self.prop(None, PropKind::WarDrum, dx, dz, 26, 0);
        }
        for &(kx, kz) in &[(58_400, -57_600), (69_600, -57_600), (74_800, -59_500)] {
            self.prop(None, PropKind::PowderKeg, kx, kz, 24, 0);
        }
        for &(cx, cz) in &[
            (52_400, -60_200),
            (53_800, -60_800),
            (75_400, -64_200),
            (74_100, -65_000),
            (56_200, -49_200),
            (71_800, -49_200),
        ] {
            self.prop(None, PropKind::TimberCrate, cx, cz, 24, 4_200);
        }
        self.prop(None, PropKind::WineVat, 51_800, -64_800, 24, 0);
        self.prop(None, PropKind::WineVat, 76_200, -66_400, 24, 0);
        self.prop(None, PropKind::InkScreen, 64_000, -70_600, 30, 0);

        // --- 1b. Walkable Cutaway Fortress Armory & War-Room: 黑风堡 · 军械议事厅 ---
        // Connected east off `伏牛山寨 · 黑风堡` (`x: 80..101 m, z: -71..-48 m`), peeling roof,
        // south facade, east facade, and interior partition when entered; packed with chain-detonating
        // `火药桶` powder kegs and the 8th deterministic 6★ chest `堡主密库兵匣`.
        self.buildings.push(BuildingDef {
            id: armory_id,
            name_zh: "黑风堡 · 军械议事厅",
            district_zh: "伏牛山寨",
            banner_text: "黑风军械",
            min_x: 80_000,
            max_x: 101_000,
            min_z: -71_000,
            max_z: -48_000,
            wall_height_mm: 3_600,
            ridge_height_mm: 5_600,
            has_upper_gallery: false,
            is_background_shell: false,
            use_slate_roof: true,
            has_forge_hearth: false,
            roof_tint: [0.24, 0.22, 0.23],
            plaster_tint: [0.64, 0.56, 0.48],
            trim_tint: [0.56, 0.16, 0.12],
        });
        self.rooms.push(RoomDef {
            building_id: armory_id,
            name_zh: "军械库 · 火药棚",
            min_x: 80_000,
            max_x: 90_500,
            min_z: -71_000,
            max_z: -48_000,
        });
        self.rooms.push(RoomDef {
            building_id: armory_id,
            name_zh: "议事厅 · 堡主密库",
            min_x: 90_500,
            max_x: 101_000,
            min_z: -71_000,
            max_z: -48_000,
        });
        self.floor(
            77_500,
            80_500,
            -62_300,
            -56_700,
            28,
            FloorStyle::FlagstoneStreet,
        );
        self.floor(80_100, 90_500, -70_850, -48_150, 48, FloorStyle::ForgeBrick);
        self.floor(
            90_500,
            100_850,
            -70_850,
            -48_150,
            52,
            FloorStyle::WarmPinePlank,
        );
        self.floor(
            80_000,
            99_200,
            -61_800,
            -57_200,
            58,
            FloorStyle::FlagstoneStreet,
        );
        let aw = 420;
        let ah = 3_600;
        // Permanent north wall & west wall (back faces relative to SE isometric camera)
        self.wall(
            Some(armory_id),
            80_000,
            101_000,
            -71_000,
            -71_000 + aw,
            ah,
            false,
            false,
            false,
            false,
            false,
        );
        self.wall(
            Some(armory_id),
            80_000,
            80_000 + aw,
            -71_000,
            -62_300,
            ah,
            false,
            false,
            false,
            false,
            false,
        );
        self.wall(
            Some(armory_id),
            80_000,
            80_000 + aw,
            -56_700,
            -48_000,
            ah,
            true,
            false,
            false,
            false,
            false,
        );
        // Cutaway south wall & east facade (`cutaway_front = true`)
        self.wall(
            Some(armory_id),
            80_000,
            101_000,
            -48_000 - aw,
            -48_000,
            ah,
            true,
            false,
            false,
            false,
            false,
        );
        self.wall(
            Some(armory_id),
            101_000 - aw,
            101_000,
            -71_000,
            -48_000,
            ah,
            true,
            false,
            false,
            false,
            false,
        );
        // Interior timber partition separating `军械库` from `议事厅`
        self.wall(
            Some(armory_id),
            90_300,
            90_700,
            -70_580,
            -62_000,
            3_000,
            true,
            true,
            false,
            false,
            false,
        );
        self.wall(
            Some(armory_id),
            90_300,
            90_700,
            -57_000,
            -48_420,
            3_000,
            true,
            true,
            false,
            false,
            false,
        );
        for &cx in &[80_300, 85_400, 90_500, 95_600, 100_700] {
            self.column(Some(armory_id), cx, -70_700, ah + 120, 200, false);
            self.column(Some(armory_id), cx, -48_300, ah + 120, 200, true);
        }
        for &cz in &[-62_200, -56_800] {
            self.column(Some(armory_id), 80_300, cz, ah + 120, 200, false);
            self.column(Some(armory_id), 90_500, cz, 3_100, 180, true);
            self.column(Some(armory_id), 100_700, cz, ah + 120, 200, true);
        }
        // Explosive `火药桶` powder keg chain across `军械库 · 火药棚` (2.6-3.2 m spacing for chain blast!)
        for &(kx, kz) in &[
            (83_200, -61_400),
            (84_200, -58_200),
            (86_600, -59_600),
            (89_000, -57_400),
            (87_600, -63_000),
        ] {
            self.prop(Some(armory_id), PropKind::PowderKeg, kx, kz, 54, 0);
        }
        // Garrison armory weapon racks, blacksmith anvil, war drums, braziers & strategy table
        for &(wx, wz, yaw) in &[
            (83_000, -68_200, 16_384u16),
            (87_200, -68_200, 16_384),
            (83_000, -50_800, 16_384),
            (87_200, -50_800, 16_384),
        ] {
            self.prop(Some(armory_id), PropKind::WeaponRack, wx, wz, 52, yaw);
        }
        self.prop(
            Some(armory_id),
            PropKind::ForgeAnvil,
            82_600,
            -64_800,
            52,
            0,
        );
        self.prop(Some(armory_id), PropKind::WarDrum, 92_400, -65_200, 54, 0);
        self.prop(Some(armory_id), PropKind::WarDrum, 92_400, -53_800, 54, 0);
        for &(bx, bz) in &[
            (83_200, -54_600),
            (92_800, -62_800),
            (92_800, -56_200),
            (98_600, -65_400),
            (98_600, -53_600),
        ] {
            self.prop(Some(armory_id), PropKind::BronzeBrazier, bx, bz, 56, 0);
        }
        self.prop(Some(armory_id), PropKind::TeaTable, 94_800, -66_400, 54, 0);
        self.prop(
            Some(armory_id),
            PropKind::TimberCrate,
            98_200,
            -68_000,
            54,
            3_600,
        );
        self.prop(
            Some(armory_id),
            PropKind::TimberCrate,
            98_200,
            -51_000,
            54,
            11_400,
        );
        self.prop(
            Some(armory_id),
            PropKind::InkScreen,
            99_600,
            -59_500,
            58,
            16_384,
        );

        // --- 2. Northwest Sunken Underground Palace: 昭陵秘窟 · 玄宫 (x: -80..-46 m, z: -74..-44 m) ---
        self.clear_raid_footprint(-80_000, -46_000, -74_000, -44_000);
        self.raid_sites.push(RaidSiteDef {
            kind: RaidSiteKind::UndergroundPalace,
            name_zh: "昭陵地宫",
            subtitle_zh: "秘窟玄宫 · 传世秘藏",
            min_x: -80_000,
            max_x: -46_000,
            min_z: -74_000,
            max_z: -44_000,
            altar_x_mm: -63_000,
            altar_z_mm: -58_800,
        });
        self.floor(
            -66_000,
            -60_000,
            -44_000,
            -24_000,
            14,
            FloorStyle::CourtyardStone,
        );
        self.floor(
            -79_800,
            -46_200,
            -73_800,
            -44_200,
            18,
            FloorStyle::ConstableSlate,
        );
        self.floor(
            -66_400,
            -59_600,
            -71_800,
            -44_400,
            26,
            FloorStyle::FlagstoneStreet,
        );
        self.floor(
            -76_500,
            -49_500,
            -62_400,
            -55_200,
            24,
            FloorStyle::CourtyardStone,
        );
        self.clear_raid_footprint(-104_500, -79_000, -73_500, -46_500);
        let tomb_id = self
            .buildings
            .iter()
            .map(|b| b.id)
            .max()
            .map_or(0, |m| m.saturating_add(1));
        self.push_raid_wall(-80_000, -46_000, -74_200, -72_600, 3_800);
        // West curtain wall splits cleanly around the 5.6 m carved archway into `昭陵地宫 · 秘藏偏殿`;
        // south dividing rampart tags `Some(tomb_id)` + `cutaway_front` so entering the tomb peels it
        // cleanly down to its stone plinth for an unobstructed view of `前厅 · 兵马石室` combat!
        self.push_raid_wall(-80_200, -78_600, -74_000, -62_300, 3_600);
        self.wall(
            Some(tomb_id),
            -80_200,
            -78_600,
            -56_700,
            -44_000,
            3_600,
            true,
            false,
            false,
            false,
            false,
        );
        self.push_raid_wall(-47_400, -45_800, -74_000, -44_000, 1_400);
        self.push_raid_wall(-80_000, -66_600, -45_400, -43_800, 1_400);
        self.push_raid_wall(-59_400, -46_000, -45_400, -43_800, 1_400);
        // Sacrificial bronze ding braziers & stone lanterns flanking the ancient spirit-way
        for &(bx, bz) in &[
            (-67_800, -47_800),
            (-58_200, -47_800),
            (-69_400, -54_400),
            (-56_600, -54_400),
            (-69_400, -63_400),
            (-56_600, -63_400),
            (-67_400, -69_400),
            (-58_600, -69_400),
        ] {
            self.prop(None, PropKind::BronzeBrazier, bx, bz, 26, 0);
        }
        for &(lx, lz) in &[
            (-74_800, -50_200),
            (-51_200, -50_200),
            (-74_800, -67_600),
            (-51_200, -67_600),
        ] {
            self.prop(None, PropKind::StoneLantern, lx, lz, 24, 0);
        }

        // --- 2b. Walkable Seamless Cutaway Subterranean Tomb Wing: 昭陵地宫 · 秘藏偏殿 ---
        // Connected west off `昭陵秘窟 · 玄宫` (`x: -102..-80 m, z: -71..-48 m`), peeling its
        // dark burial-slate roof, south facade, east archway facade, and central chamber partition
        // automatically the instant the hero crosses the carved stone threshold.
        self.buildings.push(BuildingDef {
            id: tomb_id,
            name_zh: "昭陵地宫 · 秘藏偏殿",
            district_zh: "昭陵地宫",
            banner_text: "昭陵秘殿",
            min_x: -102_000,
            max_x: -80_000,
            min_z: -71_000,
            max_z: -48_000,
            wall_height_mm: 3_650,
            ridge_height_mm: 5_650,
            has_upper_gallery: false,
            is_background_shell: false,
            use_slate_roof: true,
            has_forge_hearth: false,
            roof_tint: [0.22, 0.29, 0.30],
            plaster_tint: [0.56, 0.57, 0.54],
            trim_tint: [0.16, 0.36, 0.32],
        });
        self.rooms.push(RoomDef {
            building_id: tomb_id,
            name_zh: "前厅 · 兵马石室",
            min_x: -91_000,
            max_x: -80_000,
            min_z: -71_000,
            max_z: -48_000,
        });
        self.rooms.push(RoomDef {
            building_id: tomb_id,
            name_zh: "内室 · 琉璃丹室",
            min_x: -102_000,
            max_x: -91_000,
            min_z: -71_000,
            max_z: -48_000,
        });
        // Stone threshold bridge + outer dark-slate chamber + inner celadon-jade reliquary chamber
        self.floor(
            -80_500,
            -76_000,
            -62_300,
            -56_700,
            28,
            FloorStyle::FlagstoneStreet,
        );
        self.floor(
            -91_000,
            -80_100,
            -70_850,
            -48_150,
            48,
            FloorStyle::ConstableSlate,
        );
        self.floor(
            -101_850,
            -91_000,
            -70_850,
            -48_150,
            52,
            FloorStyle::CeladonParlorTile,
        );
        self.floor(
            -100_200,
            -80_000,
            -61_800,
            -57_200,
            58,
            FloorStyle::CourtyardStone,
        );
        let tw = 420;
        let th = 3_650;
        // Permanent north & west burial walls
        self.wall(
            Some(tomb_id),
            -102_000,
            -80_000,
            -71_000,
            -71_000 + tw,
            th,
            false,
            false,
            false,
            false,
            false,
        );
        self.wall(
            Some(tomb_id),
            -102_000,
            -102_000 + tw,
            -71_000,
            -48_000,
            th,
            false,
            false,
            false,
            false,
            false,
        );
        // Cutaway south wall & east archway north facade (`cutaway_front = true`; south east-side
        // shares the cutaway dividing rampart above so zero duplicate geometry overlaps)
        self.wall(
            Some(tomb_id),
            -102_000,
            -80_000,
            -48_000 - tw,
            -48_000,
            th,
            true,
            false,
            false,
            false,
            false,
        );
        self.wall(
            Some(tomb_id),
            -80_000 - tw,
            -80_000,
            -71_000,
            -62_300,
            th,
            true,
            false,
            false,
            false,
            false,
        );
        // Interior carved chamber partition separating `兵马石室` from `琉璃丹室`
        self.wall(
            Some(tomb_id),
            -91_200,
            -90_800,
            -70_580,
            -62_000,
            3_050,
            true,
            true,
            false,
            false,
            false,
        );
        self.wall(
            Some(tomb_id),
            -91_200,
            -90_800,
            -57_000,
            -48_420,
            3_050,
            true,
            true,
            false,
            false,
            false,
        );
        for &cx in &[-101_700, -96_400, -91_000, -85_500, -80_300] {
            self.column(Some(tomb_id), cx, -70_700, th + 120, 210, false);
            self.column(Some(tomb_id), cx, -48_300, th + 120, 210, true);
        }
        for &cz in &[-62_200, -56_800] {
            self.column(Some(tomb_id), -101_700, cz, th + 120, 210, false);
            self.column(Some(tomb_id), -91_000, cz, 3_150, 185, true);
            self.column(Some(tomb_id), -80_300, cz, th + 120, 210, true);
        }
        // Destructible subterranean ritual braziers, burial urns, weapon racks & funerary screen
        for &(bx, bz) in &[
            (-83_800, -63_600),
            (-83_800, -55_400),
            (-93_200, -63_600),
            (-93_200, -55_400),
        ] {
            self.prop(Some(tomb_id), PropKind::BronzeBrazier, bx, bz, 56, 0);
        }
        for &(vx, vz) in &[
            (-87_400, -67_000),
            (-87_400, -52_000),
            (-95_800, -66_400),
            (-95_800, -52_600),
        ] {
            self.prop(Some(tomb_id), PropKind::WineVat, vx, vz, 54, 0);
        }
        for &(wx, wz, yaw) in &[(-83_400, -67_600, 16_384u16), (-83_400, -51_400, 16_384)] {
            self.prop(Some(tomb_id), PropKind::WeaponRack, wx, wz, 54, yaw);
        }
        for &(lx, lz) in &[
            (-99_400, -66_600),
            (-99_400, -52_400),
            (-94_600, -67_600),
            (-94_600, -51_400),
        ] {
            self.prop(Some(tomb_id), PropKind::StoneLantern, lx, lz, 56, 0);
        }
        self.prop(
            Some(tomb_id),
            PropKind::InkScreen,
            -100_300,
            -59_500,
            58,
            16_384,
        );
        self.prop(
            Some(tomb_id),
            PropKind::TimberCrate,
            -98_600,
            -68_200,
            54,
            4_200,
        );
        self.prop(
            Some(tomb_id),
            PropKind::TimberCrate,
            -98_600,
            -50_800,
            54,
            12_200,
        );

        // Frame outer corners with ancient pine silhouettes (placed cleanly outside tomb & armory wings)
        for &(px, pz) in &[
            (-104_800, -72_400),
            (-104_800, -58_000),
            (-43_400, -73_000),
            (-63_000, -77_200),
            (45_200, -73_000),
            (104_800, -72_400),
            (64_000, -77_200),
        ] {
            self.trees.push(TreeDef {
                x_mm: px,
                z_mm: pz,
                scale_bps: 12_200,
                kind: TreeKind::Pine,
            });
        }

        // --- 3. West Bandit Outpost Stockade: 黑风外哨 (x: -43..-25 m, z: -37..-25 m) ---
        // Connected west into the M12 Megaproject: 5-chamber cutaway stronghold labyrinth!
        self.clear_raid_footprint(-71_500, -25_000, -42_000, -17_500);
        let maze_id = self
            .buildings
            .iter()
            .map(|b| b.id)
            .max()
            .map_or(0, |m| m.saturating_add(1));
        self.raid_sites.push(RaidSiteDef {
            kind: RaidSiteKind::Outpost,
            name_zh: "黑风外哨",
            subtitle_zh: "林间木寨 · 暗窟迷宫",
            min_x: -43_000,
            max_x: -25_000,
            min_z: -37_000,
            max_z: -25_000,
            altar_x_mm: -34_000,
            altar_z_mm: -31_000,
        });
        self.floor(
            -42_600,
            -25_400,
            -36_600,
            -25_400,
            18,
            FloorStyle::DirtTrail,
        );
        self.push_raid_wall(-42_800, -25_200, -37_000, -36_100, 1_850);
        // West palisade splits around the 4.6 m labyrinth threshold (`z: -33.3..-28.7 m`)
        self.push_raid_wall(-42_800, -41_900, -37_000, -33_300, 1_850);
        self.wall(
            Some(maze_id),
            -42_800,
            -41_900,
            -28_700,
            -25_200,
            1_850,
            true,
            false,
            false,
            false,
            false,
        );
        self.prop(None, PropKind::BronzeBrazier, -34_000, -29_400, 22, 0);
        self.prop(None, PropKind::WeaponRack, -39_200, -33_600, 22, 0);
        self.prop(None, PropKind::TimberCrate, -29_200, -33_600, 22, 6_400);

        // --- 3b. M12 Megaproject: 5-Chamber Cutaway Stronghold Labyrinth (`黑风暗窟 · 五折连环迷宫`) ---
        // `26 m × 22 m` multi-zone architectural labyrinth (`x: -69..-43 m, z: -41..-19 m`) featuring:
        // 1) `耳房 · 暗哨值岗` (entry vestibule), 2) `北廊 · 曲折箭道` (S-curve zigzag baffles + kegs),
        // 3) `中庭 · 暗器工坊` (trap forge), 4) `南轩 · 匪首寝阁` (*Never Too Small* compact living nook),
        // 5) `绝壁密室 · 暗窟金库` (innermost celadon vault housing `绝壁密藏金匣` & `鬼影校尉`).
        self.buildings.push(BuildingDef {
            id: maze_id,
            name_zh: "黑风暗窟 · 连环迷宫",
            district_zh: "黑风外哨",
            banner_text: "黑风暗窟",
            min_x: -69_000,
            max_x: -43_000,
            min_z: -41_000,
            max_z: -19_000,
            wall_height_mm: 3_550,
            ridge_height_mm: 5_550,
            has_upper_gallery: false,
            is_background_shell: false,
            use_slate_roof: true,
            has_forge_hearth: false,
            roof_tint: [0.23, 0.25, 0.27],
            plaster_tint: [0.60, 0.57, 0.52],
            trim_tint: [0.46, 0.18, 0.13],
        });
        self.rooms.push(RoomDef {
            building_id: maze_id,
            name_zh: "耳房 · 暗哨值岗",
            min_x: -51_000,
            max_x: -43_000,
            min_z: -34_000,
            max_z: -25_000,
        });
        self.rooms.push(RoomDef {
            building_id: maze_id,
            name_zh: "北廊 · 曲折箭道",
            min_x: -61_000,
            max_x: -43_000,
            min_z: -41_000,
            max_z: -34_000,
        });
        self.rooms.push(RoomDef {
            building_id: maze_id,
            name_zh: "中庭 · 暗器工坊",
            min_x: -61_000,
            max_x: -51_000,
            min_z: -34_000,
            max_z: -25_000,
        });
        self.rooms.push(RoomDef {
            building_id: maze_id,
            name_zh: "南轩 · 匪首寝阁",
            min_x: -61_000,
            max_x: -43_000,
            min_z: -25_000,
            max_z: -19_000,
        });
        self.rooms.push(RoomDef {
            building_id: maze_id,
            name_zh: "绝壁密室 · 暗窟金库",
            min_x: -69_000,
            max_x: -61_000,
            min_z: -41_000,
            max_z: -19_000,
        });
        // Distinct micro-zone floor materials making every room readable from the cutaway camera
        self.floor(
            -43_400,
            -40_800,
            -33_300,
            -28_700,
            26,
            FloorStyle::FlagstoneStreet,
        );
        self.floor(
            -51_000,
            -43_100,
            -34_000,
            -25_000,
            48,
            FloorStyle::ConstableSlate,
        );
        self.floor(
            -61_000,
            -43_100,
            -40_850,
            -34_000,
            50,
            FloorStyle::FlagstoneStreet,
        );
        self.floor(
            -61_000,
            -51_000,
            -34_000,
            -25_000,
            52,
            FloorStyle::ForgeBrick,
        );
        self.floor(
            -61_000,
            -43_100,
            -25_000,
            -19_150,
            54,
            FloorStyle::WarmPinePlank,
        );
        self.floor(
            -68_850,
            -61_000,
            -40_850,
            -19_150,
            56,
            FloorStyle::CeladonParlorTile,
        );
        let mw = 400;
        let mh = 3_550;
        // Permanent north & west outer walls
        self.wall(
            Some(maze_id),
            -69_000,
            -43_000,
            -41_000,
            -41_000 + mw,
            mh,
            false,
            false,
            false,
            false,
            false,
        );
        self.wall(
            Some(maze_id),
            -69_000,
            -69_000 + mw,
            -41_000,
            -19_000,
            mh,
            false,
            false,
            false,
            false,
            false,
        );
        // Cutaway south & east outer facades
        self.wall(
            Some(maze_id),
            -69_000,
            -43_000,
            -19_000 - mw,
            -19_000,
            mh,
            true,
            false,
            false,
            false,
            false,
        );
        self.wall(
            Some(maze_id),
            -43_000 - mw,
            -43_000,
            -41_000,
            -33_300,
            mh,
            true,
            false,
            false,
            false,
            false,
        );
        self.wall(
            Some(maze_id),
            -43_000 - mw,
            -43_000,
            -28_700,
            -19_000,
            mh,
            true,
            false,
            false,
            false,
            false,
        );
        // --- Interior Labyrinth Partitions (`cutaway_front: true, is_partition: true`) ---
        // 1. Horizontal wall at z = -34 m (doorways: east `-48.8..-45.6` & center `-56.8..-53.6`)
        self.wall(
            Some(maze_id),
            -61_000,
            -56_800,
            -34_180,
            -33_820,
            2_950,
            true,
            true,
            false,
            false,
            false,
        );
        self.wall(
            Some(maze_id),
            -53_600,
            -48_800,
            -34_180,
            -33_820,
            2_950,
            true,
            true,
            false,
            false,
            false,
        );
        self.wall(
            Some(maze_id),
            -45_600,
            -43_400,
            -34_180,
            -33_820,
            2_950,
            true,
            true,
            false,
            false,
            false,
        );
        // 2. Horizontal wall at z = -25 m (doorways: east `-48.6..-45.6` & center `-55.8..-52.6`)
        self.wall(
            Some(maze_id),
            -61_000,
            -55_800,
            -25_180,
            -24_820,
            2_950,
            true,
            true,
            false,
            false,
            false,
        );
        self.wall(
            Some(maze_id),
            -52_600,
            -48_600,
            -25_180,
            -24_820,
            2_950,
            true,
            true,
            false,
            false,
            false,
        );
        self.wall(
            Some(maze_id),
            -45_600,
            -43_400,
            -25_180,
            -24_820,
            2_950,
            true,
            true,
            false,
            false,
            false,
        );
        // 3. Vertical divider x = -51 m separating `耳房` from `中庭` (solid to force maze routing!)
        self.wall(
            Some(maze_id),
            -51_180,
            -50_820,
            -33_820,
            -25_180,
            2_950,
            true,
            true,
            false,
            false,
            false,
        );
        // 4. Three alternating S-curve zigzag baffles inside `北廊 · 曲折箭道` (`z: -41..-34 m`)
        self.wall(
            Some(maze_id),
            -50_200,
            -49_860,
            -40_600,
            -36_600,
            2_800,
            true,
            true,
            false,
            false,
            false,
        );
        self.wall(
            Some(maze_id),
            -54_800,
            -54_460,
            -38_200,
            -34_180,
            2_800,
            true,
            true,
            false,
            false,
            false,
        );
        self.wall(
            Some(maze_id),
            -58_900,
            -58_560,
            -40_600,
            -36_600,
            2_800,
            true,
            true,
            false,
            false,
            false,
        );
        // 5. Inner vault bulkhead at x = -61 m with north (`-38.8..-35.4`) & south (`-23.6..-20.4`) entries
        self.wall(
            Some(maze_id),
            -61_200,
            -60_800,
            -40_600,
            -38_800,
            3_050,
            true,
            true,
            false,
            false,
            false,
        );
        self.wall(
            Some(maze_id),
            -61_200,
            -60_800,
            -35_400,
            -23_600,
            3_050,
            true,
            true,
            false,
            false,
            false,
        );
        self.wall(
            Some(maze_id),
            -61_200,
            -60_800,
            -20_400,
            -19_400,
            3_050,
            true,
            true,
            false,
            false,
            false,
        );
        for &cx in &[-68_700, -61_000, -51_000, -43_300] {
            self.column(Some(maze_id), cx, -40_700, mh + 120, 195, false);
            self.column(Some(maze_id), cx, -19_300, mh + 120, 195, true);
        }
        // Labyrinth furnishings: guard counter, zigzag ambush kegs, trap forge, living alcove & vault!
        self.prop_sized(
            Some(maze_id),
            PropKind::ServingCounter,
            -48_400,
            -29_600,
            48,
            16_384,
            2_600,
            720,
        );
        self.prop(Some(maze_id), PropKind::WeaponRack, -44_800, -32_400, 48, 0);
        self.prop(
            Some(maze_id),
            PropKind::BronzeBrazier,
            -46_600,
            -29_600,
            50,
            0,
        );
        // Zigzag north corridor powder-keg trap line
        for &(kx, kz) in &[(-52_400, -37_400), (-56_600, -37_600), (-56_200, -29_600)] {
            self.prop(Some(maze_id), PropKind::PowderKeg, kx, kz, 54, 0);
        }
        // Central workshop (`中庭 · 暗器工坊`)
        self.prop(Some(maze_id), PropKind::ForgeAnvil, -58_600, -29_500, 52, 0);
        self.prop(Some(maze_id), PropKind::WeaponRack, -53_200, -32_200, 52, 0);
        self.prop(
            Some(maze_id),
            PropKind::TimberCrate,
            -59_000,
            -32_400,
            52,
            4_200,
        );
        self.prop(
            Some(maze_id),
            PropKind::BronzeBrazier,
            -54_600,
            -28_000,
            54,
            0,
        );
        // South compact bandit captain living quarters (`南轩 · 匪首寝阁` — Never Too Small nook!)
        self.prop(Some(maze_id), PropKind::TeaTable, -51_200, -21_800, 54, 0);
        self.prop(Some(maze_id), PropKind::WoodBench, -51_200, -23_100, 54, 0);
        self.prop_sized(
            Some(maze_id),
            PropKind::InkScreen,
            -55_600,
            -21_800,
            54,
            16_384,
            2_100,
            160,
        );
        self.prop(Some(maze_id), PropKind::WineVat, -44_800, -21_200, 54, 0);
        self.prop(Some(maze_id), PropKind::WineJar, -45_800, -21_600, 54, 0);
        self.prop(
            Some(maze_id),
            PropKind::BronzeBrazier,
            -48_000,
            -21_800,
            56,
            0,
        );
        // Inner treasury vault (`绝壁密室 · 暗窟金库`)
        for &(lx, lz) in &[
            (-67_200, -37_400),
            (-67_200, -22_600),
            (-62_800, -33_400),
            (-62_800, -26_600),
        ] {
            self.prop(Some(maze_id), PropKind::StoneLantern, lx, lz, 56, 0);
        }
        self.prop(
            Some(maze_id),
            PropKind::BronzeBrazier,
            -64_000,
            -35_800,
            58,
            0,
        );
        self.prop(
            Some(maze_id),
            PropKind::BronzeBrazier,
            -64_000,
            -24_200,
            58,
            0,
        );
        self.prop(
            Some(maze_id),
            PropKind::InkScreen,
            -67_800,
            -30_000,
            58,
            16_384,
        );
        self.prop(
            Some(maze_id),
            PropKind::TimberCrate,
            -66_800,
            -38_800,
            56,
            2_800,
        );
        self.prop(
            Some(maze_id),
            PropKind::TimberCrate,
            -66_800,
            -21_200,
            56,
            9_600,
        );

        // --- Deterministic interactive treasure chests (`珍品` / `绝品` / `传世`) ---
        self.chests = vec![
            ChestDef {
                id: 0,
                provenance_zh: "清河酒楼",
                label_zh: "听竹暗匣",
                x_mm: 3_800,
                z_mm: -8_500,
                yaw_u16: 16_384,
                min_stars: 4,
                is_imperial: false,
            },
            ChestDef {
                id: 1,
                provenance_zh: "黑风外哨",
                label_zh: "哨所军箱",
                x_mm: -34_000,
                z_mm: -33_800,
                yaw_u16: 16_384,
                min_stars: 4,
                is_imperial: false,
            },
            ChestDef {
                id: 2,
                provenance_zh: "伏牛山寨",
                label_zh: "玄铁武库箱",
                x_mm: 55_600,
                z_mm: -58_200,
                yaw_u16: 0,
                min_stars: 5,
                is_imperial: false,
            },
            ChestDef {
                id: 3,
                provenance_zh: "伏牛山寨",
                label_zh: "堡主鎏金宝箱",
                x_mm: 64_000,
                z_mm: -68_200,
                yaw_u16: 16_384,
                min_stars: 6,
                is_imperial: true,
            },
            ChestDef {
                id: 4,
                provenance_zh: "昭陵地宫",
                label_zh: "偏殿青铜宝匣",
                x_mm: -73_200,
                z_mm: -58_800,
                yaw_u16: 0,
                min_stars: 5,
                is_imperial: false,
            },
            ChestDef {
                id: 5,
                provenance_zh: "昭陵地宫",
                label_zh: "玄宫传世玉匣",
                x_mm: -63_000,
                z_mm: -68_600,
                yaw_u16: 16_384,
                min_stars: 6,
                is_imperial: true,
            },
            ChestDef {
                id: 6,
                provenance_zh: "昭陵地宫",
                label_zh: "地宫琉璃玉匣",
                x_mm: -97_400,
                z_mm: -59_500,
                yaw_u16: 0,
                min_stars: 6,
                is_imperial: false,
            },
            ChestDef {
                id: 7,
                provenance_zh: "伏牛山寨",
                label_zh: "堡主密库兵匣",
                x_mm: 97_200,
                z_mm: -59_500,
                yaw_u16: 32_768,
                min_stars: 6,
                is_imperial: false,
            },
            ChestDef {
                id: 8,
                provenance_zh: "黑风外哨",
                label_zh: "绝壁密藏金匣",
                x_mm: -66_200,
                z_mm: -30_000,
                yaw_u16: 0,
                min_stars: 6,
                is_imperial: false,
            },
        ];
    }

    /// M13 Multi-Storey Walkable Architecture & Complex Courtyard Compound:
    /// 1. Upgrades `清河酒楼` (`id = 0`) with a walkable timber staircase and full 2nd floor
    ///    (`二楼 · 临江雅阁` canal-view salon + `二楼 · 客栈卧房` lodging rooms with carved `InnBed`s).
    /// 2. Constructs the playable 3-storey *heyuan* scholar compound **`栖霞书院 · 藏经合院`**
    ///    south of the lotus pond (`x: 9..30 m, z: 48..66 m`): walled stone forecourt +
    ///    1F `明伦书堂`/`典籍东阁` -> 2F `丹青绘卷阁` -> 3F `栖霞观星台` elevated terrace.
    #[allow(clippy::too_many_lines)]
    fn apply_m13_multistorey_complexes(&mut self) {
        // --- 1. Upgrade 清河酒楼 (id = 0) into a 2-Storey Playable Winehouse & Inn ---
        let inn = 0u8;
        let fy1 = 3_450;
        let t = 320;
        // Walkable interior timber staircase along north wall (`x: -6.2..-2.6 m, z: -12.05..-10.25 m`, ascending +X)
        self.stairs.push(StairDef {
            building_id: inn,
            min_x: -6_200,
            max_x: -2_600,
            min_z: -12_050,
            max_z: -10_250,
            from_floor: 0,
            to_floor: 1,
            base_y_mm: 50,
            top_y_mm: fy1 + 50,
            ascend_axis: 0,
        });
        // 2F rooms (`二楼 · 临江雅阁` + `二楼 · 客栈卧房`)
        self.upper_rooms.push(UpperRoomDef {
            building_id: inn,
            floor_level: 1,
            name_zh: "二楼 · 临江雅阁",
            min_x: -12_000,
            max_x: -1_200,
            min_z: -12_500,
            max_z: 500,
        });
        self.upper_rooms.push(UpperRoomDef {
            building_id: inn,
            floor_level: 1,
            name_zh: "二楼 · 客栈卧房",
            min_x: -1_200,
            max_x: 6_000,
            min_z: -12_500,
            max_z: 500,
        });
        // 2F walkable floor slabs split cleanly around stairwell (`x: -6.3..-2.5, z: -12.2..-10.1`)
        self.floor_on(
            inn,
            1,
            -11_800,
            -6_300,
            -12_250,
            -10_100,
            fy1 + 50,
            FloorStyle::OakParlorPlank,
        );
        self.floor_on(
            inn,
            1,
            -2_500,
            -1_200,
            -12_250,
            -10_100,
            fy1 + 50,
            FloorStyle::OakParlorPlank,
        );
        self.floor_on(
            inn,
            1,
            -11_800,
            -1_200,
            -10_100,
            300,
            fy1 + 50,
            FloorStyle::OakParlorPlank,
        );
        self.floor_on(
            inn,
            1,
            -1_200,
            5_800,
            -12_250,
            300,
            fy1 + 52,
            FloorStyle::CeladonParlorTile,
        );
        let h2 = 3_050;
        // 2F permanent north & west exterior walls
        self.wall_on(
            Some(inn),
            1,
            fy1,
            -12_000,
            6_000,
            -12_500,
            -12_500 + t,
            h2,
            false,
            false,
            true,
            false,
            false,
        );
        self.wall_on(
            Some(inn),
            1,
            fy1,
            -12_000,
            -12_000 + t,
            -12_500,
            500,
            h2,
            false,
            false,
            true,
            false,
            false,
        );
        // 2F cutaway south & east exterior facades + interior guest-wing divider
        self.wall_on(
            Some(inn),
            1,
            fy1,
            -12_000,
            6_000,
            500 - t,
            500,
            h2,
            true,
            false,
            true,
            false,
            false,
        );
        self.wall_on(
            Some(inn),
            1,
            fy1,
            6_000 - t,
            6_000,
            -12_500,
            500,
            h2,
            true,
            false,
            true,
            false,
            false,
        );
        self.wall_on(
            Some(inn),
            1,
            fy1,
            -1_340,
            -1_060,
            -12_100,
            -7_600,
            2_750,
            true,
            true,
            false,
            false,
            false,
        );
        self.wall_on(
            Some(inn),
            1,
            fy1,
            -1_340,
            -1_060,
            -4_400,
            160,
            2_750,
            true,
            true,
            false,
            false,
            false,
        );
        // 2F columns
        for &cx in &[-11_850, -6_200, -1_200, 5_850] {
            self.column_on(inn, 1, fy1, cx, -12_300, h2 + 80, 155, false);
            self.column_on(inn, 1, fy1, cx, 300, h2 + 80, 155, true);
        }
        // 2F Furnishings: canal-view salon (`临江雅阁`) & lodging chambers (`客栈卧房`)
        for &(tx, tz) in &[(-8_800, -5_800), (-4_600, -5_600), (-8_600, -2_000)] {
            self.prop_on(inn, 1, PropKind::TeaTable, tx, tz, fy1 + 50, 0);
            self.prop_on(
                inn,
                1,
                PropKind::WoodBench,
                tx - 1_050,
                tz,
                fy1 + 50,
                16_384,
            );
            self.prop_on(
                inn,
                1,
                PropKind::WoodBench,
                tx + 1_050,
                tz,
                fy1 + 50,
                16_384,
            );
        }
        self.prop_sized_on(
            Some(inn),
            1,
            PropKind::InkScreen,
            -9_600,
            -10_800,
            fy1 + 50,
            0,
            2_200,
            160,
        );
        self.prop_on(inn, 1, PropKind::BronzeBrazier, -6_200, -3_000, fy1 + 50, 0);
        self.prop_on(inn, 1, PropKind::WineJar, -8_400, -5_400, fy1 + 810, 0);
        // Inn guest beds (`PropKind::InnBed`) in `二楼 · 客栈卧房`
        self.prop_sized_on(
            Some(inn),
            1,
            PropKind::InnBed,
            1_400,
            -9_800,
            fy1 + 52,
            0,
            2_100,
            1_550,
        );
        self.prop_sized_on(
            Some(inn),
            1,
            PropKind::InnBed,
            4_100,
            -9_800,
            fy1 + 52,
            0,
            2_100,
            1_550,
        );
        self.prop_sized_on(
            Some(inn),
            1,
            PropKind::InkScreen,
            2_750,
            -9_600,
            fy1 + 52,
            16_384,
            1_950,
            150,
        );
        self.prop_on(inn, 1, PropKind::TeaTable, 2_600, -3_200, fy1 + 52, 0);
        self.prop_on(inn, 1, PropKind::WoodBench, 1_550, -3_200, fy1 + 52, 16_384);
        self.prop_on(inn, 1, PropKind::BronzeBrazier, 4_600, -4_800, fy1 + 52, 0);

        // --- 2. Brand-New 3-Storey Heyuan Scholar Compound: `栖霞书院 · 藏经合院` ---
        // Footprint `x: 9..30 m, z: 48..66 m` directly south of the Qixia lotus pond causeway!
        self.clear_raid_footprint(8_400, 31_200, 47_600, 66_800);
        let acad_id = self
            .buildings
            .iter()
            .map(|b| b.id)
            .max()
            .map_or(0, |m| m.saturating_add(1));
        // Outer walled forecourt (`前庭 · 书院石庭`, `x: 9..30 m, z: 48..54.2 m`)
        self.floor(
            9_000,
            30_000,
            48_000,
            54_200,
            24,
            FloorStyle::CourtyardStone,
        );
        self.floor(
            17_600,
            21_400,
            46_000,
            48_200,
            22,
            FloorStyle::FlagstoneStreet,
        );
        // Whitewashed Song courtyard garden walls with 3.8 m aligned north moon-gate (`x: 17.6..21.4`)
        self.wall(
            None, 9_000, 17_600, 47_900, 48_300, 1_850, false, false, false, false, true,
        );
        self.wall(
            None, 21_400, 30_000, 47_900, 48_300, 1_850, false, false, false, false, true,
        );
        self.wall(
            None, 9_000, 9_400, 48_000, 65_400, 1_850, false, false, false, false, true,
        );
        self.wall(
            None, 29_600, 30_000, 48_000, 65_400, 1_850, false, false, false, false, true,
        );
        // Forecourt stone lanterns, bronze incense brazier, scholar tea bench & Taihu rocks
        for &(lx, lz) in &[
            (17_200, 48_900),
            (21_800, 48_900),
            (13_000, 52_600),
            (26_000, 52_600),
        ] {
            self.prop(None, PropKind::StoneLantern, lx, lz, 24, 0);
        }
        self.prop(None, PropKind::BronzeBrazier, 19_500, 51_200, 24, 0);
        self.prop(None, PropKind::TeaTable, 12_800, 50_600, 24, 0);
        self.prop(None, PropKind::WoodBench, 11_700, 50_600, 24, 16_384);
        self.rocks.push(RockDef {
            x_mm: 26_600,
            z_mm: 50_600,
            scale_bps: 11_500,
            yaw_u16: 6_200,
            is_taihu: true,
        });

        // Main Playable 3-Storey Pavilion (`栖霞藏经阁`, `x: 11..28 m, z: 54.2..65.2 m`)
        let fh = 3_450;
        self.buildings.push(BuildingDef {
            id: acad_id,
            name_zh: "栖霞书院 · 藏经阁",
            district_zh: "栖霞园林",
            banner_text: "藏经阁",
            min_x: 11_000,
            max_x: 28_000,
            min_z: 54_200,
            max_z: 65_200,
            wall_height_mm: fh,
            ridge_height_mm: fh * 3 + 2_200,
            has_upper_gallery: false,
            is_background_shell: false,
            use_slate_roof: true,
            has_forge_hearth: false,
            roof_tint: [0.22, 0.31, 0.36],
            plaster_tint: [0.93, 0.91, 0.85],
            trim_tint: [0.20, 0.36, 0.34],
        });
        // 1F (`floor_level = 0`): `一层 · 明伦书堂` + `一层 · 典籍东阁`
        self.rooms.push(RoomDef {
            building_id: acad_id,
            name_zh: "一层 · 明伦书堂",
            min_x: 11_000,
            max_x: 21_500,
            min_z: 54_200,
            max_z: 65_200,
        });
        self.rooms.push(RoomDef {
            building_id: acad_id,
            name_zh: "一层 · 典籍东阁",
            min_x: 21_500,
            max_x: 28_000,
            min_z: 54_200,
            max_z: 65_200,
        });
        self.floor_on(
            acad_id,
            0,
            11_150,
            21_500,
            54_350,
            65_050,
            50,
            FloorStyle::OakParlorPlank,
        );
        self.floor_on(
            acad_id,
            0,
            21_500,
            27_850,
            54_350,
            65_050,
            54,
            FloorStyle::CeladonParlorTile,
        );
        // 1F walls: north wall split for aligned 3.8 m entrance (`17.6..21.4 m`); west permanent; south/east cutaway
        self.wall_on(
            Some(acad_id),
            0,
            0,
            11_000,
            17_600,
            54_200,
            54_200 + t,
            fh,
            false,
            false,
            true,
            false,
            false,
        );
        self.wall_on(
            Some(acad_id),
            0,
            0,
            21_400,
            28_000,
            54_200,
            54_200 + t,
            fh,
            false,
            false,
            true,
            false,
            false,
        );
        self.wall_on(
            Some(acad_id),
            0,
            0,
            11_000,
            11_000 + t,
            54_200,
            65_200,
            fh,
            false,
            false,
            true,
            false,
            false,
        );
        self.wall_on(
            Some(acad_id),
            0,
            0,
            11_000,
            28_000,
            65_200 - t,
            65_200,
            fh,
            true,
            false,
            true,
            false,
            false,
        );
        self.wall_on(
            Some(acad_id),
            0,
            0,
            28_000 - t,
            28_000,
            54_200,
            65_200,
            fh,
            true,
            false,
            true,
            false,
            false,
        );
        // 1F interior cutaway divider (`x = 21.5`) with central doorway (`58.2..61.6`)
        self.wall_on(
            Some(acad_id),
            0,
            0,
            21_380,
            21_620,
            54_520,
            58_200,
            2_850,
            true,
            true,
            false,
            false,
            false,
        );
        self.wall_on(
            Some(acad_id),
            0,
            0,
            21_380,
            21_620,
            61_600,
            64_880,
            2_850,
            true,
            true,
            false,
            false,
            false,
        );
        for &cx in &[11_150, 17_600, 21_400, 27_850] {
            self.column_on(acad_id, 0, 0, cx, 54_350, fh + 100, 165, false);
            self.column_on(acad_id, 0, 0, cx, 65_050, fh + 100, 165, true);
        }
        // 1F scholar lecture desks, ink screens, sutra cabinets & Staircase 1 (`1F -> 2F`, +X)
        self.prop_sized_on(
            Some(acad_id),
            0,
            PropKind::InkScreen,
            15_200,
            55_800,
            50,
            0,
            2_400,
            160,
        );
        for &(tx, tz) in &[(14_800, 59_600), (18_600, 60_000)] {
            self.prop_on(acad_id, 0, PropKind::TeaTable, tx, tz, 50, 0);
            self.prop_on(acad_id, 0, PropKind::WoodBench, tx, tz + 1_080, 50, 0);
        }
        self.prop_on(acad_id, 0, PropKind::BronzeBrazier, 17_000, 57_600, 50, 0);
        self.prop_on(
            acad_id,
            0,
            PropKind::ApothecaryCabinet,
            25_600,
            62_800,
            54,
            32_768,
        );
        self.prop_on(
            acad_id,
            0,
            PropKind::ApothecaryCabinet,
            23_400,
            62_800,
            54,
            32_768,
        );
        // Staircase 1: `1F -> 2F` in east-north gallery (`x: 22.0..26.0, z: 55.2..57.0`, ascending +X)
        self.stairs.push(StairDef {
            building_id: acad_id,
            min_x: 22_000,
            max_x: 26_000,
            min_z: 55_200,
            max_z: 57_000,
            from_floor: 0,
            to_floor: 1,
            base_y_mm: 50,
            top_y_mm: fh + 50,
            ascend_axis: 0,
        });

        // 2F (`floor_level = 1`, `y = 3.50 m`): `二层 · 丹青绘卷阁`
        self.upper_rooms.push(UpperRoomDef {
            building_id: acad_id,
            floor_level: 1,
            name_zh: "二层 · 丹青绘卷阁",
            min_x: 11_000,
            max_x: 28_000,
            min_z: 54_200,
            max_z: 65_200,
        });
        // Split 2F floor deck around Stair 1 (`22..26, 55.1..57.1`) & Stair 2 (`13.4..17.4, 55.1..57.1`)
        self.floor_on(
            acad_id,
            1,
            11_200,
            13_300,
            54_400,
            57_200,
            fh + 50,
            FloorStyle::WarmPinePlank,
        );
        self.floor_on(
            acad_id,
            1,
            17_500,
            21_900,
            54_400,
            57_200,
            fh + 50,
            FloorStyle::WarmPinePlank,
        );
        self.floor_on(
            acad_id,
            1,
            11_200,
            27_800,
            57_200,
            65_000,
            fh + 50,
            FloorStyle::WarmPinePlank,
        );
        self.wall_on(
            Some(acad_id),
            1,
            fh,
            11_000,
            28_000,
            54_200,
            54_200 + t,
            fh,
            false,
            false,
            true,
            false,
            false,
        );
        self.wall_on(
            Some(acad_id),
            1,
            fh,
            11_000,
            11_000 + t,
            54_200,
            65_200,
            fh,
            false,
            false,
            true,
            false,
            false,
        );
        self.wall_on(
            Some(acad_id),
            1,
            fh,
            11_000,
            28_000,
            65_200 - t,
            65_200,
            fh,
            true,
            false,
            true,
            false,
            false,
        );
        self.wall_on(
            Some(acad_id),
            1,
            fh,
            28_000 - t,
            28_000,
            54_200,
            65_200,
            fh,
            true,
            false,
            true,
            false,
            false,
        );
        for &cx in &[11_150, 17_600, 21_400, 27_850] {
            self.column_on(acad_id, 1, fh, cx, 54_350, fh + 80, 155, false);
            self.column_on(acad_id, 1, fh, cx, 65_050, fh + 80, 155, true);
        }
        // 2F scroll gallery furnishings
        self.prop_sized_on(
            Some(acad_id),
            1,
            PropKind::InkScreen,
            19_500,
            55_800,
            fh + 50,
            0,
            2_600,
            160,
        );
        self.prop_on(
            acad_id,
            1,
            PropKind::ApothecaryCabinet,
            24_800,
            62_400,
            fh + 50,
            32_768,
        );
        self.prop_on(acad_id, 1, PropKind::TeaTable, 19_500, 60_800, fh + 50, 0);
        self.prop_on(
            acad_id,
            1,
            PropKind::WoodBench,
            18_300,
            60_800,
            fh + 50,
            16_384,
        );
        self.prop_on(
            acad_id,
            1,
            PropKind::WoodBench,
            20_700,
            60_800,
            fh + 50,
            16_384,
        );
        self.prop_on(
            acad_id,
            1,
            PropKind::BronzeBrazier,
            15_200,
            61_600,
            fh + 50,
            0,
        );
        self.prop_on(
            acad_id,
            1,
            PropKind::BronzeBrazier,
            23_800,
            59_000,
            fh + 50,
            0,
        );
        // Staircase 2: `2F -> 3F` in west-north bay (`x: 13.4..17.4, z: 55.4..57.2`, ascending -X onto 3F west landing!)
        let fy2 = fh * 2;
        self.stairs.push(StairDef {
            building_id: acad_id,
            min_x: 13_400,
            max_x: 17_400,
            min_z: 55_400,
            max_z: 57_200,
            from_floor: 1,
            to_floor: 2,
            base_y_mm: fh + 50,
            top_y_mm: fy2 + 50,
            ascend_axis: 1,
        });

        // 3F (`floor_level = 2`, `y = 6.95 m`): `三层 · 栖霞观星台` Panoramic Pavilion Terrace!
        self.upper_rooms.push(UpperRoomDef {
            building_id: acad_id,
            floor_level: 2,
            name_zh: "三层 · 栖霞观星台",
            min_x: 11_000,
            max_x: 28_000,
            min_z: 54_200,
            max_z: 65_200,
        });
        // 3F floor deck split cleanly clear of Stair 2 (`13.4..17.4, 55.4..57.2`) with west landing!
        self.floor_on(
            acad_id,
            2,
            12_200,
            13_400,
            55_200,
            57_300,
            fy2 + 50,
            FloorStyle::CeladonParlorTile,
        );
        self.floor_on(
            acad_id,
            2,
            17_500,
            26_600,
            55_200,
            57_300,
            fy2 + 50,
            FloorStyle::CeladonParlorTile,
        );
        self.floor_on(
            acad_id,
            2,
            12_200,
            26_600,
            57_300,
            64_200,
            fy2 + 50,
            FloorStyle::CeladonParlorTile,
        );
        // 3F walls: north & west with scenic Song lattice windows; south & east cutaway
        let h3 = 2_950;
        self.wall_on(
            Some(acad_id),
            2,
            fy2,
            12_200,
            26_600,
            55_200,
            55_200 + t,
            h3,
            false,
            false,
            true,
            false,
            false,
        );
        self.wall_on(
            Some(acad_id),
            2,
            fy2,
            12_200,
            12_200 + t,
            55_200,
            64_200,
            h3,
            false,
            false,
            true,
            false,
            false,
        );
        self.wall_on(
            Some(acad_id),
            2,
            fy2,
            12_200,
            26_600,
            64_200 - t,
            64_200,
            h3,
            true,
            false,
            true,
            false,
            false,
        );
        self.wall_on(
            Some(acad_id),
            2,
            fy2,
            26_600 - t,
            26_600,
            55_200,
            64_200,
            h3,
            true,
            false,
            true,
            false,
            false,
        );
        for &cx in &[12_350, 19_400, 26_450] {
            self.column_on(acad_id, 2, fy2, cx, 55_350, h3 + 80, 150, false);
            self.column_on(acad_id, 2, fy2, cx, 64_050, h3 + 80, 150, true);
        }
        // 3F stargazing terrace tea altar, glowing lanterns & twin scholar screens
        self.prop_on(acad_id, 2, PropKind::TeaTable, 19_400, 60_200, fy2 + 50, 0);
        self.prop_on(
            acad_id,
            2,
            PropKind::WoodBench,
            18_250,
            60_200,
            fy2 + 50,
            16_384,
        );
        self.prop_on(
            acad_id,
            2,
            PropKind::WoodBench,
            20_550,
            60_200,
            fy2 + 50,
            16_384,
        );
        self.prop_on(
            acad_id,
            2,
            PropKind::BronzeBrazier,
            19_400,
            57_800,
            fy2 + 50,
            0,
        );
        self.prop_on(
            acad_id,
            2,
            PropKind::StoneLantern,
            14_400,
            62_400,
            fy2 + 50,
            0,
        );
        self.prop_on(
            acad_id,
            2,
            PropKind::StoneLantern,
            24_400,
            62_400,
            fy2 + 50,
            0,
        );
        self.prop_sized_on(
            Some(acad_id),
            2,
            PropKind::InkScreen,
            23_400,
            56_600,
            fy2 + 50,
            0,
            2_100,
            150,
        );
    }

    /// M14 Multi-Region Expansion & Post-Station Transit Network:
    /// - Builds Region 3 (`南岸渔港 · 碧波苇荡`): timber fishing jetties, reed/lotus wetlands,
    ///   seafood market canopies, moored sampans & connecting riverside stone promenade.
    /// - Enriches Region 2 (`西山药谷 · 幽篁翠谷`): medicinal herb terraces & gatherer rest clearing.
    /// - Places all 4 regional Northern Song `WaypostDef` post-station / ferry transit kiosks.
    fn apply_m14_regions_and_post_stations(&mut self) {
        // --- Region 3: 南岸渔港 · 碧波苇荡 (Southeast Canal Fishery Wharf & Reed Wetlands) ---
        // Clear trees/rocks along the wharf quay (`x: 42..72 m, z: 18..30 m`) for crisp sightlines.
        self.clear_raid_footprint(43_000, 72_000, 19_000, 31_000);
        // Two jutting timber fishing jetties + flagstone riverside fish-market quay
        let new_piers = [
            PierDef {
                min_x: 46_000,
                max_x: 54_000,
                min_z: 17_400,
                max_z: 20_100,
            },
            PierDef {
                min_x: 58_000,
                max_x: 68_000,
                min_z: 17_400,
                max_z: 20_200,
            },
        ];
        for p in new_piers {
            self.floor(
                p.min_x,
                p.max_x,
                p.min_z,
                p.max_z,
                125,
                FloorStyle::BridgeTimber,
            );
            self.piers.push(p);
        }
        // Riverside fish-market flagstone quay + connecting path west into Qinghe / Qixia
        self.floor(
            38_000,
            72_000,
            20_000,
            27_200,
            26,
            FloorStyle::FlagstoneStreet,
        );
        self.floor(
            26_000,
            39_000,
            20_200,
            23_400,
            20,
            FloorStyle::ClaySettsLane,
        );
        // Three bustling coastal seafood & lotus market canopies (`鲜鱼市集`, `莲藕鲜摊`, `渔具行`)
        for &(sx, sz, c_rgb, s_rgb, lbl) in &[
            (
                49_600,
                23_600,
                [0.16, 0.44, 0.56],
                [0.88, 0.80, 0.56],
                "鲜鱼市集",
            ),
            (
                55_800,
                23_600,
                [0.64, 0.28, 0.18],
                [0.92, 0.84, 0.62],
                "莲藕鲜摊",
            ),
            (
                63_200,
                23_800,
                [0.24, 0.48, 0.34],
                [0.86, 0.78, 0.52],
                "渔具盐行",
            ),
        ] {
            self.stalls.push(StallDef {
                x_mm: sx,
                z_mm: sz,
                half_w_mm: 2_200,
                half_d_mm: 1_450,
                canopy_rgb: c_rgb,
                stripe_rgb: s_rgb,
                label: lbl,
            });
            self.prop(None, PropKind::StallTable, sx, sz, 26, 0);
            self.prop(None, PropKind::TimberCrate, sx - 1_750, sz + 750, 26, 0);
            self.prop(None, PropKind::CargoBale, sx + 1_800, sz + 650, 26, 0);
        }
        // Fishery wharf props, moored sampans, glowing wharf lanterns, weeping willows & reed beds
        for &(lx, lz) in &[
            (46_400, 20_600),
            (54_000, 20_600),
            (58_400, 20_600),
            (67_600, 20_600),
        ] {
            self.prop(None, PropKind::StoneLantern, lx, lz, 26, 0);
        }
        self.prop(None, PropKind::BronzeBrazier, 52_600, 24_800, 26, 0);
        self.prop(None, PropKind::WineVat, 47_200, 18_800, 125, 0);
        self.prop(None, PropKind::TimberCrate, 52_800, 18_900, 125, 0);
        self.prop(None, PropKind::CargoBale, 60_200, 18_800, 125, 0);
        self.prop(None, PropKind::MerchantCart, 67_800, 25_600, 26, 4_200);
        self.boats.push(BoatDef {
            x_mm: 49_800,
            z_mm: 17_050,
            yaw_u16: 1_200,
            phase: 1.4,
        });
        self.boats.push(BoatDef {
            x_mm: 63_400,
            z_mm: 17_100,
            yaw_u16: 31_400,
            phase: 3.1,
        });
        // Framing riparian willows & lush emerald reeds/lotus pads along the south fishery shore
        for &(wx, wz) in &[(43_400, 28_600), (70_800, 28_400), (74_200, 21_200)] {
            self.trees.push(TreeDef {
                x_mm: wx,
                z_mm: wz,
                scale_bps: 11_400,
                kind: TreeKind::Willow,
            });
        }
        for k in 0..22i32 {
            let rx = 44_200 + k * 1_250;
            let rz = 19_200 + if k % 2 == 0 { -600 } else { 950 };
            self.ground_cover.push(GroundCoverDef {
                x_mm: rx,
                z_mm: rz,
                y_mm: 24,
                scale_bps: 10_600 + (k % 3) * 1_100,
                yaw_u16: (k as u16).wrapping_mul(8_191),
                kind: if k % 3 == 0 {
                    GroundCoverKind::LotusBloom
                } else {
                    GroundCoverKind::RiverReed
                },
            });
        }

        // --- Region 2 Enrichment: 西山药谷 · 幽篁翠谷 (Herb Terraces & Gatherer Clearing) ---
        self.floor(
            -32_400,
            -25_000,
            -10_400,
            -4_400,
            14,
            FloorStyle::GravelGarden,
        );
        self.crops.push(CropPatchDef {
            min_x: -32_000,
            max_x: -26_400,
            min_z: -10_000,
            max_z: -7_600,
            style: CropStyle::MedicinalHerb,
            rows: 3,
        });
        self.prop(None, PropKind::TeaTable, -28_400, -5_600, 14, 0);
        self.prop(None, PropKind::WoodBench, -27_300, -5_600, 14, 16_384);
        self.prop(None, PropKind::StoneLantern, -30_200, -5_200, 14, 0);
        self.prop(None, PropKind::TimberCrate, -31_200, -6_200, 14, 0);

        // --- 4 Regional Post-Station / Ferry Wayposts (`驿站 / 渡口`) ---
        self.wayposts = vec![
            WaypostDef {
                region: WorldRegionId::QingheTown,
                name_zh: "清河驿站",
                x_mm: 5_200,
                z_mm: 10_200,
            },
            WaypostDef {
                region: WorldRegionId::HerbValley,
                name_zh: "西山采药驿",
                x_mm: -26_200,
                z_mm: -5_600,
            },
            WaypostDef {
                region: WorldRegionId::SouthFishery,
                name_zh: "碧波渔港渡口",
                x_mm: 56_800,
                z_mm: 21_400,
            },
            WaypostDef {
                region: WorldRegionId::NorthernFrontier,
                name_zh: "北境伏牛关驿",
                x_mm: -24_000,
                z_mm: -24_200,
            },
        ];

        // --- M15 Gatherable World Material Nodes (18 nodes across all 4 regions) ---
        // material_u8: 0=Honeysuckle, 1=WildGinseng, 2=PurpleReishi, 3=BambooShoot,
        //              4=CanalCarp, 5=LotusRoot, 6=ColdIronOre, 7=CinnabarOre.
        let nodes: &[(u8, WorldRegionId, i32, i32, i32)] = &[
            // Region 2: 西山药谷 (Herbs + Bamboo Shoots)
            (1, WorldRegionId::HerbValley, -29_400, -8_600, 14),
            (2, WorldRegionId::HerbValley, -27_800, -8_800, 14),
            (0, WorldRegionId::HerbValley, -26_800, -9_200, 14),
            (2, WorldRegionId::HerbValley, -31_200, -17_800, 18),
            (1, WorldRegionId::HerbValley, -26_400, -15_400, 18),
            (3, WorldRegionId::HerbValley, -21_600, -8_000, 12),
            (3, WorldRegionId::HerbValley, -18_200, -9_200, 12),
            (0, WorldRegionId::HerbValley, -23_800, -5_200, 12),
            // Region 3: 南岸渔港 · 碧波苇荡 (Fresh Carp + Lotus Root)
            (4, WorldRegionId::SouthFishery, 50_200, 18_200, 125),
            (4, WorldRegionId::SouthFishery, 62_600, 18_200, 125),
            (5, WorldRegionId::SouthFishery, 47_600, 19_400, 40),
            (5, WorldRegionId::SouthFishery, 58_600, 19_400, 40),
            // Region 1: 清河镇 (Lotus pond edge & Apothecary garden)
            (5, WorldRegionId::QingheTown, 17_400, 31_600, 30),
            (0, WorldRegionId::QingheTown, 27_600, -12_600, 16),
            // Region 4: 北境关隘 (Cold Iron & Cinnabar Ores near outposts/strongholds)
            (6, WorldRegionId::NorthernFrontier, -38_400, -24_600, 20),
            (7, WorldRegionId::NorthernFrontier, -28_400, -35_200, 20),
            (6, WorldRegionId::NorthernFrontier, 50_400, -51_200, 20),
            (7, WorldRegionId::NorthernFrontier, -48_400, -51_600, 20),
        ];
        self.resource_nodes = nodes
            .iter()
            .enumerate()
            .map(|(idx, &(mat, reg, x, z, y))| ResourceNodeDef {
                id: idx as u8,
                material_u8: mat,
                region: reg,
                x_mm: x,
                z_mm: z,
                y_mm: y,
            })
            .collect();

        // --- M16 Interactive Maze Levers & Iron Portcullis Vault Gates (`黑风暗窟 · 连环迷宫`) ---
        if let Some(maze_b) = self
            .buildings
            .iter()
            .find(|b| b.name_zh == "黑风暗窟 · 连环迷宫")
        {
            let mid = maze_b.id;
            self.maze_levers = vec![
                MazeLeverDef {
                    id: 0,
                    building_id: mid,
                    label_zh: "北廊青龙掣",
                    x_mm: -59_600,
                    z_mm: -35_800,
                    y_mm: 52,
                },
                MazeLeverDef {
                    id: 1,
                    building_id: mid,
                    label_zh: "南轩白虎掣",
                    x_mm: -58_600,
                    z_mm: -22_000,
                    y_mm: 54,
                },
            ];
            self.maze_gates = vec![
                MazeGateDef {
                    id: 0,
                    building_id: mid,
                    min_x: -61_200,
                    max_x: -60_800,
                    min_z: -38_800,
                    max_z: -35_400,
                    height_mm: 2_950,
                },
                MazeGateDef {
                    id: 1,
                    building_id: mid,
                    min_x: -61_200,
                    max_x: -60_800,
                    min_z: -23_600,
                    max_z: -20_400,
                    height_mm: 2_950,
                },
            ];
        }

        // --- M16 Multi-Region Site Investigation Clues (`勘察证物` · 2 Cases × 3 Clues) ---
        self.clue_nodes = vec![
            // Case 0: `清河漕运奇案` (Winehouse 2F -> South Fishery Wharf -> Qixia Observatory 3F)
            ClueNodeDef {
                id: 0,
                case_id: 0,
                title_zh: "泛黄漕运账簿",
                summary_zh: "记有南岸私盐暗渡与官粮克扣之数",
                region: WorldRegionId::QingheTown,
                x_mm: -7_200,
                z_mm: -8_800,
                y_mm: 3_500,
                floor_level: 1,
            },
            ClueNodeDef {
                id: 1,
                case_id: 0,
                title_zh: "沉船焦木货单",
                summary_zh: "残片印有栖霞书院旧藏水脉暗号",
                region: WorldRegionId::SouthFishery,
                x_mm: 52_000,
                z_mm: 21_200,
                y_mm: 26,
                floor_level: 0,
            },
            ClueNodeDef {
                id: 2,
                case_id: 0,
                title_zh: "旧志河道暗图",
                summary_zh: "标注清河暗闸与黑风私渡全脉，真凶水落石出",
                region: WorldRegionId::QingheTown,
                x_mm: 15_800,
                z_mm: 59_800,
                y_mm: 7_000,
                floor_level: 2,
            },
            // Case 1: `昭陵秘钥考据` (Herb Valley Shrine -> Heifeng Labyrinth -> Zhaoling Palace)
            ClueNodeDef {
                id: 3,
                case_id: 1,
                title_zh: "幽篁断碑残铭",
                summary_zh: "古刹石碑刻有昭陵地宫四方火阵诀",
                region: WorldRegionId::HerbValley,
                x_mm: -29_500,
                z_mm: -15_800,
                y_mm: 18,
                floor_level: 0,
            },
            ClueNodeDef {
                id: 4,
                case_id: 1,
                title_zh: "黑风密信手谕",
                summary_zh: "匪首勾结盗陵贼窃取玄宫机关图",
                region: WorldRegionId::NorthernFrontier,
                x_mm: -56_200,
                z_mm: -27_000,
                y_mm: 52,
                floor_level: 0,
            },
            ClueNodeDef {
                id: 5,
                case_id: 1,
                title_zh: "玄宫星象石碣",
                summary_zh: "参透二十八宿玄机，尽得昭陵秘藏真义",
                region: WorldRegionId::NorthernFrontier,
                x_mm: -63_000,
                z_mm: -56_800,
                y_mm: 50,
                floor_level: 0,
            },
        ];
    }

    /// M20 Diversified Worlds (`武当山 · 紫霄仙观` Mountain Sect & `汴京御街 · 樊楼坊市` Imperial Metropolis)
    /// + Breakable High-Rise Upper-Storey Windows across all multi-storey landmarks for `轻功破窗`!
    #[allow(clippy::too_many_lines)]
    fn apply_m20_wudang_and_bianjing(&mut self) {
        let t = 320;
        let fh = 3_450;

        // =====================================================================
        // 1. REGION 5: 武当山 · 紫霄仙观 (Southwest Stepped Mountain Sect, x:-142..-84m, z:50..142m)
        // =====================================================================
        self.clear_raid_footprint(-144_000, -82_000, 48_000, 144_000);
        // Tier 0 foothill plaza (`y = 0 m`) + `武当山麓驿` Waypost + ceremonial archway
        self.floor(
            -114_000,
            -86_000,
            118_000,
            140_000,
            24,
            FloorStyle::CourtyardStone,
        );
        self.gates.push(LandmarkGateDef {
            x_mm: -100_000,
            z_mm: 127_000,
            yaw_u16: 0,
        });
        self.wayposts.push(WaypostDef {
            region: WorldRegionId::WudangPeak,
            name_zh: "武当山麓驿",
            x_mm: -98_000,
            z_mm: 134_000,
        });
        for &(lx, lz) in &[(-105_000, 125_000), (-95_000, 125_000), (-104_000, 134_000)] {
            self.prop(None, PropKind::StoneLantern, lx, lz, 24, 0);
        }
        // Tier 1 (`y = 3.60 m`): `七十二盘 · 磨针井坪`
        self.terrain_platforms.push(TerrainPlatformDef {
            id: 0,
            name_zh: "七十二盘 · 磨针井坪",
            region: WorldRegionId::WudangPeak,
            min_x: -120_000,
            max_x: -88_000,
            min_z: 98_000,
            max_z: 112_000,
            top_y_mm: 3_600,
            style: FloorStyle::CourtyardStone,
            is_mountain_cliff: true,
        });
        self.terrain_ramps.push(TerrainRampDef {
            id: 0,
            min_x: -104_000,
            max_x: -96_000,
            min_z: 112_000,
            max_z: 121_000,
            base_y_mm: 24,
            top_y_mm: 3_600,
            ascend_axis: 3, // ascending -Z (north)
            step_count: 14,
        });
        self.waterfalls.push(WaterfallDef {
            x_mm: -114_500,
            z_mm: 112_150,
            top_y_mm: 3_600,
            bottom_y_mm: 0,
            width_mm: 4_400,
        });
        self.prop(None, PropKind::StoneLantern, -106_000, 108_000, 3_600, 0);
        self.prop(None, PropKind::StoneLantern, -94_000, 108_000, 3_600, 0);
        self.prop(None, PropKind::TrainingDummy, -93_000, 103_000, 3_600, 0);
        self.prop(None, PropKind::BronzeBrazier, -100_000, 104_000, 3_600, 0);

        // Tier 2 (`y = 7.40 m`): `紫霄演武台` Grand Taiji Cliff Plaza
        self.terrain_platforms.push(TerrainPlatformDef {
            id: 1,
            name_zh: "武当 · 紫霄演武台",
            region: WorldRegionId::WudangPeak,
            min_x: -134_000,
            max_x: -96_000,
            min_z: 75_000,
            max_z: 91_000,
            top_y_mm: 7_400,
            style: FloorStyle::CeladonParlorTile,
            is_mountain_cliff: true,
        });
        self.terrain_ramps.push(TerrainRampDef {
            id: 1,
            min_x: -118_000,
            max_x: -110_000,
            min_z: 91_000,
            max_z: 99_500,
            base_y_mm: 3_600,
            top_y_mm: 7_400,
            ascend_axis: 3,
            step_count: 15,
        });
        self.waterfalls.push(WaterfallDef {
            x_mm: -99_500,
            z_mm: 91_150,
            top_y_mm: 7_400,
            bottom_y_mm: 3_600,
            width_mm: 4_000,
        });
        for &(bx, bz) in &[
            (-126_000, 79_000),
            (-104_000, 79_000),
            (-126_000, 88_000),
            (-104_000, 88_000),
        ] {
            self.prop(None, PropKind::BronzeBrazier, bx, bz, 7_400, 0);
        }
        self.prop(None, PropKind::WeaponRack, -130_000, 83_000, 7_400, 16_384);
        self.prop(None, PropKind::TrainingDummy, -101_000, 83_000, 7_400, 0);

        // Tier 3 (`y = 10.80 m`): `金顶 · 紫霄仙观` Summit Sanctuary Platform + Elevated Cutaway Hall!
        self.terrain_platforms.push(TerrainPlatformDef {
            id: 2,
            name_zh: "金顶 · 紫霄仙观",
            region: WorldRegionId::WudangPeak,
            min_x: -132_000,
            max_x: -100_000,
            min_z: 51_000,
            max_z: 69_000,
            top_y_mm: 10_800,
            style: FloorStyle::CourtyardStone,
            is_mountain_cliff: true,
        });
        self.terrain_ramps.push(TerrainRampDef {
            id: 2,
            min_x: -119_000,
            max_x: -111_000,
            min_z: 69_000,
            max_z: 76_000,
            base_y_mm: 7_400,
            top_y_mm: 10_800,
            ascend_axis: 3,
            step_count: 14,
        });
        // Elevated playable cutaway Taoist Sanctuary (`武当 · 紫霄大殿` @ y = 10.80 m)
        let wudang_id = self
            .buildings
            .iter()
            .map(|b| b.id)
            .max()
            .map_or(0, |m| m.saturating_add(1));
        let wy = 10_800;
        self.buildings.push(BuildingDef {
            id: wudang_id,
            name_zh: "武当 · 紫霄大殿",
            district_zh: "武当金顶",
            banner_text: "紫霄仙观",
            min_x: -126_000,
            max_x: -106_000,
            min_z: 53_000,
            max_z: 65_000,
            wall_height_mm: fh,
            ridge_height_mm: 6_200,
            has_upper_gallery: false,
            is_background_shell: false,
            use_slate_roof: true,
            has_forge_hearth: false,
            roof_tint: [0.16, 0.34, 0.44], // Wudang imperial turquoise-cobalt glazed tiles
            plaster_tint: [0.92, 0.89, 0.82],
            trim_tint: [0.64, 0.16, 0.12],
        });
        self.rooms.push(RoomDef {
            building_id: wudang_id,
            name_zh: "紫霄真武大殿",
            min_x: -126_000,
            max_x: -106_000,
            min_z: 53_000,
            max_z: 65_000,
        });
        self.floor_on(
            wudang_id,
            0,
            -125_800,
            -106_200,
            53_200,
            64_800,
            wy + 50,
            FloorStyle::CeladonParlorTile,
        );
        self.wall_on(
            Some(wudang_id),
            0,
            wy,
            -126_000,
            -106_000,
            53_000,
            53_000 + t,
            fh,
            false,
            false,
            true,
            false,
            false,
        );
        self.wall_on(
            Some(wudang_id),
            0,
            wy,
            -126_000,
            -126_000 + t,
            53_000,
            65_000,
            fh,
            false,
            false,
            true,
            false,
            false,
        );
        self.wall_on(
            Some(wudang_id),
            0,
            wy,
            -126_000,
            -118_000,
            65_000 - t,
            65_000,
            fh,
            true,
            false,
            true,
            false,
            false,
        );
        self.wall_on(
            Some(wudang_id),
            0,
            wy,
            -114_000,
            -106_000,
            65_000 - t,
            65_000,
            fh,
            true,
            false,
            true,
            false,
            false,
        );
        self.wall_on(
            Some(wudang_id),
            0,
            wy,
            -106_000 - t,
            -106_000,
            53_000,
            65_000,
            fh,
            true,
            false,
            true,
            false,
            false,
        );
        for &cx in &[-125_800, -118_000, -114_000, -106_200] {
            self.column_on(wudang_id, 0, wy, cx, 53_200, fh + 100, 175, false);
            self.column_on(wudang_id, 0, wy, cx, 64_800, fh + 100, 175, true);
        }
        self.prop_on(
            wudang_id,
            0,
            PropKind::BronzeBrazier,
            -116_000,
            59_400,
            wy + 50,
            0,
        );
        self.prop_sized_on(
            Some(wudang_id),
            0,
            PropKind::InkScreen,
            -116_000,
            55_200,
            wy + 50,
            0,
            3_200,
            180,
        );
        self.prop_on(
            wudang_id,
            0,
            PropKind::TeaTable,
            -121_500,
            60_000,
            wy + 50,
            0,
        );
        self.prop_on(
            wudang_id,
            0,
            PropKind::WeaponRack,
            -109_500,
            57_800,
            wy + 50,
            16_384,
        );
        // Scenic mountain pines framing the Wudang cliffs
        for &(px, pz) in &[
            (-114_000, 129_000),
            (-88_000, 128_000),
            (-126_000, 114_000),
            (-85_000, 108_000),
            (-137_000, 92_000),
            (-92_000, 88_000),
            (-136_000, 64_000),
            (-96_000, 62_000),
        ] {
            self.trees.push(TreeDef {
                x_mm: px,
                z_mm: pz,
                scale_bps: 12_200,
                kind: TreeKind::Pine,
            });
        }
        // High-altitude mountain herb nodes on Wudang Peak
        let next_nd = self.resource_nodes.len() as u8;
        self.resource_nodes.push(ResourceNodeDef {
            id: next_nd,
            material_u8: 1, // WildGinseng
            region: WorldRegionId::WudangPeak,
            x_mm: -109_000,
            z_mm: 103_000,
            y_mm: 3_600,
        });
        self.resource_nodes.push(ResourceNodeDef {
            id: next_nd + 1,
            material_u8: 2, // PurpleReishi
            region: WorldRegionId::WudangPeak,
            x_mm: -124_000,
            z_mm: 83_000,
            y_mm: 7_400,
        });

        // =====================================================================
        // 2. REGION 6: 汴京御街 · 樊楼坊市 (Southeast Grand Capital Metropolis, x:78..148m, z:54..140m)
        // =====================================================================
        self.clear_raid_footprint(76_000, 150_000, 52_000, 142_000);
        // Wide imperial flagstone plaza & grand avenue (`御街大街`)
        self.floor(
            78_000,
            146_000,
            56_000,
            138_000,
            20,
            FloorStyle::CourtyardStone,
        );
        self.floor(
            103_000,
            119_000,
            58_000,
            138_000,
            32,
            FloorStyle::FlagstoneStreet,
        );
        self.gates.push(LandmarkGateDef {
            x_mm: 111_000,
            z_mm: 118_000,
            yaw_u16: 0,
        });
        self.wayposts.push(WaypostDef {
            region: WorldRegionId::BianjingMetro,
            name_zh: "汴京御街驿",
            x_mm: 111_000,
            z_mm: 130_000,
        });
        // Four bustling imperial capital market canopies lining `御街`
        for &(sx, sz, c_rgb, s_rgb, lbl) in &[
            (
                105_200,
                108_000,
                [0.74, 0.22, 0.16],
                [0.94, 0.80, 0.42],
                "东京绸缎庄",
            ),
            (
                116_800,
                108_000,
                [0.18, 0.44, 0.48],
                [0.92, 0.86, 0.72],
                "官窑青瓷坊",
            ),
            (
                105_200,
                122_000,
                [0.68, 0.46, 0.18],
                [0.96, 0.88, 0.68],
                "汴京茗茶肆",
            ),
            (
                116_800,
                122_000,
                [0.56, 0.16, 0.20],
                [0.94, 0.78, 0.44],
                "樊楼美酒摊",
            ),
        ] {
            self.stalls.push(StallDef {
                x_mm: sx,
                z_mm: sz,
                half_w_mm: 2_100,
                half_d_mm: 1_400,
                canopy_rgb: c_rgb,
                stripe_rgb: s_rgb,
                label: lbl,
            });
            self.prop(None, PropKind::StallTable, sx, sz, 32, 0);
            self.prop(None, PropKind::StoneLantern, sx, sz - 2_600, 32, 0);
        }
        // Imperial Sky-Gallery Cornice Bridge spanning `御街` (`y = 4.20 m`) for dramatic rooftop jumps!
        self.terrain_platforms.push(TerrainPlatformDef {
            id: 3,
            name_zh: "御街飞桥檐廊",
            region: WorldRegionId::BianjingMetro,
            min_x: 102_000,
            max_x: 120_000,
            min_z: 91_500,
            max_z: 95_500,
            top_y_mm: 4_200,
            style: FloorStyle::BridgeTimber,
            is_mountain_cliff: false,
        });

        // --- Flagship 3-Storey Cutaway High-Rise: `汴京 · 樊楼` (x: 82..102 m, z: 72..90 m) ---
        let fanlou_id = wudang_id.saturating_add(1);
        self.buildings.push(BuildingDef {
            id: fanlou_id,
            name_zh: "汴京 · 樊楼",
            district_zh: "汴京御街",
            banner_text: "白矾樊楼",
            min_x: 82_000,
            max_x: 102_000,
            min_z: 72_000,
            max_z: 90_000,
            wall_height_mm: fh,
            ridge_height_mm: 9_800,
            has_upper_gallery: true,
            is_background_shell: false,
            use_slate_roof: true,
            has_forge_hearth: false,
            roof_tint: [0.22, 0.25, 0.34],
            plaster_tint: [0.95, 0.89, 0.78],
            trim_tint: [0.72, 0.16, 0.12],
        });
        self.rooms.push(RoomDef {
            building_id: fanlou_id,
            name_zh: "樊楼迎宾厅",
            min_x: 82_000,
            max_x: 102_000,
            min_z: 72_000,
            max_z: 90_000,
        });
        // 1F Fanlou
        self.floor_on(
            fanlou_id,
            0,
            82_200,
            101_800,
            72_200,
            89_800,
            50,
            FloorStyle::OakParlorPlank,
        );
        self.wall_on(
            Some(fanlou_id),
            0,
            0,
            82_000,
            102_000,
            72_000,
            72_000 + t,
            fh,
            false,
            false,
            true,
            false,
            false,
        );
        self.wall_on(
            Some(fanlou_id),
            0,
            0,
            82_000,
            82_000 + t,
            72_000,
            90_000,
            fh,
            false,
            false,
            true,
            false,
            false,
        );
        self.wall_on(
            Some(fanlou_id),
            0,
            0,
            82_000,
            102_000,
            90_000 - t,
            90_000,
            fh,
            true,
            false,
            true,
            false,
            false,
        );
        self.wall_on(
            Some(fanlou_id),
            0,
            0,
            102_000 - t,
            102_000,
            72_000,
            79_000,
            fh,
            true,
            false,
            true,
            false,
            false,
        );
        self.wall_on(
            Some(fanlou_id),
            0,
            0,
            102_000 - t,
            102_000,
            83_000,
            90_000,
            fh,
            true,
            false,
            true,
            false,
            false,
        );
        for &cx in &[82_200, 92_000, 101_800] {
            self.column_on(fanlou_id, 0, 0, cx, 72_200, fh + 90, 175, false);
            self.column_on(fanlou_id, 0, 0, cx, 89_800, fh + 90, 175, true);
        }
        self.prop_on(fanlou_id, 0, PropKind::TeaTable, 90_000, 81_000, 50, 0);
        self.prop_on(fanlou_id, 0, PropKind::BronzeBrazier, 95_000, 81_000, 50, 0);
        self.stairs.push(StairDef {
            building_id: fanlou_id,
            min_x: 84_200,
            max_x: 88_200,
            min_z: 73_400,
            max_z: 75_200,
            from_floor: 0,
            to_floor: 1,
            base_y_mm: 50,
            top_y_mm: fh + 50,
            ascend_axis: 0,
        });
        // 2F Fanlou (`二层 · 霓裳歌舞阁`, y = 3.50 m)
        self.upper_rooms.push(UpperRoomDef {
            building_id: fanlou_id,
            floor_level: 1,
            name_zh: "二层 · 霓裳歌舞阁",
            min_x: 82_000,
            max_x: 102_000,
            min_z: 72_000,
            max_z: 90_000,
        });
        self.floor_on(
            fanlou_id,
            1,
            82_200,
            101_800,
            75_400,
            89_800,
            fh + 50,
            FloorStyle::WarmPinePlank,
        );
        self.floor_on(
            fanlou_id,
            1,
            88_400,
            101_800,
            72_200,
            75_400,
            fh + 50,
            FloorStyle::WarmPinePlank,
        );
        self.wall_on(
            Some(fanlou_id),
            1,
            fh,
            82_000,
            102_000,
            72_000,
            72_000 + t,
            fh,
            false,
            false,
            true,
            false,
            false,
        );
        self.wall_on(
            Some(fanlou_id),
            1,
            fh,
            82_000,
            82_000 + t,
            72_000,
            90_000,
            fh,
            false,
            false,
            true,
            false,
            false,
        );
        self.wall_on(
            Some(fanlou_id),
            1,
            fh,
            82_000,
            102_000,
            90_000 - t,
            90_000,
            fh,
            true,
            false,
            true,
            false,
            false,
        );
        self.wall_on(
            Some(fanlou_id),
            1,
            fh,
            102_000 - t,
            102_000,
            72_000,
            90_000,
            fh,
            true,
            false,
            true,
            false,
            false,
        );
        self.prop_on(fanlou_id, 1, PropKind::TeaTable, 92_000, 81_000, fh + 50, 0);
        self.prop_on(
            fanlou_id,
            1,
            PropKind::WoodBench,
            90_800,
            81_000,
            fh + 50,
            16_384,
        );
        self.prop_on(
            fanlou_id,
            1,
            PropKind::BronzeBrazier,
            96_000,
            85_000,
            fh + 50,
            0,
        );
        self.prop_sized_on(
            Some(fanlou_id),
            1,
            PropKind::InkScreen,
            86_000,
            82_000,
            fh + 50,
            16_384,
            2_400,
            160,
        );
        let fy2 = fh * 2;
        self.stairs.push(StairDef {
            building_id: fanlou_id,
            min_x: 92_400,
            max_x: 96_400,
            min_z: 73_600,
            max_z: 75_400,
            from_floor: 1,
            to_floor: 2,
            base_y_mm: fh + 50,
            top_y_mm: fy2 + 50,
            ascend_axis: 0,
        });
        // 3F Fanlou (`三层 · 摘星御宴台`, y = 6.95 m)
        self.upper_rooms.push(UpperRoomDef {
            building_id: fanlou_id,
            floor_level: 2,
            name_zh: "三层 · 摘星御宴台",
            min_x: 82_000,
            max_x: 102_000,
            min_z: 72_000,
            max_z: 90_000,
        });
        let h3 = 2_950;
        self.floor_on(
            fanlou_id,
            2,
            83_200,
            100_800,
            75_600,
            88_800,
            fy2 + 50,
            FloorStyle::CeladonParlorTile,
        );
        self.floor_on(
            fanlou_id,
            2,
            96_600,
            100_800,
            73_200,
            75_600,
            fy2 + 50,
            FloorStyle::CeladonParlorTile,
        );
        self.wall_on(
            Some(fanlou_id),
            2,
            fy2,
            83_200,
            100_800,
            73_200,
            73_200 + t,
            h3,
            false,
            false,
            true,
            false,
            false,
        );
        self.wall_on(
            Some(fanlou_id),
            2,
            fy2,
            83_200,
            83_200 + t,
            73_200,
            88_800,
            h3,
            false,
            false,
            true,
            false,
            false,
        );
        self.wall_on(
            Some(fanlou_id),
            2,
            fy2,
            83_200,
            100_800,
            88_800 - t,
            88_800,
            h3,
            true,
            false,
            true,
            false,
            false,
        );
        self.wall_on(
            Some(fanlou_id),
            2,
            fy2,
            100_800 - t,
            100_800,
            73_200,
            88_800,
            h3,
            true,
            false,
            true,
            false,
            false,
        );
        for &cx in &[83_400, 92_000, 100_600] {
            self.column_on(fanlou_id, 2, fy2, cx, 73_400, h3 + 80, 160, false);
            self.column_on(fanlou_id, 2, fy2, cx, 88_600, h3 + 80, 160, true);
        }
        self.prop_on(
            fanlou_id,
            2,
            PropKind::TeaTable,
            91_500,
            81_500,
            fy2 + 50,
            0,
        );
        self.prop_on(
            fanlou_id,
            2,
            PropKind::WoodBench,
            90_200,
            81_500,
            fy2 + 50,
            16_384,
        );
        self.prop_on(
            fanlou_id,
            2,
            PropKind::WoodBench,
            92_800,
            81_500,
            fy2 + 50,
            16_384,
        );
        self.prop_on(
            fanlou_id,
            2,
            PropKind::BronzeBrazier,
            95_600,
            78_500,
            fy2 + 50,
            0,
        );
        self.prop_on(
            fanlou_id,
            2,
            PropKind::StoneLantern,
            86_000,
            86_400,
            fy2 + 50,
            0,
        );
        self.prop_on(
            fanlou_id,
            2,
            PropKind::StoneLantern,
            97_500,
            86_400,
            fy2 + 50,
            0,
        );
        self.prop_sized_on(
            Some(fanlou_id),
            2,
            PropKind::InkScreen,
            87_200,
            77_000,
            fy2 + 50,
            0,
            2_600,
            160,
        );

        // --- Surrounding 2-Storey Metropolitan Skyline Towers (Walkable Rooftops for `飞檐走壁`!) ---
        let mut next_bid = fanlou_id.saturating_add(1);
        for &(name, banner, x0, x1, z0, z1, roof_rgb, trim_rgb) in &[
            (
                "金明绸缎阁",
                "金明绸缎",
                120_000,
                138_000,
                72_000,
                88_000,
                [0.24, 0.32, 0.38],
                [0.64, 0.18, 0.14],
            ),
            (
                "翰林书局楼",
                "翰林书局",
                120_000,
                138_000,
                96_000,
                112_000,
                [0.26, 0.28, 0.34],
                [0.20, 0.34, 0.44],
            ),
            (
                "万宝珍玩楼",
                "万宝珍玩",
                84_000,
                100_000,
                98_000,
                114_000,
                [0.32, 0.25, 0.22],
                [0.68, 0.20, 0.14],
            ),
        ] {
            let bid = next_bid;
            next_bid = next_bid.saturating_add(1);
            self.buildings.push(BuildingDef {
                id: bid,
                name_zh: name,
                district_zh: "汴京御街",
                banner_text: banner,
                min_x: x0,
                max_x: x1,
                min_z: z0,
                max_z: z1,
                wall_height_mm: 3_600,
                ridge_height_mm: 7_200,
                has_upper_gallery: true,
                is_background_shell: true,
                use_slate_roof: true,
                has_forge_hearth: false,
                roof_tint: roof_rgb,
                plaster_tint: [0.92, 0.87, 0.78],
                trim_tint: trim_rgb,
            });
            self.wall(
                Some(bid),
                x0,
                x1,
                z0,
                z0 + t,
                3_600,
                false,
                false,
                true,
                false,
                false,
            );
            self.wall(
                Some(bid),
                x0,
                x1,
                z1 - t,
                z1,
                3_600,
                false,
                false,
                true,
                false,
                false,
            );
            self.wall(
                Some(bid),
                x0,
                x0 + t,
                z0,
                z1,
                3_600,
                false,
                false,
                true,
                false,
                false,
            );
            self.wall(
                Some(bid),
                x1 - t,
                x1,
                z0,
                z1,
                3_600,
                false,
                false,
                true,
                false,
                false,
            );
        }
        // Imperial boulevard avenue maples, ginkgos & street lanterns
        for &(tx, tz, tk) in &[
            (101_000, 126_000, TreeKind::Ginkgo),
            (121_000, 126_000, TreeKind::Ginkgo),
            (101_000, 64_000, TreeKind::Maple),
            (121_000, 64_000, TreeKind::Maple),
            (79_000, 126_000, TreeKind::Willow),
            (142_000, 92_000, TreeKind::Ginkgo),
        ] {
            self.trees.push(TreeDef {
                x_mm: tx,
                z_mm: tz,
                scale_bps: 11_600,
                kind: tk,
            });
        }

        // =====================================================================
        // 3. BREAKABLE HIGH-RISE UPPER-STOREY WINDOWS (`飞身破窗`) ACROSS ALL MULTI-STOREY LANDMARKS
        // =====================================================================
        let qixia_id = self
            .buildings
            .iter()
            .find(|b| b.name_zh == "栖霞书院 · 藏经阁")
            .map(|b| b.id);
        let mut wins = vec![
            // `清河酒楼` (id = 0) 2F South & East carved glowing windows
            BreakableWindowDef {
                id: 0,
                building_id: 0,
                floor_level: 1,
                x_mm: -4_400,
                z_mm: 500,
                base_y_mm: 3_500,
                width_mm: 2_600,
                height_mm: 2_100,
                along_x: true,
                inward_x: 0,
                inward_z: -1,
                is_broken: false,
            },
            BreakableWindowDef {
                id: 1,
                building_id: 0,
                floor_level: 1,
                x_mm: 6_000,
                z_mm: -5_600,
                base_y_mm: 3_500,
                width_mm: 2_400,
                height_mm: 2_100,
                along_x: false,
                inward_x: -1,
                inward_z: 0,
                is_broken: false,
            },
            // `汴京 · 樊楼` 2F & 3F East (facing 御街!) & South (facing 万宝珍玩楼!) high-rise windows!
            BreakableWindowDef {
                id: 2,
                building_id: fanlou_id,
                floor_level: 1,
                x_mm: 102_000,
                z_mm: 81_000,
                base_y_mm: 3_500,
                width_mm: 2_800,
                height_mm: 2_200,
                along_x: false,
                inward_x: -1,
                inward_z: 0,
                is_broken: false,
            },
            BreakableWindowDef {
                id: 3,
                building_id: fanlou_id,
                floor_level: 2,
                x_mm: 100_800,
                z_mm: 81_000,
                base_y_mm: 6_950,
                width_mm: 2_800,
                height_mm: 2_200,
                along_x: false,
                inward_x: -1,
                inward_z: 0,
                is_broken: false,
            },
            BreakableWindowDef {
                id: 4,
                building_id: fanlou_id,
                floor_level: 1,
                x_mm: 92_000,
                z_mm: 90_000,
                base_y_mm: 3_500,
                width_mm: 2_800,
                height_mm: 2_200,
                along_x: true,
                inward_x: 0,
                inward_z: -1,
                is_broken: false,
            },
            BreakableWindowDef {
                id: 5,
                building_id: fanlou_id,
                floor_level: 2,
                x_mm: 92_000,
                z_mm: 88_800,
                base_y_mm: 6_950,
                width_mm: 2_800,
                height_mm: 2_200,
                along_x: true,
                inward_x: 0,
                inward_z: -1,
                is_broken: false,
            },
        ];
        if let Some(qid) = qixia_id {
            wins.push(BreakableWindowDef {
                id: 6,
                building_id: qid,
                floor_level: 1,
                x_mm: 19_500,
                z_mm: 54_200,
                base_y_mm: 3_500,
                width_mm: 2_600,
                height_mm: 2_100,
                along_x: true,
                inward_x: 0,
                inward_z: 1,
                is_broken: false,
            });
            wins.push(BreakableWindowDef {
                id: 7,
                building_id: qid,
                floor_level: 2,
                x_mm: 19_400,
                z_mm: 55_200,
                base_y_mm: 6_950,
                width_mm: 2_600,
                height_mm: 2_100,
                along_x: true,
                inward_x: 0,
                inward_z: 1,
                is_broken: false,
            });
        }
        self.breakable_windows = wins;
    }

    /// M22 Region 7: Stormveil Castle (`史东薇尔城`) inspired 4-tier vertically interconnected
    /// Northern Song cliffside mega-stronghold **`听风悬城 · 绝壁雄关`** (NW `x: -162..-88 m, z: -154..-74 m`).
    ///
    /// Features dual-route infiltration (armored barbican kill-box main gate vs western cliffside
    /// `轻功` flank ledges → `4.6 m` crenellated curtain-wall rampart walk → overhead sky-rampart
    /// bridge looking down into the barbican → one-way shortcut winch lever unlocking the main gate
    /// back to `听风关驿` → east corner battlement leap & high-rise `轻功破窗` into the 3-storey
    /// cutaway inner keep `听风主堡` → `8.4 m` upper summit boss arena `听风绝顶 · 啸天校场`).
    #[allow(clippy::too_many_lines)]
    fn apply_m22_windcliff_citadel(&mut self) {
        self.arena_half_extent_mm = 176_000;
        self.clear_raid_footprint(-164_000, -86_000, -156_000, -72_000);
        let t = 340;
        let fh = 3_450;

        // 1. Entry Approach Plaza (`0.0 m`) + `听风关驿` Post-Station Waypost (`-124 m, -76 m`)
        self.floor(
            -152_000,
            -96_000,
            -102_000,
            -73_000,
            20,
            FloorStyle::CourtyardStone,
        );
        self.floor(
            -130_000,
            -118_000,
            -100_000,
            -73_000,
            34,
            FloorStyle::FlagstoneStreet,
        );
        self.wayposts.push(WaypostDef {
            region: WorldRegionId::WindcliffCitadel,
            name_zh: "听风关驿",
            x_mm: -124_000,
            z_mm: -76_000,
        });
        self.gates.push(LandmarkGateDef {
            x_mm: -124_000,
            z_mm: -81_000,
            yaw_u16: 0,
        });
        // Route A: Sealed Barbican Gatehouse Perimeter (`x: -140..-108 m, z: -102..-86 m`, `0.0 m`)
        // South outer fortress wall flanking the 6 m iron portcullis archway (`x: -127..-121 m, z: -86 m`)
        self.wall(
            None, -140_000, -127_000, -86_400, -85_600, 3_600, false, false, false, false, false,
        );
        self.wall(
            None, -121_000, -108_000, -86_400, -85_600, 3_600, false, false, false, false, false,
        );
        // Barbican inner east/west stone courtyard walls
        self.wall(
            None, -140_000, -139_400, -102_000, -86_000, 3_600, false, false, false, false, false,
        );
        self.wall(
            None, -108_600, -108_000, -102_000, -86_000, 3_600, false, false, false, false, false,
        );
        // Sealed Iron Main Gate Portcullis (`MazeGateDef` id=2) — unlocked via One-Way Winch Lever on 4.6 m Rampart!
        self.maze_gates.push(MazeGateDef {
            id: 2,
            building_id: 250,
            min_x: -127_000,
            max_x: -121_000,
            min_z: -86_300,
            max_z: -85_700,
            height_mm: 3_550,
        });
        // Barbican kill-box powder kegs, war drums & stone braziers (`0.0 m`, visible right below the 4.6 m sky-rampart!)
        for &(kx, kz) in &[
            (-129_500, -92_500),
            (-118_500, -92_500),
            (-126_000, -96_500),
            (-122_000, -96_500),
        ] {
            self.prop(None, PropKind::PowderKeg, kx, kz, 34, 0);
        }
        for &(bx, bz) in &[
            (-132_000, -83_000),
            (-116_000, -83_000),
            (-135_000, -95_000),
            (-113_000, -95_000),
        ] {
            self.prop(None, PropKind::BronzeBrazier, bx, bz, 34, 0);
        }
        self.prop(None, PropKind::WarDrum, -133_000, -90_000, 34, 0);
        self.prop(None, PropKind::WeaponRack, -114_500, -90_500, 34, 16_384);

        // 2. ROUTE B (Stormveil Cliffside Flank): West Abyssal Cliff Ledge (`2.4 m`) -> Curtain-Wall Battlements (`4.6 m`)
        self.terrain_platforms.push(TerrainPlatformDef {
            id: 4,
            name_zh: "听风 · 西崖暗道",
            region: WorldRegionId::WindcliffCitadel,
            min_x: -152_000,
            max_x: -140_000,
            min_z: -90_000,
            max_z: -78_000,
            top_y_mm: 2_400,
            style: FloorStyle::CourtyardStone,
            is_mountain_cliff: true,
        });
        self.terrain_ramps.push(TerrainRampDef {
            id: 3,
            min_x: -148_500,
            max_x: -143_500,
            min_z: -78_000,
            max_z: -73_000,
            base_y_mm: 20,
            top_y_mm: 2_400,
            ascend_axis: 3, // Climb -Z from outer road onto West Cliff Ledge
            step_count: 10,
        });
        // Cliffside flank stair linking `西崖暗道` (`2.4 m`) up onto `西城马道` (`4.6 m`)
        self.terrain_ramps.push(TerrainRampDef {
            id: 6,
            min_x: -149_000,
            max_x: -144_000,
            min_z: -92_500,
            max_z: -87_500,
            base_y_mm: 2_400,
            top_y_mm: 4_600,
            ascend_axis: 3, // Climb -Z from West Cliff Ledge onto West Battlement Walk
            step_count: 10,
        });
        // West Curtain-Wall Battlement Walk (`4.6 m`, `西城马道`)
        self.terrain_platforms.push(TerrainPlatformDef {
            id: 5,
            name_zh: "听风 · 西城马道",
            region: WorldRegionId::WindcliffCitadel,
            min_x: -152_000,
            max_x: -140_000,
            min_z: -124_000,
            max_z: -90_000,
            top_y_mm: 4_600,
            style: FloorStyle::FlagstoneStreet,
            is_mountain_cliff: true,
        });
        // South Gatehouse Overhead Sky-Rampart Bridge (`4.6 m`, `瓮城飞桥箭道` spanning directly over the sealed gate & barbican!)
        self.terrain_platforms.push(TerrainPlatformDef {
            id: 6,
            name_zh: "瓮城飞桥箭道",
            region: WorldRegionId::WindcliffCitadel,
            min_x: -140_000,
            max_x: -108_000,
            min_z: -91_200,
            max_z: -86_200,
            top_y_mm: 4_600,
            style: FloorStyle::BridgeTimber,
            is_mountain_cliff: false,
        });
        // Stormveil One-Way Shortcut Winch Lever (`MazeLeverDef` id=2) atop the `4.6 m` Gatehouse Sky-Rampart!
        self.maze_levers.push(MazeLeverDef {
            id: 2,
            building_id: 250,
            label_zh: "瓮城绞盘掣",
            x_mm: -124_000,
            z_mm: -88_700,
            y_mm: 4_600,
        });
        // East Curtain-Wall Battlement Walk & Corner Watchtower (`4.6 m`, `东城箭楼马道` — launching point for 2F Keep Window Breach!)
        self.terrain_platforms.push(TerrainPlatformDef {
            id: 7,
            name_zh: "听风 · 东城箭楼马道",
            region: WorldRegionId::WindcliffCitadel,
            min_x: -108_000,
            max_x: -96_000,
            min_z: -126_000,
            max_z: -86_000,
            top_y_mm: 4_600,
            style: FloorStyle::FlagstoneStreet,
            is_mountain_cliff: true,
        });
        self.prop(None, PropKind::BronzeBrazier, -146_000, -104_000, 4_600, 0);
        self.prop(None, PropKind::BronzeBrazier, -102_000, -104_000, 4_600, 0);
        self.prop(None, PropKind::BronzeBrazier, -102_000, -114_000, 4_600, 0);
        self.prop(None, PropKind::PowderKeg, -145_500, -112_000, 4_600, 0);
        self.prop(
            None,
            PropKind::WeaponRack,
            -100_000,
            -119_000,
            4_600,
            16_384,
        );

        // Inner Keep Citadel Terrace (`4.6 m`, `听风中堡台`, connected to East/West battlements via flanking courts)
        self.terrain_platforms.push(TerrainPlatformDef {
            id: 9,
            name_zh: "听风 · 中堡内台",
            region: WorldRegionId::WindcliffCitadel,
            min_x: -140_000,
            max_x: -108_000,
            min_z: -126_000,
            max_z: -102_000,
            top_y_mm: 4_600,
            style: FloorStyle::CourtyardStone,
            is_mountain_cliff: true,
        });
        // Stair connecting Lower Barbican (`0.0 m`) up to Inner Keep Terrace (`4.6 m`) once inside the barbican!
        self.terrain_ramps.push(TerrainRampDef {
            id: 4,
            min_x: -127_500,
            max_x: -120_500,
            min_z: -102_000,
            max_z: -95_500,
            base_y_mm: 20,
            top_y_mm: 4_600,
            ascend_axis: 3, // Climb -Z from barbican up to Inner Keep Terrace
            step_count: 15,
        });

        // 3. Flagship Elevated 3-Storey Cutaway Inner Keep: `听风主堡 · 镇关大殿` (base_y = 4.60 m -> 8.05 m -> 11.50 m!)
        let keep_id = self
            .buildings
            .iter()
            .map(|b| b.id)
            .max()
            .map_or(0, |m| m.saturating_add(1));
        let ky0 = 4_600;
        let ky1 = ky0 + fh; // 8_050 mm (2F)
        let ky2 = ky0 + fh * 2; // 11_500 mm (3F)
        self.buildings.push(BuildingDef {
            id: keep_id,
            name_zh: "听风主堡 · 镇关大殿",
            district_zh: "听风悬城",
            banner_text: "镇关雄堡",
            min_x: -136_000,
            max_x: -112_000,
            min_z: -124_000,
            max_z: -106_000,
            wall_height_mm: fh,
            ridge_height_mm: 10_200,
            has_upper_gallery: true,
            is_background_shell: false,
            use_slate_roof: true,
            has_forge_hearth: false,
            roof_tint: [0.22, 0.24, 0.30], // Iron-slate Northern Song fortress keep roof
            plaster_tint: [0.78, 0.76, 0.72],
            trim_tint: [0.64, 0.16, 0.12],
        });
        self.rooms.push(RoomDef {
            building_id: keep_id,
            name_zh: "一层 · 镇关铁甲厅",
            min_x: -136_000,
            max_x: -112_000,
            min_z: -124_000,
            max_z: -106_000,
        });
        // 1F Inner Keep (`y = 4.65 m`)
        self.floor_on(
            keep_id,
            0,
            -135_800,
            -112_200,
            -123_800,
            -106_200,
            ky0 + 50,
            FloorStyle::CourtyardStone,
        );
        self.wall_on(
            Some(keep_id),
            0,
            ky0,
            -136_000,
            -112_000,
            -124_000,
            -124_000 + t,
            fh,
            false,
            false,
            true,
            false,
            false,
        );
        self.wall_on(
            Some(keep_id),
            0,
            ky0,
            -136_000,
            -136_000 + t,
            -124_000,
            -106_000,
            fh,
            false,
            false,
            true,
            false,
            false,
        );
        self.wall_on(
            Some(keep_id),
            0,
            ky0,
            -112_000 - t,
            -112_000,
            -124_000,
            -106_000,
            fh,
            true,
            false,
            true,
            false,
            false,
        );
        // Wide south archway into 1F Keep (`x: -126..-122 m`)
        self.wall_on(
            Some(keep_id),
            0,
            ky0,
            -136_000,
            -126_000,
            -106_000 - t,
            -106_000,
            fh,
            true,
            false,
            true,
            false,
            false,
        );
        self.wall_on(
            Some(keep_id),
            0,
            ky0,
            -122_000,
            -112_000,
            -106_000 - t,
            -106_000,
            fh,
            true,
            false,
            true,
            false,
            false,
        );
        for &cx in &[-135_600, -124_000, -112_400] {
            self.column_on(keep_id, 0, ky0, cx, -123_600, fh + 90, 185, false);
            self.column_on(keep_id, 0, ky0, cx, -106_400, fh + 90, 185, true);
        }
        self.prop_on(
            keep_id,
            0,
            PropKind::BronzeBrazier,
            -129_000,
            -115_000,
            ky0 + 50,
            0,
        );
        self.prop_on(
            keep_id,
            0,
            PropKind::BronzeBrazier,
            -119_000,
            -115_000,
            ky0 + 50,
            0,
        );
        self.prop_on(
            keep_id,
            0,
            PropKind::WeaponRack,
            -133_500,
            -116_000,
            ky0 + 50,
            16_384,
        );
        self.prop_on(
            keep_id,
            0,
            PropKind::PowderKeg,
            -116_000,
            -111_500,
            ky0 + 50,
            0,
        );
        self.stairs.push(StairDef {
            building_id: keep_id,
            min_x: -133_600,
            max_x: -129_600,
            min_z: -122_200,
            max_z: -120_400,
            from_floor: 0,
            to_floor: 1,
            base_y_mm: ky0 + 50,
            top_y_mm: ky1 + 50,
            ascend_axis: 0,
        });
        // 2F Inner Keep (`二层 · 虎符军机阁`, `y = 8.10 m` — directly breachable from `4.6 m` East Battlement via Window id=8!)
        self.upper_rooms.push(UpperRoomDef {
            building_id: keep_id,
            floor_level: 1,
            name_zh: "二层 · 虎符军机阁",
            min_x: -136_000,
            max_x: -112_000,
            min_z: -124_000,
            max_z: -106_000,
        });
        self.floor_on(
            keep_id,
            1,
            -135_800,
            -112_200,
            -120_200,
            -106_200,
            ky1 + 50,
            FloorStyle::OakParlorPlank,
        );
        self.floor_on(
            keep_id,
            1,
            -129_400,
            -112_200,
            -123_800,
            -120_200,
            ky1 + 50,
            FloorStyle::OakParlorPlank,
        );
        self.wall_on(
            Some(keep_id),
            1,
            ky1,
            -136_000,
            -112_000,
            -124_000,
            -124_000 + t,
            fh,
            false,
            false,
            true,
            false,
            false,
        );
        self.wall_on(
            Some(keep_id),
            1,
            ky1,
            -136_000,
            -136_000 + t,
            -124_000,
            -106_000,
            fh,
            false,
            false,
            true,
            false,
            false,
        );
        self.wall_on(
            Some(keep_id),
            1,
            ky1,
            -136_000,
            -112_000,
            -106_000 - t,
            -106_000,
            fh,
            true,
            false,
            true,
            false,
            false,
        );
        self.wall_on(
            Some(keep_id),
            1,
            ky1,
            -112_000 - t,
            -112_000,
            -124_000,
            -106_000,
            fh,
            true,
            false,
            true,
            false,
            false,
        );
        self.prop_on(
            keep_id,
            1,
            PropKind::TeaTable,
            -124_000,
            -114_500,
            ky1 + 50,
            0,
        );
        self.prop_on(
            keep_id,
            1,
            PropKind::BronzeBrazier,
            -117_500,
            -118_000,
            ky1 + 50,
            0,
        );
        self.prop_on(
            keep_id,
            1,
            PropKind::BronzeBrazier,
            -130_500,
            -109_500,
            ky1 + 50,
            0,
        );
        self.prop_on(
            keep_id,
            1,
            PropKind::TeaTable,
            -118_500,
            -111_000,
            ky1 + 50,
            0,
        );
        self.prop_on(
            keep_id,
            1,
            PropKind::WeaponRack,
            -134_200,
            -111_500,
            ky1 + 50,
            0,
        );
        self.prop_on(
            keep_id,
            1,
            PropKind::WarDrum,
            -128_500,
            -118_500,
            ky1 + 50,
            0,
        );
        self.prop_sized_on(
            Some(keep_id),
            1,
            PropKind::InkScreen,
            -130_000,
            -115_000,
            ky1 + 50,
            16_384,
            2_400,
            160,
        );
        self.stairs.push(StairDef {
            building_id: keep_id,
            min_x: -124_500,
            max_x: -120_500,
            min_z: -122_200,
            max_z: -120_400,
            from_floor: 1,
            to_floor: 2,
            base_y_mm: ky1 + 50,
            top_y_mm: ky2 + 50,
            ascend_axis: 0,
        });
        // 3F Inner Keep (`三层 · 摘云观澜顶`, `y = 11.55 m` sky-high castle crown!)
        self.upper_rooms.push(UpperRoomDef {
            building_id: keep_id,
            floor_level: 2,
            name_zh: "三层 · 摘云观澜顶",
            min_x: -136_000,
            max_x: -112_000,
            min_z: -124_000,
            max_z: -106_000,
        });
        let h3 = 2_950;
        self.floor_on(
            keep_id,
            2,
            -134_600,
            -113_400,
            -120_200,
            -107_400,
            ky2 + 50,
            FloorStyle::CeladonParlorTile,
        );
        self.floor_on(
            keep_id,
            2,
            -120_300,
            -113_400,
            -122_800,
            -120_200,
            ky2 + 50,
            FloorStyle::CeladonParlorTile,
        );
        self.wall_on(
            Some(keep_id),
            2,
            ky2,
            -134_600,
            -113_400,
            -122_800,
            -122_800 + t,
            h3,
            false,
            false,
            true,
            false,
            false,
        );
        self.wall_on(
            Some(keep_id),
            2,
            ky2,
            -134_600,
            -134_600 + t,
            -122_800,
            -107_400,
            h3,
            false,
            false,
            true,
            false,
            false,
        );
        self.wall_on(
            Some(keep_id),
            2,
            ky2,
            -134_600,
            -113_400,
            -107_400 - t,
            -107_400,
            h3,
            true,
            false,
            true,
            false,
            false,
        );
        self.wall_on(
            Some(keep_id),
            2,
            ky2,
            -113_400 - t,
            -113_400,
            -122_800,
            -107_400,
            h3,
            true,
            false,
            true,
            false,
            false,
        );
        self.prop_on(
            keep_id,
            2,
            PropKind::BronzeBrazier,
            -124_000,
            -115_000,
            ky2 + 50,
            0,
        );
        self.prop_on(
            keep_id,
            2,
            PropKind::StoneLantern,
            -130_500,
            -111_000,
            ky2 + 50,
            0,
        );
        self.prop_on(
            keep_id,
            2,
            PropKind::StoneLantern,
            -117_500,
            -111_000,
            ky2 + 50,
            0,
        );
        self.prop_sized_on(
            Some(keep_id),
            2,
            PropKind::InkScreen,
            -124_000,
            -119_500,
            ky2 + 50,
            0,
            2_800,
            160,
        );

        // Breakable High-Rise Window (`id=8` on `听风主堡` 2F East Facade @ `y = 8.05 m`, reachable by `轻功` leap from `4.6 m` East Battlement!)
        let next_win_id = self.breakable_windows.len() as u8;
        self.breakable_windows.push(BreakableWindowDef {
            id: next_win_id,
            building_id: keep_id,
            floor_level: 1,
            x_mm: -112_000,
            z_mm: -114_000,
            base_y_mm: ky1,
            width_mm: 2_800,
            height_mm: 2_200,
            along_x: false,
            inward_x: -1,
            inward_z: 0,
            is_broken: false,
        });

        // 4. UPPER CITADEL SUMMIT BOSS ARENA (`听风绝顶 · 啸天校场`, `y = 8.40 m`, `x: -154..-96 m, z: -152..-128 m`)
        self.terrain_platforms.push(TerrainPlatformDef {
            id: 8,
            name_zh: "听风绝顶 · 啸天校场",
            region: WorldRegionId::WindcliffCitadel,
            min_x: -154_000,
            max_x: -96_000,
            min_z: -152_000,
            max_z: -128_000,
            top_y_mm: 8_400,
            style: FloorStyle::CeladonParlorTile,
            is_mountain_cliff: true,
        });
        // Grand stone rampart stair rising from West Battlement (`4.6 m`) up to Summit Arena (`8.4 m`)!
        self.terrain_ramps.push(TerrainRampDef {
            id: 5,
            min_x: -149_500,
            max_x: -142_500,
            min_z: -128_500,
            max_z: -122_000,
            base_y_mm: 4_600,
            top_y_mm: 8_400,
            ascend_axis: 3, // Climb -Z up to `听风绝顶 · 啸天校场`
            step_count: 14,
        });
        for &(bx, bz) in &[
            (-144_000, -133_000),
            (-104_000, -133_000),
            (-144_000, -147_000),
            (-104_000, -147_000),
        ] {
            self.prop(None, PropKind::BronzeBrazier, bx, bz, 8_400, 0);
        }
        self.prop(None, PropKind::WarDrum, -135_000, -145_000, 8_400, 0);
        self.prop(None, PropKind::WarDrum, -113_000, -145_000, 8_400, 0);
        // 10th Treasure Chest (`6★ 传世` Imperial Citadel Vault Chest atop the `8.4 m` Summit!)
        let chest_id = self.chests.len() as u8;
        self.chests.push(ChestDef {
            id: chest_id,
            provenance_zh: "青州废堡",
            label_zh: "听风镇关玉玺匣",
            x_mm: -124_000,
            z_mm: -147_500,
            yaw_u16: 16_384,
            min_stars: 6,
            is_imperial: true,
        });
        // Scenic crag pines & ore veins around Windcliff Citadel
        for &(tx, tz) in &[
            (-156_000, -84_000),
            (-92_000, -84_000),
            (-157_000, -112_000),
            (-91_000, -116_000),
            (-156_000, -140_000),
            (-92_000, -142_000),
        ] {
            self.trees.push(TreeDef {
                x_mm: tx,
                z_mm: tz,
                scale_bps: 12_400,
                kind: TreeKind::Pine,
            });
        }
        let next_nd = self.resource_nodes.len() as u8;
        self.resource_nodes.push(ResourceNodeDef {
            id: next_nd,
            material_u8: 6, // ColdIronOre
            region: WorldRegionId::WindcliffCitadel,
            x_mm: -146_000,
            z_mm: -84_000,
            y_mm: 2_400,
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use jianghu_core::RngService;

    #[test]
    fn m3_district_policies_bridge_camber_and_urbanism_invariants() {
        let mut rng = RngService::new(42);
        let scene = SettlementScene::build_qinghe(&mut rng);
        assert!(
            !scene.district_at(19_500, 34_000).policy.allow_heavy_carts,
            "Qixia Scholar Garden must ban heavy carts"
        );
        assert_eq!(
            scene.district_at(19_500, 34_000).policy.artisan_smoke_tier,
            0
        );
        assert!(
            scene.district_at(32_000, -4_000).policy.allow_heavy_carts,
            "Artisan Lane must allow supply carts"
        );
        for p in &scene.props {
            if p.kind == PropKind::MerchantCart {
                assert!(
                    scene.district_at(p.x_mm, p.z_mm).policy.allow_heavy_carts,
                    "MerchantCart at ({}, {}) violates district policy",
                    p.x_mm,
                    p.z_mm
                );
            }
        }
        assert!(scene.ground_height_mm(-4_400, 15_700) >= 1_600);
        assert_eq!(scene.ground_height_mm(-4_400, 6_000), 0);
        assert!(
            scene.trees.len() >= 220,
            "expected >= 220 trees, got {}",
            scene.trees.len()
        );
        assert!(scene.curbs.len() >= 80);
        assert!(scene.promenade_lamps.len() >= 30);
        assert!(scene.curved_paths.len() >= 40);
    }
}
