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

    // 1. Inspect explicit `PropKind::DoorLeaf` fixtures belonging to this building on floor 0
    for p in &scene.props {
        if p.building_id != Some(b.id) || p.floor_level != 0 || p.kind != PropKind::DoorLeaf {
            continue;
        }
        // Determine which outer perimeter wall this DoorLeaf sits on
        if (p.z_mm - b.max_z).abs() <= wall_tol {
            doors.push((
                p.x_mm,
                b.max_z,
                p.x_mm,
                b.max_z + 1_350,
                p.x_mm,
                b.max_z - 1_350,
                2_000,
            ));
        } else if (p.z_mm - b.min_z).abs() <= wall_tol {
            doors.push((
                p.x_mm,
                b.min_z,
                p.x_mm,
                b.min_z - 1_350,
                p.x_mm,
                b.min_z + 1_350,
                2_000,
            ));
        } else if (p.x_mm - b.min_x).abs() <= wall_tol {
            doors.push((
                b.min_x,
                p.z_mm,
                b.min_x - 1_350,
                p.z_mm,
                b.min_x + 1_350,
                p.z_mm,
                2_000,
            ));
        } else if (p.x_mm - b.max_x).abs() <= wall_tol {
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

    // 2. Scan perimeter wall gaps on South (`max_z`) and North (`min_z`) walls (`>= 1_400 mm` wide)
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
                let already = doors
                    .iter()
                    .any(|d| (d.0 - cx).abs() < 1_500 && (d.1 - wall_z).abs() < 900);
                if !already {
                    let (out_z, in_z) = if is_south {
                        (wall_z + 1_350, wall_z - 1_350)
                    } else {
                        (wall_z - 1_350, wall_z + 1_350)
                    };
                    doors.push((cx, wall_z, cx, out_z, cx, in_z, width));
                } else if let Some(d) = doors
                    .iter_mut()
                    .find(|d| (d.0 - cx).abs() < 1_500 && (d.1 - wall_z).abs() < 900)
                {
                    d.6 = d.6.max(width);
                }
            }
            cursor = cursor.max(s1);
        }
        if b.max_x - cursor >= 1_400 {
            let cx = (cursor + b.max_x) / 2;
            let width = b.max_x - cursor;
            let already = doors
                .iter()
                .any(|d| (d.0 - cx).abs() < 1_500 && (d.1 - wall_z).abs() < 900);
            if !already {
                let (out_z, in_z) = if is_south {
                    (wall_z + 1_350, wall_z - 1_350)
                } else {
                    (wall_z - 1_350, wall_z + 1_350)
                };
                doors.push((cx, wall_z, cx, out_z, cx, in_z, width));
            }
        }
    };
    scan_ew_wall(b.max_z, true);
    scan_ew_wall(b.min_z, false);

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

/// Checks whether a straight outdoor segment between `(ax, az)` and `(bx, bz)` stays clear of
/// Qinghe's open canal water (unless on a bridge), Qixia Lotus Pond, and solid walls on floor 0.
fn outdoor_segment_clear(scene: &SettlementScene, ax: i32, az: i32, bx: i32, bz: i32) -> bool {
    let steps = (dist_2d_mm(ax, az, bx, bz) / 400).clamp(4, 128);
    for i in 0..=steps {
        let px = ax + (((bx - ax) as i64 * i) / steps) as i32;
        let pz = az + (((bz - az) as i64 * i) / steps) as i32;

        // Canal water check (outside bridge decks)
        if pz > scene.canal_min_z + 250 && pz < scene.canal_max_z - 250 {
            let on_bridge = scene
                .bridges
                .iter()
                .any(|br| px >= br.min_x + 200 && px <= br.max_x - 200);
            if !on_bridge {
                return false;
            }
        }
        // Qixia Lotus Pond check (outside central stepping causeway `18.1..20.9 m`)
        if px > scene.pond.min_x - 200
            && px < scene.pond.max_x + 200
            && pz > scene.pond.min_z - 200
            && pz < scene.pond.max_z + 200
            && !(18_300..=20_700).contains(&px)
        {
            return false;
        }
        // Floor-0 solid walls check
        for w in &scene.walls {
            if w.floor_level != 0 {
                continue;
            }
            if px >= w.min_x - 260
                && px <= w.max_x + 260
                && pz >= w.min_z - 260
                && pz <= w.max_z + 260
            {
                return false;
            }
        }
    }
    true
}

impl SettlementNavGraph {
    /// Compiles a complete deterministic 3D door-to-door navigation graph from `SettlementScene`:
    /// streets, bridges, doorway portals, interior rooms (`1F–3F`), `StairDef` vertical edges,
    /// fixture slots, and outer macro-city civic annex anchors.
    pub fn from_scene(scene: &SettlementScene) -> Self {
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

        // 1. Qinghe Core Street & Boulevard Junction Spine (floor 0)
        //    (a) Grand Market Street (`z = 7_500 mm`, south of stalls / north of canal quay)
        let market_xs = [
            -34_100, -25_000, -13_100, -4_400, 8_200, 20_500, 23_900, 33_000, 44_300, 52_900,
        ];
        let mut market_ids = Vec::with_capacity(market_xs.len());
        for &mx in &market_xs {
            let nid = add_node(
                &mut nodes,
                &mut adj,
                SiteNodeKind::StreetJunction,
                WorldRegionId::QingheTown,
                mx,
                7_500,
                14,
                0,
                None,
                None,
                None,
                8,
            );
            market_ids.push(nid);
        }
        for win in market_ids.windows(2) {
            link(&nodes, &mut adj, win[0], win[1], false, false, false);
        }

        //    (b) Northern Artisan Boulevard (`z = -21_200 mm`, fronting dwellings & north latrine)
        let north_xs = [
            -34_100, -20_000, -13_100, -8_500, 8_200, 19_100, 20_500, 32_000, 44_300, 52_900,
        ];
        let mut north_ids = Vec::with_capacity(north_xs.len());
        for &nx in &north_xs {
            let nid = add_node(
                &mut nodes,
                &mut adj,
                SiteNodeKind::StreetJunction,
                WorldRegionId::QingheTown,
                nx,
                -21_200,
                12,
                0,
                None,
                None,
                None,
                8,
            );
            north_ids.push(nid);
        }
        for win in north_ids.windows(2) {
            link(&nodes, &mut adj, win[0], win[1], false, false, false);
        }

        //    (c) North-South Alleys linking Market Street (`z = 7_500`) <-> Northern Boulevard (`z = -21_200`)
        let ns_alley_pairs = [
            (0usize, 0usize, -34_100), // West Timber lane
            (2, 2, -13_100),           // West Winehouse alley
            (4, 4, 8_200),             // Winehouse/Yamen alley
            (5, 6, 20_500),            // Yamen/Apothecary alley
            (8, 8, 44_300),            // Smithy/Textile alley
        ];
        for (m_idx, n_idx, ax) in ns_alley_pairs {
            let mid_s = add_node(
                &mut nodes,
                &mut adj,
                SiteNodeKind::StreetJunction,
                WorldRegionId::QingheTown,
                ax,
                -4_500,
                12,
                0,
                None,
                None,
                None,
                6,
            );
            let mid_n = add_node(
                &mut nodes,
                &mut adj,
                SiteNodeKind::StreetJunction,
                WorldRegionId::QingheTown,
                ax,
                -14_500,
                12,
                0,
                None,
                None,
                None,
                6,
            );
            link(
                &nodes,
                &mut adj,
                market_ids[m_idx],
                mid_s,
                false,
                false,
                false,
            );
            link(&nodes, &mut adj, mid_s, mid_n, false, false, false);
            link(
                &nodes,
                &mut adj,
                mid_n,
                north_ids[n_idx],
                false,
                false,
                false,
            );
        }

        //    (d) South Canal Quay (`z = 21_200`), open garden bypasses (`x = 4_400`, `x = 37_000`, `x = 50_800`),
        //        and South Boulevard (`z = 43_800`) — strictly clear of Qixia Garden walls & W1 building walls!
        let south_quay_xs = [
            -34_100, -26_200, -4_400, 4_400, 19_500, 23_900, 37_000, 50_800,
        ];
        let mut south_quay_ids = Vec::with_capacity(south_quay_xs.len());
        for &sx in &south_quay_xs {
            let nid = add_node(
                &mut nodes,
                &mut adj,
                SiteNodeKind::StreetJunction,
                WorldRegionId::QingheTown,
                sx,
                21_200,
                28,
                0,
                None,
                None,
                None,
                8,
            );
            south_quay_ids.push(nid);
        }
        for win in south_quay_ids.windows(2) {
            link(&nodes, &mut adj, win[0], win[1], false, false, false);
        }

        let south_blvd_xs = [
            -34_100, -17_800, -4_400, 4_400, 19_500, 37_000, 41_600, 50_800, 55_400,
        ];
        let mut south_blvd_ids = Vec::with_capacity(south_blvd_xs.len());
        for &sx in &south_blvd_xs {
            let nid = add_node(
                &mut nodes,
                &mut adj,
                SiteNodeKind::StreetJunction,
                WorldRegionId::QingheTown,
                sx,
                43_800,
                12,
                0,
                None,
                None,
                None,
                8,
            );
            south_blvd_ids.push(nid);
        }
        for win in south_blvd_ids.windows(2) {
            link(&nodes, &mut adj, win[0], win[1], false, false, false);
        }

        // South N-S connectors: West Timber lane (`-34.1m`), Watermill-Bathhouse lane (`z=33.0m`),
        // Hongqiao South Ave (`-4.4m`), Qixia West Outer Walk (`x=4.4m`, clear of Qixia West Wall `5.8..6.22m`),
        // Qixia Pond Causeway (`x=19.5m`), Qixia East Alley (`x=37.0m`, clear of Qixia East Wall `35.8..36.22m`
        // and Theater West Wall `37.8m`!), and Theater-Latrine East Alley (`x=50.8m`).
        let qixia_west_mid = add_node(
            &mut nodes,
            &mut adj,
            SiteNodeKind::StreetJunction,
            WorldRegionId::QingheTown,
            4_400,
            34_000,
            15,
            0,
            None,
            None,
            None,
            6,
        );
        let qixia_east_gate_in = add_node(
            &mut nodes,
            &mut adj,
            SiteNodeKind::StreetJunction,
            WorldRegionId::QingheTown,
            34_000,
            34_000,
            15,
            0,
            None,
            None,
            None,
            6,
        );
        let qixia_east_alley = add_node(
            &mut nodes,
            &mut adj,
            SiteNodeKind::StreetJunction,
            WorldRegionId::QingheTown,
            37_000,
            34_000,
            15,
            0,
            None,
            None,
            None,
            6,
        );
        let theater_east_alley = add_node(
            &mut nodes,
            &mut adj,
            SiteNodeKind::StreetJunction,
            WorldRegionId::QingheTown,
            50_800,
            34_000,
            15,
            0,
            None,
            None,
            None,
            6,
        );
        let west_mill_lane = add_node(
            &mut nodes,
            &mut adj,
            SiteNodeKind::StreetJunction,
            WorldRegionId::QingheTown,
            -26_200,
            33_000,
            12,
            0,
            None,
            None,
            None,
            6,
        );
        let west_timber_mid = add_node(
            &mut nodes,
            &mut adj,
            SiteNodeKind::StreetJunction,
            WorldRegionId::QingheTown,
            -34_100,
            33_000,
            10,
            0,
            None,
            None,
            None,
            6,
        );
        let hongqiao_south_mid = add_node(
            &mut nodes,
            &mut adj,
            SiteNodeKind::StreetJunction,
            WorldRegionId::QingheTown,
            -4_400,
            33_000,
            14,
            0,
            None,
            None,
            None,
            8,
        );
        let academy_gate_node = add_node(
            &mut nodes,
            &mut adj,
            SiteNodeKind::StreetJunction,
            WorldRegionId::QingheTown,
            19_500,
            49_200,
            24,
            0,
            None,
            None,
            None,
            6,
        );

        link(
            &nodes,
            &mut adj,
            south_quay_ids[0],
            west_timber_mid,
            false,
            false,
            false,
        );
        link(
            &nodes,
            &mut adj,
            west_timber_mid,
            south_blvd_ids[0],
            false,
            false,
            false,
        );
        link(
            &nodes,
            &mut adj,
            west_timber_mid,
            west_mill_lane,
            false,
            false,
            false,
        );
        link(
            &nodes,
            &mut adj,
            south_quay_ids[2],
            hongqiao_south_mid,
            false,
            false,
            false,
        );
        link(
            &nodes,
            &mut adj,
            hongqiao_south_mid,
            south_blvd_ids[2],
            false,
            false,
            false,
        );
        link(
            &nodes,
            &mut adj,
            hongqiao_south_mid,
            west_mill_lane,
            false,
            false,
            false,
        );
        link(
            &nodes,
            &mut adj,
            south_quay_ids[3],
            qixia_west_mid,
            false,
            false,
            false,
        );
        link(
            &nodes,
            &mut adj,
            qixia_west_mid,
            south_blvd_ids[3],
            false,
            false,
            false,
        );
        link(
            &nodes,
            &mut adj,
            south_quay_ids[4],
            south_blvd_ids[4],
            false,
            false,
            true,
        ); // Qixia Pond timber causeway
        link(
            &nodes,
            &mut adj,
            south_blvd_ids[4],
            academy_gate_node,
            false,
            false,
            false,
        );
        // Open N-S lane at x = 37.0 m between Qixia East Wall & Opera Theater West Wall (+ East Moon Gate!)
        link(
            &nodes,
            &mut adj,
            south_quay_ids[6],
            qixia_east_alley,
            false,
            false,
            false,
        );
        link(
            &nodes,
            &mut adj,
            qixia_east_alley,
            qixia_east_gate_in,
            false,
            false,
            false,
        );
        link(
            &nodes,
            &mut adj,
            qixia_east_alley,
            south_blvd_ids[5],
            false,
            false,
            false,
        );
        // Open N-S lane at x = 50.8 m between Opera Theater East Wall & South Latrine West Wall
        link(
            &nodes,
            &mut adj,
            south_quay_ids[7],
            theater_east_alley,
            false,
            false,
            false,
        );
        link(
            &nodes,
            &mut adj,
            theater_east_alley,
            south_blvd_ids[7],
            false,
            false,
            false,
        );

        // 2. Canal Bridges (`scene.bridges`: West Timber, Qinghe Hongqiao, East Timber)
        for br in &scene.bridges {
            let bx = (br.min_x + br.max_x) / 2;
            let north_y = scene.ground_height_mm(bx, 10_800);
            let crown_y = scene.ground_height_mm(bx, 15_700);
            let south_y = scene.ground_height_mm(bx, 20_600);
            let bn = add_node(
                &mut nodes,
                &mut adj,
                SiteNodeKind::BridgePortal,
                WorldRegionId::QingheTown,
                bx,
                10_800,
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
                bx,
                20_600,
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
                dist_2d_mm(nodes[id as usize].x_mm, nodes[id as usize].z_mm, bx, 10_800)
            }) {
                link(&nodes, &mut adj, m_id, bn, false, false, false);
            }
            if let Some(&s_id) = south_quay_ids.iter().min_by_key(|&&id| {
                dist_2d_mm(nodes[id as usize].x_mm, nodes[id as usize].z_mm, bx, 20_600)
            }) {
                link(&nodes, &mut adj, bs, s_id, false, false, false);
            }
        }

        let street_node_count = nodes.len();

        // Map BuildingId -> venue_id for fast lookup
        let mut building_venue: BTreeMap<BuildingId, u16> = BTreeMap::new();
        for v in &scene.civic_venues {
            if let Some(bid) = v.building_id {
                building_venue.insert(bid, v.id);
            }
        }

        // 3. Walkable Qinghe Buildings: Doorway Portals, 1F–3F Rooms, Stairs & Fixture Slots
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

            // (a) Floor-0 rooms
            let mut f0_rooms = Vec::new();
            for r in scene.rooms.iter().filter(|r| r.building_id == b.id) {
                let rx = (r.min_x + r.max_x) / 2;
                let rz = (r.min_z + r.max_z) / 2;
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
            // Link rooms sharing the same building & floor 0
            for i in 0..f0_rooms.len() {
                for j in (i + 1)..f0_rooms.len() {
                    link(
                        &nodes,
                        &mut adj,
                        f0_rooms[i].0,
                        f0_rooms[j].0,
                        false,
                        true,
                        false,
                    );
                }
            }
            building_floor_rooms.insert((b.id, 0), f0_rooms.clone());

            // (b) Upper-floor rooms (`floor_level >= 1`)
            for ur in scene.upper_rooms.iter().filter(|r| r.building_id == b.id) {
                let rx = (ur.min_x + ur.max_x) / 2;
                let rz = (ur.min_z + ur.max_z) / 2;
                let uy = base_y + i32::from(ur.floor_level) * 3_450 + 50;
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
                    for i in 0..list.len() {
                        for j in (i + 1)..list.len() {
                            link(&nodes, &mut adj, list[i].0, list[j].0, false, true, false);
                        }
                    }
                }
            }

            // (c) Doorway Portals (exterior threshold <-> doorway center <-> interior room)
            let doors = detect_building_doorways(scene, b);
            for (dx, dz, out_x, out_z, in_x, in_z, _w) in doors {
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
                link(&nodes, &mut adj, out_id, in_id, false, true, false);

                // Connect interior doorway threshold to the room containing `(in_x, in_z)` (or nearest floor-0 room)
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
                    link(&nodes, &mut adj, in_id, r_id, false, true, false);
                }

                // Connect exterior doorway threshold to nearest unobstructed street/junction node(s)
                let mut street_cands: Vec<(i64, u16)> = (0..street_node_count as u16)
                    .map(|sid| {
                        let sn = &nodes[sid as usize];
                        (dist_2d_mm(out_x, out_z, sn.x_mm, sn.z_mm), sid)
                    })
                    .collect();
                street_cands.sort_unstable();
                let mut attached = 0usize;
                for &(_d, sid) in street_cands.iter().take(6) {
                    let sn = &nodes[sid as usize];
                    if outdoor_segment_clear(scene, out_x, out_z, sn.x_mm, sn.z_mm) {
                        link(&nodes, &mut adj, out_id, sid, false, false, false);
                        attached += 1;
                        if attached >= 2 {
                            break;
                        }
                    }
                }
                if attached == 0
                    && let Some(&(_, sid)) = street_cands.first()
                {
                    link(&nodes, &mut adj, out_id, sid, false, false, false);
                }
            }

            // (d) Vertical `StairDef` edges linking floor_level `from_floor <-> to_floor`
            for st in scene.stairs.iter().filter(|st| st.building_id == b.id) {
                let (bx, bz, tx, tz) = match st.ascend_axis {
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
                    link(&nodes, &mut adj, bot_id, rid, false, false, false);
                }
                if let Some(upper_rooms) = building_floor_rooms.get(&(b.id, st.to_floor))
                    && let Some(&(rid, _, _, _, _)) =
                        upper_rooms.iter().min_by_key(|&&(nid, _, _, _, _)| {
                            dist_2d_mm(nodes[nid as usize].x_mm, nodes[nid as usize].z_mm, tx, tz)
                        })
                {
                    link(&nodes, &mut adj, top_id, rid, false, false, false);
                }
            }
        }

        // 4. Interactive Fixture Slots inside indexed walkable buildings (beds, latrines, tubs, looms, millstones, benches, etc.)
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
                    let fid = add_node(
                        &mut nodes,
                        &mut adj,
                        SiteNodeKind::FixtureSlot,
                        WorldRegionId::QingheTown,
                        p.x_mm,
                        p.z_mm,
                        p.y_mm,
                        0,
                        None,
                        Some(cap),
                        None,
                        2,
                    );
                    let mut street_cands: Vec<(i64, u16)> = (0..street_node_count as u16)
                        .filter(|&id| {
                            let sn = &nodes[id as usize];
                            sn.kind == SiteNodeKind::StreetJunction
                                && outdoor_segment_clear(scene, p.x_mm, p.z_mm, sn.x_mm, sn.z_mm)
                        })
                        .map(|id| {
                            let sn = &nodes[id as usize];
                            (dist_2d_mm(sn.x_mm, sn.z_mm, p.x_mm, p.z_mm), id)
                        })
                        .collect();
                    street_cands.sort_unstable();
                    if let Some(&(_, sid)) = street_cands.first() {
                        link(&nodes, &mut adj, fid, sid, false, false, false);
                    }
                }
                continue;
            };
            let Some(floor_rooms) = building_floor_rooms.get(&(bid, p.floor_level)) else {
                continue;
            };
            let Some(&(rid, _, _, _, _)) = floor_rooms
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
            let venue_id = building_venue.get(&bid).copied();
            let fid = add_node(
                &mut nodes,
                &mut adj,
                SiteNodeKind::FixtureSlot,
                WorldRegionId::QingheTown,
                p.x_mm,
                p.z_mm,
                p.y_mm,
                p.floor_level,
                Some(bid),
                Some(cap),
                venue_id,
                1,
            );
            link(&nodes, &mut adj, fid, rid, false, false, false);
        }

        // 4b. Qinghe Canal Wharf `SiteCapability::MarketWharf` anchor node linked cleanly to the quay spine
        if let Some(wharf_v) = scene
            .civic_venues
            .iter()
            .find(|v| v.code == "venue.qinghe.canal_wharf")
        {
            let wid = add_node(
                &mut nodes,
                &mut adj,
                SiteNodeKind::FixtureSlot,
                WorldRegionId::QingheTown,
                wharf_v.entry_x_mm,
                wharf_v.entry_z_mm,
                scene.ground_height_mm(wharf_v.entry_x_mm, wharf_v.entry_z_mm),
                0,
                None,
                Some(SiteCapability::MarketWharf),
                Some(wharf_v.id),
                wharf_v.slot_capacity,
            );
            let mut cands: Vec<(i64, u16)> = (0..street_node_count as u16)
                .filter(|&id| {
                    let sn = &nodes[id as usize];
                    sn.kind == SiteNodeKind::StreetJunction
                        && outdoor_segment_clear(
                            scene,
                            wharf_v.entry_x_mm,
                            wharf_v.entry_z_mm,
                            sn.x_mm,
                            sn.z_mm,
                        )
                })
                .map(|id| {
                    let sn = &nodes[id as usize];
                    (
                        dist_2d_mm(sn.x_mm, sn.z_mm, wharf_v.entry_x_mm, wharf_v.entry_z_mm),
                        id,
                    )
                })
                .collect();
            cands.sort_unstable();
            if let Some(&(_, sid)) = cands.first() {
                link(&nodes, &mut adj, wid, sid, false, false, false);
            }
        }

        // 5. Outer Macro-City Civic Annex & Hall Local Graph Nodes (`18/18` outer cities)
        //    Uses dry arrival-gate & dry shore perimeter hubs (never open lake water or monument cores!)
        //    and populates exact `venue_id` on every outer hall & annex node.
        let mut venue_by_code: BTreeMap<&str, u16> = BTreeMap::new();
        for v in &scene.civic_venues {
            venue_by_code.insert(v.code.as_str(), v.id);
        }
        let waygraph = crate::horizon_waygraph::continent_waygraph();
        let mut macro_hub_nodes: BTreeMap<u8, Vec<u16>> = BTreeMap::new();

        for interior in &scene.macro_interiors {
            let gate_nid = waygraph.destination_node_for_region(interior.region);
            let gate_node = &waygraph.nodes[gate_nid as usize];
            let mut dry_hubs = Vec::new();
            let gid = add_node(
                &mut nodes,
                &mut adj,
                SiteNodeKind::StreetJunction,
                interior.region,
                gate_node.x_mm,
                gate_node.z_mm,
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
                    let rid = add_node(
                        &mut nodes,
                        &mut adj,
                        SiteNodeKind::StreetJunction,
                        interior.region,
                        rx,
                        rz,
                        interior.base_elev_mm,
                        0,
                        None,
                        None,
                        None,
                        12,
                    );
                    link(&nodes, &mut adj, prev, rid, false, false, false);
                    dry_hubs.push(rid);
                    prev = rid;
                }
                link(&nodes, &mut adj, prev, gid, false, false, false);
            }

            let hall_code = format!("venue.macro.{}", interior.building_code);
            let hall_vid = venue_by_code.get(hall_code.as_str()).copied();
            let (entry_x, entry_z) = interior
                .doorways
                .iter()
                .find(|d| d.from_room_id.is_none())
                .map_or(
                    (
                        (interior.footprint_min_x_mm + interior.footprint_max_x_mm) / 2,
                        interior.footprint_max_z_mm + 1_200,
                    ),
                    |d| (d.center_x_mm, d.center_z_mm + 1_200),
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
            let hall_id = add_node(
                &mut nodes,
                &mut adj,
                SiteNodeKind::RoomInterior,
                interior.region,
                (interior.footprint_min_x_mm + interior.footprint_max_x_mm) / 2,
                (interior.footprint_min_z_mm + interior.footprint_max_z_mm) / 2,
                interior.base_elev_mm + crate::FLAGSHIP_PLINTH_MM,
                0,
                None,
                Some(SiteCapability::FoodDining),
                hall_vid,
                10,
            );
            link(&nodes, &mut adj, hall_entry_id, hall_id, false, true, false);
            if let Some(&nearest_hub) = dry_hubs.iter().min_by_key(|&&hid| {
                dist_2d_mm(
                    nodes[hid as usize].x_mm,
                    nodes[hid as usize].z_mm,
                    entry_x,
                    entry_z,
                )
            }) {
                link(
                    &nodes,
                    &mut adj,
                    nearest_hub,
                    hall_entry_id,
                    false,
                    false,
                    false,
                );
            }
            dry_hubs.push(hall_entry_id);
            macro_hub_nodes.insert(interior.region as u8, dry_hubs);
        }
        for annex in &scene.macro_civic_annexes {
            let cap = match annex.kind {
                MacroAnnexKind::SanitationWellPavilion => SiteCapability::ToiletryLatrine,
                MacroAnnexKind::SupplyGranaryDepot => SiteCapability::GrainMillGranary,
                MacroAnnexKind::LeisureTeaStage => SiteCapability::TheaterLeisure,
            };
            let annex_vid = venue_by_code.get(annex.code.as_str()).copied();
            let entry_id = add_node(
                &mut nodes,
                &mut adj,
                SiteNodeKind::DoorwayPortal,
                annex.region,
                annex.entry_x_mm,
                annex.entry_z_mm,
                annex.base_elev_mm,
                0,
                None,
                None,
                annex_vid,
                6,
            );
            let aid = add_node(
                &mut nodes,
                &mut adj,
                SiteNodeKind::CivicAnnexSlot,
                annex.region,
                annex.center_x_mm,
                annex.center_z_mm,
                annex.base_elev_mm,
                0,
                None,
                Some(cap),
                annex_vid,
                6,
            );
            link(&nodes, &mut adj, entry_id, aid, false, false, false);
            if let Some(hubs) = macro_hub_nodes.get(&(annex.region as u8))
                && let Some(&nearest_hub) = hubs.iter().min_by_key(|&&hid| {
                    dist_2d_mm(
                        nodes[hid as usize].x_mm,
                        nodes[hid as usize].z_mm,
                        annex.entry_x_mm,
                        annex.entry_z_mm,
                    )
                })
            {
                link(&nodes, &mut adj, nearest_hub, entry_id, false, false, false);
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
                if !outdoor_segment_clear(&scene, na.x_mm, na.z_mm, nb.x_mm, nb.z_mm) {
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
}
