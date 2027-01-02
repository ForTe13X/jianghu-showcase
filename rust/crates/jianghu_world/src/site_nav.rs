//! Wave-7 (`M115`) Living-World Civic Venue Registry (`CivicVenueAnchor`, `SiteCapability`) &
//! Pure-Integer Character-Grade 3D Door-to-Door Navigation Graph (`SettlementNavGraph`,
//! `plan_settlement_path_mm`).
//!
//! Architecture:
//! 1. Compiles a single-source-of-truth `CivicVenueAnchor` registry directly from `SettlementScene`
//!    covering all Qinghe Core Hub walkable buildings/wharves/wells (including the 8 W1 cutaway
//!    civic venues) AND all 18 outer macro-cities' M102 flagship cutaway halls + `54` W2
//!    `MacroCivicAnnex`es — consumed uniformly by `jianghu_sim` AI routines and `hud/minimap.rs`.
//! 2. Automatically indexes streets, canal bridges, doorway portals (`>= 1,400 mm`), interior
//!    rooms (`1F–3F`), `StairDef` vertical edges, and interactive fixture slots into a deterministic
//!    `SettlementNavGraph` with pure-integer (`mm`, `i64`, `isqrt_u64`, `0` floats, `0` `HashMap`)
//!    A* pathfinding (`plan_settlement_path_mm`).

use crate::settlement::{push_circle_out_of_aabb, push_circle_out_of_prop, walk::WalkSurface};
use crate::{BuildingDef, BuildingId, MacroAnnexKind, PropKind, SettlementScene, WorldRegionId};
use jianghu_core::isqrt_u64;
use serde::{Deserialize, Serialize};
use std::{
    cmp::Ordering,
    collections::{BTreeMap, BinaryHeap},
};

/// Physiological, economic, civic, and cultural need capabilities provided by a venue or fixture.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum SiteCapability {
    SleepHousing = 0,
    FoodDining = 1,
    GrainMillGranary = 2,
    TextileTailor = 3,
    SmithyCraft = 4,
    ClinicApothecary = 5,
    ToiletryLatrine = 6,
    BathingHygiene = 7,
    WashWellWater = 8,
    TheaterLeisure = 9,
    PatrolYamen = 10,
    AcademyStudy = 11,
    MarketWharf = 12,
    SanitationDepot = 13,
}

impl SiteCapability {
    /// Complete ordered list of all 14 civic capabilities audited for living-world completeness.
    pub const ALL: [Self; 14] = [
        Self::SleepHousing,
        Self::FoodDining,
        Self::GrainMillGranary,
        Self::TextileTailor,
        Self::SmithyCraft,
        Self::ClinicApothecary,
        Self::ToiletryLatrine,
        Self::BathingHygiene,
        Self::WashWellWater,
        Self::TheaterLeisure,
        Self::PatrolYamen,
        Self::AcademyStudy,
        Self::MarketWharf,
        Self::SanitationDepot,
    ];

    pub const fn label_zh(self) -> &'static str {
        match self {
            Self::SleepHousing => "民居宿寝",
            Self::FoodDining => "餐饮茶酒",
            Self::GrainMillGranary => "水磨粮仓",
            Self::TextileTailor => "织染布庄",
            Self::SmithyCraft => "百工打铁",
            Self::ClinicApothecary => "医药诊疗",
            Self::ToiletryLatrine => "净房如厕",
            Self::BathingHygiene => "混堂沐浴",
            Self::WashWellWater => "井台取水",
            Self::TheaterLeisure => "勾栏听戏",
            Self::PatrolYamen => "官署巡防",
            Self::AcademyStudy => "书院讲学",
            Self::MarketWharf => "市集漕渡",
            Self::SanitationDepot => "夜香清运",
        }
    }
}

/// Canonical Northern Song civic venue classification shared by world, sim, and minimap UI.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum CivicVenueKind {
    HousingDwelling = 0,
    TavernInn = 1,
    WatermillGranary = 2,
    TextileWorkshop = 3,
    BlacksmithSmithy = 4,
    ApothecaryClinic = 5,
    PublicLatrine = 6,
    PublicBathhouse = 7,
    OperaTheater = 8,
    SixDoorsYamen = 9,
    ScholarAcademy = 10,
    CanalWharf = 11,
    WashWell = 12,
    MacroCutawayHall = 13,
    MacroSanitationAnnex = 14,
    MacroSupplyDepotAnnex = 15,
    MacroLeisureStageAnnex = 16,
}

impl CivicVenueKind {
    /// Crisp single-character Song cartographic glyph for `hud/minimap.rs` pins.
    pub const fn minimap_glyph_zh(self) -> &'static str {
        match self {
            Self::HousingDwelling => "宿",
            Self::TavernInn => "酒",
            Self::WatermillGranary => "磨",
            Self::TextileWorkshop => "布",
            Self::BlacksmithSmithy => "铁",
            Self::ApothecaryClinic => "医",
            Self::PublicLatrine | Self::MacroSanitationAnnex => "厕",
            Self::PublicBathhouse => "浴",
            Self::OperaTheater | Self::MacroLeisureStageAnnex => "戏",
            Self::SixDoorsYamen => "衙",
            Self::ScholarAcademy => "书",
            Self::CanalWharf => "渡",
            Self::WashWell => "井",
            Self::MacroCutawayHall => "阁",
            Self::MacroSupplyDepotAnnex => "仓",
        }
    }
}

/// Unified civic venue anchor exported on `SettlementScene::civic_venues`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct CivicVenueAnchor {
    pub id: u16,
    pub code: String,
    pub name_zh: String,
    pub region: WorldRegionId,
    pub kind: CivicVenueKind,
    pub building_id: Option<BuildingId>,
    pub floor_level: u8,
    /// Primary interior/courtyard interaction anchor (`mm`).
    pub anchor_x_mm: i32,
    pub anchor_z_mm: i32,
    /// Exterior walkable threshold right outside the doorway (`mm`).
    pub entry_x_mm: i32,
    pub entry_z_mm: i32,
    pub elevation_mm: i32,
    /// Clear doorway width (`>= 1_400 mm` for all walkable cutaway buildings; `0` for open-air piers/wells).
    pub doorway_width_mm: i32,
    pub slot_capacity: u8,
    pub capabilities: Vec<SiteCapability>,
    pub minimap_glyph_zh: &'static str,
}

impl CivicVenueAnchor {
    #[inline]
    pub fn has_capability(&self, cap: SiteCapability) -> bool {
        self.capabilities.contains(&cap)
    }
}

/// Topological role of a `SiteNode` inside `SettlementNavGraph`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum SiteNodeKind {
    StreetJunction = 0,
    BridgePortal = 1,
    DoorwayPortal = 2,
    RoomInterior = 3,
    StairLanding = 4,
    FixtureSlot = 5,
    CivicAnnexSlot = 6,
}

/// Deterministic navigation node in the 3D door-to-door settlement graph.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SiteNode {
    pub id: u16,
    pub kind: SiteNodeKind,
    pub region: WorldRegionId,
    pub x_mm: i32,
    pub z_mm: i32,
    pub y_mm: i32,
    pub floor_level: u8,
    pub building_id: Option<BuildingId>,
    pub capability: Option<SiteCapability>,
    pub venue_id: Option<u16>,
    pub capacity: u8,
}

/// Directed weighted edge in `SettlementNavGraph`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct NavEdge {
    pub to: u16,
    pub cost_mm: i64,
    pub is_stair: bool,
    pub is_doorway: bool,
    pub is_bridge: bool,
}

/// Single pure-integer 3D waypoint along a character-grade door-to-door path.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SettlementWaypointMm {
    pub x_mm: i32,
    pub z_mm: i32,
    pub y_mm: i32,
    pub floor_level: u8,
    pub building_id: Option<BuildingId>,
    pub node_id: u16,
}

/// Complete pure-integer path returned by `SettlementNavGraph::plan_settlement_path_mm`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SettlementPathPlan {
    pub waypoints: Vec<SettlementWaypointMm>,
    pub total_cost_mm: i64,
    pub crosses_bridge: bool,
    pub uses_stairs: bool,
    pub crosses_doorway: bool,
}

/// Pure-integer deterministic 3D door-to-door navigation graph compiled from `SettlementScene`.
#[derive(Clone, Debug)]
pub struct SettlementNavGraph {
    pub nodes: Vec<SiteNode>,
    pub adj: Vec<Vec<NavEdge>>,
}

#[inline]
fn dist_3d_mm(ax: i32, az: i32, ay: i32, bx: i32, bz: i32, by: i32) -> i64 {
    let dx = i64::from(bx - ax);
    let dz = i64::from(bz - az);
    let dy = i64::from(by - ay);
    let d2 = (dx * dx + dz * dz + dy * dy) as u64;
    isqrt_u64(d2) as i64
}

#[inline]
fn dist_2d_mm(ax: i32, az: i32, bx: i32, bz: i32) -> i64 {
    let dx = i64::from(bx - ax);
    let dz = i64::from(bz - az);
    isqrt_u64((dx * dx + dz * dz) as u64) as i64
}

/// Infers `CivicVenueKind`, capabilities, and slot capacity for any walkable Qinghe building.
fn classify_qinghe_building(
    b: &BuildingDef,
) -> Option<(CivicVenueKind, &'static str, Vec<SiteCapability>, u8)> {
    if b.is_background_shell {
        return None;
    }
    let name = b.name_zh;
    if name.contains("安居坊民居甲") {
        return Some((
            CivicVenueKind::HousingDwelling,
            "venue.qinghe.housing_west",
            vec![SiteCapability::SleepHousing, SiteCapability::FoodDining],
            8,
        ));
    }
    if name.contains("安居坊民居乙") {
        return Some((
            CivicVenueKind::HousingDwelling,
            "venue.qinghe.housing_east",
            vec![SiteCapability::SleepHousing, SiteCapability::FoodDining],
            8,
        ));
    }
    if name.contains("安居坊民居丙") {
        return Some((
            CivicVenueKind::HousingDwelling,
            "venue.qinghe.housing_bing",
            vec![SiteCapability::SleepHousing, SiteCapability::FoodDining],
            10,
        ));
    }
    if name.contains("安居坊民居丁") {
        return Some((
            CivicVenueKind::HousingDwelling,
            "venue.qinghe.housing_ding",
            vec![SiteCapability::SleepHousing, SiteCapability::FoodDining],
            10,
        ));
    }
    if name.contains("南岸合院民居") {
        return Some((
            CivicVenueKind::HousingDwelling,
            "venue.qinghe.housing_sw_north",
            vec![SiteCapability::SleepHousing, SiteCapability::FoodDining],
            8,
        ));
    }
    if name.contains("戏坊南居") {
        return Some((
            CivicVenueKind::HousingDwelling,
            "venue.qinghe.housing_se",
            vec![SiteCapability::SleepHousing, SiteCapability::FoodDining],
            8,
        ));
    }
    if name.contains("南岸麦田居") {
        return Some((
            CivicVenueKind::HousingDwelling,
            "venue.qinghe.housing_sw_south",
            vec![SiteCapability::SleepHousing, SiteCapability::FoodDining],
            8,
        ));
    }
    if name.contains("清河水磨粮仓") {
        return Some((
            CivicVenueKind::WatermillGranary,
            "venue.qinghe.watermill_granary",
            vec![
                SiteCapability::GrainMillGranary,
                SiteCapability::MarketWharf,
            ],
            6,
        ));
    }
    if name.contains("锦绣织染布庄") {
        return Some((
            CivicVenueKind::TextileWorkshop,
            "venue.qinghe.textile_workshop",
            vec![SiteCapability::TextileTailor],
            6,
        ));
    }
    if name.contains("清河瓦舍") || name.contains("勾栏戏台") {
        return Some((
            CivicVenueKind::OperaTheater,
            "venue.qinghe.wazi_theater",
            vec![SiteCapability::TheaterLeisure, SiteCapability::FoodDining],
            16,
        ));
    }
    if name.contains("清泉混堂") || name.contains("公共浴堂") {
        return Some((
            CivicVenueKind::PublicBathhouse,
            "venue.qinghe.public_bathhouse",
            vec![
                SiteCapability::BathingHygiene,
                SiteCapability::WashWellWater,
            ],
            8,
        ));
    }
    if name.contains("北坊净房") {
        return Some((
            CivicVenueKind::PublicLatrine,
            "venue.qinghe.latrine_north",
            vec![
                SiteCapability::ToiletryLatrine,
                SiteCapability::WashWellWater,
                SiteCapability::SanitationDepot,
            ],
            6,
        ));
    }
    if name.contains("南岸净房") {
        return Some((
            CivicVenueKind::PublicLatrine,
            "venue.qinghe.latrine_south",
            vec![
                SiteCapability::ToiletryLatrine,
                SiteCapability::WashWellWater,
                SiteCapability::SanitationDepot,
            ],
            6,
        ));
    }
    if name.contains("清河酒楼") {
        return Some((
            CivicVenueKind::TavernInn,
            "venue.qinghe.winehouse_inn",
            vec![
                SiteCapability::FoodDining,
                SiteCapability::SleepHousing,
                SiteCapability::TheaterLeisure,
            ],
            14,
        ));
    }
    if name.contains("六扇门") {
        return Some((
            CivicVenueKind::SixDoorsYamen,
            "venue.qinghe.six_doors_yamen",
            vec![SiteCapability::PatrolYamen],
            8,
        ));
    }
    if name.contains("回春堂") {
        return Some((
            CivicVenueKind::ApothecaryClinic,
            "venue.qinghe.huichun_clinic",
            vec![SiteCapability::ClinicApothecary],
            6,
        ));
    }
    if name.contains("玄铁打铁铺") {
        return Some((
            CivicVenueKind::BlacksmithSmithy,
            "venue.qinghe.xuantie_smithy",
            vec![SiteCapability::SmithyCraft],
            4,
        ));
    }
    if name.contains("栖霞书院") {
        return Some((
            CivicVenueKind::ScholarAcademy,
            "venue.qinghe.qixia_academy",
            vec![SiteCapability::AcademyStudy, SiteCapability::TheaterLeisure],
            12,
        ));
    }
    None
}

/// Detects the primary clear exterior doorway `(door_x_mm, door_z_mm, outside_x, outside_z, inside_x, inside_z, width_mm)`
/// along a building's perimeter walls (`floor_level == 0`).
pub(crate) fn detect_building_doorways(
    scene: &SettlementScene,
    b: &BuildingDef,
) -> Vec<(i32, i32, i32, i32, i32, i32, i32)> {
    let mut doors = Vec::new();
    let wall_tol = 650;

    // 1. Scan real perimeter wall gaps FIRST (`>= 1_400 mm` wide) on South (`max_z`), North (`min_z`),
    //    East (`max_x`), and West (`min_x`) so double-leaf doorways (like `清河酒楼` and `六扇门公廨`)
    //    always emit ONE centered wide doorway portal with maximum clearance from both wall jambs!
    let mut scan_ew_wall = |wall_z: i32, is_south: bool| {
        let mut segs: Vec<(i32, i32)> = scene
            .walls
            .iter()
            .filter(|w| {
                w.building_id == Some(b.id)
                    && w.floor_level == 0
                    && !w.is_partition
                    && (w.max_z - w.min_z) <= 800
                    && ((w.min_z + w.max_z) / 2 - wall_z).abs() <= 550
            })
            .map(|w| (w.min_x.max(b.min_x), w.max_x.min(b.max_x)))
            .collect();
        if segs.is_empty() {
            return;
        }
        segs.sort_unstable();
        let mut cursor = b.min_x;
        for (s0, s1) in segs {
            if s0 - cursor >= 1_400 {
                let cx = (cursor + s0) / 2;
                let width = s0 - cursor;
                let (out_z, in_z) = if is_south {
                    (wall_z + 1_350, wall_z - 1_350)
                } else {
                    (wall_z - 1_350, wall_z + 1_350)
                };
                doors.push((cx, wall_z, cx, out_z, cx, in_z, width));
            }
            cursor = cursor.max(s1);
        }
        if b.max_x - cursor >= 1_400 {
            let cx = (cursor + b.max_x) / 2;
            let width = b.max_x - cursor;
            let (out_z, in_z) = if is_south {
                (wall_z + 1_350, wall_z - 1_350)
            } else {
                (wall_z - 1_350, wall_z + 1_350)
            };
            doors.push((cx, wall_z, cx, out_z, cx, in_z, width));
        }
    };
    scan_ew_wall(b.max_z, true);
    scan_ew_wall(b.min_z, false);

    let mut scan_ns_wall = |wall_x: i32, is_east: bool| {
        let mut segs: Vec<(i32, i32)> = scene
            .walls
            .iter()
            .filter(|w| {
                w.building_id == Some(b.id)
                    && w.floor_level == 0
                    && !w.is_partition
                    && (w.max_x - w.min_x) <= 800
                    && ((w.min_x + w.max_x) / 2 - wall_x).abs() <= 550
            })
            .map(|w| (w.min_z.max(b.min_z), w.max_z.min(b.max_z)))
            .collect();
        if segs.is_empty() {
            return;
        }
        segs.sort_unstable();
        let mut cursor = b.min_z;
        for (s0, s1) in segs {
            if s0 - cursor >= 1_400 {
                let cz = (cursor + s0) / 2;
                let width = s0 - cursor;
                let (out_x, in_x) = if is_east {
                    (wall_x + 1_350, wall_x - 1_350)
                } else {
                    (wall_x - 1_350, wall_x + 1_350)
                };
                doors.push((wall_x, cz, out_x, cz, in_x, cz, width));
            }
            cursor = cursor.max(s1);
        }
        if b.max_z - cursor >= 1_400 {
            let cz = (cursor + b.max_z) / 2;
            let width = b.max_z - cursor;
            let (out_x, in_x) = if is_east {
                (wall_x + 1_350, wall_x - 1_350)
            } else {
                (wall_x - 1_350, wall_x + 1_350)
            };
            doors.push((wall_x, cz, out_x, cz, in_x, cz, width));
        }
    };
    scan_ns_wall(b.max_x, true);
    scan_ns_wall(b.min_x, false);

    // 2. Fallback: inspect explicit `PropKind::DoorLeaf` fixtures on open-colonnade walls where
    //    no wall-gap already spans the leaf's doorway opening.
    for p in &scene.props {
        if p.building_id != Some(b.id) || p.floor_level != 0 || p.kind != PropKind::DoorLeaf {
            continue;
        }
        if (p.z_mm - b.max_z).abs() <= wall_tol {
            let covered = doors
                .iter()
                .any(|d| (d.1 - b.max_z).abs() <= 900 && (d.0 - p.x_mm).abs() <= d.6 / 2 + 650);
            if !covered {
                doors.push((
                    p.x_mm,
                    b.max_z,
                    p.x_mm,
                    b.max_z + 1_350,
                    p.x_mm,
                    b.max_z - 1_350,
                    2_000,
                ));
            }
        } else if (p.z_mm - b.min_z).abs() <= wall_tol {
            let covered = doors
                .iter()
                .any(|d| (d.1 - b.min_z).abs() <= 900 && (d.0 - p.x_mm).abs() <= d.6 / 2 + 650);
            if !covered {
                doors.push((
                    p.x_mm,
                    b.min_z,
                    p.x_mm,
                    b.min_z - 1_350,
                    p.x_mm,
                    b.min_z + 1_350,
                    2_000,
                ));
            }
        } else if (p.x_mm - b.min_x).abs() <= wall_tol {
            let covered = doors
                .iter()
                .any(|d| (d.0 - b.min_x).abs() <= 900 && (d.1 - p.z_mm).abs() <= d.6 / 2 + 650);
            if !covered {
                doors.push((
                    b.min_x,
                    p.z_mm,
                    b.min_x - 1_350,
                    p.z_mm,
                    b.min_x + 1_350,
                    p.z_mm,
                    2_000,
                ));
            }
        } else if (p.x_mm - b.max_x).abs() <= wall_tol {
            let covered = doors
                .iter()
                .any(|d| (d.0 - b.max_x).abs() <= 900 && (d.1 - p.z_mm).abs() <= d.6 / 2 + 650);
            if !covered {
                doors.push((
                    b.max_x,
                    p.z_mm,
                    b.max_x + 1_350,
                    p.z_mm,
                    b.max_x - 1_350,
                    p.z_mm,
                    2_000,
                ));
            }
        }
    }

    // Fallback south center entrance if building uses open colonnade
    if doors.is_empty() {
        let cx = (b.min_x + b.max_x) / 2;
        doors.push((cx, b.max_z, cx, b.max_z + 1_350, cx, b.max_z - 1_350, 2_400));
    }
    doors
}

/// Builds the complete `CivicVenueAnchor` registry across Qinghe Core Hub + all 18 outer macro cities.
pub fn build_civic_venue_registry(scene: &SettlementScene) -> Vec<CivicVenueAnchor> {
    let mut venues = Vec::new();
    let mut next_id = 0u16;

    // 1. Walkable Qinghe Core Hub buildings (including all 8 W1 civic venues!)
    for b in &scene.buildings {
        let Some((kind, code, capabilities, slot_capacity)) = classify_qinghe_building(b) else {
            continue;
        };
        let doors = detect_building_doorways(scene, b);
        let primary_door = doors[0];
        let anchor_x = (b.min_x + b.max_x) / 2;
        let anchor_z = (b.min_z + b.max_z) / 2;
        let id = next_id;
        next_id += 1;
        venues.push(CivicVenueAnchor {
            id,
            code: code.to_owned(),
            name_zh: b.name_zh.to_owned(),
            region: WorldRegionId::QingheTown,
            kind,
            building_id: Some(b.id),
            floor_level: 0,
            anchor_x_mm: anchor_x,
            anchor_z_mm: anchor_z,
            entry_x_mm: primary_door.2,
            entry_z_mm: primary_door.3,
            elevation_mm: scene.building_base_y_mm(b.id),
            doorway_width_mm: primary_door.6,
            slot_capacity,
            capabilities,
            minimap_glyph_zh: kind.minimap_glyph_zh(),
        });
    }

    // 2. Primary Qinghe Canal Wharf & Public Wash-Wells
    if let Some(pier) = scene.piers.first() {
        let px = (pier.min_x + pier.max_x) / 2;
        let pz = (pier.min_z + pier.max_z) / 2;
        let entry_z = if pier.min_z > scene.canal_min_z + 2_000 {
            pier.max_z + 900
        } else {
            pier.min_z - 900
        };
        let id = next_id;
        next_id += 1;
        venues.push(CivicVenueAnchor {
            id,
            code: "venue.qinghe.canal_wharf".to_owned(),
            name_zh: "清河漕运码头".to_owned(),
            region: WorldRegionId::QingheTown,
            kind: CivicVenueKind::CanalWharf,
            building_id: None,
            floor_level: 0,
            anchor_x_mm: px,
            anchor_z_mm: pz,
            entry_x_mm: px,
            entry_z_mm: entry_z,
            elevation_mm: 120,
            doorway_width_mm: 0,
            slot_capacity: 8,
            capabilities: vec![
                SiteCapability::MarketWharf,
                SiteCapability::GrainMillGranary,
            ],
            minimap_glyph_zh: CivicVenueKind::CanalWharf.minimap_glyph_zh(),
        });
    }

    // 3. All 18 Outer Macro-Cities (`R14–R31`): flagship M102 cutaway halls + 54 W2 civic annexes
    for interior in &scene.macro_interiors {
        let ext_door = interior.doorways.iter().find(|d| d.from_room_id.is_none());
        let (entry_x, entry_z, door_w) = ext_door.map_or(
            (
                (interior.footprint_min_x_mm + interior.footprint_max_x_mm) / 2,
                interior.footprint_max_z_mm + 1_200,
                1_800,
            ),
            |d| (d.center_x_mm, d.center_z_mm + 1_200, d.width_mm),
        );
        let cx = (interior.footprint_min_x_mm + interior.footprint_max_x_mm) / 2;
        let cz = (interior.footprint_min_z_mm + interior.footprint_max_z_mm) / 2;
        let id = next_id;
        next_id += 1;
        venues.push(CivicVenueAnchor {
            id,
            code: format!("venue.macro.{}", interior.building_code),
            name_zh: interior.building_name_zh.clone(),
            region: interior.region,
            kind: CivicVenueKind::MacroCutawayHall,
            building_id: None,
            floor_level: 0,
            anchor_x_mm: cx,
            anchor_z_mm: cz,
            entry_x_mm: entry_x,
            entry_z_mm: entry_z,
            elevation_mm: interior.base_elev_mm + crate::FLAGSHIP_PLINTH_MM,
            doorway_width_mm: door_w,
            slot_capacity: 10,
            capabilities: vec![
                SiteCapability::FoodDining,
                SiteCapability::SleepHousing,
                SiteCapability::AcademyStudy,
            ],
            minimap_glyph_zh: CivicVenueKind::MacroCutawayHall.minimap_glyph_zh(),
        });
    }

    for annex in &scene.macro_civic_annexes {
        let (kind, caps) = match annex.kind {
            MacroAnnexKind::SanitationWellPavilion => (
                CivicVenueKind::MacroSanitationAnnex,
                vec![
                    SiteCapability::ToiletryLatrine,
                    SiteCapability::WashWellWater,
                    SiteCapability::BathingHygiene,
                    SiteCapability::SanitationDepot,
                ],
            ),
            MacroAnnexKind::SupplyGranaryDepot => (
                CivicVenueKind::MacroSupplyDepotAnnex,
                vec![
                    SiteCapability::GrainMillGranary,
                    SiteCapability::MarketWharf,
                ],
            ),
            MacroAnnexKind::LeisureTeaStage => (
                CivicVenueKind::MacroLeisureStageAnnex,
                vec![SiteCapability::TheaterLeisure, SiteCapability::FoodDining],
            ),
        };
        let id = next_id;
        next_id += 1;
        venues.push(CivicVenueAnchor {
            id,
            code: annex.code.clone(),
            name_zh: annex.name_zh.clone(),
            region: annex.region,
            kind,
            building_id: None,
            floor_level: 0,
            anchor_x_mm: annex.center_x_mm,
            anchor_z_mm: annex.center_z_mm,
            entry_x_mm: annex.entry_x_mm,
            entry_z_mm: annex.entry_z_mm,
            elevation_mm: annex.base_elev_mm,
            doorway_width_mm: 2_000,
            slot_capacity: 6,
            capabilities: caps,
            minimap_glyph_zh: kind.minimap_glyph_zh(),
        });
    }

    venues
}

/// Maps an interactive fixture `PropKind` to its primary `SiteCapability` for fixture-slot indexing.
pub const fn prop_kind_capability(kind: PropKind) -> Option<SiteCapability> {
    match kind {
        PropKind::InnBed => Some(SiteCapability::SleepHousing),
        PropKind::TeaTable | PropKind::BanquetTable | PropKind::ServingCounter => {
            Some(SiteCapability::FoodDining)
        }
        PropKind::WatermillStone | PropKind::GranarySackStack => {
            Some(SiteCapability::GrainMillGranary)
        }
        PropKind::SilkLoom | PropKind::ClothBoltRack => Some(SiteCapability::TextileTailor),
        PropKind::ForgeAnvil => Some(SiteCapability::SmithyCraft),
        PropKind::ApothecaryCabinet | PropKind::HerbDryingRack => {
            Some(SiteCapability::ClinicApothecary)
        }
        PropKind::TimberLatrineStall => Some(SiteCapability::ToiletryLatrine),
        PropKind::BathSteamTub => Some(SiteCapability::BathingHygiene),
        PropKind::StoneWell | PropKind::WashBasinStand | PropKind::WaterCistern => {
            Some(SiteCapability::WashWellWater)
        }
        PropKind::StorytellerStage | PropKind::TheaterBenchRow | PropKind::GuqinStand => {
            Some(SiteCapability::TheaterLeisure)
        }
        PropKind::NightsoilWaterYoke => Some(SiteCapability::SanitationDepot),
        PropKind::ScrollBookshelf => Some(SiteCapability::AcademyStudy),
        PropKind::WeaponRack | PropKind::WarDrum => Some(SiteCapability::PatrolYamen),
        _ => None,
    }
}

/// Canonical actor collision radius (`mm`) used to verify every `SettlementNavGraph` node and edge.
const NAV_ACTOR_RADIUS_MM: i32 = 360;
/// Maximum accepted Manhattan collision push (`mm`) for a snapped `SiteNode`.
const NAV_NODE_MAX_PUSH_MM: i32 = 40;
/// Maximum accepted Manhattan collision push (`mm`) along any non-bridge, non-stair `NavEdge`.
const NAV_EDGE_MAX_PUSH_MM: i32 = 120;

/// Evaluates real `SettlementScene` circle collision (`r = 360 mm`, `ignore_doors = true`) at
/// `(x_mm, z_mm)` on `(floor_level, building_id)` and returns `(pushed_x, pushed_z, manhattan_push_mm)`.
fn point_collision_push_mm(
    surface: &WalkSurface<'_>,
    x_mm: i32,
    z_mm: i32,
    floor_level: u8,
    building_id: Option<BuildingId>,
) -> (i32, i32, i32) {
    let mut rx = x_mm;
    let mut rz = z_mm;
    surface.project(&mut rx, &mut rz, floor_level, building_id);
    let push = (rx - x_mm).abs() + (rz - z_mm).abs();
    (rx, rz, push)
}

/// Fast local-window collision push matching `resolve_circle_collision_at_floor` for pre-filtered
/// building walls & solid props (`100×` faster during `LocalWalkGrid` rasterization & string-pulling).
#[inline]
fn fast_local_indoor_push_mm(
    x_mm: i32,
    z_mm: i32,
    guardrail: Option<(i32, i32, i32, i32)>,
    local_walls: &[(i32, i32, i32, i32)],
    local_props: &[(i32, i32, i32)],
) -> i32 {
    let mut rx = x_mm;
    let mut rz = z_mm;
    if let Some((gx0, gx1, gz0, gz1)) = guardrail {
        rx = rx.clamp(gx0, gx1);
        rz = rz.clamp(gz0, gz1);
    }
    for &(wx0, wx1, wz0, wz1) in local_walls {
        push_circle_out_of_aabb(&mut rx, &mut rz, NAV_ACTOR_RADIUS_MM, wx0, wx1, wz0, wz1);
    }
    for &(px, pz, pr) in local_props {
        push_circle_out_of_prop(&mut rx, &mut rz, NAV_ACTOR_RADIUS_MM, px, pz, pr);
    }
    (rx - x_mm).abs() + (rz - z_mm).abs()
}

/// Fast outer-macro-pad collision push (`|x| > 260 m || |z| > 260 m`, skipping Qinghe's 1,200 props
/// & 250 walls while running exact `resolve_macro_interior_collision`!).
#[inline]
fn fast_macro_push_mm(scene: &SettlementScene, x_mm: i32, z_mm: i32, elev_mm: i32) -> i32 {
    let mut rx = x_mm;
    let mut rz = z_mm;
    scene.resolve_macro_interior_collision(&mut rx, &mut rz, NAV_ACTOR_RADIUS_MM, elev_mm);
    (rx - x_mm).abs() + (rz - z_mm).abs()
}

/// Checks whether `(x_mm, z_mm)` lies inside any outer macro-city water plane (or off dry Lin'an support).
fn is_macro_water_blocked(region: WorldRegionId, x_mm: i32, z_mm: i32) -> bool {
    if region == WorldRegionId::LinanWestLake {
        return crate::linan::support(x_mm, z_mm).is_none();
    }
    if region == WorldRegionId::QingheTown {
        return false;
    }
    for &(wx0, wx1, wz0, wz1) in crate::macro_city_water_boxes_mm() {
        if x_mm > wx0 - 400 && x_mm < wx1 + 400 && z_mm > wz0 - 400 && z_mm < wz1 + 400 {
            return true;
        }
    }
    false
}

/// Checks whether a point is dry & clear of Qinghe canal/pond water (when outdoor on floor 0).
fn is_qinghe_water_blocked(
    scene: &SettlementScene,
    x_mm: i32,
    z_mm: i32,
    allow_bridge: bool,
) -> bool {
    if z_mm > scene.canal_min_z + 250 && z_mm < scene.canal_max_z - 250 {
        let on_bridge = allow_bridge
            && scene
                .bridges
                .iter()
                .any(|br| x_mm >= br.min_x + 200 && x_mm <= br.max_x - 200);
        if !on_bridge {
            return true;
        }
    }
    if x_mm > scene.pond.min_x - 200
        && x_mm < scene.pond.max_x + 200
        && z_mm > scene.pond.min_z - 200
        && z_mm < scene.pond.max_z + 200
        && !(allow_bridge && (18_300..=20_700).contains(&x_mm))
    {
        return true;
    }
    false
}

/// Pure-integer 16-direction unit offsets scaled by `1_000` (`cos, sin`).
const DIR16_PER_MILLE: [(i32, i32); 16] = [
    (1_000, 0),
    (924, 383),
    (707, 707),
    (383, 924),
    (0, 1_000),
    (-383, 924),
    (-707, 707),
    (-924, 383),
    (-1_000, 0),
    (-924, -383),
    (-707, -707),
    (-383, -924),
    (0, -1_000),
    (383, -924),
    (707, -707),
    (924, -383),
];

/// Snaps `(seed_x, seed_z)` to the nearest collision-free point (`push <= 40 mm` at `r = 360 mm`)
/// optionally constrained inside `bounds = Some((min_x, max_x, min_z, max_z))`.
fn snap_clear_point(
    surface: &WalkSurface<'_>,
    region: WorldRegionId,
    seed_x: i32,
    seed_z: i32,
    floor_level: u8,
    building_id: Option<BuildingId>,
    bounds: Option<(i32, i32, i32, i32)>,
) -> (i32, i32) {
    let scene = surface.scene();
    let macro_elev = if region != WorldRegionId::QingheTown {
        scene.ground_height_mm(seed_x, seed_z)
    } else {
        0
    };
    let valid_point = |x: i32, z: i32| -> bool {
        if let Some((x0, x1, z0, z1)) = bounds
            && (x < x0 || x > x1 || z < z0 || z > z1)
        {
            return false;
        }
        if region == WorldRegionId::QingheTown
            && floor_level == 0
            && building_id.is_none()
            && is_qinghe_water_blocked(scene, x, z, true)
        {
            return false;
        }
        if region != WorldRegionId::QingheTown {
            if is_macro_water_blocked(region, x, z) {
                return false;
            }
            return fast_macro_push_mm(scene, x, z, macro_elev) <= NAV_NODE_MAX_PUSH_MM;
        }
        point_collision_push_mm(surface, x, z, floor_level, building_id).2 <= NAV_NODE_MAX_PUSH_MM
    };

    if valid_point(seed_x, seed_z) {
        return (seed_x, seed_z);
    }

    // Fast path: follow collision push out up to 3 iterations.
    let mut px = seed_x;
    let mut pz = seed_z;
    for _ in 0..3 {
        let (nx, nz, push) = point_collision_push_mm(surface, px, pz, floor_level, building_id);
        px = nx;
        pz = nz;
        if push <= NAV_NODE_MAX_PUSH_MM {
            break;
        }
    }
    if valid_point(px, pz) {
        return (px, pz);
    }

    // Concentric 16-direction pure-integer ring search, returning closest clear point in first valid ring.
    let mut best: Option<(i64, i32, i32)> = None;
    for &radius in &[
        450, 850, 1_250, 1_650, 2_100, 2_600, 3_200, 3_900, 4_700, 5_600,
    ] {
        for &(dx, dz) in &DIR16_PER_MILLE {
            let cx = seed_x + ((i64::from(dx) * i64::from(radius)) / 1_000) as i32;
            let cz = seed_z + ((i64::from(dz) * i64::from(radius)) / 1_000) as i32;
            if valid_point(cx, cz) {
                let d = dist_2d_mm(seed_x, seed_z, cx, cz);
                if best.is_none_or(|(bd, _, _)| d < bd) {
                    best = Some((d, cx, cz));
                }
            }
        }
        if let Some((_, bx, bz)) = best {
            return (bx, bz);
        }
    }

    // Bounded interior grid fallback when a room has tight furniture around its center.
    if let Some((x0, x1, z0, z1)) = bounds {
        let step = 400;
        let mut gx = x0;
        while gx <= x1 {
            let mut gz = z0;
            while gz <= z1 {
                if valid_point(gx, gz) {
                    let d = dist_2d_mm(seed_x, seed_z, gx, gz);
                    if best.is_none_or(|(bd, _, _)| d < bd) {
                        best = Some((d, gx, gz));
                    }
                }
                gz += step;
            }
            gx += step;
        }
        if let Some((_, bx, bz)) = best {
            return (bx, bz);
        }
    }

    (px, pz)
}

/// Snaps a solid `FixtureSlot` prop `(prop_x, prop_z)` onto an unobstructed interaction apron
/// `~0.85 m` clear of the solid prop (`pr_mm + NAV_ACTOR_RADIUS_MM + margin`), preferring the
/// clear apron point closest to `(toward_x, toward_z)` (the room hub or street).
#[allow(clippy::too_many_arguments)]
fn snap_fixture_apron_point(
    surface: &WalkSurface<'_>,
    prop_x: i32,
    prop_z: i32,
    prop_radius_mm: i32,
    toward_x: i32,
    toward_z: i32,
    floor_level: u8,
    building_id: Option<BuildingId>,
    bounds: Option<(i32, i32, i32, i32)>,
) -> (i32, i32) {
    let scene = surface.scene();
    let valid_point = |x: i32, z: i32| -> bool {
        if let Some((x0, x1, z0, z1)) = bounds
            && (x < x0 || x > x1 || z < z0 || z > z1)
        {
            return false;
        }
        if floor_level == 0 && building_id.is_none() && is_qinghe_water_blocked(scene, x, z, false)
        {
            return false;
        }
        point_collision_push_mm(surface, x, z, floor_level, building_id).2 <= NAV_NODE_MAX_PUSH_MM
    };

    let base_r = (prop_radius_mm + NAV_ACTOR_RADIUS_MM + 120).max(850);
    // Try direct vector toward the room hub / street first (fast path: 1 collision check!).
    let vx = toward_x - prop_x;
    let vz = toward_z - prop_z;
    let vd =
        isqrt_u64((i64::from(vx) * i64::from(vx) + i64::from(vz) * i64::from(vz)) as u64) as i32;
    if vd > 100 {
        let tx = prop_x + ((i64::from(vx) * i64::from(base_r)) / i64::from(vd)) as i32;
        let tz = prop_z + ((i64::from(vz) * i64::from(base_r)) / i64::from(vd)) as i32;
        if valid_point(tx, tz) {
            return (tx, tz);
        }
    }

    let mut best: Option<(i64, i32, i32)> = None;
    for &extra in &[0, 320, 680, 1_100, 1_600] {
        let r = base_r + extra;
        for &(dx, dz) in &DIR16_PER_MILLE {
            let cx = prop_x + ((i64::from(dx) * i64::from(r)) / 1_000) as i32;
            let cz = prop_z + ((i64::from(dz) * i64::from(r)) / 1_000) as i32;
            if valid_point(cx, cz) {
                let score = dist_2d_mm(cx, cz, toward_x, toward_z);
                if best.is_none_or(|(bd, _, _)| score < bd) {
                    best = Some((score, cx, cz));
                }
            }
        }
        if let Some((_, bx, bz)) = best {
            return (bx, bz);
        }
    }

    snap_clear_point(
        surface,
        WorldRegionId::QingheTown,
        prop_x,
        prop_z,
        floor_level,
        building_id,
        bounds,
    )
}

/// Evaluates the maximum Manhattan collision push (`mm`) at `r = 360 mm` along segment `(ax, az) -> (bx, bz)`.
/// Returns `i32::MAX` if an outdoor non-bridge segment enters canal/pond water or an outer city water plane.
#[allow(clippy::too_many_arguments)]
fn segment_collision_max_push_mm(
    surface: &WalkSurface<'_>,
    region: WorldRegionId,
    ax: i32,
    az: i32,
    bx: i32,
    bz: i32,
    floor_level: u8,
    building_id: Option<BuildingId>,
    allow_bridge: bool,
) -> i32 {
    let scene = surface.scene();
    let dist = dist_2d_mm(ax, az, bx, bz);
    let step_len = if region == WorldRegionId::QingheTown {
        350
    } else {
        1_200
    };
    let steps = (dist / step_len).clamp(4, 96);
    let mut worst = 0i32;
    let macro_elev = if region != WorldRegionId::QingheTown {
        scene.ground_height_mm(ax, az)
    } else {
        0
    };
    for i in 0..=steps {
        let px = ax + (((bx - ax) as i64 * i) / steps) as i32;
        let pz = az + (((bz - az) as i64 * i) / steps) as i32;
        if floor_level == 0 && building_id.is_none() {
            if region == WorldRegionId::QingheTown {
                if is_qinghe_water_blocked(scene, px, pz, allow_bridge) {
                    return i32::MAX;
                }
            } else if is_macro_water_blocked(region, px, pz) {
                return i32::MAX;
            }
        }
        let push = if region != WorldRegionId::QingheTown {
            fast_macro_push_mm(scene, px, pz, macro_elev)
        } else {
            point_collision_push_mm(surface, px, pz, floor_level, building_id).2
        };
        if push > worst {
            worst = push;
        }
    }
    worst
}

/// Checks whether a straight outdoor segment between `(ax, az)` and `(bx, bz)` stays clear of
/// Qinghe's open canal water (unless on a bridge), Qixia Lotus Pond, solid walls, market stalls,
/// and all solid props (`resolve_circle_collision_at_floor(..., 360) <= 120 mm`).
fn outdoor_segment_clear(surface: &WalkSurface<'_>, ax: i32, az: i32, bx: i32, bz: i32) -> bool {
    segment_collision_max_push_mm(
        surface,
        WorldRegionId::QingheTown,
        ax,
        az,
        bx,
        bz,
        0,
        None,
        false,
    ) <= NAV_EDGE_MAX_PUSH_MM
}

/// Pure-integer bounded 2D collision walkability grid used to route collision-free indoor/outdoor
/// local detours (around tables, `影壁` privacy screens, theater benches, partition walls, stalls,
/// braziers, and M102 outer buildings) with zero floats and zero `HashMap`.
struct LocalWalkGrid {
    min_x: i32,
    min_z: i32,
    cell_mm: i32,
    nx: usize,
    nz: usize,
    walkable: Vec<bool>,
    use_local_indoor: bool,
    guardrail: Option<(i32, i32, i32, i32)>,
    local_walls: Vec<(i32, i32, i32, i32)>,
    local_props: Vec<(i32, i32, i32)>,
    macro_elev: i32,
}

impl LocalWalkGrid {
    #[allow(clippy::too_many_arguments)]
    fn build(
        surface: &WalkSurface<'_>,
        region: WorldRegionId,
        min_x: i32,
        max_x: i32,
        min_z: i32,
        max_z: i32,
        cell_mm: i32,
        floor_level: u8,
        building_id: Option<BuildingId>,
    ) -> Self {
        let scene = surface.scene();
        let nx = (((max_x - min_x).max(cell_mm)) / cell_mm + 1).clamp(2, 96) as usize;
        let nz = (((max_z - min_z).max(cell_mm)) / cell_mm + 1).clamp(2, 96) as usize;
        let mut walkable = vec![false; nx * nz];
        let mut use_local_indoor = false;
        let mut guardrail = None;
        let mut local_walls = Vec::new();
        let mut local_props = Vec::new();
        let mut macro_elev = 0i32;

        if region != WorldRegionId::QingheTown {
            macro_elev = scene.ground_height_mm((min_x + max_x) / 2, (min_z + max_z) / 2);
            for iz in 0..nz {
                let z = min_z + (iz as i32) * cell_mm;
                for ix in 0..nx {
                    let x = min_x + (ix as i32) * cell_mm;
                    if !is_macro_water_blocked(region, x, z)
                        && fast_macro_push_mm(scene, x, z, macro_elev) <= NAV_NODE_MAX_PUSH_MM
                    {
                        walkable[iz * nx + ix] = true;
                    }
                }
            }
        } else if let Some(bid) = building_id {
            use_local_indoor = true;
            let pad = 2_200;
            if floor_level > 0 {
                guardrail = scene.buildings.iter().find(|b| b.id == bid).map(|b| {
                    let inset = if floor_level >= 2 { 1_250 } else { 420 };
                    (
                        b.min_x + inset + NAV_ACTOR_RADIUS_MM,
                        b.max_x - inset - NAV_ACTOR_RADIUS_MM,
                        b.min_z + inset + NAV_ACTOR_RADIUS_MM,
                        b.max_z - inset - NAV_ACTOR_RADIUS_MM,
                    )
                });
            }
            local_walls = scene
                .walls
                .iter()
                .filter(|w| {
                    w.floor_level == floor_level
                        && w.max_x >= min_x - pad
                        && w.min_x <= max_x + pad
                        && w.max_z >= min_z - pad
                        && w.min_z <= max_z + pad
                })
                .map(|w| (w.min_x, w.max_x, w.min_z, w.max_z))
                .collect();
            if floor_level == 0 {
                for obs in &scene.static_obstacles {
                    if obs.base_y_mm <= 400
                        && obs.max_x >= min_x - pad
                        && obs.min_x <= max_x + pad
                        && obs.max_z >= min_z - pad
                        && obs.min_z <= max_z + pad
                    {
                        local_walls.push((obs.min_x, obs.max_x, obs.min_z, obs.max_z));
                    }
                }
            }
            local_props = scene
                .props
                .iter()
                .filter(|p| {
                    p.floor_level == floor_level
                        && p.blocks_route()
                        && p.x_mm >= min_x - pad
                        && p.x_mm <= max_x + pad
                        && p.z_mm >= min_z - pad
                        && p.z_mm <= max_z + pad
                })
                .map(|p| (p.x_mm, p.z_mm, p.kind.radius_mm()))
                .collect();
            for col in &scene.columns {
                if col.floor_level == floor_level
                    && col.x_mm >= min_x - pad
                    && col.x_mm <= max_x + pad
                    && col.z_mm >= min_z - pad
                    && col.z_mm <= max_z + pad
                {
                    local_props.push((col.x_mm, col.z_mm, col.radius_mm.max(140)));
                }
            }
            for iz in 0..nz {
                let z = min_z + (iz as i32) * cell_mm;
                for ix in 0..nx {
                    let x = min_x + (ix as i32) * cell_mm;
                    if fast_local_indoor_push_mm(x, z, guardrail, &local_walls, &local_props)
                        <= NAV_NODE_MAX_PUSH_MM
                    {
                        walkable[iz * nx + ix] = true;
                    }
                }
            }
        } else {
            for iz in 0..nz {
                let z = min_z + (iz as i32) * cell_mm;
                for ix in 0..nx {
                    let x = min_x + (ix as i32) * cell_mm;
                    if !is_qinghe_water_blocked(scene, x, z, false)
                        && point_collision_push_mm(surface, x, z, floor_level, building_id).2
                            <= NAV_NODE_MAX_PUSH_MM
                    {
                        walkable[iz * nx + ix] = true;
                    }
                }
            }
        }
        Self {
            min_x,
            min_z,
            cell_mm,
            nx,
            nz,
            walkable,
            use_local_indoor,
            guardrail,
            local_walls,
            local_props,
            macro_elev,
        }
    }

    #[inline]
    fn fast_point_push_mm(
        &self,
        surface: &WalkSurface<'_>,
        region: WorldRegionId,
        x_mm: i32,
        z_mm: i32,
        floor_level: u8,
        building_id: Option<BuildingId>,
    ) -> i32 {
        let scene = surface.scene();
        if region != WorldRegionId::QingheTown {
            fast_macro_push_mm(scene, x_mm, z_mm, self.macro_elev)
        } else if self.use_local_indoor {
            fast_local_indoor_push_mm(
                x_mm,
                z_mm,
                self.guardrail,
                &self.local_walls,
                &self.local_props,
            )
        } else {
            point_collision_push_mm(surface, x_mm, z_mm, floor_level, building_id).2
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn fast_segment_max_push_mm(
        &self,
        surface: &WalkSurface<'_>,
        region: WorldRegionId,
        ax: i32,
        az: i32,
        bx: i32,
        bz: i32,
        floor_level: u8,
        building_id: Option<BuildingId>,
    ) -> i32 {
        let scene = surface.scene();
        let dist = dist_2d_mm(ax, az, bx, bz);
        let step_len = if region == WorldRegionId::QingheTown {
            350
        } else {
            1_200
        };
        let steps = (dist / step_len).clamp(4, 96);
        let mut worst = 0i32;
        for i in 0..=steps {
            let px = ax + (((bx - ax) as i64 * i) / steps) as i32;
            let pz = az + (((bz - az) as i64 * i) / steps) as i32;
            if floor_level == 0 && building_id.is_none() {
                if region == WorldRegionId::QingheTown {
                    if is_qinghe_water_blocked(scene, px, pz, false) {
                        return i32::MAX;
                    }
                } else if is_macro_water_blocked(region, px, pz) {
                    return i32::MAX;
                }
            }
            let push = self.fast_point_push_mm(surface, region, px, pz, floor_level, building_id);
            if push > worst {
                worst = push;
            }
        }
        worst
    }

    #[inline]
    fn cell_center(&self, ix: usize, iz: usize) -> (i32, i32) {
        (
            self.min_x + (ix as i32) * self.cell_mm,
            self.min_z + (iz as i32) * self.cell_mm,
        )
    }

    fn nearest_walkable_cell(&self, x_mm: i32, z_mm: i32) -> Option<(usize, usize)> {
        let gx = ((x_mm - self.min_x + self.cell_mm / 2) / self.cell_mm)
            .clamp(0, (self.nx - 1) as i32) as usize;
        let gz = ((z_mm - self.min_z + self.cell_mm / 2) / self.cell_mm)
            .clamp(0, (self.nz - 1) as i32) as usize;
        if self.walkable[gz * self.nx + gx] {
            return Some((gx, gz));
        }
        let mut best: Option<(i64, usize, usize)> = None;
        for rad in 1..=6isize {
            for dz in -rad..=rad {
                for dx in -rad..=rad {
                    if dx.abs() != rad && dz.abs() != rad {
                        continue;
                    }
                    let ix = gx as isize + dx;
                    let iz = gz as isize + dz;
                    if ix < 0 || iz < 0 || ix >= self.nx as isize || iz >= self.nz as isize {
                        continue;
                    }
                    let (ux, uz) = (ix as usize, iz as usize);
                    if self.walkable[uz * self.nx + ux] {
                        let (cx, cz) = self.cell_center(ux, uz);
                        let d = dist_2d_mm(x_mm, z_mm, cx, cz);
                        if best.is_none_or(|(bd, _, _)| d < bd) {
                            best = Some((d, ux, uz));
                        }
                    }
                }
            }
            if let Some((_, ux, uz)) = best {
                return Some((ux, uz));
            }
        }
        None
    }

    /// Pure-integer 8-neighbor A* (with strict no-corner-cutting diagonal rule) followed by
    /// collision-verified string-pulling (`segment_collision_max_push_mm <= 120 mm`).
    /// Returns ONLY the intermediate corner waypoints between `(ax, az)` and `(bx, bz)`.
    #[allow(clippy::too_many_arguments)]
    fn route_intermediate_waypoints(
        &self,
        surface: &WalkSurface<'_>,
        region: WorldRegionId,
        ax: i32,
        az: i32,
        bx: i32,
        bz: i32,
        floor_level: u8,
        building_id: Option<BuildingId>,
    ) -> Option<Vec<(i32, i32)>> {
        let scene = surface.scene();
        let (sx, sz) = self.nearest_walkable_cell(ax, az)?;
        let (gx, gz) = self.nearest_walkable_cell(bx, bz)?;
        let total = self.nx * self.nz;
        let start_idx = sz * self.nx + sx;
        let goal_idx = gz * self.nx + gx;

        #[derive(Clone, Copy, Eq, PartialEq)]
        struct CellEntry {
            f: i64,
            g: i64,
            idx: usize,
        }
        impl Ord for CellEntry {
            fn cmp(&self, other: &Self) -> Ordering {
                other
                    .f
                    .cmp(&self.f)
                    .then_with(|| other.g.cmp(&self.g))
                    .then_with(|| other.idx.cmp(&self.idx))
            }
        }
        impl PartialOrd for CellEntry {
            fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
                Some(self.cmp(other))
            }
        }

        let mut g_best = vec![i64::MAX; total];
        let mut parent = vec![usize::MAX; total];
        let mut open = BinaryHeap::new();
        g_best[start_idx] = 0;
        let (gcx, gcz) = self.cell_center(gx, gz);
        let (scx, scz) = self.cell_center(sx, sz);
        open.push(CellEntry {
            f: dist_2d_mm(scx, scz, gcx, gcz),
            g: 0,
            idx: start_idx,
        });

        let step_card = i64::from(self.cell_mm);
        let step_diag = (i64::from(self.cell_mm) * 1414) / 1000;
        const OFFSETS: [(isize, isize, bool); 8] = [
            (1, 0, false),
            (-1, 0, false),
            (0, 1, false),
            (0, -1, false),
            (1, 1, true),
            (1, -1, true),
            (-1, 1, true),
            (-1, -1, true),
        ];

        while let Some(cur) = open.pop() {
            if cur.idx == goal_idx {
                break;
            }
            if cur.g > g_best[cur.idx] {
                continue;
            }
            let cx = (cur.idx % self.nx) as isize;
            let cz = (cur.idx / self.nx) as isize;
            for &(dx, dz, is_diag) in &OFFSETS {
                let nx_i = cx + dx;
                let nz_i = cz + dz;
                if nx_i < 0 || nz_i < 0 || nx_i >= self.nx as isize || nz_i >= self.nz as isize {
                    continue;
                }
                let (ux, uz) = (nx_i as usize, nz_i as usize);
                let nidx = uz * self.nx + ux;
                if !self.walkable[nidx] {
                    continue;
                }
                if is_diag {
                    let c1 = (cz as usize) * self.nx + ux;
                    let c2 = uz * self.nx + (cx as usize);
                    if !self.walkable[c1] || !self.walkable[c2] {
                        continue;
                    }
                }
                let (cur_x, cur_z) = self.cell_center(cx as usize, cz as usize);
                let (px, pz) = self.cell_center(ux, uz);
                // For coarse or diagonal steps, reject midpoint collisions so no step ever grazes a wall corner!
                if self.cell_mm > 450 || is_diag {
                    let mx = (cur_x + px) / 2;
                    let mz = (cur_z + pz) / 2;
                    if floor_level == 0 && building_id.is_none() {
                        let water_bad = if region == WorldRegionId::QingheTown {
                            is_qinghe_water_blocked(scene, mx, mz, false)
                        } else {
                            is_macro_water_blocked(region, mx, mz)
                        };
                        if water_bad {
                            continue;
                        }
                    }
                    if self.fast_point_push_mm(surface, region, mx, mz, floor_level, building_id)
                        > NAV_EDGE_MAX_PUSH_MM
                    {
                        continue;
                    }
                }
                let ng = cur.g + if is_diag { step_diag } else { step_card };
                if ng < g_best[nidx] {
                    g_best[nidx] = ng;
                    parent[nidx] = cur.idx;
                    let h = dist_2d_mm(px, pz, gcx, gcz);
                    open.push(CellEntry {
                        f: ng + h,
                        g: ng,
                        idx: nidx,
                    });
                }
            }
        }

        if start_idx != goal_idx && parent[goal_idx] == usize::MAX {
            return None;
        }

        let mut raw_pts = Vec::new();
        let mut cur = goal_idx;
        raw_pts.push((bx, bz));
        while cur != usize::MAX {
            let ux = cur % self.nx;
            let uz = cur / self.nx;
            raw_pts.push(self.cell_center(ux, uz));
            if cur == start_idx {
                break;
            }
            cur = parent[cur];
        }
        raw_pts.push((ax, az));
        raw_pts.reverse();

        // String-pull with strict `fast_segment_max_push_mm <= NAV_EDGE_MAX_PUSH_MM`;
        // abort (`None`) if any minimal hop STILL exceeds clearance so callers retry on a finer grid!
        let mut pulled = Vec::new();
        let mut i = 0usize;
        while i + 1 < raw_pts.len() {
            let mut found = None;
            for j in ((i + 1)..raw_pts.len()).rev() {
                if self.fast_segment_max_push_mm(
                    surface,
                    region,
                    raw_pts[i].0,
                    raw_pts[i].1,
                    raw_pts[j].0,
                    raw_pts[j].1,
                    floor_level,
                    building_id,
                ) <= NAV_EDGE_MAX_PUSH_MM
                {
                    found = Some(j);
                    break;
                }
            }
            let next_j = found?;
            if next_j + 1 < raw_pts.len() {
                pulled.push(raw_pts[next_j]);
            }
            i = next_j;
        }
        Some(pulled)
    }
}

/// Inserts an intermediate clear waypoint node, reusing an existing nearby node ONLY when reuse
/// preserves strict `segment_collision_max_push_mm <= NAV_EDGE_MAX_PUSH_MM` from `(prev_x, prev_z)`.
#[allow(clippy::too_many_arguments)]
fn find_or_insert_detour_node(
    surface: &WalkSurface<'_>,
    nodes: &mut Vec<SiteNode>,
    adj: &mut Vec<Vec<NavEdge>>,
    kind: SiteNodeKind,
    region: WorldRegionId,
    x_mm: i32,
    z_mm: i32,
    y_mm: i32,
    floor_level: u8,
    building_id: Option<BuildingId>,
    venue_id: Option<u16>,
    prev_x: i32,
    prev_z: i32,
    next_x: i32,
    next_z: i32,
) -> u16 {
    for n in nodes.iter() {
        if n.region == region
            && n.floor_level == floor_level
            && n.building_id == building_id
            && n.capability.is_none()
            && dist_2d_mm(n.x_mm, n.z_mm, x_mm, z_mm) <= 180
            && segment_collision_max_push_mm(
                surface,
                region,
                prev_x,
                prev_z,
                n.x_mm,
                n.z_mm,
                floor_level,
                building_id,
                false,
            ) <= NAV_EDGE_MAX_PUSH_MM
            && segment_collision_max_push_mm(
                surface,
                region,
                n.x_mm,
                n.z_mm,
                next_x,
                next_z,
                floor_level,
                building_id,
                false,
            ) <= NAV_EDGE_MAX_PUSH_MM
        {
            return n.id;
        }
    }
    let id = nodes.len() as u16;
    nodes.push(SiteNode {
        id,
        kind,
        region,
        x_mm,
        z_mm,
        y_mm,
        floor_level,
        building_id,
        capability: None,
        venue_id,
        capacity: 6,
    });
    adj.push(Vec::new());
    id
}

impl SettlementNavGraph {
    /// Compiles a complete deterministic 3D door-to-door navigation graph from `SettlementScene`:
    /// streets, bridges, doorway portals, interior rooms (`1F–3F`), `StairDef` vertical edges,
    /// fixture slots, and outer macro-city civic annex anchors.
    pub fn from_scene(scene: &SettlementScene) -> Self {
        Self::from_surface(&WalkSurface::new(scene, NAV_ACTOR_RADIUS_MM))
    }

    fn from_surface(surface: &WalkSurface<'_>) -> Self {
        let scene = surface.scene();
        let mut nodes: Vec<SiteNode> = Vec::new();
        let mut adj: Vec<Vec<NavEdge>> = Vec::new();

        let add_node = |nodes: &mut Vec<SiteNode>,
                        adj: &mut Vec<Vec<NavEdge>>,
                        kind: SiteNodeKind,
                        region: WorldRegionId,
                        x_mm: i32,
                        z_mm: i32,
                        y_mm: i32,
                        floor_level: u8,
                        building_id: Option<BuildingId>,
                        capability: Option<SiteCapability>,
                        venue_id: Option<u16>,
                        capacity: u8|
         -> u16 {
            let id = nodes.len() as u16;
            nodes.push(SiteNode {
                id,
                kind,
                region,
                x_mm,
                z_mm,
                y_mm,
                floor_level,
                building_id,
                capability,
                venue_id,
                capacity,
            });
            adj.push(Vec::new());
            id
        };

        let link = |nodes: &[SiteNode],
                    adj: &mut [Vec<NavEdge>],
                    a: u16,
                    b: u16,
                    is_stair: bool,
                    is_doorway: bool,
                    is_bridge: bool| {
            if a == b {
                return;
            }
            let na = &nodes[a as usize];
            let nb = &nodes[b as usize];
            let mut cost =
                dist_3d_mm(na.x_mm, na.z_mm, na.y_mm, nb.x_mm, nb.z_mm, nb.y_mm).max(100);
            if is_stair {
                cost += 1_200;
            }
            // Realistic doorway threshold cost so street-to-street routes prefer public avenues
            // instead of cutting through unrelated building interiors (`+9 m` enter+exit deterrence),
            // while single-entry/exit building trips remain unaffected!
            if is_doorway {
                cost += 4_500;
            }
            if !adj[a as usize].iter().any(|e| e.to == b) {
                adj[a as usize].push(NavEdge {
                    to: b,
                    cost_mm: cost,
                    is_stair,
                    is_doorway,
                    is_bridge,
                });
            }
            if !adj[b as usize].iter().any(|e| e.to == a) {
                adj[b as usize].push(NavEdge {
                    to: a,
                    cost_mm: cost,
                    is_stair,
                    is_doorway,
                    is_bridge,
                });
            }
        };

        // Helper: connects two Qinghe outdoor floor-0 nodes with strict real collision clearance
        // (`segment_collision_max_push_mm <= 120 mm`), routing via a bounded pure-integer 2D
        // walkability grid detour (with fine `250 mm` fallback) whenever a stall, brazier, or wall
        // blocks the straight line.
        let link_clear_outdoor =
            |nodes: &mut Vec<SiteNode>, adj: &mut Vec<Vec<NavEdge>>, a: u16, b: u16| -> bool {
                let (ax, az) = (nodes[a as usize].x_mm, nodes[a as usize].z_mm);
                let (bx, bz) = (nodes[b as usize].x_mm, nodes[b as usize].z_mm);
                if outdoor_segment_clear(surface, ax, az, bx, bz) {
                    link(nodes, adj, a, b, false, false, false);
                    return true;
                }
                let pad = 6_000;
                let gx0 = ax.min(bx) - pad;
                let gx1 = ax.max(bx) + pad;
                let gz0 = az.min(bz) - pad;
                let gz1 = az.max(bz) + pad;
                let max_span = (gx1 - gx0).max(gz1 - gz0);
                let cell = if max_span <= 20_000 { 450 } else { 650 };
                let grid = LocalWalkGrid::build(
                    surface,
                    WorldRegionId::QingheTown,
                    gx0,
                    gx1,
                    gz0,
                    gz1,
                    cell,
                    0,
                    None,
                );
                let wps = grid
                    .route_intermediate_waypoints(
                        surface,
                        WorldRegionId::QingheTown,
                        ax,
                        az,
                        bx,
                        bz,
                        0,
                        None,
                    )
                    .or_else(|| {
                        let fpad = 3_600;
                        let fgx0 = ax.min(bx) - fpad;
                        let fgx1 = ax.max(bx) + fpad;
                        let fgz0 = az.min(bz) - fpad;
                        let fgz1 = az.max(bz) + fpad;
                        let fspan = (fgx1 - fgx0).max(fgz1 - fgz0);
                        let fcell = if fspan <= 16_000 { 250 } else { 350 };
                        let fine = LocalWalkGrid::build(
                            surface,
                            WorldRegionId::QingheTown,
                            fgx0,
                            fgx1,
                            fgz0,
                            fgz1,
                            fcell,
                            0,
                            None,
                        );
                        fine.route_intermediate_waypoints(
                            surface,
                            WorldRegionId::QingheTown,
                            ax,
                            az,
                            bx,
                            bz,
                            0,
                            None,
                        )
                    });
                let Some(wps) = wps else {
                    return false;
                };
                let mut prev = a;
                for idx in 0..wps.len() {
                    let (wx, wz) = wps[idx];
                    let (px, pz) = (nodes[prev as usize].x_mm, nodes[prev as usize].z_mm);
                    let (nx, nz) = if idx + 1 < wps.len() {
                        wps[idx + 1]
                    } else {
                        (bx, bz)
                    };
                    let wy = scene.ground_height_mm(wx, wz);
                    let wid = find_or_insert_detour_node(
                        surface,
                        nodes,
                        adj,
                        SiteNodeKind::StreetJunction,
                        WorldRegionId::QingheTown,
                        wx,
                        wz,
                        wy,
                        0,
                        None,
                        None,
                        px,
                        pz,
                        nx,
                        nz,
                    );
                    link(nodes, adj, prev, wid, false, false, false);
                    prev = wid;
                }
                link(nodes, adj, prev, b, false, false, false);
                true
            };

        // 1. Qinghe Core Street & Boulevard Junction Spine (floor 0, 100% collision-snapped)
        //    (a) Grand Market Street (`z = 7_500 mm`, south of stalls / north of canal quay)
        let market_xs = [
            -34_100, -13_100, -4_400, 8_200, 20_500, 23_900, 33_000, 45_100, 52_900, 62_200,
        ];
        let mut market_ids = Vec::with_capacity(market_xs.len());
        for &mx in &market_xs {
            let (sx, sz) = snap_clear_point(
                surface,
                WorldRegionId::QingheTown,
                mx,
                7_500,
                0,
                None,
                Some((mx - 1_500, mx + 1_500, 6_600, 8_600)),
            );
            let nid = add_node(
                &mut nodes,
                &mut adj,
                SiteNodeKind::StreetJunction,
                WorldRegionId::QingheTown,
                sx,
                sz,
                scene.ground_height_mm(sx, sz),
                0,
                None,
                None,
                None,
                8,
            );
            market_ids.push(nid);
        }
        for win in market_ids.windows(2) {
            link_clear_outdoor(&mut nodes, &mut adj, win[0], win[1]);
        }

        //    (a2) East North-Storefront Promenade (`z = -600 mm`, strictly EAST of `清河酒楼` `max_x = +6_000`!):
        //         Unobstructed sidewalk fronting Six Doors Yamen, Apothecary, Smithy & Textile Workshop so
        //         storefront doorways NEVER cut diagonally through Long Street market stalls!
        let north_prom_xs = [
            8_200, 14_800, 20_500, 28_500, 39_100, 45_100, 50_700, 62_200,
        ];
        let mut north_prom_ids = Vec::with_capacity(north_prom_xs.len());
        for &px in &north_prom_xs {
            let (sx, sz) = snap_clear_point(
                surface,
                WorldRegionId::QingheTown,
                px,
                -600,
                0,
                None,
                Some((px - 1_400, px + 1_400, -1_250, 250)),
            );
            let nid = add_node(
                &mut nodes,
                &mut adj,
                SiteNodeKind::StreetJunction,
                WorldRegionId::QingheTown,
                sx,
                sz,
                scene.ground_height_mm(sx, sz),
                0,
                None,
                None,
                None,
                8,
            );
            north_prom_ids.push(nid);
        }
        for win in north_prom_ids.windows(2) {
            link_clear_outdoor(&mut nodes, &mut adj, win[0], win[1]);
        }

        //    (b) Northern Artisan Boulevard (`z = -21_200 mm`, fronting dwellings & north latrine)
        let north_xs = [
            -34_100, -19_700, -13_100, -11_200, -4_500, 8_200, 16_000, 20_500, 34_200, 45_100,
            50_800, 62_200,
        ];
        let mut north_ids = Vec::with_capacity(north_xs.len());
        for &nx in &north_xs {
            let (sx, sz) = snap_clear_point(
                surface,
                WorldRegionId::QingheTown,
                nx,
                -21_200,
                0,
                None,
                Some((nx - 1_400, nx + 1_400, -22_400, -19_800)),
            );
            let nid = add_node(
                &mut nodes,
                &mut adj,
                SiteNodeKind::StreetJunction,
                WorldRegionId::QingheTown,
                sx,
                sz,
                scene.ground_height_mm(sx, sz),
                0,
                None,
                None,
                None,
                8,
            );
            north_ids.push(nid);
        }
        for win in north_ids.windows(2) {
            link_clear_outdoor(&mut nodes, &mut adj, win[0], win[1]);
        }

        //    (c) Direct stall-free North-South Avenues linking Market Street (`z = 7_500`) <->
        //        East Promenade (`z = -600`) <-> Northern Boulevard (`z = -21_200`).
        //        Strictly avoids the Breakfast-Stall-blocked `x = 8_200` cut across Long Street!
        //        (West Timber `-34.1m`, West Winehouse `-13.1m`: straight Market <-> North Blvd;
        //         Yamen/Apothecary `20.5m`, Smithy/Textile `45.1m`, East Perimeter `62.2m`:
        //         Market <-> Promenade <-> North Blvd closing the eastern ring with 0 dead ends;
        //         Winehouse/Yamen `8.2m`: Promenade <-> North Blvd only, strictly north of stalls!)
        link_clear_outdoor(&mut nodes, &mut adj, market_ids[0], north_ids[0]); // -34_100
        link_clear_outdoor(&mut nodes, &mut adj, market_ids[1], north_ids[2]); // -13_100
        link_clear_outdoor(&mut nodes, &mut adj, north_prom_ids[0], north_ids[5]); // 8_200 (north of stalls!)
        link_clear_outdoor(&mut nodes, &mut adj, market_ids[4], north_prom_ids[2]); // 20_500 south leg
        link_clear_outdoor(&mut nodes, &mut adj, north_prom_ids[2], north_ids[7]); // 20_500 north leg
        link_clear_outdoor(&mut nodes, &mut adj, market_ids[7], north_prom_ids[5]); // 45_100 south leg
        link_clear_outdoor(&mut nodes, &mut adj, north_prom_ids[5], north_ids[9]); // 45_100 north leg
        link_clear_outdoor(&mut nodes, &mut adj, market_ids[9], north_prom_ids[7]); // 62_200 east ring south leg
        link_clear_outdoor(&mut nodes, &mut adj, north_prom_ids[7], north_ids[11]); // 62_200 east ring north leg
        // Winehouse south apron waypoint (`(-4_400, 2_200)`) cleanly linking Hongqiao Market Street
        // straight up to `清河酒楼` main south doorway (`max_z = 500`) without touching wine stalls!
        let (wsx, wsz) = snap_clear_point(
            surface,
            WorldRegionId::QingheTown,
            -4_400,
            2_200,
            0,
            None,
            Some((-6_000, -3_200, 1_400, 3_600)),
        );
        let winehouse_south_plaza = add_node(
            &mut nodes,
            &mut adj,
            SiteNodeKind::StreetJunction,
            WorldRegionId::QingheTown,
            wsx,
            wsz,
            scene.ground_height_mm(wsx, wsz),
            0,
            None,
            None,
            None,
            8,
        );
        link_clear_outdoor(&mut nodes, &mut adj, market_ids[2], winehouse_south_plaza);

        //    (d) South Canal Quay (`z = 21_200`), open garden bypasses (`x = 4_400`, `x = 37_000`, `x = 51_100`),
        //        and South Boulevard (`z = 44_600`, clear of Qixia South Gate pillars at `43_800`)!
        let south_quay_xs = [
            -34_100, -26_200, -4_400, 4_400, 19_500, 23_900, 37_000, 51_100,
        ];
        let mut south_quay_ids = Vec::with_capacity(south_quay_xs.len());
        for &sx in &south_quay_xs {
            let (qx, qz) = snap_clear_point(
                surface,
                WorldRegionId::QingheTown,
                sx,
                21_200,
                0,
                None,
                Some((sx - 1_200, sx + 1_200, 20_400, 22_000)),
            );
            let nid = add_node(
                &mut nodes,
                &mut adj,
                SiteNodeKind::StreetJunction,
                WorldRegionId::QingheTown,
                qx,
                qz,
                scene.ground_height_mm(qx, qz),
                0,
                None,
                None,
                None,
                8,
            );
            south_quay_ids.push(nid);
        }
        for win in south_quay_ids.windows(2) {
            link_clear_outdoor(&mut nodes, &mut adj, win[0], win[1]);
        }

        let south_blvd_xs = [
            -34_100, -17_800, -4_400, 4_400, 19_500, 37_000, 41_600, 51_100, 56_100,
        ];
        let mut south_blvd_ids = Vec::with_capacity(south_blvd_xs.len());
        for &sx in &south_blvd_xs {
            let (bx, bz) = snap_clear_point(
                surface,
                WorldRegionId::QingheTown,
                sx,
                44_600,
                0,
                None,
                Some((sx - 1_400, sx + 1_400, 43_200, 45_800)),
            );
            let nid = add_node(
                &mut nodes,
                &mut adj,
                SiteNodeKind::StreetJunction,
                WorldRegionId::QingheTown,
                bx,
                bz,
                scene.ground_height_mm(bx, bz),
                0,
                None,
                None,
                None,
                8,
            );
            south_blvd_ids.push(nid);
        }
        for win in south_blvd_ids.windows(2) {
            link_clear_outdoor(&mut nodes, &mut adj, win[0], win[1]);
        }

        // South N-S connectors: West Timber lane (`-34.1m`), Watermill-Bathhouse lane (`z=33.0m`),
        // Hongqiao South Ave (`-4.4m`), Qixia West Outer Walk (`x=4.4m`), Qixia Pond Causeway (`x=19.5m`),
        // Qixia East Alley (`x=37.0m` + East Moon Gate), and Theater-Latrine East Alley (`x=50.8m`).
        let add_snapped_street = |nodes: &mut Vec<SiteNode>,
                                  adj: &mut Vec<Vec<NavEdge>>,
                                  x: i32,
                                  z: i32,
                                  cap: u8|
         -> u16 {
            let (sx, sz) = snap_clear_point(
                surface,
                WorldRegionId::QingheTown,
                x,
                z,
                0,
                None,
                Some((x - 1_500, x + 1_500, z - 1_500, z + 1_500)),
            );
            add_node(
                nodes,
                adj,
                SiteNodeKind::StreetJunction,
                WorldRegionId::QingheTown,
                sx,
                sz,
                scene.ground_height_mm(sx, sz),
                0,
                None,
                None,
                None,
                cap,
            )
        };
        let qixia_west_mid = add_snapped_street(&mut nodes, &mut adj, 4_400, 34_000, 6);
        let qixia_west_gate_in = add_snapped_street(&mut nodes, &mut adj, 8_200, 34_000, 6);
        let qixia_sw_walk = add_snapped_street(&mut nodes, &mut adj, 8_400, 41_400, 6);
        let qixia_east_gate_in = add_snapped_street(&mut nodes, &mut adj, 34_000, 34_000, 6);
        let qixia_se_walk = add_snapped_street(&mut nodes, &mut adj, 33_400, 41_400, 6);
        let qixia_east_alley = add_snapped_street(&mut nodes, &mut adj, 37_000, 34_000, 6);
        let theater_east_alley = add_snapped_street(&mut nodes, &mut adj, 51_100, 34_000, 6);
        let west_mill_lane = add_snapped_street(&mut nodes, &mut adj, -26_200, 33_000, 6);
        let west_timber_mid = add_snapped_street(&mut nodes, &mut adj, -34_100, 33_000, 6);
        let sw_court_east = add_snapped_street(&mut nodes, &mut adj, -34_100, 36_900, 6);
        let sw_court_mid = add_snapped_street(&mut nodes, &mut adj, -47_100, 36_900, 6);
        let hongqiao_south_mid = add_snapped_street(&mut nodes, &mut adj, -4_400, 33_000, 8);
        let academy_gate_node = add_snapped_street(&mut nodes, &mut adj, 19_500, 49_200, 6);

        link_clear_outdoor(&mut nodes, &mut adj, south_quay_ids[0], west_timber_mid);
        link_clear_outdoor(&mut nodes, &mut adj, west_timber_mid, sw_court_east);
        link_clear_outdoor(&mut nodes, &mut adj, sw_court_east, south_blvd_ids[0]);
        link_clear_outdoor(&mut nodes, &mut adj, sw_court_east, sw_court_mid);
        link_clear_outdoor(&mut nodes, &mut adj, west_timber_mid, west_mill_lane);
        link_clear_outdoor(&mut nodes, &mut adj, south_quay_ids[2], hongqiao_south_mid);
        link_clear_outdoor(&mut nodes, &mut adj, hongqiao_south_mid, south_blvd_ids[2]);
        link_clear_outdoor(&mut nodes, &mut adj, hongqiao_south_mid, west_mill_lane);
        link_clear_outdoor(&mut nodes, &mut adj, south_quay_ids[3], qixia_west_mid);
        link_clear_outdoor(&mut nodes, &mut adj, qixia_west_mid, qixia_west_gate_in);
        link_clear_outdoor(&mut nodes, &mut adj, qixia_west_gate_in, qixia_sw_walk);
        link_clear_outdoor(&mut nodes, &mut adj, qixia_sw_walk, south_blvd_ids[3]);
        link_clear_outdoor(&mut nodes, &mut adj, qixia_sw_walk, south_blvd_ids[4]);
        link_clear_outdoor(&mut nodes, &mut adj, qixia_west_mid, south_blvd_ids[3]);
        link(
            &nodes,
            &mut adj,
            south_quay_ids[4],
            south_blvd_ids[4],
            false,
            false,
            true,
        ); // Qixia Pond timber causeway
        link_clear_outdoor(&mut nodes, &mut adj, south_blvd_ids[4], academy_gate_node);
        // Open N-S lane at x = 37.0 m between Qixia East Wall & Opera Theater West Wall (+ East Moon Gate looped into Qixia SE Walk!)
        link_clear_outdoor(&mut nodes, &mut adj, south_quay_ids[6], qixia_east_alley);
        link_clear_outdoor(&mut nodes, &mut adj, qixia_east_alley, qixia_east_gate_in);
        link_clear_outdoor(&mut nodes, &mut adj, qixia_east_gate_in, qixia_se_walk);
        link_clear_outdoor(&mut nodes, &mut adj, qixia_se_walk, south_blvd_ids[4]);
        link_clear_outdoor(&mut nodes, &mut adj, qixia_se_walk, south_blvd_ids[5]);
        link_clear_outdoor(&mut nodes, &mut adj, qixia_east_alley, south_blvd_ids[5]);
        // Open N-S lane at x = 51.1 m between Opera Theater East Wall & South Latrine West Wall
        link_clear_outdoor(&mut nodes, &mut adj, south_quay_ids[7], theater_east_alley);
        link_clear_outdoor(&mut nodes, &mut adj, theater_east_alley, south_blvd_ids[7]);

        // 2. Canal Bridges (`scene.bridges`: West Timber, Qinghe Hongqiao, East Timber)
        for br in &scene.bridges {
            let bx = (br.min_x + br.max_x) / 2;
            let (bnx, bnz) = snap_clear_point(
                surface,
                WorldRegionId::QingheTown,
                bx,
                11_400,
                0,
                None,
                Some((br.min_x + 400, br.max_x - 400, 9_600, 11_700)),
            );
            let (bsx, bsz) = snap_clear_point(
                surface,
                WorldRegionId::QingheTown,
                bx,
                20_400,
                0,
                None,
                Some((br.min_x + 400, br.max_x - 400, 19_800, 21_400)),
            );
            let north_y = scene.ground_height_mm(bnx, bnz);
            let crown_y = scene.ground_height_mm(bx, 15_700);
            let south_y = scene.ground_height_mm(bsx, bsz);
            let bn = add_node(
                &mut nodes,
                &mut adj,
                SiteNodeKind::BridgePortal,
                WorldRegionId::QingheTown,
                bnx,
                bnz,
                north_y,
                0,
                None,
                None,
                None,
                6,
            );
            let bc = add_node(
                &mut nodes,
                &mut adj,
                SiteNodeKind::BridgePortal,
                WorldRegionId::QingheTown,
                bx,
                15_700,
                crown_y,
                0,
                None,
                None,
                None,
                6,
            );
            let bs = add_node(
                &mut nodes,
                &mut adj,
                SiteNodeKind::BridgePortal,
                WorldRegionId::QingheTown,
                bsx,
                bsz,
                south_y,
                0,
                None,
                None,
                None,
                6,
            );
            link(&nodes, &mut adj, bn, bc, false, false, true);
            link(&nodes, &mut adj, bc, bs, false, false, true);

            // Attach north portal to nearest Market Street junction & south portal to nearest South Quay junction
            if let Some(&m_id) = market_ids.iter().min_by_key(|&&id| {
                dist_2d_mm(nodes[id as usize].x_mm, nodes[id as usize].z_mm, bnx, bnz)
            }) {
                link_clear_outdoor(&mut nodes, &mut adj, m_id, bn);
            }
            if let Some(&s_id) = south_quay_ids.iter().min_by_key(|&&id| {
                dist_2d_mm(nodes[id as usize].x_mm, nodes[id as usize].z_mm, bsx, bsz)
            }) {
                link_clear_outdoor(&mut nodes, &mut adj, bs, s_id);
            }
        }

        let street_node_count = nodes.len();

        // Map BuildingId -> venue_id and BuildingId -> bounds for fast lookup
        let mut building_venue: BTreeMap<BuildingId, u16> = BTreeMap::new();
        for v in &scene.civic_venues {
            if let Some(bid) = v.building_id {
                building_venue.insert(bid, v.id);
            }
        }
        let mut building_bounds: BTreeMap<BuildingId, (i32, i32, i32, i32)> = BTreeMap::new();
        for b in &scene.buildings {
            building_bounds.insert(b.id, (b.min_x, b.max_x, b.min_z, b.max_z));
        }

        // Lazy per-(building_id, floor_level) pure-integer walkability grid caches (coarse + fine).
        let mut floor_grids: BTreeMap<(BuildingId, u8), LocalWalkGrid> = BTreeMap::new();
        let mut fine_floor_grids: BTreeMap<(BuildingId, u8), LocalWalkGrid> = BTreeMap::new();
        let link_clear_indoor =
            |nodes: &mut Vec<SiteNode>,
             adj: &mut Vec<Vec<NavEdge>>,
             floor_grids: &mut BTreeMap<(BuildingId, u8), LocalWalkGrid>,
             fine_floor_grids: &mut BTreeMap<(BuildingId, u8), LocalWalkGrid>,
             bid: BuildingId,
             floor_level: u8,
             base_y: i32,
             venue_id: Option<u16>,
             a: u16,
             b_node: u16,
             is_doorway: bool| {
                let (ax, az) = (nodes[a as usize].x_mm, nodes[a as usize].z_mm);
                let (bx, bz) = (nodes[b_node as usize].x_mm, nodes[b_node as usize].z_mm);
                let grid = floor_grids.entry((bid, floor_level)).or_insert_with(|| {
                    let (min_x, max_x, min_z, max_z) =
                        building_bounds.get(&bid).copied().unwrap_or((
                            ax.min(bx) - 2_000,
                            ax.max(bx) + 2_000,
                            az.min(bz) - 2_000,
                            az.max(bz) + 2_000,
                        ));
                    let span = (max_x - min_x).max(max_z - min_z);
                    let cell = if span <= 16_000 { 400 } else { 550 };
                    LocalWalkGrid::build(
                        surface,
                        WorldRegionId::QingheTown,
                        min_x + 300,
                        max_x - 300,
                        min_z + 300,
                        max_z - 300,
                        cell,
                        floor_level,
                        Some(bid),
                    )
                });
                if grid.fast_segment_max_push_mm(
                    surface,
                    WorldRegionId::QingheTown,
                    ax,
                    az,
                    bx,
                    bz,
                    floor_level,
                    Some(bid),
                ) <= NAV_EDGE_MAX_PUSH_MM
                {
                    link(nodes, adj, a, b_node, false, is_doorway, false);
                    return;
                }
                let mut routed = grid.route_intermediate_waypoints(
                    surface,
                    WorldRegionId::QingheTown,
                    ax,
                    az,
                    bx,
                    bz,
                    floor_level,
                    Some(bid),
                );
                if routed.is_none() {
                    // Cached fine-grid fallback (`200 mm` across full building footprint)
                    let fine = fine_floor_grids
                        .entry((bid, floor_level))
                        .or_insert_with(|| {
                            let (min_x, max_x, min_z, max_z) =
                                building_bounds.get(&bid).copied().unwrap_or((
                                    ax.min(bx) - 2_400,
                                    ax.max(bx) + 2_400,
                                    az.min(bz) - 2_400,
                                    az.max(bz) + 2_400,
                                ));
                            let span = (max_x - min_x).max(max_z - min_z);
                            let fine_cell = if span <= 14_000 { 200 } else { 280 };
                            LocalWalkGrid::build(
                                surface,
                                WorldRegionId::QingheTown,
                                min_x + 280,
                                max_x - 280,
                                min_z + 280,
                                max_z - 280,
                                fine_cell,
                                floor_level,
                                Some(bid),
                            )
                        });
                    routed = fine.route_intermediate_waypoints(
                        surface,
                        WorldRegionId::QingheTown,
                        ax,
                        az,
                        bx,
                        bz,
                        floor_level,
                        Some(bid),
                    );
                }
                if let Some(wps) = routed {
                    let mut prev = a;
                    for idx in 0..wps.len() {
                        let (wx, wz) = wps[idx];
                        let (px, pz) = (nodes[prev as usize].x_mm, nodes[prev as usize].z_mm);
                        let (nx, nz) = if idx + 1 < wps.len() {
                            wps[idx + 1]
                        } else {
                            (bx, bz)
                        };
                        let wid = find_or_insert_detour_node(
                            surface,
                            nodes,
                            adj,
                            SiteNodeKind::RoomInterior,
                            WorldRegionId::QingheTown,
                            wx,
                            wz,
                            base_y,
                            floor_level,
                            Some(bid),
                            venue_id,
                            px,
                            pz,
                            nx,
                            nz,
                        );
                        link(nodes, adj, prev, wid, false, is_doorway, false);
                        prev = wid;
                    }
                    link(nodes, adj, prev, b_node, false, is_doorway, false);
                }
            };

        // 3. Walkable Qinghe Buildings: Collision-Snapped Doorway Portals, 1F–3F Rooms & Stairs
        type RoomBoundsEntry = (u16, i32, i32, i32, i32);
        let mut building_floor_rooms: BTreeMap<(BuildingId, u8), Vec<RoomBoundsEntry>> =
            BTreeMap::new();

        for b in &scene.buildings {
            if b.is_background_shell {
                continue;
            }
            // Index Qinghe Core Hub walkable buildings (`x in [-64..+70 m], z in [-44..+70 m]`)
            let bcx = (b.min_x + b.max_x) / 2;
            let bcz = (b.min_z + b.max_z) / 2;
            if !(-64_000..=70_000).contains(&bcx) || !(-44_000..=70_000).contains(&bcz) {
                continue;
            }
            let venue_id = building_venue.get(&b.id).copied();
            let base_y = scene.building_base_y_mm(b.id);

            // (a) Floor-0 rooms (collision-snapped clear of central TeaTable / InkScreen / BanquetTable!)
            let mut f0_rooms = Vec::new();
            for r in scene.rooms.iter().filter(|r| r.building_id == b.id) {
                let raw_x = (r.min_x + r.max_x) / 2;
                let raw_z = (r.min_z + r.max_z) / 2;
                let inset = 380;
                let bounds = if r.max_x - r.min_x > inset * 2 && r.max_z - r.min_z > inset * 2 {
                    Some((
                        r.min_x + inset,
                        r.max_x - inset,
                        r.min_z + inset,
                        r.max_z - inset,
                    ))
                } else {
                    Some((r.min_x, r.max_x, r.min_z, r.max_z))
                };
                let (rx, rz) = snap_clear_point(
                    surface,
                    WorldRegionId::QingheTown,
                    raw_x,
                    raw_z,
                    0,
                    Some(b.id),
                    bounds,
                );
                let nid = add_node(
                    &mut nodes,
                    &mut adj,
                    SiteNodeKind::RoomInterior,
                    WorldRegionId::QingheTown,
                    rx,
                    rz,
                    base_y,
                    0,
                    Some(b.id),
                    None,
                    venue_id,
                    8,
                );
                f0_rooms.push((nid, r.min_x, r.max_x, r.min_z, r.max_z));
            }
            // Link rooms sharing the same building & floor 0 through real collision-free partition doorways
            for i in 0..f0_rooms.len() {
                for j in (i + 1)..f0_rooms.len() {
                    link_clear_indoor(
                        &mut nodes,
                        &mut adj,
                        &mut floor_grids,
                        &mut fine_floor_grids,
                        b.id,
                        0,
                        base_y,
                        venue_id,
                        f0_rooms[i].0,
                        f0_rooms[j].0,
                        true,
                    );
                }
            }
            building_floor_rooms.insert((b.id, 0), f0_rooms.clone());

            // (b) Upper-floor rooms (`floor_level >= 1`, collision-snapped clear of upper-floor props!)
            for ur in scene.upper_rooms.iter().filter(|r| r.building_id == b.id) {
                let raw_x = (ur.min_x + ur.max_x) / 2;
                let raw_z = (ur.min_z + ur.max_z) / 2;
                let uy = base_y + i32::from(ur.floor_level) * 3_450 + 50;
                let inset = if ur.floor_level >= 2 { 1_300 } else { 460 };
                let bounds = if ur.max_x - ur.min_x > inset * 2 && ur.max_z - ur.min_z > inset * 2 {
                    Some((
                        ur.min_x + inset,
                        ur.max_x - inset,
                        ur.min_z + inset,
                        ur.max_z - inset,
                    ))
                } else {
                    Some((ur.min_x, ur.max_x, ur.min_z, ur.max_z))
                };
                let (rx, rz) = snap_clear_point(
                    surface,
                    WorldRegionId::QingheTown,
                    raw_x,
                    raw_z,
                    ur.floor_level,
                    Some(b.id),
                    bounds,
                );
                let nid = add_node(
                    &mut nodes,
                    &mut adj,
                    SiteNodeKind::RoomInterior,
                    WorldRegionId::QingheTown,
                    rx,
                    rz,
                    uy,
                    ur.floor_level,
                    Some(b.id),
                    None,
                    venue_id,
                    6,
                );
                building_floor_rooms
                    .entry((b.id, ur.floor_level))
                    .or_default()
                    .push((nid, ur.min_x, ur.max_x, ur.min_z, ur.max_z));
            }
            for (&(bid, fl), list) in &building_floor_rooms {
                if bid == b.id && fl > 0 {
                    let uy = base_y + i32::from(fl) * 3_450 + 50;
                    for i in 0..list.len() {
                        for j in (i + 1)..list.len() {
                            link_clear_indoor(
                                &mut nodes,
                                &mut adj,
                                &mut floor_grids,
                                &mut fine_floor_grids,
                                b.id,
                                fl,
                                uy,
                                venue_id,
                                list[i].0,
                                list[j].0,
                                true,
                            );
                        }
                    }
                }
            }

            // (c) Doorway Portals (collision-snapped exterior threshold <-> clear passage <-> interior threshold)
            let doors = detect_building_doorways(scene, b);
            for (dx, dz, raw_out_x, raw_out_z, raw_in_x, raw_in_z, _w) in doors {
                // Find the cleanest aligned lateral nudge (0, ±260, ±520 mm) so out, in, AND out->in all clear!
                let is_ew_wall = (raw_out_z - raw_in_z).abs() >= (raw_out_x - raw_in_x).abs();
                let mut best_pair = (raw_out_x, raw_out_z, raw_in_x, raw_in_z);
                let mut best_score = i32::MAX;
                for &shift in &[0, 260, -260, 520, -520, 780, -780] {
                    let (cand_ox, cand_oz, cand_ix, cand_iz) = if is_ew_wall {
                        (raw_out_x + shift, raw_out_z, raw_in_x + shift, raw_in_z)
                    } else {
                        (raw_out_x, raw_out_z + shift, raw_in_x, raw_in_z + shift)
                    };
                    let p_out = point_collision_push_mm(surface, cand_ox, cand_oz, 0, None).2;
                    let p_in = point_collision_push_mm(surface, cand_ix, cand_iz, 0, Some(b.id)).2;
                    let p_seg = segment_collision_max_push_mm(
                        surface,
                        WorldRegionId::QingheTown,
                        cand_ox,
                        cand_oz,
                        cand_ix,
                        cand_iz,
                        0,
                        Some(b.id),
                        false,
                    );
                    let score = p_out.max(p_in).max(p_seg);
                    if score < best_score {
                        best_score = score;
                        best_pair = (cand_ox, cand_oz, cand_ix, cand_iz);
                        if score <= NAV_NODE_MAX_PUSH_MM {
                            break;
                        }
                    }
                }
                let (out_x, out_z) = snap_clear_point(
                    surface,
                    WorldRegionId::QingheTown,
                    best_pair.0,
                    best_pair.1,
                    0,
                    None,
                    Some((
                        best_pair.0 - 1_500,
                        best_pair.0 + 1_500,
                        best_pair.1 - 1_500,
                        best_pair.1 + 1_500,
                    )),
                );
                let (in_x, in_z) = snap_clear_point(
                    surface,
                    WorldRegionId::QingheTown,
                    best_pair.2,
                    best_pair.3,
                    0,
                    Some(b.id),
                    Some((b.min_x + 360, b.max_x - 360, b.min_z + 360, b.max_z - 360)),
                );
                let out_y = scene.ground_height_mm(out_x, out_z);
                let out_id = add_node(
                    &mut nodes,
                    &mut adj,
                    SiteNodeKind::DoorwayPortal,
                    WorldRegionId::QingheTown,
                    out_x,
                    out_z,
                    out_y,
                    0,
                    None,
                    None,
                    venue_id,
                    4,
                );
                let in_id = add_node(
                    &mut nodes,
                    &mut adj,
                    SiteNodeKind::DoorwayPortal,
                    WorldRegionId::QingheTown,
                    in_x,
                    in_z,
                    base_y,
                    0,
                    Some(b.id),
                    None,
                    venue_id,
                    4,
                );
                if segment_collision_max_push_mm(
                    surface,
                    WorldRegionId::QingheTown,
                    out_x,
                    out_z,
                    in_x,
                    in_z,
                    0,
                    Some(b.id),
                    false,
                ) <= NAV_EDGE_MAX_PUSH_MM
                {
                    link(&nodes, &mut adj, out_id, in_id, false, true, false);
                } else {
                    let door_grid = LocalWalkGrid::build(
                        surface,
                        WorldRegionId::QingheTown,
                        out_x.min(in_x) - 2_000,
                        out_x.max(in_x) + 2_000,
                        out_z.min(in_z) - 2_000,
                        out_z.max(in_z) + 2_000,
                        250,
                        0,
                        Some(b.id),
                    );
                    if let Some(wps) = door_grid.route_intermediate_waypoints(
                        surface,
                        WorldRegionId::QingheTown,
                        out_x,
                        out_z,
                        in_x,
                        in_z,
                        0,
                        Some(b.id),
                    ) {
                        let mut prev = out_id;
                        for idx in 0..wps.len() {
                            let (wx, wz) = wps[idx];
                            let (px, pz) = (nodes[prev as usize].x_mm, nodes[prev as usize].z_mm);
                            let (nx, nz) = if idx + 1 < wps.len() {
                                wps[idx + 1]
                            } else {
                                (in_x, in_z)
                            };
                            let wid = find_or_insert_detour_node(
                                surface,
                                &mut nodes,
                                &mut adj,
                                SiteNodeKind::DoorwayPortal,
                                WorldRegionId::QingheTown,
                                wx,
                                wz,
                                base_y,
                                0,
                                Some(b.id),
                                venue_id,
                                px,
                                pz,
                                nx,
                                nz,
                            );
                            link(&nodes, &mut adj, prev, wid, false, true, false);
                            prev = wid;
                        }
                        link(&nodes, &mut adj, prev, in_id, false, true, false);
                    } else {
                        link(&nodes, &mut adj, out_id, in_id, false, true, false);
                    }
                }

                // Connect interior doorway threshold to containing floor-0 room via collision-free route
                if let Some(&(r_id, _, _, _, _)) = f0_rooms
                    .iter()
                    .find(|&&(_, x0, x1, z0, z1)| {
                        in_x >= x0 && in_x <= x1 && in_z >= z0 && in_z <= z1
                    })
                    .or_else(|| {
                        f0_rooms.iter().min_by_key(|&&(nid, _, _, _, _)| {
                            dist_2d_mm(nodes[nid as usize].x_mm, nodes[nid as usize].z_mm, dx, dz)
                        })
                    })
                {
                    link_clear_indoor(
                        &mut nodes,
                        &mut adj,
                        &mut floor_grids,
                        &mut fine_floor_grids,
                        b.id,
                        0,
                        base_y,
                        venue_id,
                        in_id,
                        r_id,
                        true,
                    );
                }

                // Connect exterior doorway threshold to nearest unobstructed street/junction node(s)
                let mut street_cands: Vec<(i64, u16)> = (0..street_node_count as u16)
                    .filter(|&sid| nodes[sid as usize].kind == SiteNodeKind::StreetJunction)
                    .map(|sid| {
                        let sn = &nodes[sid as usize];
                        (dist_2d_mm(out_x, out_z, sn.x_mm, sn.z_mm), sid)
                    })
                    .collect();
                street_cands.sort_unstable();
                let mut attached = 0usize;
                for &(_d, sid) in street_cands.iter().take(8) {
                    let sn = &nodes[sid as usize];
                    if outdoor_segment_clear(surface, out_x, out_z, sn.x_mm, sn.z_mm) {
                        link(&nodes, &mut adj, out_id, sid, false, false, false);
                        attached += 1;
                        if attached >= 2 {
                            break;
                        }
                    }
                }
                if attached == 0 {
                    for &(_d, sid) in street_cands.iter().take(4) {
                        if link_clear_outdoor(&mut nodes, &mut adj, out_id, sid) {
                            break;
                        }
                    }
                }
            }

            // (d) Vertical `StairDef` edges linking floor_level `from_floor <-> to_floor`
            for st in scene.stairs.iter().filter(|st| st.building_id == b.id) {
                let (raw_bx, raw_bz, raw_tx, raw_tz) = match st.ascend_axis {
                    0 => (
                        st.min_x,
                        (st.min_z + st.max_z) / 2,
                        st.max_x,
                        (st.min_z + st.max_z) / 2,
                    ),
                    1 => (
                        st.max_x,
                        (st.min_z + st.max_z) / 2,
                        st.min_x,
                        (st.min_z + st.max_z) / 2,
                    ),
                    2 => (
                        (st.min_x + st.max_x) / 2,
                        st.min_z,
                        (st.min_x + st.max_x) / 2,
                        st.max_z,
                    ),
                    _ => (
                        (st.min_x + st.max_x) / 2,
                        st.max_z,
                        (st.min_x + st.max_x) / 2,
                        st.min_z,
                    ),
                };
                let (bx, bz) = snap_clear_point(
                    surface,
                    WorldRegionId::QingheTown,
                    raw_bx,
                    raw_bz,
                    st.from_floor,
                    Some(b.id),
                    Some((b.min_x + 360, b.max_x - 360, b.min_z + 360, b.max_z - 360)),
                );
                let (tx, tz) = snap_clear_point(
                    surface,
                    WorldRegionId::QingheTown,
                    raw_tx,
                    raw_tz,
                    st.to_floor,
                    Some(b.id),
                    Some((b.min_x + 360, b.max_x - 360, b.min_z + 360, b.max_z - 360)),
                );
                let bot_id = add_node(
                    &mut nodes,
                    &mut adj,
                    SiteNodeKind::StairLanding,
                    WorldRegionId::QingheTown,
                    bx,
                    bz,
                    st.base_y_mm,
                    st.from_floor,
                    Some(b.id),
                    None,
                    venue_id,
                    3,
                );
                let top_id = add_node(
                    &mut nodes,
                    &mut adj,
                    SiteNodeKind::StairLanding,
                    WorldRegionId::QingheTown,
                    tx,
                    tz,
                    st.top_y_mm,
                    st.to_floor,
                    Some(b.id),
                    None,
                    venue_id,
                    3,
                );
                link(&nodes, &mut adj, bot_id, top_id, true, false, false);

                if let Some(lower_rooms) = building_floor_rooms.get(&(b.id, st.from_floor))
                    && let Some(&(rid, _, _, _, _)) =
                        lower_rooms.iter().min_by_key(|&&(nid, _, _, _, _)| {
                            dist_2d_mm(nodes[nid as usize].x_mm, nodes[nid as usize].z_mm, bx, bz)
                        })
                {
                    link_clear_indoor(
                        &mut nodes,
                        &mut adj,
                        &mut floor_grids,
                        &mut fine_floor_grids,
                        b.id,
                        st.from_floor,
                        st.base_y_mm,
                        venue_id,
                        bot_id,
                        rid,
                        false,
                    );
                }
                if let Some(upper_rooms) = building_floor_rooms.get(&(b.id, st.to_floor))
                    && let Some(&(rid, _, _, _, _)) =
                        upper_rooms.iter().min_by_key(|&&(nid, _, _, _, _)| {
                            dist_2d_mm(nodes[nid as usize].x_mm, nodes[nid as usize].z_mm, tx, tz)
                        })
                {
                    link_clear_indoor(
                        &mut nodes,
                        &mut adj,
                        &mut floor_grids,
                        &mut fine_floor_grids,
                        b.id,
                        st.to_floor,
                        st.top_y_mm,
                        venue_id,
                        top_id,
                        rid,
                        false,
                    );
                }
            }
        }

        // 4. Interactive Fixture Slots snapped onto unobstructed interaction aprons (`~0.85 m` clear of props!)
        for p in &scene.props {
            if p.is_destroyed {
                continue;
            }
            let Some(cap) = prop_kind_capability(p.kind) else {
                continue;
            };
            let Some(bid) = p.building_id else {
                // Also index outdoor wash-wells near civic latrines
                if matches!(p.kind, PropKind::StoneWell | PropKind::NightsoilWaterYoke)
                    && p.x_mm.abs() <= 60_000
                    && p.z_mm.abs() <= 60_000
                {
                    let nearest_street = (0..street_node_count as u16)
                        .filter(|&id| nodes[id as usize].kind == SiteNodeKind::StreetJunction)
                        .min_by_key(|&id| {
                            let sn = &nodes[id as usize];
                            dist_2d_mm(sn.x_mm, sn.z_mm, p.x_mm, p.z_mm)
                        });
                    let (tx, tz) = nearest_street.map_or((p.x_mm, p.z_mm + 1_200), |sid| {
                        (nodes[sid as usize].x_mm, nodes[sid as usize].z_mm)
                    });
                    let (fx, fz) = snap_fixture_apron_point(
                        surface,
                        p.x_mm,
                        p.z_mm,
                        p.kind.radius_mm(),
                        tx,
                        tz,
                        0,
                        None,
                        None,
                    );
                    let fid = add_node(
                        &mut nodes,
                        &mut adj,
                        SiteNodeKind::FixtureSlot,
                        WorldRegionId::QingheTown,
                        fx,
                        fz,
                        scene.ground_height_mm(fx, fz),
                        0,
                        None,
                        Some(cap),
                        None,
                        2,
                    );
                    let mut street_cands: Vec<(i64, u16)> = (0..street_node_count as u16)
                        .filter(|&id| nodes[id as usize].kind == SiteNodeKind::StreetJunction)
                        .map(|id| {
                            let sn = &nodes[id as usize];
                            (dist_2d_mm(sn.x_mm, sn.z_mm, fx, fz), id)
                        })
                        .collect();
                    street_cands.sort_unstable();
                    let mut linked = false;
                    for &(_, sid) in street_cands.iter().take(6) {
                        let sn = &nodes[sid as usize];
                        if outdoor_segment_clear(surface, fx, fz, sn.x_mm, sn.z_mm) {
                            link(&nodes, &mut adj, fid, sid, false, false, false);
                            linked = true;
                            break;
                        }
                    }
                    if !linked {
                        for &(_, sid) in street_cands.iter().take(3) {
                            if link_clear_outdoor(&mut nodes, &mut adj, fid, sid) {
                                break;
                            }
                        }
                    }
                }
                continue;
            };
            let Some(floor_rooms) = building_floor_rooms.get(&(bid, p.floor_level)) else {
                continue;
            };
            let Some(&(rid, rx0, rx1, rz0, rz1)) = floor_rooms
                .iter()
                .find(|&&(_, x0, x1, z0, z1)| {
                    p.x_mm >= x0 && p.x_mm <= x1 && p.z_mm >= z0 && p.z_mm <= z1
                })
                .or_else(|| {
                    floor_rooms.iter().min_by_key(|&&(nid, _, _, _, _)| {
                        dist_2d_mm(
                            nodes[nid as usize].x_mm,
                            nodes[nid as usize].z_mm,
                            p.x_mm,
                            p.z_mm,
                        )
                    })
                })
            else {
                continue;
            };
            let inset = if p.floor_level >= 2 { 1_300 } else { 380 };
            let rbounds = if rx1 - rx0 > inset * 2 && rz1 - rz0 > inset * 2 {
                Some((rx0 + inset, rx1 - inset, rz0 + inset, rz1 - inset))
            } else {
                Some((rx0, rx1, rz0, rz1))
            };
            let (tx, tz) = (nodes[rid as usize].x_mm, nodes[rid as usize].z_mm);
            let (fx, fz) = snap_fixture_apron_point(
                surface,
                p.x_mm,
                p.z_mm,
                p.kind.radius_mm(),
                tx,
                tz,
                p.floor_level,
                Some(bid),
                rbounds,
            );
            let venue_id = building_venue.get(&bid).copied();
            let fy = nodes[rid as usize].y_mm;
            let fid = add_node(
                &mut nodes,
                &mut adj,
                SiteNodeKind::FixtureSlot,
                WorldRegionId::QingheTown,
                fx,
                fz,
                fy,
                p.floor_level,
                Some(bid),
                Some(cap),
                venue_id,
                1,
            );
            link_clear_indoor(
                &mut nodes,
                &mut adj,
                &mut floor_grids,
                &mut fine_floor_grids,
                bid,
                p.floor_level,
                fy,
                venue_id,
                fid,
                rid,
                false,
            );
        }

        // 4b. Qinghe Canal Wharf `SiteCapability::MarketWharf` anchor node snapped clear & linked to quay spine
        if let Some(wharf_v) = scene
            .civic_venues
            .iter()
            .find(|v| v.code == "venue.qinghe.canal_wharf")
        {
            let (wx, wz) = snap_clear_point(
                surface,
                WorldRegionId::QingheTown,
                wharf_v.entry_x_mm,
                9_000,
                0,
                None,
                Some((
                    wharf_v.entry_x_mm - 2_500,
                    wharf_v.entry_x_mm + 2_500,
                    7_200,
                    10_400,
                )),
            );
            let wid = add_node(
                &mut nodes,
                &mut adj,
                SiteNodeKind::FixtureSlot,
                WorldRegionId::QingheTown,
                wx,
                wz,
                scene.ground_height_mm(wx, wz),
                0,
                None,
                Some(SiteCapability::MarketWharf),
                Some(wharf_v.id),
                wharf_v.slot_capacity,
            );
            let mut cands: Vec<(i64, u16)> = (0..street_node_count as u16)
                .filter(|&id| nodes[id as usize].kind == SiteNodeKind::StreetJunction)
                .map(|id| {
                    let sn = &nodes[id as usize];
                    (dist_2d_mm(sn.x_mm, sn.z_mm, wx, wz), id)
                })
                .collect();
            cands.sort_unstable();
            let mut linked = false;
            for &(_, sid) in cands.iter().take(6) {
                let sn = &nodes[sid as usize];
                if outdoor_segment_clear(surface, wx, wz, sn.x_mm, sn.z_mm) {
                    link(&nodes, &mut adj, wid, sid, false, false, false);
                    linked = true;
                    break;
                }
            }
            if !linked {
                for &(_, sid) in cands.iter().take(3) {
                    if link_clear_outdoor(&mut nodes, &mut adj, wid, sid) {
                        break;
                    }
                }
            }
        }

        // 5. Outer Macro-City Civic Annex & Hall Local Graph Nodes (`18/18` outer cities)
        //    Uses dry arrival-gate & dry plaza perimeter hubs (never open water, monument cores, or
        //    hall-piercing shortcuts!), collision-snaps every RoomInterior inside Room 0, and routes
        //    every outer edge clear of M102 walls and water planes!
        let mut venue_by_code: BTreeMap<&str, u16> = BTreeMap::new();
        for v in &scene.civic_venues {
            venue_by_code.insert(v.code.as_str(), v.id);
        }
        let waygraph = crate::horizon_waygraph::continent_waygraph();
        let mut macro_hub_nodes: BTreeMap<u8, Vec<u16>> = BTreeMap::new();

        let link_clear_macro = |nodes: &mut Vec<SiteNode>,
                                adj: &mut Vec<Vec<NavEdge>>,
                                region: WorldRegionId,
                                elev_mm: i32,
                                a: u16,
                                b: u16,
                                is_doorway: bool|
         -> bool {
            let (ax, az) = (nodes[a as usize].x_mm, nodes[a as usize].z_mm);
            let (bx, bz) = (nodes[b as usize].x_mm, nodes[b as usize].z_mm);
            if segment_collision_max_push_mm(surface, region, ax, az, bx, bz, 0, None, false)
                <= NAV_EDGE_MAX_PUSH_MM
            {
                link(nodes, adj, a, b, false, is_doorway, false);
                return true;
            }
            let pad = if is_doorway { 3_000 } else { 14_000 };
            let gx0 = ax.min(bx) - pad;
            let gx1 = ax.max(bx) + pad;
            let gz0 = az.min(bz) - pad;
            let gz1 = az.max(bz) + pad;
            let span = (gx1 - gx0).max(gz1 - gz0);
            let cell = if is_doorway {
                350
            } else {
                (span / 56).clamp(900, 2_200)
            };
            let grid = LocalWalkGrid::build(surface, region, gx0, gx1, gz0, gz1, cell, 0, None);
            let wps = grid
                .route_intermediate_waypoints(surface, region, ax, az, bx, bz, 0, None)
                .or_else(|| {
                    let fine_cell = if is_doorway {
                        220
                    } else {
                        (span / 80).clamp(600, 1_400)
                    };
                    let fine = LocalWalkGrid::build(
                        surface, region, gx0, gx1, gz0, gz1, fine_cell, 0, None,
                    );
                    fine.route_intermediate_waypoints(surface, region, ax, az, bx, bz, 0, None)
                });
            let Some(wps) = wps else {
                return false;
            };
            let mut prev = a;
            for idx in 0..wps.len() {
                let (wx, wz) = wps[idx];
                let (px, pz) = (nodes[prev as usize].x_mm, nodes[prev as usize].z_mm);
                let (nx, nz) = if idx + 1 < wps.len() {
                    wps[idx + 1]
                } else {
                    (bx, bz)
                };
                let wid = find_or_insert_detour_node(
                    surface,
                    nodes,
                    adj,
                    SiteNodeKind::StreetJunction,
                    region,
                    wx,
                    wz,
                    elev_mm,
                    0,
                    None,
                    None,
                    px,
                    pz,
                    nx,
                    nz,
                );
                link(nodes, adj, prev, wid, false, is_doorway, false);
                prev = wid;
            }
            link(nodes, adj, prev, b, false, is_doorway, false);
            true
        };

        for interior in &scene.macro_interiors {
            let gate_nid = waygraph.destination_node_for_region(interior.region);
            let gate_node = &waygraph.nodes[gate_nid as usize];
            let (gx, gz) = snap_clear_point(
                surface,
                interior.region,
                gate_node.x_mm,
                gate_node.z_mm,
                0,
                None,
                None,
            );
            let mut dry_hubs = Vec::new();
            let gid = add_node(
                &mut nodes,
                &mut adj,
                SiteNodeKind::StreetJunction,
                interior.region,
                gx,
                gz,
                interior.base_elev_mm,
                0,
                None,
                None,
                None,
                16,
            );
            dry_hubs.push(gid);

            // For Lin'an West Lake, build the dry shore perimeter ring (North -> NE -> SE -> South -> SW -> NW)
            // so zero graph nodes or edges ever enter `linan::WATER`!
            if interior.region == WorldRegionId::LinanWestLake {
                let ring_pts = [
                    (1_924_000, 2_132_000),
                    (1_924_000, 2_268_000),
                    (1_850_000, 2_268_000),
                    (1_776_000, 2_268_000),
                    (1_776_000, 2_132_000),
                ];
                let mut prev = gid;
                for &(rx, rz) in &ring_pts {
                    let (srx, srz) =
                        snap_clear_point(surface, interior.region, rx, rz, 0, None, None);
                    let rid = add_node(
                        &mut nodes,
                        &mut adj,
                        SiteNodeKind::StreetJunction,
                        interior.region,
                        srx,
                        srz,
                        interior.base_elev_mm,
                        0,
                        None,
                        None,
                        None,
                        12,
                    );
                    link_clear_macro(
                        &mut nodes,
                        &mut adj,
                        interior.region,
                        interior.base_elev_mm,
                        prev,
                        rid,
                        false,
                    );
                    dry_hubs.push(rid);
                    prev = rid;
                }
                link_clear_macro(
                    &mut nodes,
                    &mut adj,
                    interior.region,
                    interior.base_elev_mm,
                    prev,
                    gid,
                    false,
                );
            } else {
                // Add dry plaza perimeter ring corners around the M102 hall & centerpiece monument
                // so hall & annexes NEVER link diagonally through M102 walls!
                let (ax, az) = (interior.anchor_x_mm, interior.anchor_z_mm);
                let ring_offsets = [
                    (-48_000, -48_000),
                    (48_000, -48_000),
                    (48_000, 48_000),
                    (-48_000, 48_000),
                ];
                let mut ring_ids = Vec::new();
                for &(dx, dz) in &ring_offsets {
                    let cx = ax + dx;
                    let cz = az + dz;
                    if is_macro_water_blocked(interior.region, cx, cz) {
                        continue;
                    }
                    let (srx, srz) =
                        snap_clear_point(surface, interior.region, cx, cz, 0, None, None);
                    if (srx - ax).abs() <= 9_200 && (srz - az).abs() <= 9_200 {
                        continue;
                    }
                    let rid = add_node(
                        &mut nodes,
                        &mut adj,
                        SiteNodeKind::StreetJunction,
                        interior.region,
                        srx,
                        srz,
                        interior.base_elev_mm,
                        0,
                        None,
                        None,
                        None,
                        12,
                    );
                    ring_ids.push(rid);
                    dry_hubs.push(rid);
                }
                for w in ring_ids.windows(2) {
                    link_clear_macro(
                        &mut nodes,
                        &mut adj,
                        interior.region,
                        interior.base_elev_mm,
                        w[0],
                        w[1],
                        false,
                    );
                }
                if ring_ids.len() >= 3 {
                    link_clear_macro(
                        &mut nodes,
                        &mut adj,
                        interior.region,
                        interior.base_elev_mm,
                        *ring_ids.last().unwrap(),
                        ring_ids[0],
                        false,
                    );
                }
                if let Some(&near_r) = ring_ids.iter().min_by_key(|&&rid| {
                    dist_2d_mm(nodes[rid as usize].x_mm, nodes[rid as usize].z_mm, gx, gz)
                }) {
                    link_clear_macro(
                        &mut nodes,
                        &mut adj,
                        interior.region,
                        interior.base_elev_mm,
                        gid,
                        near_r,
                        false,
                    );
                }
            }

            let hall_code = format!("venue.macro.{}", interior.building_code);
            let hall_vid = venue_by_code.get(hall_code.as_str()).copied();
            let ext_door = interior.doorways.iter().find(|d| d.from_room_id.is_none());
            let (raw_ex, raw_ez) = ext_door.map_or(
                (
                    (interior.footprint_min_x_mm + interior.footprint_max_x_mm) / 2,
                    interior.footprint_max_z_mm + 1_600,
                ),
                |d| (d.center_x_mm, d.center_z_mm + 1_600),
            );
            let (entry_x, entry_z) = snap_clear_point(
                surface,
                interior.region,
                raw_ex,
                raw_ez,
                0,
                None,
                Some((raw_ex - 1_600, raw_ex + 1_600, raw_ez - 600, raw_ez + 2_200)),
            );
            let hall_entry_id = add_node(
                &mut nodes,
                &mut adj,
                SiteNodeKind::DoorwayPortal,
                interior.region,
                entry_x,
                entry_z,
                interior.base_elev_mm,
                0,
                None,
                None,
                hall_vid,
                8,
            );

            // Place `RoomInterior` strictly inside Room 0 (`to_room_id`), aligned with the exterior
            // doorway and collision-snapped clear of interior tables & partition walls!
            let r0 = interior.rooms.first();
            let (raw_hx, raw_hz, r0_bounds) = if let Some(room) = r0 {
                let seed_x =
                    ext_door.map_or((room.min_x_mm + room.max_x_mm) / 2, |d| d.center_x_mm);
                let seed_z = ext_door.map_or((room.min_z_mm + room.max_z_mm) / 2, |d| {
                    (d.center_z_mm - 1_800).clamp(room.min_z_mm + 500, room.max_z_mm - 500)
                });
                (
                    seed_x,
                    seed_z,
                    Some((
                        room.min_x_mm + 450,
                        room.max_x_mm - 450,
                        room.min_z_mm + 450,
                        room.max_z_mm - 450,
                    )),
                )
            } else {
                (
                    (interior.footprint_min_x_mm + interior.footprint_max_x_mm) / 2,
                    (interior.footprint_min_z_mm + interior.footprint_max_z_mm) / 2,
                    None,
                )
            };
            let (hall_x, hall_z) =
                snap_clear_point(surface, interior.region, raw_hx, raw_hz, 0, None, r0_bounds);
            let hall_id = add_node(
                &mut nodes,
                &mut adj,
                SiteNodeKind::RoomInterior,
                interior.region,
                hall_x,
                hall_z,
                interior.base_elev_mm + crate::FLAGSHIP_PLINTH_MM,
                0,
                None,
                Some(SiteCapability::FoodDining),
                hall_vid,
                10,
            );
            link_clear_macro(
                &mut nodes,
                &mut adj,
                interior.region,
                interior.base_elev_mm,
                hall_entry_id,
                hall_id,
                true,
            );
            let mut hub_cands: Vec<(i64, u16)> = dry_hubs
                .iter()
                .map(|&hid| {
                    (
                        dist_2d_mm(
                            nodes[hid as usize].x_mm,
                            nodes[hid as usize].z_mm,
                            entry_x,
                            entry_z,
                        ),
                        hid,
                    )
                })
                .collect();
            hub_cands.sort_unstable();
            for &(_, hid) in &hub_cands {
                if link_clear_macro(
                    &mut nodes,
                    &mut adj,
                    interior.region,
                    interior.base_elev_mm,
                    hid,
                    hall_entry_id,
                    false,
                ) {
                    break;
                }
            }
            macro_hub_nodes.insert(interior.region as u8, dry_hubs);
        }

        for annex in &scene.macro_civic_annexes {
            let cap = match annex.kind {
                MacroAnnexKind::SanitationWellPavilion => SiteCapability::ToiletryLatrine,
                MacroAnnexKind::SupplyGranaryDepot => SiteCapability::GrainMillGranary,
                MacroAnnexKind::LeisureTeaStage => SiteCapability::TheaterLeisure,
            };
            let annex_vid = venue_by_code.get(annex.code.as_str()).copied();
            let (ex, ez) = snap_clear_point(
                surface,
                annex.region,
                annex.entry_x_mm,
                annex.entry_z_mm,
                0,
                None,
                None,
            );
            let entry_id = add_node(
                &mut nodes,
                &mut adj,
                SiteNodeKind::DoorwayPortal,
                annex.region,
                ex,
                ez,
                annex.base_elev_mm,
                0,
                None,
                None,
                annex_vid,
                6,
            );
            let (ax, az) = snap_clear_point(
                surface,
                annex.region,
                annex.center_x_mm,
                annex.center_z_mm,
                0,
                None,
                Some((
                    annex.center_x_mm - annex.half_w_mm + 400,
                    annex.center_x_mm + annex.half_w_mm - 400,
                    annex.center_z_mm - annex.half_d_mm + 400,
                    annex.center_z_mm + annex.half_d_mm - 400,
                )),
            );
            let aid = add_node(
                &mut nodes,
                &mut adj,
                SiteNodeKind::CivicAnnexSlot,
                annex.region,
                ax,
                az,
                annex.base_elev_mm,
                0,
                None,
                Some(cap),
                annex_vid,
                6,
            );
            link_clear_macro(
                &mut nodes,
                &mut adj,
                annex.region,
                annex.base_elev_mm,
                entry_id,
                aid,
                false,
            );
            if let Some(hubs) = macro_hub_nodes.get(&(annex.region as u8)) {
                let mut hub_cands: Vec<(i64, u16)> = hubs
                    .iter()
                    .map(|&hid| {
                        (
                            dist_2d_mm(nodes[hid as usize].x_mm, nodes[hid as usize].z_mm, ex, ez),
                            hid,
                        )
                    })
                    .collect();
                hub_cands.sort_unstable();
                for &(_, hid) in &hub_cands {
                    if link_clear_macro(
                        &mut nodes,
                        &mut adj,
                        annex.region,
                        annex.base_elev_mm,
                        hid,
                        entry_id,
                        false,
                    ) {
                        break;
                    }
                }
            }
        }

        Self { nodes, adj }
    }

    /// Finds the nearest graph node on `floor_level` (deterministic tie-break by lowest `id`).
    pub fn nearest_node(&self, x_mm: i32, z_mm: i32, floor_level: u8) -> Option<u16> {
        self.nodes
            .iter()
            .filter(|n| n.floor_level == floor_level)
            .min_by_key(|n| (dist_2d_mm(x_mm, z_mm, n.x_mm, n.z_mm), n.id))
            .map(|n| n.id)
    }

    /// Finds the nearest graph node carrying `capability` in `region`.
    pub fn nearest_capability_node(
        &self,
        region: WorldRegionId,
        cap: SiteCapability,
        x_mm: i32,
        z_mm: i32,
    ) -> Option<u16> {
        self.nodes
            .iter()
            .filter(|n| n.region == region && n.capability == Some(cap))
            .min_by_key(|n| (dist_2d_mm(x_mm, z_mm, n.x_mm, n.z_mm), n.id))
            .map(|n| n.id)
    }

    /// Pure-integer deterministic A* between two graph node IDs (`0` floats, `0` `HashMap`).
    pub fn plan_path_between_nodes(
        &self,
        start_node: u16,
        goal_node: u16,
    ) -> Option<SettlementPathPlan> {
        if (start_node as usize) >= self.nodes.len() || (goal_node as usize) >= self.nodes.len() {
            return None;
        }
        if start_node == goal_node {
            let n = &self.nodes[start_node as usize];
            return Some(SettlementPathPlan {
                waypoints: vec![SettlementWaypointMm {
                    x_mm: n.x_mm,
                    z_mm: n.z_mm,
                    y_mm: n.y_mm,
                    floor_level: n.floor_level,
                    building_id: n.building_id,
                    node_id: n.id,
                }],
                total_cost_mm: 0,
                crosses_bridge: false,
                uses_stairs: false,
                crosses_doorway: false,
            });
        }

        #[derive(Clone, Copy, Eq, PartialEq)]
        struct OpenEntry {
            f_cost: i64,
            g_cost: i64,
            node: u16,
        }
        impl Ord for OpenEntry {
            fn cmp(&self, other: &Self) -> Ordering {
                other
                    .f_cost
                    .cmp(&self.f_cost)
                    .then_with(|| other.g_cost.cmp(&self.g_cost))
                    .then_with(|| other.node.cmp(&self.node))
            }
        }
        impl PartialOrd for OpenEntry {
            fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
                Some(self.cmp(other))
            }
        }

        let goal = &self.nodes[goal_node as usize];
        let mut open = BinaryHeap::new();
        let mut g_best = vec![i64::MAX; self.nodes.len()];
        let mut parent: Vec<Option<(u16, NavEdge)>> = vec![None; self.nodes.len()];

        let start = &self.nodes[start_node as usize];
        g_best[start_node as usize] = 0;
        open.push(OpenEntry {
            f_cost: dist_3d_mm(
                start.x_mm, start.z_mm, start.y_mm, goal.x_mm, goal.z_mm, goal.y_mm,
            ),
            g_cost: 0,
            node: start_node,
        });

        while let Some(curr) = open.pop() {
            if curr.node == goal_node {
                break;
            }
            if curr.g_cost > g_best[curr.node as usize] {
                continue;
            }
            for &edge in &self.adj[curr.node as usize] {
                let ng = curr.g_cost + edge.cost_mm;
                if ng < g_best[edge.to as usize] {
                    g_best[edge.to as usize] = ng;
                    parent[edge.to as usize] = Some((curr.node, edge));
                    let nn = &self.nodes[edge.to as usize];
                    let h = dist_3d_mm(nn.x_mm, nn.z_mm, nn.y_mm, goal.x_mm, goal.z_mm, goal.y_mm);
                    open.push(OpenEntry {
                        f_cost: ng + h,
                        g_cost: ng,
                        node: edge.to,
                    });
                }
            }
        }

        parent[goal_node as usize]?;

        let mut rev_nodes = Vec::new();
        let mut crosses_bridge = false;
        let mut uses_stairs = false;
        let mut crosses_doorway = false;
        let mut cur = goal_node;
        while let Some((prev, edge)) = parent[cur as usize] {
            crosses_bridge |= edge.is_bridge;
            uses_stairs |= edge.is_stair;
            crosses_doorway |= edge.is_doorway;
            rev_nodes.push(cur);
            cur = prev;
        }
        rev_nodes.push(start_node);
        rev_nodes.reverse();

        let waypoints = rev_nodes
            .into_iter()
            .map(|nid| {
                let n = &self.nodes[nid as usize];
                SettlementWaypointMm {
                    x_mm: n.x_mm,
                    z_mm: n.z_mm,
                    y_mm: n.y_mm,
                    floor_level: n.floor_level,
                    building_id: n.building_id,
                    node_id: n.id,
                }
            })
            .collect();

        Some(SettlementPathPlan {
            waypoints,
            total_cost_mm: g_best[goal_node as usize],
            crosses_bridge,
            uses_stairs,
            crosses_doorway,
        })
    }

    /// Wave-10 (`M118`) congestion- and blocked-edge-aware deterministic pure-integer A* (`0` floats, `0` `HashMap`).
    ///
    /// - `node_congestion`: optional per-node transit occupancy counts (`u8`). Entering a transit node
    ///   `to != goal_node` with occupancy `c > 0` adds a bounded congestion penalty (`min(c, 8) * 1_600 mm`,
    ///   scaled `1.5×` on bridge/doorway bottlenecks) so NPC streams naturally distribute across parallel
    ///   lanes and doorways.
    /// - `blocked_edges`: directed `(from_node, to_node)` pairs currently flagged as temporarily stalled
    ///   or obstructed. The primary pass strictly skips matching directed edges; if that disconnects
    ///   `start_node` from `goal_node` (e.g. a single-doorway room), a deterministic fallback pass allows
    ///   them with a `+45_000 mm` penalty so actors never strand while still preferring any clear alternate.
    pub fn plan_path_weighted(
        &self,
        start_id: u16,
        goal_id: u16,
        node_congestion: &[u8],
        blocked_edges: &[(u16, u16)],
    ) -> Option<SettlementPathPlan> {
        if node_congestion.is_empty() && blocked_edges.is_empty() {
            return self.plan_path_between_nodes(start_id, goal_id);
        }
        if (start_id as usize) >= self.nodes.len() || (goal_id as usize) >= self.nodes.len() {
            return None;
        }
        if start_id == goal_id {
            return self.plan_path_between_nodes(start_id, goal_id);
        }

        self.plan_path_weighted_inner(start_id, goal_id, node_congestion, blocked_edges, true)
            .or_else(|| {
                if blocked_edges.is_empty() {
                    None
                } else {
                    self.plan_path_weighted_inner(
                        start_id,
                        goal_id,
                        node_congestion,
                        blocked_edges,
                        false,
                    )
                }
            })
    }

    fn plan_path_weighted_inner(
        &self,
        start_id: u16,
        goal_id: u16,
        node_congestion: &[u8],
        blocked_edges: &[(u16, u16)],
        hard_skip_blocked: bool,
    ) -> Option<SettlementPathPlan> {
        const CONGESTION_STEP_MM: i64 = 1_600;
        const MAX_CONGESTION_COUNT: i64 = 8;
        const SOFT_BLOCKED_EDGE_PENALTY_MM: i64 = 45_000;

        #[derive(Clone, Copy, Eq, PartialEq)]
        struct OpenEntry {
            f_cost: i64,
            g_cost: i64,
            node: u16,
        }
        impl Ord for OpenEntry {
            fn cmp(&self, other: &Self) -> Ordering {
                other
                    .f_cost
                    .cmp(&self.f_cost)
                    .then_with(|| other.g_cost.cmp(&self.g_cost))
                    .then_with(|| other.node.cmp(&self.node))
            }
        }
        impl PartialOrd for OpenEntry {
            fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
                Some(self.cmp(other))
            }
        }

        let goal = &self.nodes[goal_id as usize];
        let start = &self.nodes[start_id as usize];
        let mut open = BinaryHeap::new();
        let mut g_best = vec![i64::MAX; self.nodes.len()];
        let mut parent: Vec<Option<(u16, NavEdge)>> = vec![None; self.nodes.len()];

        g_best[start_id as usize] = 0;
        open.push(OpenEntry {
            f_cost: dist_3d_mm(
                start.x_mm, start.z_mm, start.y_mm, goal.x_mm, goal.z_mm, goal.y_mm,
            ),
            g_cost: 0,
            node: start_id,
        });

        while let Some(curr) = open.pop() {
            if curr.node == goal_id {
                break;
            }
            if curr.g_cost > g_best[curr.node as usize] {
                continue;
            }
            for &edge in &self.adj[curr.node as usize] {
                let is_blocked = blocked_edges
                    .iter()
                    .any(|&(u, v)| u == curr.node && v == edge.to);
                if is_blocked && hard_skip_blocked {
                    continue;
                }
                let mut step_cost = edge.cost_mm;
                if is_blocked {
                    step_cost = step_cost.saturating_add(SOFT_BLOCKED_EDGE_PENALTY_MM);
                }
                if edge.to != goal_id {
                    let occ = node_congestion
                        .get(usize::from(edge.to))
                        .copied()
                        .unwrap_or(0);
                    if occ > 0 {
                        let capped = i64::from(occ).min(MAX_CONGESTION_COUNT);
                        let mut pen = capped * CONGESTION_STEP_MM;
                        if edge.is_bridge || edge.is_doorway {
                            pen += pen / 2;
                        }
                        step_cost = step_cost.saturating_add(pen);
                    }
                }
                let ng = curr.g_cost.saturating_add(step_cost);
                if ng < g_best[edge.to as usize] {
                    g_best[edge.to as usize] = ng;
                    parent[edge.to as usize] = Some((curr.node, edge));
                    let nn = &self.nodes[edge.to as usize];
                    let h = dist_3d_mm(nn.x_mm, nn.z_mm, nn.y_mm, goal.x_mm, goal.z_mm, goal.y_mm);
                    open.push(OpenEntry {
                        f_cost: ng.saturating_add(h),
                        g_cost: ng,
                        node: edge.to,
                    });
                }
            }
        }

        parent[goal_id as usize]?;

        let mut rev_nodes = Vec::new();
        let mut crosses_bridge = false;
        let mut uses_stairs = false;
        let mut crosses_doorway = false;
        let mut cur = goal_id;
        while let Some((prev, edge)) = parent[cur as usize] {
            crosses_bridge |= edge.is_bridge;
            uses_stairs |= edge.is_stair;
            crosses_doorway |= edge.is_doorway;
            rev_nodes.push(cur);
            cur = prev;
        }
        rev_nodes.push(start_id);
        rev_nodes.reverse();

        let waypoints = rev_nodes
            .into_iter()
            .map(|nid| {
                let n = &self.nodes[nid as usize];
                SettlementWaypointMm {
                    x_mm: n.x_mm,
                    z_mm: n.z_mm,
                    y_mm: n.y_mm,
                    floor_level: n.floor_level,
                    building_id: n.building_id,
                    node_id: n.id,
                }
            })
            .collect();

        Some(SettlementPathPlan {
            waypoints,
            total_cost_mm: g_best[goal_id as usize],
            crosses_bridge,
            uses_stairs,
            crosses_doorway,
        })
    }

    /// Wave-10 (`M118`) pure-integer swept-circle line-of-sight (LOS) path smoother (`0` floats).
    ///
    /// Skips redundant intermediate street/plaza/room waypoints ONLY when:
    /// 1. Every skipped waypoint is non-portal (`StreetJunction`, `RoomInterior`, or `CivicAnnexSlot`)
    ///    on the exact same `(region, floor_level, building_id)` — strictly preserving start, goal,
    ///    `DoorwayPortal`, `StairLanding`, `BridgePortal`, and all floor/building transitions!
    /// 2. The entire swept corridor of half-width `agent_radius_mm` (clamped `240..=600 mm`) clears
    ///    solid walls, solid props/stalls, tree trunks, water, and (when outdoor) all building footprints.
    ///
    /// Returns the number of redundant intermediate waypoints removed.
    pub fn smooth_path_swept_los(
        &self,
        scene: &SettlementScene,
        plan: &mut SettlementPathPlan,
        agent_radius_mm: i32,
    ) -> usize {
        let orig_len = plan.waypoints.len();
        if orig_len <= 2 {
            return 0;
        }
        let radius = agent_radius_mm.clamp(240, 600);
        let is_locked_waypoint = |idx: usize, wps: &[SettlementWaypointMm]| -> bool {
            if idx == 0 || idx + 1 >= wps.len() {
                return true;
            }
            let w = wps[idx];
            let prev = wps[idx - 1];
            let next = wps[idx + 1];
            if w.floor_level != prev.floor_level
                || w.floor_level != next.floor_level
                || w.building_id != prev.building_id
                || w.building_id != next.building_id
            {
                return true;
            }
            match self.nodes.get(usize::from(w.node_id)) {
                Some(n) => {
                    let prev_reg = self.nodes.get(usize::from(prev.node_id)).map(|p| p.region);
                    let next_reg = self.nodes.get(usize::from(next.node_id)).map(|p| p.region);
                    if prev_reg != Some(n.region) || next_reg != Some(n.region) {
                        return true;
                    }
                    matches!(
                        n.kind,
                        SiteNodeKind::DoorwayPortal
                            | SiteNodeKind::StairLanding
                            | SiteNodeKind::BridgePortal
                    )
                }
                None => true,
            }
        };

        let mut smoothed = Vec::with_capacity(orig_len);
        smoothed.push(plan.waypoints[0]);
        let mut i = 0usize;
        while i + 1 < orig_len {
            let mut next_j = i + 1;
            let anchor = plan.waypoints[i];
            let anchor_region = self
                .nodes
                .get(usize::from(anchor.node_id))
                .map_or(WorldRegionId::QingheTown, |n| n.region);

            // Walk forward up to the first locked portal/transition waypoint (inclusive as candidate
            // endpoint, never skipping PAST a locked waypoint).
            let mut max_j = i + 1;
            while max_j + 1 < orig_len && !is_locked_waypoint(max_j, &plan.waypoints) {
                max_j += 1;
            }

            // Greedy farthest clear swept-LOS shortcut inside `(i + 2)..=max_j`
            for j in ((i + 2)..=max_j).rev() {
                let target = plan.waypoints[j];
                let target_region = self
                    .nodes
                    .get(usize::from(target.node_id))
                    .map_or(WorldRegionId::QingheTown, |n| n.region);
                if target.floor_level != anchor.floor_level
                    || target.building_id != anchor.building_id
                    || target_region != anchor_region
                {
                    continue;
                }
                if swept_corridor_clear_mm(
                    scene,
                    anchor_region,
                    anchor.x_mm,
                    anchor.z_mm,
                    target.x_mm,
                    target.z_mm,
                    anchor.floor_level,
                    anchor.building_id,
                    radius,
                ) {
                    next_j = j;
                    break;
                }
            }

            smoothed.push(plan.waypoints[next_j]);
            i = next_j;
        }

        let removed = orig_len.saturating_sub(smoothed.len());
        if removed > 0 {
            let mut new_cost = 0i64;
            for pair in smoothed.windows(2) {
                let a = pair[0];
                let b = pair[1];
                new_cost += dist_3d_mm(a.x_mm, a.z_mm, a.y_mm, b.x_mm, b.z_mm, b.y_mm).max(100);
            }
            plan.waypoints = smoothed;
            plan.total_cost_mm = new_cost;
        }
        removed
    }

    /// Plans a pure-integer 3D door-to-door path (`mm`) from `(start_x_mm, start_z_mm, start_floor)`
    /// to `(goal_x_mm, goal_z_mm, goal_floor)`.
    pub fn plan_settlement_path_mm(
        &self,
        start_x_mm: i32,
        start_z_mm: i32,
        start_floor: u8,
        goal_x_mm: i32,
        goal_z_mm: i32,
        goal_floor: u8,
    ) -> Option<SettlementPathPlan> {
        let start_node = self.nearest_node(start_x_mm, start_z_mm, start_floor)?;
        let goal_node = self.nearest_node(goal_x_mm, goal_z_mm, goal_floor)?;
        self.plan_path_between_nodes(start_node, goal_node)
    }
}

/// Evaluates whether a swept-circle corridor of radius `agent_radius_mm` along `(ax, az) -> (bx, bz)`
/// stays strictly clear of solid walls, solid props/stalls, tree trunks, water, and (when outdoor)
/// all building footprints (`0` floats, pure integer).
#[allow(clippy::too_many_arguments)]
fn swept_corridor_clear_mm(
    scene: &SettlementScene,
    region: WorldRegionId,
    ax: i32,
    az: i32,
    bx: i32,
    bz: i32,
    floor_level: u8,
    building_id: Option<BuildingId>,
    agent_radius_mm: i32,
) -> bool {
    let dist = dist_2d_mm(ax, az, bx, bz);
    if dist <= 0 {
        return true;
    }
    let step_len = if region == WorldRegionId::QingheTown {
        320
    } else {
        1_000
    };
    let steps = (dist / step_len).clamp(4, 128);
    let macro_elev = if region != WorldRegionId::QingheTown {
        scene.ground_height_mm(ax, az)
    } else {
        0
    };
    let tree_clear_r2 = {
        let r = i64::from(agent_radius_mm + 340);
        r * r
    };

    for i in 0..=steps {
        let px = ax + (((bx - ax) as i64 * i) / steps) as i32;
        let pz = az + (((bz - az) as i64 * i) / steps) as i32;

        if floor_level == 0 && building_id.is_none() {
            if region == WorldRegionId::QingheTown {
                if is_qinghe_water_blocked(scene, px, pz, false) {
                    return false;
                }
                // Outdoor street shortcuts must never clip inside any building footprint!
                if scene.building_containing(px, pz).is_some() {
                    return false;
                }
                // Keep swept corridor clear of street tree trunks
                for tr in &scene.trees {
                    let tdx = i64::from(px - tr.x_mm);
                    let tdz = i64::from(pz - tr.z_mm);
                    if tdx * tdx + tdz * tdz < tree_clear_r2 {
                        return false;
                    }
                }
            } else if is_macro_water_blocked(region, px, pz) {
                return false;
            }
        }

        let mut rx = px;
        let mut rz = pz;
        if region != WorldRegionId::QingheTown {
            scene.resolve_macro_interior_collision(&mut rx, &mut rz, agent_radius_mm, macro_elev);
        } else {
            let _ = scene.resolve_circle_collision_at_floor(
                &mut rx,
                &mut rz,
                agent_radius_mm,
                true,
                floor_level,
                building_id,
            );
        }
        let push = (rx - px).abs() + (rz - pz).abs();
        if push > 80 {
            return false;
        }
    }
    true
}

/// Wave-10 (`M118`) pure-integer right-hand portal/bridge lane offset (`mm`, `0` floats).
///
/// Computes the right-hand perpendicular displacement (`fwd × +Y = (-dz, dx)` in right-handed
/// Y-up world coordinates where `+X` = East, `+Z` = South) so opposing pedestrian streams on
/// canal bridges (`is_bridge == true`) and wide doorways (`corridor_width_mm >= 1_600`) separate
/// into symmetric right-hand lanes (`~350..=450 mm` each side -> `700..=900 mm` lane gap) without
/// head-on deadlocks. Returns `(0, 0)` for narrow doorways (`< 1_600 mm`) or degenerate segments.
pub fn right_hand_portal_lane_offset_mm(
    from_x: i32,
    from_z: i32,
    to_x: i32,
    to_z: i32,
    corridor_width_mm: i32,
    is_bridge: bool,
) -> (i32, i32) {
    if !is_bridge && corridor_width_mm < 1_600 {
        return (0, 0);
    }
    let dx = i64::from(to_x - from_x);
    let dz = i64::from(to_z - from_z);
    let len = isqrt_u64((dx * dx + dz * dz) as u64) as i64;
    if len <= 0 {
        return (0, 0);
    }
    let lane_mm: i64 = if is_bridge {
        let max_safe = if corridor_width_mm > 0 {
            (i64::from(corridor_width_mm) / 2 - 520).clamp(0, 450)
        } else {
            420
        };
        if max_safe < 350 {
            max_safe
        } else {
            420.min(max_safe)
        }
    } else {
        // Wide doorway (`>= 1_600 mm`): smoothly maps `1_600..=3_600 mm` into `350..=450 mm`
        let half_clear = (i64::from(corridor_width_mm) / 2 - 420).max(0);
        let desired = (350 + (i64::from(corridor_width_mm - 1_600) * 100) / 2_000).clamp(350, 450);
        desired.min(half_clear)
    };
    if lane_mm <= 0 {
        return (0, 0);
    }
    // Right-hand perpendicular in Y-up (`+X` East, `+Z` South): `(-dz, +dx) / len`
    let ox = ((-dz * lane_mm) / len) as i32;
    let oz = ((dx * lane_mm) / len) as i32;
    (ox, oz)
}

/// Top-level convenience pure-integer A* wrapper matching the `plan_long_horizon_route_mm` API style.
pub fn plan_settlement_path_mm(
    graph: &SettlementNavGraph,
    start_x_mm: i32,
    start_z_mm: i32,
    start_floor: u8,
    goal_x_mm: i32,
    goal_z_mm: i32,
    goal_floor: u8,
) -> Option<SettlementPathPlan> {
    graph.plan_settlement_path_mm(
        start_x_mm,
        start_z_mm,
        start_floor,
        goal_x_mm,
        goal_z_mm,
        goal_floor,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use jianghu_core::RngService;

    #[test]
    fn indexed_and_exhaustive_builds_agree_on_every_node_and_ordered_edge() {
        let mut scene = SettlementScene::build_qinghe(&mut RngService::new(19));
        for damaged in [false, true] {
            if damaged {
                for prop in scene.props.iter_mut().skip(3).step_by(4) {
                    prop.is_destroyed = true;
                    prop.hp = 0;
                }
            }
            let fast = SettlementNavGraph::from_scene(&scene);
            let full = SettlementNavGraph::from_surface(&WalkSurface::exhaustive(
                &scene,
                NAV_ACTOR_RADIUS_MM,
            ));
            assert!(!full.nodes.is_empty());
            assert_eq!(fast.nodes.len(), full.nodes.len());
            assert_eq!(fast.adj.len(), full.adj.len());
            for (i, node) in full.nodes.iter().enumerate() {
                assert_eq!(&fast.nodes[i], node, "node {i}, damaged={damaged}");
                assert_eq!(
                    fast.adj[i], full.adj[i],
                    "edges from {i}, damaged={damaged}"
                );
            }
        }
    }

    #[test]
    fn w7_site_nav_routes_door_to_door_across_dwellings_latrines_hongqiao_theater_and_2f_inn() {
        let mut rng = RngService::new(42);
        let scene = SettlementScene::build_qinghe(&mut rng);
        let graph = SettlementNavGraph::from_scene(&scene);

        let housing_west = scene
            .civic_venues
            .iter()
            .find(|v| v.code == "venue.qinghe.housing_west")
            .expect("安居坊民居甲 venue");
        let latrine_north = scene
            .civic_venues
            .iter()
            .find(|v| v.code == "venue.qinghe.latrine_north")
            .expect("北坊净房井台 venue");
        let theater = scene
            .civic_venues
            .iter()
            .find(|v| v.code == "venue.qinghe.wazi_theater")
            .expect("清河瓦舍 · 勾栏戏台 venue");
        let watermill = scene
            .civic_venues
            .iter()
            .find(|v| v.code == "venue.qinghe.watermill_granary")
            .expect("清河水磨粮仓 venue");
        let bathhouse = scene
            .civic_venues
            .iter()
            .find(|v| v.code == "venue.qinghe.public_bathhouse")
            .expect("清泉混堂 · 公共浴堂 venue");
        let textile = scene
            .civic_venues
            .iter()
            .find(|v| v.code == "venue.qinghe.textile_workshop")
            .expect("锦绣织染布庄 venue");

        // 1. Dwelling interior -> doorway -> Northern Boulevard -> North Latrine interior
        let p_latrine = plan_settlement_path_mm(
            &graph,
            housing_west.anchor_x_mm,
            housing_west.anchor_z_mm,
            0,
            latrine_north.anchor_x_mm,
            latrine_north.anchor_z_mm,
            0,
        )
        .expect("dwelling -> north latrine route");
        assert!(p_latrine.crosses_doorway);
        assert!(p_latrine.waypoints.len() >= 4);

        // 2. Dwelling interior -> Hongqiao / Canal Bridge -> Opera Theater interior
        let p_theater = plan_settlement_path_mm(
            &graph,
            housing_west.anchor_x_mm,
            housing_west.anchor_z_mm,
            0,
            theater.anchor_x_mm,
            theater.anchor_z_mm,
            0,
        )
        .expect("dwelling -> theater route");
        assert!(p_theater.crosses_doorway);
        assert!(p_theater.crosses_bridge);

        // 3. Watermill -> Hongqiao -> Winehouse 2F Inn Bedroom (`floor_level = 1`, via real StairDef!)
        let inn_2f = scene
            .upper_rooms
            .iter()
            .find(|ur| ur.building_id == 0 && ur.floor_level == 1)
            .expect("清河酒楼 2F upper room");
        let p_inn_2f = plan_settlement_path_mm(
            &graph,
            watermill.anchor_x_mm,
            watermill.anchor_z_mm,
            0,
            (inn_2f.min_x + inn_2f.max_x) / 2,
            (inn_2f.min_z + inn_2f.max_z) / 2,
            1,
        )
        .expect("watermill -> 2F inn bedroom route");
        assert!(p_inn_2f.crosses_doorway);
        assert!(p_inn_2f.crosses_bridge);
        assert!(p_inn_2f.uses_stairs);
        assert_eq!(p_inn_2f.waypoints.last().unwrap().floor_level, 1);

        // 4. Textile Workshop -> Public Bathhouse (cross-river artisan -> bath routine)
        let p_bath = plan_settlement_path_mm(
            &graph,
            textile.anchor_x_mm,
            textile.anchor_z_mm,
            0,
            bathhouse.anchor_x_mm,
            bathhouse.anchor_z_mm,
            0,
        )
        .expect("textile workshop -> bathhouse route");
        assert!(p_bath.crosses_doorway);
        assert!(p_bath.crosses_bridge);

        // 5. Bit-exact determinism check
        let p_theater_2 = plan_settlement_path_mm(
            &graph,
            housing_west.anchor_x_mm,
            housing_west.anchor_z_mm,
            0,
            theater.anchor_x_mm,
            theater.anchor_z_mm,
            0,
        )
        .unwrap();
        assert_eq!(p_theater, p_theater_2);
    }

    #[test]
    fn w7_site_nav_outdoor_edges_clear_walls_water_and_cover_all_14_capabilities() {
        let mut rng = RngService::new(42);
        let scene = SettlementScene::build_qinghe(&mut rng);
        let graph = SettlementNavGraph::from_scene(&scene);
        let oracle = WalkSurface::exhaustive(&scene, NAV_ACTOR_RADIUS_MM);

        // 1. Every outdoor Qinghe edge (excluding explicit bridge/causeway spans) must stay strictly
        //    clear of floor-0 solid walls, open canal water, and Qixia Lotus Pond!
        let mut bad_outdoor_edges = Vec::new();
        for (u, edges) in graph.adj.iter().enumerate() {
            let na = &graph.nodes[u];
            if na.region != WorldRegionId::QingheTown
                || na.floor_level != 0
                || na.building_id.is_some()
                || na.kind == SiteNodeKind::BridgePortal
            {
                continue;
            }
            for e in edges {
                if e.is_bridge || e.to as usize <= u {
                    continue;
                }
                let nb = &graph.nodes[e.to as usize];
                if nb.region != WorldRegionId::QingheTown
                    || nb.floor_level != 0
                    || nb.building_id.is_some()
                    || nb.kind == SiteNodeKind::BridgePortal
                {
                    continue;
                }
                if !outdoor_segment_clear(&oracle, na.x_mm, na.z_mm, nb.x_mm, nb.z_mm) {
                    bad_outdoor_edges.push(format!(
                        "node {} ({:?} {},{}) -> node {} ({:?} {},{})",
                        na.id, na.kind, na.x_mm, na.z_mm, nb.id, nb.kind, nb.x_mm, nb.z_mm
                    ));
                }
            }
        }
        assert!(
            bad_outdoor_edges.is_empty(),
            "Qinghe outdoor graph edges crossed walls/water ({}):\n{}",
            bad_outdoor_edges.len(),
            bad_outdoor_edges.join("\n")
        );

        // 2. All 14/14 SiteCapability::ALL must resolve via `nearest_capability_node` in Qinghe
        //    and be reachable from the Qinghe market hub!
        let hub = graph
            .nearest_node(-4_400, 7_500, 0)
            .expect("Qinghe hub street node");
        for cap in SiteCapability::ALL {
            let cap_node = graph
                .nearest_capability_node(WorldRegionId::QingheTown, cap, 0, 0)
                .unwrap_or_else(|| panic!("Missing Qinghe graph node for capability {:?}", cap));
            assert!(
                graph.plan_path_between_nodes(hub, cap_node).is_some(),
                "Qinghe capability {:?} node {} not reachable from hub {}",
                cap,
                cap_node,
                hub
            );
        }

        // 3. Outer macro-city nodes (`R14–R31`): zero nodes in water boxes, 100% dry Lin'an support,
        //    zero nodes inside ±9 m centerpiece monuments, and exact `venue_id` on every hall/annex/portal.
        let water_boxes = crate::macro_city_water_boxes_mm();
        let mut city_anchors: BTreeMap<u8, (i32, i32)> = BTreeMap::new();
        for desc in crate::EXPANSION_MACRO_DESCRIPTORS {
            if let Some(region) = desc.world_region {
                city_anchors.insert(region as u8, desc.anchor_mm);
            }
        }

        for n in graph
            .nodes
            .iter()
            .filter(|n| n.region != WorldRegionId::QingheTown)
        {
            if n.region == WorldRegionId::LinanWestLake {
                // Lin'an West Lake has authoritative walkable bank/causeway/terrace support
                // (its flagship hall sits atop `linan::TERRACE` over the southern lake shore).
                assert!(
                    crate::linan::support(n.x_mm, n.z_mm).is_some(),
                    "Lin'an node {} ({:?}) lacks dry support at ({}, {})",
                    n.id,
                    n.kind,
                    n.x_mm,
                    n.z_mm
                );
            } else {
                for &(wx0, wx1, wz0, wz1) in water_boxes {
                    assert!(
                        !(n.x_mm > wx0 && n.x_mm < wx1 && n.z_mm > wz0 && n.z_mm < wz1),
                        "Outer macro node {} ({:?} {:?}) lies inside water box [{},{}]x[{},{}] at ({},{})",
                        n.id,
                        n.region,
                        n.kind,
                        wx0,
                        wx1,
                        wz0,
                        wz1,
                        n.x_mm,
                        n.z_mm
                    );
                }
            }
            if let Some(&(ax, az)) = city_anchors.get(&(n.region as u8)) {
                assert!(
                    (n.x_mm - ax).abs() > 9_000 || (n.z_mm - az).abs() > 9_000,
                    "Outer macro node {} ({:?} {:?}) sits inside ±9m monument core ({},{}) at ({},{})",
                    n.id,
                    n.region,
                    n.kind,
                    ax,
                    az,
                    n.x_mm,
                    n.z_mm
                );
            }
            if matches!(
                n.kind,
                SiteNodeKind::RoomInterior
                    | SiteNodeKind::CivicAnnexSlot
                    | SiteNodeKind::DoorwayPortal
            ) {
                assert!(
                    n.venue_id.is_some(),
                    "Outer macro node {} ({:?} {:?}) missing venue_id",
                    n.id,
                    n.region,
                    n.kind
                );
            }
        }

        // 4. Every outer macro city (`18/18`) must connect its hall and all 3 annexes in one component
        for interior in &scene.macro_interiors {
            let hall_node = graph
                .nodes
                .iter()
                .find(|n| n.region == interior.region && n.kind == SiteNodeKind::RoomInterior)
                .unwrap_or_else(|| panic!("Missing hall node for {:?}", interior.region));
            let annex_nodes: Vec<_> = graph
                .nodes
                .iter()
                .filter(|n| n.region == interior.region && n.kind == SiteNodeKind::CivicAnnexSlot)
                .collect();
            assert_eq!(
                annex_nodes.len(),
                3,
                "Expected 3 annex nodes for {:?}",
                interior.region
            );
            for an in annex_nodes {
                assert!(
                    graph.plan_path_between_nodes(hall_node.id, an.id).is_some(),
                    "Outer macro city {:?}: hall node {} cannot reach annex node {}",
                    interior.region,
                    hall_node.id,
                    an.id
                );
            }
        }

        // 5. Every edge inside Lin'an West Lake must stay 100% on walkable `linan::support` (zero open-lake edges!)
        for (u, edges) in graph.adj.iter().enumerate() {
            let na = &graph.nodes[u];
            if na.region != WorldRegionId::LinanWestLake {
                continue;
            }
            for e in edges {
                if e.to as usize <= u {
                    continue;
                }
                let nb = &graph.nodes[e.to as usize];
                if nb.region != WorldRegionId::LinanWestLake {
                    continue;
                }
                let steps = (dist_2d_mm(na.x_mm, na.z_mm, nb.x_mm, nb.z_mm) / 1_500).clamp(4, 128);
                for i in 0..=steps {
                    let px = na.x_mm + (((nb.x_mm - na.x_mm) as i64 * i) / steps) as i32;
                    let pz = na.z_mm + (((nb.z_mm - na.z_mm) as i64 * i) / steps) as i32;
                    assert!(
                        crate::linan::support(px, pz).is_some(),
                        "Lin'an edge {} ({},{}) -> {} ({},{}) crosses unsupported water at ({},{})",
                        na.id,
                        na.x_mm,
                        na.z_mm,
                        nb.id,
                        nb.x_mm,
                        nb.z_mm,
                        px,
                        pz
                    );
                }
            }
        }
    }

    #[test]
    fn w8_site_nav_zero_blocked_nodes_and_edges_with_full_capability_reachability() {
        let mut rng = RngService::new(42);
        let scene = SettlementScene::build_qinghe(&mut rng);
        let graph = SettlementNavGraph::from_scene(&scene);
        let oracle = WalkSurface::exhaustive(&scene, NAV_ACTOR_RADIUS_MM);

        // 1. ZERO SiteNodes across Qinghe AND all 18 outer macro cities sit in solid collision (push > 80 mm at r = 360 mm)
        let mut blocked_nodes = Vec::new();
        for n in &graph.nodes {
            let (rx, rz, push) =
                point_collision_push_mm(&oracle, n.x_mm, n.z_mm, n.floor_level, n.building_id);
            if push > 80 {
                blocked_nodes.push(format!(
                    "node {} ({:?} {:?} b={:?} fl={}) pos=({},{}) -> pushed=({},{}) push={}mm",
                    n.id,
                    n.region,
                    n.kind,
                    n.building_id,
                    n.floor_level,
                    n.x_mm,
                    n.z_mm,
                    rx,
                    rz,
                    push
                ));
            }
        }
        assert!(
            blocked_nodes.is_empty(),
            "Found {} collision-blocked SiteNodes (push > 80 mm):\n{}",
            blocked_nodes.len(),
            blocked_nodes.join("\n")
        );

        // 2. ZERO non-bridge, non-stair NavEdges in Qinghe (and outer macro cities!) fail mid-segment collision clearance (max_push > 180 mm)
        let mut blocked_edges = Vec::new();
        for (u, edges) in graph.adj.iter().enumerate() {
            let na = &graph.nodes[u];
            for e in edges {
                if e.is_bridge || e.is_stair || e.to as usize <= u {
                    continue;
                }
                let nb = &graph.nodes[e.to as usize];
                if na.region != nb.region || na.floor_level != nb.floor_level {
                    continue;
                }
                let bid = na.building_id.or(nb.building_id);
                let max_push = segment_collision_max_push_mm(
                    &oracle,
                    na.region,
                    na.x_mm,
                    na.z_mm,
                    nb.x_mm,
                    nb.z_mm,
                    na.floor_level,
                    bid,
                    false,
                );
                if max_push > 180 {
                    blocked_edges.push(format!(
                        "{}({:?} {:?} {},{} b={:?}) <-> {}({:?} {:?} {},{} b={:?}) max_push={}mm",
                        na.id,
                        na.region,
                        na.kind,
                        na.x_mm,
                        na.z_mm,
                        na.building_id,
                        nb.id,
                        nb.region,
                        nb.kind,
                        nb.x_mm,
                        nb.z_mm,
                        nb.building_id,
                        max_push
                    ));
                }
            }
        }
        assert!(
            blocked_edges.is_empty(),
            "Found {} collision-blocked NavEdges (max_push > 180 mm):\n{}",
            blocked_edges.len(),
            blocked_edges.join("\n")
        );

        // 3. All 14/14 SiteCapability::ALL must be reachable from every Qinghe residential bed,
        //    AND ZERO Qinghe StreetJunctions may lie inside any walkable building footprint!
        for n in &graph.nodes {
            if n.region == WorldRegionId::QingheTown && n.kind == SiteNodeKind::StreetJunction {
                assert!(
                    scene.building_containing(n.x_mm, n.z_mm).is_none(),
                    "Qinghe StreetJunction node {} at ({},{}) sits inside building {:?}!",
                    n.id,
                    n.x_mm,
                    n.z_mm,
                    scene.building_containing(n.x_mm, n.z_mm).map(|b| b.name_zh)
                );
            }
        }
        let bed_nodes: Vec<&SiteNode> = graph
            .nodes
            .iter()
            .filter(|n| {
                n.region == WorldRegionId::QingheTown
                    && n.capability == Some(SiteCapability::SleepHousing)
            })
            .collect();
        assert!(
            bed_nodes.len() >= 4,
            "Expected >= 4 Qinghe SleepHousing bed nodes, got {}",
            bed_nodes.len()
        );
        for bed in &bed_nodes {
            for cap in SiteCapability::ALL {
                let goal = graph
                    .nearest_capability_node(WorldRegionId::QingheTown, cap, bed.x_mm, bed.z_mm)
                    .unwrap_or_else(|| panic!("Missing Qinghe capability {:?}", cap));
                assert!(
                    graph.plan_path_between_nodes(bed.id, goal).is_some(),
                    "Bed node {} (b={:?} fl={}) cannot reach capability {:?} node {}",
                    bed.id,
                    bed.building_id,
                    bed.floor_level,
                    cap,
                    goal
                );
            }
        }

        // 4. Every Qinghe interior room, doorway, fixture slot & street junction (all non-blocked-bridge nodes)
        //    must be reachable in a single connected graph from Hongqiao Market Street `(-4_400, 7_500)`!
        let hongqiao_st = graph
            .nodes
            .iter()
            .filter(|n| {
                n.region == WorldRegionId::QingheTown
                    && n.kind == SiteNodeKind::StreetJunction
                    && n.floor_level == 0
            })
            .min_by_key(|n| dist_2d_mm(n.x_mm, n.z_mm, -4_400, 7_500))
            .expect("Hongqiao Market Street junction")
            .id;
        let mut unreach = Vec::new();
        for n in &graph.nodes {
            if n.region != WorldRegionId::QingheTown || n.kind == SiteNodeKind::BridgePortal {
                continue;
            }
            if graph.plan_path_between_nodes(hongqiao_st, n.id).is_none() {
                unreach.push(format!(
                    "n{} ({:?} {},{} fl={} b={:?} cap={:?})",
                    n.id, n.kind, n.x_mm, n.z_mm, n.floor_level, n.building_id, n.capability
                ));
            }
        }
        assert!(
            unreach.is_empty(),
            "Found {} unreachable Qinghe SiteNodes from Hongqiao:\n{}",
            unreach.len(),
            unreach.join("\n")
        );

        // 5. Key live-sim regression invariants:
        //    (a) `清河酒楼` double-door south portal is centered at `-4_400` (`|x - -4_400| <= 400`)
        //        and routes from south apron straight up to 2F in `<= 12` hops.
        let inn_south_doors: Vec<_> = graph
            .nodes
            .iter()
            .filter(|n| {
                n.kind == SiteNodeKind::DoorwayPortal
                    && n.building_id.is_none()
                    && (-6_500..=-2_300).contains(&n.x_mm)
                    && (800..=2_500).contains(&n.z_mm)
            })
            .collect();
        assert_eq!(
            inn_south_doors.len(),
            1,
            "清河酒楼 double-door opening must emit one centered doorway portal, got {:?}",
            inn_south_doors
        );
        assert!(
            (inn_south_doors[0].x_mm - (-4_400)).abs() <= 400,
            "清河酒楼 south doorway portal must sit on opening centerline (-4_400), got {}",
            inn_south_doors[0].x_mm
        );
        let inn_2f_goal = graph
            .nodes
            .iter()
            .filter(|n| n.floor_level == 1 && n.building_id == Some(0))
            .min_by_key(|n| dist_2d_mm(n.x_mm, n.z_mm, 2_600, -7_400))
            .expect("清河酒楼 2F node")
            .id;
        let inn_plan = graph
            .plan_path_between_nodes(inn_south_doors[0].id, inn_2f_goal)
            .expect("清河酒楼 south doorway -> 2F path");
        assert!(
            inn_plan.uses_stairs && inn_plan.waypoints.len() <= 12,
            "清河酒楼 1F->2F path must use stairs in <= 12 waypoints, got len={}",
            inn_plan.waypoints.len()
        );

        //    (b) `HousingWest -> DawnBiscuitStall` fits `<= 15` waypoints (zero `MAX_NPC_WAYPOINTS=16`
        //        compaction drops!) and stays on public streets without cutting through `清河酒楼` (`b=0`).
        let hw_bid = scene.building_containing(-6_200, -29_700).map(|b| b.id);
        let hw_start = graph
            .nodes
            .iter()
            .filter(|n| n.floor_level == 0 && n.building_id == hw_bid)
            .min_by_key(|n| dist_2d_mm(n.x_mm, n.z_mm, -6_200, -29_700))
            .expect("HousingWest node")
            .id;
        let biscuit_goal = graph
            .nodes
            .iter()
            .filter(|n| n.floor_level == 0 && n.building_id.is_none())
            .min_by_key(|n| dist_2d_mm(n.x_mm, n.z_mm, 8_200, 7_600))
            .expect("DawnBiscuitStall street node")
            .id;
        let hw_plan = graph
            .plan_path_between_nodes(hw_start, biscuit_goal)
            .expect("HousingWest -> DawnBiscuitStall path");
        assert!(
            hw_plan.waypoints.len() <= 15,
            "HousingWest -> DawnBiscuitStall must stay <= 15 waypoints (got {})",
            hw_plan.waypoints.len()
        );
        assert!(
            !hw_plan.waypoints.iter().any(|w| w.building_id == Some(0)),
            "HousingWest -> DawnBiscuitStall must follow public streets instead of cutting through 清河酒楼"
        );
    }

    #[test]
    fn w10_site_nav_weighted_congestion_swept_los_and_right_hand_lanes() {
        let mut rng = RngService::new(42);
        let scene = SettlementScene::build_qinghe(&mut rng);
        let graph = SettlementNavGraph::from_scene(&scene);

        // 1. Parity when congestion & blocked_edges are empty
        let west_st = graph
            .nodes
            .iter()
            .filter(|n| {
                n.region == WorldRegionId::QingheTown
                    && n.kind == SiteNodeKind::StreetJunction
                    && n.floor_level == 0
            })
            .min_by_key(|n| dist_2d_mm(n.x_mm, n.z_mm, -13_100, 7_500))
            .expect("west market junction")
            .id;
        let east_st = graph
            .nodes
            .iter()
            .filter(|n| {
                n.region == WorldRegionId::QingheTown
                    && n.kind == SiteNodeKind::StreetJunction
                    && n.floor_level == 0
            })
            .min_by_key(|n| dist_2d_mm(n.x_mm, n.z_mm, 44_300, 7_500))
            .expect("east market junction")
            .id;
        let base_plan = graph
            .plan_path_between_nodes(west_st, east_st)
            .expect("west->east market path");
        let weighted_empty = graph
            .plan_path_weighted(west_st, east_st, &[], &[])
            .expect("weighted empty path");
        assert_eq!(base_plan, weighted_empty);
        assert!(base_plan.waypoints.len() >= 4);

        // 2. Blocking a directed edge along the baseline route forces a valid clear detour
        let u_blk = base_plan.waypoints[1].node_id;
        let v_blk = base_plan.waypoints[2].node_id;
        let detoured = graph
            .plan_path_weighted(west_st, east_st, &[], &[(u_blk, v_blk)])
            .expect("blocked-edge detour must exist");
        let uses_blocked = detoured
            .waypoints
            .windows(2)
            .any(|w| w[0].node_id == u_blk && w[1].node_id == v_blk);
        assert!(
            !uses_blocked,
            "plan_path_weighted must route around directed blocked edge ({u_blk} -> {v_blk})"
        );

        // 3. Heavy node congestion on an intermediate transit node increases cost / shifts route
        let mut congestion = vec![0u8; graph.nodes.len()];
        let mid_node = base_plan.waypoints[2].node_id;
        congestion[usize::from(mid_node)] = 8;
        let cong_plan = graph
            .plan_path_weighted(west_st, east_st, &congestion, &[])
            .expect("congested weighted path");
        assert!(
            cong_plan.total_cost_mm > base_plan.total_cost_mm
                || !cong_plan.waypoints.iter().any(|w| w.node_id == mid_node),
            "Congested transit node must either raise route cost or divert onto an alternate avenue"
        );

        // 4. Swept-LOS smoother removes redundant collinear street junctions while preserving
        //    start, goal, and ALL DoorwayPortal / BridgePortal / StairLanding portals!
        let mut smooth_street = base_plan.clone();
        let removed_street = graph.smooth_path_swept_los(&scene, &mut smooth_street, 340);
        assert!(
            removed_street >= 1 && smooth_street.waypoints.len() < base_plan.waypoints.len(),
            "Swept-LOS smoother must compact redundant collinear street waypoints on Market Street (orig={}, after={})",
            base_plan.waypoints.len(),
            smooth_street.waypoints.len()
        );
        assert_eq!(smooth_street.waypoints.first(), base_plan.waypoints.first());
        assert_eq!(smooth_street.waypoints.last(), base_plan.waypoints.last());
        for seg in smooth_street.waypoints.windows(2) {
            assert!(
                swept_corridor_clear_mm(
                    &scene,
                    WorldRegionId::QingheTown,
                    seg[0].x_mm,
                    seg[0].z_mm,
                    seg[1].x_mm,
                    seg[1].z_mm,
                    0,
                    None,
                    340,
                ),
                "Smoothed street segment ({},{})->({},{}) must remain 100% collision- and water-free",
                seg[0].x_mm,
                seg[0].z_mm,
                seg[1].x_mm,
                seg[1].z_mm
            );
        }

        // Cross-canal + doorway + 2F stair route: portals MUST NEVER be dropped by smoother!
        let south_latrine_node = graph
            .nodes
            .iter()
            .find(|n| {
                n.region == WorldRegionId::QingheTown
                    && n.capability == Some(SiteCapability::ToiletryLatrine)
                    && n.z_mm > 20_000
            })
            .expect("south latrine fixture")
            .id;
        let inn_2f_node = graph
            .nodes
            .iter()
            .find(|n| n.building_id == Some(0) && n.floor_level == 1)
            .expect("清河酒楼 2F node")
            .id;
        let mut portal_plan = graph
            .plan_path_between_nodes(south_latrine_node, inn_2f_node)
            .expect("south latrine -> 2F inn path");
        let portal_ids_before: Vec<u16> = portal_plan
            .waypoints
            .iter()
            .filter(|w| {
                matches!(
                    graph.nodes[usize::from(w.node_id)].kind,
                    SiteNodeKind::DoorwayPortal
                        | SiteNodeKind::BridgePortal
                        | SiteNodeKind::StairLanding
                )
            })
            .map(|w| w.node_id)
            .collect();
        assert!(!portal_ids_before.is_empty());
        let _ = graph.smooth_path_swept_los(&scene, &mut portal_plan, 340);
        let portal_ids_after: Vec<u16> = portal_plan
            .waypoints
            .iter()
            .filter(|w| {
                matches!(
                    graph.nodes[usize::from(w.node_id)].kind,
                    SiteNodeKind::DoorwayPortal
                        | SiteNodeKind::BridgePortal
                        | SiteNodeKind::StairLanding
                )
            })
            .map(|w| w.node_id)
            .collect();
        assert_eq!(
            portal_ids_before, portal_ids_after,
            "smooth_path_swept_los MUST strictly preserve all DoorwayPortal, BridgePortal, and StairLanding waypoints"
        );

        // 5. Right-hand portal & bridge lane offsets: exact Y-up handedness, antisymmetry, narrow-door clamp
        let north_bridge = right_hand_portal_lane_offset_mm(0, 10_000, 0, 0, 5_200, true);
        let south_bridge = right_hand_portal_lane_offset_mm(0, 0, 0, 10_000, 5_200, true);
        assert_eq!(
            north_bridge,
            (420, 0),
            "Heading North (-Z) -> right-hand lane is East (+X)"
        );
        assert_eq!(
            south_bridge,
            (-420, 0),
            "Heading South (+Z) -> right-hand lane is West (-X)"
        );
        assert_eq!(north_bridge.0, -south_bridge.0);

        let east_door = right_hand_portal_lane_offset_mm(0, 0, 4_000, 0, 3_600, false);
        let west_door = right_hand_portal_lane_offset_mm(4_000, 0, 0, 0, 3_600, false);
        assert_eq!(
            east_door,
            (0, 450),
            "Heading East (+X) -> right-hand lane is South (+Z)"
        );
        assert_eq!(
            west_door,
            (0, -450),
            "Heading West (-X) -> right-hand lane is North (-Z)"
        );

        let med_door = right_hand_portal_lane_offset_mm(0, 0, 0, -3_000, 1_800, false);
        assert!((350..=450).contains(&med_door.0) && med_door.1 == 0);

        // Narrow doorway (< 1_600 mm) and degenerate zero-length segment stay on centerline `(0, 0)`
        assert_eq!(
            right_hand_portal_lane_offset_mm(0, 0, 0, -2_000, 1_400, false),
            (0, 0)
        );
        assert_eq!(
            right_hand_portal_lane_offset_mm(100, 200, 100, 200, 5_000, true),
            (0, 0)
        );
    }

    #[test]
    fn w20_site_nav_zero_dead_end_street_junctions_and_new_housing_venues_connected() {
        let mut rng = RngService::new(42);
        let scene = SettlementScene::build_qinghe(&mut rng);
        let graph = SettlementNavGraph::from_scene(&scene);

        // 1. ZERO dead-end StreetJunctions (deg <= 1) anywhere in Qinghe Town!
        let dead_ends: Vec<_> = graph
            .nodes
            .iter()
            .enumerate()
            .filter(|(i, n)| {
                n.region == WorldRegionId::QingheTown
                    && n.kind == SiteNodeKind::StreetJunction
                    && graph.adj[*i].len() <= 1
            })
            .map(|(i, n)| (i, n.x_mm, n.z_mm, graph.adj[i].len()))
            .collect();
        assert!(
            dead_ends.is_empty(),
            "Expected 0 dead-end Qinghe StreetJunctions, found {:?}",
            dead_ends
        );

        // 2. All 5 newly upgraded North + South-bank Song residences export CivicVenueAnchors
        //    and route door-to-door across streets & bridges to Wazi Theater & Winehouse 2F!
        for code in [
            "venue.qinghe.housing_bing",
            "venue.qinghe.housing_ding",
            "venue.qinghe.housing_sw_north",
            "venue.qinghe.housing_sw_south",
            "venue.qinghe.housing_se",
        ] {
            let v = scene
                .civic_venues
                .iter()
                .find(|v| v.code == code)
                .unwrap_or_else(|| panic!("Missing civic venue {code}"));
            let inn = scene
                .civic_venues
                .iter()
                .find(|v| v.code == "venue.qinghe.winehouse_inn")
                .expect("winehouse_inn");
            let plan = plan_settlement_path_mm(
                &graph,
                v.anchor_x_mm,
                v.anchor_z_mm,
                0,
                inn.anchor_x_mm,
                inn.anchor_z_mm,
                1,
            )
            .unwrap_or_else(|| panic!("{code} -> winehouse_inn 2F path must exist"));
            assert!(plan.crosses_doorway && plan.uses_stairs);
        }
    }
}
