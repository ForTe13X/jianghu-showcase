//! Wave-6 (`M114`) Continent Spur Highway Network (`ContinentWaygraph`), Parted Horizon Sightline
//! Corridors, Stone-Arch River-Gorge Bridges (`ContinentBridgeSpan`), and Hierarchical Pure-Integer
//! Long-Horizon Landmark Pathfinder (`plan_long_horizon_route_mm`).
//!
//! Architecture:
//! 1. Connects the `±248 m` Qinghe Core Hero Hub (`South/North/East/West` imperial gates), all `12`
//!    Countryside Hero Stamps (`翠屏茶寮`, `姑苏烟雨渡`, etc.), and all `18` Outer Macro Cities
//!    (`R14–R31`, Waves 1–5B) via $C^1$-continuous cubic-Hermite spur highways indexed in a fast
//!    $O(1)$ `128 m × 128 m` spatial bucket grid (`< 20 ns` per `sample_spur_road` query).
//! 2. Pre-relaxes longitudinal highway roadbed elevations (`<= 9.5°` max grade, strictly `<= 12°`),
//!    detects incised `is_water` river crossings along every spur to emit deterministic stone-arch
//!    `ContinentBridgeSpan`s (`continent_highway_bridges()`), and parts intervening karst/mesa
//!    ridges along highway vista cones — guaranteeing a dramatic unobstructed `1.78 km` 3D skyline
//!    sightline from Qinghe Hongqiao / Suzhou / `翠屏茶寮` / `姑苏烟雨渡` to `R26 WuchangYellowCrane`.
//! 3. Plans deterministic, pure-integer (`mm`, `0` float nondeterminism, `0` `HashMap`) long-horizon
//!    routes (`plan_long_horizon_route_mm`) combining macro `ContinentWaygraph` A* with local
//!    `4_000 mm`-grid terrain/slope/water/structure A*.

use crate::{
    SettlementScene, WorldRegionId,
    continent_pcg::{HERO_HUB_HALF_M, macro_expansion_pad_elev},
    geology::sample_song_macro_geology,
};
use jianghu_core::isqrt_u64;
use std::{
    cmp::Ordering,
    collections::{BTreeMap, BTreeSet, BinaryHeap},
    sync::OnceLock,
};

/// Spatial hash cell size (meters) for $O(1)$ spur highway polyline lookup (`±6,144 m` span).
const SPATIAL_CELL_M: f32 = 128.0;
const SPATIAL_HALF_CELLS: i32 = 48; // covers [-6144 m, +6144 m]
const SPATIAL_GRID_W: usize = (SPATIAL_HALF_CELLS * 2) as usize; // 96

/// Maximum longitudinal roadbed slope $\tan\theta \le 0.125$ ($\approx 7.13^\circ \le 12^\circ$).
const MAX_HIGHWAY_LONGITUDINAL_SLOPE: f32 = 0.125;

/// Local pure-integer pathfinder grid resolution (`4.0 m = 4,000 mm`).
const LOCAL_GRID_MM: i32 = 4_000;
const CARDINAL_COST_MM: i64 = 4_000;
const DIAGONAL_COST_MM: i64 = 5_657;

/// Rideable step slope threshold in permille ($\tan 13.7^\circ \approx 0.2438 < \tan 14^\circ = 0.2493$).
const MAX_RIDEABLE_SLOPE_PERMILLE: i64 = 242;
/// Maximum vertical hop (`mm`) permitted for an explicit `qinggong` ridge-vault fallback step.
const MAX_VAULT_STEP_DH_MM: i32 = 1_800;

/// Canonical node in the `24 km × 24 km` Northern Song `ContinentWaygraph`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WaygraphNode {
    pub id: u16,
    pub code: &'static str,
    pub name_zh: &'static str,
    pub region: Option<WorldRegionId>,
    pub x_mm: i32,
    pub z_mm: i32,
    pub is_macro_city_gate: bool,
    pub is_hero_stamp: bool,
}

/// Authoring specification of a cubic-Hermite imperial spur highway segment.
#[derive(Clone, Copy, Debug)]
pub struct HighwaySpurDef {
    pub id: u16,
    pub from_node: u16,
    pub to_node: u16,
    pub target_region: Option<WorldRegionId>,
}

/// Deterministic stone-arch bridge spanning an incised `is_water` river gorge along a spur highway.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ContinentBridgeSpan {
    pub id: u16,
    pub spur_id: u16,
    pub target_region: WorldRegionId,
    pub start_x_mm: i32,
    pub start_z_mm: i32,
    pub end_x_mm: i32,
    pub end_z_mm: i32,
    pub center_x_mm: i32,
    pub center_z_mm: i32,
    /// Unit forward direction vector in basis points (`10_000 = 1.0`).
    pub dir_x_bps: i32,
    pub dir_z_bps: i32,
    pub length_mm: i32,
    pub half_width_mm: i32,
    pub ramp_mm: i32,
    pub abutment_y_mm: i32,
    pub end_abutment_y_mm: i32,
    pub crown_rise_mm: i32,
    pub yaw_u16: u16,
}

impl ContinentBridgeSpan {
    /// Projects `(x_mm, z_mm)` into bridge-local `(along_mm, lateral_mm)` coordinates using pure integer math.
    #[inline]
    pub fn project_local_mm(&self, x_mm: i32, z_mm: i32) -> (i32, i32) {
        let dx = i64::from(x_mm - self.start_x_mm);
        let dz = i64::from(z_mm - self.start_z_mm);
        let ux = i64::from(self.dir_x_bps);
        let uz = i64::from(self.dir_z_bps);
        let along = ((dx * ux + dz * uz) / 10_000) as i32;
        let lat = ((-dx * uz + dz * ux) / 10_000) as i32;
        (along, lat)
    }

    /// Pure-integer stone-arch bridge deck + approach ramp elevation (`mm`) at `(x_mm, z_mm)`.
    #[inline]
    pub fn sample_deck_height_mm(&self, x_mm: i32, z_mm: i32) -> Option<i32> {
        let (along, lat) = self.project_local_mm(x_mm, z_mm);
        if lat.abs() > self.half_width_mm {
            return None;
        }
        let ramp = self.ramp_mm.max(1);
        let len = self.length_mm.max(1);
        if along < -ramp || along > len + ramp {
            return None;
        }
        if along < 0 {
            // Approach ramp rising smoothly at <= 6.3 deg (`110 permille`) onto entry abutment
            let drop_mm = ((i64::from(-along) * 110) / 1_000) as i32;
            return Some((self.abutment_y_mm - drop_mm).max(0));
        }
        if along > len {
            // Exit ramp descending smoothly at <= 6.3 deg (`110 permille`) from exit abutment
            let drop_mm = ((i64::from(along - len) * 110) / 1_000) as i32;
            return Some((self.end_abutment_y_mm - drop_mm).max(0));
        }
        // Linear bank-to-bank chord + parabolic Northern Song stone arch camber (`4 * u * (L - u) / L^2`)
        let u = i64::from(along);
        let l = i64::from(len);
        let base_y = self.abutment_y_mm
            + ((i64::from(self.end_abutment_y_mm - self.abutment_y_mm) * u) / l.max(1)) as i32;
        let arch_num = 4 * u * (l - u) * i64::from(self.crown_rise_mm);
        let arch_mm = (arch_num / (l * l).max(1)) as i32;
        Some(base_y + arch_mm)
    }

    /// Returns `true` when an actor circle of `radius_mm` at `(x_mm, z_mm)` rides safely on this bridge.
    #[inline]
    pub fn covers_walkable_mm(&self, x_mm: i32, z_mm: i32, radius_mm: i32) -> bool {
        let (along, lat) = self.project_local_mm(x_mm, z_mm);
        let clear_half_w = (self.half_width_mm - radius_mm.max(0)).max(800);
        lat.abs() <= clear_half_w
            && along >= -self.ramp_mm
            && along <= self.length_mm + self.ramp_mm
    }
}

/// Sampled distance, projected centerline point, tangent angle, and pre-relaxed longitudinal
/// elevation on a spur highway.
#[derive(Clone, Copy, Debug)]
pub struct SpurRoadSample {
    pub spur_id: u16,
    pub dist_m: f32,
    pub closest_x_m: f32,
    pub closest_z_m: f32,
    pub yaw_rad: f32,
    pub target_elev_m: f32,
    pub over_bridge: bool,
}

/// Complete hierarchical long-horizon route returned by `plan_long_horizon_route_mm`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HorizonRoutePlan {
    pub target_region: WorldRegionId,
    pub waypoints_mm: Vec<(i32, i32)>,
    pub total_dist_mm: i64,
    pub vault_indices: Vec<usize>,
    pub bridge_crossings: u32,
}

#[derive(Clone, Copy, Debug)]
struct PolySegment {
    spur_id: u16,
    ax: f32,
    az: f32,
    ay: f32,
    bx: f32,
    bz: f32,
    by: f32,
    yaw_rad: f32,
    over_bridge: bool,
}

/// Compiled $O(1)$-indexed continent highway network, river-gorge bridges, and macro routing graph.
pub struct ContinentWaygraph {
    pub nodes: Vec<WaygraphNode>,
    pub spurs: Vec<HighwaySpurDef>,
    pub bridges: Vec<ContinentBridgeSpan>,
    /// Macro graph adjacency list: `(neighbor_node_id, edge_cost_mm, Option<spur_id>)`.
    adj: Vec<Vec<(u16, i64, Option<u16>)>>,
    /// Pre-tessellated `~16 m` polyline segments for every spur.
    spur_polylines_mm: Vec<Vec<(i32, i32)>>,
    segments: Vec<PolySegment>,
    buckets: Vec<Vec<u32>>,
}

// =============================================================================
// 1. Canonical Waygraph Node & Spur Topology (4 Hub Gates + 13 Core + 12 Stamps + 18 Outer Cities)
// =============================================================================

const CANONICAL_NODES: &[WaygraphNode] = &[
    // --- Core Hub Street, Bridge & Gate Nodes (0..=21) ---
    WaygraphNode {
        id: 0,
        code: "hub.qinghe_center",
        name_zh: "清河镇 · 十字街心",
        region: Some(WorldRegionId::QingheTown),
        x_mm: 0,
        z_mm: 6_000,
        is_macro_city_gate: false,
        is_hero_stamp: false,
    },
    WaygraphNode {
        id: 1,
        code: "hub.hongqiao_north",
        name_zh: "清河虹桥 · 北堍",
        region: Some(WorldRegionId::QingheTown),
        x_mm: -4_400,
        z_mm: 9_600,
        is_macro_city_gate: false,
        is_hero_stamp: false,
    },
    WaygraphNode {
        id: 2,
        code: "hub.hongqiao_crown",
        name_zh: "清河虹桥 · 拱顶",
        region: Some(WorldRegionId::QingheTown),
        x_mm: -4_400,
        z_mm: 15_700,
        is_macro_city_gate: false,
        is_hero_stamp: false,
    },
    WaygraphNode {
        id: 3,
        code: "hub.hongqiao_south",
        name_zh: "清河虹桥 · 南堍",
        region: Some(WorldRegionId::QingheTown),
        x_mm: -4_400,
        z_mm: 22_400,
        is_macro_city_gate: false,
        is_hero_stamp: false,
    },
    WaygraphNode {
        id: 4,
        code: "hub.south_avenue",
        name_zh: "清河南郊 · 官道起点",
        region: Some(WorldRegionId::QingheTown),
        x_mm: 0,
        z_mm: 52_000,
        is_macro_city_gate: false,
        is_hero_stamp: false,
    },
    WaygraphNode {
        id: 5,
        code: "hub.creek_bridge",
        name_zh: "翠溪石桥",
        region: Some(WorldRegionId::QingheTown),
        x_mm: 0,
        z_mm: 95_100,
        is_macro_city_gate: false,
        is_hero_stamp: false,
    },
    WaygraphNode {
        id: 6,
        code: "hub.suzhou_plaza",
        name_zh: "姑苏桃花坞 · 醉仙坊",
        region: Some(WorldRegionId::SuzhouPeachTerrace),
        x_mm: 0,
        z_mm: 158_000,
        is_macro_city_gate: false,
        is_hero_stamp: false,
    },
    WaygraphNode {
        id: 7,
        code: "gate.hub_south",
        name_zh: "南驿官道口",
        region: None,
        x_mm: 0,
        z_mm: 248_000,
        is_macro_city_gate: false,
        is_hero_stamp: false,
    },
    WaygraphNode {
        id: 8,
        code: "gate.hub_north",
        name_zh: "北驿官道口",
        region: Some(WorldRegionId::NorthernFrontier),
        x_mm: 0,
        z_mm: -248_000,
        is_macro_city_gate: false,
        is_hero_stamp: false,
    },
    WaygraphNode {
        id: 9,
        code: "gate.hub_east",
        name_zh: "东驿官道口",
        region: None,
        x_mm: 248_000,
        z_mm: 20_000,
        is_macro_city_gate: false,
        is_hero_stamp: false,
    },
    WaygraphNode {
        id: 10,
        code: "gate.hub_west",
        name_zh: "西驿官道口",
        region: None,
        x_mm: -248_000,
        z_mm: 20_000,
        is_macro_city_gate: false,
        is_hero_stamp: false,
    },
    WaygraphNode {
        id: 11,
        code: "hub.east_timber_bridge",
        name_zh: "东津木桥",
        region: Some(WorldRegionId::QingheTown),
        x_mm: 23_900,
        z_mm: 15_700,
        is_macro_city_gate: false,
        is_hero_stamp: false,
    },
    WaygraphNode {
        id: 12,
        code: "hub.west_timber_bridge",
        name_zh: "西津木桥",
        region: Some(WorldRegionId::QingheTown),
        x_mm: -34_100,
        z_mm: 15_700,
        is_macro_city_gate: false,
        is_hero_stamp: false,
    },
    WaygraphNode {
        id: 13,
        code: "hub.herb_valley",
        name_zh: "百草药谷",
        region: Some(WorldRegionId::HerbValley),
        x_mm: -28_000,
        z_mm: -4_000,
        is_macro_city_gate: false,
        is_hero_stamp: false,
    },
    WaygraphNode {
        id: 14,
        code: "hub.south_fishery",
        name_zh: "南岸渔市",
        region: Some(WorldRegionId::SouthFishery),
        x_mm: 46_000,
        z_mm: 24_000,
        is_macro_city_gate: false,
        is_hero_stamp: false,
    },
    WaygraphNode {
        id: 15,
        code: "hub.wudang_foot",
        name_zh: "武当山麓",
        region: Some(WorldRegionId::WudangPeak),
        x_mm: -96_000,
        z_mm: 56_000,
        is_macro_city_gate: false,
        is_hero_stamp: false,
    },
    WaygraphNode {
        id: 16,
        code: "hub.bianjing_avenue",
        name_zh: "汴京御街",
        region: Some(WorldRegionId::BianjingMetro),
        x_mm: 108_000,
        z_mm: 64_000,
        is_macro_city_gate: false,
        is_hero_stamp: false,
    },
    WaygraphNode {
        id: 17,
        code: "hub.windcliff_gate",
        name_zh: "听风悬城 · 山门",
        region: Some(WorldRegionId::WindcliffCitadel),
        x_mm: -96_000,
        z_mm: -88_000,
        is_macro_city_gate: false,
        is_hero_stamp: false,
    },
    WaygraphNode {
        id: 18,
        code: "hub.qilian_waypost",
        name_zh: "月牙关驿",
        region: Some(WorldRegionId::QilianWilds),
        x_mm: 124_000,
        z_mm: -40_000,
        is_macro_city_gate: false,
        is_hero_stamp: false,
    },
    WaygraphNode {
        id: 19,
        code: "hub.huashan_foot",
        name_zh: "华山玉泉院",
        region: Some(WorldRegionId::HuashanPrecipice),
        x_mm: -176_000,
        z_mm: 124_000,
        is_macro_city_gate: false,
        is_hero_stamp: false,
    },
    WaygraphNode {
        id: 20,
        code: "hub.emei_foot",
        name_zh: "峨眉报国寺",
        region: Some(WorldRegionId::EmeiCloudSummit),
        x_mm: 176_000,
        z_mm: 124_000,
        is_macro_city_gate: false,
        is_hero_stamp: false,
    },
    WaygraphNode {
        id: 21,
        code: "hub.quanzhou_quay",
        name_zh: "泉州刺桐港",
        region: Some(WorldRegionId::QuanzhouPort),
        x_mm: 52_000,
        z_mm: -146_000,
        is_macro_city_gate: false,
        is_hero_stamp: false,
    },
    WaygraphNode {
        id: 22,
        code: "hub.shaolin_gate",
        name_zh: "嵩山少林 · 塔林山门",
        region: Some(WorldRegionId::SongshanShaolin),
        x_mm: -184_000,
        z_mm: -144_000,
        is_macro_city_gate: false,
        is_hero_stamp: false,
    },
    // --- 12 Countryside Hero Stamp Road Aprons (23..=34) ---
    WaygraphNode {
        id: 23,
        code: "stamp.cuiping_teashed",
        name_zh: "翠屏茶寮 · 南驿外亭",
        region: None,
        x_mm: 4_000,
        z_mm: 312_000,
        is_macro_city_gate: false,
        is_hero_stamp: true,
    },
    WaygraphNode {
        id: 24,
        code: "stamp.xinghuagang_village",
        name_zh: "杏花岗村 · 东驿桑麻",
        region: None,
        x_mm: 336_000,
        z_mm: 12_000,
        is_macro_city_gate: false,
        is_hero_stamp: true,
    },
    WaygraphNode {
        id: 25,
        code: "stamp.gusu_ferry",
        name_zh: "姑苏烟雨渡 · 运河官津",
        region: None,
        x_mm: 32_000,
        z_mm: 468_000,
        is_macro_city_gate: false,
        is_hero_stamp: true,
    },
    WaygraphNode {
        id: 26,
        code: "stamp.xuanling_outer_tomb",
        name_zh: "青城古墓入口 · 苍松石阙",
        region: None,
        x_mm: 396_000,
        z_mm: -132_000,
        is_macro_city_gate: false,
        is_hero_stamp: true,
    },
    WaygraphNode {
        id: 27,
        code: "stamp.bianliang_south_post",
        name_zh: "汴梁南驿 · 官马递铺",
        region: None,
        x_mm: 8_000,
        z_mm: -520_000,
        is_macro_city_gate: false,
        is_hero_stamp: true,
    },
    WaygraphNode {
        id: 28,
        code: "stamp.taohuawu_village",
        name_zh: "桃花坞村 · 江南水乡",
        region: None,
        x_mm: -384_000,
        z_mm: 156_000,
        is_macro_city_gate: false,
        is_hero_stamp: true,
    },
    WaygraphNode {
        id: 29,
        code: "stamp.canglang_ferry",
        name_zh: "沧浪渡口 · 柳岸渔市",
        region: None,
        x_mm: 588_000,
        z_mm: -324_000,
        is_macro_city_gate: false,
        is_hero_stamp: true,
    },
    WaygraphNode {
        id: 30,
        code: "stamp.wudang_foothill_post",
        name_zh: "武当外山驿 · 松风古道",
        region: None,
        x_mm: -548_000,
        z_mm: -480_000,
        is_macro_city_gate: false,
        is_hero_stamp: true,
    },
    WaygraphNode {
        id: 31,
        code: "stamp.hangu_watchpass",
        name_zh: "函谷古关 · 秦岭雄哨",
        region: None,
        x_mm: -912_000,
        z_mm: -298_000,
        is_macro_city_gate: false,
        is_hero_stamp: true,
    },
    WaygraphNode {
        id: 32,
        code: "stamp.mingsha_caravanserai",
        name_zh: "鸣沙西驿 · 驼铃商馆",
        region: None,
        x_mm: 1_056_000,
        z_mm: -204_000,
        is_macro_city_gate: false,
        is_hero_stamp: true,
    },
    WaygraphNode {
        id: 33,
        code: "stamp.taihang_charcoal_hamlet",
        name_zh: "太行炭窑村 · 翠微山居",
        region: None,
        x_mm: -276_000,
        z_mm: -888_000,
        is_macro_city_gate: false,
        is_hero_stamp: true,
    },
    WaygraphNode {
        id: 34,
        code: "stamp.zhongnan_hermit_tomb",
        name_zh: "终南秘窟 · 古道隐陵",
        region: None,
        x_mm: -780_000,
        z_mm: 720_000,
        is_macro_city_gate: false,
        is_hero_stamp: true,
    },
    // --- All 18 Outer Macro City Approach Plaza Gates (`R14–R31`, 35..=52) ---
    WaygraphNode {
        id: 35,
        code: "macro.linan_westlake",
        name_zh: "临安西湖 · 北岸官津",
        region: Some(WorldRegionId::LinanWestLake),
        x_mm: 1_850_000,
        z_mm: 2_124_000, // Dry Northern Bank (`SHORE_Y = 1,500 mm`), clear of lake water & M102 building
        is_macro_city_gate: true,
        is_hero_stamp: false,
    },
    WaygraphNode {
        id: 36,
        code: "macro.chengdu_brocade",
        name_zh: "成都锦官 · 东迎仙桥",
        region: Some(WorldRegionId::ChengduBrocade),
        x_mm: -3_122_000,
        z_mm: 1_650_000,
        is_macro_city_gate: true,
        is_hero_stamp: false,
    },
    WaygraphNode {
        id: 37,
        code: "macro.dunhuang_mogao",
        name_zh: "河西敦煌 · 阳关东驿",
        region: Some(WorldRegionId::DunhuangMogao),
        x_mm: -4_716_000,
        z_mm: -2_100_000,
        is_macro_city_gate: true,
        is_hero_stamp: false,
    },
    WaygraphNode {
        id: 38,
        code: "macro.luoyang_longmen",
        name_zh: "洛阳龙门 · 伊阙北坊",
        region: Some(WorldRegionId::LuoyangLongmen),
        x_mm: -1_388_000,
        z_mm: -1_552_000,
        is_macro_city_gate: true,
        is_hero_stamp: false,
    },
    WaygraphNode {
        id: 39,
        code: "macro.yangzhou_canal",
        name_zh: "扬州二十四桥 · 西津盐埠",
        region: Some(WorldRegionId::YangzhouCanal),
        x_mm: 2_024_000,
        z_mm: 650_000,
        is_macro_city_gate: true,
        is_hero_stamp: false,
    },
    WaygraphNode {
        id: 40,
        code: "macro.yanyun_pass",
        name_zh: "燕云雄关 · 南辕马市",
        region: Some(WorldRegionId::YanyunPass),
        x_mm: -650_000,
        z_mm: -3_820_000,
        is_macro_city_gate: true,
        is_hero_stamp: false,
    },
    WaygraphNode {
        id: 41,
        code: "macro.guangzhou_fanfang",
        name_zh: "广州番坊 · 北门怀圣街",
        region: Some(WorldRegionId::GuangzhouFanfang),
        x_mm: 1_600_000,
        z_mm: 4_520_000,
        is_macro_city_gate: true,
        is_hero_stamp: false,
    },
    WaygraphNode {
        id: 42,
        code: "macro.taishan_ascent",
        name_zh: "东岳泰山 · 红门西阙",
        region: Some(WorldRegionId::TaishanAscent),
        x_mm: 3_318_000,
        z_mm: -1_500_000,
        is_macro_city_gate: true,
        is_hero_stamp: false,
    },
    WaygraphNode {
        id: 43,
        code: "macro.hengshan_yuelu",
        name_zh: "南岳衡山 · 湘水北津",
        region: Some(WorldRegionId::HengshanYuelu),
        x_mm: -400_000,
        z_mm: 3_420_000,
        is_macro_city_gate: true,
        is_hero_stamp: false,
    },
    WaygraphNode {
        id: 44,
        code: "macro.jianmen_pass",
        name_zh: "剑门雄关 · 金牛东隘",
        region: Some(WorldRegionId::JianmenPass),
        x_mm: -3_520_000,
        z_mm: -200_000,
        is_macro_city_gate: true,
        is_hero_stamp: false,
    },
    WaygraphNode {
        id: 45,
        code: "macro.baidi_gorges",
        name_zh: "白帝孤城 · 夔门北驿",
        region: Some(WorldRegionId::BaidiThreeGorges),
        x_mm: -1_782_000,
        z_mm: 2_604_000,
        is_macro_city_gate: true,
        is_hero_stamp: false,
    },
    WaygraphNode {
        id: 46,
        code: "macro.jingdezhen_kiln",
        name_zh: "景德镇御窑 · 昌江西津",
        region: Some(WorldRegionId::JingdezhenKiln),
        x_mm: 3_520_000,
        z_mm: 2_400_000,
        is_macro_city_gate: true,
        is_hero_stamp: false,
    },
    WaygraphNode {
        id: 47,
        code: "macro.wuchang_yellow_crane",
        name_zh: "武昌黄鹤楼 · 江汉北津大道",
        region: Some(WorldRegionId::WuchangYellowCrane),
        x_mm: -400_000,
        z_mm: 1_668_000,
        is_macro_city_gate: true,
        is_hero_stamp: false,
    },
    WaygraphNode {
        id: 48,
        code: "macro.lushan_white_deer",
        name_zh: "庐山白鹿洞 · 五老北坊",
        region: Some(WorldRegionId::LushanWhiteDeer),
        x_mm: 3_334_000,
        z_mm: 4_152_000,
        is_macro_city_gate: true,
        is_hero_stamp: false,
    },
    WaygraphNode {
        id: 49,
        code: "macro.bianhe_canal_lock",
        name_zh: "汴河运河大闸 · 南岸漕埠",
        region: Some(WorldRegionId::BianheCanalLock),
        x_mm: 1_386_000,
        z_mm: -1_552_000,
        is_macro_city_gate: true,
        is_hero_stamp: false,
    },
    WaygraphNode {
        id: 50,
        code: "macro.cangzhou_salt_granary",
        name_zh: "沧州御河盐仓 · 南关盐道",
        region: Some(WorldRegionId::CangzhouSaltGranary),
        x_mm: 1_550_000,
        z_mm: -3_670_000,
        is_macro_city_gate: true,
        is_hero_stamp: false,
    },
    WaygraphNode {
        id: 51,
        code: "macro.luzhou_tea_post",
        name_zh: "庐州茶马驿城 · 西辕茶道",
        region: Some(WorldRegionId::LuzhouTeaPost),
        x_mm: 4_020_000,
        z_mm: 500_000,
        is_macro_city_gate: true,
        is_hero_stamp: false,
    },
    WaygraphNode {
        id: 52,
        code: "macro.zigong_salt_well",
        name_zh: "自贡卓筒盐井 · 东溪盐驿",
        region: Some(WorldRegionId::ZigongSaltWell),
        x_mm: -3_328_000,
        z_mm: 3_556_000,
        is_macro_city_gate: true,
        is_hero_stamp: false,
    },
    // --- West Lake Dry Perimeter Boulevard Nodes (bypassing open lake water `WATER`) ---
    WaygraphNode {
        id: 53,
        code: "linan.ne_shore",
        name_zh: "临安西湖 · 东北湖滨坊",
        region: None,
        x_mm: 1_924_000,
        z_mm: 2_132_000,
        is_macro_city_gate: false,
        is_hero_stamp: false,
    },
    WaygraphNode {
        id: 54,
        code: "linan.se_shore",
        name_zh: "临安西湖 · 东南涌金门",
        region: None,
        x_mm: 1_924_000,
        z_mm: 2_268_000,
        is_macro_city_gate: false,
        is_hero_stamp: false,
    },
    WaygraphNode {
        id: 55,
        code: "linan.south_shore",
        name_zh: "临安西湖 · 南屏官道口",
        region: None,
        x_mm: 1_850_000,
        z_mm: 2_268_000,
        is_macro_city_gate: false,
        is_hero_stamp: false,
    },
];

/// Core-hub internal street & canal-bridge edges (`(u, v)` node pairs).
const CORE_HUB_EDGES: &[(u16, u16)] = &[
    (0, 1),
    (1, 2),
    (2, 3),
    (3, 4),
    (4, 5),
    (5, 6),
    (6, 7),
    // East & West timber bridges across Qinghe canal
    (0, 11),
    (11, 14),
    (14, 9),
    (3, 14),
    (0, 12),
    (12, 10),
    (3, 10),
    // Northern hub trunk & core sub-regions
    (0, 13),
    (13, 17),
    (17, 22),
    (17, 8),
    (0, 21),
    (21, 8),
    (0, 18),
    (18, 9),
    // Southern hub sub-regions
    (4, 15),
    (15, 19),
    (15, 10),
    (4, 16),
    (16, 20),
    (16, 9),
    // Lin'an West Lake dry shore perimeter boulevard (North -> NE -> SE -> South)
    (35, 53),
    (53, 54),
    (54, 55),
];

/// Continent cubic-Hermite spur highway segments connecting the 4 hub gates, 12 stamps, and 18 outer cities.
const CONTINENT_SPUR_EDGES: &[(u16, u16, Option<WorldRegionId>)] = &[
    // --- Southern / Jiangnan / Jingchu / Lingnan Spurs (from SouthGate 7) ---
    (7, 23, Some(WorldRegionId::WuchangYellowCrane)), // SouthGate -> Cuiping Teashed
    (23, 25, Some(WorldRegionId::WuchangYellowCrane)), // Cuiping -> Gusu Ferry
    (25, 47, Some(WorldRegionId::WuchangYellowCrane)), // Gusu Ferry -> R26 Wuchang Yellow Crane (Flagship Odyssey!)
    (47, 43, Some(WorldRegionId::HengshanYuelu)),      // Wuchang -> R22 Hengshan Yuelu
    (47, 45, Some(WorldRegionId::BaidiThreeGorges)),   // Wuchang -> R24 Baidi Three Gorges
    (45, 52, Some(WorldRegionId::ZigongSaltWell)),     // Baidi -> R31 Zigong Salt Well
    (25, 35, Some(WorldRegionId::LinanWestLake)),      // Gusu Ferry -> R14 Lin'an West Lake
    (53, 46, Some(WorldRegionId::JingdezhenKiln)),     // Lin'an NE Shore -> R25 Jingdezhen Kiln
    (54, 48, Some(WorldRegionId::LushanWhiteDeer)),    // Lin'an SE Shore -> R27 Lushan White Deer
    (55, 41, Some(WorldRegionId::GuangzhouFanfang)), // Lin'an South Shore -> R20 Guangzhou Fanfang
    (43, 41, Some(WorldRegionId::GuangzhouFanfang)), // Hengshan Yuelu -> R20 Guangzhou Lingnan Road
    (47, 35, Some(WorldRegionId::LinanWestLake)),    // Jingchu-Liangzhe cross-corridor
    // --- Eastern / Huainan / Taishan / Grand Canal Spurs (from EastGate 9) ---
    (9, 24, Some(WorldRegionId::YangzhouCanal)), // EastGate -> Xinghuagang Village
    (24, 26, Some(WorldRegionId::BianheCanalLock)), // Xinghuagang -> Xuanling Tomb
    (26, 29, Some(WorldRegionId::BianheCanalLock)), // Xuanling -> Canglang Ferry
    (29, 49, Some(WorldRegionId::BianheCanalLock)), // Canglang -> R28 Bianhe Canal Lock
    (49, 50, Some(WorldRegionId::CangzhouSaltGranary)), // Bianhe -> R29 Cangzhou Salt Granary
    (29, 32, Some(WorldRegionId::TaishanAscent)), // Canglang -> Mingsha Post
    (32, 42, Some(WorldRegionId::TaishanAscent)), // Mingsha -> R21 Taishan Ascent
    (49, 42, Some(WorldRegionId::TaishanAscent)), // Bianhe -> R21 Taishan Ascent
    (24, 39, Some(WorldRegionId::YangzhouCanal)), // Xinghuagang -> R18 Yangzhou Canal
    (32, 39, Some(WorldRegionId::YangzhouCanal)), // Mingsha -> R18 Yangzhou Canal
    (39, 51, Some(WorldRegionId::LuzhouTeaPost)), // Yangzhou -> R30 Luzhou Tea Post
    (39, 35, Some(WorldRegionId::LinanWestLake)), // Grand Canal Yangzhou -> Lin'an
    // --- Northern / Central Plains / Yanyun Spurs (from NorthGate 8) ---
    (8, 27, Some(WorldRegionId::YanyunPass)), // NorthGate -> Bianliang South Post
    (27, 30, Some(WorldRegionId::LuoyangLongmen)), // Bianliang Post -> Wudang Foothill Post
    (30, 38, Some(WorldRegionId::LuoyangLongmen)), // Wudang Post -> R17 Luoyang Longmen
    (27, 33, Some(WorldRegionId::YanyunPass)), // Bianliang Post -> Taihang Hamlet
    (33, 40, Some(WorldRegionId::YanyunPass)), // Taihang -> R19 Yanyun Pass
    // --- Western / Shu Road / Hexi Silk Road Spurs (from WestGate 10) ---
    (10, 28, Some(WorldRegionId::ChengduBrocade)), // WestGate -> Taohuawu Village
    (28, 34, Some(WorldRegionId::ChengduBrocade)), // Taohuawu -> Zhongnan Hermit Tomb
    (34, 36, Some(WorldRegionId::ChengduBrocade)), // Zhongnan -> R15 Chengdu Brocade
    (36, 52, Some(WorldRegionId::ZigongSaltWell)), // Chengdu -> R31 Zigong Salt Well
    (36, 45, Some(WorldRegionId::BaidiThreeGorges)), // Chengdu -> R24 Baidi Three Gorges
    (10, 31, Some(WorldRegionId::JianmenPass)),    // WestGate -> Hangu Watchpass
    (30, 31, Some(WorldRegionId::JianmenPass)),    // Wudang Post -> Hangu Watchpass
    (31, 44, Some(WorldRegionId::JianmenPass)),    // Hangu -> R23 Jianmen Pass
    (44, 36, Some(WorldRegionId::ChengduBrocade)), // Jianmen -> Chengdu Shu Road
    (31, 37, Some(WorldRegionId::DunhuangMogao)),  // Hangu -> R16 Dunhuang Mogao
];

#[inline]
fn hermite_point(p0: [f32; 2], m0: [f32; 2], p1: [f32; 2], m1: [f32; 2], u: f32) -> [f32; 2] {
    let u2 = u * u;
    let u3 = u2 * u;
    let h00 = 2.0 * u3 - 3.0 * u2 + 1.0;
    let h10 = u3 - 2.0 * u2 + u;
    let h01 = -2.0 * u3 + 3.0 * u2;
    let h11 = u3 - u2;
    [
        h00 * p0[0] + h10 * m0[0] + h01 * p1[0] + h11 * m1[0],
        h00 * p0[1] + h10 * m0[1] + h01 * p1[1] + h11 * m1[1],
    ]
}

#[inline]
fn smoothstep_f32(edge0: f32, edge1: f32, x: f32) -> f32 {
    let t = ((x - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

#[inline]
fn spatial_bucket_coords(x_m: f32, z_m: f32) -> Option<(usize, usize)> {
    let bx = (x_m / SPATIAL_CELL_M).floor() as i32 + SPATIAL_HALF_CELLS;
    let bz = (z_m / SPATIAL_CELL_M).floor() as i32 + SPATIAL_HALF_CELLS;
    if bx >= 0 && bx < SPATIAL_GRID_W as i32 && bz >= 0 && bz < SPATIAL_GRID_W as i32 {
        Some((bx as usize, bz as usize))
    } else {
        None
    }
}

#[inline]
fn yaw_rad_to_u16(yaw_rad: f32) -> u16 {
    let tau = std::f32::consts::TAU;
    let wrapped = yaw_rad.rem_euclid(tau);
    ((wrapped / tau) * 65_536.0).round() as u16
}

/// Returns locked highway elevation (`0.0 m` across the Core Hub seam, or exact `pad_h` across each
/// outer macro city's plateau + `10 m` outer rim — using Chebyshev distance for `LinanWestLake`'s
/// square `linan::SITE` so highways grade down to `1.5 m` before crossing `linan::SITE`!).
#[inline]
fn pinned_pad_or_hub_elev(x_m: f32, z_m: f32) -> Option<f32> {
    if x_m.abs().max(z_m.abs()) <= HERO_HUB_HALF_M as f32 + 6.0 {
        return Some(0.0);
    }
    for stamp in crate::continent_pcg::SONG_HERO_STAMPS {
        if stamp.kind == crate::continent_pcg::StampKind::MacroExpansionRegion {
            let dx = (x_m - stamp.center_x_m).abs();
            let dz = (z_m - stamp.center_z_m).abs();
            let d = if stamp.id == "stamp.wave1_linan_westlake" {
                dx.max(dz)
            } else {
                dx.hypot(dz)
            };
            if d <= stamp.plateau_radius_m + 12.0 {
                return macro_expansion_pad_elev(stamp.center_x_m, stamp.center_z_m);
            }
        }
    }
    None
}

impl ContinentWaygraph {
    /// Compiles the deterministic continent highway network, longitudinal grade relaxation,
    /// and stone-arch river-gorge bridges for `seed`.
    pub fn compile_for_seed(seed: u64) -> Self {
        let nodes = CANONICAL_NODES.to_vec();
        let mut adj: Vec<Vec<(u16, i64, Option<u16>)>> = vec![Vec::new(); nodes.len()];

        // 1. Add core-hub internal edges
        for &(u, v) in CORE_HUB_EDGES {
            let nu = &nodes[u as usize];
            let nv = &nodes[v as usize];
            let dx = i64::from(nv.x_mm - nu.x_mm);
            let dz = i64::from(nv.z_mm - nu.z_mm);
            let dist = isqrt_u64((dx * dx + dz * dz) as u64) as i64;
            adj[u as usize].push((v, dist, None));
            adj[v as usize].push((u, dist, None));
        }

        // 2. Compute smooth cardinal/chord node tangents so cubic-Hermite spurs meet C1-smoothly
        let mut node_dir = vec![[0.0f32, 0.0f32]; nodes.len()];
        node_dir[7] = [0.0, 1.0]; // SouthHubGate exits +Z
        node_dir[8] = [0.0, -1.0]; // NorthHubGate exits -Z
        node_dir[9] = [1.0, 0.0]; // EastHubGate exits +X
        node_dir[10] = [-1.0, 0.0]; // WestHubGate exits -X

        for &(u, v, _) in CONTINENT_SPUR_EDGES {
            let nu = &nodes[u as usize];
            let nv = &nodes[v as usize];
            let dx = (nv.x_mm - nu.x_mm) as f32 * 0.001;
            let dz = (nv.z_mm - nu.z_mm) as f32 * 0.001;
            let len = dx.hypot(dz).max(1.0);
            let ux = dx / len;
            let uz = dz / len;
            if u > 10 {
                node_dir[u as usize][0] += ux;
                node_dir[u as usize][1] += uz;
            }
            if v > 10 {
                node_dir[v as usize][0] += ux;
                node_dir[v as usize][1] += uz;
            }
        }
        for d in &mut node_dir {
            let l = d[0].hypot(d[1]);
            if l > 1e-4 {
                d[0] /= l;
                d[1] /= l;
            }
        }

        let mut spurs = Vec::with_capacity(CONTINENT_SPUR_EDGES.len());
        let mut spur_polylines_mm = Vec::with_capacity(CONTINENT_SPUR_EDGES.len());
        let mut segments = Vec::new();
        let mut bridges = Vec::new();
        let mut buckets: Vec<Vec<u32>> = vec![Vec::new(); SPATIAL_GRID_W * SPATIAL_GRID_W];

        for (spur_idx, &(u, v, target_reg)) in CONTINENT_SPUR_EDGES.iter().enumerate() {
            let spur_id = spur_idx as u16;
            spurs.push(HighwaySpurDef {
                id: spur_id,
                from_node: u,
                to_node: v,
                target_region: target_reg,
            });

            let nu = &nodes[u as usize];
            let nv = &nodes[v as usize];
            let p0 = [nu.x_mm as f32 * 0.001, nu.z_mm as f32 * 0.001];
            let p1 = [nv.x_mm as f32 * 0.001, nv.z_mm as f32 * 0.001];
            let chord_dx = p1[0] - p0[0];
            let chord_dz = p1[1] - p0[1];
            let chord_len = chord_dx.hypot(chord_dz).max(1.0);
            let chord_ux = chord_dx / chord_len;
            let chord_uz = chord_dz / chord_len;

            // Blend node tangent with chord direction (gentle 0.28 tension -> zero S-curve loops!)
            let dir0 = if node_dir[u as usize][0].hypot(node_dir[u as usize][1]) > 0.1
                && (node_dir[u as usize][0] * chord_ux + node_dir[u as usize][1] * chord_uz) > 0.15
            {
                let bx = node_dir[u as usize][0] * 0.55 + chord_ux * 0.45;
                let bz = node_dir[u as usize][1] * 0.55 + chord_uz * 0.45;
                let bl = bx.hypot(bz).max(1e-4);
                [bx / bl, bz / bl]
            } else {
                [chord_ux, chord_uz]
            };
            let dir1 = if node_dir[v as usize][0].hypot(node_dir[v as usize][1]) > 0.1
                && (node_dir[v as usize][0] * chord_ux + node_dir[v as usize][1] * chord_uz) > 0.15
            {
                let bx = node_dir[v as usize][0] * 0.55 + chord_ux * 0.45;
                let bz = node_dir[v as usize][1] * 0.55 + chord_uz * 0.45;
                let bl = bx.hypot(bz).max(1e-4);
                [bx / bl, bz / bl]
            } else {
                [chord_ux, chord_uz]
            };

            let tangent_scale = chord_len * 0.30;
            let m0 = [dir0[0] * tangent_scale, dir0[1] * tangent_scale];
            let m1 = [dir1[0] * tangent_scale, dir1[1] * tangent_scale];

            // Subdivide at ~8 m intervals for fine river-crossing & grade relaxation accuracy
            let n_steps = ((chord_len / 8.0).ceil() as usize).max(4);
            let mut pts_xz: Vec<[f32; 2]> = Vec::with_capacity(n_steps + 1);
            let mut pts_y: Vec<f32> = Vec::with_capacity(n_steps + 1);
            let mut pts_pinned: Vec<Option<f32>> = Vec::with_capacity(n_steps + 1);
            let mut pts_water: Vec<bool> = Vec::with_capacity(n_steps + 1);

            for step in 0..=n_steps {
                let t = step as f32 / n_steps as f32;
                let pt = hermite_point(p0, m0, p1, m1, t);
                pts_xz.push(pt);

                let max_abs = pt[0].abs().max(pt[1].abs());
                let pinned = pinned_pad_or_hub_elev(pt[0], pt[1]);
                pts_pinned.push(pinned);

                if let Some(py) = pinned {
                    pts_y.push(py);
                    let in_exact_pad = max_abs <= HERO_HUB_HALF_M as f32
                        || macro_expansion_pad_elev(pt[0], pt[1]).is_some()
                        || crate::linan::SITE.contains(
                            (pt[0] * 1_000.0).round() as i32,
                            (pt[1] * 1_000.0).round() as i32,
                        );
                    let geo_w = if in_exact_pad {
                        false
                    } else {
                        sample_song_macro_geology(seed, pt[0].round() as i32, pt[1].round() as i32)
                            .is_water
                    };
                    pts_water.push(geo_w);
                } else {
                    let geo =
                        sample_song_macro_geology(seed, pt[0].round() as i32, pt[1].round() as i32);
                    let sighted =
                        apply_parted_sightline_corridors(pt[0], pt[1], geo.elevation_m.max(0.0));
                    // Target gentle valley roadbed height, lifted >= 2.6 m across incised river channels
                    let base_h = if geo.is_water {
                        2.75
                    } else {
                        (sighted.min(24.0) * 0.58 + 0.35).max(0.4)
                    };
                    let seam_t = smoothstep_f32(
                        HERO_HUB_HALF_M as f32,
                        HERO_HUB_HALF_M as f32 + 44.0,
                        max_abs,
                    );
                    pts_y.push(base_h * seam_t);
                    pts_water.push(geo.is_water && max_abs > HERO_HUB_HALF_M as f32 + 20.0);
                }
            }

            // Forward + backward longitudinal slope relaxation (`|dy/ds| <= 0.125` => `<= 7.13 deg`)
            let relax_pass = |pts_y: &mut [f32]| {
                for i in 0..=n_steps {
                    if let Some(py) = pts_pinned[i] {
                        pts_y[i] = py;
                    }
                }
                for i in 1..=n_steps {
                    if let Some(py) = pts_pinned[i] {
                        pts_y[i] = py;
                    } else {
                        let ds = (pts_xz[i][0] - pts_xz[i - 1][0])
                            .hypot(pts_xz[i][1] - pts_xz[i - 1][1])
                            .max(0.5);
                        let max_dy = ds * MAX_HIGHWAY_LONGITUDINAL_SLOPE;
                        pts_y[i] = pts_y[i].clamp(pts_y[i - 1] - max_dy, pts_y[i - 1] + max_dy);
                    }
                }
                for i in (0..n_steps).rev() {
                    if let Some(py) = pts_pinned[i] {
                        pts_y[i] = py;
                    } else {
                        let ds = (pts_xz[i + 1][0] - pts_xz[i][0])
                            .hypot(pts_xz[i + 1][1] - pts_xz[i][1])
                            .max(0.5);
                        let max_dy = ds * MAX_HIGHWAY_LONGITUDINAL_SLOPE;
                        pts_y[i] = pts_y[i].clamp(pts_y[i + 1] - max_dy, pts_y[i + 1] + max_dy);
                    }
                }
            };

            for _ in 0..4 {
                relax_pass(&mut pts_y);
            }
            // Ensure wilderness water crossings stand >= 2.55 m above river level, then re-relax smoothly
            for i in 0..=n_steps {
                if pts_water[i] && pts_pinned[i].is_none() && pts_y[i] < 2.55 {
                    pts_y[i] = 2.55;
                }
            }
            relax_pass(&mut pts_y);

            // 3. Detect incised `is_water` intervals and emit stone-arch `ContinentBridgeSpan`s
            // Merge adjacent water steps separated by <= 2 dry steps (`<= 16 m`)
            let mut bridged_mask = pts_water.clone();
            for i in 1..n_steps {
                if !bridged_mask[i] && bridged_mask[i - 1] && bridged_mask[i + 1] {
                    bridged_mask[i] = true;
                }
            }
            let bridge_region = target_reg.unwrap_or(WorldRegionId::QingheTown);
            let mut idx = 0usize;
            while idx <= n_steps {
                if !bridged_mask[idx] {
                    idx += 1;
                    continue;
                }
                let run_start = idx;
                while idx <= n_steps && bridged_mask[idx] {
                    idx += 1;
                }
                let run_end = idx - 1;
                // Pad by 1 step onto dry banks; subdivide multi-arch spans > 10 steps (~80 m)
                let pad_s = run_start.saturating_sub(1);
                let pad_e = (run_end + 1).min(n_steps);
                let total_steps = (pad_e - pad_s).max(2);
                let chunk_steps = 9usize; // ~72 m max per stone-arch span
                let mut cur_s = pad_s;
                while cur_s < pad_e {
                    let cur_e = (cur_s + chunk_steps).min(pad_e);
                    if cur_e > cur_s {
                        let a = pts_xz[cur_s];
                        let b = pts_xz[cur_e];
                        let sdx = b[0] - a[0];
                        let sdz = b[1] - a[1];
                        let slen_m = sdx.hypot(sdz);
                        if slen_m >= 6.0 {
                            let ux_bps = ((sdx / slen_m) * 10_000.0).round() as i32;
                            let uz_bps = ((sdz / slen_m) * 10_000.0).round() as i32;
                            let start_y_mm = (pts_y[cur_s] * 1_000.0).round() as i32;
                            let end_y_mm = (pts_y[cur_e] * 1_000.0).round() as i32;
                            let crown_mm = ((slen_m * 18.0).clamp(180.0, 820.0).min(slen_m * 20.0))
                                .round() as i32;
                            let bid = bridges.len() as u16;
                            bridges.push(ContinentBridgeSpan {
                                id: bid,
                                spur_id,
                                target_region: bridge_region,
                                start_x_mm: (a[0] * 1_000.0).round() as i32,
                                start_z_mm: (a[1] * 1_000.0).round() as i32,
                                end_x_mm: (b[0] * 1_000.0).round() as i32,
                                end_z_mm: (b[1] * 1_000.0).round() as i32,
                                center_x_mm: ((a[0] + b[0]) * 500.0).round() as i32,
                                center_z_mm: ((a[1] + b[1]) * 500.0).round() as i32,
                                dir_x_bps: ux_bps,
                                dir_z_bps: uz_bps,
                                length_mm: (slen_m * 1_000.0).round() as i32,
                                half_width_mm: 6_200,
                                ramp_mm: 10_000,
                                abutment_y_mm: start_y_mm,
                                end_abutment_y_mm: end_y_mm,
                                crown_rise_mm: crown_mm,
                                yaw_u16: yaw_rad_to_u16(sdz.atan2(sdx)),
                            });
                        }
                    }
                    if total_steps <= chunk_steps {
                        break;
                    }
                    cur_s = cur_e;
                }
            }

            // 4. Register polyline segments into the 128 m spatial bucket grid + macro adjacency
            let mut poly_mm = Vec::with_capacity(n_steps + 1);
            let mut arc_mm: i64 = 0;
            for i in 0..=n_steps {
                let xm = (pts_xz[i][0] * 1_000.0).round() as i32;
                let zm = (pts_xz[i][1] * 1_000.0).round() as i32;
                poly_mm.push((xm, zm));
                if i > 0 {
                    let dx = i64::from(xm - poly_mm[i - 1].0);
                    let dz = i64::from(zm - poly_mm[i - 1].1);
                    arc_mm += isqrt_u64((dx * dx + dz * dz) as u64) as i64;

                    let ax = pts_xz[i - 1][0];
                    let az = pts_xz[i - 1][1];
                    let bx = pts_xz[i][0];
                    let bz = pts_xz[i][1];
                    let yaw = (bz - az).atan2(bx - ax);
                    let seg_idx = segments.len() as u32;
                    segments.push(PolySegment {
                        spur_id,
                        ax,
                        az,
                        ay: pts_y[i - 1],
                        bx,
                        bz,
                        by: pts_y[i],
                        yaw_rad: yaw,
                        over_bridge: bridged_mask[i - 1] || bridged_mask[i],
                    });

                    // Insert into every spatial bucket overlapping segment AABB padded by 36 m
                    let pad = 36.0f32;
                    let min_bx =
                        (((ax.min(bx) - pad) / SPATIAL_CELL_M).floor() as i32 + SPATIAL_HALF_CELLS)
                            .clamp(0, SPATIAL_GRID_W as i32 - 1) as usize;
                    let max_bx =
                        (((ax.max(bx) + pad) / SPATIAL_CELL_M).floor() as i32 + SPATIAL_HALF_CELLS)
                            .clamp(0, SPATIAL_GRID_W as i32 - 1) as usize;
                    let min_bz =
                        (((az.min(bz) - pad) / SPATIAL_CELL_M).floor() as i32 + SPATIAL_HALF_CELLS)
                            .clamp(0, SPATIAL_GRID_W as i32 - 1) as usize;
                    let max_bz =
                        (((az.max(bz) + pad) / SPATIAL_CELL_M).floor() as i32 + SPATIAL_HALF_CELLS)
                            .clamp(0, SPATIAL_GRID_W as i32 - 1) as usize;
                    for gbz in min_bz..=max_bz {
                        for gbx in min_bx..=max_bx {
                            buckets[gbz * SPATIAL_GRID_W + gbx].push(seg_idx);
                        }
                    }
                }
            }
            spur_polylines_mm.push(poly_mm);
            adj[u as usize].push((v, arc_mm, Some(spur_id)));
            adj[v as usize].push((u, arc_mm, Some(spur_id)));
        }

        Self {
            nodes,
            spurs,
            bridges,
            adj,
            spur_polylines_mm,
            segments,
            buckets,
        }
    }

    /// $O(1)$ spatial-grid query returning distance, tangent angle, and pre-relaxed target elevation
    /// to the nearest continent spur highway within `36 m`.
    #[inline]
    pub fn sample_spur(&self, x_m: f32, z_m: f32) -> Option<SpurRoadSample> {
        let (bx, bz) = spatial_bucket_coords(x_m, z_m)?;
        let cell = &self.buckets[bz * SPATIAL_GRID_W + bx];
        if cell.is_empty() {
            return None;
        }
        let mut best_d2 = 36.0f32 * 36.0f32;
        let mut best: Option<SpurRoadSample> = None;
        for &seg_idx in cell {
            let s = &self.segments[seg_idx as usize];
            let vx = s.bx - s.ax;
            let vz = s.bz - s.az;
            let len2 = vx * vx + vz * vz;
            let t = if len2 > 1e-5 {
                (((x_m - s.ax) * vx + (z_m - s.az) * vz) / len2).clamp(0.0, 1.0)
            } else {
                0.0
            };
            let qx = s.ax + vx * t;
            let qz = s.az + vz * t;
            let dx = x_m - qx;
            let dz = z_m - qz;
            let d2 = dx * dx + dz * dz;
            if d2 < best_d2 {
                best_d2 = d2;
                best = Some(SpurRoadSample {
                    spur_id: s.spur_id,
                    dist_m: d2.sqrt(),
                    closest_x_m: qx,
                    closest_z_m: qz,
                    yaw_rad: s.yaw_rad,
                    target_elev_m: s.ay + (s.by - s.ay) * t,
                    over_bridge: s.over_bridge,
                });
            }
        }
        best
    }

    /// Returns the canonical arrival `WaygraphNode` id for `region`.
    pub fn destination_node_for_region(&self, region: WorldRegionId) -> u16 {
        for n in &self.nodes {
            if n.region == Some(region) {
                return n.id;
            }
        }
        0
    }
}

static CANONICAL_WAYGRAPH: OnceLock<ContinentWaygraph> = OnceLock::new();

/// Returns the canonical compiled `ContinentWaygraph` (`seed = 42`).
#[inline]
pub fn continent_waygraph() -> &'static ContinentWaygraph {
    CANONICAL_WAYGRAPH.get_or_init(|| ContinentWaygraph::compile_for_seed(42))
}

/// Returns the deterministic stone-arch river-gorge bridges across all continent spur highways (`seed = 42`).
#[inline]
pub fn continent_highway_bridges() -> &'static [ContinentBridgeSpan] {
    &continent_waygraph().bridges
}

/// Generates deterministic stone-arch river-gorge highway bridges for an arbitrary world `seed`.
pub fn continent_highway_bridges_for_seed(seed: u64) -> Vec<ContinentBridgeSpan> {
    if seed == 42 {
        return continent_highway_bridges().to_vec();
    }
    ContinentWaygraph::compile_for_seed(seed).bridges
}

/// Queries the nearest continent spur highway within `36 m` (`O(1)` spatial grid lookup).
#[inline]
pub fn sample_spur_road(x_m: f32, z_m: f32) -> Option<SpurRoadSample> {
    continent_waygraph().sample_spur(x_m, z_m)
}

// =============================================================================
// 2. Parted Horizon Sightline Corridors (`B2` — Unobstructed 1.78 km Wuchang Vista & 18-City Cones)
// =============================================================================

#[inline]
fn point_to_segment_dist_and_t(px: f32, pz: f32, ax: f32, az: f32, bx: f32, bz: f32) -> (f32, f32) {
    let vx = bx - ax;
    let vz = bz - az;
    let len2 = vx * vx + vz * vz;
    if len2 <= 1e-5 {
        return ((px - ax).hypot(pz - az), 0.0);
    }
    let t = (((px - ax) * vx + (pz - az) * vz) / len2).clamp(0.0, 1.0);
    let qx = ax + vx * t;
    let qz = az + vz * t;
    ((px - qx).hypot(pz - qz), t)
}

/// Parts intervening karst/mesa ridges along long-horizon monument sightline corridors while
/// leaving flanking mountains at full height to frame the *shan-shui* skyline.
#[inline]
pub fn apply_parted_sightline_corridors(x_m: f32, z_m: f32, mut elev: f32) -> f32 {
    // 1. Flagship Southern Horizon Odyssey Corridor (`江汉通明视廊`):
    //    Guarantees 100% unobstructed 3D sightlines from Qinghe Hongqiao `(-4.4, 15.7)`,
    //    Suzhou `(0, 158)`, `翠屏茶寮 (12, 312)`, and `姑苏烟雨渡 (44, 468)` all the way to
    //    `R26 WuchangYellowCrane (-400, 1750)` (pad `8.4 m`, spire `+34.0 m`), while preserving
    //    60–150 m Jiangnan karst peaks outside `±245 m` to frame the valley!
    if (240.0..=1_685.0).contains(&z_m) && (-680.0..=320.0).contains(&x_m) {
        let (d_hongqiao, t1) = point_to_segment_dist_and_t(x_m, z_m, -4.4, 15.7, -400.0, 1_750.0);
        let (d_suzhou, ts) = point_to_segment_dist_and_t(x_m, z_m, 0.0, 158.0, -400.0, 1_750.0);
        let (d_cuiping, t2) = point_to_segment_dist_and_t(x_m, z_m, 12.0, 312.0, -400.0, 1_750.0);
        let (d_gusu, t3) = point_to_segment_dist_and_t(x_m, z_m, 44.0, 468.0, -400.0, 1_750.0);

        let (mut min_d, mut t_ray) = (d_hongqiao, t1);
        if d_suzhou < min_d {
            min_d = d_suzhou;
            t_ray = 0.08 + 0.92 * ts;
        }
        if d_cuiping < min_d {
            min_d = d_cuiping;
            t_ray = 0.17 + 0.83 * t2;
        }
        if d_gusu < min_d {
            min_d = d_gusu;
            t_ray = 0.26 + 0.74 * t3;
        }

        let inner_w = 78.0 + 36.0 * t_ray;
        let outer_w = 248.0;
        if min_d < outer_w {
            let valley_w = 1.0 - smoothstep_f32(inner_w, outer_w, min_d);
            // Gentle alluvial river-valley floor rising `0.8 m -> 7.6 m` toward Wuchang's `8.4 m` bluff
            let sight_cap = 0.8 + 6.8 * t_ray;
            if elev > sight_cap {
                let capped = sight_cap + (elev - sight_cap) * 0.03;
                elev = elev * (1.0 - valley_w) + capped * valley_w;
            }
        }
    }

    // 2. Approach Vista Cones for all 18 Outer Macro Cities (`1.15 km` skyline reveal along each city's approach!)
    for node in CANONICAL_NODES.iter().filter(|n| n.is_macro_city_gate) {
        let gx = node.x_mm as f32 * 0.001;
        let gz = node.z_mm as f32 * 0.001;
        let dx = x_m - gx;
        let dz = z_m - gz;
        // Fast bounding-box reject (`1,200 m`)
        if dx.abs() > 1_200.0 || dz.abs() > 1_200.0 {
            continue;
        }
        // Cone axis points from city gate toward the Hub origin `(0, 0)`
        let len_to_hub = gx.hypot(gz).max(1.0);
        let ax_x = gx - (gx / len_to_hub) * 1_150.0;
        let ax_z = gz - (gz / len_to_hub) * 1_150.0;
        let (lat_d, t_seg) = point_to_segment_dist_and_t(x_m, z_m, ax_x, ax_z, gx, gz);
        if t_seg > 0.0 && t_seg < 1.0 && lat_d < 185.0 {
            let dist_out = (1.0 - t_seg) * 1_150.0;
            let cone_w = 1.0 - smoothstep_f32(54.0, 185.0, lat_d);
            let pad_h = macro_expansion_pad_elev(gx, gz).unwrap_or(4.5);
            let cap_h = pad_h + 4.0 + dist_out * 0.016;
            if elev > cap_h {
                let parted = cap_h + (elev - cap_h) * 0.14;
                elev = elev * (1.0 - cone_w) + parted * cone_w;
            }
        }
    }

    elev
}

// =============================================================================
// 3. Hierarchical Pure-Integer Long-Horizon Landmark Pathfinder (`B8`)
// =============================================================================

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct MacroOpenState {
    f_cost: i64,
    g_cost: i64,
    node: u16,
}

impl Ord for MacroOpenState {
    fn cmp(&self, other: &Self) -> Ordering {
        other
            .f_cost
            .cmp(&self.f_cost)
            .then_with(|| other.g_cost.cmp(&self.g_cost))
            .then_with(|| other.node.cmp(&self.node))
    }
}

impl PartialOrd for MacroOpenState {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct GridOpenState {
    f_cost: i64,
    g_cost: i64,
    gx: i32,
    gz: i32,
}

impl Ord for GridOpenState {
    fn cmp(&self, other: &Self) -> Ordering {
        other
            .f_cost
            .cmp(&self.f_cost)
            .then_with(|| other.g_cost.cmp(&self.g_cost))
            .then_with(|| other.gx.cmp(&self.gx))
            .then_with(|| other.gz.cmp(&self.gz))
    }
}

impl PartialOrd for GridOpenState {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

#[inline]
fn octile_dist_mm(ax: i32, az: i32, bx: i32, bz: i32) -> i64 {
    let dx = i64::from(ax - bx).abs();
    let dz = i64::from(az - bz).abs();
    let hi = dx.max(dz);
    let lo = dx.min(dz);
    hi + (lo * 414) / 1_000
}

#[inline]
fn exact_dist_mm(a: (i32, i32), b: (i32, i32)) -> i64 {
    let dx = i64::from(b.0 - a.0);
    let dz = i64::from(b.1 - a.1);
    isqrt_u64((dx * dx + dz * dz) as u64) as i64
}

/// Checks whether `(x_mm, z_mm)` is walkable/rideable on foot or warhorse (`radius = 340 mm`).
fn is_grid_cell_walkable(
    scene: &SettlementScene,
    bridges: &[ContinentBridgeSpan],
    x_mm: i32,
    z_mm: i32,
) -> (bool, Option<u16>) {
    let limit = scene.continent_half_extent_mm - 1_000;
    if x_mm.abs() > limit || z_mm.abs() > limit {
        return (false, None);
    }

    // West Lake water check: allow only dry banks, causeway, pier, forecourt, terrace
    if crate::linan::SITE.contains(x_mm, z_mm) {
        return (crate::linan::support(x_mm, z_mm).is_some(), None);
    }

    // Continent stone-arch bridge check
    for b in bridges {
        if b.covers_walkable_mm(x_mm, z_mm, 340) {
            return (true, Some(b.id));
        }
    }

    // Inside Core Hub (`±248 m`), verify collision displacement == 0
    let mut tx = x_mm;
    let mut tz = z_mm;
    scene.resolve_circle_collision_at_floor(&mut tx, &mut tz, 340, true, 0, None);
    if (tx - x_mm).abs() > 80 || (tz - z_mm).abs() > 80 {
        return (false, None);
    }

    (true, None)
}

type LocalGridLeg = (Vec<(i32, i32)>, Vec<bool>, BTreeSet<u16>);
type GridBacklink = ((i32, i32), bool, Option<u16>);

/// Runs bounded pure-integer `4_000 mm`-grid A* between `start_mm` and `goal_mm`.
/// Returns `(waypoints_mm, step_vault_flags, crossed_bridge_ids)`.
fn local_grid_astar_segment(
    scene: &SettlementScene,
    bridges: &[ContinentBridgeSpan],
    start_mm: (i32, i32),
    goal_mm: (i32, i32),
    corridor_pad_cells: i32,
    max_expansions: usize,
) -> Option<LocalGridLeg> {
    let sgx = (start_mm.0 + LOCAL_GRID_MM / 2).div_euclid(LOCAL_GRID_MM);
    let sgz = (start_mm.1 + LOCAL_GRID_MM / 2).div_euclid(LOCAL_GRID_MM);
    let ggx = (goal_mm.0 + LOCAL_GRID_MM / 2).div_euclid(LOCAL_GRID_MM);
    let ggz = (goal_mm.1 + LOCAL_GRID_MM / 2).div_euclid(LOCAL_GRID_MM);

    if (sgx, sgz) == (ggx, ggz) {
        return Some((vec![start_mm, goal_mm], vec![false], BTreeSet::new()));
    }

    let min_gx = sgx.min(ggx) - corridor_pad_cells;
    let max_gx = sgx.max(ggx) + corridor_pad_cells;
    let min_gz = sgz.min(ggz) - corridor_pad_cells;
    let max_gz = sgz.max(ggz) + corridor_pad_cells;

    let mut open = BinaryHeap::new();
    let mut g_scores: BTreeMap<(i32, i32), i64> = BTreeMap::new();
    let mut came_from: BTreeMap<(i32, i32), GridBacklink> = BTreeMap::new();

    g_scores.insert((sgx, sgz), 0);
    open.push(GridOpenState {
        f_cost: octile_dist_mm(
            sgx * LOCAL_GRID_MM,
            sgz * LOCAL_GRID_MM,
            ggx * LOCAL_GRID_MM,
            ggz * LOCAL_GRID_MM,
        ),
        g_cost: 0,
        gx: sgx,
        gz: sgz,
    });

    let dirs: [(i32, i32, i64); 8] = [
        (1, 0, CARDINAL_COST_MM),
        (-1, 0, CARDINAL_COST_MM),
        (0, 1, CARDINAL_COST_MM),
        (0, -1, CARDINAL_COST_MM),
        (1, 1, DIAGONAL_COST_MM),
        (1, -1, DIAGONAL_COST_MM),
        (-1, 1, DIAGONAL_COST_MM),
        (-1, -1, DIAGONAL_COST_MM),
    ];

    let mut expansions = 0usize;
    let mut best_fallback = (sgx, sgz);
    let mut best_fallback_h = i64::MAX;

    while let Some(curr) = open.pop() {
        if (curr.gx, curr.gz) == (ggx, ggz) {
            break;
        }
        if let Some(&best_g) = g_scores.get(&(curr.gx, curr.gz))
            && curr.g_cost > best_g
        {
            continue;
        }
        expansions += 1;
        if expansions > max_expansions {
            break;
        }

        let cx_mm = curr.gx * LOCAL_GRID_MM;
        let cz_mm = curr.gz * LOCAL_GRID_MM;
        let cur_h = scene.ground_height_mm(cx_mm, cz_mm);

        let h_to_goal = octile_dist_mm(cx_mm, cz_mm, ggx * LOCAL_GRID_MM, ggz * LOCAL_GRID_MM);
        if h_to_goal < best_fallback_h {
            best_fallback_h = h_to_goal;
            best_fallback = (curr.gx, curr.gz);
        }

        for &(dx, dz, step_len_mm) in &dirs {
            let ngx = curr.gx + dx;
            let ngz = curr.gz + dz;
            if ngx < min_gx || ngx > max_gx || ngz < min_gz || ngz > max_gz {
                continue;
            }
            let nx_mm = ngx * LOCAL_GRID_MM;
            let nz_mm = ngz * LOCAL_GRID_MM;

            // Always allow stepping onto the exact goal cell if goal itself is valid
            let (walkable, bridge_id) = if (ngx, ngz) == (ggx, ggz) {
                (true, None)
            } else {
                is_grid_cell_walkable(scene, bridges, nx_mm, nz_mm)
            };
            if !walkable {
                continue;
            }

            let next_h = scene.ground_height_mm(nx_mm, nz_mm);
            let dh = (next_h - cur_h).abs();
            let dh_i64 = i64::from(dh);

            let (slope_penalty, is_vault) = if dh_i64 * 1_000 <= step_len_mm * 195 {
                // Smooth <= 11 deg highway grade
                (dh_i64 * 2, false)
            } else if dh_i64 * 1_000 <= step_len_mm * MAX_RIDEABLE_SLOPE_PERMILLE {
                // Rideable 11..13.7 deg slope: penalize so flat road wins when available
                (step_len_mm * 2 + dh_i64 * 6, false)
            } else if dh <= MAX_VAULT_STEP_DH_MM {
                // Explicit `qinggong` ridge-vault hop (only taken if no <= 13.7 deg grade detour exists!)
                (step_len_mm * 18 + dh_i64 * 16, true)
            } else {
                // Sheer cliff > 1.8 m per 4 m cell: impassable
                continue;
            };

            let tentative_g = curr.g_cost + step_len_mm + slope_penalty;
            let prev_g = g_scores.get(&(ngx, ngz)).copied().unwrap_or(i64::MAX);
            if tentative_g < prev_g {
                g_scores.insert((ngx, ngz), tentative_g);
                came_from.insert((ngx, ngz), ((curr.gx, curr.gz), is_vault, bridge_id));
                let h = octile_dist_mm(nx_mm, nz_mm, ggx * LOCAL_GRID_MM, ggz * LOCAL_GRID_MM);
                open.push(GridOpenState {
                    f_cost: tentative_g + h,
                    g_cost: tentative_g,
                    gx: ngx,
                    gz: ngz,
                });
            }
        }
    }

    let end_cell = if came_from.contains_key(&(ggx, ggz)) {
        (ggx, ggz)
    } else if best_fallback != (sgx, sgz) {
        best_fallback
    } else {
        return None;
    };

    let mut cells = Vec::new();
    let mut vaults = Vec::new();
    let mut crossed_bridges = BTreeSet::new();
    let mut cur = end_cell;
    while cur != (sgx, sgz) {
        let &(prev, v_flag, b_id) = came_from.get(&cur)?;
        if let Some(bid) = b_id {
            crossed_bridges.insert(bid);
        }
        cells.push((cur.0 * LOCAL_GRID_MM, cur.1 * LOCAL_GRID_MM));
        vaults.push(v_flag);
        cur = prev;
    }
    cells.push(start_mm);
    cells.reverse();
    vaults.reverse();
    if let Some(last) = cells.last_mut()
        && end_cell == (ggx, ggz)
    {
        *last = goal_mm;
    }
    Some((cells, vaults, crossed_bridges))
}

/// Runs macro `ContinentWaygraph` pure-integer A* from `start_node` to `goal_node`.
fn macro_waygraph_astar(
    wg: &ContinentWaygraph,
    start_node: u16,
    goal_node: u16,
) -> Vec<(u16, Option<u16>)> {
    if start_node == goal_node {
        return vec![(start_node, None)];
    }
    let goal_n = &wg.nodes[goal_node as usize];
    let mut open = BinaryHeap::new();
    let mut g_cost = vec![i64::MAX; wg.nodes.len()];
    let mut parent: Vec<Option<(u16, Option<u16>)>> = vec![None; wg.nodes.len()];

    g_cost[start_node as usize] = 0;
    let start_n = &wg.nodes[start_node as usize];
    open.push(MacroOpenState {
        f_cost: octile_dist_mm(start_n.x_mm, start_n.z_mm, goal_n.x_mm, goal_n.z_mm),
        g_cost: 0,
        node: start_node,
    });

    while let Some(curr) = open.pop() {
        if curr.node == goal_node {
            break;
        }
        if curr.g_cost > g_cost[curr.node as usize] {
            continue;
        }
        for &(nxt, edge_w, spur_id) in &wg.adj[curr.node as usize] {
            let ng = curr.g_cost + edge_w;
            if ng < g_cost[nxt as usize] {
                g_cost[nxt as usize] = ng;
                parent[nxt as usize] = Some((curr.node, spur_id));
                let nn = &wg.nodes[nxt as usize];
                let h = octile_dist_mm(nn.x_mm, nn.z_mm, goal_n.x_mm, goal_n.z_mm);
                open.push(MacroOpenState {
                    f_cost: ng + h,
                    g_cost: ng,
                    node: nxt,
                });
            }
        }
    }

    let mut chain = Vec::new();
    let mut cur = goal_node;
    while let Some((prev, spur_id)) = parent[cur as usize] {
        chain.push((cur, spur_id));
        cur = prev;
    }
    chain.push((start_node, None));
    chain.reverse();
    chain
}

#[inline]
fn crosses_core_hub_bridge(a: (i32, i32), b: (i32, i32)) -> Option<u16> {
    let min_z = a.1.min(b.1);
    let max_z = a.1.max(b.1);
    let avg_x = (a.0 + b.0) / 2;
    // Qinghe Canal bridges (`z ≈ 15.7 m`, `11.8..19.6 m`)
    if min_z <= 13_500 && max_z >= 18_000 && avg_x.abs() <= 45_000 {
        return Some(60_001);
    }
    // Open-Road Creek Stone Bridge (`z ≈ 95.1 m`)
    if min_z <= 93_500 && max_z >= 96_800 && avg_x.abs() <= 12_000 {
        return Some(60_002);
    }
    None
}

/// Plans a deterministic, pure-integer hierarchical long-horizon route (`mm`) from
/// `(start_x_mm, start_z_mm)` to `target_region`, combining macro `ContinentWaygraph` A*
/// with local `4_000 mm`-grid terrain/slope/water/structure A*.
pub fn plan_long_horizon_route_mm(
    scene: &SettlementScene,
    start_x_mm: i32,
    start_z_mm: i32,
    target_region: WorldRegionId,
) -> HorizonRoutePlan {
    let owned_wg;
    let wg: &ContinentWaygraph = if scene.seed == 42 {
        continent_waygraph()
    } else {
        owned_wg = ContinentWaygraph::compile_for_seed(scene.seed);
        &owned_wg
    };

    let goal_node_id = wg.destination_node_for_region(target_region);
    let goal_node = &wg.nodes[goal_node_id as usize];
    let goal_mm = (goal_node.x_mm, goal_node.z_mm);
    let start_mm = (start_x_mm, start_z_mm);

    if exact_dist_mm(start_mm, goal_mm) <= LOCAL_GRID_MM as i64 {
        let d = exact_dist_mm(start_mm, goal_mm);
        return HorizonRoutePlan {
            target_region,
            waypoints_mm: vec![start_mm, goal_mm],
            total_dist_mm: d,
            vault_indices: Vec::new(),
            bridge_crossings: 0,
        };
    }

    // 1. Pick optimal entry node minimizing `dist(start, node) + dist(node, goal)` while avoiding
    //    crossing Qinghe's canal without a bridge node when starting inside the Core Hub.
    let start_in_hub =
        start_x_mm.abs() <= HERO_HUB_HALF_M * 1_000 && start_z_mm.abs() <= HERO_HUB_HALF_M * 1_000;
    let mut best_entry = 0u16;
    let mut best_score = i64::MAX;
    for n in &wg.nodes {
        if start_in_hub
            && (n.x_mm.abs() > HERO_HUB_HALF_M * 1_000 || n.z_mm.abs() > HERO_HUB_HALF_M * 1_000)
        {
            continue;
        }
        // Prevent jumping straight across Qinghe Canal (`z = 11.8..19.6 m`) without routing via a bridge node
        if start_in_hub
            && ((start_z_mm < 11_800 && n.z_mm > 19_600)
                || (start_z_mm > 19_600 && n.z_mm < 11_800))
        {
            continue;
        }
        let d_entry = octile_dist_mm(start_x_mm, start_z_mm, n.x_mm, n.z_mm);
        let d_rem = octile_dist_mm(n.x_mm, n.z_mm, goal_mm.0, goal_mm.1);
        let score = d_entry * 3 + d_rem;
        if score < best_score {
            best_score = score;
            best_entry = n.id;
        }
    }

    // 2. Macro `ContinentWaygraph` A* from `best_entry` -> `goal_node_id`
    let macro_chain = macro_waygraph_astar(wg, best_entry, goal_node_id);

    // 3. Assemble coarse corridor anchor sequence (`~40..64 m` chunks along spurs) and refine every
    //    leg through pure-integer `4_000 mm`-grid terrain/slope/water/structure A*!
    let mut coarse_anchors: Vec<(i32, i32)> = Vec::new();
    coarse_anchors.push(start_mm);
    let entry_n = &wg.nodes[best_entry as usize];
    if exact_dist_mm(start_mm, (entry_n.x_mm, entry_n.z_mm)) > 2_000 {
        coarse_anchors.push((entry_n.x_mm, entry_n.z_mm));
    }

    for win in macro_chain.windows(2) {
        let u_id = win[0].0;
        let v_id = win[1].0;
        let spur_opt = win[1].1;
        if let Some(spur_id) = spur_opt {
            let spur_def = &wg.spurs[spur_id as usize];
            let poly = &wg.spur_polylines_mm[spur_id as usize];
            // Sub-sample every 6th polyline vertex (~48 m) so local 4m A* stays fast & tight to the graded highway!
            if spur_def.from_node == u_id {
                for (i, &pt) in poly.iter().enumerate().skip(1) {
                    if i % 6 == 0 || i + 1 == poly.len() {
                        coarse_anchors.push(pt);
                    }
                }
            } else {
                let len = poly.len();
                for (step, idx) in (0..len.saturating_sub(1)).rev().enumerate() {
                    if (step + 1) % 6 == 0 || idx == 0 {
                        coarse_anchors.push(poly[idx]);
                    }
                }
            }
        } else {
            let vn = &wg.nodes[v_id as usize];
            coarse_anchors.push((vn.x_mm, vn.z_mm));
        }
    }

    let mut dense_pts: Vec<(i32, i32)> = Vec::with_capacity(coarse_anchors.len() * 12);
    let mut dense_vaults: Vec<bool> = Vec::with_capacity(coarse_anchors.len() * 12);
    let mut crossed_bridge_ids: BTreeSet<u16> = BTreeSet::new();
    dense_pts.push(start_mm);
    let mut cur_pos = start_mm;

    for (idx, &raw_b) in coarse_anchors.iter().enumerate().skip(1) {
        let is_final_goal = idx + 1 == coarse_anchors.len();
        // Snap intermediate highway anchors to a clean walkable 4 m cell if a roadside prop nudged it
        let mut b = raw_b;
        if !is_final_goal && !is_grid_cell_walkable(scene, &wg.bridges, b.0, b.1).0 {
            let bgx = (b.0 + LOCAL_GRID_MM / 2).div_euclid(LOCAL_GRID_MM);
            let bgz = (b.1 + LOCAL_GRID_MM / 2).div_euclid(LOCAL_GRID_MM);
            'snap: for rad in 1..=3i32 {
                for dz in -rad..=rad {
                    for dx in -rad..=rad {
                        let cx = (bgx + dx) * LOCAL_GRID_MM;
                        let cz = (bgz + dz) * LOCAL_GRID_MM;
                        if is_grid_cell_walkable(scene, &wg.bridges, cx, cz).0 {
                            b = (cx, cz);
                            break 'snap;
                        }
                    }
                }
            }
        }

        if exact_dist_mm(cur_pos, b) < 1_000 {
            continue;
        }
        if let Some(hb) = crosses_core_hub_bridge(cur_pos, b) {
            crossed_bridge_ids.insert(hb);
        }
        let mut leg_res = local_grid_astar_segment(scene, &wg.bridges, cur_pos, b, 16, 8_000);
        if leg_res
            .as_ref()
            .is_none_or(|(pts, _, _)| exact_dist_mm(*pts.last().unwrap_or(&cur_pos), b) > 5_000)
        {
            leg_res = local_grid_astar_segment(scene, &wg.bridges, cur_pos, b, 36, 24_000);
        }
        if let Some((seg_pts, seg_vaults, seg_bridges)) = leg_res {
            for bid in seg_bridges {
                crossed_bridge_ids.insert(bid);
            }
            for (pt, vf) in seg_pts.into_iter().skip(1).zip(seg_vaults) {
                if let Some(&prev) = dense_pts.last() {
                    if let Some(hb) = crosses_core_hub_bridge(prev, pt) {
                        crossed_bridge_ids.insert(hb);
                    }
                    for br in &wg.bridges {
                        if br.covers_walkable_mm(pt.0, pt.1, 340) {
                            crossed_bridge_ids.insert(br.id);
                        }
                    }
                }
                dense_pts.push(pt);
                dense_vaults.push(vf);
            }
            if let Some(&last_pt) = dense_pts.last() {
                cur_pos = last_pt;
            }
        } else {
            dense_pts.push(b);
            dense_vaults.push(false);
            cur_pos = b;
        }
    }

    // 4. Grade-preserving pure-integer waypoint simplification (`<= 20 m` max chord so terrain
    //    curvature, bridge crowns, and step grades stay strictly `<= 12.7 deg < 14.0 deg`!)
    let mut waypoints_mm: Vec<(i32, i32)> = Vec::with_capacity(dense_pts.len() / 2 + 4);
    let mut vault_indices: Vec<usize> = Vec::new();
    waypoints_mm.push(dense_pts[0]);
    let mut anchor_idx = 0usize;

    while anchor_idx + 1 < dense_pts.len() {
        // Never skip over an explicit `qinggong` ridge-vault step
        if dense_vaults[anchor_idx] {
            anchor_idx += 1;
            waypoints_mm.push(dense_pts[anchor_idx]);
            vault_indices.push(waypoints_mm.len() - 1);
            continue;
        }

        let mut best_next = anchor_idx + 1;
        let max_lookahead = (anchor_idx + 5).min(dense_pts.len() - 1);
        let pa = dense_pts[anchor_idx];
        let ha = scene.ground_height_mm(pa.0, pa.1);

        for cand in (anchor_idx + 2)..=max_lookahead {
            if dense_vaults[cand - 1] {
                break;
            }
            let pb = dense_pts[cand];
            let chord_d = exact_dist_mm(pa, pb);
            if chord_d > 20_000 || chord_d == 0 {
                break;
            }
            let hb = scene.ground_height_mm(pb.0, pb.1);
            let dh = i64::from((hb - ha).abs());
            if dh * 10_000 > chord_d * 2_250 {
                break;
            }
            // Verify 1/4, 1/2, 3/4 sub-points stay dry/walkable and close to linear chord surface
            let mut sub_ok = true;
            for num in [1i32, 2, 3] {
                let sx = pa.0 + ((pb.0 - pa.0) * num) / 4;
                let sz = pa.1 + ((pb.1 - pa.1) * num) / 4;
                if !is_grid_cell_walkable(scene, &wg.bridges, sx, sz).0 {
                    sub_ok = false;
                    break;
                }
                let hs = scene.ground_height_mm(sx, sz);
                let h_lerp = ha + ((hb - ha) * num) / 4;
                if (hs - h_lerp).abs() > 280 {
                    sub_ok = false;
                    break;
                }
            }
            if !sub_ok {
                break;
            }
            best_next = cand;
        }

        anchor_idx = best_next;
        waypoints_mm.push(dense_pts[anchor_idx]);
    }

    let mut total_dist_mm: i64 = 0;
    for pair in waypoints_mm.windows(2) {
        total_dist_mm += exact_dist_mm(pair[0], pair[1]);
    }

    HorizonRoutePlan {
        target_region,
        waypoints_mm,
        total_dist_mm,
        vault_indices,
        bridge_crossings: crossed_bridge_ids.len() as u32,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::regions::EXPANSION_MACRO_DESCRIPTORS;
    use jianghu_core::RngService;

    #[test]
    fn w6_waygraph_connects_all_12_hero_stamps_and_all_18_outer_macro_cities() {
        let wg = continent_waygraph();
        let stamp_count = wg.nodes.iter().filter(|n| n.is_hero_stamp).count();
        let macro_count = wg.nodes.iter().filter(|n| n.is_macro_city_gate).count();
        assert_eq!(
            stamp_count, 12,
            "all 12 countryside Hero Stamps must be in ContinentWaygraph"
        );
        assert_eq!(
            macro_count, 18,
            "all 18 outer macro cities (R14-R31) must be in ContinentWaygraph"
        );
        assert!(
            !continent_highway_bridges().is_empty(),
            "spur highways must detect incised river crossings and emit ContinentBridgeSpans"
        );

        for desc in &EXPANSION_MACRO_DESCRIPTORS {
            let reg = desc.world_region.expect("outer macro region id");
            let nid = wg.destination_node_for_region(reg);
            let node = &wg.nodes[nid as usize];
            assert_eq!(node.region, Some(reg));
            let (rd, _) = crate::continent_pcg::sample_imperial_road(
                node.x_mm as f32 * 0.001,
                node.z_mm as f32 * 0.001,
            );
            assert!(
                rd <= 1.5,
                "outer city {:?} gate ({}, {}) must sit directly on an imperial spur highway (got d={:.2} m)",
                reg,
                node.x_mm,
                node.z_mm,
                rd
            );
        }
    }

    #[test]
    fn w6_unobstructed_3d_ray_sightlines_from_hongqiao_and_cuiping_to_wuchang_yellow_crane() {
        let mut rng = RngService::new(42);
        let scene = SettlementScene::build_qinghe(&mut rng);

        // Target: Wuchang Yellow Crane spire top (-400 m, +1,750 m, world Y = +34.0 m = 34_000 mm)
        let target_x_mm = -400_000i64;
        let target_z_mm = 1_750_000i64;
        let target_y_mm = 34_000i64;

        // Viewer A: Qinghe Hongqiao arch (-4.4 m, +15.7 m, eye +4.2 m = 4_200 mm)
        // Viewer B: Cuiping Teashed (12.0 m, 312.0 m, eye = ground + 2.35 m)
        let cuiping_ground = scene.ground_height_mm(12_000, 312_000);
        let viewers = [
            ("Qinghe Hongqiao", -4_400i64, 15_700i64, 4_200i64),
            ("Suzhou Avenue", 0i64, 158_000i64, 2_400i64),
            (
                "Cuiping Teashed",
                12_000i64,
                312_000i64,
                i64::from(cuiping_ground) + 2_350,
            ),
            (
                "Gusu Ferry",
                44_000i64,
                468_000i64,
                i64::from(scene.ground_height_mm(44_000, 468_000)) + 2_350,
            ),
        ];

        for (label, vx, vz, vy) in viewers {
            // Sample 500 points along the 3D line-of-sight ray (~3.5 m intervals across 1.78 km)
            let steps = 500i64;
            let mut min_clearance_mm = i64::MAX;
            for step in 1..steps {
                let rx = (vx + ((target_x_mm - vx) * step) / steps) as i32;
                let rz = (vz + ((target_z_mm - vz) * step) / steps) as i32;
                let ray_y_mm = vy + ((target_y_mm - vy) * step) / steps;
                let terrain_y_mm = i64::from(scene.ground_height_mm(rx, rz));
                let clearance = ray_y_mm - terrain_y_mm;
                min_clearance_mm = min_clearance_mm.min(clearance);
                assert!(
                    terrain_y_mm < ray_y_mm,
                    "3D sightline from {label} to Wuchang Yellow Crane occluded at ({rx}, {rz}): terrain={terrain_y_mm} mm >= ray={ray_y_mm} mm"
                );
            }
            assert!(
                min_clearance_mm >= 1_500,
                "Expected >= 1.5 m sky clearance along {label} -> Wuchang sightline, got {min_clearance_mm} mm"
            );
        }
    }

    #[test]
    fn w6_long_horizon_pathfinder_routes_rideably_from_qinghe_to_all_18_outer_cities() {
        let mut rng = RngService::new(42);
        let scene = SettlementScene::build_qinghe(&mut rng);
        let bridges = continent_highway_bridges();

        // tan(14.0 deg) = 0.249328 -> check `dh * 10_000 <= dist * 2_493`
        for desc in &EXPANSION_MACRO_DESCRIPTORS {
            let target = desc.world_region.expect("outer macro region");
            let plan = plan_long_horizon_route_mm(&scene, 0, 6_000, target);
            assert!(
                plan.waypoints_mm.len() >= 12,
                "Route to {:?} too short ({} pts)",
                target,
                plan.waypoints_mm.len()
            );
            assert_eq!(plan.waypoints_mm[0], (0, 6_000));
            let &(end_x, end_z) = plan.waypoints_mm.last().unwrap();
            assert_eq!(
                scene.region_at(end_x, end_z),
                target,
                "Route to {:?} ended at ({end_x}, {end_z}) in {:?}",
                target,
                scene.region_at(end_x, end_z)
            );
            assert!(
                plan.total_dist_mm >= 1_500_000,
                "Continent route to {:?} must span >= 1.5 km, got {} mm",
                target,
                plan.total_dist_mm
            );

            // Determinism check
            let plan2 = plan_long_horizon_route_mm(&scene, 0, 6_000, target);
            assert_eq!(
                plan, plan2,
                "Pathfinder to {:?} must be 100% deterministic",
                target
            );

            // Verify every step grade <= 14 deg and stays dry or bridged across incised rivers!
            for (idx, pair) in plan.waypoints_mm.windows(2).enumerate() {
                if plan.vault_indices.contains(&(idx + 1)) {
                    continue;
                }
                let a = pair[0];
                let b = pair[1];
                let d_mm = exact_dist_mm(a, b).max(1);
                let ha = scene.ground_height_mm(a.0, a.1);
                let hb = scene.ground_height_mm(b.0, b.1);
                let dh = i64::from((hb - ha).abs());
                assert!(
                    dh * 10_000 <= d_mm * 2_493,
                    "Route to {:?} step {idx} ({:?} -> {:?}) exceeded 14 deg rideable grade: dh={dh} mm over d={d_mm} mm",
                    target,
                    a,
                    b
                );

                // Check midpoint water safety outside Core Hub & macro pads
                let mx = (a.0 + b.0) / 2;
                let mz = (a.1 + b.1) / 2;
                if crate::linan::SITE.contains(mx, mz) {
                    assert!(
                        crate::linan::support(mx, mz).is_some(),
                        "Route to {:?} entered unbridged West Lake water at ({mx}, {mz})",
                        target
                    );
                } else if (mx.abs() > HERO_HUB_HALF_M * 1_000 || mz.abs() > HERO_HUB_HALF_M * 1_000)
                    && macro_expansion_pad_elev(mx as f32 * 0.001, mz as f32 * 0.001).is_none()
                {
                    let geo = sample_song_macro_geology(
                        scene.seed,
                        (mx as f32 * 0.001).round() as i32,
                        (mz as f32 * 0.001).round() as i32,
                    );
                    if geo.is_water {
                        let on_bridge = bridges.iter().any(|br| br.covers_walkable_mm(mx, mz, 340));
                        assert!(
                            on_bridge,
                            "Route to {:?} crossed unbridged river water at ({mx}, {mz})",
                            target
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn w6_b6_region_at_beyond_248m_never_mislabels_wilderness_quadrants_as_core_hub_subregions() {
        let mut rng = RngService::new(42);
        let scene = SettlementScene::build_qinghe(&mut rng);

        // Inside ±248 m: core-hub regions resolve identically
        assert_eq!(
            scene.region_at(190_000, 140_000),
            WorldRegionId::EmeiCloudSummit
        );
        assert_eq!(
            scene.region_at(-190_000, 140_000),
            WorldRegionId::HuashanPrecipice
        );
        assert_eq!(
            scene.region_at(-120_000, -100_000),
            WorldRegionId::WindcliffCitadel
        );
        assert_eq!(
            scene.region_at(0, 158_000),
            WorldRegionId::SuzhouPeachTerrace
        );

        // Beyond ±248 m (outside all 18 outer macro city ±145 m pads): NEVER mislabeled as Emei/Huashan/Windcliff/Suzhou/NorthernFrontier!
        let wilderness_probes = [
            (600_000, 600_000),   // SE wilderness (formerly EmeiCloudSummit!)
            (-600_000, 600_000),  // SW wilderness (formerly HuashanPrecipice!)
            (-600_000, -600_000), // NW wilderness (formerly WindcliffCitadel!)
            (0, -600_000),        // N wilderness (formerly NorthernFrontier!)
            (12_000, 312_000),    // Cuiping Teashed (formerly SuzhouPeachTerrace!)
            (44_000, 468_000),    // Gusu Ferry (formerly SuzhouPeachTerrace!)
        ];
        for (wx, wz) in wilderness_probes {
            let reg = scene.region_at(wx, wz);
            assert_eq!(
                reg,
                WorldRegionId::QingheTown,
                "Wilderness probe ({wx}, {wz}) beyond ±248 m mislabeled as {reg:?}"
            );
        }

        // Outer macro cities still resolve accurately
        assert_eq!(
            scene.region_at(-400_000, 1_750_000),
            WorldRegionId::WuchangYellowCrane
        );
        assert_eq!(
            scene.region_at(1_850_000, 2_200_000),
            WorldRegionId::LinanWestLake
        );
    }

    #[test]
    fn w6_b7_non_42_seed_height_parity_and_o1_continent_structure_and_river_collision() {
        let mut rng_a = RngService::new(42);
        let scene_a = SettlementScene::build_qinghe(&mut rng_a);
        let mut rng_b = RngService::new(9_912_345);
        let scene_b = SettlementScene::build_qinghe(&mut rng_b);
        assert_eq!(scene_b.seed, 9_912_345);

        // Verify non-42 seed ground_height_mm matches `sample_continent_ground_height_mm(scene.seed, ...)`
        // rather than ignoring `scene.seed` with hardcoded 42!
        let mut found_seed_diff = false;
        for step in 0..24 {
            let px_mm = 720_000 + step * 64_000;
            let pz_mm = -840_000 - step * 48_000;
            let expected_b = crate::continent_pcg::sample_continent_ground_height_mm(
                scene_b.seed,
                px_mm as f32 * 0.001,
                pz_mm as f32 * 0.001,
            );
            let actual_b = scene_b.ground_height_mm(px_mm, pz_mm);
            assert_eq!(actual_b, expected_b);
            if actual_b != scene_a.ground_height_mm(px_mm, pz_mm) {
                found_seed_diff = true;
            }
        }
        assert!(
            found_seed_diff,
            "Distinct continent seeds must produce distinct wilderness elevations in ground_height_mm"
        );

        // Verify O(1) continent structure collision pushes actor out of Cuiping Teashed center (12_000, 312_000)
        let mut sx = 12_000;
        let mut sz = 312_000;
        scene_a.resolve_circle_collision_at_floor(&mut sx, &mut sz, 340, true, 0, None);
        assert!(
            (sx - 12_000).abs() > 1_000 || (sz - 312_000).abs() > 1_000,
            "Actor inside Cuiping WaysideTeaShed (12_000, 312_000) must be pushed outside solid AABB, got ({sx}, {sz})"
        );

        // Verify ContinentBridgeSpan allows unobstructed dry crossing while elevates ground_height_mm >= 2,400 mm
        let br = &scene_a.continent_bridges[0];
        let mut bx = br.center_x_mm;
        let mut bz = br.center_z_mm;
        let deck_y = scene_a.ground_height_mm(bx, bz);
        assert!(
            deck_y >= 2_400,
            "Continent bridge deck elevation must stand >= 2.4 m above river water, got {deck_y} mm"
        );
        scene_a.resolve_circle_collision_at_floor(&mut bx, &mut bz, 340, true, 0, None);
        assert_eq!((bx, bz), (br.center_x_mm, br.center_z_mm));
    }

    #[test]
    fn w6b_v4_outer_continent_room_labels_never_hijacked_by_hero_hub_half_planes() {
        let mut rng = RngService::new(42);
        let scene = SettlementScene::build_qinghe(&mut rng);

        // 1. Inside ±248 m Hero Hub: 100% of existing Hero Hub sub-zone labels remain intact!
        assert_eq!(
            scene.room_label_at(-190_000, 140_000),
            ("华山玉泉山门 · 青柯古道", false)
        );
        assert_eq!(
            scene.room_label_at(190_000, 140_000),
            ("峨眉清音山门 · 九十九道拐", false)
        );
        assert_eq!(
            scene.room_label_at(-96_000, 56_000),
            ("武当山门 · 遇真坊", false)
        );
        assert_eq!(
            scene.room_label_at(108_000, 64_000),
            ("汴京御街 · 樊楼天街", false)
        );
        assert_eq!(
            scene.room_label_at(0, 158_000),
            ("姑苏桃花坞 · 醉仙楼坊", false)
        );

        // 2. Wuchang approach (`V4` regression coordinates!) and outer-continent probes must NEVER
        //    return Hero Hub sub-zone names (`华山`, `武当`, `峨眉`, `汴京`, `听风`, `清河长街`).
        let outer_probes = [
            (-350_000, 1_550_000),
            (-300_000, 1_350_000),
            (-180_000, 1_050_000),
            (-90_000, 820_000),
            (600_000, 600_000),
            (-600_000, -600_000),
            (0, -600_000),
            (12_000, 312_000),
            (44_000, 468_000),
        ];
        for (px, pz) in outer_probes {
            let (label, indoors) = scene.room_label_at(px, pz);
            assert!(!indoors, "Outer probe ({px}, {pz}) must be outdoors");
            for forbidden in ["华山", "武当", "峨眉", "汴京", "听风", "清河长街"] {
                assert!(
                    !label.contains(forbidden),
                    "Outer continent coordinate ({px}, {pz}) must never be mislabeled as Hero Hub '{forbidden}', got '{label}'"
                );
            }
        }

        // Authentic Wuchang approach highway / Jinghu region + countryside Hero Stamp badges
        let (wuchang_approach, _) = scene.room_label_at(-350_000, 1_550_000);
        assert!(
            wuchang_approach.contains("荆湖") || wuchang_approach.contains("江汉"),
            "Wuchang approach (-350m, 1550m) should report Jinghu/Jianghan overland label, got '{wuchang_approach}'"
        );
        assert_eq!(
            scene.room_label_at(12_000, 312_000),
            ("翠屏茶寮 · 南驿外亭", false)
        );
        assert_eq!(
            scene.room_label_at(44_000, 468_000),
            ("姑苏烟雨渡 · 运河官津", false)
        );
        assert_eq!(
            scene.room_label_at(-400_000, 1_668_000),
            ("武昌黄鹤楼 · 楚钟江汉台", false)
        );
    }

    #[test]
    fn w6b_v5a_spur_road_slabs_project_onto_centerline_and_trees_clear_10_5m_corridor() {
        use crate::continent_pcg::{
            CONTINENT_CHUNK_M, generate_song_continent_chunk, sample_imperial_road,
        };

        let wg = continent_waygraph();
        // Sample chunks along multiple diagonal spur highways (Gusu->Wuchang flagship, Gusu->Lin'an,
        // Xinghuagang->Yangzhou, Taohuawu->Zhongnan->Chengdu, Bianliang->Luoyang).
        let mut checked_chunks: BTreeSet<(i32, i32)> = BTreeSet::new();
        for spur_idx in [2usize, 6, 19, 25, 29, 30] {
            let poly = &wg.spur_polylines_mm[spur_idx];
            for &(x_mm, z_mm) in poly.iter().step_by(3) {
                let cx = (x_mm / 1_000).div_euclid(CONTINENT_CHUNK_M);
                let cz = (z_mm / 1_000).div_euclid(CONTINENT_CHUNK_M);
                checked_chunks.insert((cx, cz));
            }
        }
        assert!(
            checked_chunks.len() >= 60,
            "expected >= 60 spur chunks across 6 major corridors, got {}",
            checked_chunks.len()
        );

        let mut total_spur_slabs = 0usize;
        let mut total_trees_checked = 0usize;
        for (cx, cz) in checked_chunks {
            let ch = generate_song_continent_chunk(42, cx, cz);
            for slab in &ch.road_slabs {
                // Every slab must sit directly on either a spur centerline or N-S/E-W imperial trunk (< 0.20 m)
                let (rd, _) = sample_imperial_road(slab.x_m, slab.z_m);
                assert!(
                    rd <= 0.20,
                    "Road slab in chunk ({cx}, {cz}) at ({:.2}, {:.2}) is off-centerline by {rd:.3} m (stair-stepping!)",
                    slab.x_m,
                    slab.z_m
                );
                if let Some(sp) = sample_spur_road(slab.x_m, slab.z_m)
                    && sp.dist_m <= 0.20
                {
                    let proj_err = (slab.x_m - sp.closest_x_m).hypot(slab.z_m - sp.closest_z_m);
                    assert!(
                        proj_err <= 0.20,
                        "Spur slab at ({:.2}, {:.2}) diverged from closest_x/z ({:.2}, {:.2}) by {proj_err:.3} m",
                        slab.x_m,
                        slab.z_m,
                        sp.closest_x_m,
                        sp.closest_z_m
                    );
                    total_spur_slabs += 1;
                }
            }
            for tree in &ch.trees {
                let (rd, _) = sample_imperial_road(tree.x_m, tree.z_m);
                assert!(
                    rd >= 10.5,
                    "Tree {:?} in chunk ({cx}, {cz}) spawned within 10.5 m of highway (rd={rd:.2} m)",
                    tree.kind
                );
                total_trees_checked += 1;
            }
        }
        assert!(
            total_spur_slabs >= 120,
            "expected >= 120 projected spur road slabs across 6 corridors, got {total_spur_slabs}"
        );
        assert!(
            total_trees_checked > 0,
            "expected outer highway flanks to still populate Song trees outside 10.5 m clearance"
        );
    }
}
