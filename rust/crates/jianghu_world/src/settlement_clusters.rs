//! W20-6 — Northern Song Central-Place Tiered Settlement Cluster Architecture (`聚落层级与都市圈`).
//!
//! 100% pure-integer, deterministic Song Empire urban hierarchy & economic cluster model:
//! - Maps ALL `31` playable `WorldRegionId`s (`R01–R31`) plus `60` named surrounding satellite
//!   towns, market villages, resource hamlets, and waystation posts (`91` total settlement nodes)
//!   across `7` regional Northern Song clusters.
//! - Enforces Central-Place spacing rings (`SatelliteTown <= 80 km` from `Metropolis`,
//!   `MarketVillage / ResourceHamlet / WaystationPost <= 15 km` from `SatelliteTown`), strict
//!   tree ancestry (`0` orphans, `0` cycles), tier-calibrated population/households/storey caps,
//!   civic/utility facility checklists, pure-integer spatial gravity scores, and self-sufficient
//!   primary-inward <-> processed-outward cluster supply balance.
//!
//! Zero floating-point math, zero `HashMap`/`HashSet`, zero Bevy/SceneTree dependencies.

use crate::WorldRegionId;
use jianghu_core::{StateHash, isqrt_u64};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Exact count of named Song settlements in the Empire cluster network (`7 × 13 = 91`).
pub const TOTAL_SETTLEMENT_CLUSTER_NODES: usize = 91;
/// Maximum allowed Euclidean distance from a `SatelliteTown` to its parent `Metropolis` (`80 km`).
pub const MAX_SATELLITE_RING_KM: u32 = 80;
/// Maximum allowed Euclidean distance from a Tier-3 village/hamlet/post to its `SatelliteTown` (`15 km`).
pub const MAX_VILLAGE_RING_KM: u32 = 15;
/// Minimum required `SatelliteTown`s anchoring every `Metropolis`.
pub const MIN_SATELLITES_PER_METROPOLIS: usize = 2;
/// Maximum `SatelliteTown`s anchoring every `Metropolis`.
pub const MAX_SATELLITES_PER_METROPOLIS: usize = 4;
/// Minimum required Tier-3 rural/post nodes ringing every `SatelliteTown`.
pub const MIN_VILLAGES_PER_SATELLITE: usize = 2;
/// Maximum Tier-3 rural/post nodes ringing every `SatelliteTown`.
pub const MAX_VILLAGES_PER_SATELLITE: usize = 4;

/// Northern Song five-tier Central-Place settlement hierarchy (`都城/大府 -> 卫星镇 -> 市村/农渔矿村/驿站`).
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize,
)]
#[repr(u8)]
pub enum SettlementTier {
    /// Tier 1: Imperial capital or regional grand prefecture (`都城/大府`, `2–3F`).
    Metropolis = 0,
    /// Tier 2: County seat, canal lock market, or specialized artisan town (`卫星镇/县城`, `1–2F`).
    #[default]
    SatelliteTown = 1,
    /// Tier 3a: Periodic market village & rural trading center (`市村`, `1F` courtyard).
    MarketVillage = 2,
    /// Tier 3b: Primary extraction hamlet — farming, fishery, kiln clay, timber, salt, ore (`农渔矿村`, `1F`).
    ResourceHamlet = 3,
    /// Tier 3c: Fortified frontier pass, river customs post, or imperial courier station (`驿站/关隘`, `1F`).
    WaystationPost = 4,
}

impl SettlementTier {
    pub const ALL: [Self; 5] = [
        Self::Metropolis,
        Self::SatelliteTown,
        Self::MarketVillage,
        Self::ResourceHamlet,
        Self::WaystationPost,
    ];

    pub const fn label_en(self) -> &'static str {
        match self {
            Self::Metropolis => "Metropolis",
            Self::SatelliteTown => "Satellite Town",
            Self::MarketVillage => "Market Village",
            Self::ResourceHamlet => "Resource Hamlet",
            Self::WaystationPost => "Waystation Post",
        }
    }

    pub const fn label_zh(self) -> &'static str {
        match self {
            Self::Metropolis => "都城大府",
            Self::SatelliteTown => "卫星县镇",
            Self::MarketVillage => "乡里市村",
            Self::ResourceHamlet => "农渔矿村",
            Self::WaystationPost => "官驿关隘",
        }
    }

    /// Hierarchical rank (`0` = root Metropolis, `1` = SatelliteTown, `2` = Tier-3 rural/post).
    #[inline]
    pub const fn hierarchy_depth(self) -> u8 {
        match self {
            Self::Metropolis => 0,
            Self::SatelliteTown => 1,
            Self::MarketVillage | Self::ResourceHamlet | Self::WaystationPost => 2,
        }
    }

    /// Authentic Northern Song floor-plan storey bounds `(min_storeys, max_storeys)`.
    #[inline]
    pub const fn storey_bounds(self) -> (u8, u8) {
        match self {
            Self::Metropolis => (2, 3),
            Self::SatelliteTown => (1, 2),
            Self::MarketVillage | Self::ResourceHamlet | Self::WaystationPost => (1, 1),
        }
    }

    /// Calibrated Northern Song population band `(min_pop, max_pop)`.
    #[inline]
    pub const fn population_band(self) -> (u32, u32) {
        match self {
            Self::Metropolis => (85_000, 240_000),
            Self::SatelliteTown => (12_000, 42_000),
            Self::MarketVillage => (1_600, 4_800),
            Self::ResourceHamlet => (450, 1_800),
            Self::WaystationPost => (380, 1_600),
        }
    }

    /// Maximum legal distance (`km`) to this tier's parent hub (`0` for root Metropolis).
    #[inline]
    pub const fn max_parent_distance_km(self) -> u32 {
        match self {
            Self::Metropolis => 0,
            Self::SatelliteTown => MAX_SATELLITE_RING_KM,
            Self::MarketVillage | Self::ResourceHamlet | Self::WaystationPost => {
                MAX_VILLAGE_RING_KM
            }
        }
    }

    /// Minimum mandatory civic & utility facility flags for this settlement tier.
    #[inline]
    pub const fn required_facilities(self) -> CivicFacilityFlags {
        match self {
            Self::Metropolis => CivicFacilityFlags::METROPOLIS_REQUIRED,
            Self::SatelliteTown => CivicFacilityFlags::SATELLITE_REQUIRED,
            Self::MarketVillage => CivicFacilityFlags::MARKET_VILLAGE_REQUIRED,
            Self::ResourceHamlet => CivicFacilityFlags::RESOURCE_HAMLET_REQUIRED,
            Self::WaystationPost => CivicFacilityFlags::WAYSTATION_REQUIRED,
        }
    }
}

/// Seven major Northern Song regional urban-economic clusters spanning the `1,680 × 1,680 km` Empire.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize,
)]
#[repr(u8)]
pub enum RegionalClusterId {
    #[default]
    CentralPlainsKaifeng = 0,
    JiangnanLinan = 1,
    MiddleYangtzeWuchang = 2,
    ShuHanChengdu = 3,
    MaritimeQuanzhou = 4,
    SilkRoadFrontier = 5,
    LingnanGuangzhou = 6,
}

impl RegionalClusterId {
    pub const ALL: [Self; 7] = [
        Self::CentralPlainsKaifeng,
        Self::JiangnanLinan,
        Self::MiddleYangtzeWuchang,
        Self::ShuHanChengdu,
        Self::MaritimeQuanzhou,
        Self::SilkRoadFrontier,
        Self::LingnanGuangzhou,
    ];

    pub const fn label_en(self) -> &'static str {
        match self {
            Self::CentralPlainsKaifeng => "Central Plains · Kaifeng",
            Self::JiangnanLinan => "Jiangnan · Lin'an",
            Self::MiddleYangtzeWuchang => "Middle Yangtze · Wuchang",
            Self::ShuHanChengdu => "Shu-Han · Chengdu",
            Self::MaritimeQuanzhou => "Maritime · Quanzhou",
            Self::SilkRoadFrontier => "Silk Road & Frontier · Luoyang",
            Self::LingnanGuangzhou => "Lingnan · Guangzhou",
        }
    }

    pub const fn label_zh(self) -> &'static str {
        match self {
            Self::CentralPlainsKaifeng => "中原开封都市圈",
            Self::JiangnanLinan => "江南临安都市圈",
            Self::MiddleYangtzeWuchang => "江汉武昌都市圈",
            Self::ShuHanChengdu => "巴蜀成都都市圈",
            Self::MaritimeQuanzhou => "刺桐泉州海丝群",
            Self::SilkRoadFrontier => "西京丝路边关群",
            Self::LingnanGuangzhou => "岭南番坊海丝群",
        }
    }
}

/// Transport corridor hierarchy connecting regional clusters, satellite towns, and rural hinterlands.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum CorridorKind {
    ImperialAvenue = 0,
    GrandCanalWaterway = 1,
    RiverRoute = 2,
    SatelliteRoad = 3,
    VillageFeederTrail = 4,
}

impl CorridorKind {
    pub const fn label_en(self) -> &'static str {
        match self {
            Self::ImperialAvenue => "Imperial Avenue",
            Self::GrandCanalWaterway => "Grand Canal Waterway",
            Self::RiverRoute => "River Route",
            Self::SatelliteRoad => "Satellite Road",
            Self::VillageFeederTrail => "Village Feeder Trail",
        }
    }

    pub const fn label_zh(self) -> &'static str {
        match self {
            Self::ImperialAvenue => "御道官道",
            Self::GrandCanalWaterway => "大运河漕道",
            Self::RiverRoute => "江河航道",
            Self::SatelliteRoad => "州县驿路",
            Self::VillageFeederTrail => "乡里通径",
        }
    }

    /// Relative freight throughput multiplier in basis points (`10_000 = 1.0x`).
    #[inline]
    pub const fn capacity_bps(self) -> u32 {
        match self {
            Self::GrandCanalWaterway => 18_000,
            Self::RiverRoute => 15_000,
            Self::ImperialAvenue => 13_500,
            Self::SatelliteRoad => 9_500,
            Self::VillageFeederTrail => 6_000,
        }
    }
}

/// Raw primary hinterland commodities exported inward toward Satellite Towns & Metropolises.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum PrimaryCommodity {
    Grain = 0,
    Fish = 1,
    Tea = 2,
    RawSilk = 3,
    Herbs = 4,
    TimberCharcoal = 5,
    Clay = 6,
    Ore = 7,
}

impl PrimaryCommodity {
    pub const ALL: [Self; 8] = [
        Self::Grain,
        Self::Fish,
        Self::Tea,
        Self::RawSilk,
        Self::Herbs,
        Self::TimberCharcoal,
        Self::Clay,
        Self::Ore,
    ];

    pub const fn label_zh(self) -> &'static str {
        match self {
            Self::Grain => "漕粮五谷",
            Self::Fish => "江海鲜渔",
            Self::Tea => "山茶茗芽",
            Self::RawSilk => "桑蚕生丝",
            Self::Herbs => "道地药材",
            Self::TimberCharcoal => "良材薪炭",
            Self::Clay => "瓷泥陶土",
            Self::Ore => "铁铜矿砂",
        }
    }
}

/// Value-added urban commodities manufactured by Metropolises & Satellite Towns and shipped outward.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum ProcessedCommodity {
    RefinedTextiles = 0,
    IronTools = 1,
    ElixirsMedicine = 2,
    RefinedSalt = 3,
    PorcelainWare = 4,
    PaperBooks = 5,
}

impl ProcessedCommodity {
    pub const ALL: [Self; 6] = [
        Self::RefinedTextiles,
        Self::IronTools,
        Self::ElixirsMedicine,
        Self::RefinedSalt,
        Self::PorcelainWare,
        Self::PaperBooks,
    ];

    pub const fn label_zh(self) -> &'static str {
        match self {
            Self::RefinedTextiles => "蜀锦杭绸",
            Self::IronTools => "农具兵械",
            Self::ElixirsMedicine => "成药丹丸",
            Self::RefinedSalt => "官盐精卤",
            Self::PorcelainWare => "官窑瓷器",
            Self::PaperBooks => "雕版纸书",
        }
    }
}

/// Bitmask of civic & utility infrastructure present at a settlement node.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct CivicFacilityFlags(pub u16);

impl CivicFacilityFlags {
    pub const CITY_WALL_GATE: u16 = 1 << 0;
    pub const GRANARY: u16 = 1 << 1;
    pub const YAMEN: u16 = 1 << 2;
    pub const ACADEMY: u16 = 1 << 3;
    pub const BATHHOUSE: u16 = 1 << 4;
    pub const WELL: u16 = 1 << 5;
    pub const LATRINE: u16 = 1 << 6;
    pub const INN: u16 = 1 << 7;
    pub const MARKET: u16 = 1 << 8;
    pub const WORKSHOPS: u16 = 1 << 9;

    pub const METROPOLIS_REQUIRED: Self = Self(
        Self::CITY_WALL_GATE
            | Self::GRANARY
            | Self::YAMEN
            | Self::ACADEMY
            | Self::BATHHOUSE
            | Self::WELL
            | Self::LATRINE
            | Self::INN
            | Self::MARKET
            | Self::WORKSHOPS,
    );
    pub const SATELLITE_REQUIRED: Self = Self(
        Self::GRANARY
            | Self::YAMEN
            | Self::WELL
            | Self::LATRINE
            | Self::INN
            | Self::MARKET
            | Self::WORKSHOPS,
    );
    pub const MARKET_VILLAGE_REQUIRED: Self =
        Self(Self::GRANARY | Self::WELL | Self::LATRINE | Self::INN | Self::MARKET);
    pub const RESOURCE_HAMLET_REQUIRED: Self =
        Self(Self::GRANARY | Self::WELL | Self::LATRINE | Self::WORKSHOPS);
    pub const WAYSTATION_REQUIRED: Self =
        Self(Self::CITY_WALL_GATE | Self::GRANARY | Self::WELL | Self::LATRINE | Self::INN);

    #[inline]
    pub const fn contains_all(self, required: Self) -> bool {
        (self.0 & required.0) == required.0
    }

    #[inline]
    pub const fn count_facilities(self) -> u32 {
        self.0.count_ones()
    }
}

/// One node in the Northern Song Central-Place tiered settlement network.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SettlementClusterNode {
    pub id: u16,
    pub code: &'static str,
    pub name_en: &'static str,
    pub name_zh: &'static str,
    pub tier: SettlementTier,
    pub cluster: RegionalClusterId,
    pub circuit_id: u8,
    pub world_region: Option<WorldRegionId>,
    pub parent_id: Option<u16>,
    pub parent_corridor: Option<CorridorKind>,
    /// Integer kilometer position `[x_km, z_km]` on the `1,680 × 1,680 km` Northern Song Atlas.
    pub atlas_km: [i32; 2],
    pub population: u32,
    pub households: u32,
    pub max_storeys: u8,
    pub facilities: CivicFacilityFlags,
    /// Annual raw primary commodity surplus exported inward (`tons/year`).
    pub primary_exports: &'static [(PrimaryCommodity, u32)],
    /// Annual processed urban goods manufactured & shipped outward (`tons/year`).
    pub processed_exports: &'static [(ProcessedCommodity, u32)],
    /// Annual primary food/material consumption demand (`tons/year`).
    pub primary_demand_tons: u32,
    /// Annual processed goods demand (`tons/year`).
    pub processed_demand_tons: u32,
}

/// Directed transport corridor connecting parent-child settlements or inter-cluster metropolises.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClusterCorridorEdge {
    pub from_id: u16,
    pub to_id: u16,
    pub kind: CorridorKind,
    pub distance_km: u32,
    pub is_inter_cluster: bool,
    /// Pure-integer spatial gravity score `((pop_a/100) * (pop_b/100)) / max(dist_km^2, 1)`.
    pub gravity_score: u64,
    /// Daily two-way commodity tonnage estimate along this corridor.
    pub daily_freight_tons: u32,
}

/// Aggregated pure-integer telemetry & supply balance for one regional urban cluster.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RegionalClusterSummary {
    pub cluster: RegionalClusterId,
    pub metropolis_id: u16,
    pub metropolis_name_en: String,
    pub metropolis_name_zh: String,
    pub node_count: usize,
    pub satellite_count: usize,
    pub market_village_count: usize,
    pub resource_hamlet_count: usize,
    pub waystation_count: usize,
    pub total_population: u32,
    pub total_households: u32,
    pub max_satellite_dist_km: u32,
    pub max_village_dist_km: u32,
    pub primary_supply_tons: u32,
    pub primary_demand_tons: u32,
    pub processed_supply_tons: u32,
    pub processed_demand_tons: u32,
    pub distinct_primary_commodities: usize,
    pub distinct_processed_commodities: usize,
    pub supply_balanced: bool,
    pub total_gravity_score: u64,
}

/// Full deterministic audit report across the entire Northern Song tiered cluster hierarchy.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClusterHierarchyAudit {
    pub total_nodes: usize,
    pub total_clusters: usize,
    pub total_corridors: usize,
    pub mapped_world_regions: usize,
    pub orphan_nodes: usize,
    pub cycle_nodes: usize,
    pub depth_violations: usize,
    pub ring_distance_violations: usize,
    pub storey_cap_violations: usize,
    pub facility_violations: usize,
    pub population_band_violations: usize,
    pub household_ratio_violations: usize,
    pub imbalanced_clusters: usize,
    pub cluster_summaries: Vec<RegionalClusterSummary>,
    pub issues: Vec<String>,
    pub all_passed: bool,
    pub state_hash: StateHash,
}

// =============================================================================
// 1. Pure-Integer Spatial Distance & Gravity Primitives
// =============================================================================

/// Exact integer kilometer Euclidean distance between two Song Atlas coordinates.
#[inline]
pub fn dist_km(a: [i32; 2], b: [i32; 2]) -> u32 {
    let dx = i64::from(a[0]) - i64::from(b[0]);
    let dz = i64::from(a[1]) - i64::from(b[1]);
    isqrt_u64((dx * dx + dz * dz) as u64) as u32
}

/// Pure-integer spatial gravity interaction score between two settlement nodes:
/// `((pop_a / 100) * (pop_b / 100) * corridor_bps) / (max(dist_km^2, 1) * 10_000)`.
#[inline]
pub fn gravity_interaction_score(
    a: &SettlementClusterNode,
    b: &SettlementClusterNode,
    corridor: CorridorKind,
) -> u64 {
    let d = u64::from(dist_km(a.atlas_km, b.atlas_km)).max(1);
    let pa = u64::from(a.population / 100).max(1);
    let pb = u64::from(b.population / 100).max(1);
    let numer = pa
        .saturating_mul(pb)
        .saturating_mul(u64::from(corridor.capacity_bps()));
    let denom = d.saturating_mul(d).saturating_mul(10_000);
    (numer / denom).max(1)
}

// =============================================================================
// 2. Canonical 91-Node Northern Song Multi-Tier Cluster Registry (`7 × 13`)
// =============================================================================

const METROPOLIS_PROCESSED_CENTRAL: &[(ProcessedCommodity, u32)] = &[
    (ProcessedCommodity::RefinedTextiles, 640),
    (ProcessedCommodity::IronTools, 520),
    (ProcessedCommodity::ElixirsMedicine, 380),
    (ProcessedCommodity::RefinedSalt, 480),
    (ProcessedCommodity::PorcelainWare, 320),
    (ProcessedCommodity::PaperBooks, 460),
];
const METROPOLIS_PROCESSED_JIANGNAN: &[(ProcessedCommodity, u32)] = &[
    (ProcessedCommodity::RefinedTextiles, 820),
    (ProcessedCommodity::IronTools, 380),
    (ProcessedCommodity::ElixirsMedicine, 340),
    (ProcessedCommodity::RefinedSalt, 440),
    (ProcessedCommodity::PorcelainWare, 540),
    (ProcessedCommodity::PaperBooks, 520),
];
const METROPOLIS_PROCESSED_YANGTZE: &[(ProcessedCommodity, u32)] = &[
    (ProcessedCommodity::RefinedTextiles, 460),
    (ProcessedCommodity::IronTools, 540),
    (ProcessedCommodity::ElixirsMedicine, 420),
    (ProcessedCommodity::RefinedSalt, 390),
    (ProcessedCommodity::PorcelainWare, 310),
    (ProcessedCommodity::PaperBooks, 440),
];
const METROPOLIS_PROCESSED_SHUHAN: &[(ProcessedCommodity, u32)] = &[
    (ProcessedCommodity::RefinedTextiles, 760),
    (ProcessedCommodity::IronTools, 440),
    (ProcessedCommodity::ElixirsMedicine, 410),
    (ProcessedCommodity::RefinedSalt, 520),
    (ProcessedCommodity::PorcelainWare, 290),
    (ProcessedCommodity::PaperBooks, 480),
];
const METROPOLIS_PROCESSED_MARITIME: &[(ProcessedCommodity, u32)] = &[
    (ProcessedCommodity::RefinedTextiles, 580),
    (ProcessedCommodity::IronTools, 460),
    (ProcessedCommodity::ElixirsMedicine, 440),
    (ProcessedCommodity::RefinedSalt, 560),
    (ProcessedCommodity::PorcelainWare, 620),
    (ProcessedCommodity::PaperBooks, 340),
];
const METROPOLIS_PROCESSED_SILKROAD: &[(ProcessedCommodity, u32)] = &[
    (ProcessedCommodity::RefinedTextiles, 520),
    (ProcessedCommodity::IronTools, 560),
    (ProcessedCommodity::ElixirsMedicine, 450),
    (ProcessedCommodity::RefinedSalt, 420),
    (ProcessedCommodity::PorcelainWare, 380),
    (ProcessedCommodity::PaperBooks, 510),
];
const METROPOLIS_PROCESSED_LINGNAN: &[(ProcessedCommodity, u32)] = &[
    (ProcessedCommodity::RefinedTextiles, 540),
    (ProcessedCommodity::IronTools, 520),
    (ProcessedCommodity::ElixirsMedicine, 490),
    (ProcessedCommodity::RefinedSalt, 510),
    (ProcessedCommodity::PorcelainWare, 560),
    (ProcessedCommodity::PaperBooks, 320),
];

const SAT_PROCESSED_MARKET: &[(ProcessedCommodity, u32)] = &[
    (ProcessedCommodity::RefinedTextiles, 160),
    (ProcessedCommodity::IronTools, 180),
    (ProcessedCommodity::ElixirsMedicine, 120),
    (ProcessedCommodity::RefinedSalt, 190),
];
const SAT_PROCESSED_CRAFT: &[(ProcessedCommodity, u32)] = &[
    (ProcessedCommodity::PorcelainWare, 260),
    (ProcessedCommodity::IronTools, 170),
    (ProcessedCommodity::RefinedTextiles, 150),
    (ProcessedCommodity::PaperBooks, 120),
];
const SAT_PROCESSED_SALT: &[(ProcessedCommodity, u32)] = &[
    (ProcessedCommodity::RefinedSalt, 340),
    (ProcessedCommodity::IronTools, 140),
    (ProcessedCommodity::RefinedTextiles, 120),
    (ProcessedCommodity::ElixirsMedicine, 100),
];
const SAT_PROCESSED_ACADEMY: &[(ProcessedCommodity, u32)] = &[
    (ProcessedCommodity::PaperBooks, 260),
    (ProcessedCommodity::ElixirsMedicine, 180),
    (ProcessedCommodity::RefinedTextiles, 140),
    (ProcessedCommodity::IronTools, 110),
];

const SAT_PRIMARY_GRAIN: &[(PrimaryCommodity, u32)] = &[(PrimaryCommodity::Grain, 320)];
const SAT_PRIMARY_SILK: &[(PrimaryCommodity, u32)] = &[
    (PrimaryCommodity::RawSilk, 180),
    (PrimaryCommodity::Grain, 220),
];
const SAT_PRIMARY_CLAY: &[(PrimaryCommodity, u32)] =
    &[(PrimaryCommodity::Clay, 220), (PrimaryCommodity::Tea, 140)];
const SAT_PRIMARY_ORE: &[(PrimaryCommodity, u32)] = &[
    (PrimaryCommodity::Ore, 210),
    (PrimaryCommodity::TimberCharcoal, 180),
];

const VIL_GRAIN_SILK: &[(PrimaryCommodity, u32)] = &[
    (PrimaryCommodity::Grain, 420),
    (PrimaryCommodity::RawSilk, 140),
];
const VIL_FISH_GRAIN: &[(PrimaryCommodity, u32)] = &[
    (PrimaryCommodity::Fish, 340),
    (PrimaryCommodity::Grain, 280),
];
const VIL_HERB_TIMBER: &[(PrimaryCommodity, u32)] = &[
    (PrimaryCommodity::Herbs, 190),
    (PrimaryCommodity::TimberCharcoal, 310),
];
const VIL_TEA_HERB: &[(PrimaryCommodity, u32)] = &[
    (PrimaryCommodity::Tea, 260),
    (PrimaryCommodity::Herbs, 180),
    (PrimaryCommodity::Grain, 180),
];
const VIL_CLAY_ORE: &[(PrimaryCommodity, u32)] = &[
    (PrimaryCommodity::Clay, 290),
    (PrimaryCommodity::Ore, 210),
    (PrimaryCommodity::TimberCharcoal, 160),
];
const VIL_GRAIN_CLAY: &[(PrimaryCommodity, u32)] = &[
    (PrimaryCommodity::Grain, 390),
    (PrimaryCommodity::Clay, 190),
];
const VIL_ORE_TIMBER: &[(PrimaryCommodity, u32)] = &[
    (PrimaryCommodity::Ore, 250),
    (PrimaryCommodity::TimberCharcoal, 240),
];
const VIL_FISH_CLAY: &[(PrimaryCommodity, u32)] = &[
    (PrimaryCommodity::Fish, 310),
    (PrimaryCommodity::Clay, 200),
    (PrimaryCommodity::Grain, 200),
];
const VIL_TEA_TIMBER: &[(PrimaryCommodity, u32)] = &[
    (PrimaryCommodity::Tea, 240),
    (PrimaryCommodity::TimberCharcoal, 250),
];
const VIL_GRAIN_HERB_FISH: &[(PrimaryCommodity, u32)] = &[
    (PrimaryCommodity::Grain, 360),
    (PrimaryCommodity::Herbs, 160),
    (PrimaryCommodity::Fish, 220),
];

const FAC_METRO: CivicFacilityFlags = CivicFacilityFlags::METROPOLIS_REQUIRED;
const FAC_SAT_FULL: CivicFacilityFlags = CivicFacilityFlags(
    CivicFacilityFlags::SATELLITE_REQUIRED.0
        | CivicFacilityFlags::CITY_WALL_GATE
        | CivicFacilityFlags::BATHHOUSE,
);
const FAC_SAT_ACADEMY: CivicFacilityFlags = CivicFacilityFlags(
    CivicFacilityFlags::SATELLITE_REQUIRED.0
        | CivicFacilityFlags::ACADEMY
        | CivicFacilityFlags::BATHHOUSE,
);
const FAC_MARKET_VIL: CivicFacilityFlags = CivicFacilityFlags::MARKET_VILLAGE_REQUIRED;
const FAC_HAMLET: CivicFacilityFlags = CivicFacilityFlags::RESOURCE_HAMLET_REQUIRED;
const FAC_WAYSTATION: CivicFacilityFlags = CivicFacilityFlags::WAYSTATION_REQUIRED;

/// Complete 91-node Northern Song tiered settlement cluster dataset (`7` Metropolises,
/// `21` Satellite Towns, `63` Villages/Hamlets/Waystations — covering all `31/31` `WorldRegionId`s).
pub const SONG_SETTLEMENT_NODES: [SettlementClusterNode; TOTAL_SETTLEMENT_CLUSTER_NODES] = [
    // =========================================================================
    // CLUSTER 0: CentralPlainsKaifeng (`中原开封都市圈`, Metropolis @ [940, 620])
    // =========================================================================
    SettlementClusterNode {
        id: 0,
        code: "cluster.kaifeng.bianjing_metro",
        name_en: "Bianjing Imperial Metropolis",
        name_zh: "东京汴京 · 樊楼御街",
        tier: SettlementTier::Metropolis,
        cluster: RegionalClusterId::CentralPlainsKaifeng,
        circuit_id: 1,
        world_region: Some(WorldRegionId::BianjingMetro),
        parent_id: None,
        parent_corridor: None,
        atlas_km: [940, 620],
        population: 215_000,
        households: 44_800,
        max_storeys: 3,
        facilities: FAC_METRO,
        primary_exports: &[],
        processed_exports: METROPOLIS_PROCESSED_CENTRAL,
        primary_demand_tons: 2_600,
        processed_demand_tons: 1_100,
    },
    SettlementClusterNode {
        id: 1,
        code: "cluster.kaifeng.qinghe_town",
        name_en: "Qinghe Rainbow-Bridge Town",
        name_zh: "清河镇 · 虹桥漕市",
        tier: SettlementTier::SatelliteTown,
        cluster: RegionalClusterId::CentralPlainsKaifeng,
        circuit_id: 0,
        world_region: Some(WorldRegionId::QingheTown),
        parent_id: Some(0),
        parent_corridor: Some(CorridorKind::GrandCanalWaterway),
        atlas_km: [984, 612],
        population: 24_600,
        households: 5_240,
        max_storeys: 2,
        facilities: FAC_SAT_ACADEMY,
        primary_exports: SAT_PRIMARY_GRAIN,
        processed_exports: SAT_PROCESSED_MARKET,
        primary_demand_tons: 620,
        processed_demand_tons: 380,
    },
    SettlementClusterNode {
        id: 2,
        code: "cluster.kaifeng.herb_valley",
        name_en: "Western Herb Valley Hamlet",
        name_zh: "西山药谷 · 采药村",
        tier: SettlementTier::ResourceHamlet,
        cluster: RegionalClusterId::CentralPlainsKaifeng,
        circuit_id: 0,
        world_region: Some(WorldRegionId::HerbValley),
        parent_id: Some(1),
        parent_corridor: Some(CorridorKind::VillageFeederTrail),
        atlas_km: [976, 604],
        population: 920,
        households: 198,
        max_storeys: 1,
        facilities: FAC_HAMLET,
        primary_exports: VIL_HERB_TIMBER,
        processed_exports: &[],
        primary_demand_tons: 95,
        processed_demand_tons: 140,
    },
    SettlementClusterNode {
        id: 3,
        code: "cluster.kaifeng.south_fishery",
        name_en: "South Bank Fishery Hamlet",
        name_zh: "南岸渔港 · 苇荡村",
        tier: SettlementTier::ResourceHamlet,
        cluster: RegionalClusterId::CentralPlainsKaifeng,
        circuit_id: 0,
        world_region: Some(WorldRegionId::SouthFishery),
        parent_id: Some(1),
        parent_corridor: Some(CorridorKind::RiverRoute),
        atlas_km: [990, 622],
        population: 1_140,
        households: 248,
        max_storeys: 1,
        facilities: FAC_HAMLET,
        primary_exports: VIL_FISH_GRAIN,
        processed_exports: &[],
        primary_demand_tons: 105,
        processed_demand_tons: 150,
    },
    SettlementClusterNode {
        id: 4,
        code: "cluster.kaifeng.bianhe_canal_lock",
        name_en: "Bianhe Grand Canal Lock Hamlet",
        name_zh: "汴河运河大闸 · 漕运水关",
        tier: SettlementTier::ResourceHamlet,
        cluster: RegionalClusterId::CentralPlainsKaifeng,
        circuit_id: 2,
        world_region: Some(WorldRegionId::BianheCanalLock),
        parent_id: Some(1),
        parent_corridor: Some(CorridorKind::GrandCanalWaterway),
        atlas_km: [995, 610],
        population: 1_360,
        households: 295,
        max_storeys: 1,
        facilities: FAC_HAMLET,
        primary_exports: VIL_GRAIN_CLAY,
        processed_exports: &[],
        primary_demand_tons: 120,
        processed_demand_tons: 165,
    },
    SettlementClusterNode {
        id: 5,
        code: "cluster.kaifeng.cangzhou_salt_granary",
        name_en: "Cangzhou Imperial Salt Granary Town",
        name_zh: "沧州御河盐仓 · 铁狮官署",
        tier: SettlementTier::SatelliteTown,
        cluster: RegionalClusterId::CentralPlainsKaifeng,
        circuit_id: 5,
        world_region: Some(WorldRegionId::CangzhouSaltGranary),
        parent_id: Some(0),
        parent_corridor: Some(CorridorKind::GrandCanalWaterway),
        atlas_km: [982, 560],
        population: 28_400,
        households: 6_040,
        max_storeys: 2,
        facilities: FAC_SAT_FULL,
        primary_exports: SAT_PRIMARY_CLAY,
        processed_exports: SAT_PROCESSED_SALT,
        primary_demand_tons: 650,
        processed_demand_tons: 410,
    },
    SettlementClusterNode {
        id: 6,
        code: "cluster.kaifeng.northern_frontier",
        name_en: "Northern Frontier Outpost",
        name_zh: "北境关隘 · 伏牛险寨",
        tier: SettlementTier::WaystationPost,
        cluster: RegionalClusterId::CentralPlainsKaifeng,
        circuit_id: 3,
        world_region: Some(WorldRegionId::NorthernFrontier),
        parent_id: Some(5),
        parent_corridor: Some(CorridorKind::ImperialAvenue),
        atlas_km: [978, 548],
        population: 1_180,
        households: 256,
        max_storeys: 1,
        facilities: FAC_WAYSTATION,
        primary_exports: VIL_ORE_TIMBER,
        processed_exports: &[],
        primary_demand_tons: 115,
        processed_demand_tons: 160,
    },
    SettlementClusterNode {
        id: 7,
        code: "cluster.kaifeng.bohai_salt_pan",
        name_en: "Bohai Brine Pan Hamlet",
        name_zh: "渤海长芦盐场村",
        tier: SettlementTier::ResourceHamlet,
        cluster: RegionalClusterId::CentralPlainsKaifeng,
        circuit_id: 5,
        world_region: None,
        parent_id: Some(5),
        parent_corridor: Some(CorridorKind::VillageFeederTrail),
        atlas_km: [993, 558],
        population: 1_060,
        households: 230,
        max_storeys: 1,
        facilities: FAC_HAMLET,
        primary_exports: VIL_FISH_CLAY,
        processed_exports: &[],
        primary_demand_tons: 100,
        processed_demand_tons: 145,
    },
    SettlementClusterNode {
        id: 8,
        code: "cluster.kaifeng.yuhe_grain_market",
        name_en: "Yuhe Barge Market Village",
        name_zh: "御河粮市村",
        tier: SettlementTier::MarketVillage,
        cluster: RegionalClusterId::CentralPlainsKaifeng,
        circuit_id: 5,
        world_region: None,
        parent_id: Some(5),
        parent_corridor: Some(CorridorKind::GrandCanalWaterway),
        atlas_km: [974, 568],
        population: 2_840,
        households: 615,
        max_storeys: 1,
        facilities: FAC_MARKET_VIL,
        primary_exports: VIL_GRAIN_SILK,
        processed_exports: &[],
        primary_demand_tons: 185,
        processed_demand_tons: 210,
    },
    SettlementClusterNode {
        id: 9,
        code: "cluster.kaifeng.taian_foothill_town",
        name_en: "Tai'an Eastern Peak County Town",
        name_zh: "泰安奉符县城",
        tier: SettlementTier::SatelliteTown,
        cluster: RegionalClusterId::CentralPlainsKaifeng,
        circuit_id: 0,
        world_region: None,
        parent_id: Some(0),
        parent_corridor: Some(CorridorKind::ImperialAvenue),
        atlas_km: [1008, 594],
        population: 21_200,
        households: 4_510,
        max_storeys: 2,
        facilities: FAC_SAT_FULL,
        primary_exports: SAT_PRIMARY_ORE,
        processed_exports: SAT_PROCESSED_CRAFT,
        primary_demand_tons: 540,
        processed_demand_tons: 350,
    },
    SettlementClusterNode {
        id: 10,
        code: "cluster.kaifeng.taishan_ascent",
        name_en: "Mount Tai Pilgrim Market Village",
        name_zh: "东岳泰山 · 天街市村",
        tier: SettlementTier::MarketVillage,
        cluster: RegionalClusterId::CentralPlainsKaifeng,
        circuit_id: 0,
        world_region: Some(WorldRegionId::TaishanAscent),
        parent_id: Some(9),
        parent_corridor: Some(CorridorKind::SatelliteRoad),
        atlas_km: [1016, 586],
        population: 2_620,
        households: 570,
        max_storeys: 1,
        facilities: FAC_MARKET_VIL,
        primary_exports: VIL_TEA_HERB,
        processed_exports: &[],
        primary_demand_tons: 170,
        processed_demand_tons: 195,
    },
    SettlementClusterNode {
        id: 11,
        code: "cluster.kaifeng.wenhe_wheat_hamlet",
        name_en: "Wenhe Alluvial Wheat Hamlet",
        name_zh: "汶河麦田村",
        tier: SettlementTier::ResourceHamlet,
        cluster: RegionalClusterId::CentralPlainsKaifeng,
        circuit_id: 0,
        world_region: None,
        parent_id: Some(9),
        parent_corridor: Some(CorridorKind::VillageFeederTrail),
        atlas_km: [1002, 605],
        population: 1_240,
        households: 268,
        max_storeys: 1,
        facilities: FAC_HAMLET,
        primary_exports: VIL_GRAIN_SILK,
        processed_exports: &[],
        primary_demand_tons: 110,
        processed_demand_tons: 145,
    },
    SettlementClusterNode {
        id: 12,
        code: "cluster.kaifeng.laiwu_iron_hamlet",
        name_en: "Laiwu Iron Smelter Hamlet",
        name_zh: "莱芜冶铁矿村",
        tier: SettlementTier::ResourceHamlet,
        cluster: RegionalClusterId::CentralPlainsKaifeng,
        circuit_id: 0,
        world_region: None,
        parent_id: Some(9),
        parent_corridor: Some(CorridorKind::VillageFeederTrail),
        atlas_km: [1019, 598],
        population: 1_320,
        households: 286,
        max_storeys: 1,
        facilities: FAC_HAMLET,
        primary_exports: VIL_CLAY_ORE,
        processed_exports: &[],
        primary_demand_tons: 115,
        processed_demand_tons: 155,
    },
    // =========================================================================
    // CLUSTER 1: JiangnanLinan (`江南临安都市圈`, Metropolis @ [1290, 980])
    // =========================================================================
    SettlementClusterNode {
        id: 13,
        code: "cluster.linan.linan_westlake",
        name_en: "Lin'an West Lake Metropolis",
        name_zh: "临安西湖 · 苏堤烟柳",
        tier: SettlementTier::Metropolis,
        cluster: RegionalClusterId::JiangnanLinan,
        circuit_id: 12,
        world_region: Some(WorldRegionId::LinanWestLake),
        parent_id: None,
        parent_corridor: None,
        atlas_km: [1290, 980],
        population: 192_000,
        households: 41_200,
        max_storeys: 3,
        facilities: FAC_METRO,
        primary_exports: &[],
        processed_exports: METROPOLIS_PROCESSED_JIANGNAN,
        primary_demand_tons: 2_480,
        processed_demand_tons: 1_050,
    },
    SettlementClusterNode {
        id: 14,
        code: "cluster.linan.suzhou_peach_terrace",
        name_en: "Suzhou Peach-Blossom Canal Town",
        name_zh: "姑苏桃花坞 · 醉仙楼坊",
        tier: SettlementTier::SatelliteTown,
        cluster: RegionalClusterId::JiangnanLinan,
        circuit_id: 12,
        world_region: Some(WorldRegionId::SuzhouPeachTerrace),
        parent_id: Some(13),
        parent_corridor: Some(CorridorKind::GrandCanalWaterway),
        atlas_km: [1298, 926],
        population: 34_800,
        households: 7_420,
        max_storeys: 2,
        facilities: FAC_SAT_ACADEMY,
        primary_exports: SAT_PRIMARY_SILK,
        processed_exports: SAT_PROCESSED_MARKET,
        primary_demand_tons: 680,
        processed_demand_tons: 420,
    },
    SettlementClusterNode {
        id: 15,
        code: "cluster.linan.taihu_fish_hamlet",
        name_en: "Taihu Silver-Fish Hamlet",
        name_zh: "太湖白鱼渔村",
        tier: SettlementTier::ResourceHamlet,
        cluster: RegionalClusterId::JiangnanLinan,
        circuit_id: 12,
        world_region: None,
        parent_id: Some(14),
        parent_corridor: Some(CorridorKind::RiverRoute),
        atlas_km: [1288, 922],
        population: 1_280,
        households: 276,
        max_storeys: 1,
        facilities: FAC_HAMLET,
        primary_exports: VIL_FISH_GRAIN,
        processed_exports: &[],
        primary_demand_tons: 110,
        processed_demand_tons: 150,
    },
    SettlementClusterNode {
        id: 16,
        code: "cluster.linan.wujiang_mulberry_village",
        name_en: "Wujiang Mulberry Market Village",
        name_zh: "吴江蚕桑市村",
        tier: SettlementTier::MarketVillage,
        cluster: RegionalClusterId::JiangnanLinan,
        circuit_id: 12,
        world_region: None,
        parent_id: Some(14),
        parent_corridor: Some(CorridorKind::GrandCanalWaterway),
        atlas_km: [1306, 934],
        population: 3_120,
        households: 678,
        max_storeys: 1,
        facilities: FAC_MARKET_VIL,
        primary_exports: VIL_GRAIN_SILK,
        processed_exports: &[],
        primary_demand_tons: 195,
        processed_demand_tons: 220,
    },
    SettlementClusterNode {
        id: 17,
        code: "cluster.linan.kunshan_paddy_hamlet",
        name_en: "Kunshan Paddy & Clay Hamlet",
        name_zh: "昆山稻田陶村",
        tier: SettlementTier::ResourceHamlet,
        cluster: RegionalClusterId::JiangnanLinan,
        circuit_id: 12,
        world_region: None,
        parent_id: Some(14),
        parent_corridor: Some(CorridorKind::VillageFeederTrail),
        atlas_km: [1308, 920],
        population: 1_190,
        households: 258,
        max_storeys: 1,
        facilities: FAC_HAMLET,
        primary_exports: VIL_GRAIN_CLAY,
        processed_exports: &[],
        primary_demand_tons: 105,
        processed_demand_tons: 140,
    },
    SettlementClusterNode {
        id: 18,
        code: "cluster.linan.yangzhou_canal",
        name_en: "Yangzhou Grand Canal Lock Town",
        name_zh: "扬州二十四桥 · 漕运盐坊",
        tier: SettlementTier::SatelliteTown,
        cluster: RegionalClusterId::JiangnanLinan,
        circuit_id: 10,
        world_region: Some(WorldRegionId::YangzhouCanal),
        parent_id: Some(13),
        parent_corridor: Some(CorridorKind::GrandCanalWaterway),
        atlas_km: [1260, 914],
        population: 33_200,
        households: 7_060,
        max_storeys: 2,
        facilities: FAC_SAT_FULL,
        primary_exports: SAT_PRIMARY_GRAIN,
        processed_exports: SAT_PROCESSED_SALT,
        primary_demand_tons: 660,
        processed_demand_tons: 410,
    },
    SettlementClusterNode {
        id: 19,
        code: "cluster.linan.luzhou_tea_post",
        name_en: "Luzhou Tea-Horse Imperial Post",
        name_zh: "庐州茶马驿城 · 徽商官道",
        tier: SettlementTier::WaystationPost,
        cluster: RegionalClusterId::JiangnanLinan,
        circuit_id: 11,
        world_region: Some(WorldRegionId::LuzhouTeaPost),
        parent_id: Some(18),
        parent_corridor: Some(CorridorKind::ImperialAvenue),
        atlas_km: [1248, 910],
        population: 1_260,
        households: 272,
        max_storeys: 1,
        facilities: FAC_WAYSTATION,
        primary_exports: VIL_TEA_TIMBER,
        processed_exports: &[],
        primary_demand_tons: 115,
        processed_demand_tons: 165,
    },
    SettlementClusterNode {
        id: 20,
        code: "cluster.linan.zhenzhou_lock_village",
        name_en: "Zhenzhou Pound-Lock Market Village",
        name_zh: "真州复闸市村",
        tier: SettlementTier::MarketVillage,
        cluster: RegionalClusterId::JiangnanLinan,
        circuit_id: 10,
        world_region: None,
        parent_id: Some(18),
        parent_corridor: Some(CorridorKind::GrandCanalWaterway),
        atlas_km: [1264, 924],
        population: 2_980,
        households: 645,
        max_storeys: 1,
        facilities: FAC_MARKET_VIL,
        primary_exports: VIL_FISH_GRAIN,
        processed_exports: &[],
        primary_demand_tons: 190,
        processed_demand_tons: 215,
    },
    SettlementClusterNode {
        id: 21,
        code: "cluster.linan.huai_brine_hamlet",
        name_en: "Huainan Brine & Ore Hamlet",
        name_zh: "淮南盐卤矿村",
        tier: SettlementTier::ResourceHamlet,
        cluster: RegionalClusterId::JiangnanLinan,
        circuit_id: 10,
        world_region: None,
        parent_id: Some(18),
        parent_corridor: Some(CorridorKind::VillageFeederTrail),
        atlas_km: [1270, 908],
        population: 1_080,
        households: 234,
        max_storeys: 1,
        facilities: FAC_HAMLET,
        primary_exports: VIL_CLAY_ORE,
        processed_exports: &[],
        primary_demand_tons: 100,
        processed_demand_tons: 145,
    },
    SettlementClusterNode {
        id: 22,
        code: "cluster.linan.jingdezhen_kiln",
        name_en: "Jingdezhen Imperial Kiln Town",
        name_zh: "景德镇御窑 · 青白瓷坊",
        tier: SettlementTier::SatelliteTown,
        cluster: RegionalClusterId::JiangnanLinan,
        circuit_id: 13,
        world_region: Some(WorldRegionId::JingdezhenKiln),
        parent_id: Some(13),
        parent_corridor: Some(CorridorKind::RiverRoute),
        atlas_km: [1222, 1008],
        population: 29_500,
        households: 6_280,
        max_storeys: 2,
        facilities: FAC_SAT_FULL,
        primary_exports: SAT_PRIMARY_CLAY,
        processed_exports: SAT_PROCESSED_CRAFT,
        primary_demand_tons: 610,
        processed_demand_tons: 390,
    },
    SettlementClusterNode {
        id: 23,
        code: "cluster.linan.gaoling_kaolin_hamlet",
        name_en: "Gaoling Kaolin Clay Hamlet",
        name_zh: "高岭瓷土矿村",
        tier: SettlementTier::ResourceHamlet,
        cluster: RegionalClusterId::JiangnanLinan,
        circuit_id: 13,
        world_region: None,
        parent_id: Some(22),
        parent_corridor: Some(CorridorKind::VillageFeederTrail),
        atlas_km: [1212, 1002],
        population: 1_220,
        households: 265,
        max_storeys: 1,
        facilities: FAC_HAMLET,
        primary_exports: VIL_CLAY_ORE,
        processed_exports: &[],
        primary_demand_tons: 110,
        processed_demand_tons: 155,
    },
    SettlementClusterNode {
        id: 24,
        code: "cluster.linan.fuliang_tea_village",
        name_en: "Fuliang River Tea Market Village",
        name_zh: "浮梁茶市村",
        tier: SettlementTier::MarketVillage,
        cluster: RegionalClusterId::JiangnanLinan,
        circuit_id: 13,
        world_region: None,
        parent_id: Some(22),
        parent_corridor: Some(CorridorKind::RiverRoute),
        atlas_km: [1226, 997],
        population: 2_760,
        households: 598,
        max_storeys: 1,
        facilities: FAC_MARKET_VIL,
        primary_exports: VIL_TEA_HERB,
        processed_exports: &[],
        primary_demand_tons: 175,
        processed_demand_tons: 205,
    },
    SettlementClusterNode {
        id: 25,
        code: "cluster.linan.changhe_pine_hamlet",
        name_en: "Changhe Kiln-Wood Hamlet",
        name_zh: "昌河松柴炭村",
        tier: SettlementTier::ResourceHamlet,
        cluster: RegionalClusterId::JiangnanLinan,
        circuit_id: 13,
        world_region: None,
        parent_id: Some(22),
        parent_corridor: Some(CorridorKind::VillageFeederTrail),
        atlas_km: [1218, 1019],
        population: 1_040,
        households: 226,
        max_storeys: 1,
        facilities: FAC_HAMLET,
        primary_exports: VIL_HERB_TIMBER,
        processed_exports: &[],
        primary_demand_tons: 100,
        processed_demand_tons: 140,
    },
    // =========================================================================
    // CLUSTER 2: MiddleYangtzeWuchang (`江汉武昌都市圈`, Metropolis @ [840, 990])
    // =========================================================================
    SettlementClusterNode {
        id: 26,
        code: "cluster.wuchang.wuchang_yellow_crane",
        name_en: "Wuchang Yellow-Crane Metropolis",
        name_zh: "武昌黄鹤楼 · 江汉诗渡",
        tier: SettlementTier::Metropolis,
        cluster: RegionalClusterId::MiddleYangtzeWuchang,
        circuit_id: 15,
        world_region: Some(WorldRegionId::WuchangYellowCrane),
        parent_id: None,
        parent_corridor: None,
        atlas_km: [840, 990],
        population: 154_000,
        households: 32_800,
        max_storeys: 3,
        facilities: FAC_METRO,
        primary_exports: &[],
        processed_exports: METROPOLIS_PROCESSED_YANGTZE,
        primary_demand_tons: 2_250,
        processed_demand_tons: 960,
    },
    SettlementClusterNode {
        id: 27,
        code: "cluster.wuchang.hengshan_yuelu",
        name_en: "Mount Heng · Yuelu Academy Town",
        name_zh: "南岳衡山 · 岳麓书院",
        tier: SettlementTier::SatelliteTown,
        cluster: RegionalClusterId::MiddleYangtzeWuchang,
        circuit_id: 16,
        world_region: Some(WorldRegionId::HengshanYuelu),
        parent_id: Some(26),
        parent_corridor: Some(CorridorKind::RiverRoute),
        atlas_km: [826, 1062],
        population: 22_800,
        households: 4_850,
        max_storeys: 2,
        facilities: FAC_SAT_ACADEMY,
        primary_exports: SAT_PRIMARY_GRAIN,
        processed_exports: SAT_PROCESSED_ACADEMY,
        primary_demand_tons: 560,
        processed_demand_tons: 360,
    },
    SettlementClusterNode {
        id: 28,
        code: "cluster.wuchang.xiangtan_rice_village",
        name_en: "Xiangtan Granary Market Village",
        name_zh: "湘潭米市村",
        tier: SettlementTier::MarketVillage,
        cluster: RegionalClusterId::MiddleYangtzeWuchang,
        circuit_id: 16,
        world_region: None,
        parent_id: Some(27),
        parent_corridor: Some(CorridorKind::RiverRoute),
        atlas_km: [834, 1070],
        population: 3_040,
        households: 660,
        max_storeys: 1,
        facilities: FAC_MARKET_VIL,
        primary_exports: VIL_GRAIN_SILK,
        processed_exports: &[],
        primary_demand_tons: 190,
        processed_demand_tons: 210,
    },
    SettlementClusterNode {
        id: 29,
        code: "cluster.wuchang.dongting_fishery",
        name_en: "Dongting Lake Fishery Hamlet",
        name_zh: "洞庭芦苇渔村",
        tier: SettlementTier::ResourceHamlet,
        cluster: RegionalClusterId::MiddleYangtzeWuchang,
        circuit_id: 16,
        world_region: None,
        parent_id: Some(27),
        parent_corridor: Some(CorridorKind::RiverRoute),
        atlas_km: [818, 1054],
        population: 1_260,
        households: 274,
        max_storeys: 1,
        facilities: FAC_HAMLET,
        primary_exports: VIL_FISH_CLAY,
        processed_exports: &[],
        primary_demand_tons: 110,
        processed_demand_tons: 150,
    },
    SettlementClusterNode {
        id: 30,
        code: "cluster.wuchang.nanyue_herb_hamlet",
        name_en: "Nanyue Mountain Herb Hamlet",
        name_zh: "南岳灵芝药村",
        tier: SettlementTier::ResourceHamlet,
        cluster: RegionalClusterId::MiddleYangtzeWuchang,
        circuit_id: 16,
        world_region: None,
        parent_id: Some(27),
        parent_corridor: Some(CorridorKind::VillageFeederTrail),
        atlas_km: [822, 1072],
        population: 980,
        households: 212,
        max_storeys: 1,
        facilities: FAC_HAMLET,
        primary_exports: VIL_HERB_TIMBER,
        processed_exports: &[],
        primary_demand_tons: 95,
        processed_demand_tons: 135,
    },
    SettlementClusterNode {
        id: 31,
        code: "cluster.wuchang.lushan_white_deer",
        name_en: "Lushan White-Deer Academy Town",
        name_zh: "庐山白鹿洞 · 书院溪桥",
        tier: SettlementTier::SatelliteTown,
        cluster: RegionalClusterId::MiddleYangtzeWuchang,
        circuit_id: 14,
        world_region: Some(WorldRegionId::LushanWhiteDeer),
        parent_id: Some(26),
        parent_corridor: Some(CorridorKind::RiverRoute),
        atlas_km: [904, 1016],
        population: 21_400,
        households: 4_550,
        max_storeys: 2,
        facilities: FAC_SAT_ACADEMY,
        primary_exports: SAT_PRIMARY_CLAY,
        processed_exports: SAT_PROCESSED_ACADEMY,
        primary_demand_tons: 540,
        processed_demand_tons: 350,
    },
    SettlementClusterNode {
        id: 32,
        code: "cluster.wuchang.poyang_fisher_hamlet",
        name_en: "Poyang Marsh Fishery Hamlet",
        name_zh: "鄱阳湖渔村",
        tier: SettlementTier::ResourceHamlet,
        cluster: RegionalClusterId::MiddleYangtzeWuchang,
        circuit_id: 14,
        world_region: None,
        parent_id: Some(31),
        parent_corridor: Some(CorridorKind::RiverRoute),
        atlas_km: [914, 1022],
        population: 1_180,
        households: 256,
        max_storeys: 1,
        facilities: FAC_HAMLET,
        primary_exports: VIL_FISH_GRAIN,
        processed_exports: &[],
        primary_demand_tons: 105,
        processed_demand_tons: 145,
    },
    SettlementClusterNode {
        id: 33,
        code: "cluster.wuchang.wulao_tea_village",
        name_en: "Wulao Cloud-Mist Tea Village",
        name_zh: "五老峰云雾茶村",
        tier: SettlementTier::MarketVillage,
        cluster: RegionalClusterId::MiddleYangtzeWuchang,
        circuit_id: 14,
        world_region: None,
        parent_id: Some(31),
        parent_corridor: Some(CorridorKind::VillageFeederTrail),
        atlas_km: [898, 1006],
        population: 2_480,
        households: 538,
        max_storeys: 1,
        facilities: FAC_MARKET_VIL,
        primary_exports: VIL_TEA_HERB,
        processed_exports: &[],
        primary_demand_tons: 165,
        processed_demand_tons: 195,
    },
    SettlementClusterNode {
        id: 34,
        code: "cluster.wuchang.jiujiang_ferry_post",
        name_en: "Jiujiang Yangtze Ferry Post",
        name_zh: "九江浔阳驿渡",
        tier: SettlementTier::WaystationPost,
        cluster: RegionalClusterId::MiddleYangtzeWuchang,
        circuit_id: 14,
        world_region: None,
        parent_id: Some(31),
        parent_corridor: Some(CorridorKind::RiverRoute),
        atlas_km: [900, 1026],
        population: 1_060,
        households: 230,
        max_storeys: 1,
        facilities: FAC_WAYSTATION,
        primary_exports: VIL_GRAIN_CLAY,
        processed_exports: &[],
        primary_demand_tons: 105,
        processed_demand_tons: 150,
    },
    SettlementClusterNode {
        id: 35,
        code: "cluster.wuchang.xiangyang_river_town",
        name_en: "Xiangyang Han-River Garrison Town",
        name_zh: "襄阳汉水重镇",
        tier: SettlementTier::SatelliteTown,
        cluster: RegionalClusterId::MiddleYangtzeWuchang,
        circuit_id: 4,
        world_region: None,
        parent_id: Some(26),
        parent_corridor: Some(CorridorKind::RiverRoute),
        atlas_km: [788, 944],
        population: 26_200,
        households: 5_570,
        max_storeys: 2,
        facilities: FAC_SAT_FULL,
        primary_exports: SAT_PRIMARY_ORE,
        processed_exports: SAT_PROCESSED_MARKET,
        primary_demand_tons: 610,
        processed_demand_tons: 385,
    },
    SettlementClusterNode {
        id: 36,
        code: "cluster.wuchang.wudang_peak",
        name_en: "Mount Wudang Pilgrim Village",
        name_zh: "武当山 · 紫霄市村",
        tier: SettlementTier::MarketVillage,
        cluster: RegionalClusterId::MiddleYangtzeWuchang,
        circuit_id: 4,
        world_region: Some(WorldRegionId::WudangPeak),
        parent_id: Some(35),
        parent_corridor: Some(CorridorKind::SatelliteRoad),
        atlas_km: [778, 938],
        population: 2_340,
        households: 508,
        max_storeys: 1,
        facilities: FAC_MARKET_VIL,
        primary_exports: VIL_TEA_HERB,
        processed_exports: &[],
        primary_demand_tons: 160,
        processed_demand_tons: 190,
    },
    SettlementClusterNode {
        id: 37,
        code: "cluster.wuchang.hanshui_grain_hamlet",
        name_en: "Hanshui Grain & Silk Hamlet",
        name_zh: "汉水农桑村",
        tier: SettlementTier::ResourceHamlet,
        cluster: RegionalClusterId::MiddleYangtzeWuchang,
        circuit_id: 4,
        world_region: None,
        parent_id: Some(35),
        parent_corridor: Some(CorridorKind::RiverRoute),
        atlas_km: [796, 952],
        population: 1_240,
        households: 268,
        max_storeys: 1,
        facilities: FAC_HAMLET,
        primary_exports: VIL_GRAIN_SILK,
        processed_exports: &[],
        primary_demand_tons: 110,
        processed_demand_tons: 145,
    },
    SettlementClusterNode {
        id: 38,
        code: "cluster.wuchang.daye_copper_hamlet",
        name_en: "Daye Copper & Iron Ore Hamlet",
        name_zh: "大冶铜铁矿村",
        tier: SettlementTier::ResourceHamlet,
        cluster: RegionalClusterId::MiddleYangtzeWuchang,
        circuit_id: 15,
        world_region: None,
        parent_id: Some(35),
        parent_corridor: Some(CorridorKind::VillageFeederTrail),
        atlas_km: [784, 955],
        population: 1_360,
        households: 295,
        max_storeys: 1,
        facilities: FAC_HAMLET,
        primary_exports: VIL_CLAY_ORE,
        processed_exports: &[],
        primary_demand_tons: 115,
        processed_demand_tons: 160,
    },
    // =========================================================================
    // CLUSTER 3: ShuHanChengdu (`巴蜀成都都市圈`, Metropolis @ [380, 960])
    // =========================================================================
    SettlementClusterNode {
        id: 39,
        code: "cluster.chengdu.chengdu_brocade",
        name_en: "Chengdu Brocade & Jiaozi Metropolis",
        name_zh: "成都锦官 · 望江竹市",
        tier: SettlementTier::Metropolis,
        cluster: RegionalClusterId::ShuHanChengdu,
        circuit_id: 18,
        world_region: Some(WorldRegionId::ChengduBrocade),
        parent_id: None,
        parent_corridor: None,
        atlas_km: [380, 960],
        population: 176_000,
        households: 37_400,
        max_storeys: 3,
        facilities: FAC_METRO,
        primary_exports: &[],
        processed_exports: METROPOLIS_PROCESSED_SHUHAN,
        primary_demand_tons: 2_380,
        processed_demand_tons: 1_020,
    },
    SettlementClusterNode {
        id: 40,
        code: "cluster.chengdu.zizhou_salt_town",
        name_en: "Zizhou Brine-Commerce Town",
        name_zh: "梓州盐商县城",
        tier: SettlementTier::SatelliteTown,
        cluster: RegionalClusterId::ShuHanChengdu,
        circuit_id: 19,
        world_region: None,
        parent_id: Some(39),
        parent_corridor: Some(CorridorKind::RiverRoute),
        atlas_km: [424, 1012],
        population: 25_600,
        households: 5_440,
        max_storeys: 2,
        facilities: FAC_SAT_FULL,
        primary_exports: SAT_PRIMARY_CLAY,
        processed_exports: SAT_PROCESSED_SALT,
        primary_demand_tons: 610,
        processed_demand_tons: 380,
    },
    SettlementClusterNode {
        id: 41,
        code: "cluster.chengdu.zigong_salt_well",
        name_en: "Zigong Zhuotong Salt-Well Hamlet",
        name_zh: "自贡卓筒盐井 · 蜀南竹涧",
        tier: SettlementTier::ResourceHamlet,
        cluster: RegionalClusterId::ShuHanChengdu,
        circuit_id: 19,
        world_region: Some(WorldRegionId::ZigongSaltWell),
        parent_id: Some(40),
        parent_corridor: Some(CorridorKind::SatelliteRoad),
        atlas_km: [432, 1020],
        population: 1_480,
        households: 320,
        max_storeys: 1,
        facilities: FAC_HAMLET,
        primary_exports: VIL_CLAY_ORE,
        processed_exports: &[],
        primary_demand_tons: 125,
        processed_demand_tons: 170,
    },
    SettlementClusterNode {
        id: 42,
        code: "cluster.chengdu.tuojiang_cane_village",
        name_en: "Tuojiang Silk & Grain Village",
        name_zh: "沱江农桑市村",
        tier: SettlementTier::MarketVillage,
        cluster: RegionalClusterId::ShuHanChengdu,
        circuit_id: 19,
        world_region: None,
        parent_id: Some(40),
        parent_corridor: Some(CorridorKind::RiverRoute),
        atlas_km: [416, 1004],
        population: 2_860,
        households: 620,
        max_storeys: 1,
        facilities: FAC_MARKET_VIL,
        primary_exports: VIL_GRAIN_SILK,
        processed_exports: &[],
        primary_demand_tons: 185,
        processed_demand_tons: 210,
    },
    SettlementClusterNode {
        id: 43,
        code: "cluster.chengdu.baidi_three_gorges",
        name_en: "Baidi Citadel Three-Gorges Post",
        name_zh: "白帝孤城 · 瞿塘夔门",
        tier: SettlementTier::WaystationPost,
        cluster: RegionalClusterId::ShuHanChengdu,
        circuit_id: 21,
        world_region: Some(WorldRegionId::BaidiThreeGorges),
        parent_id: Some(40),
        parent_corridor: Some(CorridorKind::RiverRoute),
        atlas_km: [436, 1008],
        population: 1_240,
        households: 268,
        max_storeys: 1,
        facilities: FAC_WAYSTATION,
        primary_exports: VIL_FISH_CLAY,
        processed_exports: &[],
        primary_demand_tons: 115,
        processed_demand_tons: 160,
    },
    SettlementClusterNode {
        id: 44,
        code: "cluster.chengdu.mianzhou_pass_town",
        name_en: "Mianzhou Shu-Road Town",
        name_zh: "绵州蜀道重镇",
        tier: SettlementTier::SatelliteTown,
        cluster: RegionalClusterId::ShuHanChengdu,
        circuit_id: 20,
        world_region: None,
        parent_id: Some(39),
        parent_corridor: Some(CorridorKind::ImperialAvenue),
        atlas_km: [410, 896],
        population: 21_800,
        households: 4_640,
        max_storeys: 2,
        facilities: FAC_SAT_FULL,
        primary_exports: SAT_PRIMARY_SILK,
        processed_exports: SAT_PROCESSED_MARKET,
        primary_demand_tons: 550,
        processed_demand_tons: 350,
    },
    SettlementClusterNode {
        id: 45,
        code: "cluster.chengdu.jianmen_pass",
        name_en: "Jianmen Pass Garrison Post",
        name_zh: "剑门雄关 · 蜀道天梯",
        tier: SettlementTier::WaystationPost,
        cluster: RegionalClusterId::ShuHanChengdu,
        circuit_id: 20,
        world_region: Some(WorldRegionId::JianmenPass),
        parent_id: Some(44),
        parent_corridor: Some(CorridorKind::ImperialAvenue),
        atlas_km: [416, 886],
        population: 1_320,
        households: 286,
        max_storeys: 1,
        facilities: FAC_WAYSTATION,
        primary_exports: VIL_ORE_TIMBER,
        processed_exports: &[],
        primary_demand_tons: 120,
        processed_demand_tons: 170,
    },
    SettlementClusterNode {
        id: 46,
        code: "cluster.chengdu.fushui_silk_village",
        name_en: "Fushui Mulberry Market Village",
        name_zh: "涪水蚕市村",
        tier: SettlementTier::MarketVillage,
        cluster: RegionalClusterId::ShuHanChengdu,
        circuit_id: 20,
        world_region: None,
        parent_id: Some(44),
        parent_corridor: Some(CorridorKind::RiverRoute),
        atlas_km: [400, 902],
        population: 2_640,
        households: 572,
        max_storeys: 1,
        facilities: FAC_MARKET_VIL,
        primary_exports: VIL_GRAIN_SILK,
        processed_exports: &[],
        primary_demand_tons: 175,
        processed_demand_tons: 200,
    },
    SettlementClusterNode {
        id: 47,
        code: "cluster.chengdu.zitong_cypress_hamlet",
        name_en: "Zitong Cypress & Herb Hamlet",
        name_zh: "梓潼柏木药村",
        tier: SettlementTier::ResourceHamlet,
        cluster: RegionalClusterId::ShuHanChengdu,
        circuit_id: 20,
        world_region: None,
        parent_id: Some(44),
        parent_corridor: Some(CorridorKind::VillageFeederTrail),
        atlas_km: [420, 898],
        population: 980,
        households: 212,
        max_storeys: 1,
        facilities: FAC_HAMLET,
        primary_exports: VIL_HERB_TIMBER,
        processed_exports: &[],
        primary_demand_tons: 95,
        processed_demand_tons: 135,
    },
    SettlementClusterNode {
        id: 48,
        code: "cluster.chengdu.jiazhou_river_town",
        name_en: "Jiazhou Min-River Tea Town",
        name_zh: "嘉州岷江茶镇",
        tier: SettlementTier::SatelliteTown,
        cluster: RegionalClusterId::ShuHanChengdu,
        circuit_id: 18,
        world_region: None,
        parent_id: Some(39),
        parent_corridor: Some(CorridorKind::RiverRoute),
        atlas_km: [354, 1024],
        population: 24_200,
        households: 5_150,
        max_storeys: 2,
        facilities: FAC_SAT_ACADEMY,
        primary_exports: SAT_PRIMARY_GRAIN,
        processed_exports: SAT_PROCESSED_CRAFT,
        primary_demand_tons: 590,
        processed_demand_tons: 375,
    },
    SettlementClusterNode {
        id: 49,
        code: "cluster.chengdu.emei_cloud_summit",
        name_en: "Mount Emei Tea & Pilgrim Village",
        name_zh: "峨眉金顶 · 云麓茶村",
        tier: SettlementTier::MarketVillage,
        cluster: RegionalClusterId::ShuHanChengdu,
        circuit_id: 18,
        world_region: Some(WorldRegionId::EmeiCloudSummit),
        parent_id: Some(48),
        parent_corridor: Some(CorridorKind::SatelliteRoad),
        atlas_km: [344, 1030],
        population: 2_580,
        households: 560,
        max_storeys: 1,
        facilities: FAC_MARKET_VIL,
        primary_exports: VIL_TEA_HERB,
        processed_exports: &[],
        primary_demand_tons: 170,
        processed_demand_tons: 195,
    },
    SettlementClusterNode {
        id: 50,
        code: "cluster.chengdu.minjiang_fishery",
        name_en: "Minjiang Weir Fishery Hamlet",
        name_zh: "岷江鱼堰村",
        tier: SettlementTier::ResourceHamlet,
        cluster: RegionalClusterId::ShuHanChengdu,
        circuit_id: 18,
        world_region: None,
        parent_id: Some(48),
        parent_corridor: Some(CorridorKind::RiverRoute),
        atlas_km: [362, 1032],
        population: 1_160,
        households: 252,
        max_storeys: 1,
        facilities: FAC_HAMLET,
        primary_exports: VIL_FISH_GRAIN,
        processed_exports: &[],
        primary_demand_tons: 105,
        processed_demand_tons: 145,
    },
    SettlementClusterNode {
        id: 51,
        code: "cluster.chengdu.qingyi_bamboo_hamlet",
        name_en: "Qingyi Bamboo & Clay Hamlet",
        name_zh: "青衣竹炭陶村",
        tier: SettlementTier::ResourceHamlet,
        cluster: RegionalClusterId::ShuHanChengdu,
        circuit_id: 18,
        world_region: None,
        parent_id: Some(48),
        parent_corridor: Some(CorridorKind::VillageFeederTrail),
        atlas_km: [348, 1014],
        population: 1_040,
        households: 226,
        max_storeys: 1,
        facilities: FAC_HAMLET,
        primary_exports: VIL_TEA_TIMBER,
        processed_exports: &[],
        primary_demand_tons: 100,
        processed_demand_tons: 140,
    },
    // =========================================================================
    // CLUSTER 4: MaritimeQuanzhou (`刺桐泉州海丝群`, Metropolis @ [1230, 1270])
    // =========================================================================
    SettlementClusterNode {
        id: 52,
        code: "cluster.quanzhou.quanzhou_port",
        name_en: "Quanzhou Zaytun Maritime Metropolis",
        name_zh: "泉州刺桐港 · 市舶司",
        tier: SettlementTier::Metropolis,
        cluster: RegionalClusterId::MaritimeQuanzhou,
        circuit_id: 17,
        world_region: Some(WorldRegionId::QuanzhouPort),
        parent_id: None,
        parent_corridor: None,
        atlas_km: [1230, 1270],
        population: 162_000,
        households: 34_400,
        max_storeys: 3,
        facilities: FAC_METRO,
        primary_exports: &[],
        processed_exports: METROPOLIS_PROCESSED_MARITIME,
        primary_demand_tons: 2_320,
        processed_demand_tons: 980,
    },
    SettlementClusterNode {
        id: 53,
        code: "cluster.quanzhou.fuzhou_shipyard_town",
        name_en: "Fuzhou Fuchuan Shipyard Town",
        name_zh: "福州福船港镇",
        tier: SettlementTier::SatelliteTown,
        cluster: RegionalClusterId::MaritimeQuanzhou,
        circuit_id: 17,
        world_region: None,
        parent_id: Some(52),
        parent_corridor: Some(CorridorKind::RiverRoute),
        atlas_km: [1268, 1212],
        population: 31_200,
        households: 6_640,
        max_storeys: 2,
        facilities: FAC_SAT_FULL,
        primary_exports: SAT_PRIMARY_GRAIN,
        processed_exports: SAT_PROCESSED_MARKET,
        primary_demand_tons: 640,
        processed_demand_tons: 400,
    },
    SettlementClusterNode {
        id: 54,
        code: "cluster.quanzhou.minjiang_timber_hamlet",
        name_en: "Minjiang Ship-Timber Hamlet",
        name_zh: "闽江樟木伐林村",
        tier: SettlementTier::ResourceHamlet,
        cluster: RegionalClusterId::MaritimeQuanzhou,
        circuit_id: 17,
        world_region: None,
        parent_id: Some(53),
        parent_corridor: Some(CorridorKind::RiverRoute),
        atlas_km: [1260, 1204],
        population: 1_120,
        households: 242,
        max_storeys: 1,
        facilities: FAC_HAMLET,
        primary_exports: VIL_HERB_TIMBER,
        processed_exports: &[],
        primary_demand_tons: 105,
        processed_demand_tons: 145,
    },
    SettlementClusterNode {
        id: 55,
        code: "cluster.quanzhou.lianjiang_fish_village",
        name_en: "Lianjiang Coastal Fishery Village",
        name_zh: "连江海渔市村",
        tier: SettlementTier::MarketVillage,
        cluster: RegionalClusterId::MaritimeQuanzhou,
        circuit_id: 17,
        world_region: None,
        parent_id: Some(53),
        parent_corridor: Some(CorridorKind::RiverRoute),
        atlas_km: [1278, 1216],
        population: 2_920,
        households: 632,
        max_storeys: 1,
        facilities: FAC_MARKET_VIL,
        primary_exports: VIL_FISH_GRAIN,
        processed_exports: &[],
        primary_demand_tons: 185,
        processed_demand_tons: 215,
    },
    SettlementClusterNode {
        id: 56,
        code: "cluster.quanzhou.jianzhou_tea_hamlet",
        name_en: "Jianzhou Tribute Tea Hamlet",
        name_zh: "建州北苑贡茶村",
        tier: SettlementTier::ResourceHamlet,
        cluster: RegionalClusterId::MaritimeQuanzhou,
        circuit_id: 17,
        world_region: None,
        parent_id: Some(53),
        parent_corridor: Some(CorridorKind::VillageFeederTrail),
        atlas_km: [1262, 1222],
        population: 1_240,
        households: 268,
        max_storeys: 1,
        facilities: FAC_HAMLET,
        primary_exports: VIL_TEA_HERB,
        processed_exports: &[],
        primary_demand_tons: 110,
        processed_demand_tons: 150,
    },
    SettlementClusterNode {
        id: 57,
        code: "cluster.quanzhou.dehua_porcelain_town",
        name_en: "Dehua White-Porcelain Kiln Town",
        name_zh: "德化白瓷窑镇",
        tier: SettlementTier::SatelliteTown,
        cluster: RegionalClusterId::MaritimeQuanzhou,
        circuit_id: 17,
        world_region: None,
        parent_id: Some(52),
        parent_corridor: Some(CorridorKind::SatelliteRoad),
        atlas_km: [1178, 1236],
        population: 22_400,
        households: 4_760,
        max_storeys: 2,
        facilities: FAC_SAT_FULL,
        primary_exports: SAT_PRIMARY_CLAY,
        processed_exports: SAT_PROCESSED_CRAFT,
        primary_demand_tons: 560,
        processed_demand_tons: 360,
    },
    SettlementClusterNode {
        id: 58,
        code: "cluster.quanzhou.qudougong_kiln_hamlet",
        name_en: "Qudougong Dragon-Kiln Clay Hamlet",
        name_zh: "屈斗宫瓷土村",
        tier: SettlementTier::ResourceHamlet,
        cluster: RegionalClusterId::MaritimeQuanzhou,
        circuit_id: 17,
        world_region: None,
        parent_id: Some(57),
        parent_corridor: Some(CorridorKind::VillageFeederTrail),
        atlas_km: [1170, 1228],
        population: 1_160,
        households: 252,
        max_storeys: 1,
        facilities: FAC_HAMLET,
        primary_exports: VIL_CLAY_ORE,
        processed_exports: &[],
        primary_demand_tons: 105,
        processed_demand_tons: 150,
    },
    SettlementClusterNode {
        id: 59,
        code: "cluster.quanzhou.anxi_tea_village",
        name_en: "Anxi Mountain Tea Market Village",
        name_zh: "安溪茗茶市村",
        tier: SettlementTier::MarketVillage,
        cluster: RegionalClusterId::MaritimeQuanzhou,
        circuit_id: 17,
        world_region: None,
        parent_id: Some(57),
        parent_corridor: Some(CorridorKind::SatelliteRoad),
        atlas_km: [1184, 1246],
        population: 2_680,
        households: 582,
        max_storeys: 1,
        facilities: FAC_MARKET_VIL,
        primary_exports: VIL_TEA_HERB,
        processed_exports: &[],
        primary_demand_tons: 175,
        processed_demand_tons: 200,
    },
    SettlementClusterNode {
        id: 60,
        code: "cluster.quanzhou.yongchun_iron_hamlet",
        name_en: "Yongchun Iron-Ore Hamlet",
        name_zh: "永春冶铁矿村",
        tier: SettlementTier::ResourceHamlet,
        cluster: RegionalClusterId::MaritimeQuanzhou,
        circuit_id: 17,
        world_region: None,
        parent_id: Some(57),
        parent_corridor: Some(CorridorKind::VillageFeederTrail),
        atlas_km: [1168, 1242],
        population: 1_080,
        households: 234,
        max_storeys: 1,
        facilities: FAC_HAMLET,
        primary_exports: VIL_ORE_TIMBER,
        processed_exports: &[],
        primary_demand_tons: 100,
        processed_demand_tons: 145,
    },
    SettlementClusterNode {
        id: 61,
        code: "cluster.quanzhou.zhangzhou_bay_town",
        name_en: "Zhangzhou Moon-Harbor Town",
        name_zh: "漳州月港市镇",
        tier: SettlementTier::SatelliteTown,
        cluster: RegionalClusterId::MaritimeQuanzhou,
        circuit_id: 17,
        world_region: None,
        parent_id: Some(52),
        parent_corridor: Some(CorridorKind::RiverRoute),
        atlas_km: [1186, 1320],
        population: 25_400,
        households: 5_400,
        max_storeys: 2,
        facilities: FAC_SAT_FULL,
        primary_exports: SAT_PRIMARY_SILK,
        processed_exports: SAT_PROCESSED_SALT,
        primary_demand_tons: 600,
        processed_demand_tons: 380,
    },
    SettlementClusterNode {
        id: 62,
        code: "cluster.quanzhou.jiulong_rice_village",
        name_en: "Jiulong Estuary Rice Village",
        name_zh: "九龙江稻丝村",
        tier: SettlementTier::MarketVillage,
        cluster: RegionalClusterId::MaritimeQuanzhou,
        circuit_id: 17,
        world_region: None,
        parent_id: Some(61),
        parent_corridor: Some(CorridorKind::RiverRoute),
        atlas_km: [1178, 1312],
        population: 2_840,
        households: 615,
        max_storeys: 1,
        facilities: FAC_MARKET_VIL,
        primary_exports: VIL_GRAIN_SILK,
        processed_exports: &[],
        primary_demand_tons: 185,
        processed_demand_tons: 210,
    },
    SettlementClusterNode {
        id: 63,
        code: "cluster.quanzhou.haicheng_salt_fishery",
        name_en: "Haicheng Sea-Salt Fishery Hamlet",
        name_zh: "海澄盐渔村",
        tier: SettlementTier::ResourceHamlet,
        cluster: RegionalClusterId::MaritimeQuanzhou,
        circuit_id: 17,
        world_region: None,
        parent_id: Some(61),
        parent_corridor: Some(CorridorKind::RiverRoute),
        atlas_km: [1196, 1326],
        population: 1_220,
        households: 265,
        max_storeys: 1,
        facilities: FAC_HAMLET,
        primary_exports: VIL_FISH_CLAY,
        processed_exports: &[],
        primary_demand_tons: 110,
        processed_demand_tons: 150,
    },
    SettlementClusterNode {
        id: 64,
        code: "cluster.quanzhou.tongan_relay_post",
        name_en: "Tong'an Coastal Courier Post",
        name_zh: "同安海道官驿",
        tier: SettlementTier::WaystationPost,
        cluster: RegionalClusterId::MaritimeQuanzhou,
        circuit_id: 17,
        world_region: None,
        parent_id: Some(61),
        parent_corridor: Some(CorridorKind::ImperialAvenue),
        atlas_km: [1190, 1308],
        population: 980,
        households: 212,
        max_storeys: 1,
        facilities: FAC_WAYSTATION,
        primary_exports: VIL_TEA_TIMBER,
        processed_exports: &[],
        primary_demand_tons: 100,
        processed_demand_tons: 145,
    },
    // =========================================================================
    // CLUSTER 5: SilkRoadFrontier (`西京丝路边关群`, Metropolis @ [640, 560])
    // =========================================================================
    SettlementClusterNode {
        id: 65,
        code: "cluster.silkroad.luoyang_longmen",
        name_en: "Luoyang Western Capital Metropolis",
        name_zh: "西京洛阳 · 龙门伊水",
        tier: SettlementTier::Metropolis,
        cluster: RegionalClusterId::SilkRoadFrontier,
        circuit_id: 3,
        world_region: Some(WorldRegionId::LuoyangLongmen),
        parent_id: None,
        parent_corridor: None,
        atlas_km: [640, 560],
        population: 168_000,
        households: 35_700,
        max_storeys: 3,
        facilities: FAC_METRO,
        primary_exports: &[],
        processed_exports: METROPOLIS_PROCESSED_SILKROAD,
        primary_demand_tons: 2_340,
        processed_demand_tons: 990,
    },
    SettlementClusterNode {
        id: 66,
        code: "cluster.silkroad.dengfeng_gorge_town",
        name_en: "Dengfeng Central-Peak County Town",
        name_zh: "登封中岳县城",
        tier: SettlementTier::SatelliteTown,
        cluster: RegionalClusterId::SilkRoadFrontier,
        circuit_id: 3,
        world_region: None,
        parent_id: Some(65),
        parent_corridor: Some(CorridorKind::ImperialAvenue),
        atlas_km: [682, 588],
        population: 22_600,
        households: 4_810,
        max_storeys: 2,
        facilities: FAC_SAT_ACADEMY,
        primary_exports: SAT_PRIMARY_CLAY,
        processed_exports: SAT_PROCESSED_ACADEMY,
        primary_demand_tons: 560,
        processed_demand_tons: 360,
    },
    SettlementClusterNode {
        id: 67,
        code: "cluster.silkroad.songshan_shaolin",
        name_en: "Mount Song Shaolin Market Village",
        name_zh: "嵩山少林 · 禅林市村",
        tier: SettlementTier::MarketVillage,
        cluster: RegionalClusterId::SilkRoadFrontier,
        circuit_id: 3,
        world_region: Some(WorldRegionId::SongshanShaolin),
        parent_id: Some(66),
        parent_corridor: Some(CorridorKind::SatelliteRoad),
        atlas_km: [690, 580],
        population: 2_720,
        households: 590,
        max_storeys: 1,
        facilities: FAC_MARKET_VIL,
        primary_exports: VIL_TEA_HERB,
        processed_exports: &[],
        primary_demand_tons: 175,
        processed_demand_tons: 200,
    },
    SettlementClusterNode {
        id: 68,
        code: "cluster.silkroad.yishui_grain_hamlet",
        name_en: "Yishui Terrace Wheat Hamlet",
        name_zh: "伊水麦田桑村",
        tier: SettlementTier::ResourceHamlet,
        cluster: RegionalClusterId::SilkRoadFrontier,
        circuit_id: 3,
        world_region: None,
        parent_id: Some(66),
        parent_corridor: Some(CorridorKind::RiverRoute),
        atlas_km: [674, 596],
        population: 1_240,
        households: 268,
        max_storeys: 1,
        facilities: FAC_HAMLET,
        primary_exports: VIL_GRAIN_SILK,
        processed_exports: &[],
        primary_demand_tons: 110,
        processed_demand_tons: 145,
    },
    SettlementClusterNode {
        id: 69,
        code: "cluster.silkroad.ruzhou_celadon_hamlet",
        name_en: "Ruzhou Celadon Clay Hamlet",
        name_zh: "汝州青瓷土村",
        tier: SettlementTier::ResourceHamlet,
        cluster: RegionalClusterId::SilkRoadFrontier,
        circuit_id: 3,
        world_region: None,
        parent_id: Some(66),
        parent_corridor: Some(CorridorKind::VillageFeederTrail),
        atlas_km: [688, 598],
        population: 1_180,
        households: 256,
        max_storeys: 1,
        facilities: FAC_HAMLET,
        primary_exports: VIL_CLAY_ORE,
        processed_exports: &[],
        primary_demand_tons: 105,
        processed_demand_tons: 150,
    },
    SettlementClusterNode {
        id: 70,
        code: "cluster.silkroad.dunhuang_mogao",
        name_en: "Dunhuang Mogao Oasis Town",
        name_zh: "河西敦煌 · 鸣沙石窟",
        tier: SettlementTier::SatelliteTown,
        cluster: RegionalClusterId::SilkRoadFrontier,
        circuit_id: 9,
        world_region: Some(WorldRegionId::DunhuangMogao),
        parent_id: Some(65),
        parent_corridor: Some(CorridorKind::ImperialAvenue),
        atlas_km: [566, 542],
        population: 19_800,
        households: 4_210,
        max_storeys: 2,
        facilities: FAC_SAT_FULL,
        primary_exports: SAT_PRIMARY_SILK,
        processed_exports: SAT_PROCESSED_MARKET,
        primary_demand_tons: 520,
        processed_demand_tons: 345,
    },
    SettlementClusterNode {
        id: 71,
        code: "cluster.silkroad.qilian_wilds",
        name_en: "Qilian Snow-Peak Oasis Hamlet",
        name_zh: "祁连大漠 · 月牙牧村",
        tier: SettlementTier::ResourceHamlet,
        cluster: RegionalClusterId::SilkRoadFrontier,
        circuit_id: 9,
        world_region: Some(WorldRegionId::QilianWilds),
        parent_id: Some(70),
        parent_corridor: Some(CorridorKind::VillageFeederTrail),
        atlas_km: [556, 536],
        population: 960,
        households: 208,
        max_storeys: 1,
        facilities: FAC_HAMLET,
        primary_exports: VIL_HERB_TIMBER,
        processed_exports: &[],
        primary_demand_tons: 95,
        processed_demand_tons: 140,
    },
    SettlementClusterNode {
        id: 72,
        code: "cluster.silkroad.huashan_precipice",
        name_en: "Mount Hua Western-Pass Post",
        name_zh: "西岳华山 · 苍龙驿关",
        tier: SettlementTier::WaystationPost,
        cluster: RegionalClusterId::SilkRoadFrontier,
        circuit_id: 8,
        world_region: Some(WorldRegionId::HuashanPrecipice),
        parent_id: Some(70),
        parent_corridor: Some(CorridorKind::ImperialAvenue),
        atlas_km: [574, 550],
        population: 1_140,
        households: 248,
        max_storeys: 1,
        facilities: FAC_WAYSTATION,
        primary_exports: VIL_ORE_TIMBER,
        processed_exports: &[],
        primary_demand_tons: 110,
        processed_demand_tons: 160,
    },
    SettlementClusterNode {
        id: 73,
        code: "cluster.silkroad.yumen_oasis_market",
        name_en: "Yumen Oasis Caravan Village",
        name_zh: "玉门绿洲胡市村",
        tier: SettlementTier::MarketVillage,
        cluster: RegionalClusterId::SilkRoadFrontier,
        circuit_id: 9,
        world_region: None,
        parent_id: Some(70),
        parent_corridor: Some(CorridorKind::ImperialAvenue),
        atlas_km: [560, 552],
        population: 2_460,
        households: 534,
        max_storeys: 1,
        facilities: FAC_MARKET_VIL,
        primary_exports: VIL_GRAIN_HERB_FISH,
        processed_exports: &[],
        primary_demand_tons: 165,
        processed_demand_tons: 195,
    },
    SettlementClusterNode {
        id: 74,
        code: "cluster.silkroad.zhending_frontier_town",
        name_en: "Zhending Frontier Garrison Town",
        name_zh: "真定河北重镇",
        tier: SettlementTier::SatelliteTown,
        cluster: RegionalClusterId::SilkRoadFrontier,
        circuit_id: 6,
        world_region: None,
        parent_id: Some(65),
        parent_corridor: Some(CorridorKind::ImperialAvenue),
        atlas_km: [648, 486],
        population: 24_800,
        households: 5_280,
        max_storeys: 2,
        facilities: FAC_SAT_FULL,
        primary_exports: SAT_PRIMARY_ORE,
        processed_exports: SAT_PROCESSED_CRAFT,
        primary_demand_tons: 590,
        processed_demand_tons: 375,
    },
    SettlementClusterNode {
        id: 75,
        code: "cluster.silkroad.yanyun_pass",
        name_en: "Yanyun Frontier Pass Post",
        name_zh: "燕云雄关 · 居庸烽燧",
        tier: SettlementTier::WaystationPost,
        cluster: RegionalClusterId::SilkRoadFrontier,
        circuit_id: 6,
        world_region: Some(WorldRegionId::YanyunPass),
        parent_id: Some(74),
        parent_corridor: Some(CorridorKind::ImperialAvenue),
        atlas_km: [652, 474],
        population: 1_380,
        households: 298,
        max_storeys: 1,
        facilities: FAC_WAYSTATION,
        primary_exports: VIL_ORE_TIMBER,
        processed_exports: &[],
        primary_demand_tons: 125,
        processed_demand_tons: 175,
    },
    SettlementClusterNode {
        id: 76,
        code: "cluster.silkroad.windcliff_citadel",
        name_en: "Windcliff Citadel Watch Post",
        name_zh: "听风悬城 · 绝壁关驿",
        tier: SettlementTier::WaystationPost,
        cluster: RegionalClusterId::SilkRoadFrontier,
        circuit_id: 7,
        world_region: Some(WorldRegionId::WindcliffCitadel),
        parent_id: Some(74),
        parent_corridor: Some(CorridorKind::SatelliteRoad),
        atlas_km: [638, 482],
        population: 1_260,
        households: 272,
        max_storeys: 1,
        facilities: FAC_WAYSTATION,
        primary_exports: VIL_CLAY_ORE,
        processed_exports: &[],
        primary_demand_tons: 115,
        processed_demand_tons: 165,
    },
    SettlementClusterNode {
        id: 77,
        code: "cluster.silkroad.hedong_millet_village",
        name_en: "Hedong Millet & Salt Village",
        name_zh: "河东粟麦市村",
        tier: SettlementTier::MarketVillage,
        cluster: RegionalClusterId::SilkRoadFrontier,
        circuit_id: 7,
        world_region: None,
        parent_id: Some(74),
        parent_corridor: Some(CorridorKind::VillageFeederTrail),
        atlas_km: [656, 494],
        population: 2_680,
        households: 580,
        max_storeys: 1,
        facilities: FAC_MARKET_VIL,
        primary_exports: VIL_GRAIN_HERB_FISH,
        processed_exports: &[],
        primary_demand_tons: 175,
        processed_demand_tons: 200,
    },
    // =========================================================================
    // CLUSTER 6: LingnanGuangzhou (`岭南番坊海丝群`, Metropolis @ [960, 1460])
    // =========================================================================
    SettlementClusterNode {
        id: 78,
        code: "cluster.guangzhou.guangzhou_fanfang",
        name_en: "Guangzhou Fanfang Maritime Metropolis",
        name_zh: "广州番坊 · 南海波斯市",
        tier: SettlementTier::Metropolis,
        cluster: RegionalClusterId::LingnanGuangzhou,
        circuit_id: 22,
        world_region: Some(WorldRegionId::GuangzhouFanfang),
        parent_id: None,
        parent_corridor: None,
        atlas_km: [960, 1460],
        population: 166_000,
        households: 35_300,
        max_storeys: 3,
        facilities: FAC_METRO,
        primary_exports: &[],
        processed_exports: METROPOLIS_PROCESSED_LINGNAN,
        primary_demand_tons: 2_340,
        processed_demand_tons: 990,
    },
    SettlementClusterNode {
        id: 79,
        code: "cluster.guangzhou.foshan_iron_town",
        name_en: "Foshan Foundry & Kiln Town",
        name_zh: "佛山铸铁窑镇",
        tier: SettlementTier::SatelliteTown,
        cluster: RegionalClusterId::LingnanGuangzhou,
        circuit_id: 22,
        world_region: None,
        parent_id: Some(78),
        parent_corridor: Some(CorridorKind::RiverRoute),
        atlas_km: [914, 1478],
        population: 29_400,
        households: 6_260,
        max_storeys: 2,
        facilities: FAC_SAT_FULL,
        primary_exports: SAT_PRIMARY_ORE,
        processed_exports: SAT_PROCESSED_CRAFT,
        primary_demand_tons: 620,
        processed_demand_tons: 390,
    },
    SettlementClusterNode {
        id: 80,
        code: "cluster.guangzhou.shiwan_kiln_hamlet",
        name_en: "Shiwan Glaze-Clay Hamlet",
        name_zh: "石湾陶土窑村",
        tier: SettlementTier::ResourceHamlet,
        cluster: RegionalClusterId::LingnanGuangzhou,
        circuit_id: 22,
        world_region: None,
        parent_id: Some(79),
        parent_corridor: Some(CorridorKind::RiverRoute),
        atlas_km: [904, 1482],
        population: 1_240,
        households: 268,
        max_storeys: 1,
        facilities: FAC_HAMLET,
        primary_exports: VIL_CLAY_ORE,
        processed_exports: &[],
        primary_demand_tons: 110,
        processed_demand_tons: 150,
    },
    SettlementClusterNode {
        id: 81,
        code: "cluster.guangzhou.shunde_mulberry_village",
        name_en: "Shunde Fishpond & Mulberry Village",
        name_zh: "顺德桑基鱼塘市村",
        tier: SettlementTier::MarketVillage,
        cluster: RegionalClusterId::LingnanGuangzhou,
        circuit_id: 22,
        world_region: None,
        parent_id: Some(79),
        parent_corridor: Some(CorridorKind::RiverRoute),
        atlas_km: [920, 1488],
        population: 3_180,
        households: 690,
        max_storeys: 1,
        facilities: FAC_MARKET_VIL,
        primary_exports: VIL_FISH_GRAIN,
        processed_exports: &[],
        primary_demand_tons: 195,
        processed_demand_tons: 220,
    },
    SettlementClusterNode {
        id: 82,
        code: "cluster.guangzhou.nanhai_timber_hamlet",
        name_en: "Nanhai Hardwood & Herb Hamlet",
        name_zh: "南海铁木药村",
        tier: SettlementTier::ResourceHamlet,
        cluster: RegionalClusterId::LingnanGuangzhou,
        circuit_id: 22,
        world_region: None,
        parent_id: Some(79),
        parent_corridor: Some(CorridorKind::VillageFeederTrail),
        atlas_km: [910, 1468],
        population: 1_060,
        households: 230,
        max_storeys: 1,
        facilities: FAC_HAMLET,
        primary_exports: VIL_HERB_TIMBER,
        processed_exports: &[],
        primary_demand_tons: 100,
        processed_demand_tons: 140,
    },
    SettlementClusterNode {
        id: 83,
        code: "cluster.guangzhou.dongguan_spice_town",
        name_en: "Dongguan Agarwood Port Town",
        name_zh: "东莞莞香港镇",
        tier: SettlementTier::SatelliteTown,
        cluster: RegionalClusterId::LingnanGuangzhou,
        circuit_id: 22,
        world_region: None,
        parent_id: Some(78),
        parent_corridor: Some(CorridorKind::RiverRoute),
        atlas_km: [1016, 1484],
        population: 25_800,
        households: 5_490,
        max_storeys: 2,
        facilities: FAC_SAT_FULL,
        primary_exports: SAT_PRIMARY_SILK,
        processed_exports: SAT_PROCESSED_SALT,
        primary_demand_tons: 600,
        processed_demand_tons: 380,
    },
    SettlementClusterNode {
        id: 84,
        code: "cluster.guangzhou.guanxiang_agarwood_hamlet",
        name_en: "Guanxiang Incense-Wood Hamlet",
        name_zh: "莞香林场村",
        tier: SettlementTier::ResourceHamlet,
        cluster: RegionalClusterId::LingnanGuangzhou,
        circuit_id: 22,
        world_region: None,
        parent_id: Some(83),
        parent_corridor: Some(CorridorKind::VillageFeederTrail),
        atlas_km: [1026, 1488],
        population: 1_120,
        households: 242,
        max_storeys: 1,
        facilities: FAC_HAMLET,
        primary_exports: VIL_TEA_HERB,
        processed_exports: &[],
        primary_demand_tons: 105,
        processed_demand_tons: 145,
    },
    SettlementClusterNode {
        id: 85,
        code: "cluster.guangzhou.humen_salt_fishery",
        name_en: "Humen Estuary Salt Fishery",
        name_zh: "虎门海盐渔村",
        tier: SettlementTier::ResourceHamlet,
        cluster: RegionalClusterId::LingnanGuangzhou,
        circuit_id: 22,
        world_region: None,
        parent_id: Some(83),
        parent_corridor: Some(CorridorKind::RiverRoute),
        atlas_km: [1012, 1496],
        population: 1_280,
        households: 278,
        max_storeys: 1,
        facilities: FAC_HAMLET,
        primary_exports: VIL_FISH_CLAY,
        processed_exports: &[],
        primary_demand_tons: 110,
        processed_demand_tons: 150,
    },
    SettlementClusterNode {
        id: 86,
        code: "cluster.guangzhou.boluo_rice_village",
        name_en: "Boluo Double-Crop Rice Village",
        name_zh: "博罗双季稻市村",
        tier: SettlementTier::MarketVillage,
        cluster: RegionalClusterId::LingnanGuangzhou,
        circuit_id: 22,
        world_region: None,
        parent_id: Some(83),
        parent_corridor: Some(CorridorKind::RiverRoute),
        atlas_km: [1020, 1474],
        population: 2_820,
        households: 612,
        max_storeys: 1,
        facilities: FAC_MARKET_VIL,
        primary_exports: VIL_GRAIN_SILK,
        processed_exports: &[],
        primary_demand_tons: 185,
        processed_demand_tons: 210,
    },
    SettlementClusterNode {
        id: 87,
        code: "cluster.guangzhou.shaozhou_pass_town",
        name_en: "Shaozhou Beijiang Mint Town",
        name_zh: "韶州北江铸钱镇",
        tier: SettlementTier::SatelliteTown,
        cluster: RegionalClusterId::LingnanGuangzhou,
        circuit_id: 22,
        world_region: None,
        parent_id: Some(78),
        parent_corridor: Some(CorridorKind::ImperialAvenue),
        atlas_km: [952, 1392],
        population: 23_400,
        households: 4_980,
        max_storeys: 2,
        facilities: FAC_SAT_ACADEMY,
        primary_exports: SAT_PRIMARY_GRAIN,
        processed_exports: SAT_PROCESSED_MARKET,
        primary_demand_tons: 570,
        processed_demand_tons: 365,
    },
    SettlementClusterNode {
        id: 88,
        code: "cluster.guangzhou.meiguan_relay_post",
        name_en: "Meiguan Nanling Pass Post",
        name_zh: "梅关古道官驿",
        tier: SettlementTier::WaystationPost,
        cluster: RegionalClusterId::LingnanGuangzhou,
        circuit_id: 22,
        world_region: None,
        parent_id: Some(87),
        parent_corridor: Some(CorridorKind::ImperialAvenue),
        atlas_km: [958, 1380],
        population: 1_040,
        households: 226,
        max_storeys: 1,
        facilities: FAC_WAYSTATION,
        primary_exports: VIL_TEA_TIMBER,
        processed_exports: &[],
        primary_demand_tons: 100,
        processed_demand_tons: 150,
    },
    SettlementClusterNode {
        id: 89,
        code: "cluster.guangzhou.beijiang_copper_hamlet",
        name_en: "Beijiang Copper Mine Hamlet",
        name_zh: "北江永通铜矿村",
        tier: SettlementTier::ResourceHamlet,
        cluster: RegionalClusterId::LingnanGuangzhou,
        circuit_id: 22,
        world_region: None,
        parent_id: Some(87),
        parent_corridor: Some(CorridorKind::RiverRoute),
        atlas_km: [942, 1388],
        population: 1_310,
        households: 284,
        max_storeys: 1,
        facilities: FAC_HAMLET,
        primary_exports: VIL_ORE_TIMBER,
        processed_exports: &[],
        primary_demand_tons: 115,
        processed_demand_tons: 160,
    },
    SettlementClusterNode {
        id: 90,
        code: "cluster.guangzhou.yingde_tea_village",
        name_en: "Yingde Karst Tea Market Village",
        name_zh: "英德茶石市村",
        tier: SettlementTier::MarketVillage,
        cluster: RegionalClusterId::LingnanGuangzhou,
        circuit_id: 22,
        world_region: None,
        parent_id: Some(87),
        parent_corridor: Some(CorridorKind::RiverRoute),
        atlas_km: [948, 1402],
        population: 2_540,
        households: 550,
        max_storeys: 1,
        facilities: FAC_MARKET_VIL,
        primary_exports: VIL_TEA_HERB,
        processed_exports: &[],
        primary_demand_tons: 170,
        processed_demand_tons: 195,
    },
];

/// Inter-cluster trunk arterial corridors binding all 7 Northern Song Metropolises into one empire.
pub const INTER_CLUSTER_TRUNK_CORRIDORS: [(u16, u16, CorridorKind); 8] = [
    // Bianjing <-> Luoyang (Eastern & Western Imperial Capitals via Imperial Avenue)
    (0, 65, CorridorKind::ImperialAvenue),
    // Bianjing <-> Lin'an (Grand Canal Southern Grain & Silk Artery)
    (0, 13, CorridorKind::GrandCanalWaterway),
    // Bianjing <-> Wuchang (Central Plains -> Middle Yangtze Imperial Highway)
    (0, 26, CorridorKind::ImperialAvenue),
    // Lin'an <-> Wuchang (Lower-to-Middle Yangtze River Route)
    (13, 26, CorridorKind::RiverRoute),
    // Wuchang <-> Chengdu (Yangtze Three-Gorges Trunk River Route)
    (26, 39, CorridorKind::RiverRoute),
    // Lin'an <-> Quanzhou (Zhejiang-Fujian Coastal Imperial Avenue)
    (13, 52, CorridorKind::ImperialAvenue),
    // Wuchang <-> Guangzhou (Xiang River & Meiguan Lingnan Post Corridor)
    (26, 78, CorridorKind::ImperialAvenue),
    // Quanzhou <-> Guangzhou (South China Sea Maritime Trade Trunk)
    (52, 78, CorridorKind::RiverRoute),
];

// =============================================================================
// 3. Deterministic Query & Corridor Builders
// =============================================================================

/// Returns the static slice of all `91` Northern Song tiered settlement nodes.
#[inline]
pub const fn all_settlement_nodes()
-> &'static [SettlementClusterNode; TOTAL_SETTLEMENT_CLUSTER_NODES] {
    &SONG_SETTLEMENT_NODES
}

/// Looks up a settlement cluster node by its canonical `id` (`0..91`).
#[inline]
pub fn node_by_id(id: u16) -> Option<&'static SettlementClusterNode> {
    SONG_SETTLEMENT_NODES.get(usize::from(id))
}

/// Looks up the canonical settlement cluster node bound to a playable `WorldRegionId`.
#[inline]
pub fn node_for_world_region(region: WorldRegionId) -> &'static SettlementClusterNode {
    SONG_SETTLEMENT_NODES
        .iter()
        .find(|n| n.world_region == Some(region))
        .expect("every WorldRegionId must map 1-to-1 in SONG_SETTLEMENT_NODES")
}

/// Returns the canonical `SettlementTier` for any playable `WorldRegionId` (`R01–R31`).
#[inline]
pub fn settlement_tier_for_region(region: WorldRegionId) -> SettlementTier {
    node_for_world_region(region).tier
}

/// Returns the canonical `RegionalClusterId` for any playable `WorldRegionId` (`R01–R31`).
#[inline]
pub fn regional_cluster_for_region(region: WorldRegionId) -> RegionalClusterId {
    node_for_world_region(region).cluster
}

/// Returns all settlement nodes belonging to a given `RegionalClusterId`.
pub fn nodes_in_cluster(cluster: RegionalClusterId) -> Vec<&'static SettlementClusterNode> {
    SONG_SETTLEMENT_NODES
        .iter()
        .filter(|n| n.cluster == cluster)
        .collect()
}

/// Returns all direct child settlement nodes attached to `parent_id`.
pub fn children_of(parent_id: u16) -> Vec<&'static SettlementClusterNode> {
    SONG_SETTLEMENT_NODES
        .iter()
        .filter(|n| n.parent_id == Some(parent_id))
        .collect()
}

/// Builds all intra-cluster parent-child corridors plus the `8` inter-cluster imperial trunk links.
pub fn build_cluster_corridors() -> Vec<ClusterCorridorEdge> {
    let mut edges =
        Vec::with_capacity(TOTAL_SETTLEMENT_CLUSTER_NODES + INTER_CLUSTER_TRUNK_CORRIDORS.len());
    for node in &SONG_SETTLEMENT_NODES {
        if let (Some(pid), Some(kind)) = (node.parent_id, node.parent_corridor)
            && let Some(parent) = node_by_id(pid)
        {
            let distance_km = dist_km(node.atlas_km, parent.atlas_km);
            let gravity_score = gravity_interaction_score(parent, node, kind);
            let inward: u32 = node.primary_exports.iter().map(|&(_, t)| t).sum();
            let outward: u32 = node.processed_demand_tons;
            let daily_freight_tons = ((inward + outward) / 365).max(1);
            edges.push(ClusterCorridorEdge {
                from_id: pid,
                to_id: node.id,
                kind,
                distance_km,
                is_inter_cluster: false,
                gravity_score,
                daily_freight_tons,
            });
        }
    }
    for &(a_id, b_id, kind) in &INTER_CLUSTER_TRUNK_CORRIDORS {
        if let (Some(a), Some(b)) = (node_by_id(a_id), node_by_id(b_id)) {
            let distance_km = dist_km(a.atlas_km, b.atlas_km);
            let gravity_score = gravity_interaction_score(a, b, kind);
            let daily_freight_tons =
                (((a.processed_demand_tons + b.processed_demand_tons) / 365) * 2).max(12);
            edges.push(ClusterCorridorEdge {
                from_id: a_id,
                to_id: b_id,
                kind,
                distance_km,
                is_inter_cluster: true,
                gravity_score,
                daily_freight_tons,
            });
        }
    }
    edges
}

/// Computes pure-integer demographic, spatial, gravity, and supply-balance metrics for one cluster.
pub fn summarize_regional_cluster(cluster: RegionalClusterId) -> RegionalClusterSummary {
    let members = nodes_in_cluster(cluster);
    let metro = members
        .iter()
        .copied()
        .find(|n| n.tier == SettlementTier::Metropolis)
        .expect("every RegionalClusterId must have a Metropolis root");

    let mut satellite_count = 0usize;
    let mut market_village_count = 0usize;
    let mut resource_hamlet_count = 0usize;
    let mut waystation_count = 0usize;
    let mut total_population = 0u32;
    let mut total_households = 0u32;
    let mut max_satellite_dist_km = 0u32;
    let mut max_village_dist_km = 0u32;
    let mut primary_supply_tons = 0u32;
    let mut primary_demand_tons = 0u32;
    let mut processed_supply_tons = 0u32;
    let mut processed_demand_tons = 0u32;
    let mut primary_seen = [false; 8];
    let mut processed_seen = [false; 6];
    let mut total_gravity_score = 0u64;

    for n in &members {
        match n.tier {
            SettlementTier::Metropolis => {}
            SettlementTier::SatelliteTown => {
                satellite_count += 1;
                if let Some(pid) = n.parent_id
                    && let Some(parent) = node_by_id(pid)
                {
                    max_satellite_dist_km =
                        max_satellite_dist_km.max(dist_km(n.atlas_km, parent.atlas_km));
                    if let Some(ck) = n.parent_corridor {
                        total_gravity_score = total_gravity_score
                            .saturating_add(gravity_interaction_score(parent, n, ck));
                    }
                }
            }
            SettlementTier::MarketVillage => {
                market_village_count += 1;
                if let Some(pid) = n.parent_id
                    && let Some(parent) = node_by_id(pid)
                {
                    max_village_dist_km =
                        max_village_dist_km.max(dist_km(n.atlas_km, parent.atlas_km));
                    if let Some(ck) = n.parent_corridor {
                        total_gravity_score = total_gravity_score
                            .saturating_add(gravity_interaction_score(parent, n, ck));
                    }
                }
            }
            SettlementTier::ResourceHamlet => {
                resource_hamlet_count += 1;
                if let Some(pid) = n.parent_id
                    && let Some(parent) = node_by_id(pid)
                {
                    max_village_dist_km =
                        max_village_dist_km.max(dist_km(n.atlas_km, parent.atlas_km));
                    if let Some(ck) = n.parent_corridor {
                        total_gravity_score = total_gravity_score
                            .saturating_add(gravity_interaction_score(parent, n, ck));
                    }
                }
            }
            SettlementTier::WaystationPost => {
                waystation_count += 1;
                if let Some(pid) = n.parent_id
                    && let Some(parent) = node_by_id(pid)
                {
                    max_village_dist_km =
                        max_village_dist_km.max(dist_km(n.atlas_km, parent.atlas_km));
                    if let Some(ck) = n.parent_corridor {
                        total_gravity_score = total_gravity_score
                            .saturating_add(gravity_interaction_score(parent, n, ck));
                    }
                }
            }
        }

        total_population = total_population.saturating_add(n.population);
        total_households = total_households.saturating_add(n.households);
        primary_demand_tons = primary_demand_tons.saturating_add(n.primary_demand_tons);
        processed_demand_tons = processed_demand_tons.saturating_add(n.processed_demand_tons);

        for &(comm, tons) in n.primary_exports {
            primary_supply_tons = primary_supply_tons.saturating_add(tons);
            primary_seen[comm as usize] = true;
        }
        for &(comm, tons) in n.processed_exports {
            processed_supply_tons = processed_supply_tons.saturating_add(tons);
            processed_seen[comm as usize] = true;
        }
    }

    let distinct_primary_commodities = primary_seen.iter().filter(|&&b| b).count();
    let distinct_processed_commodities = processed_seen.iter().filter(|&&b| b).count();
    let supply_balanced = primary_supply_tons >= primary_demand_tons
        && processed_supply_tons >= processed_demand_tons
        && distinct_primary_commodities >= 6
        && distinct_processed_commodities == ProcessedCommodity::ALL.len();

    RegionalClusterSummary {
        cluster,
        metropolis_id: metro.id,
        metropolis_name_en: metro.name_en.to_owned(),
        metropolis_name_zh: metro.name_zh.to_owned(),
        node_count: members.len(),
        satellite_count,
        market_village_count,
        resource_hamlet_count,
        waystation_count,
        total_population,
        total_households,
        max_satellite_dist_km,
        max_village_dist_km,
        primary_supply_tons,
        primary_demand_tons,
        processed_supply_tons,
        processed_demand_tons,
        distinct_primary_commodities,
        distinct_processed_commodities,
        supply_balanced,
        total_gravity_score,
    }
}

/// Executes the full deterministic pure-integer Central-Place hierarchy & supply-balance audit.
pub fn audit_settlement_cluster_hierarchy() -> ClusterHierarchyAudit {
    let mut issues = Vec::new();
    let mut orphan_nodes = 0usize;
    let mut cycle_nodes = 0usize;
    let mut depth_violations = 0usize;
    let mut ring_distance_violations = 0usize;
    let mut storey_cap_violations = 0usize;
    let mut facility_violations = 0usize;
    let mut population_band_violations = 0usize;
    let mut household_ratio_violations = 0usize;

    // 1. Verify unique sequential IDs and 1-to-1 coverage of all playable `WorldRegionId`s.
    let mut region_counts: BTreeMap<u8, usize> = BTreeMap::new();
    for (idx, node) in SONG_SETTLEMENT_NODES.iter().enumerate() {
        if usize::from(node.id) != idx {
            issues.push(format!(
                "Node {} has non-sequential id {}",
                node.code, node.id
            ));
        }
        if let Some(reg) = node.world_region {
            *region_counts.entry(reg as u8).or_insert(0) += 1;
        }
    }
    let mut mapped_world_regions = 0usize;
    for &reg in &WorldRegionId::ALL {
        match region_counts.get(&(reg as u8)).copied().unwrap_or(0) {
            1 => mapped_world_regions += 1,
            0 => issues.push(format!(
                "WorldRegionId::{reg:?} missing from SONG_SETTLEMENT_NODES"
            )),
            n => issues.push(format!(
                "WorldRegionId::{reg:?} mapped {n} times (expected 1)"
            )),
        }
    }

    // 2. Per-node parent validity, cycle freedom, tier depth, spacing ring, storeys, facilities, demographics.
    for node in &SONG_SETTLEMENT_NODES {
        let expected_depth = node.tier.hierarchy_depth();
        if node.tier == SettlementTier::Metropolis {
            if node.parent_id.is_some() || node.parent_corridor.is_some() {
                depth_violations += 1;
                issues.push(format!(
                    "Metropolis {} must not have a parent hub",
                    node.code
                ));
            }
        } else {
            let Some(pid) = node.parent_id else {
                orphan_nodes += 1;
                issues.push(format!("Non-metropolis {} has no parent_id", node.code));
                continue;
            };
            let Some(parent) = node_by_id(pid) else {
                orphan_nodes += 1;
                issues.push(format!(
                    "Node {} references invalid parent_id {pid}",
                    node.code
                ));
                continue;
            };
            if parent.cluster != node.cluster {
                depth_violations += 1;
                issues.push(format!(
                    "Node {} cluster {:?} differs from parent {} cluster {:?}",
                    node.code, node.cluster, parent.code, parent.cluster
                ));
            }
            if node.parent_corridor.is_none() {
                issues.push(format!("Node {} missing parent_corridor", node.code));
            }

            // Walk ancestor chain (max 4 steps) to prove zero cycles and exact tier depth.
            let mut steps = 0u8;
            let mut curr = node;
            let mut hit_cycle = false;
            while let Some(next_pid) = curr.parent_id {
                steps += 1;
                if steps > 4 {
                    hit_cycle = true;
                    break;
                }
                let Some(next_node) = node_by_id(next_pid) else {
                    break;
                };
                curr = next_node;
            }
            if hit_cycle {
                cycle_nodes += 1;
                issues.push(format!("Cycle detected in parent chain for {}", node.code));
            } else if steps != expected_depth || curr.tier != SettlementTier::Metropolis {
                depth_violations += 1;
                issues.push(format!(
                    "Node {} tier {:?} resolved depth {steps} (expected {expected_depth}) root {:?}",
                    node.code, node.tier, curr.tier
                ));
            }

            let d_km = dist_km(node.atlas_km, parent.atlas_km);
            let max_d = node.tier.max_parent_distance_km();
            if d_km == 0 || d_km > max_d {
                ring_distance_violations += 1;
                issues.push(format!(
                    "Node {} -> {} distance {d_km} km outside 1..={max_d} km",
                    node.code, parent.code
                ));
            }
        }

        let (min_st, max_st) = node.tier.storey_bounds();
        if node.max_storeys < min_st || node.max_storeys > max_st {
            storey_cap_violations += 1;
            issues.push(format!(
                "Node {} max_storeys {} outside {min_st}..={max_st}",
                node.code, node.max_storeys
            ));
        }

        if !node
            .facilities
            .contains_all(node.tier.required_facilities())
        {
            facility_violations += 1;
            issues.push(format!(
                "Node {} missing required facilities for {:?}",
                node.code, node.tier
            ));
        }

        let (min_pop, max_pop) = node.tier.population_band();
        if node.population < min_pop || node.population > max_pop {
            population_band_violations += 1;
            issues.push(format!(
                "Node {} population {} outside {min_pop}..={max_pop}",
                node.code, node.population
            ));
        }

        // Authentic Song household size: 3.5 to 5.5 people/household -> pop*10 in [35*hh, 55*hh].
        let hh = u64::from(node.households);
        let pop10 = u64::from(node.population) * 10;
        if hh == 0 || pop10 < hh * 35 || pop10 > hh * 55 {
            household_ratio_violations += 1;
            issues.push(format!(
                "Node {} household ratio out of Song 3.5..=5.5 band (pop={}, hh={})",
                node.code, node.population, node.households
            ));
        }

        // Tier branching counts
        if node.tier == SettlementTier::Metropolis {
            let sat_kids = children_of(node.id)
                .into_iter()
                .filter(|c| c.tier == SettlementTier::SatelliteTown)
                .count();
            if !(MIN_SATELLITES_PER_METROPOLIS..=MAX_SATELLITES_PER_METROPOLIS).contains(&sat_kids)
            {
                depth_violations += 1;
                issues.push(format!(
                    "Metropolis {} has {sat_kids} SatelliteTowns (requires {MIN_SATELLITES_PER_METROPOLIS}..={MAX_SATELLITES_PER_METROPOLIS})",
                    node.code
                ));
            }
        } else if node.tier == SettlementTier::SatelliteTown {
            let vil_kids = children_of(node.id)
                .into_iter()
                .filter(|c| c.tier.hierarchy_depth() == 2)
                .count();
            if !(MIN_VILLAGES_PER_SATELLITE..=MAX_VILLAGES_PER_SATELLITE).contains(&vil_kids) {
                depth_violations += 1;
                issues.push(format!(
                    "SatelliteTown {} has {vil_kids} Tier-3 nodes (requires {MIN_VILLAGES_PER_SATELLITE}..={MAX_VILLAGES_PER_SATELLITE})",
                    node.code
                ));
            }
        }
    }

    // 3. Per-cluster supply balance & summaries.
    let mut cluster_summaries = Vec::with_capacity(RegionalClusterId::ALL.len());
    let mut imbalanced_clusters = 0usize;
    for cluster in RegionalClusterId::ALL {
        let sum = summarize_regional_cluster(cluster);
        if !sum.supply_balanced {
            imbalanced_clusters += 1;
            issues.push(format!(
                "Cluster {:?} supply imbalanced (primary {}/{}, processed {}/{}, kinds {}/{})",
                cluster,
                sum.primary_supply_tons,
                sum.primary_demand_tons,
                sum.processed_supply_tons,
                sum.processed_demand_tons,
                sum.distinct_primary_commodities,
                sum.distinct_processed_commodities
            ));
        }
        cluster_summaries.push(sum);
    }

    let corridors = build_cluster_corridors();

    // 4. Deterministic BLAKE3 StateHash over all nodes & corridors.
    let mut hb = StateHash::builder();
    hb.bytes(b"W20_SETTLEMENT_CLUSTERS_V1");
    hb.u32(SONG_SETTLEMENT_NODES.len() as u32);
    for n in &SONG_SETTLEMENT_NODES {
        hb.u32(u32::from(n.id));
        hb.u8(n.tier as u8);
        hb.u8(n.cluster as u8);
        hb.u8(n.circuit_id);
        hb.u8(n.world_region.map_or(255, |r| r as u8));
        hb.u32(u32::from(n.parent_id.unwrap_or(u16::MAX)));
        hb.i32(n.atlas_km[0]);
        hb.i32(n.atlas_km[1]);
        hb.u32(n.population);
        hb.u32(n.households);
        hb.u8(n.max_storeys);
        hb.u32(u32::from(n.facilities.0));
        hb.u32(n.primary_demand_tons);
        hb.u32(n.processed_demand_tons);
    }
    hb.u32(corridors.len() as u32);
    for e in &corridors {
        hb.u32(u32::from(e.from_id));
        hb.u32(u32::from(e.to_id));
        hb.u8(e.kind as u8);
        hb.u32(e.distance_km);
        hb.u64(e.gravity_score);
        hb.u32(e.daily_freight_tons);
    }
    let state_hash = hb.finish();

    let all_passed = issues.is_empty()
        && mapped_world_regions == WorldRegionId::ALL.len()
        && orphan_nodes == 0
        && cycle_nodes == 0
        && depth_violations == 0
        && ring_distance_violations == 0
        && storey_cap_violations == 0
        && facility_violations == 0
        && population_band_violations == 0
        && household_ratio_violations == 0
        && imbalanced_clusters == 0;

    ClusterHierarchyAudit {
        total_nodes: SONG_SETTLEMENT_NODES.len(),
        total_clusters: RegionalClusterId::ALL.len(),
        total_corridors: corridors.len(),
        mapped_world_regions,
        orphan_nodes,
        cycle_nodes,
        depth_violations,
        ring_distance_violations,
        storey_cap_violations,
        facility_violations,
        population_band_violations,
        household_ratio_violations,
        imbalanced_clusters,
        cluster_summaries,
        issues,
        all_passed,
        state_hash,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn w20_clusters_full_song_hierarchy_has_zero_orphans_cycles_and_balanced_supply() {
        let audit = audit_settlement_cluster_hierarchy();
        assert!(
            audit.all_passed,
            "W20-6 settlement cluster audit failed: {:?}",
            audit.issues
        );
        assert_eq!(audit.total_nodes, TOTAL_SETTLEMENT_CLUSTER_NODES);
        assert_eq!(audit.total_clusters, RegionalClusterId::ALL.len());
        assert_eq!(audit.mapped_world_regions, WorldRegionId::ALL.len());
        assert_eq!(audit.orphan_nodes, 0);
        assert_eq!(audit.cycle_nodes, 0);
        assert_eq!(audit.depth_violations, 0);
        assert_eq!(audit.ring_distance_violations, 0);
        assert_eq!(audit.storey_cap_violations, 0);
        assert_eq!(audit.facility_violations, 0);
        assert_eq!(audit.population_band_violations, 0);
        assert_eq!(audit.household_ratio_violations, 0);
        assert_eq!(audit.imbalanced_clusters, 0);

        // Deterministic replay parity
        let replay = audit_settlement_cluster_hierarchy();
        assert_eq!(audit.state_hash, replay.state_hash);
    }

    #[test]
    fn w20_clusters_every_cluster_has_full_three_tier_depth_and_valid_spacing_rings() {
        for cluster in RegionalClusterId::ALL {
            let sum = summarize_regional_cluster(cluster);
            assert!(
                (MIN_SATELLITES_PER_METROPOLIS..=MAX_SATELLITES_PER_METROPOLIS)
                    .contains(&sum.satellite_count),
                "{cluster:?} satellite count {} out of 2..=4",
                sum.satellite_count
            );
            let tier3_count =
                sum.market_village_count + sum.resource_hamlet_count + sum.waystation_count;
            assert!(
                tier3_count >= sum.satellite_count * MIN_VILLAGES_PER_SATELLITE,
                "{cluster:?} Tier-3 hinterland too sparse ({tier3_count})"
            );
            assert!(
                sum.max_satellite_dist_km > 0 && sum.max_satellite_dist_km <= MAX_SATELLITE_RING_KM,
                "{cluster:?} max satellite ring {} km > {MAX_SATELLITE_RING_KM} km",
                sum.max_satellite_dist_km
            );
            assert!(
                sum.max_village_dist_km > 0 && sum.max_village_dist_km <= MAX_VILLAGE_RING_KM,
                "{cluster:?} max village ring {} km > {MAX_VILLAGE_RING_KM} km",
                sum.max_village_dist_km
            );
            assert!(sum.supply_balanced, "{cluster:?} must be supply-balanced");
            assert!(sum.total_gravity_score > 0);
        }
    }

    #[test]
    fn w20_clusters_all_31_regions_and_all_5_tiers_represented_with_outer_diversity() {
        let mut tier_counts = [0usize; 5];
        let mut outer_tier_counts = [0usize; 5];
        for &reg in &WorldRegionId::ALL {
            let node = node_for_world_region(reg);
            assert_eq!(node.world_region, Some(reg));
            assert_eq!(settlement_tier_for_region(reg), node.tier);
            assert_eq!(regional_cluster_for_region(reg), node.cluster);
            tier_counts[node.tier as usize] += 1;
            if reg.is_continent_macro() {
                outer_tier_counts[node.tier as usize] += 1;
            }
        }
        for tier in SettlementTier::ALL {
            assert!(
                tier_counts[tier as usize] >= 1,
                "Tier {tier:?} missing from WorldRegionId::ALL"
            );
            assert!(
                outer_tier_counts[tier as usize] >= 1,
                "Tier {tier:?} missing from outer 18 macro cities"
            );
        }
        // Verify all 7 clusters remain spatially non-overlapping on the 1,680 km Empire map
        let metros: Vec<&SettlementClusterNode> = SONG_SETTLEMENT_NODES
            .iter()
            .filter(|n| n.tier == SettlementTier::Metropolis)
            .collect();
        assert_eq!(metros.len(), RegionalClusterId::ALL.len());
        for i in 0..metros.len() {
            for j in (i + 1)..metros.len() {
                let sep = dist_km(metros[i].atlas_km, metros[j].atlas_km);
                assert!(
                    sep >= (MAX_SATELLITE_RING_KM + MAX_VILLAGE_RING_KM) * 2,
                    "Metropolises {} and {} too close ({sep} km) for disjoint cluster rings",
                    metros[i].code,
                    metros[j].code
                );
            }
        }
    }

    #[test]
    fn w20_clusters_corridor_network_connects_all_91_nodes_and_gravity_favors_near_hubs() {
        let corridors = build_cluster_corridors();
        // 84 intra-cluster parent links + 8 inter-cluster trunk corridors = 92
        assert_eq!(
            corridors.len(),
            (TOTAL_SETTLEMENT_CLUSTER_NODES - RegionalClusterId::ALL.len())
                + INTER_CLUSTER_TRUNK_CORRIDORS.len()
        );
        // BFS from Kaifeng Metropolis (id 0) across undirected corridors must reach all 91 nodes!
        let mut visited = [false; TOTAL_SETTLEMENT_CLUSTER_NODES];
        let mut queue = std::collections::VecDeque::new();
        visited[0] = true;
        queue.push_back(0u16);
        while let Some(u) = queue.pop_front() {
            for e in &corridors {
                let v = if e.from_id == u {
                    Some(e.to_id)
                } else if e.to_id == u {
                    Some(e.from_id)
                } else {
                    None
                };
                if let Some(next) = v
                    && !visited[usize::from(next)]
                {
                    visited[usize::from(next)] = true;
                    queue.push_back(next);
                }
            }
        }
        assert!(
            visited.iter().all(|&v| v),
            "All 91 Song settlements must form a single connected corridor graph"
        );

        // Closer satellite Qinghe (44 km) must have stronger gravity with Kaifeng than farther Cangzhou (73 km)
        let kaifeng = node_by_id(0).unwrap();
        let qinghe = node_by_id(1).unwrap();
        let cangzhou = node_by_id(5).unwrap();
        assert!(
            gravity_interaction_score(kaifeng, qinghe, CorridorKind::GrandCanalWaterway)
                > gravity_interaction_score(kaifeng, cangzhou, CorridorKind::GrandCanalWaterway)
        );
    }
}
