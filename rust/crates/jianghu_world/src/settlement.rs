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

use crate::geology::{GEO_OASIS_CX_M, GEO_OASIS_CZ_M, GeoTerrainField};
use jianghu_core::{RngService, RngStreamId};
use serde::{Deserialize, Serialize};

pub(crate) mod walk;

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
    FortressAshlar,
    QuarryHallStone,
    ImperialParquet,
    JadeMarbleDais,
    MossyPlazaFlagstone,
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

/// M33 physical substance chemistry classification (`15` authentic Song Dynasty materials & payloads).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum SubstanceKind {
    SeasonedTimber = 0,
    GlazedCeramic = 1,
    FermentedLiquor = 2,
    LampOil = 3,
    BlackPowder = 4,
    PureWater = 5,
    WroughtIron = 6,
    CastBronze = 7,
    CarvedStone = 8,
    WovenSilk = 9,
    DriedThatch = 10,
    HerbalResin = 11,
    RipeOrchardFruit = 12,
    CrystallineJade = 13,
    CoalCharcoal = 14,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SubstanceProps {
    pub name_zh: &'static str,
    /// `0..=10_000` flammability in basis points (`>= 6_000` readily ignites into FireSea).
    pub flammability_bps: u16,
    /// `0..=10_000` electrical/lightning conductivity (`>= 6_000` chains thunder arcs).
    pub conductivity_bps: u16,
    /// `0..=10_000` shatter brittleness.
    pub brittleness_bps: u16,
    /// True if shattering releases a fluid/vapor surface pool onto the ground.
    pub is_fluid_or_vapor: bool,
}

impl SubstanceKind {
    pub const fn props(self) -> SubstanceProps {
        match self {
            Self::SeasonedTimber => SubstanceProps {
                name_zh: "油松硬木",
                flammability_bps: 5_200,
                conductivity_bps: 800,
                brittleness_bps: 4_500,
                is_fluid_or_vapor: false,
            },
            Self::GlazedCeramic => SubstanceProps {
                name_zh: "青花釉陶",
                flammability_bps: 0,
                conductivity_bps: 400,
                brittleness_bps: 9_200,
                is_fluid_or_vapor: false,
            },
            Self::FermentedLiquor => SubstanceProps {
                name_zh: "陈年花雕",
                flammability_bps: 8_800,
                conductivity_bps: 3_200,
                brittleness_bps: 0,
                is_fluid_or_vapor: true,
            },
            Self::LampOil => SubstanceProps {
                name_zh: "猛火桐油",
                flammability_bps: 9_800,
                conductivity_bps: 600,
                brittleness_bps: 0,
                is_fluid_or_vapor: true,
            },
            Self::BlackPowder => SubstanceProps {
                name_zh: "黑火药粉",
                flammability_bps: 10_000,
                conductivity_bps: 1_200,
                brittleness_bps: 9_800,
                is_fluid_or_vapor: false,
            },
            Self::PureWater => SubstanceProps {
                name_zh: "清泉井水",
                flammability_bps: 0,
                conductivity_bps: 9_500,
                brittleness_bps: 0,
                is_fluid_or_vapor: true,
            },
            Self::WroughtIron => SubstanceProps {
                name_zh: "百炼精铁",
                flammability_bps: 0,
                conductivity_bps: 9_000,
                brittleness_bps: 1_400,
                is_fluid_or_vapor: false,
            },
            Self::CastBronze => SubstanceProps {
                name_zh: "青铜礼器",
                flammability_bps: 0,
                conductivity_bps: 8_600,
                brittleness_bps: 2_200,
                is_fluid_or_vapor: false,
            },
            Self::CarvedStone => SubstanceProps {
                name_zh: "青石花岗",
                flammability_bps: 0,
                conductivity_bps: 500,
                brittleness_bps: 2_600,
                is_fluid_or_vapor: false,
            },
            Self::WovenSilk => SubstanceProps {
                name_zh: "苏绣锦缎",
                flammability_bps: 7_400,
                conductivity_bps: 400,
                brittleness_bps: 3_000,
                is_fluid_or_vapor: false,
            },
            Self::DriedThatch => SubstanceProps {
                name_zh: "干草薪柴",
                flammability_bps: 8_600,
                conductivity_bps: 300,
                brittleness_bps: 6_000,
                is_fluid_or_vapor: false,
            },
            Self::HerbalResin => SubstanceProps {
                name_zh: "百草丹膏",
                flammability_bps: 6_400,
                conductivity_bps: 1_800,
                brittleness_bps: 4_000,
                is_fluid_or_vapor: true,
            },
            Self::RipeOrchardFruit => SubstanceProps {
                name_zh: "鲜果琼浆",
                flammability_bps: 800,
                conductivity_bps: 4_500,
                brittleness_bps: 7_800,
                is_fluid_or_vapor: true,
            },
            Self::CrystallineJade => SubstanceProps {
                name_zh: "昆仑灵玉",
                flammability_bps: 0,
                conductivity_bps: 7_800,
                brittleness_bps: 8_400,
                is_fluid_or_vapor: false,
            },
            Self::CoalCharcoal => SubstanceProps {
                name_zh: "银丝灼炭",
                flammability_bps: 9_200,
                conductivity_bps: 3_800,
                brittleness_bps: 7_000,
                is_fluid_or_vapor: true,
            },
        }
    }
}

/// Curated livery/post-station ridable Northern Song Warhorse placement (`KeyR` to mount/dismount).
#[derive(Clone, Copy, Debug)]
pub struct HorseMountDef {
    pub id: u8,
    pub name_zh: &'static str,
    /// `0 = Bay 枣红`, `1 = Dapple White 照夜玉狮子`, `2 = Jet Black 乌骓`, `3 = Golden Dun 汗血宝马`.
    pub coat_style: u8,
    pub region: WorldRegionId,
    pub x_mm: i32,
    pub z_mm: i32,
    pub yaw_u16: u16,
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
    ImperialThrone,
    ScrollBookshelf,
    StoneStupaBrazier,
    SiegeBallista,
    AlchemyFurnace,
    BanquetTable,
    GuqinStand,
    BronzeBellStand,
    StoneGuardianLion,
    MarketParasol,
    StorytellerStage,
    FruitOrchardTree,
    AmphoraCluster,
    // M33: 10 brand-new sculpted interactive substance-bearing objects (`PropKind 38..48`)
    StoneWell,
    WaterCistern,
    OilPressVat,
    IncenseCenser,
    HerbDryingRack,
    SilkLoom,
    TeaKettleStove,
    HorseHitchingPost,
    JadeDisplayPedestal,
    FirewoodStack,
    // M115 / W1: 8 Northern Song living-world civic, sanitation, industry & entertainment fixtures (`PropKind 48..55`)
    TimberLatrineStall,
    BathSteamTub,
    WashBasinStand,
    WatermillStone,
    GranarySackStack,
    ClothBoltRack,
    TheaterBenchRow,
    NightsoilWaterYoke,
}

impl PropKind {
    pub const fn primary_substance(self) -> SubstanceKind {
        match self {
            Self::WineJar | Self::WineVat | Self::AmphoraCluster | Self::TeaKettleStove => {
                SubstanceKind::GlazedCeramic
            }
            Self::StoneLantern
            | Self::StoneStupaBrazier
            | Self::StoneGuardianLion
            | Self::StoneWell
            | Self::HorseHitchingPost
            | Self::JadeDisplayPedestal
            | Self::WatermillStone => SubstanceKind::CarvedStone,
            Self::BronzeBrazier
            | Self::AlchemyFurnace
            | Self::BronzeBellStand
            | Self::WaterCistern
            | Self::IncenseCenser
            | Self::WashBasinStand => SubstanceKind::CastBronze,
            Self::ForgeAnvil | Self::WeaponRack => SubstanceKind::WroughtIron,
            Self::PowderKeg => SubstanceKind::BlackPowder,
            Self::Haystack | Self::FirewoodStack | Self::GranarySackStack => {
                SubstanceKind::DriedThatch
            }
            Self::HangingLantern
            | Self::StreetLantern
            | Self::MarketParasol
            | Self::InkScreen
            | Self::ClothBoltRack => SubstanceKind::WovenSilk,
            Self::FruitOrchardTree => SubstanceKind::RipeOrchardFruit,
            _ => SubstanceKind::SeasonedTimber,
        }
    }

    pub const fn contained_substance(self) -> Option<SubstanceKind> {
        match self {
            Self::WineJar | Self::WineVat | Self::AmphoraCluster => {
                Some(SubstanceKind::FermentedLiquor)
            }
            Self::OilPressVat => Some(SubstanceKind::LampOil),
            Self::WaterCistern
            | Self::StoneWell
            | Self::BathSteamTub
            | Self::WashBasinStand
            | Self::NightsoilWaterYoke => Some(SubstanceKind::PureWater),
            Self::PowderKeg => Some(SubstanceKind::BlackPowder),
            Self::IncenseCenser | Self::HerbDryingRack | Self::ApothecaryCabinet => {
                Some(SubstanceKind::HerbalResin)
            }
            Self::TeaKettleStove | Self::BronzeBrazier | Self::AlchemyFurnace => {
                Some(SubstanceKind::CoalCharcoal)
            }
            Self::JadeDisplayPedestal => Some(SubstanceKind::CrystallineJade),
            Self::SilkLoom | Self::CargoBale | Self::ClothBoltRack => {
                Some(SubstanceKind::WovenSilk)
            }
            Self::FirewoodStack | Self::Haystack | Self::GranarySackStack => {
                Some(SubstanceKind::DriedThatch)
            }
            Self::FruitOrchardTree => Some(SubstanceKind::RipeOrchardFruit),
            _ => None,
        }
    }

    pub const fn material(self) -> PropMaterial {
        match self {
            Self::WineJar | Self::WineVat | Self::TeaKettleStove => PropMaterial::Ceramic,
            Self::TeaTable
            | Self::WoodBench
            | Self::ServingCounter
            | Self::StallTable
            | Self::WarDrum
            | Self::ApothecaryCabinet
            | Self::MerchantCart
            | Self::InnBed
            | Self::ImperialThrone
            | Self::ScrollBookshelf
            | Self::BanquetTable
            | Self::GuqinStand
            | Self::StorytellerStage
            | Self::SilkLoom
            | Self::HerbDryingRack
            | Self::TimberLatrineStall
            | Self::BathSteamTub
            | Self::ClothBoltRack
            | Self::TheaterBenchRow => PropMaterial::LacquerWood,
            Self::InkScreen | Self::MarketParasol => PropMaterial::PaperScreen,
            Self::BambooClump | Self::TrainingDummy | Self::FruitOrchardTree => {
                PropMaterial::Bamboo
            }
            Self::BronzeBrazier
            | Self::StoneLantern
            | Self::ForgeAnvil
            | Self::StoneStupaBrazier
            | Self::AlchemyFurnace
            | Self::BronzeBellStand
            | Self::StoneGuardianLion
            | Self::StoneWell
            | Self::WaterCistern
            | Self::IncenseCenser
            | Self::HorseHitchingPost
            | Self::JadeDisplayPedestal
            | Self::WashBasinStand
            | Self::WatermillStone => PropMaterial::IronBrazier,
            Self::HangingLantern | Self::StreetLantern => PropMaterial::SilkLantern,
            Self::TimberCrate
            | Self::ArcheryTarget
            | Self::Haystack
            | Self::CargoBale
            | Self::PowderKeg
            | Self::SiegeBallista
            | Self::AmphoraCluster
            | Self::OilPressVat
            | Self::FirewoodStack
            | Self::GranarySackStack
            | Self::NightsoilWaterYoke => PropMaterial::TimberCrate,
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
            Self::WineVat
            | Self::WeaponRack
            | Self::BronzeBrazier
            | Self::MerchantCart
            | Self::GuqinStand => 64,
            Self::WarDrum => 78,
            Self::ScrollBookshelf | Self::BanquetTable => 88,
            Self::ApothecaryCabinet | Self::StoneLantern | Self::InnBed => 95,
            Self::ServingCounter => 110,
            Self::StoneStupaBrazier => 124,
            Self::SiegeBallista => 140,
            Self::AlchemyFurnace => 150,
            Self::ForgeAnvil | Self::BronzeBellStand | Self::StorytellerStage => 165,
            Self::ImperialThrone | Self::StoneGuardianLion => 190,
            Self::MarketParasol => 48,
            Self::FruitOrchardTree => 140,
            Self::AmphoraCluster => 62,
            Self::OilPressVat | Self::FirewoodStack => 38,
            Self::HerbDryingRack | Self::TeaKettleStove => 42,
            Self::WaterCistern | Self::JadeDisplayPedestal => 48,
            Self::SilkLoom | Self::IncenseCenser => 66,
            Self::HorseHitchingPost => 120,
            Self::StoneWell | Self::WatermillStone => 185,
            Self::TimberLatrineStall => 65,
            Self::BathSteamTub => 85,
            Self::WashBasinStand => 46,
            Self::GranarySackStack => 52,
            Self::ClothBoltRack => 56,
            Self::TheaterBenchRow => 50,
            Self::NightsoilWaterYoke => 42,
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
            Self::ImperialThrone => 1_100,
            Self::ScrollBookshelf => 760,
            Self::StoneStupaBrazier => 560,
            Self::SiegeBallista => 1_020,
            Self::AlchemyFurnace => 640,
            Self::BanquetTable => 900,
            Self::GuqinStand => 680,
            Self::BronzeBellStand => 860,
            Self::StoneGuardianLion => 780,
            Self::MarketParasol => 340,
            Self::StorytellerStage => 1_750,
            Self::FruitOrchardTree => 520,
            Self::AmphoraCluster => 660,
            Self::StoneWell => 980,
            Self::WaterCistern => 680,
            Self::OilPressVat => 680,
            Self::IncenseCenser => 520,
            Self::HerbDryingRack => 740,
            Self::SilkLoom => 840,
            Self::TeaKettleStove => 540,
            Self::HorseHitchingPost => 580,
            Self::JadeDisplayPedestal => 560,
            Self::FirewoodStack => 680,
            Self::TimberLatrineStall => 680,
            Self::BathSteamTub => 880,
            Self::WashBasinStand => 460,
            Self::WatermillStone => 960,
            Self::GranarySackStack => 620,
            Self::ClothBoltRack => 640,
            Self::TheaterBenchRow => 620,
            Self::NightsoilWaterYoke => 480,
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
            | Self::MerchantCart
            | Self::BanquetTable => 460,
            Self::DoorLeaf
            | Self::ApothecaryCabinet
            | Self::InnBed
            | Self::ScrollBookshelf
            | Self::GuqinStand => 600,
            Self::BronzeBrazier
            | Self::ServingCounter
            | Self::ForgeAnvil
            | Self::StoneStupaBrazier
            | Self::AlchemyFurnace => 560,
            Self::WeaponRack
            | Self::WarDrum
            | Self::SiegeBallista
            | Self::BronzeBellStand
            | Self::ImperialThrone => 1_050,
            Self::StoneLantern | Self::MarketParasol | Self::AmphoraCluster => 400,
            Self::StoneGuardianLion | Self::StorytellerStage => 880,
            Self::FruitOrchardTree => 240,
            Self::OilPressVat | Self::FirewoodStack | Self::WaterCistern => 220,
            Self::HerbDryingRack | Self::TeaKettleStove | Self::SilkLoom => 380,
            Self::IncenseCenser | Self::HorseHitchingPost | Self::StoneWell => 460,
            Self::JadeDisplayPedestal => 760,
            Self::TimberLatrineStall => 350,
            Self::BathSteamTub => 420,
            Self::WashBasinStand => 240,
            Self::WatermillStone => 680,
            Self::GranarySackStack => 260,
            Self::ClothBoltRack => 360,
            Self::TheaterBenchRow => 280,
            Self::NightsoilWaterYoke => 200,
        }
    }

    pub const fn is_solid(self) -> bool {
        !matches!(self, Self::HangingLantern | Self::DoorLeaf)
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
    HuYangPoplar,
    CliffCypress,
    PeachBlossom,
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

/// W25-1: Single-source solid static obstacle AABB for world-rendered hero props, Hongqiao
/// bridge deck lamp posts, and unconditional Qinghe tavern architectural fixtures (hearth & vault).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StaticWorldObstacle {
    pub min_x: i32,
    pub max_x: i32,
    pub min_z: i32,
    pub max_z: i32,
    pub base_y_mm: i32,
    pub top_y_mm: i32,
    pub label: &'static str,
}

impl StaticWorldObstacle {
    #[inline]
    pub const fn box_at(
        cx: i32,
        cz: i32,
        hw: i32,
        hd: i32,
        base_y_mm: i32,
        top_y_mm: i32,
        label: &'static str,
    ) -> Self {
        Self {
            min_x: cx - hw,
            max_x: cx + hw,
            min_z: cz - hd,
            max_z: cz + hd,
            base_y_mm,
            top_y_mm,
            label,
        }
    }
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
    /// Region 8: `祁连大漠 · 沧浪雪峰` — real-geomorphology hydraulic-eroded alpine peak, meandering canyon river,
    /// red-sandstone yardangs, asymmetric Aeolian dunes, and groundwater crescent desert oasis (`月牙泉`).
    QilianWilds = 7,
    /// Region 9: `姑苏桃花坞 · 醉仙楼坊` — Epic Fab-inspired 3-tiered Jiangnan grand pavilion plaza,
    /// stone guardian lions, catenary paper-lantern strings, fruit orchard, storyteller stage & busy canal market.
    SuzhouPeachTerrace = 8,
    /// Region 10: `华山 · 苍龙岭` — Mesozoic granite monoliths, `千尺幢` iron-chain stairs,
    /// knife-edge `苍龙岭` ridge, `回心亭` rest shrine & `华山派剑宗` summit compound (`0 -> 32 m`).
    HuashanPrecipice = 9,
    /// Region 11: `峨眉山 · 金顶` — lush Sichuan vertical forest ascent, `洗象池` mountain spring,
    /// `舍身崖` overlooking volumetric Golden Sea of Clouds & `佛光`, crowned by `峨眉派华藏金顶` (`0 -> 36 m`).
    EmeiCloudSummit = 10,
    /// Region 12: `泉州刺桐港 · 市舶司` — Northern Song Maritime Silk Road seaport (`福建路`),
    /// twin granite Kaiyuan harbor pagodas, Minnan swallowtail Customs Hall, timber cargo jetties & 3 *Fuchuan* ocean junks.
    QuanzhouPort = 11,
    /// Region 13: `嵩山少林 · 达摩石窟` — Northern Song Chan Buddhist martial mountain (`京西北路`),
    /// UNESCO Pagoda Forest (`少林塔林`), *Meihuazhuang* balance stakes, double-eave `大雄宝殿`, & `34 m` `达摩面壁石窟`.
    SongshanShaolin = 12,
    /// Region 14 (M69 Wave 1): `临安西湖 · 苏堤烟柳` (`两浙路`, `+1,850 m, +2,200 m`) — Su Causeway stone dike,
    /// Leifeng Pagoda (`雷峰夕照`), `三潭印月`, painted `西湖画舫` pleasure barges & Longjing tea hills.
    LinanWestLake = 13,
    /// Region 15 (M69 Wave 1): `成都锦官 · 望江竹市` (`成都府路`, `-3,200 m, +1,650 m`) — Northern Song `益州交子务`
    /// paper-money exchange, Jinjiang Shu-brocade drying piers & Wangjiang bamboo grove teahouses.
    ChengduBrocade = 14,
    /// Region 16 (M69 Wave 1): `河西敦煌 · 鸣沙石窟` (`秦凤路`, `-4,800 m, -2,100 m`) — Mogao `莫高窟` red-sandstone
    /// tiered cliff sanctuary, Silk Road *caravanserai* oasis well & Bactrian camel caravans.
    DunhuangMogao = 15,
    /// Region 17 (M70 Wave 2): `洛阳龙门 · 伊水石窟` (`京西北路`, `-1,450 m, -1,600 m`) — Longmen Vairocana
    /// limestone cliff grottoes along Yi River & Northern Song Royal Peony Garden pavilion (`国色天香`).
    LuoyangLongmen = 16,
    /// Region 18 (M70 Wave 2): `扬州二十四桥 · 漕运盐坊` (`淮南东路`, `+2,100 m, +650 m`) — White-marble
    /// Twenty-Four Moon Bridge, Northern Song Grand Canal pound-lock sluice (`真州复闸`) & Lianghuai Salt Guild.
    YangzhouCanal = 17,
    /// Region 19 (M70 Wave 2): `燕云雄关 · 居庸烽燧` (`河北路`, `-650 m, -3,900 m`) — Monumental granite
    /// mountain-pass fortress arch (`居庸雄关`), frontier smoke beacon tower (`烽燧台`) & border horse bazaar.
    YanyunPass = 18,
    /// Region 20 (M71 Wave 3 Capstone): `广州番坊 · 南海波斯市` (`广南东路`, `+1,600 m, +4,600 m`) —
    /// Huaisheng Guangta cylindrical lighthouse minaret (`怀圣光塔`), Fanfang colonnaded spice bazaar,
    /// Pearl River deepwater harbor & buoyant Indian Ocean lateen-sail Arab *dhow* ships.
    GuangzhouFanfang = 19,
    /// Region 21 (M71 Wave 3 Capstone): `东岳泰山 · 十八盘南天门` (`京东东路`, `+3,400 m, -1,500 m`) —
    /// Eighteen Bends ascending granite steps, monumental Southern Gate of Heaven (`南天门`),
    /// Imperial Song Emperor Zhenzong *Fengshan* Altar (`玉皇顶封禅石碑`) & ancient Taishan cliff pines.
    TaishanAscent = 20,
    /// Region 22 (M91 Wave 4 Frontier): `南岳衡山 · 岳麓书院` (`荆湖南路`, `-400 m, +3,500 m`) —
    /// Song Imperial Yuelu Academy ceremonial bluestone arch (`岳麓书院`), Hexi Lecture Terrace,
    /// Zhurong Peak fire-shrine lantern promenade & autumn maple mountain valley.
    HengshanYuelu = 21,
    /// Region 23 (M91 Wave 4 Frontier): `剑门雄关 · 蜀道天梯` (`利州路`, `-3,600 m, -200 m`) —
    /// Sheer twin-cliff Shu-road mountain fortress pass (`剑门天下险`), cliffside timber gallery
    /// plank-road (`金牛栈道`) & iron-banded wolf-smoke cliff-beacon watchtower.
    JianmenPass = 22,
    /// Region 24 (M91 Wave 4 Frontier): `白帝孤城 · 瞿塘夔门` (`夔州路`, `-1,850 m, +2,650 m`) —
    /// Yangtze Three Gorges river-promontory fortress (`白帝城`), twin Qutang Gorge stone portals
    /// (`夔门`), cast-iron river-blockade chain capstan (`锁江铁柱`) & buoyant Shu gorge river barges.
    BaidiThreeGorges = 23,
    /// Region 25 (M94 Wave 5A City): `景德镇御窑 · 青白瓷坊` (`江南东路`, `+3,600 m, +2,400 m`) —
    /// Northern Song Imperial Porcelain Capital, vaulted brick dragon-kiln (`龙窑`), Qingbai glaze
    /// sagger drying racks & Chang River porcelain wharf.
    JingdezhenKiln = 24,
    /// Region 26 (M94 Wave 5A City): `武昌黄鹤楼 · 江汉诗渡` (`荆湖北路`, `-400 m, +1,750 m`) —
    /// Yellow Crane Yangtze Bluff Pavilion, patinated Chu bronze bell tower, river overlook terrace
    /// & nine-province Jingchu grain ferry dock.
    WuchangYellowCrane = 25,
    /// Region 27 (M94 Wave 5A City): `庐山白鹿洞 · 书院溪桥` (`江南西路`, `+3,400 m, +4,200 m`) —
    /// White Deer Grotto Mountain Academy, Lushan granite memorial archway, pine-framed scholar halls
    /// & mountain spring bridge.
    LushanWhiteDeer = 26,
    /// Region 28 (M96 Wave 5B Final Graduation): `汴河运河大闸 · 漕运水关` (`京东西路`, `+1,450 m, -1,600 m`) —
    /// Northern Song Bianhe Grand Canal double pound-lock sluice, heavy timber winch gate,
    /// stone quay bollards & imperial grain barges.
    BianheCanalLock = 27,
    /// Region 29 (M96 Wave 5B Final Graduation): `沧州御河盐仓 · 铁狮官署` (`河北东路`, `+1,550 m, -3,750 m`) —
    /// Cangzhou Imperial River maritime salt granary watchtower, salt-tax customs plaza,
    /// sea-salt drying yards & canal timber wharf.
    CangzhouSaltGranary = 28,
    /// Region 30 (M96 Wave 5B Final Graduation): `庐州茶马驿城 · 徽商官道` (`淮南西路`, `+4,100 m, +500 m`) —
    /// Luzhou Tea-Horse Imperial Relay Arch, Jianghuai brick-tea trading market,
    /// courier stables & pine-framed Huainan courtyard halls.
    LuzhouTeaPost = 29,
    /// Region 31 (M96 Wave 5B Final Graduation): `自贡卓筒盐井 · 蜀南竹涧` (`梓州路`, `-3,400 m, +3,600 m`) —
    /// Northern Song *Zhuotong* deep-drilled bamboo salt-well derrick (earliest deep-bore engineering),
    /// brine evaporation pans & Shu bamboo-grove terraced salt village.
    ZigongSaltWell = 30,
}

impl WorldRegionId {
    pub const ALL: [Self; 31] = [
        Self::QingheTown,
        Self::HerbValley,
        Self::SouthFishery,
        Self::NorthernFrontier,
        Self::WudangPeak,
        Self::BianjingMetro,
        Self::WindcliffCitadel,
        Self::QilianWilds,
        Self::SuzhouPeachTerrace,
        Self::HuashanPrecipice,
        Self::EmeiCloudSummit,
        Self::QuanzhouPort,
        Self::SongshanShaolin,
        Self::LinanWestLake,
        Self::ChengduBrocade,
        Self::DunhuangMogao,
        Self::LuoyangLongmen,
        Self::YangzhouCanal,
        Self::YanyunPass,
        Self::GuangzhouFanfang,
        Self::TaishanAscent,
        Self::HengshanYuelu,
        Self::JianmenPass,
        Self::BaidiThreeGorges,
        Self::JingdezhenKiln,
        Self::WuchangYellowCrane,
        Self::LushanWhiteDeer,
        Self::BianheCanalLock,
        Self::CangzhouSaltGranary,
        Self::LuzhouTeaPost,
        Self::ZigongSaltWell,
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
            7 => Self::QilianWilds,
            8 => Self::SuzhouPeachTerrace,
            9 => Self::HuashanPrecipice,
            10 => Self::EmeiCloudSummit,
            11 => Self::QuanzhouPort,
            12 => Self::SongshanShaolin,
            13 => Self::LinanWestLake,
            14 => Self::ChengduBrocade,
            15 => Self::DunhuangMogao,
            16 => Self::LuoyangLongmen,
            17 => Self::YangzhouCanal,
            18 => Self::YanyunPass,
            19 => Self::GuangzhouFanfang,
            20 => Self::TaishanAscent,
            21 => Self::HengshanYuelu,
            22 => Self::JianmenPass,
            23 => Self::BaidiThreeGorges,
            24 => Self::JingdezhenKiln,
            25 => Self::WuchangYellowCrane,
            26 => Self::LushanWhiteDeer,
            27 => Self::BianheCanalLock,
            28 => Self::CangzhouSaltGranary,
            29 => Self::LuzhouTeaPost,
            30 => Self::ZigongSaltWell,
            _ => Self::QingheTown,
        }
    }

    #[inline]
    pub const fn next(self) -> Self {
        Self::from_u8(((self as u8) + 1) % 31)
    }

    /// Returns `true` for the 18 outer `24 km × 24 km` continent expansion macro-regions (`R14–R31`)
    /// managed by M71's dynamic GPU residency streamer (`<= 3` active macro-regions in VRAM).
    #[inline]
    pub const fn is_continent_macro(self) -> bool {
        matches!(
            self,
            Self::LinanWestLake
                | Self::ChengduBrocade
                | Self::DunhuangMogao
                | Self::LuoyangLongmen
                | Self::YangzhouCanal
                | Self::YanyunPass
                | Self::GuangzhouFanfang
                | Self::TaishanAscent
                | Self::HengshanYuelu
                | Self::JianmenPass
                | Self::BaidiThreeGorges
                | Self::JingdezhenKiln
                | Self::WuchangYellowCrane
                | Self::LushanWhiteDeer
                | Self::BianheCanalLock
                | Self::CangzhouSaltGranary
                | Self::LuzhouTeaPost
                | Self::ZigongSaltWell
        )
    }

    #[inline]
    pub const fn name_en(self) -> &'static str {
        match self {
            Self::QingheTown => "Qinghe Town",
            Self::HerbValley => "Herb Valley",
            Self::SouthFishery => "South Fishery",
            Self::NorthernFrontier => "Northern Frontier",
            Self::WudangPeak => "Mount Wudang",
            Self::BianjingMetro => "Bianjing Capital",
            Self::WindcliffCitadel => "Windcliff Citadel",
            Self::QilianWilds => "Qilian Desert",
            Self::SuzhouPeachTerrace => "Suzhou Terrace",
            Self::HuashanPrecipice => "Mount Hua",
            Self::EmeiCloudSummit => "Mount Emei",
            Self::QuanzhouPort => "Quanzhou Port",
            Self::SongshanShaolin => "Shaolin Temple",
            Self::LinanWestLake => "Lin'an West Lake",
            Self::ChengduBrocade => "Chengdu Brocade",
            Self::DunhuangMogao => "Dunhuang Mogao",
            Self::LuoyangLongmen => "Luoyang Longmen",
            Self::YangzhouCanal => "Yangzhou Canal",
            Self::YanyunPass => "Yanyun Pass",
            Self::GuangzhouFanfang => "Guangzhou Fanfang",
            Self::TaishanAscent => "Mount Tai",
            Self::HengshanYuelu => "Yuelu Academy",
            Self::JianmenPass => "Jianmen Pass",
            Self::BaidiThreeGorges => "Baidi Three Gorges",
            Self::JingdezhenKiln => "Jingdezhen Kilns",
            Self::WuchangYellowCrane => "Yellow Crane Tower",
            Self::LushanWhiteDeer => "Lushan White Deer",
            Self::BianheCanalLock => "Bianhe Canal Lock",
            Self::CangzhouSaltGranary => "Cangzhou Salt Granary",
            Self::LuzhouTeaPost => "Luzhou Tea Post",
            Self::ZigongSaltWell => "Zigong Salt Well",
        }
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
            Self::QilianWilds => "祁连大漠",
            Self::SuzhouPeachTerrace => "姑苏桃花坞",
            Self::HuashanPrecipice => "西岳华山",
            Self::EmeiCloudSummit => "峨眉金顶",
            Self::QuanzhouPort => "泉州刺桐港",
            Self::SongshanShaolin => "嵩山少林",
            Self::LinanWestLake => "临安西湖",
            Self::ChengduBrocade => "成都锦官",
            Self::DunhuangMogao => "河西敦煌",
            Self::LuoyangLongmen => "洛阳龙门",
            Self::YangzhouCanal => "扬州运河",
            Self::YanyunPass => "燕云雄关",
            Self::GuangzhouFanfang => "广州番坊",
            Self::TaishanAscent => "东岳泰山",
            Self::HengshanYuelu => "南岳岳麓",
            Self::JianmenPass => "剑门雄关",
            Self::BaidiThreeGorges => "白帝夔门",
            Self::JingdezhenKiln => "景德御窑",
            Self::WuchangYellowCrane => "武昌黄鹤楼",
            Self::LushanWhiteDeer => "庐山白鹿洞",
            Self::BianheCanalLock => "汴河运河大闸",
            Self::CangzhouSaltGranary => "沧州御河盐仓",
            Self::LuzhouTeaPost => "庐州茶马驿城",
            Self::ZigongSaltWell => "自贡卓筒盐井",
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
            Self::QilianWilds => "秦凤西域 · 沧浪雪峰",
            Self::SuzhouPeachTerrace => "两浙路 · 醉仙楼坊",
            Self::HuashanPrecipice => "永兴军路 · 苍龙剑脊",
            Self::EmeiCloudSummit => "成都府路 · 华藏云海",
            Self::QuanzhouPort => "福建路 · 市舶海丝",
            Self::SongshanShaolin => "京西北路 · 塔林禅武",
            Self::LinanWestLake => "两浙路 · 苏堤烟柳",
            Self::ChengduBrocade => "成都府路 · 交子蜀锦",
            Self::DunhuangMogao => "秦凤河西 · 鸣沙石窟",
            Self::LuoyangLongmen => "京西北路 · 伊水牡丹",
            Self::YangzhouCanal => "淮南东路 · 漕运盐坊",
            Self::YanyunPass => "河北北境 · 居庸烽燧",
            Self::GuangzhouFanfang => "广南东路 · 南海波斯市",
            Self::TaishanAscent => "京东东路 · 十八盘南天门",
            Self::HengshanYuelu => "荆湖南路 · 岳麓衡山",
            Self::JianmenPass => "利州路 · 剑门蜀道",
            Self::BaidiThreeGorges => "夔州路 · 瞿塘白帝",
            Self::JingdezhenKiln => "江南东路 · 景德镇御窑",
            Self::WuchangYellowCrane => "荆湖北路 · 武昌黄鹤楼",
            Self::LushanWhiteDeer => "江南西路 · 庐山白鹿洞",
            Self::BianheCanalLock => "京东西路 · 汴河运河大闸",
            Self::CangzhouSaltGranary => "河北东路 · 沧州御河盐仓",
            Self::LuzhouTeaPost => "淮南西路 · 庐州茶马驿城",
            Self::ZigongSaltWell => "梓州路 · 自贡卓筒盐井",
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
            Self::QilianWilds => [1.04, 0.99, 0.93],
            Self::SuzhouPeachTerrace => [1.03, 0.99, 0.96],
            Self::HuashanPrecipice => [0.95, 0.99, 1.07],
            Self::EmeiCloudSummit => [1.07, 1.01, 0.93],
            Self::QuanzhouPort => [1.04, 1.01, 0.96],
            Self::SongshanShaolin => [1.06, 1.00, 0.91],
            Self::LinanWestLake => [0.97, 1.03, 1.01],
            Self::ChengduBrocade => [1.01, 1.02, 0.96],
            Self::DunhuangMogao => [1.08, 0.98, 0.88],
            Self::LuoyangLongmen => [1.04, 1.00, 0.94],
            Self::YangzhouCanal => [0.97, 1.02, 1.02],
            Self::YanyunPass => [0.94, 0.98, 1.06],
            Self::GuangzhouFanfang => [1.04, 1.01, 0.95],
            Self::TaishanAscent => [1.03, 0.99, 0.94],
            Self::HengshanYuelu => [1.04, 0.98, 0.93],
            Self::JianmenPass => [0.95, 0.99, 1.04],
            Self::BaidiThreeGorges => [0.96, 1.02, 1.04],
            Self::JingdezhenKiln => [1.02, 1.01, 0.98],
            Self::WuchangYellowCrane => [1.04, 1.00, 0.93],
            Self::LushanWhiteDeer => [0.95, 1.02, 1.01],
            Self::BianheCanalLock => [1.01, 1.00, 0.96],
            Self::CangzhouSaltGranary => [0.97, 1.00, 1.03],
            Self::LuzhouTeaPost => [1.02, 1.01, 0.95],
            Self::ZigongSaltWell => [0.98, 1.02, 0.99],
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

/// M30 Counterweight stone floor pressure plate (`踏石机关`) unlocking linked fortress shortcuts.
#[derive(Clone, Copy, Debug)]
pub struct PressurePlateDef {
    pub id: u8,
    pub building_id: Option<BuildingId>,
    pub floor_level: u8,
    pub label_zh: &'static str,
    pub x_mm: i32,
    pub z_mm: i32,
    pub y_mm: i32,
    pub target_gate_id: u8,
}

/// M30 Cyclical Song fortress defense wall turret (`连弩火机`) firing telegraphed bolts until disabled by a winch lever.
#[derive(Clone, Copy, Debug)]
pub struct WallTurretDef {
    pub id: u8,
    pub label_zh: &'static str,
    pub x_mm: i32,
    pub z_mm: i32,
    pub y_mm: i32,
    pub dir_x: i8,
    pub dir_z: i8,
    pub range_mm: i32,
    pub period_ticks: u16,
    pub disable_lever_id: u8,
}

/// M30 Interactive frontier signal beacon (`烽火狼烟台`) or resonant warning bell (`镇关古钟`).
#[derive(Clone, Copy, Debug)]
pub struct SignalBeaconDef {
    pub id: u8,
    pub label_zh: &'static str,
    pub x_mm: i32,
    pub z_mm: i32,
    pub y_mm: i32,
    pub is_bell: bool,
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

/// Overhead catenary rope strung with warm glowing Song paper lanterns (`彩灯长索`).
#[derive(Clone, Copy, Debug)]
pub struct CatenaryLanternDef {
    pub x0_mm: i32,
    pub y0_mm: i32,
    pub z0_mm: i32,
    pub x1_mm: i32,
    pub y1_mm: i32,
    pub z1_mm: i32,
    pub sag_mm: i32,
    pub lantern_count: u8,
}

/// M36: Rustic Northern Song rural farmhouse & sericulture cottage (`杏花村农舍`).
#[derive(Clone, Copy, Debug)]
pub struct RuralFarmhouseDef {
    pub name_zh: &'static str,
    pub x_mm: i32,
    pub z_mm: i32,
    pub width_mm: i32,
    pub depth_mm: i32,
    pub yaw_u16: u16,
    pub has_millstone: bool,
    pub has_mulberry_rack: bool,
}

/// M36: Open-air Northern Song wayside post-road tea-shed & traveler pavilion (`十里长亭 · 官道茶棚`).
#[derive(Clone, Copy, Debug)]
pub struct TeaShedDef {
    pub name_zh: &'static str,
    pub x_mm: i32,
    pub z_mm: i32,
    pub width_mm: i32,
    pub depth_mm: i32,
    pub banner_zh: &'static str,
}

/// M36: Carved Song Dynasty imperial post-road milestone stele & wooden fork signpost (`官道里碑`).
#[derive(Clone, Copy, Debug)]
pub struct MilestoneSteleDef {
    pub label_zh: &'static str,
    pub x_mm: i32,
    pub z_mm: i32,
    pub yaw_u16: u16,
}

/// M36: Scenic natural woodland creek spanned by a carved Song stone arch highway bridge (`翠溪石桥`).
#[derive(Clone, Copy, Debug)]
pub struct WoodlandCreekDef {
    pub name_zh: &'static str,
    pub min_x: i32,
    pub max_x: i32,
    pub min_z: i32,
    pub max_z: i32,
    pub bridge_min_x: i32,
    pub bridge_max_x: i32,
}

/// T3: Exact carved stone-arch post-road bridge deck height (`0.14 + 0.15 = 0.29 m`) matching `open_road_render.rs`.
pub const CREEK_BRIDGE_DECK_Y_MM: i32 = 290;
/// T3: Half-extension of the flat stone bridge deck beyond the creek channel (`3.4 m / 2 = 1.7 m`).
pub const CREEK_BRIDGE_DECK_PAD_Z_MM: i32 = 1_700;
/// T3: Smooth north/south stone approach ramp length (`1.2 m`) leading onto `翠溪石桥`.
pub const CREEK_BRIDGE_RAMP_Z_MM: i32 = 1_200;

/// Pre-compiled solid wall AABB inside an M102 outer macro-city cutaway interior (`T1`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct MacroInteriorWallBox {
    min_x: i32,
    max_x: i32,
    min_z: i32,
    max_z: i32,
    floor_y_mm: i32,
    top_y_mm: i32,
}

/// Pre-compiled solid prop AABB inside an M102 outer macro-city cutaway interior (`T1`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct MacroInteriorPropBox {
    min_x: i32,
    max_x: i32,
    min_z: i32,
    max_z: i32,
    floor_y_mm: i32,
}

/// Pre-compiled collision & elevation lookup record for one M102 outer macro-city cutaway flagship.
#[derive(Clone, Debug)]
struct MacroInteriorCollisionEntry {
    interior_idx: usize,
    region: WorldRegionId,
    pad_min_x: i32,
    pad_max_x: i32,
    pad_min_z: i32,
    pad_max_z: i32,
    walls: Vec<MacroInteriorWallBox>,
    props: Vec<MacroInteriorPropBox>,
}

/// Subtracts doorway intervals `[cut_lo, cut_hi]` from `[span_min, span_max]`, matching
/// `jianghu_client::macro_interior_render::segment_wall_around_openings` identically.
fn segment_macro_wall_around_openings(
    span_min_mm: i32,
    span_max_mm: i32,
    openings: &[(i32, i32)],
) -> Vec<(i32, i32)> {
    let mut cuts: Vec<(i32, i32)> = openings
        .iter()
        .filter_map(|&(a, b)| {
            let lo = a.max(span_min_mm);
            let hi = b.min(span_max_mm);
            (hi > lo).then_some((lo, hi))
        })
        .collect();
    cuts.sort_unstable_by_key(|&(lo, _)| lo);
    let mut merged: Vec<(i32, i32)> = Vec::with_capacity(cuts.len());
    for (lo, hi) in cuts {
        if let Some(last) = merged.last_mut()
            && lo <= last.1
        {
            last.1 = last.1.max(hi);
            continue;
        }
        merged.push((lo, hi));
    }
    let mut segs = Vec::with_capacity(merged.len() + 1);
    let mut cursor = span_min_mm;
    for (lo, hi) in merged {
        if lo - cursor >= 180 {
            segs.push((cursor, lo));
        }
        cursor = cursor.max(hi);
    }
    if span_max_mm - cursor >= 180 {
        segs.push((cursor, span_max_mm));
    }
    segs
}

#[derive(Clone, Debug)]
pub struct SettlementScene {
    /// Root world seed (`rng.root_seed()`), driving deterministic `24 km × 24 km` continent ground
    /// elevation, river-gorge bridges, and chunk structure collision (`B7`).
    pub seed: u64,
    pub buildings: Vec<BuildingDef>,
    pub rooms: Vec<RoomDef>,
    pub upper_rooms: Vec<UpperRoomDef>,
    pub stairs: Vec<StairDef>,
    pub wayposts: Vec<WaypostDef>,
    pub resource_nodes: Vec<ResourceNodeDef>,
    pub maze_levers: Vec<MazeLeverDef>,
    pub maze_gates: Vec<MazeGateDef>,
    pub pressure_plates: Vec<PressurePlateDef>,
    pub wall_turrets: Vec<WallTurretDef>,
    pub signal_beacons: Vec<SignalBeaconDef>,
    pub clue_nodes: Vec<ClueNodeDef>,
    pub terrain_platforms: Vec<TerrainPlatformDef>,
    pub terrain_ramps: Vec<TerrainRampDef>,
    pub breakable_windows: Vec<BreakableWindowDef>,
    pub waterfalls: Vec<WaterfallDef>,
    pub floors: Vec<FloorZone>,
    pub walls: Vec<WallDef>,
    pub columns: Vec<ColumnDef>,
    pub stalls: Vec<StallDef>,
    pub(crate) market: crate::qinghe::StreetGeometry,
    pub trees: Vec<TreeDef>,
    pub ground_cover: Vec<GroundCoverDef>,
    pub mounds: Vec<TerrainMoundDef>,
    pub crops: Vec<CropPatchDef>,
    pub bridges: Vec<BridgeDef>,
    pub piers: Vec<PierDef>,
    pub boats: Vec<BoatDef>,
    pub curbs: Vec<CurbStripDef>,
    pub promenade_lamps: Vec<PromenadeLampDef>,
    /// W25-1: Single-source static hero props, Hongqiao deck lamp posts, and unconditional tavern hearth/vault.
    pub static_obstacles: Vec<StaticWorldObstacle>,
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
    /// M32: Overhead catenary rope spans hung with warm glowing paper lanterns (Fab Megapack inspired).
    pub catenary_lanterns: Vec<CatenaryLanternDef>,
    /// M33: Curated livery & post-station Northern Song Warhorses (`KeyR` to mount/dismount).
    pub horse_mounts: Vec<HorseMountDef>,
    /// M36: Open-world rural Song village cottages, wayside tea-sheds, milestone steles & woodland creeks.
    pub rural_farmhouses: Vec<RuralFarmhouseDef>,
    pub tea_sheds: Vec<TeaShedDef>,
    pub milestone_steles: Vec<MilestoneSteleDef>,
    pub woodland_creeks: Vec<WoodlandCreekDef>,
    pub canal_min_z: i32,
    pub canal_max_z: i32,
    pub arena_half_extent_mm: i32,
    /// M38: Outer playable `24 km × 24 km` Song continent half-extent (`±11,800 m`) beyond the Hero Hub.
    pub continent_half_extent_mm: i32,
    /// M24: Real-geomorphology continuous sculpted heightfield & biome ecology for Region 8 (`祁连大漠 · 沧浪雪峰`).
    pub geo_field: GeoTerrainField,
    /// M102 / T1: Walkable cutaway flagship interiors compiled across all 18 outer macro cities (`R14–R31`).
    pub macro_interiors: Vec<crate::MacroCityInterior>,
    macro_interior_collisions: Vec<MacroInteriorCollisionEntry>,
    /// M115 / W2: Exterior Northern Song civic annexes (`净房井台`, `官仓货栈`, `茶歇戏坪`) across all 18 outer cities.
    pub macro_civic_annexes: Vec<crate::MacroCivicAnnex>,
    /// M115 / W1+W2: Unified single-source-of-truth civic venue registry across Qinghe Hub + all 18 outer cities.
    pub civic_venues: Vec<crate::CivicVenueAnchor>,
    /// M114 / B4: Stone-arch highway bridges spanning incised continent rivers along 18-city spurs.
    pub continent_bridges: Vec<crate::ContinentBridgeSpan>,
}

impl SettlementScene {
    /// Extent shared by water exclusion and the street atlas.
    pub const CANAL_HALF_LENGTH_MM: i32 = 248_000;

    pub fn build_qinghe(rng: &mut RngService) -> Self {
        let root_seed = rng.root_seed();
        let mut s = Self {
            seed: root_seed,
            buildings: Vec::new(),
            rooms: Vec::new(),
            upper_rooms: Vec::new(),
            stairs: Vec::new(),
            wayposts: Vec::new(),
            resource_nodes: Vec::new(),
            maze_levers: Vec::new(),
            maze_gates: Vec::new(),
            pressure_plates: Vec::new(),
            wall_turrets: Vec::new(),
            signal_beacons: Vec::new(),
            clue_nodes: Vec::new(),
            terrain_platforms: Vec::new(),
            terrain_ramps: Vec::new(),
            breakable_windows: Vec::new(),
            waterfalls: Vec::new(),
            floors: Vec::new(),
            walls: Vec::new(),
            columns: Vec::new(),
            stalls: Vec::new(),
            market: Default::default(),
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
            // W25-1: Offset moored sampans `>= 3.9 m` from pier edges so timber dock planks never clip boat bows!
            boats: vec![
                BoatDef {
                    x_mm: 13_700,
                    z_mm: 13_050,
                    yaw_u16: 650,
                    phase: 0.0,
                },
                BoatDef {
                    x_mm: -22_200,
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
                    x_mm: 8_800,
                    z_mm: 18_350,
                    yaw_u16: 33_100,
                    phase: 2.3,
                },
            ],
            curbs: Vec::new(),
            promenade_lamps: Vec::new(),
            static_obstacles: Vec::new(),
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
            catenary_lanterns: Vec::new(),
            horse_mounts: Vec::new(),
            rural_farmhouses: Vec::new(),
            tea_sheds: Vec::new(),
            milestone_steles: Vec::new(),
            woodland_creeks: Vec::new(),
            raid_sites: Vec::new(),
            chests: Vec::new(),
            canal_min_z: 11_800,
            canal_max_z: 19_600,
            arena_half_extent_mm: 168_000,
            continent_half_extent_mm: crate::continent_pcg::CONTINENT_PLAYABLE_HALF_MM,
            geo_field: GeoTerrainField::empty(),
            macro_interiors: Vec::new(),
            macro_interior_collisions: Vec::new(),
            macro_civic_annexes: Vec::new(),
            civic_venues: Vec::new(),
            continent_bridges: crate::horizon_waygraph::continent_highway_bridges_for_seed(
                root_seed,
            ),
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
            43_000,
            47_200,
            -62_000,
            1_400,
            11,
            FloorStyle::ClaySettsLane,
        );
        // East perimeter artisan ring lane linking Market Street <-> Promenade <-> Northern Blvd
        s.floor(
            60_600,
            63_800,
            -23_200,
            10_600,
            14,
            FloorStyle::ClaySettsLane,
        );
        s.floor(58_600, 63_800, -2_200, 1_400, 20, FloorStyle::ClaySettsLane);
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
        // Apothecary & Smithy front lane apron + widened 2.4 m inter-shop firebreak alley
        s.floor(23_400, 43_200, -2_800, 1_400, 22, FloorStyle::ClaySettsLane);
        s.floor(
            32_800,
            35_200,
            -11_200,
            -2_400,
            16,
            FloorStyle::ClaySettsLane,
        );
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
            } else {
                // W25-1: Central arched *Hongqiao* red wooden balustrade parapet colliders & 4 deck lamp posts
                // (leaves a wide `4.76 m` clear central carriageway `-6_780..=-2_020` while preventing Hero,
                // Zhan, Su, or 72J citizens from clipping through the lattice railings or straddling the canal!).
                let hongqiao_parapet_h = 1_150;
                s.wall(
                    None,
                    br.min_x - 240,
                    br.min_x + 220,
                    11_550,
                    19_850,
                    hongqiao_parapet_h,
                    false,
                    false,
                    false,
                    true,
                    false,
                );
                s.wall(
                    None,
                    br.max_x - 220,
                    br.max_x + 240,
                    11_550,
                    19_850,
                    hongqiao_parapet_h,
                    false,
                    false,
                    false,
                    true,
                    false,
                );
                let cx = (br.min_x + br.max_x) / 2;
                for &(lx, lz) in &[
                    (cx - 2_560, 15_700 - 4_200),
                    (cx + 2_560, 15_700 - 4_200),
                    (cx - 2_560, 15_700 + 4_200),
                    (cx + 2_560, 15_700 + 4_200),
                ] {
                    s.static_obstacles.push(StaticWorldObstacle::box_at(
                        lx,
                        lz,
                        360,
                        360,
                        0,
                        3_400,
                        "虹桥桥头宫灯柱",
                    ));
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
            name_zh: "清河酒楼灶房",
            min_x: -12_000,
            max_x: -7_400,
            min_z: -12_500,
            max_z: -7_800,
        });
        s.rooms.push(RoomDef {
            building_id: inn,
            name_zh: "酒楼北堂",
            min_x: -7_400,
            max_x: 500,
            min_z: -12_500,
            max_z: -7_800,
        });
        s.rooms.push(RoomDef {
            building_id: inn,
            name_zh: "酒楼大堂",
            min_x: -12_000,
            max_x: 500,
            min_z: -7_800,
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
        s.floor(
            -11_850,
            -7_400,
            -12_350,
            -7_800,
            54,
            FloorStyle::ConstableSlate,
        );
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
        // Rear north columns clear the shifted 1F->2F stairwell (`-6.95..-2.55 m`);
        // front south facade columns remain pinned to the doorway jambs (`-6.20 m`, `-2.60 m`)!
        for &cx in &[-11_900, -9_000, -7_150, -2_350, 500, 3_250, 5_900] {
            s.column(Some(inn), cx, -12_350, h + 150, 175, false);
        }
        for &cx in &[-11_900, -9_000, -6_200, -2_600, 500, 3_250, 5_900] {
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
        // Open-ended NW kitchen & wine-service counter (`清河酒楼灶房`) with a wide 1.6 m east
        // service aisle so every hearth, stove, wine vat & wine jar is 100% reachable (0 sealed props!).
        s.prop_sized(
            Some(inn),
            PropKind::ServingCounter,
            -9_600,
            -8_350,
            54,
            0,
            2_400,
            780,
        );
        s.prop(Some(inn), PropKind::TeaKettleStove, -10_800, -11_400, 54, 0);
        s.prop_with_light(
            Some(inn),
            PropKind::BronzeBrazier,
            -9_400,
            -11_400,
            54,
            0,
            [1.0, 0.54, 0.20],
            118_000.0,
            11.5,
        );
        for &(jx, jz, vat, y_mm) in &[
            (-8_000, -11_350, true, 54),
            (-10_950, -9_850, true, 54),
            (-10_950, -6_600, false, 50),
            (-10_950, -5_200, false, 50),
            (-1_100, -11_300, true, 50),
            (-200, -10_400, false, 50),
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
                y_mm,
                0,
            );
        }
        // Symmetric west/east dining columns leaving a wide unobstructed grand aisle
        // from the front doorway (-4.4, 0.5) directly to the 1F->2F staircase landing (-6.6, -11.15)!
        for &(tx, tz) in &[
            (-8_800, -6_000),
            (-8_800, -2_600),
            (-2_200, -8_600),
            (-2_200, -4_800),
        ] {
            s.prop(Some(inn), PropKind::TeaTable, tx, tz, 50, 0);
            s.prop(Some(inn), PropKind::WoodBench, tx - 1_120, tz, 50, 16_384);
            s.prop(Some(inn), PropKind::WoodBench, tx + 1_120, tz, 50, 16_384);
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
            -1_100,
            -9_800,
            50,
            0,
            [1.0, 0.58, 0.25],
            128_000.0,
            12.0,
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
            5_150,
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
        // West records/interrogation alcove + east armory locker + open front duty hall `(15_000, -4_500)`
        s.prop_sized(
            Some(post),
            PropKind::InkScreen,
            12_850,
            -9_850,
            56,
            0,
            1_600,
            150,
        );
        s.prop(Some(post), PropKind::TeaTable, 13_650, -8_200, 56, 0);
        s.prop(Some(post), PropKind::WoodBench, 11_550, -8_200, 56, 16_384);
        s.prop(Some(post), PropKind::WeaponRack, 18_250, -9_450, 56, 0);
        s.prop(Some(post), PropKind::WeaponRack, 18_350, -7_550, 56, 16_384);
        s.prop(Some(post), PropKind::TimberCrate, 16_150, -9_450, 56, 0);
        s.prop(Some(post), PropKind::TimberCrate, 11_650, -4_450, 50, 0);
        s.prop(Some(post), PropKind::TimberCrate, 18_350, -4_450, 50, 0);
        s.prop_with_light(
            Some(post),
            PropKind::BronzeBrazier,
            13_400,
            -4_500,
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
            26_000,
            -10_300,
            55,
            0,
        );
        s.prop(
            Some(apoth),
            PropKind::ApothecaryCabinet,
            29_400,
            -10_300,
            55,
            0,
        );
        s.prop_sized(
            Some(apoth),
            PropKind::ServingCounter,
            26_500,
            -7_400,
            55,
            0,
            2_800,
            740,
        );
        s.prop(Some(apoth), PropKind::TeaTable, 26_550, -5_100, 50, 0);
        s.prop(Some(apoth), PropKind::WoodBench, 25_200, -5_100, 50, 16_384);
        s.prop(Some(apoth), PropKind::WineJar, 31_650, -10_150, 55, 0);
        s.prop(Some(apoth), PropKind::WineJar, 31_650, -8_250, 55, 0);
        s.prop_sized(
            Some(apoth),
            PropKind::InkScreen,
            29_750,
            -6_250,
            56,
            0,
            1_400,
            150,
        );
        s.prop(Some(apoth), PropKind::WineVat, 31_800, -5_650, 56, 0);
        s.prop(Some(apoth), PropKind::WoodBench, 29_700, -3_350, 56, 0);
        s.prop_with_light(
            Some(apoth),
            PropKind::BronzeBrazier,
            25_350,
            -3_450,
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

        // --- Cutaway Building 3: 玄铁打铁铺 (Xuantie Blacksmith Smithy — shifted +1.0 m E for 2.4 m firebreak alley to B02!) ---
        let smith = 3u8;
        s.buildings.push(BuildingDef {
            id: smith,
            name_zh: "玄铁打铁铺",
            district_zh: "百工巷",
            banner_text: "打铁铺",
            min_x: 35_200,
            max_x: 43_000,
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
            min_x: 35_200,
            max_x: 40_100,
            min_z: -10_800,
            max_z: -2_400,
        });
        s.rooms.push(RoomDef {
            building_id: smith,
            name_zh: "淬火料阁",
            min_x: 40_100,
            max_x: 43_000,
            min_z: -10_800,
            max_z: -2_400,
        });
        s.floor(35_350, 40_100, -10_650, -2_550, 50, FloorStyle::ForgeBrick);
        s.floor(
            40_100,
            42_850,
            -10_650,
            -2_550,
            55,
            FloorStyle::ConstableSlate,
        );
        s.wall(
            Some(smith),
            35_200,
            43_000,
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
            35_200,
            35_200 + t,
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
            35_200,
            37_200,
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
            41_000,
            43_000,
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
            43_000 - t,
            43_000,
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
            40_000,
            40_220,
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
            40_000,
            40_220,
            -4_400,
            -2_740,
            2_550,
            true,
            true,
            false,
            false,
            false,
        );
        s.prop(Some(smith), PropKind::ForgeAnvil, 38_300, -6_400, 50, 0);
        s.prop(
            Some(smith),
            PropKind::WeaponRack,
            36_350,
            -5_100,
            50,
            16_384,
        );
        s.prop(
            Some(smith),
            PropKind::WeaponRack,
            41_600,
            -5_400,
            55,
            16_384,
        );
        s.prop(Some(smith), PropKind::WineVat, 41_500, -7_400, 55, 0);
        s.prop(Some(smith), PropKind::TimberCrate, 36_600, -8_600, 50, 0);
        s.prop(Some(smith), PropKind::TimberCrate, 41_500, -9_200, 55, 0);
        s.prop_with_light(
            Some(smith),
            PropKind::BronzeBrazier,
            38_200,
            -9_100,
            50,
            0,
            [1.0, 0.42, 0.12],
            195_000.0,
            13.5,
        );
        s.prop(None, PropKind::MerchantCart, 41_800, -900, 22, 4_000);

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
            (907, 4_302, PropKind::WineVat),
            (1_600, 5_390, PropKind::WineJar),
            (2_405, 5_390, PropKind::WineJar),
            (3_210, 5_390, PropKind::WineJar),
            (2_600, 4_050, PropKind::StallTable),
            (2_450, 2_986, PropKind::WineJar),
            (4_283, 4_125, PropKind::WineVat),
            (5_425, 4_503, PropKind::TimberCrate),
            (5_425, 5_358, PropKind::TimberCrate),
            (5_425, 3_615, PropKind::CargoBale),
            (-10_400, 4_150, PropKind::StallTable),
            (-11_155, 5_420, PropKind::WoodBench),
            (-9_655, 5_420, PropKind::WoodBench),
            (-8_825, 4_057, PropKind::WineJar),
            (-8_825, 4_785, PropKind::WineJar),
            (-7_702, 5_057, PropKind::TimberCrate),
            (13_400, 4_350, PropKind::StallTable),
            (10_688, 5_117, PropKind::TimberCrate),
            (11_983, 5_306, PropKind::WineJar),
            (11_658, 4_245, PropKind::CargoBale),
            (15_050, 4_096, PropKind::WineVat),
            (
                crate::qinghe::CART.0,
                crate::qinghe::CART.1,
                PropKind::MerchantCart,
            ),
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
            (-14_650, 5_820),
            (-400, 5_800),
            (8_400, 5_800),
            crate::qinghe::LANTERN,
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
            -11_650,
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
        // Medicinal herb terrace strictly behind Huichun Apothecary (`B02`); behind Xuantie
        // Smithy (`B03`) is a stone-paved charcoal & iron-ore supply yard instead of crops!
        s.crops.push(CropPatchDef {
            min_x: 24_000,
            max_x: 33_200,
            min_z: -18_200,
            max_z: -12_600,
            style: CropStyle::MedicinalHerb,
            rows: 5,
        });
        s.floor(
            35_200,
            43_000,
            -18_600,
            -10_800,
            14,
            FloorStyle::ClaySettsLane,
        );
        s.prop(None, PropKind::FirewoodStack, 37_200, -15_400, 14, 0);
        s.prop(None, PropKind::TimberCrate, 40_400, -15_400, 14, 0);
        s.prop(None, PropKind::CargoBale, 38_800, -13_200, 14, 0);
        // Rustic bamboo & pasture timber fences
        for &(x0, z0, x1, z1, bam) in &[
            (-34_600, 46_800, -10_000, 46_800, false),
            (-34_600, 46_800, -34_600, 71_600, false),
            (-9_600, 46_800, -9_600, 71_600, false),
            (-24_400, -200, -13_800, -200, true),
            (23_600, -18_600, 33_400, -18_600, true),
            (-17_200, 22_000, -10_200, 22_000, false),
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
                96_000,
                -26_000,
                12_000,
                18_000,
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
            (10_820, 11_465, 11_400, TreeKind::Willow),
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
        s.apply_m24_qilian_wilds(rng);
        s.apply_m29_peak_fortress_and_content();
        s.apply_m32_suzhou_peach_terrace();
        s.apply_m33_substances_and_livery();
        s.apply_m34_seamless_roads_and_deoverlap();
        s.apply_m36_song_open_road_world();
        s.apply_m54_huashan_and_emei();
        s.apply_m56_quanzhou_maritime_port();
        s.apply_m59_songshan_shaolin();
        s.apply_m115_living_civic_infrastructure();
        s.furnish_archviz_interiors();
        s.populate_w12_qinghe_courtyard_lawns();
        s.populate_w25_static_world_obstacles();
        s.compile_macro_city_interiors();
        s.macro_civic_annexes = crate::macro_interiors::build_all_macro_civic_annexes();
        s.civic_venues = crate::site_nav::build_civic_venue_registry(&s);
        s.market = crate::qinghe::StreetGeometry::compile(&s);
        s
    }

    /// W25-1: Registers single-source solid footprints for unconditional Qinghe Tavern 1F fixtures
    /// (Dual-Wok Brick Hearth & Viceroy Vault) and world-rendered hero street/plaza props (Zhouqiao
    /// stalls, tasting table, wok hearth, handcarts, palace lanterns, stone guardian lions, Boshan
    /// braziers, garment racks, rouge ateliers, guzheng stages, parasol stands & M48 craft benches).
    fn populate_w25_static_world_obstacles(&mut self) {
        let obs = [
            // Unconditional Qinghe Tavern 1F masonry hearth & treasure vault (NOT gated on combat_v2!)
            // Sized to exact 0.88x/0.86x solid masonry/cabinet cores so actors & fallen corpses cannot
            // clip into the hearth/vault while keeping all tavern aisles & doorway jambs >= 1.2 m clear!
            StaticWorldObstacle {
                min_x: -6_260,
                max_x: -5_000,
                min_z: -7_300,
                max_z: -6_500,
                base_y_mm: 0,
                top_y_mm: 2_350,
                label: "清河酒楼御膳双灶铁釜",
            },
            StaticWorldObstacle {
                min_x: 620,
                max_x: 1_460,
                min_z: -7_920,
                max_z: -7_460,
                base_y_mm: 0,
                top_y_mm: 2_450,
                label: "清河酒楼总督秘库珍器柜",
            },
            StaticWorldObstacle::box_at(2_400, -5_800, 160, 140, 0, 2_100, "听竹雅间锦衣架"),
            // Qinghe Zhouqiao South Plaza (`z = 20.6..27.5 m`, outside `on_market`!)
            // Keep central South Avenue (`x = -4_400`) and South Canal Quay (`z = 21_200`) clear!
            StaticWorldObstacle::box_at(-6_500, 20_600, 200, 200, 0, 3_200, "州桥南彩楼西柱"),
            StaticWorldObstacle::box_at(-1_900, 20_600, 200, 200, 0, 3_200, "州桥南彩楼东柱"),
            StaticWorldObstacle::box_at(-6_700, 25_000, 950, 580, 0, 2_950, "州桥西夜市摊"),
            StaticWorldObstacle::box_at(-1_700, 25_000, 950, 580, 0, 2_950, "州桥东夜市摊"),
            StaticWorldObstacle::box_at(-9_200, 24_400, 900, 520, 0, 2_350, "州桥双灶铁釜"),
            StaticWorldObstacle::box_at(-1_900, 22_500, 650, 400, 0, 1_450, "州桥菜果手推车"),
            StaticWorldObstacle::box_at(-200, 22_800, 320, 320, 0, 3_400, "州桥东宫灯柱"),
            StaticWorldObstacle::box_at(-8_200, 22_800, 320, 320, 0, 3_400, "州桥西宫灯柱"),
            StaticWorldObstacle::box_at(-200, 26_200, 900, 600, 0, 2_550, "州桥幽兰香粉阁"),
            StaticWorldObstacle::box_at(500, 26_500, 240, 240, 0, 3_100, "州桥油伞柱"),
            StaticWorldObstacle::box_at(-7_200, 26_600, 920, 660, 0, 2_250, "州桥雅乐古筝台"),
            StaticWorldObstacle::box_at(1_600, 24_400, 760, 540, 0, 2_250, "州桥焙茶炉"),
            StaticWorldObstacle::box_at(-8_200, 12_200, 240, 240, 0, 3_800, "清河彩幡杆"),
            // Bianjing Imperial Boulevard (`x: 105..117 m, z: 95..115 m`)
            StaticWorldObstacle::box_at(105_800, 104_200, 540, 640, 0, 2_000, "汴京西石狮"),
            StaticWorldObstacle::box_at(116_200, 104_200, 540, 640, 0, 2_000, "汴京东石狮"),
            StaticWorldObstacle::box_at(116_400, 108_800, 900, 540, 0, 2_350, "汴京御街双灶"),
            StaticWorldObstacle::box_at(106_200, 96_400, 780, 460, 0, 2_450, "汴京秘库柜"),
            StaticWorldObstacle::box_at(107_000, 107_600, 820, 520, 0, 1_450, "汴京菜果手推车"),
            StaticWorldObstacle::box_at(115_400, 102_600, 520, 520, 0, 1_850, "汴京博山铜鼎香炉"),
            StaticWorldObstacle::box_at(106_400, 112_500, 320, 320, 0, 3_400, "汴京宫灯柱"),
            StaticWorldObstacle::box_at(115_600, 112_500, 320, 320, 0, 3_400, "汴京宫灯柱"),
            StaticWorldObstacle::box_at(106_400, 99_500, 320, 320, 0, 3_400, "汴京宫灯柱"),
            StaticWorldObstacle::box_at(115_600, 99_500, 320, 320, 0, 3_400, "汴京宫灯柱"),
            StaticWorldObstacle::box_at(105_600, 101_600, 520, 360, 0, 2_100, "汴京锦衣架"),
            StaticWorldObstacle::box_at(115_600, 108_600, 880, 580, 0, 2_550, "汴京香粉阁"),
            StaticWorldObstacle::box_at(115_200, 105_800, 900, 640, 0, 2_250, "汴京古筝台"),
            StaticWorldObstacle::box_at(107_200, 111_000, 440, 440, 0, 2_150, "汴京油纸伞架"),
            StaticWorldObstacle::box_at(105_400, 111_800, 1_150, 720, 0, 2_950, "汴京西市摊"),
            StaticWorldObstacle::box_at(116_400, 100_600, 1_150, 720, 0, 2_950, "汴京东市摊"),
            StaticWorldObstacle::box_at(106_600, 114_200, 820, 480, 0, 2_100, "汴京龙窑架"),
            StaticWorldObstacle::box_at(115_200, 114_200, 780, 480, 0, 1_850, "汴京玉雕车床"),
            StaticWorldObstacle::box_at(106_400, 98_400, 780, 480, 0, 2_150, "汴京百草药柜"),
            // Suzhou Peach Terrace (`x: -8..+8 m, z: 153..163 m`)
            StaticWorldObstacle::box_at(-4_800, 154_000, 540, 640, 0, 2_000, "姑苏西石狮"),
            StaticWorldObstacle::box_at(4_800, 154_000, 540, 640, 0, 2_000, "姑苏东石狮"),
            StaticWorldObstacle::box_at(-2_800, 154_200, 520, 360, 0, 2_100, "姑苏锦衣架"),
            StaticWorldObstacle::box_at(5_400, 158_200, 900, 640, 0, 2_250, "姑苏古筝台"),
            StaticWorldObstacle::box_at(-5_800, 156_800, 460, 460, 0, 2_150, "姑苏油纸伞架"),
            StaticWorldObstacle::box_at(-7_400, 159_000, 840, 680, 0, 2_350, "姑苏织锦机"),
            StaticWorldObstacle::box_at(7_400, 159_800, 920, 540, 0, 2_250, "姑苏染缸坊"),
            // Windcliff Citadel (`x: -131..-116 m, z: -80..-78 m`) & Wudang Cloud Terrace (`y = 7.4 m`)
            StaticWorldObstacle::box_at(-116_800, -79_200, 540, 640, 0, 2_000, "听风东石狮"),
            StaticWorldObstacle::box_at(-130_800, -79_200, 540, 640, 0, 2_000, "听风西石狮"),
            StaticWorldObstacle::box_at(-121_200, -78_800, 520, 520, 0, 1_850, "听风东铜鼎香炉"),
            StaticWorldObstacle::box_at(-126_400, -78_800, 520, 520, 0, 1_850, "听风西铜鼎香炉"),
            StaticWorldObstacle::box_at(-111_500, 84_500, 540, 540, 7_400, 9_400, "武当东铜鼎香炉"),
            StaticWorldObstacle::box_at(-118_500, 84_500, 540, 540, 7_400, 9_400, "武当西铜鼎香炉"),
            // W25-2: Tavern wine pennant mast, Qixia culinary & Diancha stalls, and
            // Chengdu/Dunhuang outer-city boss-arena braziers, stone lions & lanterns (`P2-5` & `P2-6`)!
            // NOTE: Central South Avenue (`x = -4_400, z = 24_000`) stays unobstructed per line 4232!
            StaticWorldObstacle::box_at(-7_100, 1_980, 140, 140, 0, 5_800, "清河酒楼酒旗竹杆"),
            StaticWorldObstacle::box_at(18_200, 25_800, 640, 480, 0, 1_550, "栖霞铜釜铁灶台"),
            StaticWorldObstacle::box_at(20_600, 25_800, 520, 520, 0, 1_650, "栖霞青瓷汤鼎台"),
            StaticWorldObstacle::box_at(28_500, 43_200, 1_360, 640, 0, 2_800, "栖霞斗茶汤点茶亭"),
            StaticWorldObstacle::box_at(28_000, 44_300, 840, 460, 0, 1_150, "栖霞斗茶击拂评案"),
            // Chengdu Brocade Courtyard (`wave1_render.rs:951-971`, right beside NieBuTwinTempest!)
            StaticWorldObstacle::box_at(
                -3_200_000,
                1_651_200,
                640,
                640,
                3_200,
                5_100,
                "成都锦官博山铜鼎香炉",
            ),
            StaticWorldObstacle::box_at(
                -3_205_000,
                1_649_800,
                560,
                660,
                3_200,
                5_200,
                "成都锦官西石狮",
            ),
            StaticWorldObstacle::box_at(
                -3_195_000,
                1_649_800,
                560,
                660,
                3_200,
                5_200,
                "成都锦官东石狮",
            ),
            StaticWorldObstacle::box_at(
                -3_208_250,
                1_650_800,
                440,
                440,
                3_200,
                6_800,
                "成都锦官西宫灯柱",
            ),
            StaticWorldObstacle::box_at(
                -3_191_750,
                1_650_800,
                440,
                440,
                3_200,
                6_800,
                "成都锦官东宫灯柱",
            ),
            // Dunhuang Mogao forecourt brazier & lanterns (`wave1_render.rs:1349-1362`)
            StaticWorldObstacle::box_at(
                -4_800_000,
                -2_110_200,
                620,
                620,
                6_400,
                8_300,
                "敦煌莫高博山铜鼎香炉",
            ),
            // W25-P3 (`P3-2`): M87 floor-0 Palace Charcoal Brazier (`interior_gi_m87.rs:676`) —
            // relocated to Qinghe Tavern west veranda `(-7.45, 2.85)` beside wine-flag mast
            // `(-7.10, 1.98)` & registered strictly solid so the `-4.40 m` doorway avenue &
            // street sidewalks stay 100% unobstructed and ZERO actors ever clip the brazier!
            StaticWorldObstacle::box_at(-7_450, 2_850, 460, 460, 0, 1_100, "清河酒楼宣和铜炭火盆"),
            StaticWorldObstacle::box_at(18_100, 31_850, 460, 460, 0, 1_100, "栖霞书院铜炭火盆"),
            StaticWorldObstacle::box_at(20_850, 32_850, 360, 360, 0, 1_250, "栖霞书院博山香炉"),
        ];
        self.static_obstacles.extend_from_slice(&obs);
    }

    /// T1: Compiles all 18 outer macro-city M102 cutaway interiors (`R14–R31`) into walkable
    /// floor plinths, doorway-segmented timber walls, and solid prop AABBs inside `SettlementScene`.
    fn compile_macro_city_interiors(&mut self) {
        use crate::{DoorwayWallAxis, WALL_THICKNESS_MM};

        let interiors = crate::build_all_macro_city_interiors();
        let mut entries = Vec::with_capacity(interiors.len());

        let overlaps_linan_causeway = |min_x: i32, max_x: i32, min_z: i32, max_z: i32| -> bool {
            let c = crate::linan::CAUSEWAY.rect;
            max_x > c.left && min_x < c.right && max_z > c.north && min_z < c.south
        };

        for (idx, spec) in interiors.iter().enumerate() {
            let shared_wall_owned_by_other = |room: &crate::CutawayRoomSpec, side: u8| -> bool {
                spec.rooms.iter().any(|other| {
                    if other.room_id >= room.room_id {
                        return false;
                    }
                    match side {
                        0 => {
                            (room.min_z_mm - other.max_z_mm).abs() <= WALL_THICKNESS_MM + 40
                                && room.min_x_mm < other.max_x_mm
                                && room.max_x_mm > other.min_x_mm
                        }
                        1 => {
                            (other.min_z_mm - room.max_z_mm).abs() <= WALL_THICKNESS_MM + 40
                                && room.min_x_mm < other.max_x_mm
                                && room.max_x_mm > other.min_x_mm
                        }
                        2 => {
                            (room.min_x_mm - other.max_x_mm).abs() <= WALL_THICKNESS_MM + 40
                                && room.min_z_mm < other.max_z_mm
                                && room.max_z_mm > other.min_z_mm
                        }
                        _ => {
                            (other.min_x_mm - room.max_x_mm).abs() <= WALL_THICKNESS_MM + 40
                                && room.min_z_mm < other.max_z_mm
                                && room.max_z_mm > other.min_z_mm
                        }
                    }
                })
            };

            let mut walls = Vec::new();
            for room in &spec.rooms {
                let ew_openings = |wall_z_mm: i32| -> Vec<(i32, i32)> {
                    spec.doorways
                        .iter()
                        .filter(|d| {
                            d.axis == DoorwayWallAxis::EastWestWall
                                && (d.center_z_mm - wall_z_mm).abs() <= WALL_THICKNESS_MM
                                && d.center_x_mm >= room.min_x_mm
                                && d.center_x_mm <= room.max_x_mm
                        })
                        .map(|d| {
                            (
                                d.center_x_mm - d.width_mm / 2,
                                d.center_x_mm + d.width_mm / 2,
                            )
                        })
                        .collect()
                };
                let ns_openings = |wall_x_mm: i32| -> Vec<(i32, i32)> {
                    spec.doorways
                        .iter()
                        .filter(|d| {
                            d.axis == DoorwayWallAxis::NorthSouthWall
                                && (d.center_x_mm - wall_x_mm).abs() <= WALL_THICKNESS_MM
                                && d.center_z_mm >= room.min_z_mm
                                && d.center_z_mm <= room.max_z_mm
                        })
                        .map(|d| {
                            (
                                d.center_z_mm - d.width_mm / 2,
                                d.center_z_mm + d.width_mm / 2,
                            )
                        })
                        .collect()
                };

                let top_y = room.floor_y_mm + room.ceiling_mm;
                let mut push_wall = |min_x: i32, max_x: i32, min_z: i32, max_z: i32| {
                    if spec.region == WorldRegionId::LinanWestLake
                        && overlaps_linan_causeway(min_x, max_x, min_z, max_z)
                    {
                        return;
                    }
                    walls.push(MacroInteriorWallBox {
                        min_x,
                        max_x,
                        min_z,
                        max_z,
                        floor_y_mm: room.floor_y_mm,
                        top_y_mm: top_y,
                    });
                };

                // North wall (z in [min_z - T, min_z])
                if !shared_wall_owned_by_other(room, 0) {
                    let opens = ew_openings(room.min_z_mm);
                    for (s0, s1) in
                        segment_macro_wall_around_openings(room.min_x_mm, room.max_x_mm, &opens)
                    {
                        push_wall(s0, s1, room.min_z_mm - WALL_THICKNESS_MM, room.min_z_mm);
                    }
                }
                // South wall (z in [max_z, max_z + T])
                if !shared_wall_owned_by_other(room, 1) {
                    let opens = ew_openings(room.max_z_mm);
                    for (s0, s1) in
                        segment_macro_wall_around_openings(room.min_x_mm, room.max_x_mm, &opens)
                    {
                        push_wall(s0, s1, room.max_z_mm, room.max_z_mm + WALL_THICKNESS_MM);
                    }
                }
                // West wall (x in [min_x - T, min_x])
                if !shared_wall_owned_by_other(room, 2) {
                    let opens = ns_openings(room.min_x_mm);
                    for (s0, s1) in
                        segment_macro_wall_around_openings(room.min_z_mm, room.max_z_mm, &opens)
                    {
                        push_wall(room.min_x_mm - WALL_THICKNESS_MM, room.min_x_mm, s0, s1);
                    }
                }
                // East wall (x in [max_x, max_x + T])
                if !shared_wall_owned_by_other(room, 3) {
                    let opens = ns_openings(room.max_x_mm);
                    for (s0, s1) in
                        segment_macro_wall_around_openings(room.min_z_mm, room.max_z_mm, &opens)
                    {
                        push_wall(room.max_x_mm, room.max_x_mm + WALL_THICKNESS_MM, s0, s1);
                    }
                }
            }

            let mut props = Vec::new();
            for p in &spec.props {
                if !p.is_solid {
                    continue;
                }
                let min_x = p.x_mm - p.half_w_mm;
                let max_x = p.x_mm + p.half_w_mm;
                let min_z = p.z_mm - p.half_d_mm;
                let max_z = p.z_mm + p.half_d_mm;
                if spec.region == WorldRegionId::LinanWestLake
                    && overlaps_linan_causeway(min_x, max_x, min_z, max_z)
                {
                    continue;
                }
                props.push(MacroInteriorPropBox {
                    min_x,
                    max_x,
                    min_z,
                    max_z,
                    floor_y_mm: p.y_mm,
                });
            }
            // W25-1: Include exterior granite courtyard bamboo planters as solid collision boxes
            // so Hero & NPCs never walk straight through bamboo stalks or granite planter curbs!
            for bed in &spec.courtyard_planters {
                let (min_x, max_x, min_z, max_z) = bed.footprint_box_mm();
                props.push(MacroInteriorPropBox {
                    min_x,
                    max_x,
                    min_z,
                    max_z,
                    floor_y_mm: bed.y_mm,
                });
            }

            let mut pad_min_x = spec.footprint_min_x_mm - WALL_THICKNESS_MM - 400;
            let mut pad_max_x = spec.footprint_max_x_mm + WALL_THICKNESS_MM + 400;
            let mut pad_min_z = spec.footprint_min_z_mm - WALL_THICKNESS_MM - 400;
            let mut pad_max_z = spec.footprint_max_z_mm + WALL_THICKNESS_MM + 400;
            for bed in &spec.courtyard_planters {
                let (bx0, bx1, bz0, bz1) = bed.footprint_box_mm();
                pad_min_x = pad_min_x.min(bx0 - 400);
                pad_max_x = pad_max_x.max(bx1 + 400);
                pad_min_z = pad_min_z.min(bz0 - 400);
                pad_max_z = pad_max_z.max(bz1 + 400);
            }

            entries.push(MacroInteriorCollisionEntry {
                interior_idx: idx,
                region: spec.region,
                pad_min_x,
                pad_max_x,
                pad_min_z,
                pad_max_z,
                walls,
                props,
            });
        }

        self.macro_interiors = interiors;
        self.macro_interior_collisions = entries;
    }

    /// T1: Resolves the walkable M102 outer macro-city cutaway interior & room containing `(x_mm, z_mm)`.
    #[inline]
    pub fn macro_interior_room_at(
        &self,
        x_mm: i32,
        z_mm: i32,
    ) -> Option<(&crate::MacroCityInterior, &crate::CutawayRoomSpec)> {
        for entry in &self.macro_interior_collisions {
            if x_mm < entry.pad_min_x
                || x_mm > entry.pad_max_x
                || z_mm < entry.pad_min_z
                || z_mm > entry.pad_max_z
            {
                continue;
            }
            if entry.region == WorldRegionId::LinanWestLake
                && crate::linan::CAUSEWAY.rect.contains(x_mm, z_mm)
            {
                continue;
            }
            let spec = &self.macro_interiors[entry.interior_idx];
            if let Some(room) = spec.rooms.iter().find(|r| r.contains_point_mm(x_mm, z_mm)) {
                return Some((spec, room));
            }
        }
        None
    }

    /// T1: Returns the raised plinth / room floor elevation (`room.floor_y_mm` / `base_elev + FLAGSHIP_PLINTH_MM`)
    /// for any point inside an M102 outer macro-city cutaway room, doorway threshold, or plinth apron.
    #[inline]
    pub fn macro_interior_plinth_elev_mm(&self, x_mm: i32, z_mm: i32) -> Option<i32> {
        for entry in &self.macro_interior_collisions {
            if x_mm < entry.pad_min_x
                || x_mm > entry.pad_max_x
                || z_mm < entry.pad_min_z
                || z_mm > entry.pad_max_z
            {
                continue;
            }
            if entry.region == WorldRegionId::LinanWestLake
                && crate::linan::CAUSEWAY.rect.contains(x_mm, z_mm)
            {
                continue;
            }
            let spec = &self.macro_interiors[entry.interior_idx];
            if let Some(room) = spec.rooms.iter().find(|r| r.contains_point_mm(x_mm, z_mm)) {
                return Some(room.floor_y_mm);
            }
            // Smooth threshold crossing through any exterior or interior cutaway doorway
            for d in &spec.doorways {
                let (hx, hz) = match d.axis {
                    crate::DoorwayWallAxis::EastWestWall => {
                        (d.width_mm / 2 + 240, crate::WALL_THICKNESS_MM + 360)
                    }
                    crate::DoorwayWallAxis::NorthSouthWall => {
                        (crate::WALL_THICKNESS_MM + 360, d.width_mm / 2 + 240)
                    }
                };
                if (x_mm - d.center_x_mm).abs() <= hx && (z_mm - d.center_z_mm).abs() <= hz {
                    return Some(d.floor_y_mm);
                }
            }
            // Raised stone terrace plinth apron (`+0.36 m` outside footprint, matching `macro_interior_render.rs:491`)
            if x_mm >= spec.footprint_min_x_mm - 360
                && x_mm <= spec.footprint_max_x_mm + 360
                && z_mm >= spec.footprint_min_z_mm - 360
                && z_mm <= spec.footprint_max_z_mm + 360
            {
                return Some(spec.base_elev_mm + crate::FLAGSHIP_PLINTH_MM);
            }
        }
        None
    }

    /// T1: Resolves segmented wall (respecting `CutawayDoorway` cutouts) and solid prop AABB
    /// collision across all 18 outer macro-city cutaway interiors (`R14–R31`).
    pub fn resolve_macro_interior_collision(
        &self,
        x_mm: &mut i32,
        z_mm: &mut i32,
        radius_mm: i32,
        cur_elev_mm: i32,
    ) {
        for entry in &self.macro_interior_collisions {
            if *x_mm + radius_mm < entry.pad_min_x
                || *x_mm - radius_mm > entry.pad_max_x
                || *z_mm + radius_mm < entry.pad_min_z
                || *z_mm - radius_mm > entry.pad_max_z
            {
                continue;
            }
            for w in &entry.walls {
                if cur_elev_mm > w.top_y_mm - 350 || cur_elev_mm < w.floor_y_mm - 1_600 {
                    continue;
                }
                push_circle_out_of_aabb(x_mm, z_mm, radius_mm, w.min_x, w.max_x, w.min_z, w.max_z);
            }
            for p in &entry.props {
                if (cur_elev_mm - p.floor_y_mm).abs() > 1_200 {
                    continue;
                }
                push_circle_out_of_aabb(x_mm, z_mm, radius_mm, p.min_x, p.max_x, p.min_z, p.max_z);
            }
        }
    }

    /// T3: Pure-integer stone bridge deck (`290 mm`) & smooth north/south approach ramp height
    /// across `woodland_creeks` (`翠溪石桥`, `z = 95.1 m`), matching `open_road_render.rs:368-372`.
    #[inline]
    pub fn creek_bridge_height_mm(&self, x_mm: i32, z_mm: i32) -> Option<i32> {
        for ck in &self.woodland_creeks {
            if x_mm < ck.bridge_min_x || x_mm > ck.bridge_max_x {
                continue;
            }
            let deck_min_z = ck.min_z - CREEK_BRIDGE_DECK_PAD_Z_MM;
            let deck_max_z = ck.max_z + CREEK_BRIDGE_DECK_PAD_Z_MM;
            if z_mm >= deck_min_z && z_mm <= deck_max_z {
                return Some(CREEK_BRIDGE_DECK_Y_MM);
            }
            let ramp_north_start = deck_min_z - CREEK_BRIDGE_RAMP_Z_MM;
            if z_mm >= ramp_north_start && z_mm < deck_min_z {
                return Some(
                    (CREEK_BRIDGE_DECK_Y_MM * (z_mm - ramp_north_start)) / CREEK_BRIDGE_RAMP_Z_MM,
                );
            }
            let ramp_south_end = deck_max_z + CREEK_BRIDGE_RAMP_Z_MM;
            if z_mm > deck_max_z && z_mm <= ramp_south_end {
                return Some(
                    (CREEK_BRIDGE_DECK_Y_MM * (ramp_south_end - z_mm)) / CREEK_BRIDGE_RAMP_Z_MM,
                );
            }
        }
        None
    }

    /// Resolves which of the 19 playable Northern Song biome regions covers `(x_mm, z_mm)`.
    pub fn region_at(&self, x_mm: i32, z_mm: i32) -> WorldRegionId {
        // M69 Wave 1 + M70 Wave 2 continent macro-regions (spaced >= 1,570 m apart — zero horizon bleed!)
        if (x_mm - 1_850_000).abs() <= 140_000 && (z_mm - 2_200_000).abs() <= 140_000 {
            return WorldRegionId::LinanWestLake;
        }
        if (x_mm - (-3_200_000)).abs() <= 140_000 && (z_mm - 1_650_000).abs() <= 140_000 {
            return WorldRegionId::ChengduBrocade;
        }
        if (x_mm - (-4_800_000)).abs() <= 145_000 && (z_mm - (-2_100_000)).abs() <= 145_000 {
            return WorldRegionId::DunhuangMogao;
        }
        if (x_mm - (-1_450_000)).abs() <= 140_000 && (z_mm - (-1_600_000)).abs() <= 140_000 {
            return WorldRegionId::LuoyangLongmen;
        }
        if (x_mm - 2_100_000).abs() <= 140_000 && (z_mm - 650_000).abs() <= 140_000 {
            return WorldRegionId::YangzhouCanal;
        }
        if (x_mm - (-650_000)).abs() <= 145_000 && (z_mm - (-3_900_000)).abs() <= 145_000 {
            return WorldRegionId::YanyunPass;
        }
        // M71 Wave 3 Capstone continent macro-regions (completing all 21/21 Song Empire regions!)
        if (x_mm - 1_600_000).abs() <= 145_000 && (z_mm - 4_600_000).abs() <= 145_000 {
            return WorldRegionId::GuangzhouFanfang;
        }
        if (x_mm - 3_400_000).abs() <= 145_000 && (z_mm - (-1_500_000)).abs() <= 145_000 {
            return WorldRegionId::TaishanAscent;
        }
        // M91 Wave 4 Frontier continent macro-regions (graduating all 3 remaining MacroPlanned circuits -> 24/24!)
        if (x_mm - (-400_000)).abs() <= 145_000 && (z_mm - 3_500_000).abs() <= 145_000 {
            return WorldRegionId::HengshanYuelu;
        }
        if (x_mm - (-3_600_000)).abs() <= 145_000 && (z_mm - (-200_000)).abs() <= 145_000 {
            return WorldRegionId::JianmenPass;
        }
        if (x_mm - (-1_850_000)).abs() <= 145_000 && (z_mm - 2_650_000).abs() <= 145_000 {
            return WorldRegionId::BaidiThreeGorges;
        }
        // M94 Wave 5A Corridor City Graduations (24 -> 27 Playable Regions!)
        if (x_mm - 3_600_000).abs() <= 145_000 && (z_mm - 2_400_000).abs() <= 145_000 {
            return WorldRegionId::JingdezhenKiln;
        }
        if (x_mm - (-400_000)).abs() <= 145_000 && (z_mm - 1_750_000).abs() <= 145_000 {
            return WorldRegionId::WuchangYellowCrane;
        }
        if (x_mm - 3_400_000).abs() <= 145_000 && (z_mm - 4_200_000).abs() <= 145_000 {
            return WorldRegionId::LushanWhiteDeer;
        }
        // M96 Wave 5B Final Graduation (27 -> 31 Playable Regions — 100.0% 23/23 Song Empire!)
        if (x_mm - 1_450_000).abs() <= 145_000 && (z_mm - (-1_600_000)).abs() <= 145_000 {
            return WorldRegionId::BianheCanalLock;
        }
        if (x_mm - 1_550_000).abs() <= 145_000 && (z_mm - (-3_750_000)).abs() <= 145_000 {
            return WorldRegionId::CangzhouSaltGranary;
        }
        if (x_mm - 4_100_000).abs() <= 145_000 && (z_mm - 500_000).abs() <= 145_000 {
            return WorldRegionId::LuzhouTeaPost;
        }
        if (x_mm - (-3_400_000)).abs() <= 145_000 && (z_mm - 3_600_000).abs() <= 145_000 {
            return WorldRegionId::ZigongSaltWell;
        }
        if self.geo_field.contains_mm(x_mm, z_mm) {
            return WorldRegionId::QilianWilds;
        }
        // B6: Bound all Core Hero Hub sub-region quadrant predicates strictly within `±248_000 mm`
        // (`HERO_HUB_HALF_M * 1_000`) so overland continent travel (> 248 m) is never mislabeled
        // as EmeiCloudSummit, HuashanPrecipice, WindcliffCitadel, or NorthernFrontier!
        let hub_half_mm = crate::continent_pcg::HERO_HUB_HALF_M * 1_000;
        if x_mm.abs() > hub_half_mm || z_mm.abs() > hub_half_mm {
            return WorldRegionId::QingheTown;
        }
        if (-242_000..=-174_000).contains(&x_mm) && (-224_000..=-136_000).contains(&z_mm) {
            return WorldRegionId::SongshanShaolin;
        }
        if (16_000..=94_000).contains(&x_mm) && (-218_000..=-138_000).contains(&z_mm) {
            return WorldRegionId::QuanzhouPort;
        }
        if x_mm <= -166_000 && z_mm >= 112_000 {
            return WorldRegionId::HuashanPrecipice;
        }
        if x_mm >= 164_000 && z_mm >= 112_000 {
            return WorldRegionId::EmeiCloudSummit;
        }
        if (-60_000..=60_000).contains(&x_mm) && z_mm >= 108_000 {
            return WorldRegionId::SuzhouPeachTerrace;
        }
        if x_mm <= -82_000 && z_mm <= -68_000 {
            return WorldRegionId::WindcliffCitadel;
        }
        if x_mm <= -78_000 && z_mm >= 46_000 {
            return WorldRegionId::WudangPeak;
        }
        if x_mm >= 74_000 && z_mm >= 48_000 {
            return WorldRegionId::BianjingMetro;
        }
        if z_mm < -22_000 && !(-26_500..=64_000).contains(&x_mm)
            || z_mm < -42_000
            || self
                .district_at(x_mm, z_mm)
                .id
                .starts_with("district.raid.")
        {
            return WorldRegionId::NorthernFrontier;
        }
        if x_mm >= 36_000
            && (12_000..=46_000).contains(&z_mm)
            && !((37_000..=62_000).contains(&x_mm) && (29_500..=44_000).contains(&z_mm))
        {
            return WorldRegionId::SouthFishery;
        }
        if x_mm <= -16_500 && (-23_500..=11_500).contains(&z_mm) {
            return WorldRegionId::HerbValley;
        }
        WorldRegionId::QingheTown
    }

    /// Base 1F floor elevation (`mm`) inside `building_id` (`50` for lowland buildings matching the
    /// rendered 1F floor slab `y_mm`, `10_850` for Wudang Summit Hall — eliminating the `-50 mm` sink).
    pub fn building_base_y_mm(&self, bid: BuildingId) -> i32 {
        self.floors
            .iter()
            .filter(|f| f.building_id == Some(bid) && f.floor_level == 0)
            .map(|f| f.y_mm.max(0))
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
        if let Some(floor) = crate::linan::support(x_mm, z_mm) {
            return (floor.y_mm, Some(floor.surface.label()));
        }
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
            let (eaves_y, ridge_pitch_mm) = if floors >= 3 {
                (base_y + b.wall_height_mm * 2 + 3_240, 2_350)
            } else if floors == 2 {
                (base_y + b.wall_height_mm + 3_340, 2_350)
            } else if b.has_upper_gallery {
                (base_y + b.wall_height_mm + 3_080, 2_150)
            } else {
                (base_y + b.wall_height_mm + 360, 2_250)
            };
            // Match `world_render::spawn_curved_song_roof` hip-roof ridge height (`2.15–2.35 m`)
            // so Hero boots stand cleanly atop curved Song clay roof tiles with zero waist-deep sink!
            let cx = (b.min_x + b.max_x) / 2;
            let cz = (b.min_z + b.max_z) / 2;
            let hw = ((b.max_x - b.min_x) / 2).max(1);
            let hd = ((b.max_z - b.min_z) / 2).max(1);
            let nx = ((x_mm - cx).abs() * 10_000 / hw).clamp(0, 10_000);
            let nz = ((z_mm - cz).abs() * 10_000 / hd).clamp(0, 10_000);
            let rim = nx.max(nz);
            let pitch = ((10_000 - rim) * ridge_pitch_mm) / 10_000;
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
        let limit = self.continent_half_extent_mm - radius_mm;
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
        self.resolve_macro_interior_collision(x_mm, z_mm, radius_mm, cur_elev_mm);
        self.recover_market_position(x_mm, z_mm, radius_mm, cur_elev_mm);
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
            self.building_base_y_mm(bid) + i32::from(floor) * 3_450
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
        if let Some((_, macro_room)) = self.macro_interior_room_at(x_mm, z_mm) {
            return (macro_room.role.label_zh(), true);
        }
        // Wave-8 (`ODY-S7`): Report authentic `MacroCivicAnnex` names across all 54/54 outer annexes
        for annex in &self.macro_civic_annexes {
            let (x0, x1, z0, z1) = annex.footprint_box_mm();
            if x_mm >= x0 && x_mm <= x1 && z_mm >= z0 && z_mm <= z1 {
                return (
                    crate::macro_interiors::macro_civic_annex_label_zh(annex.region, annex.kind),
                    false,
                );
            }
        }
        if let Some((_, bio)) = self.geo_field.sample_ecology(x_mm, z_mm) {
            return (bio.name_zh(), false);
        }
        if (-60_000..=60_000).contains(&x_mm) && (108_000..=248_000).contains(&z_mm) {
            return (
                if x_mm < -20_000 && z_mm > 158_000 {
                    "百果桃林 · 丰收果园"
                } else if x_mm > 16_000 && z_mm > 156_000 {
                    "雅集戏台 · 临水茶院"
                } else if x_mm < -14_000 {
                    "锦绣百货坊 · 市集"
                } else if z_mm > 170_000 {
                    "醉仙渡驿 · 石狮广场"
                } else {
                    "姑苏桃花坞 · 醉仙楼坊"
                },
                false,
            );
        }
        if (-242_000..=-174_000).contains(&x_mm) && (-224_000..=-136_000).contains(&z_mm) {
            return (
                if z_mm <= -212_000 {
                    "五乳峰 · 达摩面壁石窟"
                } else if z_mm <= -194_000 {
                    "嵩山少林 · 大雄宝殿演武场"
                } else if z_mm <= -174_000 {
                    "少林禅武坪 · 梅花桩阵"
                } else {
                    "少林山门 · 千年砖石塔林"
                },
                false,
            );
        }
        // M69 Wave 1 Continent Macro-Regions (`临安西湖`, `成都锦官`, `河西敦煌`)
        // Bounds match `region_at` (`±140..145 m`) strictly so zero outer-city halo falls back to highway labels!
        if let Some(s) = crate::linan::support(x_mm, z_mm) {
            return (s.surface.label(), false);
        }
        if (x_mm - 1_850_000).abs() <= 140_000 && (z_mm - 2_200_000).abs() <= 140_000 {
            return (
                if z_mm < 2_190_000 {
                    "南屏雷峰台 · 雷峰夕照"
                } else if x_mm > 1_858_000 {
                    "苏堤烟柳 · 龙井品茗阁"
                } else {
                    "临安西湖 · 苏堤画舫渡"
                },
                false,
            );
        }
        if (x_mm - (-3_200_000)).abs() <= 140_000 && (z_mm - 1_650_000).abs() <= 140_000 {
            return (
                if z_mm < 1_652_000 {
                    "成都锦官 · 益州交子务"
                } else if x_mm < -3_208_000 {
                    "濯锦江畔 · 蜀锦织染坊"
                } else {
                    "望江竹市 · 锦官茶肆"
                },
                false,
            );
        }
        if (x_mm - (-4_800_000)).abs() <= 145_000 && (z_mm - (-2_100_000)).abs() <= 145_000 {
            return (
                if z_mm < -2_108_000 {
                    "莫高禅窟 · 九层崖阁"
                } else if x_mm > -4_792_000 {
                    "鸣沙月牙泉 · 绿洲义井"
                } else {
                    "河西敦煌 · 丝路胡商驼市"
                },
                false,
            );
        }
        // M70 Wave 2 Continent Macro-Regions (`洛阳龙门`, `扬州运河`, `燕云雄关`)
        if (x_mm - (-1_450_000)).abs() <= 140_000 && (z_mm - (-1_600_000)).abs() <= 140_000 {
            return (
                if z_mm < -1_606_000 {
                    "龙门奉先寺 · 卢舍那大佛龛"
                } else if x_mm > -1_444_000 {
                    "洛阳皇家牡丹园 · 国色天香亭"
                } else {
                    "伊水石窟渡 · 龙门古桥"
                },
                false,
            );
        }
        if (x_mm - 2_100_000).abs() <= 140_000 && (z_mm - 650_000).abs() <= 140_000 {
            return (
                if z_mm < 642_000 {
                    "真州复闸 · 大运河漕运船闸"
                } else if x_mm > 2_108_000 {
                    "两淮盐运司 · 漕盐商埠"
                } else {
                    "扬州二十四桥 · 碧水玉栏"
                },
                false,
            );
        }
        if (x_mm - (-650_000)).abs() <= 145_000 && (z_mm - (-3_900_000)).abs() <= 145_000 {
            return (
                if z_mm < -3_906_000 {
                    "燕云居庸雄关 · 铁甲关城"
                } else if x_mm > -640_000 {
                    "燕云边塞 · 狼烟烽燧台"
                } else {
                    "北境茶马互市 · 战马驿坪"
                },
                false,
            );
        }
        // M71 Wave 3 Capstone Continent Macro-Regions (`广州番坊`, `东岳泰山`)
        if (x_mm - 1_600_000).abs() <= 145_000 && (z_mm - 4_600_000).abs() <= 145_000 {
            return (
                if x_mm < 1_592_000 {
                    "广州怀圣光塔 · 南海航标"
                } else if z_mm > 4_606_000 {
                    "珠江大食蕃舶港 · 乳香码头"
                } else {
                    "广州蕃坊 · 南海波斯香料市"
                },
                false,
            );
        }
        if (x_mm - 3_400_000).abs() <= 145_000 && (z_mm - (-1_500_000)).abs() <= 145_000 {
            return (
                if z_mm < -1_508_000 {
                    "东岳泰山玉皇顶 · 大宋封禅坛"
                } else if z_mm < -1_492_000 {
                    "泰山南天门 · 摩空天街"
                } else {
                    "泰山十八盘 · 登天石阶"
                },
                false,
            );
        }
        // M91 Wave 4 Frontier Continent Macro-Regions (`南岳衡山`, `剑门雄关`, `白帝孤城`)
        if (x_mm - (-400_000)).abs() <= 145_000 && (z_mm - 3_500_000).abs() <= 145_000 {
            return ("南岳衡山 · 岳麓书院坪", false);
        }
        if (x_mm - (-3_600_000)).abs() <= 145_000 && (z_mm - (-200_000)).abs() <= 145_000 {
            return ("剑门雄关 · 蜀道天梯坪", false);
        }
        if (x_mm - (-1_850_000)).abs() <= 145_000 && (z_mm - 2_650_000).abs() <= 145_000 {
            return ("白帝孤城 · 瞿塘夔门台", false);
        }
        // M94 Wave 5A Continent Macro-Regions (`景德镇御窑`, `武昌黄鹤楼`, `庐山白鹿洞`)
        if (x_mm - 3_600_000).abs() <= 145_000 && (z_mm - 2_400_000).abs() <= 145_000 {
            return ("景德镇御窑 · 龙窑青白瓷坪", false);
        }
        if (x_mm - (-400_000)).abs() <= 145_000 && (z_mm - 1_750_000).abs() <= 145_000 {
            return ("武昌黄鹤楼 · 楚钟江汉台", false);
        }
        if (x_mm - 3_400_000).abs() <= 145_000 && (z_mm - 4_200_000).abs() <= 145_000 {
            return ("庐山白鹿洞 · 书院溪桥坪", false);
        }
        // M96 Wave 5B Continent Macro-Regions (`汴河运河大闸`, `沧州御河盐仓`, `庐州茶马驿城`, `自贡卓筒盐井`)
        if (x_mm - 1_450_000).abs() <= 145_000 && (z_mm - (-1_600_000)).abs() <= 145_000 {
            return ("汴河运河大闸 · 漕运水关", false);
        }
        if (x_mm - 1_550_000).abs() <= 145_000 && (z_mm - (-3_750_000)).abs() <= 145_000 {
            return ("沧州御河盐仓 · 铁狮官署", false);
        }
        if (x_mm - 4_100_000).abs() <= 145_000 && (z_mm - 500_000).abs() <= 145_000 {
            return ("庐州茶马驿城 · 徽商官道", false);
        }
        if (x_mm - (-3_400_000)).abs() <= 145_000 && (z_mm - 3_600_000).abs() <= 145_000 {
            return ("自贡卓筒盐井 · 蜀南竹涧", false);
        }
        // V4: Strictly bound all Hero Hub sub-zone predicates within `±248_000 mm`
        // (`HERO_HUB_HALF_M * 1_000`) so outer continent travel never reports `华山` / `武当` / etc.!
        let hub_half_mm = crate::continent_pcg::HERO_HUB_HALF_M * 1_000;
        if x_mm.abs() > hub_half_mm || z_mm.abs() > hub_half_mm {
            return (self.continent_overland_label_zh(x_mm, z_mm), false);
        }
        if (16_000..=94_000).contains(&x_mm) && (-218_000..=-138_000).contains(&z_mm) {
            return (
                if z_mm < -168_000 {
                    "刺桐港 · 福船深水栈桥"
                } else {
                    "泉州刺桐港 · 市舶司海埠"
                },
                false,
            );
        }
        if x_mm <= -166_000 && z_mm >= 112_000 {
            return ("华山玉泉山门 · 青柯古道", false);
        }
        if x_mm >= 164_000 && z_mm >= 112_000 {
            return ("峨眉清音山门 · 九十九道拐", false);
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
        if x_mm <= -82_000 && z_mm <= -68_000 {
            return (
                if z_mm < -152_000 {
                    "凌霄绝顶 · 镇岳天堡"
                } else if z_mm > -86_000 {
                    "听风关驿 · 城门坪"
                } else if z_mm > -102_000 && (-140_000..=-108_000).contains(&x_mm) {
                    "瓮城杀阵"
                } else if x_mm > -96_000 {
                    "东崖潜道 · 暗门机括"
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
        if (5_000..=21_000).contains(&x_mm) && (72_000..=85_000).contains(&z_mm) {
            return ("十里长亭 · 官道茶棚", false);
        }
        if (-34_000..=-6_500).contains(&x_mm) && (49_000..=76_000).contains(&z_mm) {
            return ("杏花桑麻村", false);
        }
        if (-32_000..=32_000).contains(&x_mm) && (87_000..=104_000).contains(&z_mm) {
            return ("翠溪石桥 · 生态官道", false);
        }
        if (-5_500..=5_500).contains(&x_mm) && (44_000..=120_000).contains(&z_mm) {
            return ("青州南驿官道", false);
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

    /// V4: Authentic Northern Song overland location badge outside the `±248 m` Qinghe Hero Hub
    /// and outside the 18 outer macro-city plazas: prioritizes nearby countryside `HeroStampDef`,
    /// then active `ContinentWaygraph` spur / imperial post-roads, then regional macro biome.
    fn continent_overland_label_zh(&self, x_mm: i32, z_mm: i32) -> &'static str {
        let x_m = x_mm as f32 * 0.001;
        let z_m = z_mm as f32 * 0.001;

        // 1. Nearby countryside Hero Stamp (e.g. `翠屏茶寮 · 南驿外亭`, `姑苏烟雨渡 · 运河官津`)
        let (nearest_stamp, stamp_dist_m) = crate::continent_pcg::nearest_regional_stamp(x_m, z_m);
        if nearest_stamp.kind != crate::continent_pcg::StampKind::MacroExpansionRegion
            && stamp_dist_m <= nearest_stamp.plateau_radius_m + 38.0
        {
            return nearest_stamp.name_zh;
        }

        // 2. Active continent spur highway or main N-S / E-W Song Imperial Post-Road
        if let Some(spur) = crate::horizon_waygraph::sample_spur_road(x_m, z_m) {
            let target_reg = crate::horizon_waygraph::continent_waygraph()
                .spurs
                .get(spur.spur_id as usize)
                .and_then(|s| s.target_region);
            return match target_reg {
                Some(WorldRegionId::WuchangYellowCrane) => {
                    if z_m >= 620.0 {
                        "荆湖官道 · 江汉驰道"
                    } else {
                        "江南官道 · 青石驿路"
                    }
                }
                Some(
                    WorldRegionId::LinanWestLake
                    | WorldRegionId::YangzhouCanal
                    | WorldRegionId::JingdezhenKiln
                    | WorldRegionId::LushanWhiteDeer
                    | WorldRegionId::LuzhouTeaPost,
                ) => "江南官道 · 青石驿路",
                Some(WorldRegionId::GuangzhouFanfang | WorldRegionId::HengshanYuelu) => {
                    "岭南湘楚官道 · 梅关驿路"
                }
                Some(
                    WorldRegionId::ChengduBrocade
                    | WorldRegionId::JianmenPass
                    | WorldRegionId::BaidiThreeGorges
                    | WorldRegionId::ZigongSaltWell,
                ) => "蜀道金牛官道 · 秦巴栈道",
                Some(WorldRegionId::DunhuangMogao) => "河西丝路官道 · 阳关古道",
                Some(WorldRegionId::YanyunPass | WorldRegionId::CangzhouSaltGranary) => {
                    "燕云御河官道 · 边关驰道"
                }
                Some(
                    WorldRegionId::LuoyangLongmen
                    | WorldRegionId::BianheCanalLock
                    | WorldRegionId::TaishanAscent,
                ) => "中原汴洛官道 · 皇家御道",
                _ => "大宋官道 · 青石驿路",
            };
        }
        let (road_d, _) = crate::continent_pcg::sample_imperial_road(x_m, z_m);
        if road_d <= 24.0 {
            return if z_m >= 620.0 && (-650.0..=160.0).contains(&x_m) {
                "荆湖官道 · 江汉驰道"
            } else {
                "大宋官道 · 青石驿路"
            };
        }

        // 3. Regional off-road wilderness / macro biome label
        if z_m >= 620.0 && (-680.0..=160.0).contains(&x_m) {
            return "荆湖烟原 · 江汉古道";
        }
        let geo = crate::geology::sample_song_macro_geology(
            self.seed,
            x_m.round() as i32,
            z_m.round() as i32,
        );
        match geo.biome {
            crate::geology::SongMacroBiome::JiangnanAlluvial => "江南水乡 · 烟雨泽国",
            crate::geology::SongMacroBiome::CentralPlainsLoam => "中原沃野 · 汴洛郊原",
            crate::geology::SongMacroBiome::RiverGorge => "大江峡谷 · 激流古渡",
            crate::geology::SongMacroBiome::BambooHighland => "翠微竹岭 · 荆楚丘壑",
            crate::geology::SongMacroBiome::SubalpineConifer => "苍松岭道 · 峻岳林原",
            crate::geology::SongMacroBiome::RedrockBadlands => "丹霞赤壁 · 西陲荒原",
            crate::geology::SongMacroBiome::HexiRainShadowDesert => "河西大漠 · 鸣沙戈壁",
            crate::geology::SongMacroBiome::AlpineSnowPeak => "昆仑雪岭 · 寒峰冰原",
        }
    }

    /// Slides a planar circle `(x_mm, z_mm, radius_mm)` outside walls, canal water, lotus pond,
    /// and intact solid props on `floor_level == 0`. Door leaves are currently non-solid.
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
        self.project_on_floor(
            x_mm,
            z_mm,
            radius_mm,
            floor_level,
            active_building,
            |x_mm, z_mm| {
                for w in &self.walls {
                    if w.floor_level != floor_level {
                        continue;
                    }
                    push_circle_out_of_aabb(
                        x_mm, z_mm, radius_mm, w.min_x, w.max_x, w.min_z, w.max_z,
                    );
                }

                let mut bumped_door = None;
                for (idx, p) in self.props.iter().enumerate() {
                    if p.floor_level == floor_level
                        && p.resolve_walking_circle(x_mm, z_mm, radius_mm, ignore_doors)
                    {
                        bumped_door = Some(idx);
                    }
                }
                // W25-1: Solid structural columns (red tavern & pavilion pillars!) matched by storey.
                for col in &self.columns {
                    if col.floor_level != floor_level {
                        continue;
                    }
                    let cr = col.radius_mm.max(140);
                    push_circle_out_of_disc(x_mm, z_mm, radius_mm, col.x_mm, col.z_mm, cr);
                }
                bumped_door
            },
        )
    }

    // Keep the boundary, obstacle and recovery passes in the same order
    // for individual actor moves and the many probes that build a route.
    fn project_on_floor<T>(
        &self,
        x_mm: &mut i32,
        z_mm: &mut i32,
        radius_mm: i32,
        floor_level: u8,
        active_building: Option<BuildingId>,
        project_solids: impl FnOnce(&mut i32, &mut i32) -> T,
    ) -> T {
        let limit = self.continent_half_extent_mm - radius_mm;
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
            if !on_bridge && !on_pier && (*x_mm).abs() <= Self::CANAL_HALF_LENGTH_MM {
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
            // M36 Rural Song village farmhouse exterior footprint collision
            for fh in &self.rural_farmhouses {
                let hw = fh.width_mm / 2;
                let hd = fh.depth_mm / 2;
                push_circle_out_of_aabb(
                    x_mm,
                    z_mm,
                    radius_mm,
                    fh.x_mm - hw,
                    fh.x_mm + hw,
                    fh.z_mm - hd,
                    fh.z_mm + hd,
                );
            }
            // M36 Woodland creek banks (crossing smoothly over `翠溪石桥`)
            for ck in &self.woodland_creeks {
                let on_creek_bridge =
                    *x_mm >= ck.bridge_min_x + radius_mm && *x_mm <= ck.bridge_max_x - radius_mm;
                if !on_creek_bridge && *x_mm >= ck.min_x && *x_mm <= ck.max_x {
                    push_circle_out_of_aabb(
                        x_mm, z_mm, radius_mm, ck.min_x, ck.max_x, ck.min_z, ck.max_z,
                    );
                }
            }
        } else if let Some(bid) = active_building
            && let Some(b) = self.buildings.iter().find(|b| b.id == bid)
        {
            // Keep actors safely within the upper-storey gallery/terrace guardrails!
            let inset = if floor_level >= 2 { 1_250 } else { 420 };
            *x_mm = (*x_mm).clamp(b.min_x + inset + radius_mm, b.max_x - inset - radius_mm);
            *z_mm = (*z_mm).clamp(b.min_z + inset + radius_mm, b.max_z - inset - radius_mm);
        }

        let contact = project_solids(x_mm, z_mm);
        if floor_level == 0 {
            self.resolve_continent_overland_collision(x_mm, z_mm, radius_mm);
            let elev = self.ground_height_mm(*x_mm, *z_mm);
            self.resolve_scene_extra_obstacles_floor0(x_mm, z_mm, radius_mm, elev);
            self.resolve_macro_interior_collision(x_mm, z_mm, radius_mm, elev);
            self.recover_market_position(x_mm, z_mm, radius_mm, 0);
        }
        contact
    }

    /// W25-1: Single-source solid collision against non-market `stalls` (4 corner timber posts),
    /// non-market `trees` (trunks), non-market `promenade_lamps`, and `static_obstacles`
    /// (Hongqiao deck lamp posts, unconditional Qinghe tavern hearth & vault, Zhouqiao/Bianjing/
    /// Suzhou/Windcliff/Wudang hero props). Returns `true` if any penetration was resolved.
    pub fn resolve_scene_extra_obstacles_floor0(
        &self,
        x_mm: &mut i32,
        z_mm: &mut i32,
        radius_mm: i32,
        cur_elev_mm: i32,
    ) -> bool {
        let orig = (*x_mm, *z_mm);
        for obs in &self.static_obstacles {
            if obs.base_y_mm > 400 && (cur_elev_mm - obs.base_y_mm).abs() > 1_500 {
                continue;
            }
            if *x_mm + radius_mm < obs.min_x
                || *x_mm - radius_mm > obs.max_x
                || *z_mm + radius_mm < obs.min_z
                || *z_mm - radius_mm > obs.max_z
            {
                continue;
            }
            push_circle_out_of_aabb(
                x_mm, z_mm, radius_mm, obs.min_x, obs.max_x, obs.min_z, obs.max_z,
            );
        }
        for st in &self.stalls {
            if Self::has_market_posts(st.x_mm, st.z_mm) {
                continue;
            }
            let max_dx = st.half_w_mm + radius_mm + 200;
            let max_dz = st.half_d_mm + radius_mm + 200;
            if (*x_mm - st.x_mm).abs() > max_dx || (*z_mm - st.z_mm).abs() > max_dz {
                continue;
            }
            let px = st.half_w_mm * 92 / 100;
            let pz = st.half_d_mm * 88 / 100;
            for &(ox, oz) in &[(-px, -pz), (px, -pz), (-px, pz), (px, pz)] {
                push_circle_out_of_disc(x_mm, z_mm, radius_mm, st.x_mm + ox, st.z_mm + oz, 120);
            }
        }
        for t in &self.trees {
            if crate::qinghe::on_market(t.x_mm, t.z_mm) {
                continue;
            }
            let tr = (t.scale_bps * 24 / 1_000).clamp(180, 380);
            if (*x_mm - t.x_mm).abs() > tr + radius_mm || (*z_mm - t.z_mm).abs() > tr + radius_mm {
                continue;
            }
            push_circle_out_of_disc(x_mm, z_mm, radius_mm, t.x_mm, t.z_mm, tr);
        }
        for l in &self.promenade_lamps {
            if crate::qinghe::on_market(l.x_mm, l.z_mm) {
                continue;
            }
            if (*x_mm - l.x_mm).abs() > 160 + radius_mm || (*z_mm - l.z_mm).abs() > 160 + radius_mm
            {
                continue;
            }
            push_circle_out_of_disc(x_mm, z_mm, radius_mm, l.x_mm, l.z_mm, 140);
        }
        (*x_mm, *z_mm) != orig
    }

    /// W25-1: Emits every floor-0 solid obstacle box (`columns`, non-market `stalls` posts,
    /// non-market `trees`, non-market `promenade_lamps`, `static_obstacles`) so AEGIS crowd
    /// avoidance, boss arenas, and fast spatial grids share a single source of truth.
    pub fn for_each_extra_solid_box_floor0(&self, mut f: impl FnMut(i32, i32, i32, i32)) {
        for col in &self.columns {
            if col.floor_level != 0 {
                continue;
            }
            let r = col.radius_mm.max(140);
            f(col.x_mm - r, col.x_mm + r, col.z_mm - r, col.z_mm + r);
        }
        for obs in &self.static_obstacles {
            if obs.base_y_mm <= 400 {
                f(obs.min_x, obs.max_x, obs.min_z, obs.max_z);
            }
        }
        for st in &self.stalls {
            if Self::has_market_posts(st.x_mm, st.z_mm) {
                continue;
            }
            let px = st.half_w_mm * 92 / 100;
            let pz = st.half_d_mm * 88 / 100;
            for &(ox, oz) in &[(-px, -pz), (px, -pz), (-px, pz), (px, pz)] {
                let cx = st.x_mm + ox;
                let cz = st.z_mm + oz;
                f(cx - 120, cx + 120, cz - 120, cz + 120);
            }
        }
        for t in &self.trees {
            if crate::qinghe::on_market(t.x_mm, t.z_mm) {
                continue;
            }
            let tr = (t.scale_bps * 24 / 1_000).clamp(180, 380);
            f(t.x_mm - tr, t.x_mm + tr, t.z_mm - tr, t.z_mm + tr);
        }
        for l in &self.promenade_lamps {
            if crate::qinghe::on_market(l.x_mm, l.z_mm) {
                continue;
            }
            f(l.x_mm - 140, l.x_mm + 140, l.z_mm - 140, l.z_mm + 140);
        }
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

impl PropDef {
    /// Half-width and half-depth for the walking broad phase, in millimetres.
    /// The static index includes damaged and destroyed props so that restoring
    /// one cannot leave a hole. Live projection checks destruction separately.
    #[inline]
    pub fn walking_extents_mm(&self) -> Option<[i32; 2]> {
        if !self.kind.is_solid() || crate::qinghe::StreetGeometry::owns(self) {
            return None;
        }
        if self.kind == PropKind::DoorLeaf {
            return Some([self.width_mm / 2, self.depth_mm / 2 + 120]);
        }
        (self.y_mm <= i32::from(self.floor_level) * 3_450 + 400).then(|| [self.kind.radius_mm(); 2])
    }

    /// A route probe always passes doors and borrows the scene only while
    /// building the graph, so destroyed props can be excluded up front.
    pub(crate) fn blocks_route(&self) -> bool {
        !self.is_destroyed && self.kind != PropKind::DoorLeaf && self.walking_extents_mm().is_some()
    }

    /// Resolve one same-floor candidate in scene order. Returns whether the
    /// circle touched a solid door, including when permitted to pass through.
    /// Current DoorLeaf props are non-solid and never trigger this contact.
    #[inline]
    pub fn resolve_walking_circle(
        &self,
        x: &mut i32,
        z: &mut i32,
        radius: i32,
        pass_doors: bool,
    ) -> bool {
        if self.is_destroyed {
            return false;
        }
        let Some([hw, hd]) = self.walking_extents_mm() else {
            return false;
        };
        if self.kind != PropKind::DoorLeaf {
            push_circle_out_of_prop(x, z, radius, self.x_mm, self.z_mm, hw);
            return false;
        }
        if *x + radius <= self.x_mm - hw
            || *x - radius >= self.x_mm + hw
            || *z + radius <= self.z_mm - hd
            || *z - radius >= self.z_mm + hd
        {
            return false;
        }
        if !pass_doors {
            let depth = self.depth_mm / 2;
            push_circle_out_of_aabb(
                x,
                z,
                radius,
                self.x_mm - hw,
                self.x_mm + hw,
                self.z_mm - depth,
                self.z_mm + depth,
            );
        }
        true
    }
}

#[inline]
pub(crate) fn push_circle_out_of_prop(x: &mut i32, z: &mut i32, r: i32, px: i32, pz: i32, pr: i32) {
    let limit = r + pr;
    if x.abs_diff(px) >= limit.unsigned_abs() {
        return;
    }
    let dx = *x - px;
    let dz = *z - pz;
    let d2 = i64::from(dx) * i64::from(dx) + i64::from(dz) * i64::from(dz);
    if d2 < i64::from(limit) * i64::from(limit) {
        let d = jianghu_core::isqrt_u64(d2 as u64) as i32;
        let push = limit - d;
        if d > 0 {
            *x += (dx * push) / d;
            *z += (dz * push) / d;
        } else {
            *x += push;
        }
    }
}

/// Slide a circle out of an axis-aligned box in millimetres. When the
/// centre is inside, equal distances prefer min X, max X, min Z, then max Z.
/// Callers supply ordered world bounds and a nonnegative character radius.
#[inline]
pub fn push_circle_out_of_aabb(
    cx: &mut i32,
    cz: &mut i32,
    r: i32,
    min_x: i32,
    max_x: i32,
    min_z: i32,
    max_z: i32,
) {
    let qx = (*cx).clamp(min_x, max_x);
    if cx.abs_diff(qx) >= r.unsigned_abs() {
        return;
    }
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

/// Pure-integer circle-vs-disc separation pushing `(cx, cz)` strictly clear of `(ox, oz)` by `r + orad`.
/// Returns `true` if a penetration existed and was resolved.
#[inline]
pub fn push_circle_out_of_disc(
    cx: &mut i32,
    cz: &mut i32,
    r: i32,
    ox: i32,
    oz: i32,
    orad: i32,
) -> bool {
    let min_dist = r + orad;
    let dx = *cx - ox;
    let dz = *cz - oz;
    if dx.abs() >= min_dist || dz.abs() >= min_dist {
        return false;
    }
    let d2 = i64::from(dx) * i64::from(dx) + i64::from(dz) * i64::from(dz);
    let min2 = i64::from(min_dist) * i64::from(min_dist);
    if d2 >= min2 {
        return false;
    }
    if d2 > 0 {
        let d = jianghu_core::isqrt_u64(d2 as u64).max(1) as i32;
        let push = min_dist - d;
        *cx += (i64::from(dx) * i64::from(push) / i64::from(d)) as i32
            + if dx != 0 { dx.signum() } else { 0 };
        *cz += (i64::from(dz) * i64::from(push) / i64::from(d)) as i32
            + if dz != 0 { dz.signum() } else { 0 };
    } else {
        *cz += min_dist;
    }
    true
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
                max_x: -34_000,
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
                id: "district.qinghe.residential_ward",
                name_zh: "安居坊",
                min_x: -26_500,
                max_x: 64_000,
                min_z: -40_000,
                max_z: -21_500,
                policy: DistrictPolicy {
                    allow_heavy_carts: false,
                    pedestrian_priority: true,
                    curfew_night_watch: true,
                    artisan_smoke_tier: 0,
                    six_doors_response_bps: 8_500,
                    market_density_bps: 2_500,
                },
            },
            DistrictDef {
                id: "district.qinghe.wazi_theater",
                name_zh: "瓦舍戏坊",
                min_x: 37_200,
                max_x: 64_000,
                min_z: 29_500,
                max_z: 60_000,
                policy: DistrictPolicy {
                    allow_heavy_carts: false,
                    pedestrian_priority: true,
                    curfew_night_watch: false,
                    artisan_smoke_tier: 0,
                    six_doors_response_bps: 7_500,
                    market_density_bps: 6_500,
                },
            },
            DistrictDef {
                id: "district.qinghe.south_residential",
                name_zh: "南岸民居坊",
                min_x: -54_000,
                max_x: -35_500,
                min_z: 21_500,
                max_z: 49_500,
                policy: DistrictPolicy {
                    allow_heavy_carts: false,
                    pedestrian_priority: true,
                    curfew_night_watch: true,
                    artisan_smoke_tier: 0,
                    six_doors_response_bps: 7_500,
                    market_density_bps: 2_500,
                },
            },
            DistrictDef {
                id: "district.qinghe.watermill_granary",
                name_zh: "水磨仓坊",
                min_x: -33_500,
                max_x: -15_500,
                min_z: 21_000,
                max_z: 33_500,
                policy: DistrictPolicy {
                    allow_heavy_carts: true,
                    pedestrian_priority: false,
                    curfew_night_watch: false,
                    artisan_smoke_tier: 1,
                    six_doors_response_bps: 6_500,
                    market_density_bps: 5_500,
                },
            },
            DistrictDef {
                id: "district.qinghe.qixia_garden",
                name_zh: "栖霞园林",
                min_x: 5_800,
                max_x: 37_200,
                min_z: 22_000,
                max_z: 66_500,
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
                min_z: -21_500,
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
                min_z: -21_500,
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

    /// Deterministic ground elevation matching the central arched *Hongqiao* rainbow bridge camber
    /// and the continuous Region 8 (`祁连大漠 · 沧浪雪峰`) geomorphological heightfield.
    #[inline]
    pub fn ground_height_mm(&self, x_mm: i32, z_mm: i32) -> i32 {
        if crate::linan::SITE.contains(x_mm, z_mm) {
            if !crate::linan::CAUSEWAY.rect.contains(x_mm, z_mm)
                && let Some(my) = self.macro_interior_plinth_elev_mm(x_mm, z_mm)
            {
                return my;
            }
            return crate::linan::support(x_mm, z_mm).map_or(crate::linan::BED_Y, |s| s.y_mm);
        }
        if let Some(gy) = self.geo_field.sample_height_mm(x_mm, z_mm) {
            return gy;
        }
        if (-7_000..=-1_800).contains(&x_mm) && (11_250..=20_150).contains(&z_mm) {
            let dy = i64::from(z_mm - 15_700).abs().min(4_450);
            let span = 4_450i64;
            let num = (span * span - dy * dy) * 1_560;
            return 115 + (num / (span * span)) as i32;
        }
        // W25-1: Timber canal bridges (`190 mm` deck + smooth `400 mm` approach ramps)
        if (11_200..=20_200).contains(&z_mm) {
            for br in &self.bridges {
                if br.is_timber && (br.min_x..=br.max_x).contains(&x_mm) {
                    if (11_600..=19_800).contains(&z_mm) {
                        return 190;
                    }
                    let ramp = if z_mm < 11_600 {
                        (z_mm - 11_200).clamp(0, 400)
                    } else {
                        (20_200 - z_mm).clamp(0, 400)
                    };
                    return (190 * ramp) / 400;
                }
            }
        }
        // W25-1: Timber canal mooring piers (`120 mm` deck)
        if (11_500..=20_000).contains(&z_mm) {
            for pier in &self.piers {
                if (pier.min_x..=pier.max_x).contains(&x_mm)
                    && (pier.min_z..=pier.max_z).contains(&z_mm)
                {
                    return 120;
                }
            }
        }
        if let Some(cy) = self.creek_bridge_height_mm(x_mm, z_mm) {
            return cy;
        }
        if let Some(my) = self.macro_interior_plinth_elev_mm(x_mm, z_mm) {
            return my;
        }
        if x_mm.abs() > crate::continent_pcg::HERO_HUB_HALF_M * 1_000
            || z_mm.abs() > crate::continent_pcg::HERO_HUB_HALF_M * 1_000
        {
            let mut h = crate::continent_pcg::sample_continent_ground_height_mm(
                self.seed,
                x_mm as f32 * 0.001,
                z_mm as f32 * 0.001,
            );
            if let Some(by) = self.continent_bridge_height_mm(x_mm, z_mm) {
                h = h.max(by);
            }
            return h;
        }
        // W25-1: Lowland 1F indoor floor slabs (`y_mm`, e.g. `50 mm` for Qinghe/Suzhou/Bianjing halls)
        if self.building_containing(x_mm, z_mm).is_some() {
            let mut best_slab = 0i32;
            for f in &self.floors {
                if f.floor_level == 0
                    && f.y_mm > best_slab
                    && f.y_mm <= 250
                    && x_mm >= f.min_x
                    && x_mm <= f.max_x
                    && z_mm >= f.min_z
                    && z_mm <= f.max_z
                {
                    best_slab = f.y_mm;
                }
            }
            if best_slab > 0 {
                return best_slab;
            }
        }
        0
    }

    /// M114 / B4: Pure-integer stone-arch highway bridge deck + approach ramp elevation (`mm`).
    #[inline]
    pub fn continent_bridge_height_mm(&self, x_mm: i32, z_mm: i32) -> Option<i32> {
        let mut best: Option<i32> = None;
        for b in &self.continent_bridges {
            if (x_mm - b.center_x_mm).abs() > b.length_mm + b.ramp_mm + b.half_width_mm
                || (z_mm - b.center_z_mm).abs() > b.length_mm + b.ramp_mm + b.half_width_mm
            {
                continue;
            }
            if let Some(y) = b.sample_deck_height_mm(x_mm, z_mm) {
                best = Some(best.map_or(y, |cur| cur.max(y)));
            }
        }
        best
    }

    /// Returns `true` when an actor circle of `radius_mm` at `(x_mm, z_mm)` stands on a stone-arch highway bridge.
    #[inline]
    pub fn is_on_continent_bridge(&self, x_mm: i32, z_mm: i32, radius_mm: i32) -> bool {
        self.continent_bridges.iter().any(|b| {
            (x_mm - b.center_x_mm).abs() <= b.length_mm + b.ramp_mm + b.half_width_mm
                && (z_mm - b.center_z_mm).abs() <= b.length_mm + b.ramp_mm + b.half_width_mm
                && b.covers_walkable_mm(x_mm, z_mm, radius_mm)
        })
    }

    /// M114 / B7: Deterministic $O(1)$ continent chunk structure AABB & unbridged-river walkability collision.
    pub fn resolve_continent_overland_collision(
        &self,
        x_mm: &mut i32,
        z_mm: &mut i32,
        radius_mm: i32,
    ) {
        let hub_half_mm = crate::continent_pcg::HERO_HUB_HALF_M * 1_000;
        if x_mm.abs() <= hub_half_mm && z_mm.abs() <= hub_half_mm {
            return;
        }
        if crate::linan::SITE.contains(*x_mm, *z_mm) || self.geo_field.contains_mm(*x_mm, *z_mm) {
            return;
        }

        // 1. O(1) Ring 0/1 procedural structure AABB collision across the active 24 m chunk (& immediate border neighbor)
        let chunk_mm = crate::continent_pcg::CONTINENT_CHUNK_M * 1_000;
        let cx0 = (*x_mm - radius_mm - 3_800).div_euclid(chunk_mm);
        let cx1 = (*x_mm + radius_mm + 3_800).div_euclid(chunk_mm);
        let cz0 = (*z_mm - radius_mm - 3_800).div_euclid(chunk_mm);
        let cz1 = (*z_mm + radius_mm + 3_800).div_euclid(chunk_mm);
        for cz in cz0..=cz1 {
            for cx in cx0..=cx1 {
                for aabb in
                    crate::continent_pcg::continent_chunk_structure_aabbs_mm(self.seed, cx, cz)
                {
                    push_circle_out_of_aabb(
                        x_mm, z_mm, radius_mm, aabb[0], aabb[1], aabb[2], aabb[3],
                    );
                }
            }
        }

        // 2. O(1) Unbridged incised river walkability guard (skipped on macro city pads & stone-arch highway bridges)
        let x_m = *x_mm as f32 * 0.001;
        let z_m = *z_mm as f32 * 0.001;
        if crate::continent_pcg::macro_expansion_pad_elev(x_m, z_m).is_some()
            || self.is_on_continent_bridge(*x_mm, *z_mm, radius_mm)
        {
            return;
        }
        let geo = crate::geology::sample_song_macro_geology(
            self.seed,
            x_m.round() as i32,
            z_m.round() as i32,
        );
        if geo.is_water {
            const BANK_PROBES_MM: &[(i32, i32)] = &[
                (2_000, 0),
                (-2_000, 0),
                (0, 2_000),
                (0, -2_000),
                (2_000, 2_000),
                (-2_000, 2_000),
                (2_000, -2_000),
                (-2_000, -2_000),
                (5_000, 0),
                (-5_000, 0),
                (0, 5_000),
                (0, -5_000),
                (5_000, 5_000),
                (-5_000, 5_000),
                (5_000, -5_000),
                (-5_000, -5_000),
                (10_000, 0),
                (-10_000, 0),
                (0, 10_000),
                (0, -10_000),
            ];
            for &(ox, oz) in BANK_PROBES_MM {
                let px = *x_mm + ox;
                let pz = *z_mm + oz;
                let pgeo = crate::geology::sample_song_macro_geology(
                    self.seed,
                    (px as f32 * 0.001).round() as i32,
                    (pz as f32 * 0.001).round() as i32,
                );
                if !pgeo.is_water || self.is_on_continent_bridge(px, pz, radius_mm) {
                    *x_mm = px;
                    *z_mm = pz;
                    break;
                }
            }
        }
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
        let main_d = (d * 30) / 100;
        let wing_w = (w * 25) / 100;
        let wing_z0 = min_z + main_d + 2_250;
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
        // 1. M3 multi-wing walled *heyuan* compounds (M115 upgrades the 3 inner residential/watermill
        //    plots into walkable cutaway buildings and shifts the east artisan heyuan cleanly to
        //    `[66..82, -35.5..-22.2]` to open Artisan Lane for `锦绣织染布庄`!)
        self.add_heyuan_compound(
            66_000,
            82_000,
            -35_500,
            -22_200,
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
        // Southwest shell compound (-53.0..-37.6, 23.4..35.6) upgraded in W20-3 to playable 2-storey South-Bank residences (`南岸合院民居` & `南岸麦田居`)!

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
            -52_000, -41_200, -28_000, -19_400, -7_575, 1_400, 10_149, 17_150, 29_200, 38_400,
            49_200,
        ];
        for (i, &lx) in lamp_xs.iter().enumerate() {
            let hero_zone = (-22_000..=32_000).contains(&lx);
            self.promenade_lamps.push(PromenadeLampDef {
                x_mm: lx,
                z_mm: if [-7_575, 1_400, 10_149].contains(&lx) {
                    11_440
                } else {
                    10_920
                },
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

        // 5. Sweeping curved stone-curbed scenic park & meadow promenades (breaking strict grid lines;
        //    routed cleanly along the 2.0 m lane between `清河水磨粮仓` and `清泉混堂 · 公共浴堂`!)
        self.add_curved_path(
            (-7_500, 26_200),
            (-12_800, 33_000),
            (-32_000, 33_000),
            14,
            1_750,
            15,
            true,
        );
        self.add_curved_path(
            (-12_800, 33_000),
            (-12_200, 38_200),
            (-12_800, 42_600),
            6,
            1_550,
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
            (25_500, 10_820, 0),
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
        // Split north stockade wall cleanly around the 4.8 m North Breach Gate (`x: -36.4..-31.6 m`)
        // leading seamlessly onto the hidden path to `清河古墓 · 玄甲地宫` (`-34.0, -40.8 m`)!
        self.push_raid_wall(-42_800, -36_400, -37_000, -36_100, 1_850);
        self.push_raid_wall(-31_600, -25_200, -37_000, -36_100, 1_850);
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
        // Walkable interior timber staircase along north wall (`x: -6.95..-2.55 m, z: -12.05..-10.25 m`,
        // run = 4.40 m, rise = 3.45 m -> ergonomic 38.1° slope <= 38.5°, ascending +X, reaching top landing at `-2.55 m`)
        self.stairs.push(StairDef {
            building_id: inn,
            min_x: -6_950,
            max_x: -2_550,
            min_z: -12_050,
            max_z: -10_250,
            from_floor: 0,
            to_floor: 1,
            base_y_mm: 50,
            top_y_mm: fy1 + 50,
            ascend_axis: 0,
        });
        // 2F rooms (`二楼 · 临江雅阁` + 2 partitioned private 2-bed inn suites: `客栈北卧房` & `客栈南卧房`)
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
            name_zh: "二楼 · 客栈北卧房",
            min_x: -1_200,
            max_x: 6_000,
            min_z: -12_500,
            max_z: -6_000,
        });
        self.upper_rooms.push(UpperRoomDef {
            building_id: inn,
            floor_level: 1,
            name_zh: "二楼 · 客栈南卧房",
            min_x: -1_200,
            max_x: 6_000,
            min_z: -6_000,
            max_z: 500,
        });
        // 2F walkable floor slabs split cleanly around stairwell (`x: -7.05..-2.45, z: -12.25..-10.1`)
        self.floor_on(
            inn,
            1,
            -11_800,
            -7_050,
            -12_250,
            -10_100,
            fy1 + 50,
            FloorStyle::OakParlorPlank,
        );
        self.floor_on(
            inn,
            1,
            -2_450,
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
        // 2F interior guest-wing corridor wall (`x = -1_200`) with TWO separate 2.2 m private doorways
        // (North suite `-9.4..-7.2`, South suite `-4.8..-2.6`) + solid E-W suite divider wall at `z = -6_000`!
        self.wall_on(
            Some(inn),
            1,
            fy1,
            -1_340,
            -1_060,
            -12_180,
            -9_400,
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
            -7_200,
            -4_800,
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
            -2_600,
            180,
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
            -1_060,
            5_680,
            -6_110,
            -5_890,
            2_750,
            true,
            true,
            false,
            false,
            false,
        );
        // 2F columns (north row clears shifted `-6.95..-2.55 m` stairwell opening)
        for &cx in &[-11_850, -7_150, -1_200, 5_850] {
            self.column_on(inn, 1, fy1, cx, -12_300, h2 + 80, 155, false);
        }
        for &cx in &[-11_850, -6_200, -1_200, 5_850] {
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
        // 2F North Private Inn Suite (`二楼 · 客栈北卧房`, 2 beds) + South Private Inn Suite (`二楼 · 客栈南卧房`, 2 beds)
        for &bz in &[-10_400, -7_600, -4_600, -1_800] {
            self.prop_sized_on(
                Some(inn),
                1,
                PropKind::InnBed,
                4_400,
                bz,
                fy1 + 52,
                0,
                2_000,
                1_500,
            );
        }
        self.prop_sized_on(
            Some(inn),
            1,
            PropKind::InkScreen,
            2_100,
            -10_400,
            fy1 + 52,
            16_384,
            1_850,
            150,
        );
        self.prop_on(inn, 1, PropKind::WashBasinStand, 400, -10_800, fy1 + 52, 0);
        self.prop_on(inn, 1, PropKind::BronzeBrazier, 1_200, -7_400, fy1 + 52, 0);
        self.prop_on(inn, 1, PropKind::TeaTable, 1_600, -3_200, fy1 + 52, 0);
        self.prop_on(inn, 1, PropKind::WoodBench, 450, -3_200, fy1 + 52, 16_384);
        self.prop_on(inn, 1, PropKind::BronzeBrazier, 1_200, -1_400, fy1 + 52, 0);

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
            min_x: 12_200,
            max_x: 26_600,
            min_z: 55_200,
            max_z: 64_200,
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
            z_mm: 15_400,
            yaw_u16: 1_200,
            phase: 1.4,
        });
        self.boats.push(BoatDef {
            x_mm: 63_400,
            z_mm: 15_450,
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
                x_mm: crate::qinghe::layout::WAYPOST.0,
                z_mm: crate::qinghe::layout::WAYPOST.1,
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
            min_x: 83_200,
            max_x: 100_800,
            min_z: 73_200,
            max_z: 88_800,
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
        // Imperial boulevard avenue maples, ginkgos, symmetrical market canopies & curb lanterns (M66)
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
        // M66: Cohesive Northern Song architectural curb bays lining Bianjing Imperial Boulevard (`汴京御街`, 9.2 m clear avenue!)
        for &(px, pz, yaw) in &[
            (106_000, 97_200, 49_152u16),
            (116_000, 97_200, 16_384),
            (106_000, 114_800, 49_152),
            (116_000, 114_800, 16_384),
        ] {
            self.prop(None, PropKind::MarketParasol, px, pz, 24, yaw);
        }
        for &(ax, az, yaw) in &[
            (105_400, 99_600, 8_192u16),
            (116_600, 99_600, 57_344),
            (105_400, 112_800, 24_576),
            (116_600, 112_800, 40_960),
        ] {
            self.prop(None, PropKind::AmphoraCluster, ax, az, 24, yaw);
        }
        for &(lx, lz) in &[
            (106_200, 91_200),
            (115_800, 91_200),
            (106_200, 106_800),
            (115_800, 106_800),
            (106_200, 118_800),
            (115_800, 118_800),
        ] {
            self.prop(None, PropKind::StoneLantern, lx, lz, 24, 0);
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
            style: FloorStyle::FortressAshlar,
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
            style: FloorStyle::FortressAshlar,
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
        // 2F North Wall split with a 4 m sky-bridge portal (`x: -126..-122 m`) leading onto `凌霄飞虹桥`!
        self.wall_on(
            Some(keep_id),
            1,
            ky1,
            -136_000,
            -126_000,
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
            -122_000,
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
            -128_200,
            -109_200,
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
            style: FloorStyle::JadeMarbleDais,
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

    /// M24: Region 8 (`祁连大漠 · 沧浪雪峰`) — real-geomorphology continuous terrain, ecology,
    /// Silk Road oasis caravan waypost, and exposed canyon mineral strata.
    fn apply_m24_qilian_wilds(&mut self, rng: &mut RngService) {
        self.arena_half_extent_mm = 246_000;
        let (field, geo_trees, geo_cover, geo_rocks) =
            GeoTerrainField::generate(2401, rng.stream(RngStreamId::World));
        self.geo_field = field;
        self.trees.extend(geo_trees);
        self.ground_cover.extend(geo_cover);
        self.rocks.extend(geo_rocks);

        // Region 8 Waypost: `月牙关驿` — Western Silk Road caravan entry looking toward dunes, river gorge & snowpeak
        self.wayposts.push(WaypostDef {
            region: WorldRegionId::QilianWilds,
            name_zh: "月牙关驿",
            x_mm: 128_000,
            z_mm: -72_000,
        });

        // Oasis & Waypost caravan props strictly grounded to the continuous geological surface
        let oasis_x = (GEO_OASIS_CX_M * 1000.0) as i32;
        let oasis_z = (GEO_OASIS_CZ_M * 1000.0) as i32;
        for &(kind, px, pz, yaw) in &[
            (PropKind::BronzeBrazier, 125_400, -70_600, 0u16),
            (PropKind::StoneLantern, 130_600, -70_600, 0),
            (PropKind::TimberCrate, 125_800, -74_200, 4_200),
            (PropKind::CargoBale, 127_200, -74_600, 12_000),
            (
                PropKind::BronzeBrazier,
                oasis_x - 10_500,
                oasis_z + 3_200,
                0,
            ),
            (PropKind::TeaTable, oasis_x - 12_200, oasis_z + 1_600, 2_100),
            (
                PropKind::TimberCrate,
                oasis_x - 13_400,
                oasis_z + 4_100,
                9_000,
            ),
            (PropKind::StoneLantern, oasis_x - 9_600, oasis_z - 5_400, 0),
        ] {
            let py = self.geo_field.sample_height_mm(px, pz).unwrap_or(0);
            self.prop(None, kind, px, pz, py, yaw);
        }
        // Warm beacon lights at Silk Road waypost & Desert Crescent Oasis camp
        let base_prop = self.props.len().saturating_sub(4) as u16;
        for (i, &(lx, lz)) in [(128_000, -71_000), (oasis_x - 10_500, oasis_z + 3_200)]
            .iter()
            .enumerate()
        {
            let ly = self.geo_field.sample_height_mm(lx, lz).unwrap_or(0) + 1_850;
            self.lights.push(LanternLightDef {
                prop_id: base_prop.saturating_add(i as u16),
                x_mm: lx,
                z_mm: lz,
                y_mm: ly,
                rgb: [1.0, 0.72, 0.36],
                intensity: 34_000.0,
                range_m: 14.0,
            });
        }

        // Exposed geological ore seams along the incised river cut-bank & sandstone yardang foot
        for &(mat_u8, ox, oz) in &[
            (6u8, 154_000, -98_000),  // ColdIronOre on canyon scree slope
            (7u8, 140_000, -56_000),  // CinnabarOre at red-sandstone Yardang base
            (2u8, 174_000, -124_000), // PurpleReishi in montane conifer forest
        ] {
            let id = self.resource_nodes.len() as u8;
            let oy = self.geo_field.sample_height_mm(ox, oz).unwrap_or(0);
            self.resource_nodes.push(ResourceNodeDef {
                id,
                material_u8: mat_u8,
                region: WorldRegionId::QilianWilds,
                x_mm: ox,
                z_mm: oz,
                y_mm: oy,
            });
        }

        // 11th Treasure Chest (`6★ 传世` Silk Road Desert Oasis Reliquary)
        let chest_id = self.chests.len() as u8;
        self.chests.push(ChestDef {
            id: chest_id,
            provenance_zh: "祁连月牙泉",
            label_zh: "驼铃古道秘宝匣",
            x_mm: oasis_x - 11_200,
            z_mm: oasis_z - 1_200,
            yaw_u16: 0,
            min_stars: 6,
            is_imperial: true,
        });
    }

    /// M29/M30: Stormveil-grade multi-room interior partitioning across Windcliff Inner Keep,
    /// monumental tiered Peak Castle Acropolis (`凌霄绝顶 · 镇岳天堡`, rising `8.4 → 12.2 → 15.65 → 22.4 m`),
    /// interactive fortress mechanisms (pressure plates, wall turrets, signal beacons/bells),
    /// Region 8 Silk Road Caravanserai, sculpted Blender GLB furnishings, and expanded flora/materials.
    #[allow(clippy::too_many_lines)]
    fn apply_m29_peak_fortress_and_content(&mut self) {
        let t = 340;
        let pt = 220;
        let fh = 3_450;

        // =========================================================================
        // A. STORMVEIL MULTI-ROOM INTERIOR PARTITIONING INSIDE `听风主堡` (1F / 2F / 3F)
        // =========================================================================
        if let Some(keep_id) = self
            .buildings
            .iter()
            .find(|b| b.name_zh == "听风主堡 · 镇关大殿")
            .map(|b| b.id)
        {
            let ky0 = 4_600;
            let ky1 = ky0 + fh;
            let ky2 = ky0 + fh * 2;

            // --- 1F Rooms (4 distinct chambers: West Armory, Central Vestibule, East Kitchen, North Stair Corridor) ---
            self.rooms.push(RoomDef {
                building_id: keep_id,
                name_zh: "一层西 · 铁甲军械库",
                min_x: -136_000,
                max_x: -127_200,
                min_z: -119_000,
                max_z: -106_000,
            });
            self.rooms.push(RoomDef {
                building_id: keep_id,
                name_zh: "一层东 · 偏殿膳房",
                min_x: -120_800,
                max_x: -112_000,
                min_z: -119_000,
                max_z: -106_000,
            });
            self.rooms.push(RoomDef {
                building_id: keep_id,
                name_zh: "一层北 · 北廊暗梯间",
                min_x: -136_000,
                max_x: -112_000,
                min_z: -124_000,
                max_z: -119_000,
            });
            // Quarry-stone flooring inlays inside Armory & Kitchen
            self.floor_on(
                keep_id,
                0,
                -135_600,
                -127_400,
                -118_800,
                -106_400,
                ky0 + 58,
                FloorStyle::QuarryHallStone,
            );
            self.floor_on(
                keep_id,
                0,
                -120_600,
                -112_400,
                -118_800,
                -106_400,
                ky0 + 58,
                FloorStyle::QuarryHallStone,
            );
            // 1F interior partition walls with generous 2.8 m connecting archways
            for &px in &[-127_200, -120_800] {
                self.wall_on(
                    Some(keep_id),
                    0,
                    ky0,
                    px,
                    px + pt,
                    -119_000,
                    -114_200,
                    fh,
                    false,
                    true,
                    false,
                    false,
                    false,
                );
                self.wall_on(
                    Some(keep_id),
                    0,
                    ky0,
                    px,
                    px + pt,
                    -111_200,
                    -106_300,
                    fh,
                    false,
                    true,
                    false,
                    false,
                    false,
                );
            }
            // North corridor screen partition leaving central 4 m entry into North Stair Hall
            self.wall_on(
                Some(keep_id),
                0,
                ky0,
                -135_600,
                -126_200,
                -119_000,
                -119_000 + pt,
                fh,
                false,
                true,
                false,
                false,
                false,
            );
            self.wall_on(
                Some(keep_id),
                0,
                ky0,
                -121_800,
                -112_400,
                -119_000,
                -119_000 + pt,
                fh,
                false,
                true,
                false,
                false,
                false,
            );
            // Rich 1F furnishings: Garrison Kitchen Banquet Table & Hearth, Armory Props, Stupa Braziers
            self.prop_on(
                keep_id,
                0,
                PropKind::BanquetTable,
                -116_400,
                -113_800,
                ky0 + 58,
                0,
            );
            self.prop_on(
                keep_id,
                0,
                PropKind::AlchemyFurnace,
                -114_200,
                -117_200,
                ky0 + 58,
                0,
            );
            self.prop_on(
                keep_id,
                0,
                PropKind::WineVat,
                -118_600,
                -108_400,
                ky0 + 58,
                0,
            );
            self.prop_on(
                keep_id,
                0,
                PropKind::StoneStupaBrazier,
                -124_000,
                -110_200,
                ky0 + 55,
                0,
            );
            self.prop_on(
                keep_id,
                0,
                PropKind::ScrollBookshelf,
                -131_600,
                -108_200,
                ky0 + 58,
                0,
            );
            // 1F Counterweight Pressure Plate (`id=0`) in North Corridor unlocking Main Barbican Shortcut!
            self.pressure_plates.push(PressurePlateDef {
                id: 0,
                building_id: Some(keep_id),
                floor_level: 0,
                label_zh: "镇关踏石掣",
                x_mm: -124_000,
                z_mm: -121_400,
                y_mm: ky0 + 58,
                target_gate_id: 2,
            });

            // --- 2F Rooms (West Scroll Library, Central War Council Parquet, East Captain Quarters) ---
            self.upper_rooms.push(UpperRoomDef {
                building_id: keep_id,
                floor_level: 1,
                name_zh: "二层西 · 藏经密阁",
                min_x: -136_000,
                max_x: -127_200,
                min_z: -119_000,
                max_z: -106_000,
            });
            self.upper_rooms.push(UpperRoomDef {
                building_id: keep_id,
                floor_level: 1,
                name_zh: "二层东 · 偏将卧房",
                min_x: -120_800,
                max_x: -112_000,
                min_z: -119_000,
                max_z: -106_000,
            });
            self.floor_on(
                keep_id,
                1,
                -127_200,
                -120_800,
                -119_000,
                -106_400,
                ky1 + 58,
                FloorStyle::ImperialParquet,
            );
            for &px in &[-127_200, -120_800] {
                self.wall_on(
                    Some(keep_id),
                    1,
                    ky1,
                    px,
                    px + pt,
                    -118_800,
                    -114_400,
                    fh,
                    false,
                    true,
                    false,
                    false,
                    false,
                );
                self.wall_on(
                    Some(keep_id),
                    1,
                    ky1,
                    px,
                    px + pt,
                    -111_400,
                    -106_300,
                    fh,
                    false,
                    true,
                    false,
                    false,
                    false,
                );
            }
            // 2F Library bookshelves, Guqin table, Captain's bed & War Council banquet map table
            self.prop_on(
                keep_id,
                1,
                PropKind::ScrollBookshelf,
                -134_200,
                -116_600,
                ky1 + 58,
                16_384,
            );
            self.prop_on(
                keep_id,
                1,
                PropKind::ScrollBookshelf,
                -134_200,
                -113_400,
                ky1 + 58,
                16_384,
            );
            self.prop_on(
                keep_id,
                1,
                PropKind::GuqinStand,
                -130_400,
                -109_200,
                ky1 + 58,
                0,
            );
            self.prop_on(
                keep_id,
                1,
                PropKind::BanquetTable,
                -124_000,
                -112_200,
                ky1 + 58,
                0,
            );
            self.prop_on(
                keep_id,
                1,
                PropKind::InnBed,
                -115_200,
                -109_200,
                ky1 + 58,
                0,
            );
            self.prop_on(
                keep_id,
                1,
                PropKind::ApothecaryCabinet,
                -114_800,
                -117_200,
                ky1 + 58,
                32_768,
            );

            // --- 3F Rooms (Alchemical Observatory + Belfry Crown) ---
            self.upper_rooms.push(UpperRoomDef {
                building_id: keep_id,
                floor_level: 2,
                name_zh: "三层西 · 星象丹室",
                min_x: -134_600,
                max_x: -124_000,
                min_z: -122_800,
                max_z: -107_400,
            });
            self.upper_rooms.push(UpperRoomDef {
                building_id: keep_id,
                floor_level: 2,
                name_zh: "三层东 · 观澜钟楼台",
                min_x: -124_000,
                max_x: -113_400,
                min_z: -122_800,
                max_z: -107_400,
            });
            self.prop_on(
                keep_id,
                2,
                PropKind::AlchemyFurnace,
                -130_600,
                -115_200,
                ky2 + 55,
                0,
            );
            self.prop_on(
                keep_id,
                2,
                PropKind::ScrollBookshelf,
                -133_000,
                -119_800,
                ky2 + 55,
                0,
            );
            self.prop_on(
                keep_id,
                2,
                PropKind::BronzeBellStand,
                -117_200,
                -115_000,
                ky2 + 55,
                0,
            );
            self.signal_beacons.push(SignalBeaconDef {
                id: 0,
                label_zh: "摘云镇关古钟",
                x_mm: -117_200,
                z_mm: -115_000,
                y_mm: ky2 + 55,
                is_bell: true,
            });
        }

        // =========================================================================
        // B. STORMVEIL ROUTE D: FLYING SKY-BRIDGE (`凌霄飞虹桥`) + EAST CLIFF POSTERN (`东崖潜道`)
        // =========================================================================
        // Elevated timber sky-bridge connecting 2F Keep North Portal (`y=8.1 m`) straight onto `8.4 m` Summit Arena!
        self.terrain_platforms.push(TerrainPlatformDef {
            id: 10,
            name_zh: "凌霄飞虹桥",
            region: WorldRegionId::WindcliffCitadel,
            min_x: -127_000,
            max_x: -121_000,
            min_z: -128_200,
            max_z: -123_800,
            top_y_mm: 8_300,
            style: FloorStyle::BridgeTimber,
            is_mountain_cliff: false,
        });
        // Hidden East Cliff Postern Ledge (`y = 4.6 m`) wrapping outside East Battlement toward Peak Flank
        self.terrain_platforms.push(TerrainPlatformDef {
            id: 11,
            name_zh: "听风 · 东崖潜道",
            region: WorldRegionId::WindcliffCitadel,
            min_x: -96_000,
            max_x: -86_500,
            min_z: -146_000,
            max_z: -108_000,
            top_y_mm: 4_600,
            style: FloorStyle::FortressAshlar,
            is_mountain_cliff: true,
        });
        // East Flank Steep Stone Stair rising from `东崖潜道` (`4.6 m`) onto `听风绝顶` (`8.4 m`)
        self.terrain_ramps.push(TerrainRampDef {
            id: 7,
            min_x: -97_500,
            max_x: -91_500,
            min_z: -148_500,
            max_z: -142_000,
            base_y_mm: 4_600,
            top_y_mm: 8_400,
            ascend_axis: 1, // Climb -X onto east side of Summit Arena
            step_count: 14,
        });
        // Disabling Winch Lever (`id=3`, `东崖机括掣`) atop East Cliff Postern: disarms turrets + unseals Peak Vault!
        self.maze_levers.push(MazeLeverDef {
            id: 3,
            building_id: 250,
            label_zh: "东崖机括掣",
            x_mm: -91_200,
            z_mm: -122_000,
            y_mm: 4_600,
        });
        // Cyclical Wall Crossbow/Flame Defense Turrets guarding the West Cliff & East Postern flanks
        self.wall_turrets.push(WallTurretDef {
            id: 0,
            label_zh: "西城连弩机",
            x_mm: -141_200,
            z_mm: -108_000,
            y_mm: 5_400,
            dir_x: -1,
            dir_z: 0,
            range_mm: 10_500,
            period_ticks: 150,
            disable_lever_id: 2,
        });
        self.wall_turrets.push(WallTurretDef {
            id: 1,
            label_zh: "东崖烈焰机",
            x_mm: -95_200,
            z_mm: -130_000,
            y_mm: 5_400,
            dir_x: 1,
            dir_z: 0,
            range_mm: 9_200,
            period_ticks: 135,
            disable_lever_id: 3,
        });

        // =========================================================================
        // C. MONUMENTAL PEAK CASTLE ACROPOLIS (`凌霄绝顶 · 镇岳天堡`, `12.2 → 15.65 → 22.4 m`!)
        // =========================================================================
        let py0 = 12_200;
        let py1 = py0 + fh; // 15_650 mm (2F Sky Observatory!)
        self.terrain_platforms.push(TerrainPlatformDef {
            id: 12,
            name_zh: "凌霄绝顶 · 镇岳天堡台",
            region: WorldRegionId::WindcliffCitadel,
            min_x: -152_000,
            max_x: -96_000,
            min_z: -184_000,
            max_z: -152_000,
            top_y_mm: py0,
            style: FloorStyle::JadeMarbleDais,
            is_mountain_cliff: true,
        });
        // Twin Grand Ceremonial Peak Stairs ascending from `8.4 m` Summit Arena up to `12.2 m` Peak Acropolis!
        self.terrain_ramps.push(TerrainRampDef {
            id: 8,
            min_x: -143_000,
            max_x: -136_000,
            min_z: -154_000,
            max_z: -148_000,
            base_y_mm: 8_400,
            top_y_mm: py0,
            ascend_axis: 3, // Climb -Z up West Imperial Stair
            step_count: 14,
        });
        self.terrain_ramps.push(TerrainRampDef {
            id: 9,
            min_x: -112_000,
            max_x: -105_000,
            min_z: -154_000,
            max_z: -148_000,
            base_y_mm: 8_400,
            top_y_mm: py0,
            ascend_axis: 3, // Climb -Z up East Imperial Stair
            step_count: 14,
        });

        // Flagship 2-Storey Cutaway Peak Castle Throne Keep: `凌霄宝殿 · 镇岳王庭`
        let peak_id = self
            .buildings
            .iter()
            .map(|b| b.id)
            .max()
            .map_or(0, |m| m.saturating_add(1));
        self.buildings.push(BuildingDef {
            id: peak_id,
            name_zh: "凌霄宝殿 · 镇岳王庭",
            district_zh: "听风悬城",
            banner_text: "凌霄铁关",
            min_x: -140_000,
            max_x: -108_000,
            min_z: -178_000,
            max_z: -158_000,
            wall_height_mm: fh,
            ridge_height_mm: 10_400,
            has_upper_gallery: true,
            is_background_shell: false,
            use_slate_roof: true,
            has_forge_hearth: false,
            roof_tint: [0.18, 0.22, 0.28], // Deep dark-jade iron imperial tiles
            plaster_tint: [0.80, 0.77, 0.72],
            trim_tint: [0.68, 0.16, 0.12],
        });
        // 1F Peak Throne Keep Rooms (4 Stormveil-partitioned regal rooms)
        self.rooms.push(RoomDef {
            building_id: peak_id,
            name_zh: "凌霄王座大殿",
            min_x: -131_000,
            max_x: -117_000,
            min_z: -178_000,
            max_z: -158_000,
        });
        self.rooms.push(RoomDef {
            building_id: peak_id,
            name_zh: "西偏 · 镇关秘宝库",
            min_x: -140_000,
            max_x: -131_000,
            min_z: -178_000,
            max_z: -158_000,
        });
        self.rooms.push(RoomDef {
            building_id: peak_id,
            name_zh: "东偏 · 紫微丹书阁",
            min_x: -117_000,
            max_x: -108_000,
            min_z: -178_000,
            max_z: -158_000,
        });
        // Floors: Imperial Parquet throne carpet + Quarry Vault + Jade Dais
        self.floor_on(
            peak_id,
            0,
            -139_800,
            -108_200,
            -177_800,
            -158_200,
            py0 + 50,
            FloorStyle::JadeMarbleDais,
        );
        self.floor_on(
            peak_id,
            0,
            -130_600,
            -117_400,
            -176_800,
            -159_200,
            py0 + 58,
            FloorStyle::ImperialParquet,
        );
        self.floor_on(
            peak_id,
            0,
            -139_600,
            -131_200,
            -177_400,
            -158_600,
            py0 + 58,
            FloorStyle::QuarryHallStone,
        );
        // Outer walls of 1F Peak Keep (wide 4.8 m ceremonial south gate `x: -126.4..-121.6 m`)
        self.wall_on(
            Some(peak_id),
            0,
            py0,
            -140_000,
            -108_000,
            -178_000,
            -178_000 + t,
            fh,
            false,
            false,
            true,
            false,
            false,
        );
        self.wall_on(
            Some(peak_id),
            0,
            py0,
            -140_000,
            -140_000 + t,
            -178_000,
            -158_000,
            fh,
            false,
            false,
            true,
            false,
            false,
        );
        self.wall_on(
            Some(peak_id),
            0,
            py0,
            -108_000 - t,
            -108_000,
            -178_000,
            -158_000,
            fh,
            true,
            false,
            true,
            false,
            false,
        );
        self.wall_on(
            Some(peak_id),
            0,
            py0,
            -140_000,
            -126_400,
            -158_000 - t,
            -158_000,
            fh,
            true,
            false,
            true,
            false,
            false,
        );
        self.wall_on(
            Some(peak_id),
            0,
            py0,
            -121_600,
            -108_000,
            -158_000 - t,
            -158_000,
            fh,
            true,
            false,
            true,
            false,
            false,
        );
        // Interior partitions separating West Treasure Vault & East Alchemy Study from Central Throne Hall
        for &px in &[-131_000, -117_000] {
            self.wall_on(
                Some(peak_id),
                0,
                py0,
                px,
                px + pt,
                -177_600,
                -169_500,
                fh,
                false,
                true,
                false,
                false,
                false,
            );
            self.wall_on(
                Some(peak_id),
                0,
                py0,
                px,
                px + pt,
                -166_200,
                -158_400,
                fh,
                false,
                true,
                false,
                false,
                false,
            );
        }
        // Monumental colonnade pillars inside `凌霄宝殿`
        for &cx in &[-139_400, -130_600, -124_000, -117_400, -108_600] {
            self.column_on(peak_id, 0, py0, cx, -177_400, fh + 90, 210, false);
            self.column_on(peak_id, 0, py0, cx, -158_600, fh + 90, 210, true);
        }
        // Sealed Iron Portcullis Gate (`id=3`) guarding West Treasure Vault (`x: -131_000, z: -169_500..-166_200`)
        self.maze_gates.push(MazeGateDef {
            id: 3,
            building_id: peak_id,
            min_x: -131_200,
            max_x: -130_600,
            min_z: -169_500,
            max_z: -166_200,
            height_mm: 3_000,
        });
        // Pressure Plate (`id=1`) in front of Throne Dais unlocking West Treasure Vault!
        self.pressure_plates.push(PressurePlateDef {
            id: 1,
            building_id: Some(peak_id),
            floor_level: 0,
            label_zh: "玉阶龙纹踏板",
            x_mm: -124_000,
            z_mm: -166_500,
            y_mm: py0 + 60,
            target_gate_id: 3,
        });
        // 1F Peak Throne Hall Centerpiece Furnishings (ALL 8 sculpted Blender GLB types featured!)
        self.prop_on(
            peak_id,
            0,
            PropKind::ImperialThrone,
            -124_000,
            -174_600,
            py0 + 60,
            0,
        );
        self.prop_on(
            peak_id,
            0,
            PropKind::StoneStupaBrazier,
            -128_200,
            -171_400,
            py0 + 60,
            0,
        );
        self.prop_on(
            peak_id,
            0,
            PropKind::StoneStupaBrazier,
            -119_800,
            -171_400,
            py0 + 60,
            0,
        );
        self.prop_on(
            peak_id,
            0,
            PropKind::BanquetTable,
            -124_000,
            -162_800,
            py0 + 60,
            0,
        );
        self.prop_on(
            peak_id,
            0,
            PropKind::AlchemyFurnace,
            -112_600,
            -172_500,
            py0 + 55,
            0,
        );
        self.prop_on(
            peak_id,
            0,
            PropKind::ScrollBookshelf,
            -110_000,
            -168_000,
            py0 + 55,
            49_152,
        );
        self.prop_on(
            peak_id,
            0,
            PropKind::GuqinStand,
            -113_400,
            -162_400,
            py0 + 55,
            0,
        );
        self.prop_on(
            peak_id,
            0,
            PropKind::WeaponRack,
            -136_800,
            -162_600,
            py0 + 55,
            16_384,
        );
        self.prop_on(
            peak_id,
            0,
            PropKind::BronzeBellStand,
            -135_600,
            -174_000,
            py0 + 55,
            0,
        );
        // 12th Imperial Treasure Chest inside Peak West Vault (`凌霄天堡龙玺匣`)!
        let peak_chest_id = self.chests.len() as u8;
        self.chests.push(ChestDef {
            id: peak_chest_id,
            provenance_zh: "听风凌霄堡",
            label_zh: "凌霄天堡龙玺匣",
            x_mm: -136_200,
            z_mm: -168_000,
            yaw_u16: 0,
            min_stars: 6,
            is_imperial: true,
        });
        // Interior stair from 1F Peak Throne Hall up to 2F Sky Observatory (`摘星望岳楼`)
        self.stairs.push(StairDef {
            building_id: peak_id,
            min_x: -115_200,
            max_x: -110_600,
            min_z: -176_200,
            max_z: -174_200,
            from_floor: 0,
            to_floor: 1,
            base_y_mm: py0 + 55,
            top_y_mm: py1 + 55,
            ascend_axis: 1, // Climb -X onto 2F gallery
        });
        // 2F Peak Castle Sky Observatory (`二层 · 摘星望岳楼`, `y = 15.70 m`!)
        self.upper_rooms.push(UpperRoomDef {
            building_id: peak_id,
            floor_level: 1,
            name_zh: "二层 · 摘星望岳楼",
            min_x: -138_400,
            max_x: -109_600,
            min_z: -176_400,
            max_z: -159_600,
        });
        self.floor_on(
            peak_id,
            1,
            -138_400,
            -109_600,
            -173_800,
            -159_600,
            py1 + 50,
            FloorStyle::ImperialParquet,
        );
        self.floor_on(
            peak_id,
            1,
            -138_400,
            -115_400,
            -176_400,
            -173_800,
            py1 + 50,
            FloorStyle::ImperialParquet,
        );
        let h_peak2 = 3_150;
        self.wall_on(
            Some(peak_id),
            1,
            py1,
            -138_400,
            -109_600,
            -176_400,
            -176_400 + t,
            h_peak2,
            false,
            false,
            true,
            false,
            false,
        );
        self.wall_on(
            Some(peak_id),
            1,
            py1,
            -138_400,
            -138_400 + t,
            -176_400,
            -159_600,
            h_peak2,
            false,
            false,
            true,
            false,
            false,
        );
        self.wall_on(
            Some(peak_id),
            1,
            py1,
            -138_400,
            -109_600,
            -159_600 - t,
            -159_600,
            h_peak2,
            true,
            false,
            true,
            false,
            false,
        );
        self.wall_on(
            Some(peak_id),
            1,
            py1,
            -109_600 - t,
            -109_600,
            -176_400,
            -159_600,
            h_peak2,
            true,
            false,
            true,
            false,
            false,
        );
        self.prop_on(
            peak_id,
            1,
            PropKind::BronzeBellStand,
            -124_000,
            -166_000,
            py1 + 55,
            0,
        );
        self.prop_on(
            peak_id,
            1,
            PropKind::ScrollBookshelf,
            -134_000,
            -171_000,
            py1 + 55,
            0,
        );
        self.prop_on(
            peak_id,
            1,
            PropKind::GuqinStand,
            -115_000,
            -164_000,
            py1 + 55,
            0,
        );
        // Outdoor Peak Acropolis Rampart Siege Ballistas (clear of corner pavilions!), Stupa Beacons, Signal Fire & Cliff Cypresses!
        for &(bx, bz, yaw) in &[
            (-130_500, -153_800, 32_768u16), // West of Peak Center looking over Summit Stairs
            (-117_500, -153_800, 32_768u16), // East of Peak Center looking over Summit Stairs
            (-137_000, -130_500, 32_768u16), // Summit Arena NW flank ballista
            (-111_000, -130_500, 32_768u16), // Summit Arena NE flank ballista
        ] {
            let y_b = if bz < -152_000 { py0 } else { 8_400 };
            self.prop(None, PropKind::SiegeBallista, bx, bz, y_b, yaw);
        }
        // Rich Stormveil interior accents inside `凌霄宝殿` 1F & 2F (throne ink screens, extra scroll cases, tea tables, jars)
        self.prop_sized_on(
            Some(peak_id),
            0,
            PropKind::InkScreen,
            -124_000,
            -176_800,
            py0 + 60,
            0,
            3_600,
            180,
        );
        self.prop_on(
            peak_id,
            0,
            PropKind::ScrollBookshelf,
            -110_000,
            -163_200,
            py0 + 55,
            49_152,
        );
        self.prop_on(
            peak_id,
            0,
            PropKind::TeaTable,
            -113_600,
            -167_500,
            py0 + 55,
            0,
        );
        self.prop_on(
            peak_id,
            0,
            PropKind::WineJar,
            -120_800,
            -162_200,
            py0 + 60,
            0,
        );
        self.prop_on(
            peak_id,
            0,
            PropKind::WineJar,
            -127_200,
            -162_200,
            py0 + 60,
            0,
        );
        self.prop_on(
            peak_id,
            0,
            PropKind::TimberCrate,
            -138_200,
            -172_800,
            py0 + 55,
            8_000,
        );
        self.prop_on(
            peak_id,
            0,
            PropKind::CargoBale,
            -138_000,
            -165_200,
            py0 + 55,
            4_000,
        );
        self.prop_on(
            peak_id,
            1,
            PropKind::BanquetTable,
            -124_000,
            -171_500,
            py1 + 55,
            0,
        );
        self.prop_on(
            peak_id,
            1,
            PropKind::AlchemyFurnace,
            -133_500,
            -163_200,
            py1 + 55,
            0,
        );
        self.prop_on(
            peak_id,
            1,
            PropKind::StoneStupaBrazier,
            -115_200,
            -171_200,
            py1 + 55,
            0,
        );
        self.prop_sized_on(
            Some(peak_id),
            1,
            PropKind::InkScreen,
            -124_000,
            -174_600,
            py1 + 55,
            0,
            2_800,
            160,
        );
        // Stormveil garrison staging clutter across Outer Gatehouse Courtyard (`ultra_00`), Ramparts & Summit Forecourt!
        for &(kind, px, pz, py, yaw) in &[
            (PropKind::MerchantCart, -133_500, -78_200, 34, 4_096u16),
            (PropKind::TimberCrate, -130_200, -81_500, 34, 1_500),
            (PropKind::CargoBale, -128_800, -82_200, 34, 12_000),
            (PropKind::WeaponRack, -116_800, -80_600, 34, 16_384),
            (PropKind::WarDrum, -118_500, -76_800, 34, 0),
            (PropKind::StoneStupaBrazier, -131_000, -73_500, 34, 0),
            (PropKind::StoneStupaBrazier, -117_000, -73_500, 34, 0),
            (PropKind::TimberCrate, -114_500, -78_800, 34, 9_500),
            (PropKind::PowderKeg, -129_200, -76_400, 34, 0),
            (PropKind::WeaponRack, -147_500, -138_000, 8_400, 16_384),
            (PropKind::TimberCrate, -148_500, -143_000, 8_400, 6_000),
            (PropKind::CargoBale, -100_500, -142_000, 8_400, 14_000),
            (PropKind::StoneStupaBrazier, -133_500, -138_500, 8_400, 0),
            (PropKind::StoneStupaBrazier, -114_500, -138_500, 8_400, 0),
        ] {
            self.prop(None, kind, px, pz, py, yaw);
        }
        // Rugged cliff-face granite boulders grounding Windcliff & Peak Fortress walls into the mountain crags!
        for &(rx, rz, rsc, ryaw) in &[
            (-154_500, -79_000, 14_500, 3_200u16),
            (-155_800, -102_000, 16_800, 18_400),
            (-156_200, -130_000, 18_200, 29_100),
            (-155_400, -162_000, 19_500, 41_200),
            (-92_400, -79_500, 14_800, 8_900),
            (-91_200, -106_000, 16_200, 22_000),
            (-90_400, -156_000, 18_800, 51_400),
            (-136_000, -71_500, 11_800, 11_000),
            (-112_000, -71_500, 12_200, 34_000),
        ] {
            self.rocks.push(RockDef {
                x_mm: rx,
                z_mm: rz,
                scale_bps: rsc,
                yaw_u16: ryaw,
                is_taihu: false,
            });
        }
        for &(bx, bz) in &[
            (-145_500, -166_000),
            (-102_500, -166_000),
            (-132_000, -154_500),
            (-116_000, -154_500),
        ] {
            self.prop(None, PropKind::StoneStupaBrazier, bx, bz, py0, 0);
        }
        // Summit Frontier Wolf-Smoke Signal Beacon (`凌霄烽火狼烟台`) on NE Peak Bastion
        self.signal_beacons.push(SignalBeaconDef {
            id: 1,
            label_zh: "凌霄烽火狼烟台",
            x_mm: -102_500,
            z_mm: -166_000,
            y_mm: py0,
            is_bell: false,
        });
        // Warm imperial torchlight washing across Peak Castle facade & throne room
        let base_lp = self.props.len().saturating_sub(4) as u16;
        for (i, &(lx, ly, lz, inten)) in [
            (-124_000, py0 + 2_600, -168_000, 95_000.0f32),
            (-145_500, py0 + 2_400, -166_000, 62_000.0),
            (-102_500, py0 + 2_400, -166_000, 62_000.0),
            (-124_000, py1 + 2_400, -166_000, 72_000.0),
        ]
        .iter()
        .enumerate()
        {
            self.lights.push(LanternLightDef {
                prop_id: base_lp.saturating_add(i as u16),
                x_mm: lx,
                y_mm: ly,
                z_mm: lz,
                rgb: [1.0, 0.72, 0.36],
                intensity: inten,
                range_m: 18.0,
            });
        }
        // Gnarled Cliff Cypresses gripping Windcliff & Peak Fortress mountain crags
        for &(tx, tz) in &[
            (-156_000, -158_000),
            (-157_500, -176_000),
            (-91_500, -158_000),
            (-90_500, -175_000),
            (-146_000, -187_000),
            (-104_000, -187_000),
            (-124_000, -189_000),
            (-84_000, -124_000),
        ] {
            self.trees.push(TreeDef {
                x_mm: tx,
                z_mm: tz,
                scale_bps: 12_800,
                kind: TreeKind::CliffCypress,
            });
        }

        // =========================================================================
        // D. REGION 8 SILK ROAD CARAVANSERAI (`月牙泉 · 驼帮客栈`) + NEW BOTANY & MATERIALS
        // =========================================================================
        let inn_id = self
            .buildings
            .iter()
            .map(|b| b.id)
            .max()
            .map_or(0, |m| m.saturating_add(1));
        let inn_y = self
            .geo_field
            .sample_height_mm(168_000, -61_500)
            .unwrap_or(2_050);
        self.buildings.push(BuildingDef {
            id: inn_id,
            name_zh: "月牙泉 · 驼帮客栈",
            district_zh: "祁连大漠",
            banner_text: "大漠驼帮栈",
            min_x: 162_000,
            max_x: 174_000,
            min_z: -66_000,
            max_z: -57_000,
            wall_height_mm: 3_250,
            ridge_height_mm: 5_400,
            has_upper_gallery: false,
            is_background_shell: false,
            use_slate_roof: false,
            has_forge_hearth: false,
            roof_tint: [0.58, 0.44, 0.30], // Sun-baked Silk Road ochre clay roof tiles
            plaster_tint: [0.78, 0.68, 0.54], // Rammed-earth desert adobe walls
            trim_tint: [0.52, 0.24, 0.14],
        });
        self.rooms.push(RoomDef {
            building_id: inn_id,
            name_zh: "驼帮茶饭堂",
            min_x: 162_000,
            max_x: 168_800,
            min_z: -66_000,
            max_z: -57_000,
        });
        self.rooms.push(RoomDef {
            building_id: inn_id,
            name_zh: "西域商旅舍",
            min_x: 168_800,
            max_x: 174_000,
            min_z: -66_000,
            max_z: -57_000,
        });
        self.floor_on(
            inn_id,
            0,
            162_200,
            173_800,
            -65_800,
            -57_200,
            inn_y + 50,
            FloorStyle::QuarryHallStone,
        );
        self.wall_on(
            Some(inn_id),
            0,
            inn_y,
            162_000,
            174_000,
            -66_000,
            -66_000 + t,
            3_250,
            false,
            false,
            true,
            false,
            false,
        );
        self.wall_on(
            Some(inn_id),
            0,
            inn_y,
            162_000,
            162_000 + t,
            -66_000,
            -57_000,
            3_250,
            false,
            false,
            true,
            false,
            false,
        );
        self.wall_on(
            Some(inn_id),
            0,
            inn_y,
            174_000 - t,
            174_000,
            -66_000,
            -57_000,
            3_250,
            true,
            false,
            true,
            false,
            false,
        );
        self.wall_on(
            Some(inn_id),
            0,
            inn_y,
            162_000,
            166_400,
            -57_000 - t,
            -57_000,
            3_250,
            true,
            false,
            true,
            false,
            false,
        );
        self.wall_on(
            Some(inn_id),
            0,
            inn_y,
            169_400,
            174_000,
            -57_000 - t,
            -57_000,
            3_250,
            true,
            false,
            true,
            false,
            false,
        );
        // Interior partition separating tavern hall from desert guest bedroom
        self.wall_on(
            Some(inn_id),
            0,
            inn_y,
            168_800,
            168_800 + pt,
            -65_600,
            -62_200,
            3_250,
            false,
            true,
            false,
            false,
            false,
        );
        self.prop_on(
            inn_id,
            0,
            PropKind::BanquetTable,
            165_200,
            -61_400,
            inn_y + 55,
            0,
        );
        self.prop_on(
            inn_id,
            0,
            PropKind::AlchemyFurnace,
            163_600,
            -64_400,
            inn_y + 55,
            0,
        );
        self.prop_on(inn_id, 0, PropKind::InnBed, 171_600, -63_000, inn_y + 55, 0);
        self.prop_on(
            inn_id,
            0,
            PropKind::ScrollBookshelf,
            171_800,
            -59_200,
            inn_y + 55,
            49_152,
        );
        self.prop(
            None,
            PropKind::StoneStupaBrazier,
            167_800,
            -55_400,
            self.geo_field
                .sample_height_mm(167_800, -55_400)
                .unwrap_or(inn_y),
            0,
        );
        self.prop(
            None,
            PropKind::MerchantCart,
            164_200,
            -54_800,
            self.geo_field
                .sample_height_mm(164_200, -54_800)
                .unwrap_or(inn_y),
            6_000,
        );
        for &(tx, tz) in &[(176_800, -64_500), (177_200, -56_200), (160_200, -65_000)] {
            self.trees.push(TreeDef {
                x_mm: tx,
                z_mm: tz,
                scale_bps: 11_400,
                kind: TreeKind::HuYangPoplar,
            });
        }

        // =========================================================================
        // E. MODULAR CONTENT ENRICHMENT ACROSS QINGHE, QIXIA, WUDANG & BIANJING
        // =========================================================================
        // Qinghe Winehouse 1F feast table + Qixia Academy Guqin & Bookshelf + Peach Blossoms
        self.prop(Some(0), PropKind::BanquetTable, -2_200, -1_800, 50, 0);
        self.prop(None, PropKind::GuqinStand, 18_500, 44_200, 40, 0);
        self.prop(None, PropKind::ScrollBookshelf, 24_200, 50_600, 40, 0);
        self.prop(None, PropKind::StoneStupaBrazier, -124_000, -79_000, 34, 0);
        self.prop(None, PropKind::BronzeBellStand, -110_000, 88_000, 10_850, 0);
        for &(tx, tz) in &[
            (13_400, 34_800),
            (28_600, 38_200),
            (-18_500, 21_500),
            (103_000, 82_000),
        ] {
            self.trees.push(TreeDef {
                x_mm: tx,
                z_mm: tz,
                scale_bps: 10_600,
                kind: TreeKind::PeachBlossom,
            });
        }
        // New harvestable regional specialty resource nodes (`material_u8`: 8..13)
        for &(mat_u8, reg, nx, nz, ny_override) in &[
            (8u8, WorldRegionId::QilianWilds, 186_000, -142_000, -1), // SnowLotus on alpine ridge
            (9u8, WorldRegionId::QilianWilds, 146_000, -68_000, -1),  // CamelDate at Desert Oasis
            (10u8, WorldRegionId::QilianWilds, 134_000, -75_000, -1), // MuttonCut near Silk Road Camp
            (11u8, WorldRegionId::WudangPeak, -102_000, 66_000, 4_200), // LongjingTea on Wudang terraces
            (
                12u8,
                WorldRegionId::WindcliffCitadel,
                -148_000,
                -168_000,
                py0,
            ), // StarIronShard atop Peak Castle
            (
                13u8,
                WorldRegionId::WindcliffCitadel,
                -91_000,
                -114_000,
                4_600,
            ), // AmberResin along East Cliff Postern
        ] {
            let id = self.resource_nodes.len() as u8;
            let oy = if ny_override >= 0 {
                ny_override
            } else {
                self.geo_field.sample_height_mm(nx, nz).unwrap_or(0)
            };
            self.resource_nodes.push(ResourceNodeDef {
                id,
                material_u8: mat_u8,
                region: reg,
                x_mm: nx,
                z_mm: nz,
                y_mm: oy,
            });
        }
    }

    /// M32 — Region 9: `姑苏桃花坞 · 醉仙楼坊` (Epic Fab-Inspired Jiangnan 3-Tiered Grand Pavilion Plaza).
    #[allow(clippy::too_many_lines)]
    fn apply_m32_suzhou_peach_terrace(&mut self) {
        self.districts.push(DistrictDef {
            id: "district.suzhou.peach_terrace",
            name_zh: "姑苏桃花坞 · 醉仙楼坊",
            min_x: -60_000,
            max_x: 60_000,
            min_z: 108_000,
            max_z: 206_000,
            policy: DistrictPolicy {
                allow_heavy_carts: true,
                pedestrian_priority: true,
                curfew_night_watch: false,
                artisan_smoke_tier: 1,
                six_doors_response_bps: 7_800,
                market_density_bps: 9_600,
            },
        });

        self.wayposts.push(WaypostDef {
            region: WorldRegionId::SuzhouPeachTerrace,
            name_zh: "醉仙渡驿",
            x_mm: 0,
            z_mm: 177_000,
        });

        self.floors.push(FloorZone {
            building_id: None,
            floor_level: 0,
            min_x: -36_000,
            max_x: 36_000,
            min_z: 122_000,
            max_z: 186_000,
            y_mm: 24,
            style: FloorStyle::MossyPlazaFlagstone,
        });
        self.floors.push(FloorZone {
            building_id: None,
            floor_level: 0,
            min_x: -14_500,
            max_x: 14_500,
            min_z: 129_000,
            max_z: 152_000,
            y_mm: 48,
            style: FloorStyle::CourtyardStone,
        });
        self.floors.push(FloorZone {
            building_id: None,
            floor_level: 0,
            min_x: -54_000,
            max_x: -36_000,
            min_z: 152_000,
            max_z: 194_000,
            y_mm: 14,
            style: FloorStyle::ManicuredLawn,
        });
        self.floors.push(FloorZone {
            building_id: None,
            floor_level: 0,
            min_x: -14_000,
            max_x: 14_000,
            min_z: 186_000,
            max_z: 196_000,
            y_mm: 20,
            style: FloorStyle::ClaySettsLane,
        });

        // 1. Flagship 3-tiered walkable cutaway grand pavilion: `醉仙楼 · 三层飞檐主阁`
        let main_bid = self.buildings.len() as BuildingId;
        self.buildings.push(BuildingDef {
            id: main_bid,
            name_zh: "醉仙楼 · 三层飞檐主阁",
            district_zh: "姑苏桃花坞",
            banner_text: "醉仙楼 · 姑苏名阁",
            min_x: -11_500,
            max_x: 11_500,
            min_z: 132_000,
            max_z: 148_000,
            wall_height_mm: 3_680,
            ridge_height_mm: 12_800,
            has_upper_gallery: true,
            is_background_shell: false,
            use_slate_roof: true,
            has_forge_hearth: false,
            roof_tint: [0.22, 0.24, 0.28],
            plaster_tint: [0.90, 0.87, 0.81],
            trim_tint: [0.54, 0.16, 0.12],
        });
        for (fl, fy, style) in [
            (0u8, 60i32, FloorStyle::ImperialParquet),
            (1u8, 3_500i32, FloorStyle::ImperialParquet),
            (2u8, 6_950i32, FloorStyle::OakParlorPlank),
        ] {
            self.floors.push(FloorZone {
                building_id: Some(main_bid),
                floor_level: fl,
                min_x: -11_500,
                max_x: 11_500,
                min_z: 132_000,
                max_z: 148_000,
                y_mm: fy,
                style,
            });
        }
        self.wall(
            Some(main_bid),
            -11_500,
            11_500,
            132_000,
            132_450,
            3_480,
            false,
            false,
            true,
            false,
            false,
        );
        self.wall(
            Some(main_bid),
            -11_500,
            -11_050,
            132_000,
            148_000,
            3_480,
            false,
            false,
            true,
            false,
            false,
        );
        self.wall(
            Some(main_bid),
            11_050,
            11_500,
            132_000,
            148_000,
            3_480,
            false,
            false,
            true,
            false,
            false,
        );
        self.wall(
            Some(main_bid),
            -11_500,
            -2_800,
            147_550,
            148_000,
            3_480,
            true,
            false,
            true,
            false,
            false,
        );
        self.wall(
            Some(main_bid),
            2_800,
            11_500,
            147_550,
            148_000,
            3_480,
            true,
            false,
            true,
            false,
            false,
        );
        for (fl, base_y, inset_x, inset_z) in
            [(1u8, 3_500i32, 0i32, 0i32), (2u8, 6_950i32, 1_200, 900)]
        {
            let lx = -11_500 + inset_x;
            let rx = 11_500 - inset_x;
            let nz = 132_000 + inset_z;
            let sz = 148_000 - inset_z;
            for &(x0, x1, z0, z1, front) in &[
                (lx, rx, nz, nz + 420, false),
                (lx, lx + 420, nz, sz, false),
                (rx - 420, rx, nz, sz, false),
                (lx, rx, sz - 420, sz, true),
            ] {
                let wid = self.walls.len() as u16;
                self.walls.push(WallDef {
                    id: wid,
                    building_id: Some(main_bid),
                    floor_level: fl,
                    base_y_mm: base_y,
                    min_x: x0,
                    max_x: x1,
                    min_z: z0,
                    max_z: z1,
                    height_mm: 3_420,
                    cutaway_front: front,
                    is_partition: false,
                    has_lattice_window: true,
                    is_stone_parapet: false,
                    is_garden_wall: false,
                });
            }
        }
        for &cx in &[-10_800, -6_400, -2_800, 2_800, 6_400, 10_800] {
            self.columns.push(ColumnDef {
                building_id: Some(main_bid),
                floor_level: 0,
                base_y_mm: 50,
                x_mm: cx,
                z_mm: 148_800,
                height_mm: 10_400,
                radius_mm: 220,
                cutaway_front: true,
            });
        }
        self.rooms.push(RoomDef {
            building_id: main_bid,
            name_zh: "醉仙楼 · 一层酒肆大堂",
            min_x: -11_200,
            max_x: 11_200,
            min_z: 132_300,
            max_z: 147_600,
        });
        self.upper_rooms.push(UpperRoomDef {
            building_id: main_bid,
            floor_level: 1,
            name_zh: "醉仙楼 · 二层赏花雅阁",
            min_x: -11_200,
            max_x: 11_200,
            min_z: 132_300,
            max_z: 147_600,
        });
        self.upper_rooms.push(UpperRoomDef {
            building_id: main_bid,
            floor_level: 2,
            name_zh: "醉仙楼 · 三层凌波揽月台",
            min_x: -11_200,
            max_x: 11_200,
            min_z: 132_300,
            max_z: 147_600,
        });
        self.stairs.push(StairDef {
            building_id: main_bid,
            min_x: 6_600,
            max_x: 10_200,
            min_z: 133_800,
            max_z: 138_200,
            from_floor: 0,
            to_floor: 1,
            base_y_mm: 60,
            top_y_mm: 3_500,
            ascend_axis: 3,
        });
        self.stairs.push(StairDef {
            building_id: main_bid,
            min_x: -10_200,
            max_x: -6_600,
            min_z: 133_800,
            max_z: 138_200,
            from_floor: 1,
            to_floor: 2,
            base_y_mm: 3_500,
            top_y_mm: 6_950,
            ascend_axis: 3,
        });
        let win_id0 = self.breakable_windows.len() as u8;
        self.breakable_windows.push(BreakableWindowDef {
            id: win_id0,
            building_id: main_bid,
            floor_level: 1,
            x_mm: 0,
            z_mm: 147_800,
            base_y_mm: 4_350,
            width_mm: 2_800,
            height_mm: 1_900,
            along_x: true,
            inward_x: 0,
            inward_z: -1,
            is_broken: false,
        });
        self.breakable_windows.push(BreakableWindowDef {
            id: win_id0 + 1,
            building_id: main_bid,
            floor_level: 2,
            x_mm: 0,
            z_mm: 146_950,
            base_y_mm: 7_800,
            width_mm: 2_800,
            height_mm: 1_900,
            along_x: true,
            inward_x: 0,
            inward_z: -1,
            is_broken: false,
        });

        self.prop(Some(main_bid), PropKind::ServingCounter, 0, 134_600, 60, 0);
        self.prop(
            Some(main_bid),
            PropKind::BanquetTable,
            -5_600,
            141_200,
            60,
            0,
        );
        self.prop(
            Some(main_bid),
            PropKind::BanquetTable,
            5_600,
            141_200,
            60,
            0,
        );
        self.prop(Some(main_bid), PropKind::WineVat, -8_800, 135_200, 60, 0);
        self.prop(Some(main_bid), PropKind::WineJar, -7_400, 135_400, 60, 0);
        self.prop(Some(main_bid), PropKind::InkScreen, 0, 139_400, 60, 0);
        self.prop_on(main_bid, 1, PropKind::GuqinStand, 0, 142_600, 3_520, 0);
        self.prop_on(
            main_bid,
            1,
            PropKind::InnBed,
            -6_400,
            141_600,
            3_520,
            16_384,
        );
        self.prop_on(
            main_bid,
            1,
            PropKind::ScrollBookshelf,
            7_600,
            143_200,
            3_520,
            49_152,
        );
        self.prop_on(main_bid, 1, PropKind::TeaTable, 3_200, 141_400, 3_520, 0);
        self.prop_on(
            main_bid,
            1,
            PropKind::BanquetTable,
            -2_800,
            139_400,
            3_520,
            0,
        );
        self.prop_on(main_bid, 1, PropKind::InkScreen, -3_200, 136_400, 3_520, 0);
        self.prop_on(
            main_bid,
            1,
            PropKind::BronzeBrazier,
            -5_600,
            145_200,
            3_520,
            0,
        );
        self.prop_on(
            main_bid,
            1,
            PropKind::BronzeBrazier,
            2_400,
            145_200,
            3_520,
            0,
        );
        self.prop_on(
            main_bid,
            1,
            PropKind::AmphoraCluster,
            -8_600,
            145_000,
            3_520,
            8_000,
        );
        self.prop_on(
            main_bid,
            1,
            PropKind::ScrollBookshelf,
            -10_400,
            141_600,
            3_520,
            16_384,
        );
        self.prop_on(main_bid, 1, PropKind::TeaTable, 2_200, 137_400, 3_520, 0);
        self.prop_on(main_bid, 2, PropKind::BanquetTable, 0, 140_600, 6_970, 0);
        self.prop_on(
            main_bid,
            2,
            PropKind::BronzeBrazier,
            -4_800,
            143_400,
            6_970,
            0,
        );
        self.prop_on(
            main_bid,
            2,
            PropKind::GuqinStand,
            5_200,
            143_400,
            6_970,
            32_768,
        );
        let ch_id = self.chests.len() as u8;
        self.chests.push(ChestDef {
            id: ch_id,
            provenance_zh: "姑苏桃花坞",
            label_zh: "醉仙桃花秘匣",
            x_mm: 9_000,
            z_mm: 144_200,
            yaw_u16: 32_768,
            min_stars: 5,
            is_imperial: false,
        });

        // 2. Flanking 2-storey West Market Wing & East Tea-Opera Wing
        let west_bid = self.buildings.len() as BuildingId;
        self.buildings.push(BuildingDef {
            id: west_bid,
            name_zh: "锦绣百货坊",
            district_zh: "姑苏桃花坞",
            banner_text: "苏绣百货 · 丝茶玉器",
            min_x: -31_000,
            max_x: -18_500,
            min_z: 141_000,
            max_z: 158_000,
            wall_height_mm: 6_800,
            ridge_height_mm: 9_600,
            has_upper_gallery: true,
            is_background_shell: false,
            use_slate_roof: true,
            has_forge_hearth: false,
            roof_tint: [0.24, 0.25, 0.29],
            plaster_tint: [0.89, 0.86, 0.80],
            trim_tint: [0.38, 0.22, 0.14],
        });
        self.floors.push(FloorZone {
            building_id: Some(west_bid),
            floor_level: 0,
            min_x: -31_000,
            max_x: -18_500,
            min_z: 141_000,
            max_z: 158_000,
            y_mm: 55,
            style: FloorStyle::WarmPinePlank,
        });
        self.wall(
            Some(west_bid),
            -31_000,
            -18_500,
            141_000,
            141_420,
            6_800,
            false,
            false,
            true,
            false,
            false,
        );
        self.wall(
            Some(west_bid),
            -31_000,
            -30_580,
            141_000,
            158_000,
            6_800,
            false,
            false,
            true,
            false,
            false,
        );
        self.wall(
            Some(west_bid),
            -31_000,
            -18_500,
            157_580,
            158_000,
            6_800,
            true,
            false,
            true,
            false,
            false,
        );
        self.wall(
            Some(west_bid),
            -18_920,
            -18_500,
            141_000,
            146_600,
            6_800,
            false,
            false,
            true,
            false,
            false,
        );
        self.wall(
            Some(west_bid),
            -18_920,
            -18_500,
            152_400,
            158_000,
            6_800,
            false,
            false,
            true,
            false,
            false,
        );
        self.rooms.push(RoomDef {
            building_id: west_bid,
            name_zh: "锦绣百货坊 · 货栈",
            min_x: -30_600,
            max_x: -18_900,
            min_z: 141_400,
            max_z: 157_500,
        });
        self.prop(
            Some(west_bid),
            PropKind::ApothecaryCabinet,
            -29_200,
            146_000,
            55,
            16_384,
        );
        self.prop(
            Some(west_bid),
            PropKind::ScrollBookshelf,
            -29_200,
            153_000,
            55,
            16_384,
        );
        self.prop(
            Some(west_bid),
            PropKind::ServingCounter,
            -23_400,
            149_500,
            55,
            16_384,
        );
        self.prop(
            Some(west_bid),
            PropKind::AmphoraCluster,
            -24_800,
            155_200,
            55,
            0,
        );

        let east_bid = self.buildings.len() as BuildingId;
        self.buildings.push(BuildingDef {
            id: east_bid,
            name_zh: "临水听戏茶院",
            district_zh: "姑苏桃花坞",
            banner_text: "清音茶肆 · 说书雅集",
            min_x: 18_500,
            max_x: 31_000,
            min_z: 141_000,
            max_z: 158_000,
            wall_height_mm: 6_800,
            ridge_height_mm: 9_600,
            has_upper_gallery: true,
            is_background_shell: false,
            use_slate_roof: true,
            has_forge_hearth: false,
            roof_tint: [0.24, 0.25, 0.29],
            plaster_tint: [0.89, 0.86, 0.80],
            trim_tint: [0.46, 0.16, 0.12],
        });
        self.floors.push(FloorZone {
            building_id: Some(east_bid),
            floor_level: 0,
            min_x: 18_500,
            max_x: 31_000,
            min_z: 141_000,
            max_z: 158_000,
            y_mm: 55,
            style: FloorStyle::CeladonParlorTile,
        });
        self.wall(
            Some(east_bid),
            18_500,
            31_000,
            141_000,
            141_420,
            6_800,
            false,
            false,
            true,
            false,
            false,
        );
        self.wall(
            Some(east_bid),
            30_580,
            31_000,
            141_000,
            158_000,
            6_800,
            false,
            false,
            true,
            false,
            false,
        );
        self.wall(
            Some(east_bid),
            18_500,
            31_000,
            157_580,
            158_000,
            6_800,
            true,
            false,
            true,
            false,
            false,
        );
        self.wall(
            Some(east_bid),
            18_500,
            18_920,
            141_000,
            146_600,
            6_800,
            false,
            false,
            true,
            false,
            false,
        );
        self.wall(
            Some(east_bid),
            18_500,
            18_920,
            152_400,
            158_000,
            6_800,
            false,
            false,
            true,
            false,
            false,
        );
        self.rooms.push(RoomDef {
            building_id: east_bid,
            name_zh: "临水听戏茶院 · 茶堂",
            min_x: 18_900,
            max_x: 30_600,
            min_z: 141_400,
            max_z: 157_500,
        });
        self.prop(
            Some(east_bid),
            PropKind::GuqinStand,
            26_600,
            145_500,
            55,
            49_152,
        );
        self.prop(Some(east_bid), PropKind::TeaTable, 23_200, 149_500, 55, 0);
        self.prop(Some(east_bid), PropKind::TeaTable, 23_200, 154_200, 55, 0);
        self.prop(
            Some(east_bid),
            PropKind::InnBed,
            28_000,
            153_200,
            55,
            49_152,
        );

        // 3. Stone Guardian Lions (M66: pavilion pair faces south `+Z` into plaza; canal pair angles inward!)
        self.prop(
            None,
            PropKind::StoneGuardianLion,
            -6_400,
            153_200,
            30,
            30_400,
        );
        self.prop(
            None,
            PropKind::StoneGuardianLion,
            6_400,
            153_200,
            30,
            35_136,
        );
        self.prop(
            None,
            PropKind::StoneGuardianLion,
            -9_800,
            171_200,
            26,
            59_936,
        );
        self.prop(None, PropKind::StoneGuardianLion, 9_800, 171_200, 26, 5_600);

        // M34 root-cause fix: position all 7 vermilion market parasols cleanly clear of wooden stall awnings!
        for &(px, pz, yaw) in &[
            (-10_400, 158_600, 0u16),
            (-10_600, 165_200, 12_000),
            (-11_400, 171_800, 28_000),
            (10_400, 158_600, 44_000),
            (15_800, 167_800, 8_000),
            (-5_800, 164_000, 20_000),
            (6_200, 164_200, 50_000),
        ] {
            self.prop(None, PropKind::MarketParasol, px, pz, 24, yaw);
        }
        for &(ax, az, yaw) in &[
            (-13_200, 159_400, 0u16),
            (-12_400, 166_200, 16_384),
            (-6_800, 166_000, 4_200),
            (7_400, 166_200, 28_000),
            (13_800, 160_200, 49_152),
            (-16_400, 154_200, 8_400),
            (16_400, 154_200, 54_000),
        ] {
            self.prop(None, PropKind::AmphoraCluster, ax, az, 24, yaw);
        }
        self.stalls.push(StallDef {
            x_mm: -14_200,
            z_mm: 162_200,
            half_w_mm: 1_900,
            half_d_mm: 1_150,
            canopy_rgb: [0.74, 0.19, 0.14],
            stripe_rgb: [0.92, 0.78, 0.42],
            label: "姑苏蜜果摊",
        });
        self.stalls.push(StallDef {
            x_mm: -15_400,
            z_mm: 169_200,
            half_w_mm: 1_900,
            half_d_mm: 1_150,
            canopy_rgb: [0.78, 0.56, 0.16],
            stripe_rgb: [0.94, 0.88, 0.74],
            label: "桃花醉酒肆",
        });
        self.stalls.push(StallDef {
            x_mm: 14_200,
            z_mm: 161_600,
            half_w_mm: 1_900,
            half_d_mm: 1_150,
            canopy_rgb: [0.16, 0.34, 0.52],
            stripe_rgb: [0.88, 0.76, 0.46],
            label: "吴门锦扇铺",
        });
        self.prop(None, PropKind::MerchantCart, -17_800, 174_400, 24, 4_000);
        self.prop(None, PropKind::MerchantCart, 16_800, 175_200, 24, 58_000);

        self.prop(
            None,
            PropKind::StorytellerStage,
            24_800,
            166_500,
            24,
            49_152,
        );
        self.prop(None, PropKind::GuqinStand, 19_200, 168_200, 24, 16_384);
        self.prop(None, PropKind::BanquetTable, 19_800, 164_200, 24, 0);
        self.prop(None, PropKind::WoodBench, 20_600, 171_400, 24, 0);
        self.prop(None, PropKind::TeaTable, 16_800, 171_200, 24, 0);

        self.gates.push(LandmarkGateDef {
            x_mm: 0,
            z_mm: 184_500,
            yaw_u16: 0,
        });
        for &(lx, lz) in &[
            (-8_600, 158_500),
            (8_600, 158_500),
            (-11_200, 177_500),
            (11_200, 177_500),
            (-24_000, 166_000),
            (22_000, 175_500),
        ] {
            self.prop(None, PropKind::StoneLantern, lx, lz, 24, 0);
            self.lights.push(LanternLightDef {
                prop_id: 0,
                x_mm: lx,
                y_mm: 2_250,
                z_mm: lz,
                rgb: [1.0, 0.72, 0.34],
                intensity: 3_600.0,
                range_m: 12.5,
            });
        }

        // 8 Overhead Catenary Paper-Lantern Ropes across Suzhou plaza & Qinghe winehouse alley
        self.catenary_lanterns = vec![
            CatenaryLanternDef {
                x0_mm: -10_800,
                y0_mm: 7_200,
                z0_mm: 148_400,
                x1_mm: -18_600,
                y1_mm: 6_500,
                z1_mm: 156_500,
                sag_mm: 1_150,
                lantern_count: 6,
            },
            CatenaryLanternDef {
                x0_mm: 10_800,
                y0_mm: 7_200,
                z0_mm: 148_400,
                x1_mm: 18_600,
                y1_mm: 6_500,
                z1_mm: 156_500,
                sag_mm: 1_150,
                lantern_count: 6,
            },
            CatenaryLanternDef {
                x0_mm: -18_600,
                y0_mm: 6_200,
                z0_mm: 157_800,
                x1_mm: 18_600,
                y1_mm: 6_200,
                z1_mm: 157_800,
                sag_mm: 1_650,
                lantern_count: 9,
            },
            CatenaryLanternDef {
                x0_mm: -10_800,
                y0_mm: 5_400,
                z0_mm: 148_800,
                x1_mm: 10_800,
                y1_mm: 5_400,
                z1_mm: 148_800,
                sag_mm: 950,
                lantern_count: 7,
            },
            CatenaryLanternDef {
                x0_mm: 18_800,
                y0_mm: 5_800,
                z0_mm: 158_000,
                x1_mm: 24_800,
                y1_mm: 4_800,
                z1_mm: 165_800,
                sag_mm: 820,
                lantern_count: 5,
            },
            CatenaryLanternDef {
                x0_mm: -18_800,
                y0_mm: 5_600,
                z0_mm: 158_000,
                x1_mm: -14_500,
                y1_mm: 4_800,
                z1_mm: 169_000,
                sag_mm: 860,
                lantern_count: 5,
            },
            CatenaryLanternDef {
                x0_mm: -11_200,
                y0_mm: 5_800,
                z0_mm: 6_400,
                x1_mm: 4_800,
                y1_mm: 5_400,
                z1_mm: 6_400,
                sag_mm: 950,
                lantern_count: 6,
            },
            CatenaryLanternDef {
                x0_mm: -11_200,
                y0_mm: 5_400,
                z0_mm: 10_800,
                x1_mm: 6_200,
                y1_mm: 5_200,
                z1_mm: 10_800,
                sag_mm: 1_050,
                lantern_count: 6,
            },
        ];

        // 4. West Riverside Fruit Orchard + Peach Blossom & Maple Framing + Garden Walls
        for &(fx, fz, fyaw) in &[
            (-26_800, 166_200, 0u16),
            (-32_500, 169_000, 11_000),
            (-28_400, 174_500, 24_000),
            (-35_200, 176_800, 38_000),
            (-41_400, 170_500, 52_000),
            (-42_600, 179_400, 18_000),
            (-38_800, 184_200, 46_000), // M55 playtester fix: clear of SuzhouWaterCrypt portal (-34.5, 184.5)
            (-24_600, 180_400, 6_000),
        ] {
            self.prop(None, PropKind::FruitOrchardTree, fx, fz, 20, fyaw);
        }
        for &(mat_u8, nx, nz) in &[
            (14u8, -26_800, 167_600),
            (14u8, -28_400, 175_800),
            (15u8, -32_500, 170_400),
            (15u8, -35_200, 178_200),
            (16u8, -41_400, 171_800),
            (16u8, -24_600, 181_800),
        ] {
            let id = self.resource_nodes.len() as u8;
            self.resource_nodes.push(ResourceNodeDef {
                id,
                material_u8: mat_u8,
                region: WorldRegionId::SuzhouPeachTerrace,
                x_mm: nx,
                z_mm: nz,
                y_mm: 24,
            });
        }
        for &(tx, tz, kind, scale) in &[
            (-16_200, 146_000, TreeKind::PeachBlossom, 12_200),
            (16_200, 146_000, TreeKind::PeachBlossom, 12_400),
            (-13_600, 173_800, TreeKind::PeachBlossom, 13_000),
            (13_800, 174_200, TreeKind::Maple, 12_800),
            (-21_000, 160_000, TreeKind::Maple, 11_800),
            (28_600, 162_200, TreeKind::PeachBlossom, 12_400),
            (32_400, 171_400, TreeKind::Maple, 12_600),
            (-16_400, 131_200, TreeKind::PeachBlossom, 13_200),
            (16_400, 131_200, TreeKind::Maple, 13_000),
            (0, 125_200, TreeKind::Pine, 13_600),
            (-26_500, 132_500, TreeKind::Pine, 12_800),
            (26_500, 132_500, TreeKind::Pine, 12_800),
            (-36_000, 146_500, TreeKind::PeachBlossom, 12_000),
            (36_000, 146_500, TreeKind::PeachBlossom, 12_200),
            (-18_400, 186_200, TreeKind::Willow, 12_400),
            (18_400, 186_200, TreeKind::Willow, 12_400),
            (-45_000, 162_000, TreeKind::Maple, 11_800),
            (38_500, 178_500, TreeKind::PeachBlossom, 11_800),
        ] {
            self.trees.push(TreeDef {
                x_mm: tx,
                z_mm: tz,
                scale_bps: scale,
                kind,
            });
        }
        for &(rx, rz, sc) in &[
            (-15_000, 151_200, 11_200),
            (15_000, 151_200, 11_200),
            (-12_200, 176_400, 9_800),
            (12_200, 176_400, 9_800),
            (-22_800, 170_200, 10_400),
            (28_200, 174_000, 10_800),
        ] {
            self.rocks.push(RockDef {
                x_mm: rx,
                z_mm: rz,
                scale_bps: sc,
                yaw_u16: ((rx.unsigned_abs() * 13) & 0xFFFF) as u16,
                is_taihu: true,
            });
        }
        for &(x0, x1, z0, z1) in &[
            (-36_000, -14_000, 122_000, 122_450),
            (14_000, 36_000, 122_000, 122_450),
            (-36_000, -35_550, 122_000, 154_000),
            (35_550, 36_000, 122_000, 180_000),
        ] {
            let wid = self.walls.len() as u16;
            self.walls.push(WallDef {
                id: wid,
                building_id: None,
                floor_level: 0,
                base_y_mm: 0,
                min_x: x0,
                max_x: x1,
                min_z: z0,
                max_z: z1,
                height_mm: 2_350,
                cutaway_front: false,
                is_partition: false,
                has_lattice_window: false,
                is_stone_parapet: false,
                is_garden_wall: true,
            });
        }
    }

    /// M33 — Interactive Substance-Bearing Objects (`PropKind 38..48`) & Northern Song Warhorse Livery.
    fn apply_m33_substances_and_livery(&mut self) {
        // 1. Curated ridable Northern Song Warhorses (`照夜玉狮子`, `乌骓`, `枣红`, `汗血`) + hitching posts
        self.horse_mounts = vec![
            HorseMountDef {
                id: 0,
                name_zh: "照夜玉狮子",
                coat_style: 1,
                region: WorldRegionId::SuzhouPeachTerrace,
                x_mm: -10_200,
                z_mm: 174_600,
                yaw_u16: 0,
            },
            HorseMountDef {
                id: 1,
                name_zh: "乌骓战马",
                coat_style: 2,
                region: WorldRegionId::QingheTown,
                x_mm: -10_400,
                z_mm: 24_200,
                yaw_u16: 8_192,
            },
            HorseMountDef {
                id: 2,
                name_zh: "枣红宝马",
                coat_style: 0,
                region: WorldRegionId::SuzhouPeachTerrace,
                x_mm: 19_800,
                z_mm: 176_800,
                yaw_u16: 49_152,
            },
            HorseMountDef {
                id: 3,
                name_zh: "汗血宝马",
                coat_style: 3,
                region: WorldRegionId::BianjingMetro,
                x_mm: 102_800,
                z_mm: 108_400,
                yaw_u16: 16_384,
            },
            HorseMountDef {
                id: 4,
                name_zh: "玄甲战驹",
                coat_style: 2,
                region: WorldRegionId::WindcliffCitadel,
                x_mm: -120_600,
                z_mm: -77_800,
                yaw_u16: 32_768,
            },
            HorseMountDef {
                id: 5,
                name_zh: "西域天马",
                coat_style: 3,
                region: WorldRegionId::QilianWilds,
                x_mm: 161_800,
                z_mm: -61_200,
                yaw_u16: 4_096,
            },
        ];

        // 2. Suzhou Peach Terrace (`姑苏桃花坞`) curated substance-chemistry & artisan objects
        //    Hitching posts beside livery mounts
        self.prop(None, PropKind::HorseHitchingPost, -12_000, 174_600, 24, 0);
        self.prop(
            None,
            PropKind::HorseHitchingPost,
            21_800,
            176_800,
            24,
            32_768,
        );
        self.prop(None, PropKind::HorseHitchingPost, -12_200, 24_200, 20, 0);

        //    West Suzhou Oil-Press & Firewood Artisan Cluster (triggers dramatic FireSea chain!)
        self.prop(None, PropKind::OilPressVat, -8_600, 178_400, 24, 0);
        self.prop(None, PropKind::OilPressVat, -6_400, 179_600, 24, 16_384);
        self.prop(None, PropKind::FirewoodStack, -9_800, 180_200, 24, 8_192);
        self.prop(None, PropKind::TeaKettleStove, -5_600, 177_800, 24, 0);

        //    East Suzhou Courtyard Well, Bronze Fire-Cisterns & Jade Pedestal (triggers IceSheet / ElectrifiedWater / Qi burst!)
        self.prop(None, PropKind::StoneWell, 8_800, 176_800, 24, 0);
        self.prop(None, PropKind::WaterCistern, 5_600, 177_800, 24, 0);
        self.prop(None, PropKind::WaterCistern, 7_800, 179_800, 24, 16_384);
        self.prop(None, PropKind::JadeDisplayPedestal, 0, 155_400, 30, 0);
        self.prop(
            None,
            PropKind::JadeDisplayPedestal,
            9_800,
            166_800,
            24,
            49_152,
        );

        //    Incense Censers, Herb Drying Racks & Suzhou Silk Looms (volumetric curling incense smoke + HerbalMist!)
        self.prop(None, PropKind::IncenseCenser, -4_000, 153_200, 30, 0);
        self.prop(None, PropKind::IncenseCenser, 4_000, 153_200, 30, 0);
        self.prop(None, PropKind::HerbDryingRack, -17_800, 164_600, 24, 16_384);
        self.prop(None, PropKind::HerbDryingRack, -18_600, 168_200, 24, 16_384);
        self.prop(None, PropKind::SilkLoom, -21_600, 159_800, 24, 0);
        self.prop(None, PropKind::SilkLoom, 16_600, 163_400, 24, 49_152);
        self.prop(None, PropKind::TeaKettleStove, 18_400, 167_800, 24, 32_768);

        // 3. Qinghe Town, Wudang & Qilian substance-object enrichment
        self.prop(None, PropKind::StoneWell, 10_235, 2_180, 20, 0);
        self.prop(None, PropKind::WaterCistern, -2_525, 4_945, 20, 0);
        self.prop(None, PropKind::OilPressVat, 28_600, -1_600, 20, 0);
        self.prop(None, PropKind::FirewoodStack, 30_400, -1_400, 20, 16_384);
        self.prop(None, PropKind::IncenseCenser, -112_000, 16_000, 7_420, 0);
        self.prop(
            None,
            PropKind::JadeDisplayPedestal,
            -112_000,
            11_800,
            7_420,
            0,
        );
        self.prop(None, PropKind::HerbDryingRack, -22_400, 6_400, 20, 0);
        self.prop(None, PropKind::TeaKettleStove, -8_600, 22_800, 20, 0);
        self.prop(None, PropKind::WaterCistern, 165_200, -59_600, 20, 0);
    }

    /// M34 — Stitches seamless scenic overworld post-roads linking Cities -> Wilderness -> Outposts
    /// -> Secret Underground Tomb-City Entrances, and runs a generic prop-vs-stall de-overlap guard!
    fn apply_m34_seamless_roads_and_deoverlap(&mut self) {
        // 1. Scenic Northwest Mountain Post-Road: Qinghe Town North Gate (0, -20m) -> Bamboo Pass
        //    -> Blackwind Outpost (-34m, -31m) -> Hidden Qinghe Tomb Entrance (-34m, -40.8m)
        let nw_road: &[(i32, i32, i32, i32)] = &[
            (-16_000, -2_000, -22_800, -18_600),
            (-36_200, -15_500, -25_600, -21_400),
            (-36_400, -31_600, -42_200, -24_800),
        ];
        for &(x0, x1, z0, z1) in nw_road {
            self.floors.push(FloorZone {
                building_id: None,
                floor_level: 0,
                min_x: x0,
                max_x: x1,
                min_z: z0,
                max_z: z1,
                y_mm: 18,
                style: FloorStyle::DirtTrail,
            });
        }
        // Weathered lanterns, roadside pines/bamboo & tactical Oil/Water props guiding to the Secret Crypt
        for &(lx, lz) in &[
            (-12_000, -23_200),
            (-22_400, -26_200),
            (-30_600, -35_200),
            (-37_200, -39_200),
            (-30_800, -39_200),
        ] {
            self.prop(None, PropKind::StoneLantern, lx, lz, 20, 0);
        }
        self.prop(None, PropKind::OilPressVat, -28_200, -27_800, 20, 0);
        self.prop(None, PropKind::WaterCistern, -31_600, -28_400, 20, 0);
        for &(tx, tz, kind) in &[
            (-19_200, -17_400, TreeKind::Pine),
            (-26_400, -18_200, TreeKind::Maple),
            (-45_200, -34_200, TreeKind::Pine),
            (-38_800, -42_600, TreeKind::CliffCypress),
            (-29_200, -42_400, TreeKind::CliffCypress),
        ] {
            self.trees.push(TreeDef {
                x_mm: tx,
                z_mm: tz,
                scale_bps: 10_400,
                kind,
            });
        }

        // 2. Seamless South Willow Causeway (`官道柳堤`) linking Qinghe South (z=46m) <-> Suzhou (z=108m)
        //    Eliminates barren empty grass stretch so players ride horseback seamlessly city-to-city!
        self.floors.push(FloorZone {
            building_id: None,
            floor_level: 0,
            min_x: -3_400,
            max_x: 3_400,
            min_z: 45_000,
            max_z: 112_000,
            y_mm: 20,
            style: FloorStyle::ClaySettsLane,
        });
        for step in 0..6 {
            let rz = 52_000 + step * 10_200;
            self.prop(None, PropKind::StoneLantern, -4_400, rz, 20, 0);
            self.prop(None, PropKind::StoneLantern, 4_400, rz + 4_800, 20, 32_768);
            self.trees.push(TreeDef {
                x_mm: -7_600 - (step % 2) * 1_600,
                z_mm: rz + 1_400,
                scale_bps: 10_200 + (step % 3) * 450,
                kind: if step % 2 == 0 {
                    TreeKind::Willow
                } else {
                    TreeKind::PeachBlossom
                },
            });
            self.trees.push(TreeDef {
                x_mm: 7_600 + ((step + 1) % 2) * 1_600,
                z_mm: rz + 6_200,
                scale_bps: 10_400 + (step % 2) * 500,
                kind: if step % 2 == 0 {
                    TreeKind::Maple
                } else {
                    TreeKind::Willow
                },
            });
            self.rocks.push(RockDef {
                x_mm: if step % 2 == 0 { -6_200 } else { 6_200 },
                z_mm: rz + 3_200,
                scale_bps: 8_200,
                yaw_u16: (step as u16) * 9_123,
                is_taihu: false,
            });
        }
        // Wayside post-station tea kettle & horse hitching rest halfway along the Willow Causeway
        self.prop(None, PropKind::TeaKettleStove, -5_600, 78_000, 20, 0);
        self.prop(None, PropKind::HorseHitchingPost, 5_800, 78_600, 20, 0);

        // Outside the surveyed arcade, keep the legacy procedural setback.
        // In the market, it used to pack three jars into each other and put
        // crates through the awning posts.
        let stalls = self.stalls.clone();
        for p in &mut self.props {
            if p.building_id.is_some()
                || crate::qinghe::StreetGeometry::owns(p)
                || matches!(
                    p.kind,
                    PropKind::StallTable | PropKind::HangingLantern | PropKind::DoorLeaf
                )
            {
                continue;
            }
            for st in &stalls {
                let pad_x = st.half_w_mm + (p.width_mm / 2).max(550) + 250;
                let pad_z = st.half_d_mm + (p.depth_mm / 2).max(550) + 250;
                let dx = p.x_mm - st.x_mm;
                let dz = p.z_mm - st.z_mm;
                if dx.abs() < pad_x && dz.abs() < pad_z {
                    // Push cleanly out along whichever axis has smaller penetration
                    if (pad_x - dx.abs()) <= (pad_z - dz.abs()) {
                        p.x_mm = st.x_mm + if dx >= 0 { pad_x } else { -pad_x };
                    } else {
                        p.z_mm = st.z_mm + if dz >= 0 { pad_z } else { -pad_z };
                    }
                }
            }
        }

        // 4. M35 Archviz Staging & CS2 Arterial Carriageway Hygiene:
        //    - Furnish `回春堂 · 煎药静室`, light `黑风暗窟 · 北廊箭道`, stage `听风主堡 · 北廊暗梯间`
        //    - Reserve the 3.4 m central lane (z=6.5..9.9 m) on Qinghe Long Street.
        if let Some(apoth_id) = self
            .buildings
            .iter()
            .find(|b| b.name_zh.contains("回春堂"))
            .map(|b| b.id)
        {
            self.prop(
                Some(apoth_id),
                PropKind::HerbDryingRack,
                31_700,
                -3_650,
                56,
                16_384,
            );
        }
        if let Some(maze_id) = self
            .buildings
            .iter()
            .find(|b| b.name_zh.contains("黑风暗窟"))
            .map(|b| b.id)
        {
            self.prop_with_light(
                Some(maze_id),
                PropKind::BronzeBrazier,
                -58_800,
                -35_600,
                55,
                0,
                [1.0, 0.56, 0.22],
                85_000.0,
                10.5,
            );
            self.prop_with_light(
                Some(maze_id),
                PropKind::BronzeBrazier,
                -45_200,
                -35_600,
                55,
                0,
                [1.0, 0.56, 0.22],
                85_000.0,
                10.5,
            );
        }
        if let Some(keep_id) = self
            .buildings
            .iter()
            .find(|b| b.name_zh.contains("听风主堡"))
            .map(|b| b.id)
        {
            let ky0 = self.building_base_y_mm(keep_id);
            self.prop_on(keep_id, 0, PropKind::WeaponRack, -126_400, -122_400, ky0, 0);
            self.prop_on(
                keep_id,
                0,
                PropKind::StoneLantern,
                -121_600,
                -122_400,
                ky0,
                0,
            );
        }
        for p in &mut self.props {
            if p.building_id.is_none()
                && p.kind.is_solid()
                && !crate::qinghe::StreetGeometry::owns(p)
                && !matches!(p.kind, PropKind::MerchantCart)
                && p.x_mm >= -34_000
                && p.x_mm <= 34_000
                && p.z_mm >= 6_450
                && p.z_mm <= 9_950
            {
                // Pull arcade-side street props cleanly north behind the 6.2 m stall setback line
                p.z_mm = 5_800;
            }
        }
    }

    /// M36 — Living Northern Song Open-Road World: City -> Suburb -> Rural Farming & Sericulture
    /// Village (`杏花桑麻村`) -> Wayside Tea-Shed (`十里长亭 · 官道茶棚`) -> Woodland Creek Stone Arch
    /// Bridge (`翠溪石桥`) & Ecological Gallery -> Dynamic Ambush Pass -> Seamless Arrival at
    /// `姑苏桃花坞` & Hidden Subterranean Crypt Trail (`姑苏水下古墓`).
    fn apply_m36_song_open_road_world(&mut self) {
        // 1. Complete South Imperial Post-Road (`青州南驿官道`, 6.8 m wide) seamlessly from Qinghe
        //    South Boulevard (z = 44 m) all the way into Suzhou North Plaza (z = 124 m) + West
        //    Suzhou Lantern Avenue (x = -15.0 m) + Hidden Suzhou Water Crypt Forest Trail (-34.5, 184.5)!
        let road_segments: &[(i32, i32, i32, i32, FloorStyle)] = &[
            (-3_400, 3_400, 44_000, 124_000, FloorStyle::ClaySettsLane),
            (
                -17_400,
                -12_600,
                122_000,
                166_000,
                FloorStyle::ClaySettsLane,
            ),
            (-36_200, -12_000, 174_000, 178_400, FloorStyle::DirtTrail),
            (-36_600, -32_200, 175_000, 187_000, FloorStyle::DirtTrail),
            // Village feeder lane branching west from the Imperial Post-Road straight into 杏花桑麻村
            (-24_000, -3_200, 61_000, 65_200, FloorStyle::DirtTrail),
            // Village threshing courtyard (`杏花村晒谷场`)
            (-23_500, -10_500, 56_000, 68_500, FloorStyle::CourtyardStone),
            // Wayside Ten-Li Tea-Shed rest apron branching east off the Imperial Post-Road
            (3_200, 19_200, 74_200, 83_600, FloorStyle::CourtyardStone),
        ];
        for &(x0, x1, z0, z1, style) in road_segments {
            self.floors.push(FloorZone {
                building_id: None,
                floor_level: 0,
                min_x: x0,
                max_x: x1,
                min_z: z0,
                max_z: z1,
                y_mm: 22,
                style,
            });
        }

        // 2. Rural Northern Song Farming & Sericulture Village: `杏花桑麻村` (x: -29..-8 m, z: 50..74 m)
        //    Demonstrates authentic Song rural-urban demography & food/silk supply chain feeding Qinghe!
        self.rural_farmhouses.push(RuralFarmhouseDef {
            name_zh: "杏花村 · 老农瓦舍",
            x_mm: -26_200,
            z_mm: 57_500,
            width_mm: 6_200,
            depth_mm: 4_800,
            yaw_u16: 0,
            has_millstone: true,
            has_mulberry_rack: false,
        });
        self.rural_farmhouses.push(RuralFarmhouseDef {
            name_zh: "杏花村 · 桑蚕织坊",
            x_mm: -25_600,
            z_mm: 68_200,
            width_mm: 6_400,
            depth_mm: 4_600,
            yaw_u16: 0,
            has_millstone: false,
            has_mulberry_rack: true,
        });
        self.rural_farmhouses.push(RuralFarmhouseDef {
            name_zh: "杏花村 · 粮仓谷棚",
            x_mm: -14_200,
            z_mm: 52_600,
            width_mm: 5_800,
            depth_mm: 4_400,
            yaw_u16: 0,
            has_millstone: false,
            has_mulberry_rack: false,
        });
        // Village communal water well, silk loom under courtyard eaves, grain haystacks, cargo bales & produce cart
        self.prop(None, PropKind::StoneWell, -15_800, 62_400, 22, 0);
        self.prop(None, PropKind::SilkLoom, -20_800, 66_800, 22, 0);
        self.prop(None, PropKind::HerbDryingRack, -20_600, 57_400, 22, 0);
        self.prop(None, PropKind::Haystack, -11_800, 58_400, 22, 0);
        self.prop(None, PropKind::Haystack, -12_200, 67_400, 22, 16_384);
        self.prop(None, PropKind::CargoBale, -13_800, 59_200, 22, 0);
        self.prop(None, PropKind::CargoBale, -13_800, 65_800, 22, 8_192);
        self.prop(None, PropKind::FirewoodStack, -22_400, 59_800, 22, 0);
        self.prop(None, PropKind::StoneLantern, -8_600, 60_200, 22, 0);
        self.prop(None, PropKind::StoneLantern, -8_600, 66_000, 22, 0);
        // Mulberry & vegetable terrace crop rows flanking the village
        self.crops.push(CropPatchDef {
            min_x: -29_500,
            max_x: -18_500,
            min_z: 71_800,
            max_z: 78_200,
            style: CropStyle::TeaHedge,
            rows: 5,
        });
        self.crops.push(CropPatchDef {
            min_x: -16_500,
            max_x: -7_500,
            min_z: 71_800,
            max_z: 78_200,
            style: CropStyle::GoldenWheat,
            rows: 6,
        });

        // 3. Wayside Song Imperial Post-Road Tea-Shed: `十里长亭 · 官道茶棚` (x: +7..+19 m, z: 74..83 m)
        self.tea_sheds.push(TeaShedDef {
            name_zh: "十里长亭 · 官道茶棚",
            x_mm: 12_400,
            z_mm: 78_600,
            width_mm: 8_200,
            depth_mm: 5_800,
            banner_zh: "十里茶棚",
        });
        self.prop(None, PropKind::TeaKettleStove, 14_800, 76_800, 22, 0);
        self.prop(None, PropKind::TeaTable, 10_600, 77_200, 22, 0);
        self.prop(None, PropKind::WoodBench, 9_400, 77_200, 22, 16_384);
        self.prop(None, PropKind::WoodBench, 11_800, 77_200, 22, 16_384);
        self.prop(None, PropKind::TeaTable, 10_800, 80_800, 22, 0);
        self.prop(None, PropKind::WoodBench, 9_600, 80_800, 22, 16_384);
        self.prop(None, PropKind::WoodBench, 12_000, 80_800, 22, 16_384);
        self.prop(None, PropKind::HorseHitchingPost, 6_600, 82_200, 22, 0);
        self.prop(None, PropKind::WaterCistern, 15_400, 81_200, 22, 0);
        self.prop_with_light(
            None,
            PropKind::StoneLantern,
            6_400,
            75_200,
            22,
            0,
            [1.0, 0.72, 0.36],
            115_000.0,
            13.0,
        );

        // 4. Imperial Post-Road Milestone Steles & Crossroad Signposts (`青州官道里碑`)
        self.milestone_steles.extend([
            MilestoneSteleDef {
                label_zh: "清河关厢 · 南驿官道",
                x_mm: -4_600,
                z_mm: 47_600,
                yaw_u16: 0,
            },
            MilestoneSteleDef {
                label_zh: "西入杏花桑麻村",
                x_mm: -4_600,
                z_mm: 60_200,
                yaw_u16: 16_384,
            },
            MilestoneSteleDef {
                label_zh: "青州官道 · 十里亭",
                x_mm: 4_800,
                z_mm: 74_800,
                yaw_u16: 0,
            },
            MilestoneSteleDef {
                label_zh: "姑苏界碑 · 桃花坞",
                x_mm: -4_600,
                z_mm: 114_800,
                yaw_u16: 0,
            },
        ]);

        // 5. Scenic Woodland Creek & Carved Stone Arch Post-Road Bridge (`翠溪石桥`, z = 93.4..96.8 m)
        self.woodland_creeks.push(WoodlandCreekDef {
            name_zh: "翠溪生态河谷",
            min_x: -36_000,
            max_x: 36_000,
            min_z: 93_400,
            max_z: 96_800,
            bridge_min_x: -3_800,
            bridge_max_x: 3_800,
        });
        // Lush natural ecological gallery flanking the creek & forest pass (varied Song flora + creek rocks)
        for &(tx, tz, kind, sc) in &[
            (-11_400, 88_200, TreeKind::PeachBlossom, 11_200),
            (-16_800, 91_200, TreeKind::Willow, 11_800),
            (-9_600, 99_400, TreeKind::Maple, 11_400),
            (-18_400, 102_200, TreeKind::Ginkgo, 11_600),
            (10_800, 89_000, TreeKind::Ginkgo, 11_500),
            (15_600, 91_800, TreeKind::Willow, 11_800),
            (10_200, 99_600, TreeKind::PeachBlossom, 11_400),
            (17_200, 103_400, TreeKind::Maple, 11_600),
            (-12_200, 108_600, TreeKind::Pine, 11_000),
            (12_400, 109_200, TreeKind::Pine, 11_200),
            // Village apricot & peach trees framing 杏花桑麻村 (W25-1: kept >= 4.0 m clear of farmhouse roofs!)
            (-19_800, 48_400, TreeKind::PeachBlossom, 11_400),
            (-7_200, 55_400, TreeKind::PeachBlossom, 10_800),
            (-33_200, 63_000, TreeKind::Willow, 11_200),
            // Hidden wilderness pines/cypresses concealing Suzhou Water Crypt (-34.5, 184.5)
            (-39_200, 182_000, TreeKind::CliffCypress, 11_800),
            (-29_800, 186_200, TreeKind::Pine, 11_400),
            (-35_400, 189_200, TreeKind::CliffCypress, 12_000),
        ] {
            self.trees.push(TreeDef {
                x_mm: tx,
                z_mm: tz,
                scale_bps: sc,
                kind,
            });
        }
        for &(rx, rz, sc) in &[
            (-8_200, 92_400, 9_600),
            (8_400, 92_200, 9_200),
            (-12_600, 97_600, 10_400),
            (12_200, 97_800, 10_200),
            (-38_400, 184_800, 12_200),
            (-30_600, 181_600, 11_000),
        ] {
            self.rocks.push(RockDef {
                x_mm: rx,
                z_mm: rz,
                scale_bps: sc,
                yaw_u16: ((rx.unsigned_abs() ^ rz.unsigned_abs()) % 65_535) as u16,
                is_taihu: false,
            });
        }

        // 5b. High-detail textured WoodlandFloor countryside carpets, Jiangnan tea/herb terraces &
        //     160 botanical ground-cover clusters (ferns, wildflowers, river reeds, lotus blooms)
        //     flanking the South Post-Road (`z=70..124 m`) & Hidden Suzhou Crypt glade (`-34.5, 184.5`)!
        for &(x0, x1, z0, z1, style) in &[
            (-36_000, -3_400, 72_000, 123_000, FloorStyle::WoodlandFloor),
            (3_400, 36_000, 72_000, 123_000, FloorStyle::WoodlandFloor),
            (
                -42_000,
                -24_000,
                172_000,
                192_000,
                FloorStyle::WoodlandFloor,
            ),
        ] {
            self.floors.push(FloorZone {
                building_id: None,
                floor_level: 0,
                min_x: x0,
                max_x: x1,
                min_z: z0,
                max_z: z1,
                y_mm: 8,
                style,
            });
        }
        self.crops.push(CropPatchDef {
            min_x: -24_000,
            max_x: -7_000,
            min_z: 111_000,
            max_z: 120_500,
            style: CropStyle::TeaHedge,
            rows: 5,
        });
        self.crops.push(CropPatchDef {
            min_x: 7_000,
            max_x: 24_000,
            min_z: 111_000,
            max_z: 120_500,
            style: CropStyle::MedicinalHerb,
            rows: 5,
        });
        // Deterministic lush roadside flora, ferns, wildflowers & creek lotus blooms (`160` clusters)
        let mut h_seed: u64 = 0x5096_3601;
        let kinds = [
            GroundCoverKind::WoodlandFern,
            GroundCoverKind::LawnTuft,
            GroundCoverKind::WildflowerGold,
            GroundCoverKind::WildflowerWhite,
            GroundCoverKind::WildflowerIndigo,
            GroundCoverKind::WoodlandFern,
        ];
        for idx in 0..144usize {
            h_seed = h_seed
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            let side = if idx % 2 == 0 { -1 } else { 1 };
            let rx_off = 4_800 + ((h_seed >> 16) % 21_000) as i32;
            h_seed = h_seed
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            let rz = 72_500 + ((h_seed >> 16) % 50_000) as i32;
            let rx = side * rx_off;
            // Skip inside tea-shed pavilion pad & creek water strip
            if (7_000..=18_500).contains(&rx) && (74_500..=83_000).contains(&rz) {
                continue;
            }
            if (93_200..=97_000).contains(&rz) {
                self.ground_cover.push(GroundCoverDef {
                    x_mm: rx,
                    z_mm: rz,
                    y_mm: 10,
                    scale_bps: 10_200,
                    yaw_u16: ((h_seed >> 32) & 0xFFFF) as u16,
                    kind: if idx % 3 == 0 {
                        GroundCoverKind::LotusBloom
                    } else {
                        GroundCoverKind::LotusPad
                    },
                });
                continue;
            }
            self.ground_cover.push(GroundCoverDef {
                x_mm: rx,
                z_mm: rz,
                y_mm: 14,
                scale_bps: 9_600 + ((h_seed >> 24) % 3_600) as i32,
                yaw_u16: ((h_seed >> 32) & 0xFFFF) as u16,
                kind: kinds[idx % kinds.len()],
            });
        }
        // Extra mossy woodland ferns & wildflowers around the hidden Suzhou Water Crypt cypress glade
        for idx in 0..24usize {
            h_seed = h_seed
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            let gx = -42_000 + ((h_seed >> 16) % 16_000) as i32;
            h_seed = h_seed
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            let gz = 175_000 + ((h_seed >> 16) % 15_000) as i32;
            self.ground_cover.push(GroundCoverDef {
                x_mm: gx,
                z_mm: gz,
                y_mm: 16,
                scale_bps: 10_400 + ((h_seed >> 24) % 2_800) as i32,
                yaw_u16: ((h_seed >> 32) & 0xFFFF) as u16,
                kind: kinds[idx % kinds.len()],
            });
        }

        // 6. Stoneshard Roadside Wild Foraging Nodes (herbs, lotus & orchard fruit along the open road!)
        let base_rn = self.resource_nodes.len() as u8;
        let road_nodes: &[(u8, WorldRegionId, i32, i32)] = &[
            (0, WorldRegionId::QingheTown, -8_400, 74_200), // 野山参 outside 杏花村
            (1, WorldRegionId::QingheTown, -8_600, 90_600), // 紫云灵芝 by 翠溪北岸
            (3, WorldRegionId::QingheTown, 8_200, 91_200),  // 翠竹笋 by 翠溪东岸
            (4, WorldRegionId::QingheTown, -7_800, 98_200), // 白玉莲藕 by 翠溪南岸
            (0, WorldRegionId::SuzhouPeachTerrace, -24_200, 174_600), // 姑苏林间灵草
            (1, WorldRegionId::SuzhouPeachTerrace, -30_800, 179_800), // 古墓岩畔灵芝
        ];
        for (i, &(mat, reg, rx, rz)) in road_nodes.iter().enumerate() {
            self.resource_nodes.push(ResourceNodeDef {
                id: base_rn + i as u8,
                material_u8: mat,
                region: reg,
                x_mm: rx,
                z_mm: rz,
                y_mm: 22,
            });
        }

        // 7. Strict Open-Road Carriageway Clearance Pass: guarantee moving Trade Coaches & mounted riders
        //    have a 100% unobstructed 6.4 m lane on South Post-Road (`z=44..124 m`), Village Lane,
        //    Suzhou West Boulevard (`x=-17.2..-12.8 m, z=122..166 m`) & Crypt Forest Trail!
        self.trees.retain(|t| {
            let on_south_hwy =
                (-4_800..=4_800).contains(&t.x_mm) && (44_000..=124_000).contains(&t.z_mm);
            let on_village_lane =
                (-24_000..=-3_000).contains(&t.x_mm) && (59_500..=66_500).contains(&t.z_mm);
            let on_teashed =
                (3_500..=19_000).contains(&t.x_mm) && (74_000..=83_500).contains(&t.z_mm);
            let on_suzhou_ave =
                (-17_800..=-12_200).contains(&t.x_mm) && (122_000..=168_000).contains(&t.z_mm);
            let on_crypt_trail =
                (-36_500..=-14_000).contains(&t.x_mm) && (173_000..=186_000).contains(&t.z_mm);
            !(on_south_hwy || on_village_lane || on_teashed || on_suzhou_ave || on_crypt_trail)
        });
        self.rocks.retain(|r| {
            let on_south_hwy =
                (-4_500..=4_500).contains(&r.x_mm) && (44_000..=124_000).contains(&r.z_mm);
            let on_suzhou_ave =
                (-17_500..=-12_500).contains(&r.x_mm) && (122_000..=168_000).contains(&r.z_mm);
            let on_crypt_trail =
                (-36_000..=-15_000).contains(&r.x_mm) && (173_500..=185_500).contains(&r.z_mm);
            !(on_south_hwy || on_suzhou_ave || on_crypt_trail)
        });
        for p in &mut self.props {
            if p.building_id.is_none()
                && p.kind.is_solid()
                && (-3_500..=3_500).contains(&p.x_mm)
                && (45_000..=123_000).contains(&p.z_mm)
            {
                p.x_mm = if p.x_mm < 0 { -5_200 } else { 5_200 };
            }
        }
    }

    /// M54: Sacred Mountain Peaks — **Region 10: Mt. Huashan (`西岳华山 · 千尺幢 · 苍龙岭 · 华山派剑宗`, 0 → 32 m)**
    /// and **Region 11: Mt. Emei (`峨眉金顶 · 九十九道拐 · 洗象池 · 舍身崖云海 · 华藏金顶`, 0 → 36 m)**,
    /// plus Windcliff gatehouse apron micro-foliage & boulder breakup (remediating M51 `m51_11` flat apron).
    fn apply_m54_huashan_and_emei(&mut self) {
        let mut next_plat_id = self
            .terrain_platforms
            .iter()
            .map(|p| p.id)
            .max()
            .unwrap_or(0)
            .saturating_add(1);
        let mut next_ramp_id = self
            .terrain_ramps
            .iter()
            .map(|r| r.id)
            .max()
            .unwrap_or(0)
            .saturating_add(1);

        // =====================================================================
        // 1. REGION 10: 西岳华山 · 千尺幢 · 苍龙岭 · 华山派剑宗 (`x:-236..-168m, z:116..212m`)
        // =====================================================================
        // Trailhead Plaza (`华山玉泉院山门`, y = 0 m)
        self.floor(
            -214_000,
            -190_000,
            194_000,
            210_000,
            24,
            FloorStyle::CourtyardStone,
        );
        self.gates.push(LandmarkGateDef {
            x_mm: -202_000,
            z_mm: 198_000,
            yaw_u16: 0,
        });
        self.wayposts.push(WaypostDef {
            region: WorldRegionId::HuashanPrecipice,
            name_zh: "华山玉泉驿",
            x_mm: -202_000,
            z_mm: 204_000,
        });
        // Ramp 1: `青柯坪古道` (0 -> 9.0 m)
        self.terrain_ramps.push(TerrainRampDef {
            id: next_ramp_id,
            min_x: -206_000,
            max_x: -198_000,
            min_z: 180_000,
            max_z: 194_000,
            base_y_mm: 24,
            top_y_mm: 9_000,
            ascend_axis: 3, // ascending -Z
            step_count: 22,
        });
        next_ramp_id = next_ramp_id.saturating_add(1);

        // Tier 1: `回心石亭坪` (9.0 m Pilgrim Rest Pavilion Terrace!)
        self.terrain_platforms.push(TerrainPlatformDef {
            id: next_plat_id,
            name_zh: "华山 · 回心石亭坪",
            region: WorldRegionId::HuashanPrecipice,
            min_x: -212_000,
            max_x: -192_000,
            min_z: 169_000,
            max_z: 180_000,
            top_y_mm: 9_000,
            style: FloorStyle::CourtyardStone,
            is_mountain_cliff: true,
        });
        next_plat_id = next_plat_id.saturating_add(1);

        // Ramp 2: `千尺幢 · 铁索百丈险阶` (9.0 -> 22.0 m narrow steep granite gorge stair!)
        self.terrain_ramps.push(TerrainRampDef {
            id: next_ramp_id,
            min_x: -204_500,
            max_x: -199_500,
            min_z: 155_000,
            max_z: 169_000,
            base_y_mm: 9_000,
            top_y_mm: 22_000,
            ascend_axis: 3,
            step_count: 28,
        });
        next_ramp_id = next_ramp_id.saturating_add(1);

        // Towering sheer Mesozoic granite gorge flanks framing `千尺幢`
        for (min_x, max_x, min_z, max_z, top_y, lbl) in [
            (
                -224_000,
                -206_000,
                152_000,
                174_000,
                29_500,
                "华山 · 西壁绝岩",
            ),
            (
                -198_000,
                -180_000,
                152_000,
                174_000,
                27_500,
                "华山 · 东壁绝岩",
            ),
            (
                -236_000,
                -220_000,
                118_000,
                148_000,
                39_000,
                "西岳 · 莲花绝峰",
            ),
            (
                -184_000,
                -168_000,
                118_000,
                148_000,
                36_500,
                "西岳 · 落雁孤峰",
            ),
        ] {
            self.terrain_platforms.push(TerrainPlatformDef {
                id: next_plat_id,
                name_zh: lbl,
                region: WorldRegionId::HuashanPrecipice,
                min_x,
                max_x,
                min_z,
                max_z,
                top_y_mm: top_y,
                style: FloorStyle::CourtyardStone,
                is_mountain_cliff: true,
            });
            next_plat_id = next_plat_id.saturating_add(1);
        }

        // Tier 2: `百尺峡石台` (22.0 m)
        self.terrain_platforms.push(TerrainPlatformDef {
            id: next_plat_id,
            name_zh: "华山 · 百尺峡石台",
            region: WorldRegionId::HuashanPrecipice,
            min_x: -206_500,
            max_x: -197_500,
            min_z: 150_000,
            max_z: 155_000,
            top_y_mm: 22_000,
            style: FloorStyle::CourtyardStone,
            is_mountain_cliff: true,
        });
        next_plat_id = next_plat_id.saturating_add(1);

        // Ramp 3: `苍龙岭 · 绝壁刃脊` (22.0 -> 32.0 m dramatic 3.6m knife-edge granite spine!)
        self.terrain_ramps.push(TerrainRampDef {
            id: next_ramp_id,
            min_x: -203_800,
            max_x: -200_200,
            min_z: 136_000,
            max_z: 150_000,
            base_y_mm: 22_000,
            top_y_mm: 32_000,
            ascend_axis: 3,
            step_count: 24,
        });
        next_ramp_id = next_ramp_id.saturating_add(1);

        // Tier 3 Summit: `华山派 · 朝阳剑阁与思过崖` (32.0 m monumental granite summit plateau!)
        self.terrain_platforms.push(TerrainPlatformDef {
            id: next_plat_id,
            name_zh: "华山派 · 朝阳剑阁与思过崖",
            region: WorldRegionId::HuashanPrecipice,
            min_x: -218_000,
            max_x: -186_000,
            min_z: 118_000,
            max_z: 136_000,
            top_y_mm: 32_000,
            style: FloorStyle::CourtyardStone,
            is_mountain_cliff: true,
        });
        next_plat_id = next_plat_id.saturating_add(1);

        // Huashan chasm waterfall & dramatic alpine rocks/trees
        self.waterfalls.push(WaterfallDef {
            x_mm: -216_500,
            z_mm: 156_000,
            top_y_mm: 29_500,
            bottom_y_mm: 0,
            width_mm: 3_600,
        });
        for &(tx, tz, kind, sc) in &[
            (-212_000, 198_000, TreeKind::CliffCypress, 11_800),
            (-192_000, 196_000, TreeKind::Pine, 11_200),
            (-216_000, 184_000, TreeKind::CliffCypress, 12_500),
            (-188_000, 182_000, TreeKind::Pine, 12_000),
            (-214_000, 124_000, TreeKind::CliffCypress, 10_800),
            (-189_000, 124_000, TreeKind::CliffCypress, 11_000),
        ] {
            self.trees.push(TreeDef {
                x_mm: tx,
                z_mm: tz,
                kind,
                scale_bps: sc,
            });
        }
        for &(rx, rz, sc) in &[
            (-210_000, 192_000, 12_500),
            (-194_000, 188_000, 14_000),
            (-210_000, 174_000, 11_500),
            (-214_000, 132_000, 13_000),
            (-190_000, 131_000, 12_500),
        ] {
            self.rocks.push(RockDef {
                x_mm: rx,
                z_mm: rz,
                scale_bps: sc,
                yaw_u16: ((rx.unsigned_abs() * 7) & 0xFFFF) as u16,
                is_taihu: false,
            });
        }
        for &(lx, lz, ly) in &[
            (-207_000, 197_000, 24),
            (-197_000, 197_000, 24),
            (-208_000, 174_000, 9_000),
            (-196_000, 174_000, 9_000),
            (-210_000, 131_000, 32_000),
            (-194_000, 131_000, 32_000),
        ] {
            self.prop(None, PropKind::StoneLantern, lx, lz, ly, 0);
        }

        // =====================================================================
        // 2. REGION 11: 峨眉金顶 · 九十九道拐 · 洗象池 · 舍身崖云海 · 华藏金顶 (`x:166..236m, z:116..212m`)
        // =====================================================================
        // Trailhead (`清音阁山门`, y = 0 m)
        self.floor(
            188_000,
            214_000,
            194_000,
            210_000,
            24,
            FloorStyle::CourtyardStone,
        );
        self.gates.push(LandmarkGateDef {
            x_mm: 201_000,
            z_mm: 198_000,
            yaw_u16: 0,
        });
        self.wayposts.push(WaypostDef {
            region: WorldRegionId::EmeiCloudSummit,
            name_zh: "峨眉清音驿",
            x_mm: 201_000,
            z_mm: 204_000,
        });
        // Ramp 1: `九十九道拐 · 蜀山苍翠竹阶` (0 -> 12.0 m)
        self.terrain_ramps.push(TerrainRampDef {
            id: next_ramp_id,
            min_x: 197_000,
            max_x: 205_000,
            min_z: 178_000,
            max_z: 194_000,
            base_y_mm: 24,
            top_y_mm: 12_000,
            ascend_axis: 3,
            step_count: 24,
        });
        next_ramp_id = next_ramp_id.saturating_add(1);

        // Tier 1: `洗象池 · 翠泉歇脚坪` (12.0 m Elephant-Bathing Spring Pavilion Terrace!)
        self.terrain_platforms.push(TerrainPlatformDef {
            id: next_plat_id,
            name_zh: "峨眉 · 洗象池翠泉坪",
            region: WorldRegionId::EmeiCloudSummit,
            min_x: 188_000,
            max_x: 214_000,
            min_z: 166_000,
            max_z: 178_000,
            top_y_mm: 12_000,
            style: FloorStyle::CourtyardStone,
            is_mountain_cliff: true,
        });
        next_plat_id = next_plat_id.saturating_add(1);

        // Ramp 2: `雷洞坪 · 穿云天梯` (12.0 -> 36.0 m soaring straight ABOVE the Sea of Clouds!)
        self.terrain_ramps.push(TerrainRampDef {
            id: next_ramp_id,
            min_x: 197_500,
            max_x: 204_500,
            min_z: 144_000,
            max_z: 166_000,
            base_y_mm: 12_000,
            top_y_mm: 36_000,
            ascend_axis: 3,
            step_count: 36,
        });

        // Lush Sichuan flanking cloud-wreathed mountain shoulders & twin waterfalls
        for (min_x, max_x, min_z, max_z, top_y, lbl) in [
            (
                168_000,
                187_000,
                148_000,
                180_000,
                24_500,
                "峨眉 · 千佛青峰",
            ),
            (
                215_000,
                234_000,
                148_000,
                180_000,
                25_500,
                "峨眉 · 万佛翠岭",
            ),
            (
                166_000,
                183_000,
                120_000,
                144_000,
                32_000,
                "峨眉 · 卧云西崖",
            ),
            (
                219_000,
                236_000,
                120_000,
                144_000,
                34_000,
                "峨眉 · 普贤东峰",
            ),
        ] {
            self.terrain_platforms.push(TerrainPlatformDef {
                id: next_plat_id,
                name_zh: lbl,
                region: WorldRegionId::EmeiCloudSummit,
                min_x,
                max_x,
                min_z,
                max_z,
                top_y_mm: top_y,
                style: FloorStyle::CourtyardStone,
                is_mountain_cliff: true,
            });
            next_plat_id = next_plat_id.saturating_add(1);
        }

        // Tier 2 Summit: `峨眉派 · 金顶华藏寺` (36.0 m above the Golden Sea of Clouds!)
        self.terrain_platforms.push(TerrainPlatformDef {
            id: next_plat_id,
            name_zh: "峨眉派 · 金顶华藏寺",
            region: WorldRegionId::EmeiCloudSummit,
            min_x: 184_000,
            max_x: 218_000,
            min_z: 121_000,
            max_z: 144_000,
            top_y_mm: 36_000,
            style: FloorStyle::CourtyardStone,
            is_mountain_cliff: true,
        });
        next_plat_id = next_plat_id.saturating_add(1);

        // Cantilevered `舍身崖` cliff overlook (`z: 115..121 m, y = 36.0 m`) hanging directly over the Cloud Sea!
        self.terrain_platforms.push(TerrainPlatformDef {
            id: next_plat_id,
            name_zh: "峨眉金顶 · 舍身崖云海观台",
            region: WorldRegionId::EmeiCloudSummit,
            min_x: 195_000,
            max_x: 207_000,
            min_z: 115_000,
            max_z: 121_000,
            top_y_mm: 36_000,
            style: FloorStyle::CourtyardStone,
            is_mountain_cliff: true,
        });

        self.waterfalls.push(WaterfallDef {
            x_mm: 185_500,
            z_mm: 172_000,
            top_y_mm: 24_500,
            bottom_y_mm: 0,
            width_mm: 4_200,
        });
        self.waterfalls.push(WaterfallDef {
            x_mm: 216_500,
            z_mm: 168_000,
            top_y_mm: 25_500,
            bottom_y_mm: 0,
            width_mm: 3_600,
        });
        for &(tx, tz, kind, sc) in &[
            (189_000, 198_000, TreeKind::Ginkgo, 12_500),
            (213_000, 198_000, TreeKind::Willow, 12_200),
            (191_000, 186_000, TreeKind::Pine, 12_500),
            (211_000, 186_000, TreeKind::CliffCypress, 12_200),
            (190_000, 174_000, TreeKind::Maple, 11_800),
            (212_000, 174_000, TreeKind::Pine, 11_600),
            (188_000, 136_000, TreeKind::CliffCypress, 10_800),
            (214_000, 136_000, TreeKind::CliffCypress, 10_800),
        ] {
            self.trees.push(TreeDef {
                x_mm: tx,
                z_mm: tz,
                kind,
                scale_bps: sc,
            });
        }
        for &(lx, lz, ly) in &[
            (196_000, 197_000, 24),
            (206_000, 197_000, 24),
            (194_000, 172_000, 12_000),
            (208_000, 172_000, 12_000),
            (192_000, 129_000, 36_000),
            (210_000, 129_000, 36_000),
        ] {
            self.prop(None, PropKind::StoneLantern, lx, lz, ly, 0);
        }

        // =====================================================================
        // 3. M51 Follow-Up: Windcliff Gatehouse Outer Meadow Apron Micro-Foliage & Boulder Breakup
        // =====================================================================
        for &(rx, rz, sc) in &[
            (-131_000, -76_000, 11_500),
            (-116_000, -75_000, 12_500),
            (-129_000, -69_000, 13_500),
            (-118_000, -69_500, 11_000),
        ] {
            self.rocks.push(RockDef {
                x_mm: rx,
                z_mm: rz,
                scale_bps: sc,
                yaw_u16: ((rx.unsigned_abs() * 11) & 0xFFFF) as u16,
                is_taihu: false,
            });
        }
        for &(tx, tz, kind, sc) in &[
            (-133_500, -73_000, TreeKind::CliffCypress, 10_800),
            (-114_500, -73_500, TreeKind::Pine, 11_200),
            (-131_000, -81_000, TreeKind::Pine, 9_600),
            (-116_000, -81_000, TreeKind::CliffCypress, 9_600),
        ] {
            self.trees.push(TreeDef {
                x_mm: tx,
                z_mm: tz,
                kind,
                scale_bps: sc,
            });
        }
    }

    /// M56: Region 12 — **Quanzhou Maritime Silk Road Port (`泉州刺桐港 · 市舶司`, `x: 16..94 m, z: -218..-138 m`)**:
    /// granite seawall promenade, Customs Superintendency plaza, twin walkable deep-water timber jetties,
    /// maritime spice & celadon market stalls, coastal banyan/pine headlands & harbor waypost `刺桐海驿`.
    fn apply_m56_quanzhou_maritime_port(&mut self) {
        let mut next_plat_id = self
            .terrain_platforms
            .iter()
            .map(|p| p.id)
            .max()
            .unwrap_or(0)
            .saturating_add(1);

        // Coastal granite seawall quay & customs plaza (`x: 20..88 m, z: -169..-142 m`, elevated to `0.26 m` above sea!)
        self.terrain_platforms.push(TerrainPlatformDef {
            id: next_plat_id,
            name_zh: "泉州刺桐港 · 市舶司海埠",
            region: WorldRegionId::QuanzhouPort,
            min_x: 20_000,
            max_x: 88_000,
            min_z: -169_000,
            max_z: -142_000,
            top_y_mm: 260,
            style: FloorStyle::CourtyardStone,
            is_mountain_cliff: false,
        });
        next_plat_id = next_plat_id.saturating_add(1);
        self.floor(
            30_000,
            78_000,
            -166_000,
            -146_000,
            274,
            FloorStyle::ClaySettsLane,
        );
        // Ceremonial coastal Paifang & `刺桐海驿` Maritime Waypost
        self.gates.push(LandmarkGateDef {
            x_mm: 54_000,
            z_mm: -149_000,
            yaw_u16: 0,
        });
        self.wayposts.push(WaypostDef {
            region: WorldRegionId::QuanzhouPort,
            name_zh: "刺桐海驿",
            x_mm: 54_000,
            z_mm: -145_500,
        });
        // Twin walkable deep-water timber cargo jetties (`西/东栈桥码头`, `y = 0.50 m` over sea water, `z: -194..-168 m`)
        for (lbl, x0, x1) in [
            ("刺桐港 · 西栈桥货埠", 36_000, 44_000),
            ("刺桐港 · 东栈桥货埠", 64_000, 72_000),
        ] {
            self.terrain_platforms.push(TerrainPlatformDef {
                id: next_plat_id,
                name_zh: lbl,
                region: WorldRegionId::QuanzhouPort,
                min_x: x0,
                max_x: x1,
                min_z: -194_000,
                max_z: -168_000,
                top_y_mm: 500,
                style: FloorStyle::BridgeTimber,
                is_mountain_cliff: false,
            });
            next_plat_id = next_plat_id.saturating_add(1);
        }
        // Maritime Silk Road spice, frankincense & Longquan porcelain stalls lining the seawall quay
        self.stalls.push(StallDef {
            x_mm: 40_500,
            z_mm: -161_500,
            half_w_mm: 2_100,
            half_d_mm: 1_200,
            canopy_rgb: [0.76, 0.20, 0.14],
            stripe_rgb: [0.94, 0.78, 0.36],
            label: "蕃商乳香胡椒行",
        });
        self.stalls.push(StallDef {
            x_mm: 67_500,
            z_mm: -161_500,
            half_w_mm: 2_100,
            half_d_mm: 1_200,
            canopy_rgb: [0.16, 0.42, 0.48],
            stripe_rgb: [0.90, 0.84, 0.62],
            label: "海丝龙泉青瓷栈",
        });
        // Seawall mooring bollards & carved granite harbor lanterns
        for bx in (24_000..=84_000).step_by(6_000) {
            if !(36_000..=44_000).contains(&bx) && !(64_000..=72_000).contains(&bx) {
                self.curbs.push(CurbStripDef {
                    min_x: bx - 140,
                    max_x: bx + 140,
                    min_z: -168_800,
                    max_z: -168_520,
                    height_mm: 560,
                    is_bollard: true,
                });
            }
        }
        // M66: Fix jetty stone lanterns flush atop `500 mm` timber jetty decks (previously sunk at 280 mm!)
        for &(lx, lz, ly) in &[
            (47_000, -166_500, 28),
            (61_000, -166_500, 28),
            (42_600, -172_000, 500),
            (42_600, -184_000, 500),
            (65_400, -172_000, 500),
            (65_400, -184_000, 500),
            (46_500, -150_000, 44),
            (61_500, -150_000, 44),
        ] {
            self.prop(None, PropKind::StoneLantern, lx, lz, ly, 0);
        }
        // M66: Spice & Longquan porcelain stoneware amphora stacks flanking Quanzhou quay customs stalls
        for &(ax, az, yaw) in &[
            (37_200, -161_500, 4_000u16),
            (43_800, -161_500, 20_000),
            (64_200, -161_500, 36_000),
            (70_800, -161_500, 52_000),
        ] {
            self.prop(None, PropKind::AmphoraCluster, ax, az, 28, yaw);
        }
        // Subtropical Fujian headland greenery & granite shoreline boulders
        for &(tx, tz, kind, sc) in &[
            (22_000, -150_000, TreeKind::Willow, 12_600),
            (23_500, -163_000, TreeKind::CliffCypress, 11_800),
            (86_000, -150_000, TreeKind::Ginkgo, 12_400),
            (84_500, -163_000, TreeKind::Pine, 11_800),
            (33_000, -145_000, TreeKind::Maple, 11_500),
            (75_000, -145_000, TreeKind::Willow, 12_200),
        ] {
            self.trees.push(TreeDef {
                x_mm: tx,
                z_mm: tz,
                kind,
                scale_bps: sc,
            });
        }
        for &(rx, rz, sc) in &[
            (21_000, -167_000, 13_000),
            (87_000, -167_000, 13_500),
            (25_500, -144_000, 11_200),
            (82_500, -144_000, 11_500),
        ] {
            self.rocks.push(RockDef {
                x_mm: rx,
                z_mm: rz,
                scale_bps: sc,
                yaw_u16: ((rx.unsigned_abs() * 19) & 0xFFFF) as u16,
                is_taihu: false,
            });
        }
    }

    /// M59: Region 13 — **Songshan Shaolin Monastery & Dharma Cave (`嵩山少林 · 达摩石窟`, `x: -242..-174 m, z: -224..-136 m`)**.
    fn apply_m59_songshan_shaolin(&mut self) {
        let mut next_plat_id = self
            .terrain_platforms
            .iter()
            .map(|p| p.id)
            .max()
            .unwrap_or(0)
            .saturating_add(1);
        let mut next_ramp_id = self
            .terrain_ramps
            .iter()
            .map(|r| r.id)
            .max()
            .unwrap_or(0)
            .saturating_add(1);

        // Lower Monastery Courtyard & UNESCO Pagoda Forest (`少林山门 · 塔林`, `0 m`)
        self.floor(
            -232_000,
            -184_000,
            -158_000,
            -139_000,
            32,
            FloorStyle::CourtyardStone,
        );
        self.floor(
            -213_000,
            -203_000,
            -158_000,
            -140_000,
            46,
            FloorStyle::FlagstoneStreet,
        );
        self.wayposts.push(WaypostDef {
            region: WorldRegionId::SongshanShaolin,
            name_zh: "少林山门驿",
            x_mm: -208_000,
            z_mm: -142_500,
        });
        // M69 Wave 1 Continent Macro-Region Imperial Post-Stations (`2.87–5.24 km` from Qinghe Hub!)
        self.wayposts.push(WaypostDef {
            region: WorldRegionId::LinanWestLake,
            name_zh: "临安苏堤驿",
            x_mm: 1_850_000,
            z_mm: 2_212_000,
        });
        self.wayposts.push(WaypostDef {
            region: WorldRegionId::ChengduBrocade,
            name_zh: "成都锦官驿",
            x_mm: -3_200_000,
            z_mm: 1_664_000,
        });
        self.wayposts.push(WaypostDef {
            region: WorldRegionId::DunhuangMogao,
            name_zh: "敦煌鸣沙驿",
            x_mm: -4_800_000,
            z_mm: -2_086_000,
        });
        // M70 Wave 2 Continent Macro-Region Imperial Post-Stations (`2.16–3.95 km` from Qinghe Hub!)
        self.wayposts.push(WaypostDef {
            region: WorldRegionId::LuoyangLongmen,
            name_zh: "洛阳龙门驿",
            x_mm: -1_450_000,
            z_mm: -1_586_000,
        });
        self.wayposts.push(WaypostDef {
            region: WorldRegionId::YangzhouCanal,
            name_zh: "扬州运河驿",
            x_mm: 2_100_000,
            z_mm: 666_000,
        });
        self.wayposts.push(WaypostDef {
            region: WorldRegionId::YanyunPass,
            name_zh: "燕云居庸驿",
            x_mm: -650_000,
            z_mm: -3_884_000,
        });
        // M71 Wave 3 Capstone Imperial Post-Stations (`3.72–4.87 km` from Qinghe Hub — 21/21 Complete!)
        self.wayposts.push(WaypostDef {
            region: WorldRegionId::GuangzhouFanfang,
            name_zh: "广州蕃坊驿",
            x_mm: 1_600_000,
            z_mm: 4_598_000,
        });
        self.wayposts.push(WaypostDef {
            region: WorldRegionId::TaishanAscent,
            name_zh: "东岳泰山驿",
            x_mm: 3_400_000,
            z_mm: -1_484_000,
        });
        // M91 Wave 4 Frontier Imperial Post-Stations (24/24 Complete — 0 remaining MacroPlanned frontiers!)
        self.wayposts.push(WaypostDef {
            region: WorldRegionId::HengshanYuelu,
            name_zh: "南岳岳麓驿",
            x_mm: -400_000,
            z_mm: 3_514_000,
        });
        self.wayposts.push(WaypostDef {
            region: WorldRegionId::JianmenPass,
            name_zh: "剑门雄关驿",
            x_mm: -3_600_000,
            z_mm: -184_000,
        });
        self.wayposts.push(WaypostDef {
            region: WorldRegionId::BaidiThreeGorges,
            name_zh: "白帝夔门驿",
            x_mm: -1_850_000,
            z_mm: 2_656_000,
        });
        // M94 Wave 5A Corridor City Post-Stations (27/27 Playable Regions — 93.9% Empire Coverage!)
        self.wayposts.push(WaypostDef {
            region: WorldRegionId::JingdezhenKiln,
            name_zh: "景德御窑驿",
            x_mm: 3_600_000,
            z_mm: 2_412_000,
        });
        self.wayposts.push(WaypostDef {
            region: WorldRegionId::WuchangYellowCrane,
            name_zh: "武昌黄鹤驿",
            x_mm: -400_000,
            z_mm: 1_758_000,
        });
        self.wayposts.push(WaypostDef {
            region: WorldRegionId::LushanWhiteDeer,
            name_zh: "庐山白鹿驿",
            x_mm: 3_400_000,
            z_mm: 4_212_000,
        });
        // M96 Wave 5B Final Graduation Post-Stations (31/31 Playable Regions — 100.0% 23/23 Empire!)
        self.wayposts.push(WaypostDef {
            region: WorldRegionId::BianheCanalLock,
            name_zh: "汴河闸驿",
            x_mm: 1_450_000,
            z_mm: -1_588_000,
        });
        self.wayposts.push(WaypostDef {
            region: WorldRegionId::CangzhouSaltGranary,
            name_zh: "沧州盐驿",
            x_mm: 1_550_000,
            z_mm: -3_738_000,
        });
        self.wayposts.push(WaypostDef {
            region: WorldRegionId::LuzhouTeaPost,
            name_zh: "庐州茶马驿",
            x_mm: 4_100_000,
            z_mm: 512_000,
        });
        self.wayposts.push(WaypostDef {
            region: WorldRegionId::ZigongSaltWell,
            name_zh: "自贡盐井驿",
            x_mm: -3_400_000,
            z_mm: 3_612_000,
        });
        self.gates.push(LandmarkGateDef {
            x_mm: -208_000,
            z_mm: -147_000,
            yaw_u16: 0,
        });
        // M66: Ceremonial stone lanterns, ancient Songshan pines/cypresses & mossy boulders framing the Shaolin gate courtyard
        for &(lx, lz) in &[
            (-214_600, -142_200),
            (-201_400, -142_200),
            (-213_600, -151_500),
            (-202_400, -151_500),
            (-213_600, -156_800),
            (-202_400, -156_800),
        ] {
            self.prop(None, PropKind::StoneLantern, lx, lz, 36, 0);
        }
        for &(tx, tz, kind, sc) in &[
            (-233_500, -143_500, TreeKind::Pine, 12_800),
            (-229_500, -157_500, TreeKind::CliffCypress, 12_200),
            (-216_500, -160_500, TreeKind::Pine, 11_400),
            (-182_500, -143_500, TreeKind::Pine, 12_800),
            (-186_500, -157_500, TreeKind::CliffCypress, 12_200),
            (-199_500, -160_500, TreeKind::Pine, 11_400),
        ] {
            self.trees.push(TreeDef {
                x_mm: tx,
                z_mm: tz,
                kind,
                scale_bps: sc,
            });
        }
        for &(rx, rz, sc) in &[
            (-230_800, -145_200, 12_600),
            (-226_400, -158_400, 11_400),
            (-215_200, -159_200, 10_600),
            (-185_200, -145_200, 12_600),
            (-189_600, -158_400, 11_400),
            (-200_800, -159_200, 10_600),
        ] {
            self.rocks.push(RockDef {
                x_mm: rx,
                z_mm: rz,
                scale_bps: sc,
                yaw_u16: ((rx.unsigned_abs() * 23) & 0xFFFF) as u16,
                is_taihu: false,
            });
        }

        // Ramp 1: `少林禅武青石阶` (`0 -> 14.0 m`, ascending `-Z`)
        self.terrain_ramps.push(TerrainRampDef {
            id: next_ramp_id,
            min_x: -212_500,
            max_x: -203_500,
            min_z: -174_000,
            max_z: -158_000,
            base_y_mm: 0,
            top_y_mm: 14_000,
            ascend_axis: 3,
            step_count: 28,
        });
        next_ramp_id = next_ramp_id.saturating_add(1);

        // Tier 1: `少林演武坪 · 梅花桩阵` (`14.0 m` Pilgrim Rest & Martial Stakes Terrace!)
        self.terrain_platforms.push(TerrainPlatformDef {
            id: next_plat_id,
            name_zh: "少林禅武坪 · 梅花桩阵",
            region: WorldRegionId::SongshanShaolin,
            min_x: -228_000,
            max_x: -188_000,
            min_z: -182_000,
            max_z: -174_000,
            top_y_mm: 14_000,
            style: FloorStyle::CourtyardStone,
            is_mountain_cliff: true,
        });
        next_plat_id = next_plat_id.saturating_add(1);

        // Ramp 2: `大雄宝殿丹陛长阶` (`14.0 -> 26.0 m`, ascending `-Z`)
        self.terrain_ramps.push(TerrainRampDef {
            id: next_ramp_id,
            min_x: -212_500,
            max_x: -203_500,
            min_z: -194_000,
            max_z: -182_000,
            base_y_mm: 14_000,
            top_y_mm: 26_000,
            ascend_axis: 3,
            step_count: 24,
        });
        next_ramp_id = next_ramp_id.saturating_add(1);

        // Tier 2: `嵩山少林 · 大雄宝殿演武场` (`26.0 m` Main Monastery Hall & Vajra Abbot Arena!)
        self.terrain_platforms.push(TerrainPlatformDef {
            id: next_plat_id,
            name_zh: "嵩山少林 · 大雄宝殿演武场",
            region: WorldRegionId::SongshanShaolin,
            min_x: -228_000,
            max_x: -188_000,
            min_z: -206_000,
            max_z: -194_000,
            top_y_mm: 26_000,
            style: FloorStyle::JadeMarbleDais,
            is_mountain_cliff: true,
        });
        next_plat_id = next_plat_id.saturating_add(1);

        // Ramp 3: `五乳峰达摩石径` (`26.0 -> 34.0 m`, west flank clear of `大雄宝殿`!)
        self.terrain_ramps.push(TerrainRampDef {
            id: next_ramp_id,
            min_x: -225_500,
            max_x: -219_000,
            min_z: -213_000,
            max_z: -205_000,
            base_y_mm: 26_000,
            top_y_mm: 34_000,
            ascend_axis: 3,
            step_count: 18,
        });

        // Tier 3 Summit: `五乳峰 · 达摩面壁石窟` (`34.0 m` Sacred Cliff Grotto Summit!)
        self.terrain_platforms.push(TerrainPlatformDef {
            id: next_plat_id,
            name_zh: "五乳峰 · 达摩面壁石窟",
            region: WorldRegionId::SongshanShaolin,
            min_x: -226_000,
            max_x: -192_000,
            min_z: -222_000,
            max_z: -213_000,
            top_y_mm: 34_000,
            style: FloorStyle::CourtyardStone,
            is_mountain_cliff: true,
        });

        // Songshan ancient ginkgos, cliff cypresses & temple pines (kept strictly clear of sightlines!)
        for &(tx, tz, kind, sc) in &[
            (-234_000, -146_000, TreeKind::Ginkgo, 12_800),
            (-182_000, -146_000, TreeKind::Ginkgo, 12_600),
            (-233_000, -162_000, TreeKind::CliffCypress, 12_200),
            (-183_000, -162_000, TreeKind::Pine, 12_000),
            (-229_500, -177_500, TreeKind::Ginkgo, 11_400),
            (-186_500, -177_500, TreeKind::Maple, 11_600),
            (-229_000, -199_000, TreeKind::CliffCypress, 11_200),
            (-187_000, -199_000, TreeKind::Ginkgo, 11_400),
        ] {
            self.trees.push(TreeDef {
                x_mm: tx,
                z_mm: tz,
                kind,
                scale_bps: sc,
            });
        }
        for &(rx, rz, sc) in &[
            (-230_000, -156_000, 12_500),
            (-186_000, -156_000, 12_500),
            (-224_000, -214_500, 11_500),
            (-193_500, -215_000, 11_800),
        ] {
            self.rocks.push(RockDef {
                x_mm: rx,
                z_mm: rz,
                scale_bps: sc,
                yaw_u16: ((rx.unsigned_abs() * 23) & 0xFFFF) as u16,
                is_taihu: false,
            });
        }
    }

    /// Queries all `CivicVenueAnchor` entries in `region` offering `cap`.
    pub fn civic_venues_for_capability(
        &self,
        region: WorldRegionId,
        cap: crate::SiteCapability,
    ) -> Vec<&crate::CivicVenueAnchor> {
        self.civic_venues
            .iter()
            .filter(|v| v.region == region && v.has_capability(cap))
            .collect()
    }

    /// Finds the nearest `CivicVenueAnchor` in `region` providing `cap` using pure-integer distance.
    pub fn nearest_civic_venue(
        &self,
        region: WorldRegionId,
        cap: crate::SiteCapability,
        x_mm: i32,
        z_mm: i32,
    ) -> Option<&crate::CivicVenueAnchor> {
        self.civic_venues
            .iter()
            .filter(|v| v.region == region && v.has_capability(cap))
            .min_by_key(|v| {
                let dx = i64::from(v.anchor_x_mm - x_mm);
                let dz = i64::from(v.anchor_z_mm - z_mm);
                (dx * dx + dz * dz, v.id)
            })
    }

    /// Removes only stray vegetation, rocks, wild bamboo, overlapping terrain mounds, and
    /// curbed path segments inside a new civic building footprint (plus its south doorway apron),
    /// preserving all existing buildings, stalls, canal infrastructure, and protected corridors.
    fn clear_civic_footprint(&mut self, min_x: i32, max_x: i32, min_z: i32, max_z: i32) {
        let pad = 650;
        let tree_pad = 2_800;
        let south_apron = 2_200;
        self.trees.retain(|t| {
            !(t.x_mm >= min_x - tree_pad
                && t.x_mm <= max_x + tree_pad
                && t.z_mm >= min_z - tree_pad
                && t.z_mm <= max_z + tree_pad.max(south_apron))
        });
        self.rocks.retain(|r| {
            !(r.x_mm >= min_x - pad
                && r.x_mm <= max_x + pad
                && r.z_mm >= min_z - pad
                && r.z_mm <= max_z + south_apron)
        });
        self.ground_cover.retain(|g| {
            !(g.x_mm >= min_x - pad
                && g.x_mm <= max_x + pad
                && g.z_mm >= min_z - pad
                && g.z_mm <= max_z + pad)
        });
        self.mounds.retain(|m| {
            !(m.x_mm + m.rx_mm >= min_x
                && m.x_mm - m.rx_mm <= max_x
                && m.z_mm + m.rz_mm >= min_z
                && m.z_mm - m.rz_mm <= max_z)
        });
        self.curved_paths.retain(|p| {
            let c = i64::from(jianghu_core::cos_bps(p.yaw_u16).abs());
            let s = i64::from(jianghu_core::sin_bps(p.yaw_u16).abs());
            let hl = i64::from(p.length_mm) / 2;
            let hw = i64::from(p.width_mm) / 2;
            let hx = ((hl * c + hw * s) / 10_000) as i32;
            let hz = ((hl * s + hw * c) / 10_000) as i32;
            !(p.cx_mm + hx > min_x
                && p.cx_mm - hx < max_x
                && p.cz_mm + hz > min_z
                && p.cz_mm - hz < max_z)
        });
        self.props.retain(|p| {
            !(p.building_id.is_none()
                && p.kind == PropKind::BambooClump
                && p.x_mm >= min_x - pad
                && p.x_mm <= max_x + pad
                && p.z_mm >= min_z - pad
                && p.z_mm <= max_z + south_apron)
        });
        // Replace any directly overlapping background shell (`is_background_shell`, e.g. S04/S08)
        // and its perimeter walls cleanly when upgrading a shell plot into a walkable civic venue.
        let mut removed_shells = Vec::new();
        self.buildings.retain(|b| {
            let overlaps = b.is_background_shell
                && b.max_x > min_x + 200
                && b.min_x < max_x - 200
                && b.max_z > min_z + 200
                && b.min_z < max_z - 200;
            if overlaps {
                removed_shells.push(b.id);
            }
            !overlaps
        });
        if !removed_shells.is_empty() {
            self.walls
                .retain(|w| !w.building_id.is_some_and(|id| removed_shells.contains(&id)));
        }
    }

    /// Wave-7 (`M115` / `W1`): Adds 8 walkable, data-driven Northern Song cutaway civic venues
    /// in Qinghe Core Hub covering Housing, Food/Watermill/Granary, Silk Textile Workshop,
    /// Opera Theater (`勾栏瓦舍`), Public Bathhouse (`清泉混堂`), and North/South Public Latrines
    /// (`净房井台`) — strictly zero-collision against Long Street, Confectionery, Canal, Hongqiao/
    /// Odyssey south route, Qixia Lotus Garden, and all existing cutaway buildings.
    fn apply_m115_living_civic_infrastructure(&mut self) {
        let t = 340i32;
        let next_bid = |scene: &Self| -> BuildingId {
            scene
                .buildings
                .iter()
                .map(|b| b.id)
                .max()
                .map_or(0, |m| m.saturating_add(1))
        };

        // Helper to emit perimeter walls with a clear south doorway `(door_x0..door_x1)` and
        // optional north doorway `(n_door_x0..n_door_x1)` plus lattice windows for ArchViz lighting.
        #[allow(clippy::too_many_arguments)]
        let emit_cutaway_shell = |scene: &mut Self,
                                  bid: BuildingId,
                                  min_x: i32,
                                  max_x: i32,
                                  min_z: i32,
                                  max_z: i32,
                                  wh: i32,
                                  south_door: (i32, i32),
                                  north_door: Option<(i32, i32)>| {
            // North wall
            if let Some((nx0, nx1)) = north_door {
                scene.wall(
                    Some(bid),
                    min_x,
                    nx0,
                    min_z,
                    min_z + t,
                    wh,
                    false,
                    false,
                    true,
                    false,
                    false,
                );
                scene.wall(
                    Some(bid),
                    nx1,
                    max_x,
                    min_z,
                    min_z + t,
                    wh,
                    false,
                    false,
                    true,
                    false,
                    false,
                );
            } else {
                scene.wall(
                    Some(bid),
                    min_x,
                    max_x,
                    min_z,
                    min_z + t,
                    wh,
                    false,
                    false,
                    true,
                    false,
                    false,
                );
            }
            // West wall (windowed)
            scene.wall(
                Some(bid),
                min_x,
                min_x + t,
                min_z,
                max_z,
                wh,
                false,
                false,
                true,
                false,
                false,
            );
            // East wall (cutaway + windowed)
            scene.wall(
                Some(bid),
                max_x - t,
                max_x,
                min_z,
                max_z,
                wh,
                true,
                false,
                true,
                false,
                false,
            );
            // South front wall split cleanly around doorway (`>= 2,000 mm` clear width!)
            scene.wall(
                Some(bid),
                min_x,
                south_door.0,
                max_z - t,
                max_z,
                wh,
                true,
                false,
                false,
                false,
                false,
            );
            scene.wall(
                Some(bid),
                south_door.1,
                max_x,
                max_z - t,
                max_z,
                wh,
                true,
                false,
                false,
                false,
                false,
            );
        };

        // Parametric W20-3 Northern Song 2-Storey Segmented Residence Builder (`#1216`/`#1219`):
        // Builds a spacious 7-room cutaway Song home with ZERO cramped barracks (`<= 2` beds/room):
        //   1F: Walled `堂屋` (parlor + entry screen + comfortable 34.1° west staircase to 2F),
        //       walled `灶房` (hearth/cistern/jar), walled `盥洗间` (washbasin + privacy screen),
        //       walled `一楼卧房` (1–2 private beds).
        //   2F: `二层廊厅` (landing gallery + basin + bookshelf + dining) + TWO walled private
        //       2-bed suites (`二层北卧房` + `二层南卧房`) with >= 1.0 m aisles around every bed.
        #[allow(clippy::too_many_arguments)]
        let emit_song_2f_residence = |scene: &mut Self,
                                      name_zh: &'static str,
                                      district_zh: &'static str,
                                      banner_text: &'static str,
                                      min_x: i32,
                                      max_x: i32,
                                      min_z: i32,
                                      max_z: i32,
                                      door_x: i32,
                                      north_facing: bool,
                                      beds_1f: u8,
                                      room_names: [&'static str; 7],
                                      roof_tint: [f32; 3],
                                      plaster_tint: [f32; 3],
                                      trim_tint: [f32; 3]|
         -> BuildingId {
            scene.clear_civic_footprint(min_x, max_x, min_z, max_z);
            let bid = next_bid(scene);
            let w = max_x - min_x;
            let d = max_z - min_z;
            let h1 = 3_250;
            let fy1 = h1;
            let h2 = 2_950;
            let split_x = min_x + if w >= 12_800 { 6_500 } else { 6_000 };
            let cz = (min_z + max_z) / 2;
            let z_k = min_z + if d >= 10_200 { 3_400 } else { 3_200 };
            let z_w = min_z + if d >= 10_200 { 6_400 } else { 6_000 };
            let k_mid = (min_z + z_k) / 2;
            let w_mid = (z_k + z_w) / 2;
            let b_mid = (z_w + max_z) / 2;
            let b_door_z = if beds_1f >= 2 { z_w + 1_200 } else { b_mid };
            let parlor_cx = (min_x + 2_100 + split_x) / 2;
            let east_cx = (split_x + max_x) / 2;
            let n2_mid = (min_z + cz) / 2;
            let s2_mid = (cz + max_z) / 2;
            let st_x0 = min_x + 400;
            let st_x1 = min_x + 2_000;
            let st_z0 = cz - 2_400;
            let st_z1 = cz + 2_400;

            scene.buildings.push(BuildingDef {
                id: bid,
                name_zh,
                district_zh,
                banner_text,
                min_x,
                max_x,
                min_z,
                max_z,
                wall_height_mm: h1,
                ridge_height_mm: h1 + h2 + 2_150,
                has_upper_gallery: true,
                is_background_shell: false,
                use_slate_roof: true,
                has_forge_hearth: false,
                roof_tint,
                plaster_tint,
                trim_tint,
            });
            // 1F segmented rooms (`堂屋`, `灶房`, `盥洗间`, `一楼卧房`)
            scene.rooms.push(RoomDef {
                building_id: bid,
                name_zh: room_names[0],
                min_x,
                max_x: split_x,
                min_z,
                max_z,
            });
            scene.rooms.push(RoomDef {
                building_id: bid,
                name_zh: room_names[1],
                min_x: split_x,
                max_x,
                min_z,
                max_z: z_k,
            });
            scene.rooms.push(RoomDef {
                building_id: bid,
                name_zh: room_names[2],
                min_x: split_x,
                max_x,
                min_z: z_k,
                max_z: z_w,
            });
            scene.rooms.push(RoomDef {
                building_id: bid,
                name_zh: room_names[3],
                min_x: split_x,
                max_x,
                min_z: z_w,
                max_z,
            });
            // 1F floors
            scene.floor(
                min_x + 150,
                split_x,
                min_z + 150,
                max_z - 150,
                48,
                FloorStyle::OakParlorPlank,
            );
            scene.floor(
                split_x,
                max_x - 150,
                min_z + 150,
                z_w,
                50,
                FloorStyle::ConstableSlate,
            );
            scene.floor(
                split_x,
                max_x - 150,
                z_w,
                max_z - 150,
                52,
                FloorStyle::CeladonParlorTile,
            );
            // 1F exterior walls (street doorway `door_x ± 1_200` on North or South face)
            let d0 = door_x - 1_200;
            let d1 = door_x + 1_200;
            if north_facing {
                scene.wall(
                    Some(bid),
                    min_x,
                    d0,
                    min_z,
                    min_z + t,
                    h1,
                    false,
                    false,
                    true,
                    false,
                    false,
                );
                scene.wall(
                    Some(bid),
                    d1,
                    max_x,
                    min_z,
                    min_z + t,
                    h1,
                    false,
                    false,
                    true,
                    false,
                    false,
                );
                scene.wall(
                    Some(bid),
                    min_x,
                    max_x,
                    max_z - t,
                    max_z,
                    h1,
                    true,
                    false,
                    true,
                    false,
                    false,
                );
            } else {
                scene.wall(
                    Some(bid),
                    min_x,
                    max_x,
                    min_z,
                    min_z + t,
                    h1,
                    false,
                    false,
                    true,
                    false,
                    false,
                );
                scene.wall(
                    Some(bid),
                    min_x,
                    d0,
                    max_z - t,
                    max_z,
                    h1,
                    true,
                    false,
                    false,
                    false,
                    false,
                );
                scene.wall(
                    Some(bid),
                    d1,
                    max_x,
                    max_z - t,
                    max_z,
                    h1,
                    true,
                    false,
                    false,
                    false,
                    false,
                );
            }
            scene.wall(
                Some(bid),
                min_x,
                min_x + t,
                min_z,
                max_z,
                h1,
                false,
                false,
                true,
                false,
                false,
            );
            scene.wall(
                Some(bid),
                max_x - t,
                max_x,
                min_z,
                max_z,
                h1,
                true,
                false,
                true,
                false,
                false,
            );
            // 1F N-S partition (`split_x`) with 3 dedicated 1.80 m doors (Kitchen / Washroom / Bedroom)
            let ns_segs_1f = [
                (min_z + t, k_mid - 900),
                (k_mid + 900, w_mid - 900),
                (w_mid + 900, b_door_z - 900),
                (b_door_z + 900, max_z - t),
            ];
            for &(sz0, sz1) in &ns_segs_1f {
                if sz1 - sz0 >= 120 {
                    scene.wall(
                        Some(bid),
                        split_x - 110,
                        split_x + 110,
                        sz0,
                        sz1,
                        2_650,
                        true,
                        true,
                        false,
                        false,
                        false,
                    );
                }
            }
            // 1F solid E-W partitions fully walling off Kitchen, Washroom, and 1F Bedroom
            for &ew_z in &[z_k, z_w] {
                scene.wall(
                    Some(bid),
                    split_x + 110,
                    max_x - t,
                    ew_z - 110,
                    ew_z + 110,
                    2_650,
                    true,
                    true,
                    false,
                    false,
                    false,
                );
            }
            // Street doorway leaf
            let door_z = if north_facing { min_z } else { max_z };
            scene.prop_sized(
                Some(bid),
                PropKind::DoorLeaf,
                door_x,
                door_z,
                48,
                0,
                1_760,
                180,
            );
            // 1F Parlor (`堂屋`): bookshelf opposite door, dining set + tabletop pitcher, raised lantern
            // Leaves >= 1.14 m unobstructed main hall corridor fronting all 3 east rooms & west stairs!
            let (shelf_z, shelf_yaw) = if north_facing {
                (max_z - 1_400, 0u16)
            } else {
                (min_z + 1_400, 32_768u16)
            };
            scene.prop(
                Some(bid),
                PropKind::ScrollBookshelf,
                door_x,
                shelf_z,
                48,
                shelf_yaw,
            );
            scene.prop(Some(bid), PropKind::TeaTable, parlor_cx, cz, 48, 0);
            scene.prop(Some(bid), PropKind::WineJar, parlor_cx, cz, 810, 0);
            scene.prop(Some(bid), PropKind::WoodBench, parlor_cx, cz - 1_450, 48, 0);
            scene.prop(Some(bid), PropKind::WoodBench, parlor_cx, cz + 1_450, 48, 0);
            scene.prop_with_light(
                Some(bid),
                PropKind::HangingLantern,
                parlor_cx,
                cz,
                2_900,
                0,
                [1.0, 0.76, 0.42],
                64_000.0,
                9.5,
            );
            // 1F Kitchen (`灶房`): walled utility with wide >= 1.4 m entry pad, cistern, stove & jar
            scene.prop(
                Some(bid),
                PropKind::WaterCistern,
                split_x + 2_250,
                min_z + 1_150,
                50,
                0,
            );
            scene.prop(
                Some(bid),
                PropKind::TeaKettleStove,
                max_x - 1_250,
                min_z + 1_150,
                50,
                0,
            );
            scene.prop(
                Some(bid),
                PropKind::WineJar,
                max_x - 1_100,
                z_k - 900,
                50,
                0,
            );
            scene.prop_with_light(
                Some(bid),
                PropKind::HangingLantern,
                east_cx,
                k_mid,
                2_900,
                0,
                [1.0, 0.72, 0.36],
                54_000.0,
                8.5,
            );
            // 1F Washroom (`盥洗间`): fully walled private hygiene room with wide 1.4 m corridor to basin, stool & ewer
            scene.prop(
                Some(bid),
                PropKind::WashBasinStand,
                max_x - 1_150,
                z_w - 860,
                50,
                0,
            );
            scene.prop(
                Some(bid),
                PropKind::WoodBench,
                split_x + 2_350,
                z_k + 820,
                50,
                0,
            );
            scene.prop(
                Some(bid),
                PropKind::WineJar,
                max_x - 1_150,
                z_k + 820,
                50,
                0,
            );
            scene.prop_with_light(
                Some(bid),
                PropKind::HangingLantern,
                east_cx,
                w_mid,
                2_900,
                0,
                [1.0, 0.78, 0.48],
                50_000.0,
                8.0,
            );
            // 1F Private Bedroom (`一楼卧房`): 1 or 2 spaciously spaced beds (NEVER > 2/room!)
            if beds_1f >= 2 {
                scene.prop(
                    Some(bid),
                    PropKind::InnBed,
                    split_x + 1_750,
                    max_z - 1_450,
                    52,
                    0,
                );
                scene.prop(
                    Some(bid),
                    PropKind::InnBed,
                    split_x + 4_450,
                    max_z - 1_450,
                    52,
                    0,
                );
                scene.prop(
                    Some(bid),
                    PropKind::WoodBench,
                    split_x + 3_250,
                    z_w + 950,
                    52,
                    0,
                );
            } else {
                scene.prop(Some(bid), PropKind::InnBed, max_x - 1_650, b_mid, 52, 0);
                scene.prop(
                    Some(bid),
                    PropKind::TeaTable,
                    split_x + 1_900,
                    max_z - 1_200,
                    52,
                    0,
                );
                scene.prop(
                    Some(bid),
                    PropKind::IncenseCenser,
                    split_x + 1_900,
                    max_z - 1_200,
                    810,
                    0,
                );
            }
            scene.prop_with_light(
                Some(bid),
                PropKind::HangingLantern,
                east_cx,
                b_mid,
                2_900,
                0,
                [1.0, 0.74, 0.40],
                56_000.0,
                9.0,
            );

            // Comfortable 34.1° 1F -> 2F Timber Staircase along west hall wall (`run = 4.80 m, rise = 3.25 m`)
            scene.stairs.push(StairDef {
                building_id: bid,
                min_x: st_x0,
                max_x: st_x1,
                min_z: st_z0,
                max_z: st_z1,
                from_floor: 0,
                to_floor: 1,
                base_y_mm: 48,
                top_y_mm: fy1 + 48,
                ascend_axis: if north_facing { 2 } else { 3 },
            });
            // 2F Segmented Upper Rooms (`二层廊厅` + `二层北卧房` [2 beds] + `二层南卧房` [2 beds])
            scene.upper_rooms.push(UpperRoomDef {
                building_id: bid,
                floor_level: 1,
                name_zh: room_names[4],
                min_x,
                max_x: split_x,
                min_z,
                max_z,
            });
            scene.upper_rooms.push(UpperRoomDef {
                building_id: bid,
                floor_level: 1,
                name_zh: room_names[5],
                min_x: split_x,
                max_x,
                min_z,
                max_z: cz,
            });
            scene.upper_rooms.push(UpperRoomDef {
                building_id: bid,
                floor_level: 1,
                name_zh: room_names[6],
                min_x: split_x,
                max_x,
                min_z: cz,
                max_z,
            });
            // 2F floor slabs split cleanly around west stairwell (`[min_x+300..min_x+2_100, st_z0-150..st_z1+150]`)
            scene.floor_on(
                bid,
                1,
                min_x + 150,
                split_x,
                min_z + 150,
                st_z0 - 150,
                fy1 + 48,
                FloorStyle::OakParlorPlank,
            );
            scene.floor_on(
                bid,
                1,
                min_x + 150,
                split_x,
                st_z1 + 150,
                max_z - 150,
                fy1 + 48,
                FloorStyle::OakParlorPlank,
            );
            scene.floor_on(
                bid,
                1,
                min_x + 2_100,
                split_x,
                st_z0 - 150,
                st_z1 + 150,
                fy1 + 48,
                FloorStyle::OakParlorPlank,
            );
            scene.floor_on(
                bid,
                1,
                split_x,
                max_x - 150,
                min_z + 150,
                max_z - 150,
                fy1 + 52,
                FloorStyle::CeladonParlorTile,
            );
            // 2F exterior walls (lattice-windowed, cutaway S/E)
            scene.wall_on(
                Some(bid),
                1,
                fy1,
                min_x,
                max_x,
                min_z,
                min_z + t,
                h2,
                false,
                false,
                true,
                false,
                false,
            );
            scene.wall_on(
                Some(bid),
                1,
                fy1,
                min_x,
                min_x + t,
                min_z,
                max_z,
                h2,
                false,
                false,
                true,
                false,
                false,
            );
            scene.wall_on(
                Some(bid),
                1,
                fy1,
                min_x,
                max_x,
                max_z - t,
                max_z,
                h2,
                true,
                false,
                true,
                false,
                false,
            );
            scene.wall_on(
                Some(bid),
                1,
                fy1,
                max_x - t,
                max_x,
                min_z,
                max_z,
                h2,
                true,
                false,
                true,
                false,
                false,
            );
            // 2F N-S partition (`split_x`) with TWO 1.80 m private doorways (`cz - 1_250`, `cz + 1_250`)
            // + solid E-W wall at `cz` dividing North & South 2F bedrooms!
            for &(sz0, sz1) in &[
                (min_z + t, cz - 2_150),
                (cz - 350, cz + 350),
                (cz + 2_150, max_z - t),
            ] {
                if sz1 - sz0 >= 120 {
                    scene.wall_on(
                        Some(bid),
                        1,
                        fy1,
                        split_x - 110,
                        split_x + 110,
                        sz0,
                        sz1,
                        2_650,
                        true,
                        true,
                        false,
                        false,
                        false,
                    );
                }
            }
            scene.wall_on(
                Some(bid),
                1,
                fy1,
                split_x + 110,
                max_x - t,
                cz - 110,
                cz + 110,
                2_650,
                true,
                true,
                false,
                false,
                false,
            );
            // 2F Upper Landing Gallery (`二层廊厅`): 7 props -> S-grade >= 0.095/m², 100% clear of stairwell!
            scene.prop_on(bid, 1, PropKind::TeaTable, parlor_cx, cz, fy1 + 48, 0);
            scene.prop_on(
                bid,
                1,
                PropKind::WoodBench,
                parlor_cx,
                cz - 1_450,
                fy1 + 48,
                0,
            );
            scene.prop_on(
                bid,
                1,
                PropKind::WoodBench,
                parlor_cx,
                cz + 1_450,
                fy1 + 48,
                0,
            );
            scene.prop_on(
                bid,
                1,
                PropKind::ScrollBookshelf,
                parlor_cx,
                min_z + 1_150,
                fy1 + 48,
                32_768,
            );
            scene.prop_on(
                bid,
                1,
                PropKind::WashBasinStand,
                parlor_cx,
                max_z - 1_150,
                fy1 + 48,
                0,
            );
            scene.prop_on(bid, 1, PropKind::WineJar, parlor_cx - 250, cz, fy1 + 810, 0);
            scene.prop_on(
                bid,
                1,
                PropKind::IncenseCenser,
                parlor_cx + 250,
                cz,
                fy1 + 810,
                0,
            );
            // 2F North Private Bedroom (`二层北卧房`, 2 beds spaced 1.02 m apart + tea table + censer lamp)
            scene.prop_on(
                bid,
                1,
                PropKind::InnBed,
                split_x + 1_750,
                min_z + 1_450,
                fy1 + 52,
                0,
            );
            scene.prop_on(
                bid,
                1,
                PropKind::InnBed,
                split_x + 4_450,
                min_z + 1_450,
                fy1 + 52,
                0,
            );
            scene.prop_on(
                bid,
                1,
                PropKind::TeaTable,
                split_x + 3_100,
                cz - 1_200,
                fy1 + 52,
                0,
            );
            scene.prop_on(
                bid,
                1,
                PropKind::IncenseCenser,
                split_x + 3_100,
                cz - 1_200,
                fy1 + 810,
                0,
            );
            // 2F South Private Bedroom (`二层南卧房`, 2 beds spaced 1.02 m apart + tea table + censer lamp)
            scene.prop_on(
                bid,
                1,
                PropKind::InnBed,
                split_x + 1_750,
                max_z - 1_450,
                fy1 + 52,
                0,
            );
            scene.prop_on(
                bid,
                1,
                PropKind::InnBed,
                split_x + 4_450,
                max_z - 1_450,
                fy1 + 52,
                0,
            );
            scene.prop_on(
                bid,
                1,
                PropKind::TeaTable,
                split_x + 3_100,
                cz + 1_200,
                fy1 + 52,
                0,
            );
            scene.prop_on(
                bid,
                1,
                PropKind::IncenseCenser,
                split_x + 3_100,
                cz + 1_200,
                fy1 + 810,
                0,
            );
            let _ = (n2_mid, s2_mid);
            bid
        };

        // =====================================================================
        // 1. 安居坊民居甲 (North-West 2-Storey Segmented Residence: `[-14.5..-2.5, -34.5..-25.0]`, 5 beds)
        // =====================================================================
        let _b_home_w = emit_song_2f_residence(
            self,
            "安居坊民居甲",
            "安居坊",
            "安居坊",
            -14_500,
            -2_500,
            -34_500,
            -25_000,
            -11_200,
            false,
            1,
            [
                "西坊民居堂屋",
                "西坊灶房",
                "西坊盥洗间",
                "西坊一楼卧房",
                "甲坊二层廊厅",
                "甲坊二层北卧房",
                "甲坊二层南卧房",
            ],
            [0.28, 0.33, 0.40],
            [0.91, 0.88, 0.80],
            [0.46, 0.24, 0.16],
        );
        self.floor(
            -14_500,
            -2_200,
            -25_000,
            -23_000,
            16,
            FloorStyle::CourtyardStone,
        );

        // =====================================================================
        // 2. 安居坊民居乙 (North-Central 2-Storey Segmented Residence: `[+12.6..+25.6, -34.5..-25.0]`, 5 beds)
        // =====================================================================
        let _b_home_e = emit_song_2f_residence(
            self,
            "安居坊民居乙",
            "安居坊",
            "东坊民居",
            12_600,
            25_600,
            -34_500,
            -25_000,
            16_000,
            false,
            1,
            [
                "东坊民居堂屋",
                "东坊灶房",
                "东坊盥洗间",
                "东坊一楼卧房",
                "乙坊二层廊厅",
                "乙坊二层北卧房",
                "乙坊二层南卧房",
            ],
            [0.24, 0.30, 0.37],
            [0.89, 0.86, 0.79],
            [0.24, 0.31, 0.38],
        );
        self.floor(
            12_400,
            31_000,
            -25_000,
            -23_000,
            16,
            FloorStyle::CourtyardStone,
        );
        // Anju East neighborhood potable well in the 5.4 m courtyard pocket between B40 & B47
        self.prop(None, PropKind::StoneWell, 28_200, -24_400, 16, 0);
        // Preserve lush residential courtyard canopy north of the two dwellings
        for &(tx, tz, kind) in &[
            (-11_000, -37_400, TreeKind::Ginkgo),
            (-5_000, -37_400, TreeKind::Maple),
            (16_000, -37_400, TreeKind::Pine),
            (22_500, -37_400, TreeKind::Ginkgo),
        ] {
            self.trees.push(TreeDef {
                x_mm: tx,
                z_mm: tz,
                scale_bps: 7_800,
                kind,
            });
        }

        // =====================================================================
        // 3. 北坊净房井台 (North Public Latrine & Wash-Well: `[-24.4..-16.8, -33.0..-25.0]`,
        //    shifted -0.6 m W for 2.3 m firebreak alley to B39 + privacy vestibule + paved apron!)
        // =====================================================================
        self.clear_civic_footprint(-24_400, -16_800, -33_000, -24_000);
        let b_lat_n = next_bid(self);
        self.buildings.push(BuildingDef {
            id: b_lat_n,
            name_zh: "北坊净房井台",
            district_zh: "安居坊",
            banner_text: "北坊净房",
            min_x: -24_400,
            max_x: -16_800,
            min_z: -33_000,
            max_z: -25_000,
            wall_height_mm: 3_200,
            ridge_height_mm: 4_850,
            has_upper_gallery: false,
            is_background_shell: false,
            use_slate_roof: true,
            has_forge_hearth: false,
            roof_tint: [0.27, 0.32, 0.34],
            plaster_tint: [0.87, 0.85, 0.80],
            trim_tint: [0.30, 0.28, 0.24],
        });
        self.rooms.push(RoomDef {
            building_id: b_lat_n,
            name_zh: "北坊净房",
            min_x: -24_400,
            max_x: -16_800,
            min_z: -33_000,
            max_z: -25_000,
        });
        self.floor(
            -24_250,
            -16_950,
            -32_850,
            -25_150,
            48,
            FloorStyle::ConstableSlate,
        );
        // Continuous paved CourtyardStone apron joining B41 doorway -> B39 courtyard -> Northern Blvd
        self.floor(
            -24_600,
            -14_500,
            -25_000,
            -22_800,
            16,
            FloorStyle::CourtyardStone,
        );
        self.floor(
            -16_800,
            -14_500,
            -33_000,
            -25_000,
            14,
            FloorStyle::ClaySettsLane,
        );
        emit_cutaway_shell(
            self,
            b_lat_n,
            -24_400,
            -16_800,
            -33_000,
            -25_000,
            3_200,
            (-20_700, -18_700),
            None,
        );
        // Cutaway privacy vestibule baffle partition separating front handwash zone from rear stalls
        self.wall(
            Some(b_lat_n),
            -21_600,
            -18_600,
            -28_610,
            -28_390,
            2_350,
            true,
            true,
            false,
            false,
            false,
        );
        self.prop_sized(
            Some(b_lat_n),
            PropKind::DoorLeaf,
            -19_700,
            -25_000,
            48,
            0,
            1_720,
            180,
        );
        // 3× privacy-screened latrine stalls + wash-basin + cistern + nightsoil yoke (8 props / 60.8 m² = 0.132/m²)
        self.prop(
            Some(b_lat_n),
            PropKind::TimberLatrineStall,
            -22_800,
            -31_400,
            48,
            0,
        );
        self.prop(
            Some(b_lat_n),
            PropKind::TimberLatrineStall,
            -20_600,
            -31_400,
            48,
            0,
        );
        self.prop(
            Some(b_lat_n),
            PropKind::TimberLatrineStall,
            -18_400,
            -31_400,
            48,
            0,
        );
        self.prop(
            Some(b_lat_n),
            PropKind::WashBasinStand,
            -22_800,
            -26_600,
            48,
            0,
        );
        self.prop(
            Some(b_lat_n),
            PropKind::WaterCistern,
            -22_800,
            -29_500,
            48,
            0,
        );
        self.prop(
            Some(b_lat_n),
            PropKind::NightsoilWaterYoke,
            -18_400,
            -29_600,
            48,
            16_384,
        );
        self.prop_with_light(
            Some(b_lat_n),
            PropKind::HangingLantern,
            -20_600,
            -29_600,
            2_880,
            0,
            [1.0, 0.78, 0.46],
            54_000.0,
            8.5,
        );
        // Outdoor public wash-well right outside the west apron of North Latrine
        self.prop(None, PropKind::StoneWell, -23_200, -23_600, 16, 0);

        // =====================================================================
        // 4. 锦绣织染布庄 (Silk Loom & Tailor Workshop: `[+47.2..+58.6, -11.2..-2.2]`)
        // =====================================================================
        self.clear_civic_footprint(47_200, 58_600, -11_200, -2_200);
        let b_silk = next_bid(self);
        self.buildings.push(BuildingDef {
            id: b_silk,
            name_zh: "锦绣织染布庄",
            district_zh: "百工巷",
            banner_text: "锦绣布庄",
            min_x: 47_200,
            max_x: 58_600,
            min_z: -11_200,
            max_z: -2_200,
            wall_height_mm: 3_250,
            ridge_height_mm: 5_350,
            has_upper_gallery: false,
            is_background_shell: false,
            use_slate_roof: false,
            has_forge_hearth: false,
            roof_tint: [0.30, 0.28, 0.36],
            plaster_tint: [0.92, 0.88, 0.80],
            trim_tint: [0.44, 0.22, 0.24],
        });
        self.rooms.push(RoomDef {
            building_id: b_silk,
            name_zh: "织锦机房",
            min_x: 47_200,
            max_x: 53_200,
            min_z: -11_200,
            max_z: -2_200,
        });
        self.rooms.push(RoomDef {
            building_id: b_silk,
            name_zh: "绸缎布铺",
            min_x: 53_200,
            max_x: 58_600,
            min_z: -11_200,
            max_z: -2_200,
        });
        self.floor(
            47_350,
            53_200,
            -11_050,
            -2_350,
            50,
            FloorStyle::OakParlorPlank,
        );
        self.floor(
            53_200,
            58_450,
            -11_050,
            -2_350,
            54,
            FloorStyle::CeladonParlorTile,
        );
        self.floor(46_800, 59_000, -2_200, 1_400, 22, FloorStyle::ClaySettsLane);
        emit_cutaway_shell(
            self,
            b_silk,
            47_200,
            58_600,
            -11_200,
            -2_200,
            3_250,
            (49_600, 51_800),
            None,
        );
        self.wall(
            Some(b_silk),
            53_090,
            53_310,
            -10_860,
            -8_000,
            2_650,
            true,
            true,
            false,
            false,
            false,
        );
        self.wall(
            Some(b_silk),
            53_090,
            53_310,
            -5_200,
            -2_540,
            2_650,
            true,
            true,
            false,
            false,
            false,
        );
        self.prop_sized(
            Some(b_silk),
            PropKind::DoorLeaf,
            50_700,
            -2_200,
            50,
            0,
            1_720,
            180,
        );
        // Room 1 (`织锦机房`, 54.0 m², 7 props -> 0.130/m²)
        self.prop(Some(b_silk), PropKind::SilkLoom, 49_000, -9_400, 50, 0);
        self.prop(Some(b_silk), PropKind::SilkLoom, 49_000, -6_000, 50, 0);
        self.prop(
            Some(b_silk),
            PropKind::ClothBoltRack,
            51_600,
            -9_400,
            50,
            16_384,
        );
        self.prop(Some(b_silk), PropKind::CargoBale, 51_600, -6_400, 50, 0);
        self.prop(Some(b_silk), PropKind::WaterCistern, 48_500, -3_800, 50, 0);
        self.prop_with_light(
            Some(b_silk),
            PropKind::HangingLantern,
            50_200,
            -6_800,
            2_900,
            0,
            [1.0, 0.78, 0.44],
            66_000.0,
            9.5,
        );
        // Room 2 (`绸缎布铺`, 48.6 m², 7 props -> 0.144/m²)
        self.prop(
            Some(b_silk),
            PropKind::ServingCounter,
            56_200,
            -9_400,
            54,
            0,
        );
        self.prop(
            Some(b_silk),
            PropKind::ClothBoltRack,
            56_800,
            -6_600,
            54,
            16_384,
        );
        self.prop(
            Some(b_silk),
            PropKind::ClothBoltRack,
            56_800,
            -4_000,
            54,
            16_384,
        );
        self.prop(Some(b_silk), PropKind::TeaTable, 54_800, -5_600, 54, 0);
        self.prop(Some(b_silk), PropKind::WoodBench, 54_800, -4_500, 54, 0);
        self.prop(
            Some(b_silk),
            PropKind::InkScreen,
            54_800,
            -9_400,
            54,
            16_384,
        );
        self.prop_with_light(
            Some(b_silk),
            PropKind::HangingLantern,
            55_900,
            -6_600,
            2_900,
            0,
            [1.0, 0.76, 0.42],
            64_000.0,
            9.5,
        );

        // =====================================================================
        // 5. 清河水磨粮仓 (Watermill & Granary: `[-30.0..-18.0, +22.6..+32.0]`)
        // =====================================================================
        self.clear_civic_footprint(-30_000, -18_000, 22_600, 32_000);
        let b_mill = next_bid(self);
        self.buildings.push(BuildingDef {
            id: b_mill,
            name_zh: "清河水磨粮仓",
            district_zh: "清河水岸",
            banner_text: "水磨粮仓",
            min_x: -30_000,
            max_x: -18_000,
            min_z: 22_600,
            max_z: 32_000,
            wall_height_mm: 3_300,
            ridge_height_mm: 5_450,
            has_upper_gallery: false,
            is_background_shell: false,
            use_slate_roof: true,
            has_forge_hearth: false,
            roof_tint: [0.33, 0.30, 0.27],
            plaster_tint: [0.88, 0.84, 0.75],
            trim_tint: [0.44, 0.26, 0.16],
        });
        self.rooms.push(RoomDef {
            building_id: b_mill,
            name_zh: "水磨碾房",
            min_x: -30_000,
            max_x: -23_800,
            min_z: 22_600,
            max_z: 32_000,
        });
        self.rooms.push(RoomDef {
            building_id: b_mill,
            name_zh: "官仓粮囤",
            min_x: -23_800,
            max_x: -18_000,
            min_z: 22_600,
            max_z: 32_000,
        });
        self.floor(
            -29_850,
            -23_800,
            22_750,
            31_850,
            50,
            FloorStyle::ConstableSlate,
        );
        self.floor(
            -23_800,
            -18_150,
            22_750,
            31_850,
            52,
            FloorStyle::OakParlorPlank,
        );
        self.floor(
            -30_200,
            -17_800,
            20_800,
            22_600,
            22,
            FloorStyle::CourtyardStone,
        );
        self.floor(
            -30_200,
            -14_600,
            32_000,
            34_300,
            16,
            FloorStyle::ClaySettsLane,
        );
        emit_cutaway_shell(
            self,
            b_mill,
            -30_000,
            -18_000,
            22_600,
            32_000,
            3_300,
            (-27_400, -25_000),
            Some((-27_400, -25_000)),
        );
        self.wall(
            Some(b_mill),
            -23_910,
            -23_690,
            22_940,
            25_800,
            2_650,
            true,
            true,
            false,
            false,
            false,
        );
        self.wall(
            Some(b_mill),
            -23_910,
            -23_690,
            28_600,
            31_660,
            2_650,
            true,
            true,
            false,
            false,
            false,
        );
        self.prop_sized(
            Some(b_mill),
            PropKind::DoorLeaf,
            -26_200,
            22_600,
            50,
            0,
            1_720,
            180,
        );
        self.prop_sized(
            Some(b_mill),
            PropKind::DoorLeaf,
            -26_200,
            32_000,
            50,
            0,
            1_720,
            180,
        );
        // Room 1 (`水磨碾房`, 58.28 m², 8 props -> 0.137/m²)
        self.prop(
            Some(b_mill),
            PropKind::WatermillStone,
            -28_200,
            25_400,
            50,
            0,
        );
        self.prop(
            Some(b_mill),
            PropKind::WatermillStone,
            -28_200,
            29_200,
            50,
            0,
        );
        self.prop(
            Some(b_mill),
            PropKind::GranarySackStack,
            -25_000,
            25_800,
            50,
            0,
        );
        self.prop(
            Some(b_mill),
            PropKind::GranarySackStack,
            -25_000,
            28_600,
            50,
            0,
        );
        self.prop(Some(b_mill), PropKind::TimberCrate, -28_400, 27_300, 50, 0);
        self.prop_with_light(
            Some(b_mill),
            PropKind::HangingLantern,
            -26_800,
            27_200,
            2_920,
            0,
            [1.0, 0.74, 0.38],
            66_000.0,
            9.5,
        );
        // Room 2 (`官仓粮囤`, 54.52 m², 7 props -> 0.128/m²)
        self.prop(
            Some(b_mill),
            PropKind::GranarySackStack,
            -19_800,
            24_600,
            52,
            0,
        );
        self.prop(
            Some(b_mill),
            PropKind::GranarySackStack,
            -19_800,
            27_400,
            52,
            0,
        );
        self.prop(
            Some(b_mill),
            PropKind::GranarySackStack,
            -19_800,
            30_000,
            52,
            0,
        );
        self.prop(
            Some(b_mill),
            PropKind::ServingCounter,
            -22_000,
            24_600,
            52,
            0,
        );
        self.prop(Some(b_mill), PropKind::CargoBale, -22_000, 27_400, 52, 0);
        self.prop(Some(b_mill), PropKind::TimberCrate, -22_000, 30_000, 52, 0);
        self.prop_with_light(
            Some(b_mill),
            PropKind::HangingLantern,
            -20_900,
            27_300,
            2_920,
            0,
            [1.0, 0.74, 0.38],
            64_000.0,
            9.5,
        );

        // =====================================================================
        // 6. 清河瓦舍 · 勾栏戏台 (Opera & Storyteller Theater: `[+37.8..+50.0, +30.8..+40.8]`)
        //    Cleanly east of Qixia Garden East Wall (`36.22 m`) and south of Fishery Quay (`27.2 m`)!
        // =====================================================================
        self.clear_civic_footprint(37_800, 50_000, 30_800, 40_800);
        let b_theater = next_bid(self);
        self.buildings.push(BuildingDef {
            id: b_theater,
            name_zh: "清河瓦舍 · 勾栏戏台",
            district_zh: "瓦舍戏坊",
            banner_text: "勾栏瓦舍",
            min_x: 37_800,
            max_x: 50_000,
            min_z: 30_800,
            max_z: 40_800,
            wall_height_mm: 3_450,
            ridge_height_mm: 5_900,
            has_upper_gallery: true,
            is_background_shell: false,
            use_slate_roof: false,
            has_forge_hearth: false,
            roof_tint: [0.36, 0.24, 0.22],
            plaster_tint: [0.92, 0.87, 0.78],
            trim_tint: [0.58, 0.18, 0.14],
        });
        self.rooms.push(RoomDef {
            building_id: b_theater,
            name_zh: "勾栏戏台正厅",
            min_x: 37_800,
            max_x: 45_400,
            min_z: 30_800,
            max_z: 40_800,
        });
        self.rooms.push(RoomDef {
            building_id: b_theater,
            name_zh: "瓦舍茗座阁",
            min_x: 45_400,
            max_x: 50_000,
            min_z: 30_800,
            max_z: 40_800,
        });
        self.floor(
            37_950,
            45_400,
            30_950,
            40_650,
            52,
            FloorStyle::OakParlorPlank,
        );
        self.floor(
            45_400,
            49_850,
            30_950,
            40_650,
            56,
            FloorStyle::CeladonParlorTile,
        );
        self.floor(
            37_400,
            60_200,
            40_800,
            45_200,
            18,
            FloorStyle::CourtyardStone,
        );
        self.floor(
            50_000,
            52_300,
            34_800,
            40_800,
            16,
            FloorStyle::ClaySettsLane,
        );
        emit_cutaway_shell(
            self,
            b_theater,
            37_800,
            50_000,
            30_800,
            40_800,
            3_450,
            (40_300, 42_900),
            None,
        );
        self.wall(
            Some(b_theater),
            45_290,
            45_510,
            31_140,
            34_200,
            2_750,
            true,
            true,
            false,
            false,
            false,
        );
        self.wall(
            Some(b_theater),
            45_290,
            45_510,
            37_200,
            40_460,
            2_750,
            true,
            true,
            false,
            false,
            false,
        );
        self.prop_sized(
            Some(b_theater),
            PropKind::DoorLeaf,
            41_600,
            40_800,
            52,
            0,
            1_720,
            180,
        );
        // Room 1 (`勾栏戏台正厅`, 76.0 m², 9 props -> 0.118/m²)
        // Wave-12 (`M120` / `#685` polish #2): `storyteller_stage.glb` audience front is local `-Z`,
        // so `yaw_u16 = 32_768` (180°) faces `+Z` straight toward the `TheaterBenchRow` audience at `z = 37_600`!
        self.prop(
            Some(b_theater),
            PropKind::StorytellerStage,
            41_600,
            32_900,
            52,
            32_768,
        );
        self.prop(Some(b_theater), PropKind::WarDrum, 39_050, 35_750, 52, 0);
        self.prop(Some(b_theater), PropKind::GuqinStand, 44_150, 35_750, 52, 0);
        self.prop(
            Some(b_theater),
            PropKind::TheaterBenchRow,
            39_600,
            37_900,
            52,
            0,
        );
        self.prop(
            Some(b_theater),
            PropKind::TheaterBenchRow,
            41_600,
            37_900,
            52,
            0,
        );
        self.prop(
            Some(b_theater),
            PropKind::TheaterBenchRow,
            43_600,
            37_900,
            52,
            0,
        );
        self.prop_with_light(
            Some(b_theater),
            PropKind::HangingLantern,
            41_600,
            35_600,
            2_950,
            0,
            [1.0, 0.72, 0.34],
            84_000.0,
            11.0,
        );
        self.prop(
            Some(b_theater),
            PropKind::HangingLantern,
            39_600,
            39_000,
            2_950,
            0,
        );
        // Room 2 (`瓦舍茗座阁`, 46.0 m², 6 props -> 0.130/m²; TeaKettleStove unsealed on side station!)
        self.prop(
            Some(b_theater),
            PropKind::ServingCounter,
            47_000,
            32_500,
            56,
            0,
        );
        self.prop(
            Some(b_theater),
            PropKind::TeaKettleStove,
            48_800,
            33_400,
            56,
            0,
        );
        self.prop(Some(b_theater), PropKind::TeaTable, 47_600, 35_700, 56, 0);
        self.prop(Some(b_theater), PropKind::WoodBench, 47_600, 37_050, 56, 0);
        self.prop(Some(b_theater), PropKind::WineVat, 48_300, 39_100, 56, 0);
        self.prop_with_light(
            Some(b_theater),
            PropKind::HangingLantern,
            47_700,
            35_800,
            2_950,
            0,
            [1.0, 0.74, 0.38],
            64_000.0,
            9.5,
        );

        // =====================================================================
        // 7. 清泉混堂 · 公共浴堂 (Public Bathhouse: `[-26.8..-14.8, +34.3..+41.9]`,
        //    shifted +0.3 m S for 2.3 m clear grain-cart lane to B43 + paved south apron!)
        // =====================================================================
        self.clear_civic_footprint(-26_800, -14_800, 34_300, 41_900);
        let b_bath = next_bid(self);
        self.buildings.push(BuildingDef {
            id: b_bath,
            name_zh: "清泉混堂 · 公共浴堂",
            district_zh: "南岸草甸",
            banner_text: "清泉混堂",
            min_x: -26_800,
            max_x: -14_800,
            min_z: 34_300,
            max_z: 41_900,
            wall_height_mm: 3_250,
            ridge_height_mm: 5_200,
            has_upper_gallery: false,
            is_background_shell: false,
            use_slate_roof: true,
            has_forge_hearth: false,
            roof_tint: [0.24, 0.33, 0.36],
            plaster_tint: [0.90, 0.89, 0.84],
            trim_tint: [0.22, 0.36, 0.38],
        });
        self.rooms.push(RoomDef {
            building_id: b_bath,
            name_zh: "混堂汤池阁",
            min_x: -26_800,
            max_x: -20_600,
            min_z: 34_300,
            max_z: 41_900,
        });
        self.rooms.push(RoomDef {
            building_id: b_bath,
            name_zh: "浴堂更衣茶室",
            min_x: -20_600,
            max_x: -14_800,
            min_z: 34_300,
            max_z: 41_900,
        });
        self.floor(
            -26_650,
            -20_600,
            34_450,
            41_750,
            50,
            FloorStyle::CeladonParlorTile,
        );
        self.floor(
            -20_600,
            -14_950,
            34_450,
            41_750,
            52,
            FloorStyle::OakParlorPlank,
        );
        self.floor(
            -27_000,
            -14_600,
            41_900,
            44_800,
            16,
            FloorStyle::CourtyardStone,
        );
        emit_cutaway_shell(
            self,
            b_bath,
            -26_800,
            -14_800,
            34_300,
            41_900,
            3_250,
            (-19_000, -16_600),
            None,
        );
        self.wall(
            Some(b_bath),
            -20_710,
            -20_490,
            34_640,
            36_700,
            2_650,
            true,
            true,
            false,
            false,
            false,
        );
        self.wall(
            Some(b_bath),
            -20_710,
            -20_490,
            39_300,
            41_560,
            2_650,
            true,
            true,
            false,
            false,
            false,
        );
        self.prop_sized(
            Some(b_bath),
            PropKind::DoorLeaf,
            -17_800,
            41_900,
            52,
            0,
            1_720,
            180,
        );
        // Room 1 (`混堂汤池阁`, 47.12 m², 7 props -> 0.149/m²)
        self.prop(Some(b_bath), PropKind::BathSteamTub, -24_800, 36_500, 50, 0);
        self.prop(Some(b_bath), PropKind::BathSteamTub, -24_800, 39_700, 50, 0);
        self.prop(
            Some(b_bath),
            PropKind::WashBasinStand,
            -22_200,
            36_200,
            50,
            0,
        );
        self.prop_with_light(
            Some(b_bath),
            PropKind::BronzeBrazier,
            -22_200,
            38_500,
            50,
            0,
            [1.0, 0.56, 0.22],
            76_000.0,
            9.5,
        );
        self.prop(Some(b_bath), PropKind::InkScreen, -22_200, 40_650, 50, 0);
        self.prop(
            Some(b_bath),
            PropKind::HangingLantern,
            -23_600,
            38_100,
            2_920,
            0,
        );
        // Room 2 (`浴堂更衣茶室`, 44.08 m², 7 props -> 0.159/m²)
        self.prop(Some(b_bath), PropKind::TeaTable, -17_300, 36_400, 52, 0);
        self.prop(
            Some(b_bath),
            PropKind::WoodBench,
            -15_950,
            36_400,
            52,
            16_384,
        );
        self.prop(
            Some(b_bath),
            PropKind::TeaKettleStove,
            -19_150,
            36_300,
            52,
            0,
        );
        self.prop(
            Some(b_bath),
            PropKind::WashBasinStand,
            -19_200,
            39_100,
            52,
            0,
        );
        self.prop(
            Some(b_bath),
            PropKind::FirewoodStack,
            -16_000,
            39_200,
            52,
            0,
        );
        self.prop_with_light(
            Some(b_bath),
            PropKind::HangingLantern,
            -17_600,
            38_100,
            2_920,
            0,
            [1.0, 0.76, 0.42],
            60_000.0,
            9.0,
        );

        // =====================================================================
        // 8. 南岸净房井台 (South Public Latrine & Wash-Well: `[+52.3..+59.9, +34.8..+40.8]`,
        //    shifted +0.7 m E for 2.3 m clear theater alley to B44 + privacy vestibule!)
        // =====================================================================
        self.clear_civic_footprint(52_300, 59_900, 33_000, 40_800);
        let b_lat_s = next_bid(self);
        self.buildings.push(BuildingDef {
            id: b_lat_s,
            name_zh: "南岸净房井台",
            district_zh: "瓦舍戏坊",
            banner_text: "南岸净房",
            min_x: 52_300,
            max_x: 59_900,
            min_z: 34_800,
            max_z: 40_800,
            wall_height_mm: 3_200,
            ridge_height_mm: 4_850,
            has_upper_gallery: false,
            is_background_shell: false,
            use_slate_roof: true,
            has_forge_hearth: false,
            roof_tint: [0.27, 0.32, 0.34],
            plaster_tint: [0.87, 0.85, 0.80],
            trim_tint: [0.30, 0.28, 0.24],
        });
        self.rooms.push(RoomDef {
            building_id: b_lat_s,
            name_zh: "南岸净房",
            min_x: 52_300,
            max_x: 59_900,
            min_z: 34_800,
            max_z: 40_800,
        });
        self.floor(
            52_450,
            59_750,
            34_950,
            40_650,
            48,
            FloorStyle::ConstableSlate,
        );
        emit_cutaway_shell(
            self,
            b_lat_s,
            52_300,
            59_900,
            34_800,
            40_800,
            3_200,
            (55_100, 57_100),
            None,
        );
        // Cutaway privacy vestibule baffle separating south wash zone from north stalls
        self.wall(
            Some(b_lat_s),
            54_600,
            57_600,
            38_140,
            38_360,
            2_350,
            true,
            true,
            false,
            false,
            false,
        );
        self.prop_sized(
            Some(b_lat_s),
            PropKind::DoorLeaf,
            56_100,
            40_800,
            48,
            0,
            1_720,
            180,
        );
        // 3× privacy-screened latrine stalls + wash-basin + nightsoil yoke (7 props / 45.6 m² = 0.154/m²)
        self.prop(
            Some(b_lat_s),
            PropKind::TimberLatrineStall,
            53_900,
            35_900,
            48,
            0,
        );
        self.prop(
            Some(b_lat_s),
            PropKind::TimberLatrineStall,
            56_100,
            35_900,
            48,
            0,
        );
        self.prop(
            Some(b_lat_s),
            PropKind::TimberLatrineStall,
            58_300,
            35_900,
            48,
            0,
        );
        self.prop(
            Some(b_lat_s),
            PropKind::WashBasinStand,
            53_350,
            39_600,
            48,
            0,
        );
        self.prop(
            Some(b_lat_s),
            PropKind::NightsoilWaterYoke,
            58_850,
            39_600,
            48,
            16_384,
        );
        self.prop_with_light(
            Some(b_lat_s),
            PropKind::HangingLantern,
            56_100,
            37_600,
            2_880,
            0,
            [1.0, 0.78, 0.46],
            54_000.0,
            8.5,
        );
        // Outdoor public wash-well right on the open south apron of South Latrine (clear of doorway & walls!)
        self.prop(None, PropKind::StoneWell, 53_100, 42_000, 16, 0);

        // =====================================================================
        // 9. NEW B47 安居坊民居丙 (Upgraded from S04: `[31.0..43.0, -36.5..-25.0]`, 2F, 6 beds)
        // =====================================================================
        let _b_home_bing = emit_song_2f_residence(
            self,
            "安居坊民居丙",
            "安居坊",
            "丙坊民居",
            31_000,
            43_000,
            -36_500,
            -25_000,
            34_200,
            false,
            2,
            [
                "丙坊民居堂屋",
                "丙坊灶房",
                "丙坊盥洗间",
                "丙坊一楼卧房",
                "丙坊二层廊厅",
                "丙坊二层北卧房",
                "丙坊二层南卧房",
            ],
            [0.27, 0.34, 0.34],
            [0.90, 0.87, 0.79],
            [0.26, 0.36, 0.28],
        );
        self.floor(
            30_800,
            43_200,
            -25_000,
            -23_000,
            16,
            FloorStyle::CourtyardStone,
        );

        // =====================================================================
        // 10. NEW B48 安居坊民居丁 (Upgraded from S08: `[47.4..60.4, -36.5..-25.0]`, 2F, 6 beds)
        // =====================================================================
        let _b_home_ding = emit_song_2f_residence(
            self,
            "安居坊民居丁",
            "安居坊",
            "丁坊民居",
            47_400,
            60_400,
            -36_500,
            -25_000,
            50_800,
            false,
            2,
            [
                "丁坊民居堂屋",
                "丁坊灶房",
                "丁坊盥洗间",
                "丁坊一楼卧房",
                "丁坊二层廊厅",
                "丁坊二层北卧房",
                "丁坊二层南卧房",
            ],
            [0.24, 0.29, 0.36],
            [0.87, 0.85, 0.78],
            [0.28, 0.31, 0.38],
        );
        self.floor(
            47_200,
            60_600,
            -25_000,
            -23_000,
            16,
            FloorStyle::CourtyardStone,
        );
        self.prop(None, PropKind::StoneWell, 58_800, -23_800, 16, 0);

        // =====================================================================
        // 11. NEW B49 南岸合院民居 (South-West Bank 2F Residence: `[-50.5..-38.0, 24.4..35.4]`, 6 beds)
        // =====================================================================
        let _b_home_sw_n = emit_song_2f_residence(
            self,
            "南岸合院民居",
            "南岸民居坊",
            "南岸合院",
            -50_500,
            -38_000,
            24_400,
            35_400,
            -47_100,
            false,
            2,
            [
                "南合院堂屋",
                "南合院灶房",
                "南合院盥洗间",
                "南合院一楼卧房",
                "南合院二层廊厅",
                "南合院二层北卧房",
                "南合院二层南卧房",
            ],
            [0.26, 0.31, 0.35],
            [0.89, 0.86, 0.78],
            [0.36, 0.24, 0.16],
        );

        // =====================================================================
        // 12. NEW B50 戏坊南居 (South-East Bank 2F Residence replacing S12: `[38.6..51.6, 47.8..58.2]`, 6 beds)
        // =====================================================================
        let _b_home_se = emit_song_2f_residence(
            self,
            "戏坊南居",
            "瓦舍戏坊",
            "戏坊南居",
            38_600,
            51_600,
            47_800,
            58_200,
            42_000,
            true,
            2,
            [
                "戏坊南居堂屋",
                "戏坊南居灶房",
                "戏坊南居盥洗间",
                "戏坊南居一楼卧房",
                "戏坊南居二层廊厅",
                "戏坊南居二层北卧房",
                "戏坊南居二层南卧房",
            ],
            [0.31, 0.27, 0.34],
            [0.91, 0.88, 0.80],
            [0.44, 0.22, 0.18],
        );
        self.floor(
            38_200,
            52_000,
            44_400,
            47_800,
            16,
            FloorStyle::CourtyardStone,
        );
        self.prop(None, PropKind::StoneWell, 36_800, 49_200, 16, 0);
        self.prop_with_light(
            None,
            PropKind::StreetLantern,
            44_600,
            46_200,
            16,
            0,
            [1.0, 0.66, 0.28],
            58_000.0,
            9.0,
        );

        // =====================================================================
        // 13. NEW B51 南岸麦田居 (South-West Bank 2F Residence replacing S14: `[-50.5..-38.0, 38.4..47.9]`, 5 beds)
        // =====================================================================
        let _b_home_sw_s = emit_song_2f_residence(
            self,
            "南岸麦田居",
            "南岸民居坊",
            "南岸麦田居",
            -50_500,
            -38_000,
            38_400,
            47_900,
            -47_100,
            true,
            1,
            [
                "麦田居堂屋",
                "麦田居灶房",
                "麦田居盥洗间",
                "麦田居一楼卧房",
                "麦田居二层廊厅",
                "麦田居二层北卧房",
                "麦田居二层南卧房",
            ],
            [0.34, 0.30, 0.25],
            [0.88, 0.84, 0.75],
            [0.42, 0.25, 0.15],
        );
        // Shared South-West Residential Courtyard joining B49 & B51 straight onto West Timber Ave!
        self.floor(
            -50_800,
            -33_800,
            35_400,
            38_400,
            15,
            FloorStyle::CourtyardStone,
        );
        self.floor(
            -38_000,
            -34_800,
            38_400,
            41_200,
            15,
            FloorStyle::CourtyardStone,
        );
        self.prop(None, PropKind::StoneWell, -36_400, 39_800, 15, 0);
        self.prop_with_light(
            None,
            PropKind::StreetLantern,
            -39_000,
            35_800,
            15,
            0,
            [1.0, 0.66, 0.28],
            58_000.0,
            9.0,
        );

        // Wave-11 (`M119` / `P1.2` + `V8`): Prune any Qinghe core tree whose trunk or 2.8 m canopy
        // clips a walkable building roof/ceiling (e.g. `南岸净房`) or grows inside a paved street,
        // courtyard, or Six Doors alley (preserving riparian `RiverApron` willows & garden groves).
        self.prune_qinghe_clipped_trees();
    }

    fn prune_qinghe_clipped_trees(&mut self) {
        const BUILDING_CANOPY_PAD_MM: i32 = 2_800;
        const ALLEY_PAD_MM: i32 = 250;
        let qinghe_buildings: Vec<(i32, i32, i32, i32)> = self
            .buildings
            .iter()
            .filter(|b| {
                !b.is_background_shell
                    && (-95_000..=95_000).contains(&b.min_x)
                    && (-60_000..=60_000).contains(&b.min_z)
            })
            .map(|b| (b.min_x, b.max_x, b.min_z, b.max_z))
            .collect();
        let qinghe_paved_lanes: Vec<(i32, i32, i32, i32)> = self
            .floors
            .iter()
            .filter(|f| {
                f.building_id.is_none()
                    && f.floor_level == 0
                    && matches!(
                        f.style,
                        FloorStyle::FlagstoneStreet
                            | FloorStyle::ClaySettsLane
                            | FloorStyle::CourtyardStone
                            | FloorStyle::ConstableSlate
                            | FloorStyle::BridgeTimber
                    )
                    && f.max_x >= -95_000
                    && f.min_x <= 95_000
                    && f.max_z >= -60_000
                    && f.min_z <= 60_000
            })
            .map(|f| (f.min_x, f.max_x, f.min_z, f.max_z))
            .collect();
        self.trees.retain(|t| {
            if !(-95_000..=95_000).contains(&t.x_mm) || !(-60_000..=60_000).contains(&t.z_mm) {
                return true;
            }
            let clips_building = qinghe_buildings.iter().any(|&(x0, x1, z0, z1)| {
                t.x_mm >= x0 - BUILDING_CANOPY_PAD_MM
                    && t.x_mm <= x1 + BUILDING_CANOPY_PAD_MM
                    && t.z_mm >= z0 - BUILDING_CANOPY_PAD_MM
                    && t.z_mm <= z1 + BUILDING_CANOPY_PAD_MM
            });
            let on_paved_lane = qinghe_paved_lanes.iter().any(|&(x0, x1, z0, z1)| {
                t.x_mm >= x0 - ALLEY_PAD_MM
                    && t.x_mm <= x1 + ALLEY_PAD_MM
                    && t.z_mm >= z0 - ALLEY_PAD_MM
                    && t.z_mm <= z1 + ALLEY_PAD_MM
            });
            !(clips_building || on_paved_lane)
        });
    }

    /// Wave-12 (`M120`): Authoritative pure-integer check returning `true` when `(x_mm, z_mm)` inside
    /// Qinghe Core lies on any paved street, courtyard stone, bridge deck, river apron, pier, or
    /// walkable building footprint (shared by `populate_w12_qinghe_courtyard_lawns` and Phase-2 GPU grass).
    pub fn is_qinghe_paved_or_interior_mm(&self, x_mm: i32, z_mm: i32) -> bool {
        const BLDG_PAD_MM: i32 = 650;
        const PAVE_PAD_MM: i32 = 250;
        if self.buildings.iter().any(|b| {
            x_mm >= b.min_x - BLDG_PAD_MM
                && x_mm <= b.max_x + BLDG_PAD_MM
                && z_mm >= b.min_z - BLDG_PAD_MM
                && z_mm <= b.max_z + BLDG_PAD_MM
        }) {
            return true;
        }
        if self.bridges.iter().any(|b| {
            x_mm >= b.min_x - 600
                && x_mm <= b.max_x + 600
                && z_mm >= self.canal_min_z - 2_600
                && z_mm <= self.canal_max_z + 2_600
        }) {
            return true;
        }
        if self.piers.iter().any(|p| {
            x_mm >= p.min_x - 450
                && x_mm <= p.max_x + 450
                && z_mm >= p.min_z - 450
                && z_mm <= p.max_z + 450
        }) {
            return true;
        }
        if self.floors.iter().any(|f| {
            f.building_id.is_none()
                && f.floor_level == 0
                && matches!(
                    f.style,
                    FloorStyle::FlagstoneStreet
                        | FloorStyle::ClaySettsLane
                        | FloorStyle::CourtyardStone
                        | FloorStyle::ConstableSlate
                        | FloorStyle::BridgeTimber
                        | FloorStyle::RiverApron
                )
                && x_mm >= f.min_x - PAVE_PAD_MM
                && x_mm <= f.max_x + PAVE_PAD_MM
                && z_mm >= f.min_z - PAVE_PAD_MM
                && z_mm <= f.max_z + PAVE_PAD_MM
        }) {
            return true;
        }
        // Protect Qinghe Long Street market arcade (`z in [4_200..=11_400]`) cleanly
        (-18_000..=29_000).contains(&x_mm) && (4_200..=11_400).contains(&z_mm)
    }

    /// Wave-12 (`M120`): Sanitizes legacy Qinghe Core groundcover against all finished buildings &
    /// paved lanes and populates lush, deterministic `GroundCoverDef` lawn, fern, wildflower & reed
    /// clusters strictly inside true soil/garden/park beds (`0` RNG drift, `0` pavement/interior clips).
    fn populate_w12_qinghe_courtyard_lawns(&mut self) {
        let qinghe_walls: Vec<(i32, i32, i32, i32)> = self
            .walls
            .iter()
            .filter(|w| {
                w.floor_level == 0
                    && w.max_x >= -80_000
                    && w.min_x <= 80_000
                    && w.max_z >= -60_000
                    && w.min_z <= 75_000
            })
            .map(|w| (w.min_x - 320, w.max_x + 320, w.min_z - 320, w.max_z + 320))
            .collect();
        let qinghe_props: Vec<(i32, i32, i64)> = self
            .props
            .iter()
            .filter(|p| {
                !p.is_destroyed
                    && p.kind.is_solid()
                    && p.floor_level == 0
                    && p.building_id.is_none()
                    && p.x_mm.abs() <= 80_000
                    && p.z_mm >= -60_000
                    && p.z_mm <= 75_000
            })
            .map(|p| {
                let r = i64::from(p.kind.radius_mm() + 300);
                (p.x_mm, p.z_mm, r * r)
            })
            .collect();
        let pond = self.pond.clone();
        let canal_min_z = self.canal_min_z;
        let canal_max_z = self.canal_max_z;

        let is_valid_soil_point = |scene: &Self, x_mm: i32, z_mm: i32| -> bool {
            if scene.is_qinghe_paved_or_interior_mm(x_mm, z_mm) {
                return false;
            }
            if z_mm >= canal_min_z - 550 && z_mm <= canal_max_z + 550 {
                return false;
            }
            if x_mm >= pond.min_x - 500
                && x_mm <= pond.max_x + 500
                && z_mm >= pond.min_z - 500
                && z_mm <= pond.max_z + 500
            {
                return false;
            }
            if qinghe_walls
                .iter()
                .any(|&(x0, x1, z0, z1)| x_mm >= x0 && x_mm <= x1 && z_mm >= z0 && z_mm <= z1)
            {
                return false;
            }
            if qinghe_props.iter().any(|&(px, pz, r2)| {
                let dx = i64::from(x_mm - px);
                let dz = i64::from(z_mm - pz);
                dx * dx + dz * dz < r2
            }) {
                return false;
            }
            true
        };

        // 1. Prune any legacy non-water Qinghe Core groundcover that clips finished paved lanes or interiors
        let mut sanitized = Vec::with_capacity(self.ground_cover.len() + 420);
        for g in &self.ground_cover {
            let in_qinghe_core =
                (-75_000..=75_000).contains(&g.x_mm) && (-55_000..=72_000).contains(&g.z_mm);
            let is_water_flora = matches!(
                g.kind,
                GroundCoverKind::RiverReed
                    | GroundCoverKind::LotusPad
                    | GroundCoverKind::LotusBloom
            );
            if in_qinghe_core && !is_water_flora && !is_valid_soil_point(self, g.x_mm, g.z_mm) {
                continue;
            }
            sanitized.push(g.clone());
        }
        self.ground_cover = sanitized;

        // 2. Populate lush deterministic lawn/garden/park clusters strictly inside Qinghe's true soil beds
        //    (x0, x1, z0, z1, count, salt, prefer_ferns)
        const SOIL_ZONES: [(i32, i32, i32, i32, usize, u64, bool); 5] = [
            // Qixia Lotus Garden interior & surrounding scholar manicured lawn
            (6_600, 35_400, 23_000, 41_600, 110, 0x1201_0001, false),
            (2_400, 55_600, 21_400, 58_000, 120, 0x1201_0002, false),
            // Southern meadow terrace lawn (deer habitat beside south road)
            (-31_600, 1_100, 21_400, 45_600, 95, 0x1201_0003, false),
            // Medicinal herb & garden lawn behind Huichun Apothecary (strictly clear of smithy yard & B47)
            (23_600, 34_800, -18_800, -13_800, 50, 0x1201_0004, true),
            // West & Northeast woodland/park aprons framing Qinghe town perimeter
            (-58_000, -14_400, -40_000, 600, 75, 0x1201_0005, true),
        ];

        for &(x0, x1, z0, z1, budget, salt, prefer_ferns) in &SOIL_ZONES {
            let span_x = (x1 - x0).max(1) as u64;
            let span_z = (z1 - z0).max(1) as u64;
            let mut placed = 0usize;
            for attempt in 0..(budget * 3) {
                if placed >= budget {
                    break;
                }
                let h = jianghu_core::rng::mix_u64(
                    0x51A0_120B_u64 ^ salt ^ (attempt as u64).wrapping_mul(0x9E37_79B9),
                );
                let gx = x0 + (h % span_x) as i32;
                let gz = z0 + ((h >> 20) % span_z) as i32;
                if !is_valid_soil_point(self, gx, gz) {
                    continue;
                }
                let kind = if prefer_ferns {
                    match (h >> 40) % 10 {
                        0..=4 => GroundCoverKind::WoodlandFern,
                        5..=7 => GroundCoverKind::LawnTuft,
                        8 => GroundCoverKind::WildflowerWhite,
                        _ => GroundCoverKind::WildflowerIndigo,
                    }
                } else {
                    match (h >> 40) % 10 {
                        0..=5 => GroundCoverKind::LawnTuft,
                        6 => GroundCoverKind::WildflowerGold,
                        7 => GroundCoverKind::WildflowerWhite,
                        8 => GroundCoverKind::WildflowerIndigo,
                        _ => GroundCoverKind::WoodlandFern,
                    }
                };
                self.ground_cover.push(GroundCoverDef {
                    x_mm: gx,
                    z_mm: gz,
                    y_mm: 10,
                    scale_bps: 7_800 + ((h >> 48) % 5_600) as i32,
                    yaw_u16: ((h >> 32) & 0xFFFF) as u16,
                    kind,
                });
                placed += 1;
            }
        }

        // 3. Qixia Lotus Pond shore reed fringe (strictly along wet bank edges, clear of causeway & gazebo)
        for i in 0..32u64 {
            let h = jianghu_core::rng::mix_u64(0x1201_4EED_u64 ^ i.wrapping_mul(37));
            let side = i % 4;
            let (rx, rz) = match side {
                0 => (pond.min_x + 350, pond.min_z + 1_000 + (h % 11_000) as i32),
                1 => (pond.max_x - 350, pond.min_z + 1_000 + (h % 11_000) as i32),
                2 => (pond.min_x + 900 + (h % 14_200) as i32, pond.min_z + 350),
                _ => (pond.min_x + 900 + (h % 14_200) as i32, pond.max_z - 350),
            };
            if (17_800..=21_200).contains(&rx) {
                continue;
            }
            self.ground_cover.push(GroundCoverDef {
                x_mm: rx,
                z_mm: rz,
                y_mm: -130,
                scale_bps: 8_400 + ((h >> 24) % 4_200) as i32,
                yaw_u16: ((h >> 32) & 0xFFFF) as u16,
                kind: GroundCoverKind::RiverReed,
            });
        }
    }

    /// Deterministically furnishes every walkable cutaway interior room across 1F–3F so all halls
    /// meet the VIS-26 / A2 ArchViz furnishing density floor (`>= 0.08` props/m²) and have warm
    /// interior lamp illumination (`light_sources >= 1`) with zero wall clips, zero prop overlaps,
    /// zero stair/doorway blocks, and zero RNG stream perturbation.
    fn furnish_archviz_interiors(&mut self) {
        #[derive(Clone, Copy, PartialEq, Eq)]
        enum InteriorTheme {
            WineBanquet,
            PalaceTemple,
            AcademyAlchemy,
            FortressArmory,
            EmporiumShop,
            InnLodge,
            Apothecary,
        }

        let pick_theme = |bldg_zh: &str, room_zh: &str| -> InteriorTheme {
            if (room_zh.contains("药") && !room_zh.contains("火药")) || bldg_zh.contains("药坊")
            {
                InteriorTheme::Apothecary
            } else if room_zh.contains("卧房")
                || room_zh.contains("旅舍")
                || bldg_zh.contains("客栈")
            {
                InteriorTheme::InnLodge
            } else if bldg_zh.contains("百货") || room_zh.contains("货栈") {
                InteriorTheme::EmporiumShop
            } else if room_zh.contains("王座")
                || room_zh.contains("宝殿")
                || room_zh.contains("大殿")
                || room_zh.contains("望岳")
                || room_zh.contains("观澜")
                || room_zh.contains("摘云")
            {
                InteriorTheme::PalaceTemple
            } else if room_zh.contains("书")
                || room_zh.contains("藏经")
                || room_zh.contains("典籍")
                || room_zh.contains("丹")
                || room_zh.contains("星象")
            {
                InteriorTheme::AcademyAlchemy
            } else if room_zh.contains("酒")
                || room_zh.contains("茶")
                || room_zh.contains("宴")
                || room_zh.contains("歌舞")
                || room_zh.contains("迎宾")
                || room_zh.contains("雅")
                || room_zh.contains("揽月")
                || bldg_zh.contains("樊楼")
                || bldg_zh.contains("醉仙")
            {
                InteriorTheme::WineBanquet
            } else {
                InteriorTheme::FortressArmory
            }
        };

        let mut all_rooms: Vec<(BuildingId, u8, &'static str, i32, i32, i32, i32)> = Vec::new();
        for r in &self.rooms {
            all_rooms.push((
                r.building_id,
                0,
                r.name_zh,
                r.min_x,
                r.max_x,
                r.min_z,
                r.max_z,
            ));
        }
        for ur in &self.upper_rooms {
            all_rooms.push((
                ur.building_id,
                ur.floor_level,
                ur.name_zh,
                ur.min_x,
                ur.max_x,
                ur.min_z,
                ur.max_z,
            ));
        }

        // Furnish smaller sub-rooms first so parent halls enclosing nested sub-rooms inherit
        // their furnishings cleanly before adding central-bay ensembles.
        all_rooms.sort_by_key(|r| {
            let w = i64::from((r.4 - r.3).max(0));
            let d = i64::from((r.6 - r.5).max(0));
            (w * d, r.0, r.1, r.3, r.5)
        });

        for (bid, floor_lvl, rname, min_x, max_x, min_z, max_z) in all_rooms {
            let Some(bldg) = self.buildings.iter().find(|b| b.id == bid).cloned() else {
                continue;
            };
            if bldg.is_background_shell {
                continue;
            }
            let w_mm = (max_x - min_x).max(0);
            let d_mm = (max_z - min_z).max(0);
            let area_m2 = (w_mm as f32 * 0.001) * (d_mm as f32 * 0.001);
            if area_m2 < 4.0 {
                continue;
            }
            let min_span_mm = w_mm.min(d_mm);
            let target_props = ((area_m2 * 0.084).ceil() as usize).max(2);
            let target_lights: usize = if area_m2 >= 140.0 { 2 } else { 1 };

            let mut prop_count = self
                .props
                .iter()
                .filter(|p| {
                    !p.is_destroyed
                        && p.floor_level == floor_lvl
                        && p.x_mm >= min_x - 200
                        && p.x_mm <= max_x + 200
                        && p.z_mm >= min_z - 200
                        && p.z_mm <= max_z + 200
                        && (p.building_id == Some(bid) || p.building_id.is_none())
                })
                .count();
            let initial_lights = self
                .lights
                .iter()
                .filter(|l| {
                    l.x_mm >= min_x - 1_500
                        && l.x_mm <= max_x + 1_500
                        && l.z_mm >= min_z - 1_500
                        && l.z_mm <= max_z + 1_500
                })
                .count()
                + self
                    .props
                    .iter()
                    .filter(|p| {
                        !p.is_destroyed
                            && p.floor_level == floor_lvl
                            && p.x_mm >= min_x - 200
                            && p.x_mm <= max_x + 200
                            && p.z_mm >= min_z - 200
                            && p.z_mm <= max_z + 200
                            && (p.building_id == Some(bid) || p.building_id.is_none())
                            && matches!(
                                p.kind,
                                PropKind::HangingLantern
                                    | PropKind::BronzeBrazier
                                    | PropKind::StoneLantern
                                    | PropKind::AlchemyFurnace
                                    | PropKind::IncenseCenser
                            )
                    })
                    .count()
                + usize::from(bldg.has_forge_hearth && floor_lvl == 0);
            let mut light_count = initial_lights;
            let mut emitted_point_light = initial_lights > 0;

            if prop_count >= target_props && light_count >= target_lights {
                continue;
            }

            let has_explicit_upper_floors = floor_lvl >= 1
                && self
                    .floors
                    .iter()
                    .any(|f| f.building_id == Some(bid) && f.floor_level == floor_lvl);
            let base_y_fallback = self.building_base_y_mm(bid) + i32::from(floor_lvl) * 3_450;

            // --- Pass A: Ensure warm overhead Song silk lanterns (and real PointLight for previously unlit rooms) ---
            if light_count < target_lights {
                let mut lantern_slots: Vec<(i32, i32)> = Vec::new();
                let cx = (min_x + max_x) / 2;
                let cz = (min_z + max_z) / 2;
                if target_lights == 1 {
                    lantern_slots.push((cx, cz));
                }
                let cols = if w_mm >= 14_000 {
                    3
                } else if w_mm >= 6_000 {
                    2
                } else {
                    1
                };
                let rows = if d_mm >= 14_000 {
                    3
                } else if d_mm >= 6_000 {
                    2
                } else {
                    1
                };
                for r in 0..rows {
                    let lz = min_z + ((d_mm as i64 * (2 * r + 1)) / (2 * rows)) as i32;
                    for c in 0..cols {
                        let lx = min_x + ((w_mm as i64 * (2 * c + 1)) / (2 * cols)) as i32;
                        lantern_slots.push((lx, lz));
                    }
                }
                for (lx, lz) in lantern_slots {
                    if light_count >= target_lights {
                        break;
                    }
                    if let Some(floor_y) = self.interior_lantern_floor_y(
                        &bldg,
                        floor_lvl,
                        min_x,
                        max_x,
                        min_z,
                        max_z,
                        lx,
                        lz,
                        2_400,
                        has_explicit_upper_floors,
                        base_y_fallback,
                    ) {
                        let clear_y = (floor_y + 2_880)
                            .min(floor_y + bldg.wall_height_mm.saturating_sub(240).max(2_850));
                        let lid = self.prop_on(
                            bid,
                            floor_lvl,
                            PropKind::HangingLantern,
                            lx,
                            lz,
                            clear_y,
                            0,
                        );
                        if !emitted_point_light {
                            self.lights.push(LanternLightDef {
                                prop_id: lid,
                                x_mm: lx,
                                y_mm: clear_y - 100,
                                z_mm: lz,
                                rgb: [1.0, 0.72, 0.36],
                                intensity: 95_000.0,
                                range_m: 10.5,
                            });
                            emitted_point_light = true;
                        }
                        prop_count += 1;
                        light_count += 1;
                    }
                }
            }

            let theme = pick_theme(bldg.name_zh, rname);
            let is_corridor_or_maze = rname.contains("廊")
                || rname.contains("箭道")
                || rname.contains("暗梯")
                || bldg.name_zh.contains("迷宫");

            // --- Pass B: Cohesive Northern Song Table + Flanking Benches + Tabletop Vessel Ensembles ---
            if !is_corridor_or_maze && prop_count < target_props && min_span_mm >= 4_600 {
                let table_kind = if matches!(
                    theme,
                    InteriorTheme::WineBanquet | InteriorTheme::PalaceTemple
                ) && area_m2 >= 180.0
                {
                    PropKind::BanquetTable
                } else {
                    PropKind::TeaTable
                };
                let bench_offset = if table_kind == PropKind::BanquetTable {
                    1_280
                } else {
                    1_150
                };
                let tabletop_palette: &[PropKind] = match theme {
                    InteriorTheme::WineBanquet => &[
                        PropKind::WineJar,
                        PropKind::TeaKettleStove,
                        PropKind::IncenseCenser,
                    ],
                    InteriorTheme::PalaceTemple | InteriorTheme::AcademyAlchemy => {
                        &[PropKind::IncenseCenser, PropKind::TeaKettleStove]
                    }
                    InteriorTheme::Apothecary
                    | InteriorTheme::InnLodge
                    | InteriorTheme::EmporiumShop => &[
                        PropKind::TeaKettleStove,
                        PropKind::IncenseCenser,
                        PropKind::WineJar,
                    ],
                    InteriorTheme::FortressArmory => &[PropKind::IncenseCenser, PropKind::WineJar],
                };

                let step_x = 4_200i32;
                let step_z = 3_400i32;
                let start_x = min_x + 2_400;
                let end_x = max_x - 2_400;
                let start_z = min_z + 2_200;
                let end_z = max_z - 2_200;
                let mid_x = (bldg.min_x + bldg.max_x) / 2;

                let mut bay_idx = 0usize;
                let mut z = start_z;
                while z <= end_z && prop_count < target_props {
                    let mut x = start_x;
                    while x <= end_x && prop_count < target_props {
                        // Preserve a generous central ceremonial promenade in wide halls (>= 14 m)
                        if w_mm >= 14_000 && (x - mid_x).abs() < 1_900 {
                            x += step_x;
                            continue;
                        }
                        if let Some(floor_y) = self.interior_solid_floor_y(
                            &bldg,
                            floor_lvl,
                            min_x,
                            max_x,
                            min_z,
                            max_z,
                            x,
                            z,
                            table_kind,
                            has_explicit_upper_floors,
                            base_y_fallback,
                        ) {
                            self.prop_on(bid, floor_lvl, table_kind, x, z, floor_y, 0);
                            prop_count += 1;

                            if prop_count < target_props {
                                let vessel = tabletop_palette[bay_idx % tabletop_palette.len()];
                                let vx = x + if bay_idx.is_multiple_of(2) { 160 } else { -160 };
                                let vz = z + 100;
                                if self.interior_tabletop_clear(
                                    &bldg, floor_lvl, min_x, max_x, min_z, max_z, vx, vz, vessel,
                                ) {
                                    self.prop_on(bid, floor_lvl, vessel, vx, vz, floor_y + 760, 0);
                                    prop_count += 1;
                                }
                            }

                            for side in [-1i32, 1i32] {
                                if prop_count >= target_props {
                                    break;
                                }
                                let bx = x + side * bench_offset;
                                if let Some(by) = self.interior_solid_floor_y(
                                    &bldg,
                                    floor_lvl,
                                    min_x,
                                    max_x,
                                    min_z,
                                    max_z,
                                    bx,
                                    z,
                                    PropKind::WoodBench,
                                    has_explicit_upper_floors,
                                    base_y_fallback,
                                ) {
                                    self.prop_on(
                                        bid,
                                        floor_lvl,
                                        PropKind::WoodBench,
                                        bx,
                                        z,
                                        by,
                                        16_384,
                                    );
                                    prop_count += 1;
                                }
                            }
                            bay_idx += 1;
                        }
                        x += step_x;
                    }
                    z += step_z;
                }
            }

            // --- Pass C: Theme-Matched Song Perimeter & Accent Furniture ---
            if prop_count < target_props {
                let accents: &[PropKind] = match theme {
                    InteriorTheme::WineBanquet => &[
                        PropKind::InkScreen,
                        PropKind::WineVat,
                        PropKind::GuqinStand,
                        PropKind::BronzeBrazier,
                        PropKind::JadeDisplayPedestal,
                        PropKind::ScrollBookshelf,
                        PropKind::AmphoraCluster,
                    ],
                    InteriorTheme::PalaceTemple => &[
                        PropKind::BronzeBrazier,
                        PropKind::InkScreen,
                        PropKind::JadeDisplayPedestal,
                        PropKind::ScrollBookshelf,
                        PropKind::GuqinStand,
                        PropKind::StoneLantern,
                        PropKind::WeaponRack,
                    ],
                    InteriorTheme::AcademyAlchemy => &[
                        PropKind::ScrollBookshelf,
                        PropKind::InkScreen,
                        PropKind::GuqinStand,
                        PropKind::JadeDisplayPedestal,
                        PropKind::BronzeBrazier,
                        PropKind::ApothecaryCabinet,
                    ],
                    InteriorTheme::FortressArmory => &[
                        PropKind::WeaponRack,
                        PropKind::TimberCrate,
                        PropKind::BronzeBrazier,
                        PropKind::CargoBale,
                        PropKind::WarDrum,
                        PropKind::StoneLantern,
                        PropKind::InkScreen,
                    ],
                    InteriorTheme::EmporiumShop => &[
                        PropKind::SilkLoom,
                        PropKind::ApothecaryCabinet,
                        PropKind::ScrollBookshelf,
                        PropKind::CargoBale,
                        PropKind::TimberCrate,
                        PropKind::AmphoraCluster,
                        PropKind::JadeDisplayPedestal,
                    ],
                    InteriorTheme::InnLodge => &[
                        PropKind::InkScreen,
                        PropKind::ScrollBookshelf,
                        PropKind::CargoBale,
                        PropKind::JadeDisplayPedestal,
                        PropKind::BronzeBrazier,
                        PropKind::WineVat,
                    ],
                    InteriorTheme::Apothecary => &[
                        PropKind::ApothecaryCabinet,
                        PropKind::HerbDryingRack,
                        PropKind::BronzeBrazier,
                        PropKind::JadeDisplayPedestal,
                        PropKind::TimberCrate,
                    ],
                };

                let step = 1_800i32;
                let mut candidates: Vec<(i32, i32, i32)> = Vec::new();
                let mut z = min_z + 1_200;
                while z <= max_z - 1_200 {
                    let mut x = min_x + 1_200;
                    while x <= max_x - 1_200 {
                        // Prefer wall-hugging perimeter bays first so room centers stay open for movement
                        let edge_dist = (x - min_x).min(max_x - x).min(z - min_z).min(max_z - z);
                        candidates.push((edge_dist, x, z));
                        x += step;
                    }
                    z += step;
                }
                candidates.sort_by_key(|&(d, x, z)| (d, z, x));

                let mut accent_idx = 0usize;
                for &(_d, x, z) in &candidates {
                    if prop_count >= target_props {
                        break;
                    }
                    let kind = accents[accent_idx % accents.len()];
                    if let Some(floor_y) = self.interior_solid_floor_y(
                        &bldg,
                        floor_lvl,
                        min_x,
                        max_x,
                        min_z,
                        max_z,
                        x,
                        z,
                        kind,
                        has_explicit_upper_floors,
                        base_y_fallback,
                    ) {
                        let yaw = if (x - min_x) < 2_200 {
                            16_384
                        } else if (max_x - x) < 2_200 {
                            49_152
                        } else {
                            0
                        };
                        self.prop_on(bid, floor_lvl, kind, x, z, floor_y, yaw);
                        prop_count += 1;
                        accent_idx += 1;
                    }
                }
            }

            // --- Pass D: Overhead Song Silk Lantern Bay Grid (completes any compact/corridor room) ---
            if prop_count < target_props {
                let mut z = min_z + 1_400;
                while z <= max_z - 1_400 && prop_count < target_props {
                    let mut x = min_x + 1_400;
                    while x <= max_x - 1_400 && prop_count < target_props {
                        if let Some(floor_y) = self.interior_lantern_floor_y(
                            &bldg,
                            floor_lvl,
                            min_x,
                            max_x,
                            min_z,
                            max_z,
                            x,
                            z,
                            2_000,
                            has_explicit_upper_floors,
                            base_y_fallback,
                        ) {
                            self.prop_on(
                                bid,
                                floor_lvl,
                                PropKind::HangingLantern,
                                x,
                                z,
                                floor_y + 2_450,
                                0,
                            );
                            prop_count += 1;
                        }
                        x += 2_200;
                    }
                    z += 2_200;
                }
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn interior_floor_y_at(
        &self,
        bid: BuildingId,
        floor_lvl: u8,
        x_mm: i32,
        z_mm: i32,
        inset_mm: i32,
        has_explicit_upper_floors: bool,
        fallback_y: i32,
    ) -> Option<i32> {
        if floor_lvl >= 1 {
            if !has_explicit_upper_floors {
                return Some(fallback_y);
            }
            return self
                .floors
                .iter()
                .filter(|f| {
                    f.building_id == Some(bid)
                        && f.floor_level == floor_lvl
                        && x_mm >= f.min_x + inset_mm
                        && x_mm <= f.max_x - inset_mm
                        && z_mm >= f.min_z + inset_mm
                        && z_mm <= f.max_z - inset_mm
                })
                .map(|f| f.y_mm)
                .max();
        }
        if let Some(y) = self
            .floors
            .iter()
            .filter(|f| {
                f.building_id == Some(bid)
                    && f.floor_level == 0
                    && x_mm >= f.min_x
                    && x_mm <= f.max_x
                    && z_mm >= f.min_z
                    && z_mm <= f.max_z
            })
            .map(|f| f.y_mm)
            .max()
        {
            return Some(y);
        }
        if let Some(y) = self
            .floors
            .iter()
            .filter(|f| {
                f.floor_level == 0
                    && x_mm >= f.min_x
                    && x_mm <= f.max_x
                    && z_mm >= f.min_z
                    && z_mm <= f.max_z
            })
            .map(|f| f.y_mm)
            .max()
        {
            return Some(y);
        }
        Some(fallback_y)
    }

    #[allow(clippy::too_many_arguments)]
    fn interior_lantern_floor_y(
        &self,
        bldg: &BuildingDef,
        floor_lvl: u8,
        min_x: i32,
        max_x: i32,
        min_z: i32,
        max_z: i32,
        x_mm: i32,
        z_mm: i32,
        min_sep_mm: i32,
        has_explicit_upper_floors: bool,
        fallback_y: i32,
    ) -> Option<i32> {
        let margin = 850;
        if x_mm < min_x + margin
            || x_mm > max_x - margin
            || z_mm < min_z + margin
            || z_mm > max_z - margin
            || x_mm < bldg.min_x + margin
            || x_mm > bldg.max_x - margin
            || z_mm < bldg.min_z + margin
            || z_mm > bldg.max_z - margin
        {
            return None;
        }
        let floor_y = self.interior_floor_y_at(
            bldg.id,
            floor_lvl,
            x_mm,
            z_mm,
            500,
            has_explicit_upper_floors,
            fallback_y,
        )?;
        let wall_clear_sq = 650i64 * 650i64;
        for w in &self.walls {
            if w.floor_level != floor_lvl {
                continue;
            }
            let cx = x_mm.clamp(w.min_x, w.max_x);
            let cz = z_mm.clamp(w.min_z, w.max_z);
            let dx = i64::from(x_mm - cx);
            let dz = i64::from(z_mm - cz);
            if dx * dx + dz * dz < wall_clear_sq {
                return None;
            }
        }
        for st in &self.stairs {
            if st.building_id == bldg.id
                && (st.from_floor == floor_lvl || st.to_floor == floor_lvl)
                && x_mm >= st.min_x - 500
                && x_mm <= st.max_x + 500
                && z_mm >= st.min_z - 500
                && z_mm <= st.max_z + 500
            {
                return None;
            }
        }
        let sep_sq = i64::from(min_sep_mm) * i64::from(min_sep_mm);
        for p in &self.props {
            if p.is_destroyed || p.floor_level != floor_lvl || p.kind != PropKind::HangingLantern {
                continue;
            }
            let dx = i64::from(x_mm - p.x_mm);
            let dz = i64::from(z_mm - p.z_mm);
            if dx * dx + dz * dz < sep_sq {
                return None;
            }
        }
        Some(floor_y)
    }

    #[allow(clippy::too_many_arguments)]
    fn interior_solid_floor_y(
        &self,
        bldg: &BuildingDef,
        floor_lvl: u8,
        min_x: i32,
        max_x: i32,
        min_z: i32,
        max_z: i32,
        x_mm: i32,
        z_mm: i32,
        kind: PropKind,
        has_explicit_upper_floors: bool,
        fallback_y: i32,
    ) -> Option<i32> {
        let r = kind.radius_mm();
        let margin = (r + 350).max(950);
        if x_mm < min_x + margin
            || x_mm > max_x - margin
            || z_mm < min_z + margin
            || z_mm > max_z - margin
            || x_mm < bldg.min_x + 950
            || x_mm > bldg.max_x - 950
            || z_mm < bldg.min_z + 950
            || z_mm > bldg.max_z - 950
        {
            return None;
        }
        // Keep primary ground-floor building entry thresholds open for effortless walk-in access
        if floor_lvl == 0 {
            let mid_x = (bldg.min_x + bldg.max_x) / 2;
            let mid_z = (bldg.min_z + bldg.max_z) / 2;
            if (x_mm - mid_x).abs() < 1_500 && (bldg.max_z - z_mm) < 2_800 {
                return None;
            }
            if (z_mm - mid_z).abs() < 1_500
                && ((x_mm - bldg.min_x) < 2_600 || (bldg.max_x - x_mm) < 2_600)
            {
                return None;
            }
        }
        let floor_y = self.interior_floor_y_at(
            bldg.id,
            floor_lvl,
            x_mm,
            z_mm,
            650,
            has_explicit_upper_floors,
            fallback_y,
        )?;

        let wall_clear = i64::from(margin);
        let wall_clear_sq = wall_clear * wall_clear;
        for w in &self.walls {
            if w.floor_level != floor_lvl {
                continue;
            }
            let cx = x_mm.clamp(w.min_x, w.max_x);
            let cz = z_mm.clamp(w.min_z, w.max_z);
            let dx = i64::from(x_mm - cx);
            let dz = i64::from(z_mm - cz);
            if dx * dx + dz * dz < wall_clear_sq {
                return None;
            }
        }
        for c in &self.columns {
            if c.building_id != Some(bldg.id) || c.floor_level != floor_lvl {
                continue;
            }
            let min_c = i64::from(r + c.radius_mm + 350);
            let dx = i64::from(x_mm - c.x_mm);
            let dz = i64::from(z_mm - c.z_mm);
            if dx * dx + dz * dz < min_c * min_c {
                return None;
            }
        }
        for st in &self.stairs {
            if st.building_id == bldg.id
                && (st.from_floor == floor_lvl || st.to_floor == floor_lvl)
                && x_mm >= st.min_x - 1_200
                && x_mm <= st.max_x + 1_200
                && z_mm >= st.min_z - 1_200
                && z_mm <= st.max_z + 1_200
            {
                return None;
            }
        }
        for bw in &self.breakable_windows {
            if bw.building_id != bldg.id || bw.floor_level != floor_lvl {
                continue;
            }
            let dx0 = i64::from(x_mm - bw.x_mm);
            let dz0 = i64::from(z_mm - bw.z_mm);
            let lx = bw.x_mm + i32::from(bw.inward_x) * 1_400;
            let lz = bw.z_mm + i32::from(bw.inward_z) * 1_400;
            let dx1 = i64::from(x_mm - lx);
            let dz1 = i64::from(z_mm - lz);
            if dx0 * dx0 + dz0 * dz0 < 2_000i64 * 2_000i64
                || dx1 * dx1 + dz1 * dz1 < 1_800i64 * 1_800i64
            {
                return None;
            }
        }
        let interact_sq = 1_600i64 * 1_600i64;
        for ch in &self.chests {
            let dx = i64::from(x_mm - ch.x_mm);
            let dz = i64::from(z_mm - ch.z_mm);
            if dx * dx + dz * dz < interact_sq {
                return None;
            }
        }
        for lv in &self.maze_levers {
            let dx = i64::from(x_mm - lv.x_mm);
            let dz = i64::from(z_mm - lv.z_mm);
            if dx * dx + dz * dz < interact_sq {
                return None;
            }
        }
        for pp in &self.pressure_plates {
            let dx = i64::from(x_mm - pp.x_mm);
            let dz = i64::from(z_mm - pp.z_mm);
            if dx * dx + dz * dz < interact_sq {
                return None;
            }
        }
        for sb in &self.signal_beacons {
            let dx = i64::from(x_mm - sb.x_mm);
            let dz = i64::from(z_mm - sb.z_mm);
            if dx * dx + dz * dz < interact_sq {
                return None;
            }
        }
        for cn in &self.clue_nodes {
            let dx = i64::from(x_mm - cn.x_mm);
            let dz = i64::from(z_mm - cn.z_mm);
            if dx * dx + dz * dz < interact_sq {
                return None;
            }
        }
        for rn in &self.resource_nodes {
            let dx = i64::from(x_mm - rn.x_mm);
            let dz = i64::from(z_mm - rn.z_mm);
            if dx * dx + dz * dz < interact_sq {
                return None;
            }
        }
        for mg in &self.maze_gates {
            if x_mm >= mg.min_x - 1_500
                && x_mm <= mg.max_x + 1_500
                && z_mm >= mg.min_z - 1_500
                && z_mm <= mg.max_z + 1_500
            {
                return None;
            }
        }
        for p in &self.props {
            if p.is_destroyed || p.floor_level != floor_lvl {
                continue;
            }
            if p.kind == PropKind::DoorLeaf {
                let dx = i64::from(x_mm - p.x_mm);
                let dz = i64::from(z_mm - p.z_mm);
                if dx * dx + dz * dz < 1_900i64 * 1_900i64 {
                    return None;
                }
                continue;
            }
            if !p.kind.is_solid() {
                continue;
            }
            let min_sep = i64::from(((r + p.kind.radius_mm()) * 85 / 100).max(1_150));
            let dx = i64::from(x_mm - p.x_mm);
            let dz = i64::from(z_mm - p.z_mm);
            if dx * dx + dz * dz < min_sep * min_sep {
                return None;
            }
        }
        Some(floor_y)
    }

    #[allow(clippy::too_many_arguments)]
    fn interior_tabletop_clear(
        &self,
        bldg: &BuildingDef,
        floor_lvl: u8,
        min_x: i32,
        max_x: i32,
        min_z: i32,
        max_z: i32,
        x_mm: i32,
        z_mm: i32,
        kind: PropKind,
    ) -> bool {
        let r = kind.radius_mm();
        let margin = (r + 300).max(700);
        if x_mm < min_x + margin
            || x_mm > max_x - margin
            || z_mm < min_z + margin
            || z_mm > max_z - margin
        {
            return false;
        }
        let wall_sq = i64::from(margin) * i64::from(margin);
        for w in &self.walls {
            if w.floor_level != floor_lvl {
                continue;
            }
            let cx = x_mm.clamp(w.min_x, w.max_x);
            let cz = z_mm.clamp(w.min_z, w.max_z);
            let dx = i64::from(x_mm - cx);
            let dz = i64::from(z_mm - cz);
            if dx * dx + dz * dz < wall_sq {
                return false;
            }
        }
        for st in &self.stairs {
            if st.building_id == bldg.id
                && (st.from_floor == floor_lvl || st.to_floor == floor_lvl)
                && x_mm >= st.min_x - 500
                && x_mm <= st.max_x + 500
                && z_mm >= st.min_z - 500
                && z_mm <= st.max_z + 500
            {
                return false;
            }
        }
        for p in &self.props {
            if p.is_destroyed
                || p.floor_level != floor_lvl
                || !p.kind.is_solid()
                || p.kind == PropKind::DoorLeaf
                || matches!(
                    p.kind,
                    PropKind::TeaTable
                        | PropKind::BanquetTable
                        | PropKind::ServingCounter
                        | PropKind::StallTable
                )
            {
                continue;
            }
            let min_sep = i64::from(((r + p.kind.radius_mm()) * 85 / 100).max(850));
            let dx = i64::from(x_mm - p.x_mm);
            let dz = i64::from(z_mm - p.z_mm);
            if dx * dx + dz * dz < min_sep * min_sep {
                return false;
            }
        }
        true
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

    #[test]
    fn t1_m102_cutaway_interiors_are_walkable_elevated_and_colliding_across_all_18_outer_cities() {
        let mut rng = RngService::new(42);
        let scene = SettlementScene::build_qinghe(&mut rng);
        assert_eq!(scene.macro_interiors.len(), crate::OUTER_MACRO_REGION_COUNT);
        let total_rooms: usize = scene.macro_interiors.iter().map(|m| m.rooms.len()).sum();
        let total_doors: usize = scene.macro_interiors.iter().map(|m| m.doorways.len()).sum();
        let total_props: usize = scene.macro_interiors.iter().map(|m| m.props.len()).sum();
        assert_eq!(total_rooms, 44);
        assert_eq!(total_doors, 52);
        assert_eq!(total_props, 243);

        for spec in &scene.macro_interiors {
            let r0 = &spec.rooms[0];
            let cx = (r0.min_x_mm + r0.max_x_mm) / 2;
            let cz = (r0.min_z_mm + r0.max_z_mm) / 2;
            // Raised plinth floor elevation (`room.floor_y_mm`, zero 140-220 mm sinking)
            assert_eq!(
                scene.ground_height_mm(cx, cz),
                r0.floor_y_mm,
                "{:?} Room 0 ground_height_mm must equal room.floor_y_mm",
                spec.region
            );
            let (lbl, indoors) = scene.room_label_at_floor(cx, cz, 0);
            assert!(
                indoors && lbl == r0.role.label_zh(),
                "{:?} Room 0 must report indoors=true and role label, got ({lbl}, {indoors})",
                spec.region
            );
            // Exterior doorway must allow unobstructed passage of a 320 mm actor circle
            let ext_door = spec
                .doorways
                .iter()
                .find(|d| d.from_room_id.is_none())
                .expect("every macro city cutaway must have an exterior doorway");
            let mut dx = ext_door.center_x_mm;
            let mut dz = ext_door.center_z_mm;
            scene.resolve_circle_collision_at_floor(&mut dx, &mut dz, 320, false, 0, None);
            assert!(
                (dx - ext_door.center_x_mm).abs() <= 40 && (dz - ext_door.center_z_mm).abs() <= 40,
                "{:?} exterior doorway blocked actor at ({dx}, {dz}) vs ({}, {})",
                spec.region,
                ext_door.center_x_mm,
                ext_door.center_z_mm
            );
            // Solid wall away from doorways must push actor out
            let mut wx = r0.min_x_mm - crate::WALL_THICKNESS_MM / 2;
            let mut wz = cz;
            scene.resolve_circle_collision_at_floor(&mut wx, &mut wz, 320, false, 0, None);
            assert!(
                (wx - (r0.min_x_mm - crate::WALL_THICKNESS_MM / 2)).abs() >= 100,
                "{:?} Room 0 west wall must push actor out",
                spec.region
            );
            // Solid interior prop must push actor out
            if let Some(prop) = spec.props.iter().find(|p| p.is_solid && p.room_id == 0) {
                let mut px = prop.x_mm;
                let mut pz = prop.z_mm;
                scene.resolve_circle_collision_at_floor(&mut px, &mut pz, 320, false, 0, None);
                assert!(
                    px != prop.x_mm || pz != prop.z_mm,
                    "{:?} solid prop {} must push actor out",
                    spec.region,
                    prop.label_en
                );
            }
        }
    }

    #[test]
    fn t3_creek_bridge_deck_and_approach_ramps_match_290mm_stone_arch() {
        let mut rng = RngService::new(42);
        let scene = SettlementScene::build_qinghe(&mut rng);
        // Center of `翠溪石桥` (z = 95.1 m, x in [-3.8, 3.8] m)
        assert_eq!(scene.ground_height_mm(0, 95_100), CREEK_BRIDGE_DECK_Y_MM);
        assert_eq!(
            scene.ground_height_mm(1_500, 95_000),
            CREEK_BRIDGE_DECK_Y_MM
        );
        assert_eq!(
            scene.ground_height_mm(2_600, 91_700),
            CREEK_BRIDGE_DECK_Y_MM
        );
        assert_eq!(
            scene.ground_height_mm(-2_600, 98_500),
            CREEK_BRIDGE_DECK_Y_MM
        );
        // Smooth north & south approach ramps rise monotonically 0 -> 290 mm -> 0
        let n_mid = scene.ground_height_mm(1_500, 91_100);
        let s_mid = scene.ground_height_mm(1_500, 99_100);
        assert!(n_mid > 100 && n_mid < CREEK_BRIDGE_DECK_Y_MM);
        assert!(s_mid > 100 && s_mid < CREEK_BRIDGE_DECK_Y_MM);
        // Flat road well before/after bridge and banks beside bridge remain 0 mm
        assert_eq!(scene.ground_height_mm(1_500, 88_000), 0);
        assert_eq!(scene.ground_height_mm(1_500, 102_000), 0);
        assert_eq!(scene.ground_height_mm(8_000, 95_100), 0);
    }

    #[test]
    fn w7b_all_door_leaves_are_thin_panels_not_1600mm_blocks() {
        let mut rng = RngService::new(42);
        let scene = SettlementScene::build_qinghe(&mut rng);
        let doors: Vec<&PropDef> = scene
            .props
            .iter()
            .filter(|p| p.kind == PropKind::DoorLeaf)
            .collect();
        assert!(
            doors.len() >= 15,
            "expected at least 15 DoorLeaf props (6 core hub + 9 W1 civic), got {}",
            doors.len()
        );
        for d in doors {
            assert!(
                (120..=240).contains(&d.depth_mm),
                "DoorLeaf at ({}, {}) building {:?} must be a thin 120..=240 mm panel, got depth_mm={}",
                d.x_mm,
                d.z_mm,
                d.building_id,
                d.depth_mm
            );
            assert!(
                (1_000..=2_400).contains(&d.width_mm),
                "DoorLeaf at ({}, {}) building {:?} must have human-scale door width, got width_mm={}",
                d.x_mm,
                d.z_mm,
                d.building_id,
                d.width_mm
            );
        }
    }

    #[test]
    fn w8_region_and_room_label_consistency_zero_anchor_or_halo_mismatches() {
        let mut rng = RngService::new(42);
        let scene = SettlementScene::build_qinghe(&mut rng);

        // 1. 0/91 CivicVenueAnchor region_at mismatches (both anchor & entry coordinates!)
        assert_eq!(scene.civic_venues.len(), 91);
        for v in &scene.civic_venues {
            let reg_anchor = scene.region_at(v.anchor_x_mm, v.anchor_z_mm);
            assert_eq!(
                reg_anchor, v.region,
                "CivicVenueAnchor {} ({:?}) anchor ({},{}) resolved to {:?} instead of {:?}",
                v.name_zh, v.code, v.anchor_x_mm, v.anchor_z_mm, reg_anchor, v.region
            );
            let reg_entry = scene.region_at(v.entry_x_mm, v.entry_z_mm);
            assert_eq!(
                reg_entry, v.region,
                "CivicVenueAnchor {} ({:?}) entry ({},{}) resolved to {:?} instead of {:?}",
                v.name_zh, v.code, v.entry_x_mm, v.entry_z_mm, reg_entry, v.region
            );
        }

        // 2. Specific W1 Qinghe venues resolve strictly to QingheTown, while SouthFishery & NorthernFrontier remain intact
        assert_eq!(scene.region_at(-20_000, -29_000), WorldRegionId::QingheTown); // 北坊净房井台
        assert_eq!(scene.region_at(43_900, 35_800), WorldRegionId::QingheTown); // 清河瓦舍 · 勾栏戏台
        assert_eq!(scene.region_at(55_400, 37_800), WorldRegionId::QingheTown); // 南岸净房井台
        assert_eq!(scene.region_at(46_000, 24_000), WorldRegionId::SouthFishery); // 南岸渔市
        assert_eq!(
            scene.region_at(-38_400, -24_600),
            WorldRegionId::NorthernFrontier
        ); // 黑风外哨

        // 3. 54/54 MacroCivicAnnexes report exact annex.name_zh in room_label_at_floor
        assert_eq!(scene.macro_civic_annexes.len(), 54);
        for annex in &scene.macro_civic_annexes {
            let (lbl, indoors) = scene.room_label_at_floor(annex.center_x_mm, annex.center_z_mm, 0);
            assert_eq!(
                lbl,
                annex.name_zh.as_str(),
                "Annex {} returned wrong room_label {:?}",
                annex.code,
                lbl
            );
            assert!(
                !indoors,
                "Exterior annex {} should not be indoors",
                annex.code
            );
        }

        // 4. 0/18 outer-city halo fallbacks at ±120 m & ±138 m (never generic overland highway labels!)
        for interior in &scene.macro_interiors {
            let (ax, az) = (interior.anchor_x_mm, interior.anchor_z_mm);
            for &(dx, dz) in &[
                (120_000, 0),
                (-120_000, 0),
                (0, 120_000),
                (0, -120_000),
                (120_000, -120_000),
                (-138_000, 138_000),
            ] {
                let px = ax + dx;
                let pz = az + dz;
                assert_eq!(
                    scene.region_at(px, pz),
                    interior.region,
                    "Outer city {:?} halo ({px},{pz}) expected region_at {:?}",
                    interior.region,
                    interior.region
                );
                let (lbl, _) = scene.room_label_at_floor(px, pz, 0);
                let overland = scene.continent_overland_label_zh(px, pz);
                assert_ne!(
                    lbl, overland,
                    "Outer city {:?} halo ({px},{pz}) fell back to overland label {:?}",
                    interior.region, lbl
                );
            }
        }
    }

    #[test]
    fn w11_qinghe_civic_lanterns_raised_bookshelves_facing_room_and_trees_clear_of_buildings_and_alleys()
     {
        let mut rng = RngService::new(42);
        let scene = SettlementScene::build_qinghe(&mut rng);

        // 1. P1.3: All M115 Qinghe civic interior HangingLanterns raised to >= 2_880 mm (out of camera eye-line)
        let civic_names = [
            "安居坊民居甲",
            "安居坊民居乙",
            "北坊净房井台",
            "锦绣织染布庄",
            "清河水磨粮仓",
            "清河瓦舍",
            "清泉混堂",
            "南岸净房井台",
        ];
        let civic_bids: Vec<BuildingId> = scene
            .buildings
            .iter()
            .filter(|b| civic_names.iter().any(|n| b.name_zh.contains(n)))
            .map(|b| b.id)
            .collect();
        assert_eq!(civic_bids.len(), 8);
        let mut checked_lanterns = 0usize;
        for p in &scene.props {
            if p.kind == PropKind::HangingLantern
                && p.building_id.is_some_and(|bid| civic_bids.contains(&bid))
            {
                assert!(
                    (2_880..=2_960).contains(&p.y_mm),
                    "Civic HangingLantern in building {:?} at ({},{}) must hang at 2880..=2960 mm, got {}",
                    p.building_id,
                    p.x_mm,
                    p.z_mm,
                    p.y_mm
                );
                checked_lanterns += 1;
            }
        }
        assert!(
            checked_lanterns >= 14,
            "expected >= 14 raised civic lanterns, got {checked_lanterns}"
        );

        // 2. P4.2: Residential ScrollBookshelves in 安居坊民居甲/乙 face +Z room center (`yaw_u16 == 32_768`)
        let mut checked_shelves = 0usize;
        for p in &scene.props {
            if p.kind == PropKind::ScrollBookshelf
                && p.z_mm == -33_100
                && (p.x_mm == -11_200 || p.x_mm == 16_000)
            {
                assert_eq!(
                    p.yaw_u16, 32_768,
                    "Residential ScrollBookshelf at ({},{}) must face room center (+Z, yaw=32768), got {}",
                    p.x_mm, p.z_mm, p.yaw_u16
                );
                checked_shelves += 1;
            }
        }
        assert_eq!(checked_shelves, 2);

        // 3. P1.2 + V8: Zero Qinghe core trees clip within 2.8 m of walkable buildings (incl. 南岸净房)
        //    or stand inside paved Six Doors alleys, while riparian canal willows stay intact!
        let south_latrine = scene
            .buildings
            .iter()
            .find(|b| b.name_zh.contains("南岸净房"))
            .expect("South Latrine exists");
        for t in &scene.trees {
            if !(-95_000..=95_000).contains(&t.x_mm) || !(-60_000..=60_000).contains(&t.z_mm) {
                continue;
            }
            assert!(
                !(t.x_mm >= south_latrine.min_x - 2_750
                    && t.x_mm <= south_latrine.max_x + 2_750
                    && t.z_mm >= south_latrine.min_z - 2_750
                    && t.z_mm <= south_latrine.max_z + 2_750),
                "Tree at ({},{}) clips South Latrine roof/ceiling canopy",
                t.x_mm,
                t.z_mm
            );
            let on_six_doors_alley = ((6_200..=10_300).contains(&t.x_mm)
                || (20_000..=23_600).contains(&t.x_mm))
                && (-23_200..=1_400).contains(&t.z_mm);
            assert!(
                !on_six_doors_alley,
                "Tree ({:?}) at ({},{}) grows inside paved Six Doors alley!",
                t.kind, t.x_mm, t.z_mm
            );
        }
        let canal_willows = scene
            .trees
            .iter()
            .filter(|t| {
                t.kind == TreeKind::Willow
                    && (-50_000..=60_000).contains(&t.x_mm)
                    && ((10_600..=11_600).contains(&t.z_mm) || (20_000..=20_800).contains(&t.z_mm))
            })
            .count();
        assert!(
            canal_willows >= 10,
            "riparian canal weeping willows must remain intact (got {canal_willows})"
        );
    }

    #[test]
    fn w12_qinghe_courtyard_lawns_clear_pavements_and_goulan_stage_faces_audience() {
        let mut rng = RngService::new(42);
        let scene = SettlementScene::build_qinghe(&mut rng);

        // 1. Goulan Hall `StorytellerStage` faces `+Z` (`yaw_u16 == 32_768`) straight toward audience benches (`z = 37_600`)
        let theater = scene
            .buildings
            .iter()
            .find(|b| b.name_zh.contains("勾栏") || b.name_zh.contains("瓦舍"))
            .expect("Qinghe Goulan Theater building exists");
        let stage = scene
            .props
            .iter()
            .find(|p| p.building_id == Some(theater.id) && p.kind == PropKind::StorytellerStage)
            .expect("Qinghe Goulan StorytellerStage exists");
        assert_eq!(
            stage.yaw_u16, 32_768,
            "Qinghe Goulan StorytellerStage must face +Z audience benches (yaw_u16 == 32_768), got {}",
            stage.yaw_u16
        );
        let bench_z = scene
            .props
            .iter()
            .find(|p| p.building_id == Some(theater.id) && p.kind == PropKind::TheaterBenchRow)
            .expect("Qinghe Goulan TheaterBenchRow exists")
            .z_mm;
        assert!(
            bench_z > stage.z_mm,
            "audience benches (z={bench_z}) must sit south (+Z) of stage (z={})",
            stage.z_mm
        );

        // 2. Every Qinghe Core non-water `GroundCoverDef` stays strictly off paved roads, bridges, plazas & interiors!
        let mut qixia_lawn_count = 0usize;
        let mut apothecary_lawn_count = 0usize;
        let mut south_meadow_count = 0usize;
        for g in &scene.ground_cover {
            let in_qinghe =
                (-75_000..=75_000).contains(&g.x_mm) && (-55_000..=72_000).contains(&g.z_mm);
            if !in_qinghe {
                continue;
            }
            let is_water_flora = matches!(
                g.kind,
                GroundCoverKind::RiverReed
                    | GroundCoverKind::LotusPad
                    | GroundCoverKind::LotusBloom
            );
            if !is_water_flora {
                assert!(
                    !scene.is_qinghe_paved_or_interior_mm(g.x_mm, g.z_mm),
                    "Qinghe groundcover {:?} at ({},{}) clipped paved street/bridge/interior!",
                    g.kind,
                    g.x_mm,
                    g.z_mm
                );
            }
            if (6_600..=35_400).contains(&g.x_mm)
                && (23_000..=41_600).contains(&g.z_mm)
                && !is_water_flora
            {
                qixia_lawn_count += 1;
            }
            if (22_400..=43_600).contains(&g.x_mm)
                && (-28_600..=-14_400).contains(&g.z_mm)
                && !is_water_flora
            {
                apothecary_lawn_count += 1;
            }
            if (-31_600..=1_100).contains(&g.x_mm)
                && (21_400..=45_600).contains(&g.z_mm)
                && !is_water_flora
            {
                south_meadow_count += 1;
            }
        }
        assert!(
            qixia_lawn_count >= 60,
            "Qixia Lotus Garden manicured lawn must be richly populated (>= 60, got {qixia_lawn_count})"
        );
        assert!(
            apothecary_lawn_count >= 25,
            "Apothecary herb lawn must be populated (>= 25, got {apothecary_lawn_count})"
        );
        assert!(
            south_meadow_count >= 50,
            "Southern meadow lawn must be populated (>= 50, got {south_meadow_count})"
        );
    }

    #[test]
    fn w20_urban_city_plan_housing_floorplan_and_zoning_gate() {
        use std::collections::VecDeque;

        let mut rng = RngService::new(42);
        let scene = SettlementScene::build_qinghe(&mut rng);

        // 1. Spacious Housing Distribution (`#1216`/`#1219`): >= 40 individual InnBeds across BOTH
        //    North & South banks, ZERO cramped rooms (> 2 beds/room), and EVERY residence segmented
        //    into walled `堂屋` + `灶房` + `盥洗间` + private bedrooms with comfortable <= 36° stairs!
        let qinghe_walkable: Vec<&BuildingDef> = scene
            .buildings
            .iter()
            .filter(|b| {
                !b.is_background_shell
                    && (-70_000..=66_000).contains(&b.min_x)
                    && (-42_000..=66_000).contains(&b.min_z)
            })
            .collect();
        let qh_beds: usize = scene
            .props
            .iter()
            .filter(|p| {
                p.kind == PropKind::InnBed
                    && p.building_id
                        .is_some_and(|bid| qinghe_walkable.iter().any(|b| b.id == bid))
            })
            .count();
        assert!(
            qh_beds >= 40,
            "Expected >= 40 individual InnBeds across Qinghe residences, got {qh_beds}"
        );
        // Zero cramped dorms: max 2 InnBeds per segmented room across ALL Qinghe storeys!
        let mut south_bank_residences = 0usize;
        let mut north_bank_residences = 0usize;
        for b in &qinghe_walkable {
            let b_beds: usize = scene
                .props
                .iter()
                .filter(|p| p.building_id == Some(b.id) && p.kind == PropKind::InnBed)
                .count();
            if b_beds == 0 {
                continue;
            }
            if b.min_z >= 20_000 {
                south_bank_residences += 1;
            } else {
                north_bank_residences += 1;
            }
            for r in scene.rooms.iter().filter(|r| r.building_id == b.id) {
                let cnt = scene
                    .props
                    .iter()
                    .filter(|p| {
                        p.building_id == Some(b.id)
                            && p.floor_level == 0
                            && p.kind == PropKind::InnBed
                            && p.x_mm >= r.min_x
                            && p.x_mm <= r.max_x
                            && p.z_mm >= r.min_z
                            && p.z_mm <= r.max_z
                    })
                    .count();
                assert!(
                    cnt <= 2,
                    "Cramped 1F bedroom {} in {} has {cnt} > 2 InnBeds!",
                    r.name_zh,
                    b.name_zh
                );
            }
            for ur in scene.upper_rooms.iter().filter(|r| r.building_id == b.id) {
                let cnt = scene
                    .props
                    .iter()
                    .filter(|p| {
                        p.building_id == Some(b.id)
                            && p.floor_level == ur.floor_level
                            && p.kind == PropKind::InnBed
                            && p.x_mm >= ur.min_x
                            && p.x_mm <= ur.max_x
                            && p.z_mm >= ur.min_z
                            && p.z_mm <= ur.max_z
                    })
                    .count();
                assert!(
                    cnt <= 2,
                    "Cramped {}F bedroom {} in {} has {cnt} > 2 InnBeds!",
                    ur.floor_level + 1,
                    ur.name_zh,
                    b.name_zh
                );
            }
            // Dedicated residences (not Winehouse 2F) must have 堂屋 + 灶房 + 盥洗间 + <= 36° stair!
            if b.id != 0 {
                let rnames: Vec<&str> = scene
                    .rooms
                    .iter()
                    .filter(|r| r.building_id == b.id)
                    .map(|r| r.name_zh)
                    .collect();
                assert!(
                    rnames.iter().any(|n| n.contains("堂屋"))
                        && rnames.iter().any(|n| n.contains("灶房"))
                        && rnames.iter().any(|n| n.contains("盥洗间"))
                        && rnames.iter().any(|n| n.contains("卧房")),
                    "Residence {} missing required room segmentation (堂屋/灶房/盥洗间/卧房): {:?}",
                    b.name_zh,
                    rnames
                );
                let st = scene
                    .stairs
                    .iter()
                    .find(|s| s.building_id == b.id)
                    .unwrap_or_else(|| panic!("2F residence {} missing staircase", b.name_zh));
                let run = f64::from((st.max_x - st.min_x).max(st.max_z - st.min_z));
                let rise = f64::from(st.top_y_mm - st.base_y_mm);
                let deg = rise.atan2(run).to_degrees();
                assert!(
                    deg <= 36.0,
                    "Residence {} stair slope {deg:.1}° exceeds 36° comfort cap",
                    b.name_zh
                );
            }
        }
        assert!(
            south_bank_residences >= 3 && north_bank_residences >= 5,
            "Expected >= 5 north & >= 3 south residences, got N={north_bank_residences}, S={south_bank_residences}"
        );

        // 2. Pairwise building separation >= 2.2 m across ALL Qinghe core buildings (walkable + shells)
        let qinghe_all: Vec<&BuildingDef> = scene
            .buildings
            .iter()
            .filter(|b| {
                b.max_x >= -65_000 && b.min_x <= 66_000 && b.max_z >= -45_000 && b.min_z <= 66_000
            })
            .collect();
        for i in 0..qinghe_all.len() {
            for j in (i + 1)..qinghe_all.len() {
                let a = qinghe_all[i];
                let b = qinghe_all[j];
                let dx = (a.min_x - b.max_x).max(b.min_x - a.max_x).max(0);
                let dz = (a.min_z - b.max_z).max(b.min_z - a.max_z).max(0);
                let gap_mm = jianghu_core::isqrt_u64(
                    (i64::from(dx) * i64::from(dx) + i64::from(dz) * i64::from(dz)) as u64,
                ) as i32;
                assert!(
                    gap_mm >= 2_200,
                    "Qinghe building pinch (< 2.2 m): B{}({}) <-> B{}({}) gap={} mm",
                    a.id,
                    a.name_zh,
                    b.id,
                    b.name_zh,
                    gap_mm
                );
            }
        }

        // 3. Dedicated Qinghe district zoning (安居坊 / 瓦舍戏坊 / 水磨仓坊 + west-pushed blackwind_outpost)
        assert_eq!(
            scene.district_at(-11_200, -29_600).id,
            "district.qinghe.residential_ward"
        );
        assert_eq!(
            scene.district_at(16_000, -29_600).id,
            "district.qinghe.residential_ward"
        );
        assert_eq!(
            scene.district_at(34_200, -29_600).id,
            "district.qinghe.residential_ward"
        );
        assert_eq!(
            scene.district_at(50_800, -29_600).id,
            "district.qinghe.residential_ward"
        );
        assert_eq!(
            scene.district_at(-20_600, -29_000).id,
            "district.qinghe.residential_ward"
        );
        assert_eq!(
            scene.district_at(43_900, 35_800).id,
            "district.qinghe.wazi_theater"
        );
        assert_eq!(
            scene.district_at(56_100, 37_800).id,
            "district.qinghe.wazi_theater"
        );
        assert_eq!(
            scene.district_at(-44_250, 29_900).id,
            "district.qinghe.south_residential"
        );
        assert_eq!(
            scene.district_at(45_100, 53_000).id,
            "district.qinghe.wazi_theater"
        );
        let mill_dist = scene.district_at(-24_000, 27_300);
        assert_eq!(mill_dist.id, "district.qinghe.watermill_granary");
        assert!(mill_dist.policy.allow_heavy_carts);
        assert_eq!(
            scene.district_at(-38_400, -24_600).id,
            "district.raid.blackwind_outpost"
        );

        // 4. B00 清河酒楼 1F->2F stair slope <= 38.5 deg
        let inn_stair = scene
            .stairs
            .iter()
            .find(|st| st.building_id == 0)
            .expect("B00 stair");
        let run = f64::from(inn_stair.max_x - inn_stair.min_x);
        let rise = f64::from(inn_stair.top_y_mm - inn_stair.base_y_mm);
        let slope_deg = rise.atan2(run).to_degrees();
        assert!(
            slope_deg <= 38.5,
            "B00 stair slope must be <= 38.5 deg, got {slope_deg:.2}"
        );

        // 5. Real 20 cm flood-fill (r = 350 mm): ZERO sealed/unreachable interior props across ALL
        //    Qinghe walkable buildings & storeys, and >= 94% interior floor reachability!
        let step = 200i32;
        for b in &qinghe_walkable {
            let max_fl = scene
                .upper_rooms
                .iter()
                .filter(|r| r.building_id == b.id)
                .map(|r| r.floor_level)
                .max()
                .unwrap_or(0);
            for fl in 0..=max_fl {
                let (bx0, bx1, bz0, bz1) = if fl == 0 {
                    (b.min_x, b.max_x, b.min_z, b.max_z)
                } else {
                    let mut x0 = i32::MAX;
                    let mut x1 = i32::MIN;
                    let mut z0 = i32::MAX;
                    let mut z1 = i32::MIN;
                    for f in scene
                        .floors
                        .iter()
                        .filter(|f| f.building_id == Some(b.id) && f.floor_level == fl)
                    {
                        x0 = x0.min(f.min_x);
                        x1 = x1.max(f.max_x);
                        z0 = z0.min(f.min_z);
                        z1 = z1.max(f.max_z);
                    }
                    if x0 < x1 {
                        (x0, x1, z0, z1)
                    } else {
                        (b.min_x, b.max_x, b.min_z, b.max_z)
                    }
                };
                let gx0 = bx0 - 1_200;
                let gz0 = bz0 - 1_200;
                let nx = ((bx1 + 1_200 - gx0) / step + 1) as usize;
                let nz = ((bz1 + 1_200 - gz0) / step + 1) as usize;
                let mut walkable = vec![false; nx * nz];
                for iz in 0..nz {
                    let pz = gz0 + iz as i32 * step;
                    for ix in 0..nx {
                        let px = gx0 + ix as i32 * step;
                        let (mut rx, mut rz) = (px, pz);
                        scene.resolve_circle_collision_at_floor(
                            &mut rx,
                            &mut rz,
                            350,
                            false,
                            fl,
                            Some(b.id),
                        );
                        walkable[iz * nx + ix] = (rx - px).abs() <= 40 && (rz - pz).abs() <= 40;
                    }
                }
                let mut visited = vec![false; nx * nz];
                let mut q = VecDeque::new();
                if fl == 0 {
                    for iz in 0..nz {
                        for ix in 0..nx {
                            if (ix == 0 || ix + 1 == nx || iz == 0 || iz + 1 == nz)
                                && walkable[iz * nx + ix]
                            {
                                visited[iz * nx + ix] = true;
                                q.push_back((ix, iz));
                            }
                        }
                    }
                } else {
                    for st in scene
                        .stairs
                        .iter()
                        .filter(|st| st.building_id == b.id && st.to_floor == fl)
                    {
                        let (tx, tz) = match st.ascend_axis {
                            0 => (st.max_x, (st.min_z + st.max_z) / 2),
                            1 => (st.min_x, (st.min_z + st.max_z) / 2),
                            2 => ((st.min_x + st.max_x) / 2, st.max_z),
                            _ => ((st.min_x + st.max_x) / 2, st.min_z),
                        };
                        for &(sx, sz) in &[
                            ((st.min_x + st.max_x) / 2, (st.min_z + st.max_z) / 2),
                            (tx, tz),
                        ] {
                            for dz in -8..=8_i32 {
                                for dx in -8..=8_i32 {
                                    let ix =
                                        ((sx - gx0) / step + dx).clamp(0, nx as i32 - 1) as usize;
                                    let iz =
                                        ((sz - gz0) / step + dz).clamp(0, nz as i32 - 1) as usize;
                                    if walkable[iz * nx + ix] && !visited[iz * nx + ix] {
                                        visited[iz * nx + ix] = true;
                                        q.push_back((ix, iz));
                                    }
                                }
                            }
                        }
                    }
                }
                while let Some((ix, iz)) = q.pop_front() {
                    for (dx, dz) in [(-1i32, 0), (1, 0), (0, -1), (0, 1)] {
                        let nix = ix as i32 + dx;
                        let niz = iz as i32 + dz;
                        if nix >= 0 && nix < nx as i32 && niz >= 0 && niz < nz as i32 {
                            let idx = niz as usize * nx + nix as usize;
                            if walkable[idx] && !visited[idx] {
                                visited[idx] = true;
                                q.push_back((nix as usize, niz as usize));
                            }
                        }
                    }
                }
                let (mut int_walk, mut int_reach) = (0usize, 0usize);
                for iz in 0..nz {
                    let pz = gz0 + iz as i32 * step;
                    if pz < bz0 + 350 || pz > bz1 - 350 {
                        continue;
                    }
                    for ix in 0..nx {
                        let px = gx0 + ix as i32 * step;
                        if px < bx0 + 350 || px > bx1 - 350 {
                            continue;
                        }
                        let idx = iz * nx + ix;
                        if walkable[idx] {
                            int_walk += 1;
                            if visited[idx] {
                                int_reach += 1;
                            }
                        }
                    }
                }
                let pct = if int_walk > 0 {
                    (int_reach as f64 * 100.0) / int_walk as f64
                } else {
                    100.0
                };
                assert!(
                    pct >= 94.0,
                    "B{}({}) fl={} reachability {pct:.1}% < 94.0%",
                    b.id,
                    b.name_zh,
                    fl
                );
                for p in scene.props.iter().filter(|p| {
                    p.building_id == Some(b.id)
                        && p.floor_level == fl
                        && !matches!(p.kind, PropKind::HangingLantern | PropKind::DoorLeaf)
                }) {
                    let pr = (p.width_mm.max(p.depth_mm) / 2).max(p.kind.radius_mm()) + 750;
                    let sr = (pr / step + 1).min(12);
                    let pix = (p.x_mm - gx0) / step;
                    let piz = (p.z_mm - gz0) / step;
                    let mut adj_ok = false;
                    'probe: for dz in -sr..=sr {
                        for dx in -sr..=sr {
                            let ix = pix + dx;
                            let iz = piz + dz;
                            if ix >= 0
                                && ix < nx as i32
                                && iz >= 0
                                && iz < nz as i32
                                && visited[iz as usize * nx + ix as usize]
                            {
                                let wx = gx0 + ix * step;
                                let wz = gz0 + iz * step;
                                let d = jianghu_core::isqrt_u64(
                                    (i64::from(wx - p.x_mm).pow(2) + i64::from(wz - p.z_mm).pow(2))
                                        as u64,
                                ) as i32;
                                if d <= pr {
                                    adj_ok = true;
                                    break 'probe;
                                }
                            }
                        }
                    }
                    assert!(
                        adj_ok,
                        "Unreachable sealed prop {:?} #{} at ({},{}) inside B{}({}) fl={}",
                        p.kind, p.id, p.x_mm, p.z_mm, b.id, b.name_zh, fl
                    );
                }
            }
        }

        // 6. ArchViz interior critic maintains 100.0 (0 defects, 0 wall clips, 0 prop overlaps)
        let archviz = crate::audit::audit_interior_archviz(&scene);
        assert_eq!(
            archviz.total_defects, 0,
            "Expected 0 archviz defects after W20-3 urban/floorplan overhaul, got {}",
            archviz.total_defects
        );
        assert_eq!(archviz.overall_score, 100.0);
    }

    #[test]
    fn w25_hongqiao_parapets_columns_static_obstacles_surface_heights_and_boat_tree_clearance() {
        let mut rng = RngService::new(25_101);
        let scene = SettlementScene::build_qinghe(&mut rng);

        // 1. Hongqiao central arched bridge red balustrades block side-clip while keeping carriageway clear!
        let hongqiao = scene
            .bridges
            .iter()
            .find(|b| !b.is_timber)
            .expect("central Hongqiao bridge");
        let mid_x = (hongqiao.min_x + hongqiao.max_x) / 2;
        let (mut cx, mut cz) = (mid_x, 15_600);
        let _ = scene.resolve_circle_collision_at_floor(&mut cx, &mut cz, 360, false, 0, None);
        assert_eq!(
            (cx, cz),
            (mid_x, 15_600),
            "Hongqiao central carriageway must remain 100% clear"
        );
        let (mut wx, mut wz) = (hongqiao.min_x + 420, 15_600);
        let _ = scene.resolve_circle_collision_at_floor(&mut wx, &mut wz, 360, false, 0, None);
        assert!(
            wx >= hongqiao.min_x + 560 && wz == 15_600,
            "Hongqiao west red balustrade must keep actors off parapet edge, got ({wx},{wz})"
        );
        let (mut ex, mut ez) = (hongqiao.max_x - 420, 15_600);
        let _ = scene.resolve_circle_collision_at_floor(&mut ex, &mut ez, 360, false, 0, None);
        assert!(
            ex <= hongqiao.max_x - 560 && ez == 15_600,
            "Hongqiao east red balustrade must keep actors off parapet edge, got ({ex},{ez})"
        );

        // 2. Unconditional Qinghe Tavern 1F brick hearth & Viceroy vault in `static_obstacles`
        let (mut hx, mut hz) = (-5_600, -6_900);
        let _ = scene.resolve_circle_collision_at_floor(&mut hx, &mut hz, 360, false, 0, Some(0));
        assert!(
            (hx, hz) != (-5_600, -6_900),
            "Qinghe Tavern 1F dual-wok brick hearth must push actors out unconditionally"
        );
        let (mut vx, mut vz) = (1_040, -7_690);
        let _ = scene.resolve_circle_collision_at_floor(&mut vx, &mut vz, 360, false, 0, Some(0));
        assert!(
            (vx, vz) != (1_040, -7_690),
            "Qinghe Tavern 1F Viceroy vault must push actors out unconditionally"
        );

        // 3. `columns`, non-market `stalls`, non-market `trees`, and non-market `promenade_lamps` resolve cleanly
        let col = scene
            .columns
            .iter()
            .find(|c| c.floor_level == 0)
            .expect("floor-0 column");
        let (mut px, mut pz) = (col.x_mm + 40, col.z_mm + 40);
        let _ = scene.resolve_circle_collision_at_floor(&mut px, &mut pz, 360, false, 0, None);
        let cd2 = i64::from(px - col.x_mm).pow(2) + i64::from(pz - col.z_mm).pow(2);
        let min_cr = i64::from(360 + col.radius_mm.max(140) - 4);
        assert!(
            cd2 >= min_cr * min_cr,
            "floor-0 structural column must separate actor cleanly (d2={cd2})"
        );

        let tree = scene
            .trees
            .iter()
            .find(|t| !crate::qinghe::on_market(t.x_mm, t.z_mm) && t.x_mm.abs() < 60_000)
            .expect("non-market tree");
        let (mut tx, mut tz) = (tree.x_mm + 20, tree.z_mm + 20);
        assert!(
            scene.resolve_scene_extra_obstacles_floor0(&mut tx, &mut tz, 360, 0),
            "non-market tree trunk must push overlapping actor outward"
        );

        // 4. Walkable surface heights: timber canal bridges (190 mm), piers (120 mm), 1F tavern slab (50 mm), 0 sink!
        assert_eq!(
            scene.building_base_y_mm(0),
            0,
            "building_base_y_mm must have zero -50 mm floor sink"
        );
        let timber_br = scene
            .bridges
            .iter()
            .find(|b| b.is_timber)
            .expect("timber canal bridge");
        assert_eq!(
            scene.ground_height_mm((timber_br.min_x + timber_br.max_x) / 2, 15_600),
            190,
            "timber canal bridge deck must sample at 190 mm"
        );
        let pier = &scene.piers[0];
        assert_eq!(
            scene.ground_height_mm((pier.min_x + pier.max_x) / 2, (pier.min_z + pier.max_z) / 2),
            120,
            "mooring pier deck must sample at 120 mm"
        );
        assert_eq!(
            scene.ground_height_mm(-4_400, -4_800),
            50,
            "Qinghe Tavern 1F plank slab must sample at 50 mm"
        );

        // 5. Moored Qinghe sampans stay clear of timber piers & Xinghua trees stay clear of farmhouses!
        for boat in &scene.boats {
            for p in &scene.piers {
                let cx = boat.x_mm.clamp(p.min_x, p.max_x);
                let cz = boat.z_mm.clamp(p.min_z, p.max_z);
                let d = jianghu_core::isqrt_u64(
                    (i64::from(boat.x_mm - cx).pow(2) + i64::from(boat.z_mm - cz).pow(2)) as u64,
                ) as i32;
                assert!(
                    d >= 1_800,
                    "sampan at ({},{}) clipped pier [{},{} x {},{}] (dist={d} mm < 1800)",
                    boat.x_mm,
                    boat.z_mm,
                    p.min_x,
                    p.max_x,
                    p.min_z,
                    p.max_z
                );
            }
        }
        for fh in &scene.rural_farmhouses {
            let hw = fh.width_mm / 2 + 500;
            let hd = fh.depth_mm / 2 + 500;
            for t in &scene.trees {
                let inside = (t.x_mm - fh.x_mm).abs() < hw && (t.z_mm - fh.z_mm).abs() < hd;
                assert!(
                    !inside,
                    "tree at ({},{}) penetrated rural farmhouse {} at ({},{})",
                    t.x_mm, t.z_mm, fh.name_zh, fh.x_mm, fh.z_mm
                );
            }
        }
    }
}
