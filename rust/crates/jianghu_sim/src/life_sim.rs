//! M39 Real-World Mechanistic Northern Song Living-Character Life-Routine Engine (`百业民生`).
//!
//! Replaces random waypoint wandering (`cycle * 11213`) with a genuine real-world circadian,
//! physiological, economic, and culinary life simulation bound 1-to-1 onto live 3D Tier-0
//! townspeople in `SimWorld::agents`!
//!
//! Every live `LivingResident` (32 named Qinghe inhabitants — artisans, farmers, fishers, scholars,
//! constables, plus the Culinary Guild: Head Chef, Tea Master, Confectioner, Brewer, Night-Market
//! Hawker, Ice-Cellar Keeper, Spice Merchant, and Lacquer Takeout Runner `食盒跑堂`):
//! - Maintains real homeostatic needs (`hunger_bps`, `thirst_bps`, `fatigue_bps`, `social_bps`)
//!   and a personal copper purse (`copper_wen`).
//! - Plans multi-hop routes along Qinghe's real street & bridge road-graph (always crossing
//!   `清河虹桥` cleanly between North and South canal banks — never walking into water/walls!).
//! - Executes real physical mechanisms:
//!   1. Wakes at dawn → walks to `晓市炊饼摊` → queues & buys `武大炊饼` / `羊肉汤饼` / `杏仁酪`
//!      (deducting real copper, decrementing real `GastronomyState::dish_stock`, playing `Eating`).
//!   2. Commutes to real workplace (`清河酒楼`, `建盏茶坊`, `玄铁打铁铺`, `回春堂`, `南岸渔港`,
//!      `栖霞书院`, `糖酪茶果铺`, `北山酒坊`) and performs real craft/cooking/whisking/supply work.
//!   3. Takeout Runner (`小顺子`) picks up real `朱漆食盒` lacquer food boxes at `清河酒楼`, crosses
//!      Hongqiao Bridge briskly, delivers to `栖霞书院` or `建盏茶坊`, and returns!
//!   4. Midday dining & `建盏斗茶雅会` tea contest socializing with authentic Song `叉手礼` greetings.
//!   5. Evening `州桥夜市` promenade sampling `灌浆馒头`, `旋煎羊白肠`, `荷花酥`, `冰雪冷元子`
//!      before returning home to rest indoors at night (while Night Watchman patrols!).

use crate::{
    agents::{AI_DEAD, AI_FLEE, ANIM_IDLE, ANIM_WALK, AgentStore},
    character_kernel::{
        CharacterBody, CharacterMoveIntent, CharacterNeeds, CivicActionKind, CivicActorMut,
        OUTER_WATER_CLEARANCE_MM, complete_reserved_latrine_stall, execute_civic_action,
        reserve_latrine_stall, segment_hits_outer_water, step_character_body, step_character_needs,
    },
    desiring_living::SongAssemblageKind,
    gastronomy::{DishThermalProfile, GastronomyState, SONG_MENU},
    npc_nav::{NpcNavSystem, NpcPath3d},
    sku_fx::{
        SkuFxActorKind, SkuInteractionFxEvent, SkuInteractionFxRing, resolve_civic_sku_fx,
        resolve_finished_sku_fx,
    },
    supply_chain::{
        CarrierPropKind, SectorBomRecipe, SectorKind, SupplyChainState, SupplyCommodity,
        SupplyVenueId,
    },
};
use jianghu_core::{Faction, RngService, atan2_u16, cos_bps, hash::StateHasher, sin_bps};
use jianghu_world::{MacroAnnexKind, RegionRegistry, SettlementScene, WorldRegionId, linan};
pub(crate) mod lake_walkers;
use lake_walkers::Party;

pub const LIVING_RESIDENT_COUNT: usize = 40;
pub const SONG_HOUSEHOLD_COUNT: usize = 10;
pub const CONFECTIONER: u8 = 12;

pub fn shop_shift(shichen: u8) -> bool {
    shichen <= 6
}

pub(crate) fn food_tax(paid: u32) -> u32 {
    (paid / 50).max(u32::from(paid != 0))
}

impl LivingResident {
    pub fn is_confectioner(&self) -> bool {
        self.resident_id == CONFECTIONER && self.work_venue == TownVenue::ConfectionShop
    }

    // The shop needs a fixed side of the counter. A normal venue slot can
    // drift after a chat, and the generic 95 cm arrival radius exceeds the
    // depth of the working space. Use the east opening in both directions.
    fn tend_counter(&mut self, agents: &mut AgentStore, shichen: u8, customer: bool) -> bool {
        use jianghu_world::qinghe as shop;
        let i = self.agent_idx;
        let (x, z) = (agents.rel_x_mm[i], agents.rel_z_mm[i]);
        let open = shop_shift(shichen) && self.health_bps >= 7_200;
        let dest = if open {
            self.work_venue
        } else {
            self.home_venue
        };
        // At the end of a batch he checks supplies at the rear cabinet.
        // Reaching a shelf and turning to a customer take real steps. Do
        // not lock the actor to a service mark for the whole working day.
        let behind = (shop::X - 540..=shop::EXIT_X).contains(&x) && z <= shop::WORK_Z + 4;
        let checking = open && behind && !customer && (60..=184).contains(&self.dwell_ticks);
        let target = if checking {
            shop::PREP
        } else if open {
            shop::WORK
        } else {
            self.home_venue.pos_mm()
        };
        if self.target_venue != dest
            || self.waypoints[2] != target
            || self.wp_idx >= self.wp_len && (x, z) != target
        {
            self.target_venue = dest;
            let doorway = (shop::EXIT_X, shop::WORK_Z);
            let street = (shop::EXIT_X, self.home_venue.pos_mm().1);
            let path = if open {
                [street, doorway, target, target]
            } else {
                [doorway, street, target, target]
            };
            self.waypoints = path;
            self.wp_len = 3;
            self.wp_idx = if open {
                if behind || z <= shop::WORK_Z {
                    2
                } else if x <= shop::EXIT_X {
                    1
                } else {
                    0
                }
            } else if z >= street.1 {
                2
            } else if x >= shop::EXIT_X {
                1
            } else {
                0
            };
        }
        let waypoint = self.waypoints[usize::from(self.wp_idx.min(self.wp_len.saturating_sub(1)))];
        let (dx, dz) = (waypoint.0 - x, waypoint.1 - z);
        let spread = dx.abs().max(dz.abs());
        let stationed = spread <= 2 && self.wp_idx + 1 >= self.wp_len;
        self.carried_prop = CarriedPropKind::None;
        if spread <= 2 {
            agents.rel_x_mm[i] = waypoint.0;
            agents.rel_z_mm[i] = waypoint.1;
            self.wp_idx = self.wp_idx.saturating_add(1).min(self.wp_len);
            agents.vel_x_mm[i] = 0;
            agents.vel_z_mm[i] = 0;
        }
        if stationed {
            self.goal = if open {
                LiveActivityGoal::WorkingCraft
            } else {
                LiveActivityGoal::SleepingIndoors
            };
            self.status_zh = if checking {
                "拣料 · 理茶果匣"
            } else if open {
                "分酥 · 包茶果"
            } else {
                "收摊歇息"
            };
            self.dwell_ticks = self.dwell_ticks.saturating_sub(1);
            agents.anim_state[i] = ANIM_IDLE;
            let facing = if checking {
                shop::FACE_SHELF
            } else {
                shop::FACE_STREET
            };
            agents.yaw_u16[i] = turn_towards_u16(agents.yaw_u16[i], facing, 900);
        } else {
            self.goal = LiveActivityGoal::Commuting;
            self.status_zh = if checking || behind && open {
                "转身理货"
            } else if open {
                "往茶果铺开市"
            } else {
                "从东侧小巷归家"
            };
            if !behind || !open {
                self.dwell_ticks = 0;
            }
            agents.anim_state[i] = ANIM_WALK;
            if spread > 2 {
                let speed = (spread.min(28)) * 60;
                // L1 normalization keeps even a diagonal step bounded.
                let distance = dx.abs() + dz.abs();
                agents.vel_x_mm[i] =
                    (i64::from(dx) * i64::from(speed) / i64::from(distance)) as i32;
                agents.vel_z_mm[i] =
                    (i64::from(dz) * i64::from(speed) / i64::from(distance)) as i32;
                agents.yaw_u16[i] = turn_towards_u16(agents.yaw_u16[i], atan2_u16(dz, dx), 900);
            }
        }
        agents.anim_phase[i] = agents.anim_phase[i].wrapping_add(if stationed { 260 } else { 874 });
        stationed && checking && self.dwell_ticks == 79 && agents.yaw_u16[i] == shop::FACE_SHELF
    }
}

/// Named physical venues in Qinghe Town with verified unobstructed road/plaza coordinates (mm).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum TownVenue {
    HomeWestQuarter = 0,     // 西坊民宅
    HomeEastAlley = 1,       // 东巷宅院
    DawnBiscuitStall = 2,    // 晓市炊饼摊 (清河长街北侧)
    QingheWinehouse = 3,     // 清河酒楼·正店
    JianzhanTeaHouse = 4,    // 建盏茶坊·点茶亭 (虹桥东畔)
    ConfectionShop = 5,      // 糖酪茶果细点铺
    BeishanBrewery = 6,      // 北山酒坊
    ZhouqiaoNightMarket = 7, // 州桥夜市小食摊 (虹桥南广场)
    ApothecaryHall = 8,      // 回春堂药坊
    IronSmithy = 9,          // 玄铁打铁铺
    QixiaAcademy = 10,       // 栖霞书院
    SouthFisheryPier = 11,   // 南岸渔港码头
    WestGrainField = 12,     // 西郊农田
    HongqiaoBridgeN = 13,    // 虹桥北口
    HongqiaoBridgeS = 14,    // 虹桥南口
    SixDoorsPost = 15,       // 六扇门巡亭
    // --- Wave-7 (M115) Real Walkable W1 Cutaway Civic Venues & 2F Inn ---
    HousingWest = 16,      // 安居坊民居甲 `[-14.5..-2.5, -34.5..-25.0]`
    HousingEast = 17,      // 安居坊民居乙 `[+12.6..+25.6, -34.5..-25.0]`
    LatrineNorth = 18,     // 北坊净房井台 `[-23.8..-16.2, -33.0..-25.0]`
    LatrineSouth = 19,     // 南岸净房井台 `[+51.6..+59.2, +34.8..+40.8]`
    PublicBathhouse = 20,  // 清泉混堂 · 公共浴堂 `[-26.8..-14.8, +34.0..+41.6]`
    WatermillGranary = 21, // 清河水磨粮仓 `[-30.0..-18.0, +22.6..+32.0]`
    TextileWorkshop = 22,  // 锦绣织染布庄 `[+47.2..+58.6, -11.2..-2.2]`
    WaziTheater = 23,      // 清河瓦舍 · 勾栏戏台 `[+37.8..+50.0, +30.8..+40.8]`
    CanalWharf = 24,       // 清河漕运码头
    WinehouseInn2F = 25,   // 清河酒楼 · 二楼客栈卧房 (`floor_level = 1`)
    TownWell = 26,         // 清河井台
    ShrineTemple = 27,     // 西竹古刹
    /// Dedicated east-alley home for `#12 张掌柜` (`sim/confection.rs` 470-tick shift exit).
    ConfectionAlley = 28,
    // --- Wave-20 (`#1222` `[w20-venue-coords-v2]`): 3 South-Bank Distributed Residences ---
    HousingSwNorth = 29, // 南岸合院民居 `B49: [-50.5..-38.0, +24.4..+35.4]` (6 beds)
    HousingSwSouth = 30, // 南岸麦田居 `B51: [-50.5..-38.0, +38.4..+47.9]` (5 beds)
    HousingSeTheater = 31, // 戏坊南居 `B50: [+38.6..+51.6, +47.8..+58.2]` (6 beds)
}

impl TownVenue {
    pub const COUNT: usize = 32;

    /// Exact unobstructed world `(x_mm, z_mm)` anchor inside Qinghe Town synced to `W20-3` (`#1222`).
    pub const fn pos_mm(self) -> (i32, i32) {
        match self {
            Self::HomeWestQuarter => (34_200, -27_600),
            Self::HomeEastAlley => (50_800, -27_600),
            Self::DawnBiscuitStall => (8_200, 7_600),
            Self::QingheWinehouse => (-4_400, -4_800),
            Self::JianzhanTeaHouse => (14_600, 8_200),
            Self::ConfectionShop => (18_800, 7_400),
            Self::BeishanBrewery => (-18_200, 7_200),
            Self::ZhouqiaoNightMarket => (-4_200, 23_200),
            Self::ApothecaryHall => (28_000, -4_600),
            Self::IronSmithy => (39_100, -5_600),
            Self::QixiaAcademy => (19_500, 58_600),
            Self::SouthFisheryPier => (50_000, 21_400),
            Self::WestGrainField => (-25_600, 51_600),
            Self::HongqiaoBridgeN => (-4_400, 10_600),
            Self::HongqiaoBridgeS => (-4_400, 20_800),
            Self::SixDoorsPost => (15_000, -4_500),
            Self::HousingWest => (-11_200, -27_200),
            Self::HousingEast => (16_000, -27_200),
            Self::LatrineNorth => (-20_600, -26_800),
            Self::LatrineSouth => (56_100, 39_400),
            Self::PublicBathhouse => (-23_400, 38_100),
            Self::WatermillGranary => (-26_200, 27_300),
            Self::TextileWorkshop => (50_800, -7_600),
            Self::WaziTheater => (41_600, 35_800),
            Self::CanalWharf => (6_700, 9_162),
            Self::WinehouseInn2F => (2_400, -6_200),
            Self::TownWell => (-22_600, -22_200),
            Self::ShrineTemple => (-27_400, -17_600),
            Self::ConfectionAlley => (24_500, 6_400),
            Self::HousingSwNorth => (-47_100, 32_800),
            Self::HousingSwSouth => (-47_100, 40_600),
            Self::HousingSeTheater => (42_000, 50_200),
        }
    }

    pub const fn is_south_of_canal(self) -> bool {
        matches!(
            self,
            Self::ZhouqiaoNightMarket
                | Self::QixiaAcademy
                | Self::SouthFisheryPier
                | Self::WestGrainField
                | Self::HongqiaoBridgeS
                | Self::LatrineSouth
                | Self::PublicBathhouse
                | Self::WatermillGranary
                | Self::WaziTheater
                | Self::HousingSwNorth
                | Self::HousingSwSouth
                | Self::HousingSeTheater
        )
    }

    pub const fn floor_level(self) -> u8 {
        match self {
            Self::WinehouseInn2F => 1,
            _ => 0,
        }
    }

    pub const fn is_indoor_dwelling(self) -> bool {
        matches!(
            self,
            Self::HousingWest
                | Self::HousingEast
                | Self::HomeWestQuarter
                | Self::HomeEastAlley
                | Self::WinehouseInn2F
                | Self::HousingSwNorth
                | Self::HousingSwSouth
                | Self::HousingSeTheater
        )
    }

    pub const fn name_zh(self) -> &'static str {
        match self {
            Self::HomeWestQuarter => "安居坊民居丙",
            Self::HomeEastAlley => "安居坊民居丁",
            Self::DawnBiscuitStall => "晓市炊饼摊",
            Self::QingheWinehouse => "清河酒楼",
            Self::JianzhanTeaHouse => "建盏茶坊",
            Self::ConfectionShop => "糖酪茶果铺",
            Self::BeishanBrewery => "北山酒坊",
            Self::ZhouqiaoNightMarket => "州桥夜市",
            Self::ApothecaryHall => "回春堂",
            Self::IronSmithy => "玄铁打铁铺",
            Self::QixiaAcademy => "栖霞书院",
            Self::SouthFisheryPier => "南岸渔港",
            Self::WestGrainField => "南郊农田",
            Self::HongqiaoBridgeN => "清河虹桥",
            Self::HongqiaoBridgeS => "虹桥南岸",
            Self::SixDoorsPost => "六扇门巡亭",
            Self::HousingWest => "安居坊民居甲",
            Self::HousingEast => "安居坊民居乙",
            Self::LatrineNorth => "北坊净房井台",
            Self::LatrineSouth => "南岸净房井台",
            Self::PublicBathhouse => "清泉混堂浴堂",
            Self::WatermillGranary => "清河水磨粮仓",
            Self::TextileWorkshop => "锦绣织染布庄",
            Self::WaziTheater => "清河瓦舍戏台",
            Self::CanalWharf => "清河漕运码头",
            Self::WinehouseInn2F => "清河酒楼二楼客栈",
            Self::TownWell => "清河井台",
            Self::ShrineTemple => "西竹古刹",
            Self::ConfectionAlley => "糖坊东巷宅",
            Self::HousingSwNorth => "南岸合院民居",
            Self::HousingSwSouth => "南岸麦田居",
            Self::HousingSeTheater => "戏坊南居",
        }
    }
}

/// Wave-11 (`P2.1` / `RC-6.2`): Exact real `PropKind::InnBed` mattress & bedside anchor so 100%
/// of `SleepingIndoors`/`InnLodging` residents recline cleanly on actual beds (`y_mm >= 500`)
/// instead of lying on dining-room floorboards or clipping partitions.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SleepBedAnchor {
    pub bed_x_mm: i32,
    pub bed_z_mm: i32,
    pub mattress_y_mm: i32,
    pub floor_y_mm: i32,
    pub bed_yaw_u16: u16,
    pub bedside_x_mm: i32,
    pub bedside_z_mm: i32,
    pub floor_level: u8,
    pub bed_building_id: Option<u16>,
}

/// Twelve standing places per venue. Businesses on the main street
/// share one survey. Elsewhere, use staggered rings on dry land.
pub struct VenueSlotRing;

impl VenueSlotRing {
    pub const SLOTS: u8 = 12;

    /// Deterministic per-house bed index (`0..house_resident_count`) so every resident in all 8
    /// residences receives a dedicated individual `InnBed` (`<= 1.0` resident/bed, `0` stacking!).
    pub fn resident_local_bed_slot(resident_id: u8) -> usize {
        let ri = usize::from(resident_id);
        if ri >= LIVING_RESIDENT_COUNT {
            return ri;
        }
        let home = RESIDENT_BLUEPRINTS[ri].home;
        let mut local = 0usize;
        for bp in RESIDENT_BLUEPRINTS.iter().take(ri) {
            if bp.home == home {
                local += 1;
            }
        }
        local
    }

    /// Returns the exact real `PropKind::InnBed` mattress slot (`y_mm >= 570` on 1F, `4_022` on 2F),
    /// its actual building ID, floor level & yaw from `scene.props`, and adjacent unobstructed
    /// bedside approach point.
    /// Wave-20 (`W20-4` / `#1222`): Supports all 8 distributed North+South Qinghe residences
    /// (`B00 2F`, `B39`, `B40`, `B47`, `B48`, `B49`, `B51`, `B50`, `43` total individual `InnBed`s
    /// across 1F & 2F), with clean fallback onto `B39`/`B40` when `B47..B51` are not yet walkable.
    pub fn sleep_bed_anchor(
        venue: TownVenue,
        slot_idx: u8,
        scene: Option<&SettlementScene>,
    ) -> Option<SleepBedAnchor> {
        let (target_name, fallback_name, only_2f) = match venue {
            TownVenue::HousingWest => ("安居坊民居甲", "安居坊民居甲", false),
            TownVenue::HousingEast => ("安居坊民居乙", "安居坊民居乙", false),
            TownVenue::HomeWestQuarter => ("安居坊民居丙", "安居坊民居甲", false),
            TownVenue::HomeEastAlley => ("安居坊民居丁", "安居坊民居乙", false),
            TownVenue::HousingSwNorth => ("南岸合院民居", "安居坊民居甲", false),
            TownVenue::HousingSwSouth => ("南岸麦田居", "安居坊民居甲", false),
            TownVenue::HousingSeTheater => ("戏坊南居", "安居坊民居乙", false),
            TownVenue::WinehouseInn2F => ("清河酒楼", "清河酒楼", true),
            _ => return None,
        };
        if let Some(sc) = scene {
            let exact_bldg = sc
                .buildings
                .iter()
                .find(|b| !b.is_background_shell && b.name_zh.contains(target_name));
            let matched_exact = exact_bldg.is_some();
            if let Some(bldg) = exact_bldg.or_else(|| {
                sc.buildings
                    .iter()
                    .find(|b| !b.is_background_shell && b.name_zh.contains(fallback_name))
            }) {
                // Collect ALL non-destroyed `InnBed` props in this building (both 1F & 2F for houses!)
                let mut beds = [(0u8, 0i32, 0i32, 0i32, 0u16); 12];
                let mut bed_count = 0usize;
                let mut beds_1f = 0usize;
                for p in &sc.props {
                    if !p.is_destroyed
                        && p.kind == jianghu_world::PropKind::InnBed
                        && p.building_id == Some(bldg.id)
                        && (!only_2f || p.floor_level == 1)
                        && bed_count < beds.len()
                    {
                        if p.floor_level == 0 {
                            beds_1f += 1;
                        }
                        beds[bed_count] = (p.floor_level, p.z_mm, p.x_mm, p.y_mm, p.yaw_u16);
                        bed_count += 1;
                    }
                }
                if bed_count > 0 {
                    beds[..bed_count].sort_by_key(|&(fl, bz, bx, _, _)| (fl, bz, bx));
                    let local_slot = if matched_exact {
                        Self::resident_local_bed_slot(slot_idx)
                    } else {
                        usize::from(slot_idx)
                    };
                    let bed_idx = local_slot % bed_count;
                    let (bfl, bz, bx, by, byaw) = beds[bed_idx];
                    // Zero twin-stacking whenever building has enough individual beds (`W20-3` v2)!
                    let twin_z_off = if matched_exact && local_slot < bed_count {
                        0
                    } else if local_slot.is_multiple_of(2) {
                        -280
                    } else {
                        280
                    };
                    let z_mid = (bldg.min_z + bldg.max_z) / 2;
                    let (bdx, bdz) = if only_2f {
                        if bx >= 4_200 { (-1_350, 0) } else { (0, 1_350) }
                    } else if bfl == 0 && (beds_1f <= 1 || bed_count <= 2) {
                        // Single-bed 1F bedrooms (`B39`, `B40`, `B51`) place the bed along the east
                        // wall (`max_x - 1_650`) with the `z_w` partition only 1.6 m north, so
                        // approach cleanly from the west doorway side (`-1_350, 0`).
                        (-1_350, 0)
                    } else if bz < z_mid {
                        (0, 1_350)
                    } else {
                        (0, -1_350)
                    };
                    return Some(SleepBedAnchor {
                        bed_x_mm: bx,
                        bed_z_mm: bz + twin_z_off,
                        mattress_y_mm: by + 520,
                        floor_y_mm: by,
                        bed_yaw_u16: byaw,
                        bedside_x_mm: bx + bdx,
                        bedside_z_mm: bz + bdz,
                        floor_level: bfl,
                        bed_building_id: Some(u16::from(bldg.id)),
                    });
                }
            }
        }
        let local_slot = Self::resident_local_bed_slot(slot_idx);
        let twin_z_off = if local_slot.is_multiple_of(2) {
            -280
        } else {
            280
        };
        let (bx, bz, by, bfl, bdx, bdz) = match (venue, (local_slot / 2) % 2) {
            (
                TownVenue::HousingWest
                | TownVenue::HomeWestQuarter
                | TownVenue::HousingSwNorth
                | TownVenue::HousingSwSouth,
                0,
            ) => (-4_200, -32_600, 52, 0u8, -1_250, 0),
            (
                TownVenue::HousingWest
                | TownVenue::HomeWestQuarter
                | TownVenue::HousingSwNorth
                | TownVenue::HousingSwSouth,
                _,
            ) => (-4_200, -27_000, 52, 0u8, -1_250, 0),
            (
                TownVenue::HousingEast | TownVenue::HomeEastAlley | TownVenue::HousingSeTheater,
                0,
            ) => (23_800, -32_600, 52, 0u8, -1_250, 0),
            (
                TownVenue::HousingEast | TownVenue::HomeEastAlley | TownVenue::HousingSeTheater,
                _,
            ) => (23_800, -27_000, 52, 0u8, -1_250, 0),
            (TownVenue::WinehouseInn2F, 0) => (1_400, -9_800, 3_502, 1u8, 0, 1_350),
            (TownVenue::WinehouseInn2F, _) => (4_100, -9_800, 3_502, 1u8, 0, 1_350),
            _ => return None,
        };
        Some(SleepBedAnchor {
            bed_x_mm: bx,
            bed_z_mm: bz + twin_z_off,
            mattress_y_mm: by + 520,
            floor_y_mm: by,
            bed_yaw_u16: 0,
            bedside_x_mm: bx + bdx,
            bedside_z_mm: bz + bdz,
            floor_level: bfl,
            bed_building_id: None,
        })
    }

    /// Scene-aware slot resolver keeping `B47`/`B48`/`B49`/`B51`/`B50` seamlessly dual-compatible
    /// both before and after `W20-3` (`#1222`) builds all 8 walkable multi-storey residences!
    pub fn slot_pos_mm_with_scene(
        venue: TownVenue,
        slot_idx: u8,
        scene: Option<&SettlementScene>,
    ) -> (i32, i32) {
        let (target_name, fallback_venue) = match venue {
            TownVenue::HomeWestQuarter => ("安居坊民居丙", TownVenue::HousingWest),
            TownVenue::HomeEastAlley => ("安居坊民居丁", TownVenue::HousingEast),
            TownVenue::HousingSwNorth => ("南岸合院民居", TownVenue::HousingWest),
            TownVenue::HousingSwSouth => ("南岸麦田居", TownVenue::HousingWest),
            TownVenue::HousingSeTheater => ("戏坊南居", TownVenue::HousingEast),
            _ => return Self::slot_pos_mm(venue, slot_idx),
        };
        let has_bldg = scene.is_some_and(|sc| {
            sc.buildings
                .iter()
                .any(|b| !b.is_background_shell && b.name_zh.contains(target_name))
        });
        if has_bldg {
            Self::slot_pos_mm(venue, slot_idx)
        } else {
            Self::slot_pos_mm(fallback_venue, slot_idx)
        }
    }

    pub fn slot_pos_mm(venue: TownVenue, slot_idx: u8) -> (i32, i32) {
        use jianghu_world::qinghe;
        match venue {
            TownVenue::DawnBiscuitStall => return qinghe::BREAKFAST_GUESTS.at(slot_idx),
            TownVenue::JianzhanTeaHouse => return qinghe::TEA_GUESTS.at(slot_idx),
            TownVenue::ConfectionShop => return qinghe::market_slot(slot_idx),
            TownVenue::QingheWinehouse => {
                // Wave-20 (`W20-4` / `#1211`): Unobstructed 1F grand-hall & dining slots inside
                // `清河酒楼` (`B00: [-12_000..6_000, -12_500..500]`, door `(-4_400, 500)`),
                // clear of dual-wok hearth, treasure vault, staircase & BanquetTable at `(-2800,-2000)`.
                const SLOTS: [(i32, i32); 12] = [
                    (-4_400, -4_800),
                    (-4_400, -3_200),
                    (-4_400, -1_600),
                    (-6_200, -4_800),
                    (-6_200, -3_200),
                    (-6_200, -1_600),
                    (-2_600, -4_800),
                    (-1_000, -4_800),
                    (-1_000, -3_200),
                    (-1_000, -1_600),
                    (-7_800, -3_200),
                    (-7_800, -4_800),
                ];
                return SLOTS[(slot_idx as usize) % SLOTS.len()];
            }
            TownVenue::SixDoorsPost => {
                // Inside `六扇门巡亭` (`B01: [10_500..19_500, -10_500..-2_500]`, door `(15_000, -2_500)`).
                const SLOTS: [(i32, i32); 8] = [
                    (15_000, -4_500),
                    (13_400, -4_500),
                    (16_600, -4_500),
                    (15_000, -6_200),
                    (13_400, -6_200),
                    (16_600, -6_200),
                    (12_200, -4_500),
                    (17_800, -4_500),
                ];
                return SLOTS[(slot_idx as usize) % SLOTS.len()];
            }
            TownVenue::ApothecaryHall => {
                // Inside `回春堂药坊` (`B02: [24_200..32_800, -11_200..-2_400]`, door `(28_500, -2_400)`),
                // clear of HerbDryingRack at `(31_400, -5_100)`.
                const SLOTS: [(i32, i32); 8] = [
                    (28_000, -4_600),
                    (26_400, -4_600),
                    (29_600, -4_600),
                    (28_000, -6_400),
                    (26_400, -6_400),
                    (29_600, -6_400),
                    (28_500, -3_600),
                    (26_400, -8_000),
                ];
                return SLOTS[(slot_idx as usize) % SLOTS.len()];
            }
            TownVenue::IronSmithy => {
                // Inside `玄铁打铁铺` (`B03` overlap `[35_200..42_000, -10_800..-2_400]`).
                const SLOTS: [(i32, i32); 8] = [
                    (39_100, -5_600),
                    (37_500, -5_600),
                    (40_600, -5_600),
                    (39_100, -7_200),
                    (37_500, -7_200),
                    (40_600, -7_200),
                    (39_100, -4_000),
                    (37_500, -4_000),
                ];
                return SLOTS[(slot_idx as usize) % SLOTS.len()];
            }
            TownVenue::QixiaAcademy => {
                // Inside `栖霞书院` (`B27` overlap `[11_000..28_000, 54_200..65_200]`, door `(19_500, 54_200)`).
                const SLOTS: [(i32, i32); 12] = [
                    (19_500, 58_600),
                    (17_500, 58_600),
                    (21_500, 58_600),
                    (19_500, 56_800),
                    (17_500, 56_800),
                    (21_500, 56_800),
                    (19_500, 60_600),
                    (17_500, 60_600),
                    (21_500, 60_600),
                    (15_200, 58_600),
                    (23_800, 58_600),
                    (19_500, 62_400),
                ];
                return SLOTS[(slot_idx as usize) % SLOTS.len()];
            }
            TownVenue::HomeWestQuarter => {
                // Curated parlor slots inside `安居坊民居丙` (`B47: [31_000..43_000, -36_500..-25_000]`).
                const SLOTS: [(i32, i32); 12] = [
                    (34_200, -28_000),
                    (32_800, -28_000),
                    (35_800, -28_000),
                    (34_200, -26_800),
                    (32_800, -26_800),
                    (35_800, -26_800),
                    (34_200, -31_200),
                    (32_800, -31_200),
                    (35_800, -31_200),
                    (34_200, -33_000),
                    (32_800, -33_000),
                    (35_800, -33_000),
                ];
                return SLOTS[(slot_idx as usize) % SLOTS.len()];
            }
            TownVenue::HomeEastAlley => {
                // Curated parlor slots inside `安居坊民居丁` (`B48: [47_400..60_400, -36_500..-25_000]`).
                const SLOTS: [(i32, i32); 12] = [
                    (50_800, -28_000),
                    (49_400, -28_000),
                    (52_400, -28_000),
                    (50_800, -26_800),
                    (49_400, -26_800),
                    (52_400, -26_800),
                    (50_800, -31_200),
                    (49_400, -31_200),
                    (52_400, -31_200),
                    (50_800, -33_000),
                    (49_400, -33_000),
                    (52_400, -33_000),
                ];
                return SLOTS[(slot_idx as usize) % SLOTS.len()];
            }
            TownVenue::HousingWest => {
                // Curated dining/parlor slots inside 安居坊民居甲 (`B39`), strictly clear of the
                // central table/benches at `(-11_200, -29_600 ± 1_100)` (`#1211` `0mm` displacement!).
                const SLOTS: [(i32, i32); 12] = [
                    (-11_200, -27_600),
                    (-12_800, -27_600),
                    (-9_600, -27_600),
                    (-11_200, -26_800),
                    (-12_800, -26_800),
                    (-9_600, -26_800),
                    (-11_200, -31_200),
                    (-12_800, -31_200),
                    (-9_600, -31_200),
                    (-12_400, -32_400),
                    (-9_800, -32_400),
                    (-5_450, -27_000),
                ];
                return SLOTS[(slot_idx as usize) % SLOTS.len()];
            }
            TownVenue::HousingEast => {
                // Curated dining/parlor slots inside 安居坊民居乙 (`B40`), strictly clear of the
                // central table/benches at `(16_000, -29_600 ± 1_100)` (`#1211` `0mm` displacement!).
                const SLOTS: [(i32, i32); 12] = [
                    (16_000, -27_600),
                    (14_400, -27_600),
                    (17_600, -27_600),
                    (16_000, -26_800),
                    (14_400, -26_800),
                    (17_600, -26_800),
                    (16_000, -31_200),
                    (14_400, -31_200),
                    (17_600, -31_200),
                    (14_600, -32_400),
                    (17_400, -32_400),
                    (22_550, -27_000),
                ];
                return SLOTS[(slot_idx as usize) % SLOTS.len()];
            }
            TownVenue::LatrineNorth => {
                const SLOTS: [(i32, i32); 6] = [
                    (-22_200, -30_100),
                    (-20_600, -30_100),
                    (-18_400, -30_100),
                    (-21_400, -26_800),
                    (-19_200, -26_800),
                    (-20_600, -23_400),
                ];
                return SLOTS[(slot_idx as usize) % SLOTS.len()];
            }
            TownVenue::LatrineSouth => {
                const SLOTS: [(i32, i32); 6] = [
                    (53_600, 37_200),
                    (54_300, 37_300),
                    (57_600, 37_200),
                    (54_400, 39_400),
                    (56_800, 39_400),
                    (56_100, 42_200),
                ];
                return SLOTS[(slot_idx as usize) % SLOTS.len()];
            }
            TownVenue::PublicBathhouse => {
                const SLOTS: [(i32, i32); 8] = [
                    (-23_400, 36_400),
                    (-23_400, 39_400),
                    (-22_000, 38_100),
                    (-18_600, 36_400),
                    (-17_600, 39_400),
                    (-16_200, 37_800),
                    (-19_200, 40_000),
                    (-17_800, 43_000),
                ];
                return SLOTS[(slot_idx as usize) % SLOTS.len()];
            }
            TownVenue::WatermillGranary => {
                const SLOTS: [(i32, i32); 8] = [
                    (-26_600, 25_400),
                    (-26_600, 29_200),
                    (-25_200, 27_300),
                    (-21_200, 25_800),
                    (-21_200, 28_800),
                    (-23_200, 27_300),
                    (-26_200, 21_400),
                    (-26_200, 33_200),
                ];
                return SLOTS[(slot_idx as usize) % SLOTS.len()];
            }
            TownVenue::TextileWorkshop => {
                const SLOTS: [(i32, i32); 8] = [
                    (50_400, -9_200),
                    (50_400, -6_000),
                    (50_700, -4_200),
                    (55_400, -7_800),
                    (54_600, -6_800),
                    (55_600, -3_800),
                    (51_800, -7_800),
                    (50_700, -800),
                ];
                return SLOTS[(slot_idx as usize) % SLOTS.len()];
            }
            TownVenue::WaziTheater => {
                const SLOTS: [(i32, i32); 12] = [
                    (41_600, 35_600),
                    (39_600, 36_200),
                    (41_600, 36_200),
                    (43_600, 36_200),
                    (39_600, 39_000),
                    (41_600, 39_000),
                    (43_600, 39_000),
                    (46_800, 34_400),
                    (46_800, 37_800),
                    (48_400, 35_800),
                    (40_400, 35_000),
                    (42_800, 35_000),
                ];
                return SLOTS[(slot_idx as usize) % SLOTS.len()];
            }
            TownVenue::WinehouseInn2F => {
                const SLOTS: [(i32, i32); 6] = [
                    (1_400, -8_200),
                    (4_100, -8_200),
                    (2_600, -5_600),
                    (1_000, -4_800),
                    (4_200, -3_000),
                    (-4_600, -3_800),
                ];
                return SLOTS[(slot_idx as usize) % SLOTS.len()];
            }
            TownVenue::HousingSwNorth => {
                // Curated parlor/kitchen/wash slots inside `南岸合院民居` (`B49: [-50.5..-38.0, 24.4..35.4]`).
                const SLOTS: [(i32, i32); 8] = [
                    (-47_100, 32_800),
                    (-48_400, 32_800),
                    (-45_600, 32_800),
                    (-47_100, 31_200),
                    (-48_400, 31_200),
                    (-45_600, 31_200),
                    (-40_850, 26_600),
                    (-39_800, 29_300),
                ];
                return SLOTS[(slot_idx as usize) % SLOTS.len()];
            }
            TownVenue::HousingSwSouth => {
                // Curated parlor/kitchen/wash slots inside `南岸麦田居` (`B51: [-50.5..-38.0, 38.4..47.9]`).
                const SLOTS: [(i32, i32); 8] = [
                    (-47_100, 40_600),
                    (-48_400, 40_600),
                    (-45_600, 40_600),
                    (-47_100, 42_200),
                    (-48_400, 42_200),
                    (-45_600, 42_200),
                    (-40_850, 40_400),
                    (-39_800, 43_000),
                ];
                return SLOTS[(slot_idx as usize) % SLOTS.len()];
            }
            TownVenue::HousingSeTheater => {
                // Curated parlor/kitchen/wash slots inside `戏坊南居` (`B50: [38.6..51.6, 47.8..58.2]`).
                const SLOTS: [(i32, i32); 8] = [
                    (42_000, 50_200),
                    (40_400, 50_200),
                    (43_600, 50_200),
                    (42_000, 51_800),
                    (40_400, 51_800),
                    (43_600, 51_800),
                    (48_750, 49_800),
                    (49_600, 52_700),
                ];
                return SLOTS[(slot_idx as usize) % SLOTS.len()];
            }
            TownVenue::CanalWharf => {
                // Verified unobstructed canal-side Long Street wharf apron (`z = 9_162`, clear of
                // Pier 0 curb & south awnings, facing Pier 0 `x: 3_600..9_800`!).
                const SLOTS: [(i32, i32); 6] = [
                    (6_700, 9_162),
                    (5_830, 9_162),
                    (7_431, 9_162),
                    (8_660, 9_162),
                    (4_650, 9_162),
                    (6_700, 7_600),
                ];
                return SLOTS[(slot_idx as usize) % SLOTS.len()];
            }
            TownVenue::SouthFisheryPier => {
                // Verified unobstructed South Canal Quay apron (`z >= 21_200`, strictly south of canal!).
                const SLOTS: [(i32, i32); 6] = [
                    (50_000, 21_400),
                    (48_600, 21_400),
                    (51_400, 21_400),
                    (50_000, 22_400),
                    (48_600, 22_400),
                    (51_400, 22_400),
                ];
                return SLOTS[(slot_idx as usize) % SLOTS.len()];
            }
            TownVenue::WestGrainField => {
                // Open south-west terraced grain field apron clear of farmhouses & canal (`#1211`).
                const SLOTS: [(i32, i32); 6] = [
                    (-25_600, 51_600),
                    (-27_000, 51_600),
                    (-24_200, 51_600),
                    (-25_600, 50_200),
                    (-27_000, 50_200),
                    (-24_200, 53_000),
                ];
                return SLOTS[(slot_idx as usize) % SLOTS.len()];
            }
            _ => {}
        }
        let (vx, vz) = venue.pos_mm();
        let idx = slot_idx % Self::SLOTS;
        // Two staggered concentric rings (6 inner @ 1.55m, 6 outer @ 2.95m, 30-deg phase offset)
        // Guarantee pairwise distance >= 1.45 m for all 12 distinct slots!
        let ring = idx / 6;
        let spoke = u32::from(idx % 6);
        let ang_u16 = ((spoke * 10_922 + u32::from(ring) * 5_461) & 0xFFFF) as u16;
        let rad_mm = if ring == 0 { 1_550 } else { 2_950 };
        let sx = vx + (cos_bps(ang_u16) * rad_mm) / 10_000;
        let mut sz = vz + (sin_bps(ang_u16) * rad_mm) / 10_000;
        // Keep North-bank slots strictly north of the canal embankment and South-bank slots south!
        if !venue.is_south_of_canal() {
            if sz > 10_400 {
                sz = 10_400 - (i32::from(idx % 4) * 420);
            }
        } else if sz < 21_000 {
            sz = 21_000 + (i32::from(idx % 4) * 420);
        }
        (sx, sz)
    }
}

/// Real-world carried 3D prop held visually by a live citizen or physical logistics carrier.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum CarriedPropKind {
    #[default]
    None = 0,
    LacquerFoodBox = 1,      // 朱漆食盒 (takeout delivery runner!)
    MarketBasket = 2,        // 竹编菜篮
    TeaTray = 3,             // 建盏茶盘
    WineFlagon = 4,          // 泥封酒坛
    HerbSatchel = 5,         // 采药竹篓
    WaterBucketYoke = 6,     // 水桶扁担 (fetching water & circular nightsoil sanitation!)
    GrainFlourSack = 7,      // 粮袋面囊 (grain/flour/ore/charcoal carrier!)
    ClothBoltRoll = 8,       // 宋锦布卷 (silk/cloth/winter cloak!)
    WatchmanLanternGong = 9, // 更夫灯锣 (night watchman & patrol!)
    // --- Wave-9 (`VAR-3`) Expanded Cultural & Craft Carried Props (`10..=16`) ---
    PeddlerPoleRack = 10,       // 货郎担 (roaming peddler wares rack!)
    PipaGuqinCase = 11,         // 琵琶琴囊 (musician instrument case!)
    CalligraphyScrollTube = 12, // 书画卷筒 (calligraphy/painting scroll cylinder!)
    PorcelainVaseCrate = 13,    // 青瓷木匣 (celadon porcelain crate!)
    IncenseBrazierTray = 14,    // 香烛供盘 (shrine incense & candle tray!)
    LaundryTubBasket = 15,      // 浣衣木盆 (wellside wooden laundry tub!)
    ScholarFoldingFan = 16,     // 雅士折扇 (folding fan for chess/cooling/strolling!)
}

impl CarriedPropKind {
    /// Total enum cardinality including `None` (`0..=16` -> `17` variants, `16` physical props).
    pub const COUNT: usize = 17;

    pub const fn from_u8(v: u8) -> Self {
        match v {
            1 => Self::LacquerFoodBox,
            2 => Self::MarketBasket,
            3 => Self::TeaTray,
            4 => Self::WineFlagon,
            5 => Self::HerbSatchel,
            6 => Self::WaterBucketYoke,
            7 => Self::GrainFlourSack,
            8 => Self::ClothBoltRoll,
            9 => Self::WatchmanLanternGong,
            10 => Self::PeddlerPoleRack,
            11 => Self::PipaGuqinCase,
            12 => Self::CalligraphyScrollTube,
            13 => Self::PorcelainVaseCrate,
            14 => Self::IncenseBrazierTray,
            15 => Self::LaundryTubBasket,
            16 => Self::ScholarFoldingFan,
            _ => Self::None,
        }
    }

    pub const fn label_zh(self) -> &'static str {
        match self {
            Self::None => "空手",
            Self::LacquerFoodBox => "朱漆食盒",
            Self::MarketBasket => "竹编菜篮",
            Self::TeaTray => "建盏茶盘",
            Self::WineFlagon => "泥封酒坛",
            Self::HerbSatchel => "采药竹篓",
            Self::WaterBucketYoke => "水桶扁担",
            Self::GrainFlourSack => "粮袋面囊",
            Self::ClothBoltRoll => "宋锦布卷",
            Self::WatchmanLanternGong => "更锣提灯",
            Self::PeddlerPoleRack => "货郎担",
            Self::PipaGuqinCase => "琵琶琴囊",
            Self::CalligraphyScrollTube => "书画卷筒",
            Self::PorcelainVaseCrate => "青瓷木匣",
            Self::IncenseBrazierTray => "香烛供盘",
            Self::LaundryTubBasket => "浣衣木盆",
            Self::ScholarFoldingFan => "雅士折扇",
        }
    }

    pub const fn from_carrier_prop(p: CarrierPropKind) -> Self {
        match p {
            CarrierPropKind::GrainSack | CarrierPropKind::TimberCharcoal => Self::GrainFlourSack,
            CarrierPropKind::SilkBolt => Self::ClothBoltRoll,
            CarrierPropKind::WaterBucket | CarrierPropKind::NightsoilBucket => {
                Self::WaterBucketYoke
            }
            CarrierPropKind::FoodBox => Self::LacquerFoodBox,
            CarrierPropKind::HerbSatchel => Self::HerbSatchel,
            CarrierPropKind::BroomLantern => Self::WatchmanLanternGong,
            CarrierPropKind::TeaTray => Self::TeaTray,
        }
    }

    /// Wave-9 (`VAR-3`): Maps any of the 28 physical `SupplyCommodity` SKUs to its concrete carried prop
    /// so `LiveCarrierAgent`s hauling celadon, calligraphy paper, incense, or lutes carry matching visuals!
    pub const fn from_supply_commodity(c: SupplyCommodity) -> Self {
        match c {
            SupplyCommodity::RawGrain
            | SupplyCommodity::MilledFlour
            | SupplyCommodity::IronOre
            | SupplyCommodity::CharcoalFuel
            | SupplyCommodity::WroughtSteel
            | SupplyCommodity::ForgedBlades
            | SupplyCommodity::SpicesSalt => Self::GrainFlourSack,
            SupplyCommodity::CookedMeals | SupplyCommodity::FreshCarp => Self::LacquerFoodBox,
            SupplyCommodity::WildHerbs
            | SupplyCommodity::HealingElixirs
            | SupplyCommodity::MugwortHerbs
            | SupplyCommodity::Soapberry => Self::HerbSatchel,
            SupplyCommodity::RawSilk
            | SupplyCommodity::WovenCloth
            | SupplyCommodity::WinterCloaks
            | SupplyCommodity::SummerGauze
            | SupplyCommodity::WorkTunics => Self::ClothBoltRoll,
            SupplyCommodity::CleanWater | SupplyCommodity::NightsoilCompost => {
                Self::WaterBucketYoke
            }
            SupplyCommodity::TeaCakes => Self::TeaTray,
            SupplyCommodity::AgedWine => Self::WineFlagon,
            SupplyCommodity::LampOil => Self::MarketBasket,
            SupplyCommodity::TempleIncense => Self::IncenseBrazierTray,
            SupplyCommodity::CeladonWare => Self::PorcelainVaseCrate,
            SupplyCommodity::StationeryScrolls | SupplyCommodity::BambooPaper => {
                Self::CalligraphyScrollTube
            }
            SupplyCommodity::MusicalLutes => Self::PipaGuqinCase,
        }
    }
}

/// Semantic live behavior driving both animation clips (`Walk`, `Cook`, `Dine`, `Chashou`, `Carry`)
/// and real-world economy/need updates.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum LiveActivityGoal {
    SleepingIndoors = 0,
    DawnBreakfast = 1,
    Commuting = 2,
    WorkingCraft = 3,
    CookingWok = 4,
    WhiskingTea = 5,
    DeliveringTakeout = 6,
    MiddayDining = 7,
    TeaContestSocial = 8,
    MarketShopping = 9,
    NightMarketDining = 10,
    StreetPatrol = 11,
    GreetingNeighbor = 12,
    ClinicTreatment = 13,
    RainSheltering = 14,
    HouseholdSupper = 15,
    KinSickCare = 16,
    GranaryRelief = 17,
    MonasticSutra = 18,
    VegetarianRefectory = 19,
    DocksideStevedore = 20,
    ForeignMerchantTrade = 21,
    // --- Wave-7 (M115) Complete Living-World Goals (`22..=31`) ---
    ToiletryRelief = 22,
    BathingWashing = 23,
    FetchingWater = 24,
    NightsoilSanitation = 25,
    WatchingTheater = 26,
    PerformingStage = 27,
    ApparelPurchase = 28,
    TempleWorship = 29,
    InnLodging = 30,
    HaulingLogistics = 31,
    // --- Wave-9 (`VAR-2`) Song Cultural Hobbies, Peddling & Seasonal Routines (`32..=39`) ---
    PlayingGoChess = 32,
    CalligraphyPainting = 33,
    LaundryAtWell = 34,
    PlayingMusic = 35,
    PeddlingWares = 36,
    BrowsingNightMarket = 37,
    SummerCoolDrink = 38,
    WinterHearthWarm = 39,
}

impl LiveActivityGoal {
    pub const COUNT: usize = 40;

    pub const fn from_u8(v: u8) -> Self {
        match v {
            0 => Self::SleepingIndoors,
            1 => Self::DawnBreakfast,
            2 => Self::Commuting,
            3 => Self::WorkingCraft,
            4 => Self::CookingWok,
            5 => Self::WhiskingTea,
            6 => Self::DeliveringTakeout,
            7 => Self::MiddayDining,
            8 => Self::TeaContestSocial,
            9 => Self::MarketShopping,
            10 => Self::NightMarketDining,
            11 => Self::StreetPatrol,
            12 => Self::GreetingNeighbor,
            13 => Self::ClinicTreatment,
            14 => Self::RainSheltering,
            15 => Self::HouseholdSupper,
            16 => Self::KinSickCare,
            17 => Self::GranaryRelief,
            18 => Self::MonasticSutra,
            19 => Self::VegetarianRefectory,
            20 => Self::DocksideStevedore,
            21 => Self::ForeignMerchantTrade,
            22 => Self::ToiletryRelief,
            23 => Self::BathingWashing,
            24 => Self::FetchingWater,
            25 => Self::NightsoilSanitation,
            26 => Self::WatchingTheater,
            27 => Self::PerformingStage,
            28 => Self::ApparelPurchase,
            29 => Self::TempleWorship,
            30 => Self::InnLodging,
            31 => Self::HaulingLogistics,
            32 => Self::PlayingGoChess,
            33 => Self::CalligraphyPainting,
            34 => Self::LaundryAtWell,
            35 => Self::PlayingMusic,
            36 => Self::PeddlingWares,
            37 => Self::BrowsingNightMarket,
            38 => Self::SummerCoolDrink,
            39 => Self::WinterHearthWarm,
            _ => Self::Commuting,
        }
    }

    pub const fn label_zh(self) -> &'static str {
        match self {
            Self::SleepingIndoors => "归宅安寝",
            Self::DawnBreakfast => "晓市早膳",
            Self::Commuting => "赴坊营生",
            Self::WorkingCraft => "作坊精工",
            Self::CookingWok => "掌勺烹鲜",
            Self::WhiskingTea => "七汤点茶",
            Self::DeliveringTakeout => "送朱漆食盒",
            Self::MiddayDining => "酒楼午膳",
            Self::TeaContestSocial => "斗茶论艺",
            Self::MarketShopping => "市井采买",
            Self::NightMarketDining => "夜市尝鲜",
            Self::StreetPatrol => "更鼓巡街",
            Self::GreetingNeighbor => "叉手寒暄",
            Self::ClinicTreatment => "回春堂诊病",
            Self::RainSheltering => "避雨听檐",
            Self::HouseholdSupper => "阖家晚膳",
            Self::KinSickCare => "亲邻抓药照料",
            Self::GranaryRelief => "常平仓济困",
            Self::MonasticSutra => "晨钟早课禅修",
            Self::VegetarianRefectory => "斋堂素膳",
            Self::DocksideStevedore => "市舶码头装卸",
            Self::ForeignMerchantTrade => "蕃商互市交易",
            Self::ToiletryRelief => "净房如厕",
            Self::BathingWashing => "混堂沐浴",
            Self::FetchingWater => "井台汲水",
            Self::NightsoilSanitation => "夜香清运",
            Self::WatchingTheater => "勾栏听戏",
            Self::PerformingStage => "瓦舍演艺",
            Self::ApparelPurchase => "布庄购衣",
            Self::TempleWorship => "古刹焚香",
            Self::InnLodging => "客栈投宿",
            Self::HaulingLogistics => "脚夫运货",
            Self::PlayingGoChess => "手谈对弈",
            Self::CalligraphyPainting => "挥毫丹青",
            Self::LaundryAtWell => "井台浣衣",
            Self::PlayingMusic => "抚琴奏乐",
            Self::PeddlingWares => "摇鼓货郎",
            Self::BrowsingNightMarket => "夜市游逛",
            Self::SummerCoolDrink => "消暑冰饮",
            Self::WinterHearthWarm => "围炉温茗",
        }
    }
}

/// Real-world Northern Song ambient weather driving clothing warmth, sheltering & culinary cravings.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum AmbientWeather {
    ClearMild = 0,     // 晴朗和风
    SummerHeat = 1,    // 三伏暑热 (craves 冰雪冷元子 / 梅子雪泡汤!)
    LightRain = 2,     // 江南微雨 (shelters under winehouse / teahouse eaves!)
    CrispColdWind = 3, // 秋霜寒风 (craves 羊肉汤饼 / 拨霞供 / 眉寿黄酒!)
}

impl AmbientWeather {
    pub const fn label_zh(self) -> &'static str {
        match self {
            Self::ClearMild => "晴朗和风",
            Self::SummerHeat => "三伏暑热",
            Self::LightRain => "江南微雨",
            Self::CrispColdWind => "秋霜寒风",
        }
    }
}

/// Real household unit pooling family savings, indoor dwelling binding & weekly rent (`L2`).
#[derive(Clone, Debug)]
pub struct SongHousehold {
    pub id: u8,
    pub name_zh: &'static str,
    pub home_venue: TownVenue,
    pub home_building_id: Option<u8>,
    pub shared_savings_wen: u32,
    pub rent_paid_count: u16,
}

pub const HOUSEHOLD_NAMES: [&str; SONG_HOUSEHOLD_COUNT] = [
    "郑氏厨家",
    "陆氏茶室",
    "苏氏糖坊",
    "武氏食铺",
    "赵氏农户",
    "苏氏书香",
    "欧冶匠户",
    "林氏绣坊",
    "周氏客栈",
    "陈氏船户",
];

const TOWN_GOSSIP_POOL: [&str; 6] = [
    "闻明州市舶海舶抵岸，番舶胡椒降价一成",
    "樊楼郑大勺今日蟹酿橙获评绝味，食客盈门",
    "建盏茶坊巳时斗茶会，陆博士七汤乳花咬盏",
    "河西茶马商队带回西夏寒铁与和田羊脂玉料",
    "州桥夜市冰窖开仓，铜箍冰鉴冰雪冷元子热卖",
    "江南漕船已过清河闸，太湖新粳与阳澄河蟹满仓",
];

/// One live 3D Northern Song inhabitant bound 1-to-1 to a real Tier-0 agent index.
#[derive(Clone, Debug)]
pub struct LivingResident {
    pub resident_id: u8,
    pub agent_idx: usize,
    pub name_zh: &'static str,
    pub role_zh: &'static str,
    pub home_venue: TownVenue,
    pub work_venue: TownVenue,
    pub is_nocturnal: bool,
    pub is_culinary_guild: bool,
    pub is_takeout_runner: bool,
    pub favorite_dish_id: u8,
    /// 11-Axis Real-World Homeostatic Physiology & Psychology (`0..=10_000` bps, Wave-7 `L1`).
    pub hunger_bps: u16, // higher = hungrier
    pub thirst_bps: u16,       // higher = thirstier
    pub fatigue_bps: u16,      // higher = more tired (sleep debt)
    pub social_bps: u16,       // higher = stronger belonging
    pub health_bps: u16,       // lower < 7_400 triggers real `回春堂` clinic visit!
    pub warmth_bps: u16,       // 5_000 = ideal comfort; weather shifts cold/hot
    pub hygiene_bps: u16, // restored ONLY by BathingWashing / well wash / handwash (no magic sleep recovery!)
    pub stress_bps: u16,  // eased by tea, dining, theater, worship & sleep
    pub bladder_bps: u16, // higher = urgent toiletry relief at privacy-screened latrine!
    pub leisure_bps: u16, // higher = boredom urge steering theater/tea/worship/night market
    pub apparel_wear_bps: u16, // higher = clean/intact attire; decays in work/rain/cold, restored by ApparelPurchase
    pub has_winter_cloak: bool,
    pub has_summer_gauze: bool,
    /// Household kinship link (`0..10`), real W1 dwelling binding, artisan skill mastery & diary.
    pub household_id: u8,
    pub home_building_id: Option<u8>,
    pub craft_skill_bps: u16,
    pub clinic_visits: u16,
    pub rumors_heard: u16,
    pub copper_wen: u32,
    pub goal: LiveActivityGoal,
    pub carried_prop: CarriedPropKind,
    pub target_venue: TownVenue,
    /// Multi-hop road-graph waypoints (max 4 hops: origin -> bridge_N -> bridge_S -> target).
    pub waypoints: [(i32, i32); 4],
    pub wp_len: u8,
    pub wp_idx: u8,
    /// Wave-7 (`L8`) 16-waypoint 3D door-to-door path buffer compiled via `SettlementNavGraph`.
    pub nav_path: NpcPath3d,
    pub dwell_ticks: u16,
    pub meals_bought: u16,
    pub deliveries_done: u16,
    pub chats_done: u16,
    pub household_suppers: u16,
    pub kin_cares_done: u16,
    pub relief_received: u16,
    pub toiletry_visits: u16,
    pub baths_taken: u16,
    pub theater_visits: u16,
    pub cloaks_bought: u16,
    pub worship_visits: u16,
    pub inn_nights: u16,
    pub needs_handwash: bool,
    pub reserved_latrine_stall: Option<u8>,
    /// Live 13-thinker desiring-engine choice steering discretionary leisure/apparel/worship (`L6`).
    pub desiring_chosen: SongAssemblageKind,
    pub last_dish_served: Option<u8>,
    pub status_zh: &'static str,
    pub latest_diary_zh: String,
    /// N3: Sustained paired face-to-face `叉手礼` conversation partner & countdown window (`90..=180` ticks).
    pub converse_partner: Option<u8>,
    pub converse_ticks: u16,
    /// Wave-7 (`L8`): Deterministic stuck-detour recovery state for `using_nav3d` (outside `on_market`).
    nav_last_pos_mm: (i32, i32),
    nav_stuck_ticks: u8,
    nav_detour_ticks: u8,
    nav_detour_sign: i8,
    /// Wave-10 (`M118`): Latched 5-ray whisker steering yaw & remaining hold ticks (`0` heap!).
    nav_whisker_yaw_u16: u16,
    nav_whisker_ticks: u8,
    /// Wave-8 (`ODY-S2`): Multi-day stuck-commute watchdog tracking monotonic waypoint progress.
    commute_best_dist_mm: i32,
    commute_stuck_ticks: u16,
}

impl LivingResident {
    /// Extracts the resident's 11-axis homeostatic state into the unified [`CharacterNeeds`] POD (`PARITY-2`).
    #[inline]
    pub fn to_character_needs(&self) -> CharacterNeeds {
        CharacterNeeds {
            hunger_bps: self.hunger_bps,
            thirst_bps: self.thirst_bps,
            fatigue_bps: self.fatigue_bps,
            bladder_bps: self.bladder_bps,
            leisure_bps: self.leisure_bps,
            stress_bps: self.stress_bps,
            hygiene_bps: self.hygiene_bps,
            health_bps: self.health_bps,
            warmth_bps: self.warmth_bps,
            apparel_wear_bps: self.apparel_wear_bps,
            social_bps: self.social_bps,
            has_winter_cloak: self.has_winter_cloak,
            has_summer_gauze: self.has_summer_gauze,
            needs_handwash: self.needs_handwash,
        }
    }

    /// Writes unified [`CharacterNeeds`] back into this resident (`PARITY-2`).
    #[inline]
    pub fn apply_character_needs(&mut self, n: &CharacterNeeds) {
        self.hunger_bps = n.hunger_bps;
        self.thirst_bps = n.thirst_bps;
        self.fatigue_bps = n.fatigue_bps;
        self.bladder_bps = n.bladder_bps;
        self.leisure_bps = n.leisure_bps;
        self.stress_bps = n.stress_bps;
        self.hygiene_bps = n.hygiene_bps;
        self.health_bps = n.health_bps;
        self.warmth_bps = n.warmth_bps;
        self.apparel_wear_bps = n.apparel_wear_bps;
        self.social_bps = n.social_bps;
        self.has_winter_cloak = n.has_winter_cloak;
        self.has_summer_gauze = n.has_summer_gauze;
        self.needs_handwash = n.needs_handwash;
    }
}

/// M68 / Wave-7 (`L7`) Multi-Region Culturally Authentic Living Resident (`132` outer citizens)
/// with compact homeostatic needs routing cleanly to W7-1's `MacroCivicAnnex`es + M102 halls.
#[derive(Clone, Debug)]
pub struct RegionalCitizenLive {
    pub id: u8,
    pub region: WorldRegionId,
    pub name_zh: &'static str,
    pub role_zh: &'static str,
    pub x_mm: i32,
    pub z_mm: i32,
    pub y_mm: i32,
    /// Wave-8 (`PARITY-1`): Unified indoor flag synced via `step_character_body`.
    pub is_indoors: bool,
    pub yaw_u16: u16,
    pub venue_idx: u8,
    pub goal: LiveActivityGoal,
    pub dwell_ticks: u16,
    /// Displacement-integrated monotonic stride phase & instantaneous ground speed (`mm/s`).
    pub gait_phase_u16: u16,
    pub speed_mm_s: i32,
    /// Wave-7 (`L7`) compact homeostatic needs (`0..=10_000` bps), purse & annex routing.
    pub hunger_bps: u16,
    pub fatigue_bps: u16,
    pub bladder_bps: u16,
    pub hygiene_bps: u16,
    pub leisure_bps: u16,
    pub copper_wen: u32,
    /// Wave-9 (`VAR-2`): Seasonal attire flags for outer macro-city citizens (summer gauze / winter cloak).
    pub has_summer_gauze: bool,
    pub has_winter_cloak: bool,
    pub carried_prop: CarriedPropKind,
    /// Active W7-1 `MacroAnnexKind` (`Some(0)` SanitationWell, `Some(1)` SupplyDepot, `Some(2)` LeisureStage).
    pub active_annex_kind: Option<u8>,
    pub annex_target_xz: Option<(i32, i32)>,
    /// Next corner on the directed lake route. None means actually at the venue.
    lake_corner: Option<u8>,
    lake_wait: u32,
    /// Wave-8 (`ODY-S3`): Consecutive ticks blocked against outer-city water/walls/annex props.
    outer_blocked_ticks: u16,
}

impl RegionalCitizenLive {
    /// Projects this outer citizen's compact homeostatic needs into the unified [`CharacterNeeds`] POD (`PARITY-2`).
    #[inline]
    pub fn to_character_needs(&self) -> CharacterNeeds {
        CharacterNeeds {
            hunger_bps: self.hunger_bps,
            thirst_bps: self.hunger_bps,
            fatigue_bps: self.fatigue_bps,
            bladder_bps: self.bladder_bps,
            leisure_bps: self.leisure_bps,
            stress_bps: 1_800,
            hygiene_bps: self.hygiene_bps,
            health_bps: 9_600,
            warmth_bps: 5_200,
            apparel_wear_bps: 8_800,
            social_bps: 7_200,
            has_winter_cloak: self.has_winter_cloak,
            has_summer_gauze: self.has_summer_gauze,
            needs_handwash: false,
        }
    }

    /// Writes unified [`CharacterNeeds`] back into this outer citizen (`PARITY-2`).
    #[inline]
    pub fn apply_character_needs(&mut self, n: &CharacterNeeds) {
        self.hunger_bps = n.hunger_bps;
        self.fatigue_bps = n.fatigue_bps;
        self.bladder_bps = n.bladder_bps;
        self.hygiene_bps = n.hygiene_bps;
        self.leisure_bps = n.leisure_bps;
        self.has_winter_cloak = n.has_winter_cloak;
        self.has_summer_gauze = n.has_summer_gauze;
    }
}

/// Deterministic real-world living-world manager coordinating all 32 live named 3D citizens,
/// 24 regional citizens across Bianjing/Suzhou/Quanzhou/Shaolin, 8 kinship households,
/// weather-reactive routines, clinic triage, Song `商税` fiscal loop, `常平仓/居养院` welfare,
/// Dunbar pairwise reciprocity graph, and skill mastery.
#[derive(Clone, Debug)]
pub struct LivingWorldRoutineState {
    pub residents: Vec<LivingResident>,
    /// M68 Culturally differentiated live citizen cohorts inhabiting Bianjing, Suzhou, Quanzhou & Shaolin!
    pub regional_citizens: Vec<RegionalCitizenLive>,
    /// M46 O(1) reverse-lookup LUT (`agent_idx -> resident index`, `u8::MAX` = unbound),
    /// replacing the O(32) linear scan inside `SimWorld::step`'s Tier-0 hot loop.
    agent_to_resident: Vec<u8>,
    pub households: Vec<SongHousehold>,
    pub weather: AmbientWeather,
    /// Optional deterministic weather override used by weather-coupled gameplay & M67 critic probes.
    pub weather_override: Option<AmbientWeather>,
    pub yamen_tax_treasury_wen: u32,
    pub total_meals_bought_live: u64,
    pub total_takeouts_delivered_live: u64,
    pub total_chashou_greetings_live: u64,
    pub total_clinic_treatments_live: u64,
    pub total_household_suppers_live: u64,
    pub total_kin_sick_cares_live: u64,
    pub total_granary_relief_events: u64,
    pub total_granary_relief_wen: u64,
    pub cold_weather_iced_dish_violations: u32,
    pub total_rumors_spread: u64,
    pub total_copper_spent_on_food: u64,
    /// Wave-7 (`L1`–`L6`) live sanitation, bathhouse, theater, apparel, worship, inn & rent counters.
    pub total_toiletry_visits_live: u64,
    pub total_street_relief_violations: u32,
    pub total_baths_taken_live: u64,
    pub total_theater_visits_live: u64,
    pub total_cloaks_bought_live: u64,
    pub total_worship_visits_live: u64,
    pub total_inn_nights_live: u64,
    pub total_rent_payments_live: u64,
    pub last_rent_day_settled: u16,
    /// M67 directed social interaction counts `[a * 32 + b]` for empirical Dunbar & reciprocity audits.
    pub social_adj: [u8; LIVING_RESIDENT_COUNT * LIVING_RESIDENT_COUNT],
    pub latest_gossip_zh: &'static str,
    pub last_planned_shichen: u8,
    pub active_takeout_leg: u8,
    /// Wave-10 (`M118`): Deterministic pathfinding & object-avoidance telemetry counters (`[F12]` & tests).
    pub nav_whisker_steers: u64,
    pub nav_rvo_yields: u64,
    pub nav_congestion_replans: u64,
    pub nav_los_shortcuts: u64,
}

impl Default for LivingWorldRoutineState {
    fn default() -> Self {
        Self::new_unbound()
    }
}

struct ResidentBlueprint {
    name_zh: &'static str,
    role_zh: &'static str,
    home: TownVenue,
    work: TownVenue,
    nocturnal: bool,
    culinary: bool,
    takeout: bool,
    fav_dish: u8,
    start_copper: u32,
}

const RESIDENT_BLUEPRINTS: [ResidentBlueprint; LIVING_RESIDENT_COUNT] = [
    // --- Culinary & Gastronomy Guild (8 flagship visible professionals!) ---
    // Wave-20 (`#1217` + `#1222`): Neighborhood/workplace-proximate distribution across all 8
    // residences (`<= 1.0` res/bed, `4..=6` residents/house, 15 south-bank workers housed south!):
    // B00 2F (4/4), B39 (5/5), B40 (5/5), B47 (5/6), B48 (5/6), B49 (5/6), B51 (4/5), B50 (6/6).
    ResidentBlueprint {
        name_zh: "郑大勺",
        role_zh: "樊楼厨头",
        home: TownVenue::WinehouseInn2F,
        work: TownVenue::QingheWinehouse,
        nocturnal: false,
        culinary: true,
        takeout: false,
        fav_dish: 0,
        start_copper: 820,
    },
    ResidentBlueprint {
        name_zh: "陆清泉",
        role_zh: "建盏茶博士",
        home: TownVenue::HousingEast,
        work: TownVenue::JianzhanTeaHouse,
        nocturnal: false,
        culinary: true,
        takeout: false,
        fav_dish: 31,
        start_copper: 740,
    },
    ResidentBlueprint {
        name_zh: "苏玉娘",
        role_zh: "糖酪巧娘",
        home: TownVenue::HousingEast,
        work: TownVenue::ConfectionShop,
        nocturnal: false,
        culinary: true,
        takeout: false,
        fav_dish: 20,
        start_copper: 660,
    },
    ResidentBlueprint {
        name_zh: "武阿大",
        role_zh: "州桥炊饼郎",
        home: TownVenue::HousingWest,
        work: TownVenue::DawnBiscuitStall,
        nocturnal: false,
        culinary: true,
        takeout: false,
        fav_dish: 10,
        start_copper: 520,
    },
    ResidentBlueprint {
        name_zh: "杜康传",
        role_zh: "北山酿酒师",
        home: TownVenue::HousingWest,
        work: TownVenue::BeishanBrewery,
        nocturnal: false,
        culinary: true,
        takeout: false,
        fav_dish: 26,
        start_copper: 780,
    },
    ResidentBlueprint {
        name_zh: "小顺子",
        role_zh: "食盒外卖跑堂",
        home: TownVenue::WinehouseInn2F,
        work: TownVenue::QingheWinehouse,
        nocturnal: false,
        culinary: true,
        takeout: true,
        fav_dish: 14,
        start_copper: 340,
    },
    ResidentBlueprint {
        name_zh: "阿卜杜",
        role_zh: "西域香料客",
        home: TownVenue::HousingSwSouth,
        work: TownVenue::ZhouqiaoNightMarket,
        nocturnal: false,
        culinary: true,
        takeout: false,
        fav_dish: 3,
        start_copper: 910,
    },
    ResidentBlueprint {
        name_zh: "寒伯",
        role_zh: "青州冰窖管事",
        home: TownVenue::HousingSwNorth,
        work: TownVenue::ZhouqiaoNightMarket,
        nocturnal: false,
        culinary: true,
        takeout: false,
        fav_dish: 33,
        start_copper: 580,
    },
    // --- Full Northern Song Townspeople & Supply Chain Cast (24 citizens) ---
    ResidentBlueprint {
        name_zh: "赵老实",
        role_zh: "西郊农夫",
        home: TownVenue::HousingSwSouth,
        work: TownVenue::WestGrainField,
        nocturnal: false,
        culinary: false,
        takeout: false,
        fav_dish: 10,
        start_copper: 460,
    },
    ResidentBlueprint {
        name_zh: "周老六",
        role_zh: "汴河蟹翁",
        home: TownVenue::HousingSwSouth,
        work: TownVenue::SouthFisheryPier,
        nocturnal: false,
        culinary: false,
        takeout: false,
        fav_dish: 4,
        start_copper: 490,
    },
    ResidentBlueprint {
        name_zh: "苏怀远",
        role_zh: "栖霞山长",
        home: TownVenue::HousingSeTheater,
        work: TownVenue::QixiaAcademy,
        nocturnal: false,
        culinary: false,
        takeout: false,
        fav_dish: 31,
        start_copper: 1_120,
    },
    ResidentBlueprint {
        name_zh: "林婉",
        role_zh: "江南才女",
        home: TownVenue::HousingEast,
        work: TownVenue::JianzhanTeaHouse,
        nocturnal: false,
        culinary: false,
        takeout: false,
        fav_dish: 20,
        start_copper: 880,
    },
    ResidentBlueprint {
        name_zh: "张掌柜",
        role_zh: "茶果铺掌柜",
        home: TownVenue::ConfectionAlley,
        work: TownVenue::ConfectionShop,
        nocturnal: false,
        culinary: false,
        takeout: false,
        fav_dish: 1,
        start_copper: 1_050,
    },
    ResidentBlueprint {
        name_zh: "展捕头",
        role_zh: "六扇门捕头",
        home: TownVenue::HousingEast,
        work: TownVenue::SixDoorsPost,
        nocturnal: false,
        culinary: false,
        takeout: false,
        fav_dish: 8,
        start_copper: 680,
    },
    ResidentBlueprint {
        name_zh: "更夫陈三",
        role_zh: "打更夜巡",
        home: TownVenue::HousingWest,
        work: TownVenue::HongqiaoBridgeN,
        nocturnal: true,
        culinary: false,
        takeout: false,
        fav_dish: 14,
        start_copper: 410,
    },
    ResidentBlueprint {
        name_zh: "欧冶诚",
        role_zh: "玄铁匠师",
        home: TownVenue::HomeEastAlley,
        work: TownVenue::IronSmithy,
        nocturnal: false,
        culinary: false,
        takeout: false,
        fav_dish: 3,
        start_copper: 790,
    },
    ResidentBlueprint {
        name_zh: "李药师",
        role_zh: "回春堂药师",
        home: TownVenue::HomeWestQuarter,
        work: TownVenue::ApothecaryHall,
        nocturnal: false,
        culinary: false,
        takeout: false,
        fav_dish: 32,
        start_copper: 760,
    },
    ResidentBlueprint {
        name_zh: "孙大夫",
        role_zh: "坐堂郎中",
        home: TownVenue::HomeWestQuarter,
        work: TownVenue::ApothecaryHall,
        nocturnal: false,
        culinary: false,
        takeout: false,
        fav_dish: 12,
        start_copper: 840,
    },
    ResidentBlueprint {
        name_zh: "沈书生",
        role_zh: "太学举子",
        home: TownVenue::HousingSeTheater,
        work: TownVenue::QixiaAcademy,
        nocturnal: false,
        culinary: false,
        takeout: false,
        fav_dish: 19,
        start_copper: 520,
    },
    ResidentBlueprint {
        name_zh: "柳说书",
        role_zh: "瓦舍说书人",
        home: TownVenue::HousingSeTheater,
        work: TownVenue::WaziTheater,
        nocturnal: false,
        culinary: false,
        takeout: false,
        fav_dish: 28,
        start_copper: 610,
    },
    ResidentBlueprint {
        name_zh: "吴船头",
        role_zh: "漕运水磨主",
        home: TownVenue::HousingSwNorth,
        work: TownVenue::WatermillGranary,
        nocturnal: false,
        culinary: false,
        takeout: false,
        fav_dish: 2,
        start_copper: 690,
    },
    ResidentBlueprint {
        name_zh: "宋织娘",
        role_zh: "宋锦绣娘",
        home: TownVenue::HomeEastAlley,
        work: TownVenue::TextileWorkshop,
        nocturnal: false,
        culinary: false,
        takeout: false,
        fav_dish: 21,
        start_copper: 560,
    },
    ResidentBlueprint {
        name_zh: "钱大娘",
        role_zh: "市井主妇",
        home: TownVenue::HousingWest,
        work: TownVenue::DawnBiscuitStall,
        nocturnal: false,
        culinary: false,
        takeout: false,
        fav_dish: 11,
        start_copper: 480,
    },
    ResidentBlueprint {
        name_zh: "郑小二",
        role_zh: "酒楼跑堂",
        home: TownVenue::WinehouseInn2F,
        work: TownVenue::QingheWinehouse,
        nocturnal: false,
        culinary: true,
        takeout: true,
        fav_dish: 9,
        start_copper: 360,
    },
    ResidentBlueprint {
        name_zh: "王渔嫂",
        role_zh: "鱼市摊主",
        home: TownVenue::HousingSeTheater,
        work: TownVenue::SouthFisheryPier,
        nocturnal: false,
        culinary: false,
        takeout: false,
        fav_dish: 4,
        start_copper: 440,
    },
    ResidentBlueprint {
        name_zh: "顾茶客",
        role_zh: "江南茶客",
        home: TownVenue::HousingEast,
        work: TownVenue::JianzhanTeaHouse,
        nocturnal: false,
        culinary: false,
        takeout: false,
        fav_dish: 31,
        start_copper: 720,
    },
    ResidentBlueprint {
        name_zh: "冯老翁",
        role_zh: "康健耆老",
        home: TownVenue::HomeWestQuarter,
        work: TownVenue::JianzhanTeaHouse,
        nocturnal: false,
        culinary: false,
        takeout: false,
        fav_dish: 34,
        start_copper: 640,
    },
    ResidentBlueprint {
        name_zh: "程采药",
        role_zh: "西山采药客",
        home: TownVenue::HomeWestQuarter,
        work: TownVenue::ApothecaryHall,
        nocturnal: false,
        culinary: false,
        takeout: false,
        fav_dish: 25,
        start_copper: 470,
    },
    ResidentBlueprint {
        name_zh: "朱行商",
        role_zh: "汴梁粮商",
        home: TownVenue::HousingSwNorth,
        work: TownVenue::WatermillGranary,
        nocturnal: false,
        culinary: false,
        takeout: false,
        fav_dish: 5,
        start_copper: 980,
    },
    ResidentBlueprint {
        name_zh: "马铁徒",
        role_zh: "打铁学徒",
        home: TownVenue::HomeEastAlley,
        work: TownVenue::IronSmithy,
        nocturnal: false,
        culinary: false,
        takeout: false,
        fav_dish: 8,
        start_copper: 320,
    },
    ResidentBlueprint {
        name_zh: "许画师",
        role_zh: "画院丹青手",
        home: TownVenue::HousingSeTheater,
        work: TownVenue::QixiaAcademy,
        nocturnal: false,
        culinary: false,
        takeout: false,
        fav_dish: 6,
        start_copper: 710,
    },
    ResidentBlueprint {
        name_zh: "高食客",
        role_zh: "汴京老饕",
        home: TownVenue::HousingSwNorth,
        work: TownVenue::ZhouqiaoNightMarket,
        nocturnal: false,
        culinary: false,
        takeout: false,
        fav_dish: 15,
        start_copper: 890,
    },
    // --- Wave-9 (`VAR-1`) 8 New Qinghe Living Specialists (`32..40`) ---
    ResidentBlueprint {
        name_zh: "汤大伯",
        role_zh: "混堂司汤匠",
        home: TownVenue::HousingSwNorth,
        work: TownVenue::PublicBathhouse,
        nocturnal: false,
        culinary: false,
        takeout: false,
        fav_dish: 8,
        start_copper: 540,
    },
    ResidentBlueprint {
        name_zh: "石清道",
        role_zh: "净房清扫班头",
        home: TownVenue::HousingWest,
        work: TownVenue::LatrineNorth,
        nocturnal: false,
        culinary: false,
        takeout: false,
        fav_dish: 10,
        start_copper: 460,
    },
    ResidentBlueprint {
        name_zh: "觉明禅师",
        role_zh: "西竹古刹知客僧",
        home: TownVenue::HomeWestQuarter,
        work: TownVenue::ShrineTemple,
        nocturnal: false,
        culinary: false,
        takeout: false,
        fav_dish: 31,
        start_copper: 520,
    },
    ResidentBlueprint {
        name_zh: "白琵琶",
        role_zh: "瓦舍琵琶乐师",
        home: TownVenue::HousingSeTheater,
        work: TownVenue::WaziTheater,
        nocturnal: false,
        culinary: false,
        takeout: false,
        fav_dish: 20,
        start_copper: 630,
    },
    ResidentBlueprint {
        name_zh: "蓝染翁",
        role_zh: "锦绣蓝染匠",
        home: TownVenue::HomeEastAlley,
        work: TownVenue::TextileWorkshop,
        nocturnal: false,
        culinary: false,
        takeout: false,
        fav_dish: 12,
        start_copper: 680,
    },
    ResidentBlueprint {
        name_zh: "陈船老大",
        role_zh: "漕运码头船头",
        home: TownVenue::HomeEastAlley,
        work: TownVenue::CanalWharf,
        nocturnal: false,
        culinary: false,
        takeout: false,
        fav_dish: 4,
        start_copper: 740,
    },
    ResidentBlueprint {
        name_zh: "摇鼓孙郎",
        role_zh: "走街串巷货郎",
        home: TownVenue::HousingSwSouth,
        work: TownVenue::ZhouqiaoNightMarket,
        nocturnal: false,
        culinary: false,
        takeout: false,
        fav_dish: 14,
        start_copper: 580,
    },
    ResidentBlueprint {
        name_zh: "周掌柜娘",
        role_zh: "酒楼二楼客栈主",
        home: TownVenue::WinehouseInn2F,
        work: TownVenue::WinehouseInn2F,
        nocturnal: false,
        culinary: false,
        takeout: false,
        fav_dish: 1,
        start_copper: 860,
    },
];

/// Smooth shortest-arc integer yaw step (`u16` full circle = `65_536`) eliminating 1-frame 180° snaps!
#[inline]
pub fn turn_towards_u16(current: u16, target: u16, max_step: u16) -> u16 {
    if max_step >= 32_768 {
        return target;
    }
    let diff = target.wrapping_sub(current) as i16;
    let step = i32::from(max_step);
    let clamped = i32::from(diff).clamp(-step, step) as i16;
    current.wrapping_add(clamped as u16)
}

impl LivingWorldRoutineState {
    pub fn new_unbound() -> Self {
        Self {
            residents: Vec::new(),
            regional_citizens: build_initial_regional_citizens(),
            agent_to_resident: Vec::new(),
            households: HOUSEHOLD_NAMES
                .iter()
                .enumerate()
                .map(|(i, &name_zh)| SongHousehold {
                    id: i as u8,
                    name_zh,
                    home_venue: match i {
                        0 | 8 => TownVenue::WinehouseInn2F,
                        3 => TownVenue::HousingWest,
                        1 => TownVenue::HousingEast,
                        6 => TownVenue::HomeWestQuarter,
                        2 | 7 => TownVenue::HomeEastAlley,
                        9 => TownVenue::HousingSwNorth,
                        4 => TownVenue::HousingSwSouth,
                        _ => TownVenue::HousingSeTheater,
                    },
                    home_building_id: None,
                    shared_savings_wen: 600,
                    rent_paid_count: 0,
                })
                .collect(),
            weather: AmbientWeather::ClearMild,
            weather_override: None,
            yamen_tax_treasury_wen: 1_200,
            total_meals_bought_live: 0,
            total_takeouts_delivered_live: 0,
            total_chashou_greetings_live: 0,
            total_clinic_treatments_live: 0,
            total_household_suppers_live: 0,
            total_kin_sick_cares_live: 0,
            total_granary_relief_events: 0,
            total_granary_relief_wen: 0,
            cold_weather_iced_dish_violations: 0,
            total_rumors_spread: 0,
            total_copper_spent_on_food: 0,
            total_toiletry_visits_live: 0,
            total_street_relief_violations: 0,
            total_baths_taken_live: 0,
            total_theater_visits_live: 0,
            total_cloaks_bought_live: 0,
            total_worship_visits_live: 0,
            total_inn_nights_live: 0,
            total_rent_payments_live: 0,
            last_rent_day_settled: 0,
            social_adj: [0u8; LIVING_RESIDENT_COUNT * LIVING_RESIDENT_COUNT],
            latest_gossip_zh: TOWN_GOSSIP_POOL[0],
            last_planned_shichen: 255,
            active_takeout_leg: 0,
            nav_whisker_steers: 0,
            nav_rvo_yields: 0,
            nav_congestion_replans: 0,
            nav_los_shortcuts: 0,
        }
    }

    /// Binds all 40 named Northern Song living citizens onto real peaceful Tier-0 agents in `agents`.
    pub fn bind_to_tier0_agents(agents: &mut AgentStore) -> Self {
        let mut used = vec![false; agents.tier0_count];
        let mut peaceful_indices = Vec::with_capacity(LIVING_RESIDENT_COUNT);
        // Preserve exact `0..32` bindings for backward determinism across existing tests & seeds.
        const BASE_RESIDENT_COUNT: usize = 32;
        for (i, slot_used) in used.iter_mut().enumerate().take(agents.tier0_count) {
            let fac = Faction::from_u8(agents.faction[i]);
            if matches!(
                fac,
                Faction::Civilian | Faction::Merchant | Faction::Scholar
            ) && !agents.cold.get(&(i as u32)).is_some_and(|c| c.is_boss)
            {
                *slot_used = true;
                peaceful_indices.push(i);
                if peaceful_indices.len() >= BASE_RESIDENT_COUNT {
                    break;
                }
            }
        }
        // Wave-9 (`VAR-1`): Allocate the 8 new Qinghe specialists (`32..40`), binding `觉明禅师`
        // (`ri == 34`, `ShrineTemple`) to Qinghe's `Faction::Monk` while strictly reserving
        // Qinghe's outdoor `Civilian | Merchant` logistics/sanitation carrier pool (`porter_carriers`).
        let is_carrier_pool = |i: usize| -> bool {
            matches!(
                Faction::from_u8(agents.faction[i]),
                Faction::Civilian | Faction::Merchant
            ) && agents.active_building[i].is_none()
                && agents.rel_x_mm[i].abs() <= 60_000
                && agents.rel_z_mm[i].abs() <= 60_000
                && (agents.rel_z_mm[i] >= 5_000 || agents.rel_z_mm[i] <= -16_000)
        };
        let mut pick_agent = |prefer_monk: bool| -> Option<usize> {
            if prefer_monk {
                for (i, slot_used) in used.iter_mut().enumerate().take(agents.tier0_count) {
                    if !*slot_used
                        && Faction::from_u8(agents.faction[i]) == Faction::Monk
                        && agents.rel_x_mm[i].abs() <= 40_000
                        && agents.rel_z_mm[i].abs() <= 40_000
                        && !agents.cold.get(&(i as u32)).is_some_and(|c| c.is_boss)
                    {
                        *slot_used = true;
                        return Some(i);
                    }
                }
            }
            for pass in 0..3u8 {
                for (i, slot_used) in used.iter_mut().enumerate().take(agents.tier0_count) {
                    if *slot_used || agents.cold.get(&(i as u32)).is_some_and(|c| c.is_boss) {
                        continue;
                    }
                    let fac = Faction::from_u8(agents.faction[i]);
                    let in_qinghe_band =
                        agents.rel_x_mm[i].abs() <= 70_000 && agents.rel_z_mm[i].abs() <= 70_000;
                    let ok = match pass {
                        0 => {
                            !is_carrier_pool(i)
                                && in_qinghe_band
                                && matches!(
                                    fac,
                                    Faction::Civilian | Faction::Merchant | Faction::Scholar
                                )
                        }
                        1 => {
                            !is_carrier_pool(i)
                                && matches!(
                                    fac,
                                    Faction::Civilian | Faction::Merchant | Faction::Scholar
                                )
                        }
                        _ => matches!(
                            fac,
                            Faction::Civilian
                                | Faction::Merchant
                                | Faction::Scholar
                                | Faction::Monk
                        ),
                    };
                    if ok {
                        *slot_used = true;
                        return Some(i);
                    }
                }
            }
            None
        };
        for bp in RESIDENT_BLUEPRINTS
            .iter()
            .take(LIVING_RESIDENT_COUNT)
            .skip(BASE_RESIDENT_COUNT)
        {
            let prefer_monk = bp.work == TownVenue::ShrineTemple;
            if let Some(idx) = pick_agent(prefer_monk) {
                peaceful_indices.push(idx);
            }
        }

        let mut occupied = [0u8; TownVenue::COUNT];
        let mut residents = Vec::with_capacity(peaceful_indices.len());
        for (ri, &agent_idx) in peaceful_indices.iter().enumerate() {
            let bp = &RESIDENT_BLUEPRINTS[ri];
            let seller = ri == usize::from(CONFECTIONER);
            // Place each bound resident cleanly around their dawn venue with gentle spacing so
            // opening streets feel authentically bustling and zero residents overlap!
            let start_venue = if bp.culinary || seller || ri >= BASE_RESIDENT_COUNT {
                bp.work
            } else if ri % 3 == 0 {
                TownVenue::DawnBiscuitStall
            } else {
                bp.work
            };
            let (sx, sz) = if seller {
                jianghu_world::qinghe::WORK
            } else if matches!(
                start_venue,
                TownVenue::QingheWinehouse
                    | TownVenue::JianzhanTeaHouse
                    | TownVenue::DawnBiscuitStall
                    | TownVenue::ConfectionShop
            ) {
                // Global resident numbers with the same remainder used to
                // spawn at an identical slot and share an entire journey.
                let count = &mut occupied[start_venue as usize];
                let pos = VenueSlotRing::slot_pos_mm(start_venue, *count);
                *count += 1;
                pos
            } else {
                VenueSlotRing::slot_pos_mm(start_venue, ri as u8)
            };
            agents.rel_x_mm[agent_idx] = sx;
            agents.rel_z_mm[agent_idx] = sz;
            agents.home_x_mm[agent_idx] = sx;
            agents.home_z_mm[agent_idx] = sz;

            let mut res = LivingResident {
                resident_id: ri as u8,
                agent_idx,
                name_zh: bp.name_zh,
                role_zh: bp.role_zh,
                home_venue: bp.home,
                work_venue: bp.work,
                is_nocturnal: bp.nocturnal,
                is_culinary_guild: bp.culinary,
                is_takeout_runner: bp.takeout,
                favorite_dish_id: bp.fav_dish,
                hunger_bps: 3_600 + ((ri as u16 * 317) % 2_400),
                thirst_bps: 2_800 + ((ri as u16 * 419) % 2_200),
                fatigue_bps: 1_200 + ((ri as u16 * 211) % 1_600),
                social_bps: 7_200,
                health_bps: 9_200 - ((ri as u16 * 173) % 1_400),
                warmth_bps: 5_200,
                // Stagger initial hygiene across `3_420..=7_900` (citizens near South Bank / Hongqiao
                // naturally due for an early `清泉混堂` hot bath!)
                hygiene_bps: if matches!(ri, 11 | 18 | 22 | 31) {
                    3_420 + (ri as u16 * 11)
                } else {
                    4_650 + ((ri as u16 * 541) % 3_251)
                },
                stress_bps: 1_800 + ((ri as u16 * 131) % 1_200),
                bladder_bps: 2_200 + ((ri as u16 * 541) % 5_551),
                leisure_bps: 2_800 + ((ri as u16 * 521) % 3_301),
                apparel_wear_bps: 6_400 + ((ri as u16 * 223) % 2_800),
                has_winter_cloak: bp.start_copper >= 600,
                has_summer_gauze: false,
                household_id: (ri % SONG_HOUSEHOLD_COUNT) as u8,
                home_building_id: None,
                craft_skill_bps: 5_200 + ((ri as u16 * 293) % 3_200),
                clinic_visits: 0,
                rumors_heard: 0,
                copper_wen: bp.start_copper,
                goal: if bp.culinary || seller {
                    if bp.takeout {
                        LiveActivityGoal::DeliveringTakeout
                    } else if ri == 0 {
                        LiveActivityGoal::CookingWok
                    } else if ri == 1 {
                        LiveActivityGoal::WhiskingTea
                    } else {
                        LiveActivityGoal::WorkingCraft
                    }
                } else if bp.nocturnal {
                    LiveActivityGoal::StreetPatrol
                } else if ri == 34 {
                    LiveActivityGoal::MonasticSutra
                } else if ri == 35 {
                    LiveActivityGoal::PlayingMusic
                } else if ri == 38 {
                    LiveActivityGoal::PeddlingWares
                } else if ri >= BASE_RESIDENT_COUNT {
                    LiveActivityGoal::WorkingCraft
                } else {
                    LiveActivityGoal::DawnBreakfast
                },
                carried_prop: if bp.takeout {
                    CarriedPropKind::LacquerFoodBox
                } else if bp.nocturnal {
                    CarriedPropKind::WatchmanLanternGong
                } else if ri == 38 {
                    CarriedPropKind::PeddlerPoleRack
                } else if ri == 35 {
                    CarriedPropKind::PipaGuqinCase
                } else if bp.work == TownVenue::ShrineTemple {
                    CarriedPropKind::IncenseBrazierTray
                } else if bp.work == TownVenue::CanalWharf {
                    CarriedPropKind::PorcelainVaseCrate
                } else if matches!(
                    bp.work,
                    TownVenue::PublicBathhouse | TownVenue::LatrineNorth
                ) {
                    CarriedPropKind::WaterBucketYoke
                } else if bp.work == TownVenue::QixiaAcademy {
                    if ri.is_multiple_of(2) {
                        CarriedPropKind::CalligraphyScrollTube
                    } else {
                        CarriedPropKind::ScholarFoldingFan
                    }
                } else if bp.work == TownVenue::JianzhanTeaHouse
                    || bp.work == TownVenue::WinehouseInn2F
                {
                    CarriedPropKind::TeaTray
                } else if bp.work == TownVenue::BeishanBrewery {
                    CarriedPropKind::WineFlagon
                } else if bp.work == TownVenue::ApothecaryHall {
                    CarriedPropKind::HerbSatchel
                } else if bp.work == TownVenue::TextileWorkshop {
                    CarriedPropKind::ClothBoltRoll
                } else if matches!(
                    bp.work,
                    TownVenue::WestGrainField | TownVenue::WatermillGranary
                ) {
                    CarriedPropKind::GrainFlourSack
                } else if ri % 5 == 0 {
                    CarriedPropKind::MarketBasket
                } else {
                    CarriedPropKind::None
                },
                target_venue: start_venue,
                waypoints: [(sx, sz); 4],
                wp_len: 1,
                wp_idx: 0,
                nav_path: NpcPath3d::default(),
                dwell_ticks: 40 + (ri as u16 * 17) % 120,
                meals_bought: 0,
                deliveries_done: 0,
                chats_done: 0,
                household_suppers: 0,
                kin_cares_done: 0,
                relief_received: 0,
                toiletry_visits: 0,
                baths_taken: 0,
                theater_visits: 0,
                cloaks_bought: 0,
                worship_visits: 0,
                inn_nights: 0,
                needs_handwash: false,
                reserved_latrine_stall: None,
                desiring_chosen: SongAssemblageKind::from_u8((ri % 7) as u8),
                last_dish_served: None,
                status_zh: if seller {
                    "分酥 · 包茶果"
                } else if bp.takeout {
                    "提朱漆食盒赴书院"
                } else if bp.culinary {
                    "开炉备鲜·烹宋味"
                } else if ri == 34 {
                    "西竹古刹晨钟早课"
                } else if ri == 35 {
                    "瓦舍试弦调琵琶"
                } else if ri == 38 {
                    "摇鼓挑担走街叫卖"
                } else if ri >= BASE_RESIDENT_COUNT {
                    "晨起赴坊值守营生"
                } else {
                    "晓市候购武大炊饼"
                },
                latest_diary_zh: format!("卯时·{}晨起整装赴{}", bp.name_zh, bp.work.name_zh()),
                converse_partner: None,
                converse_ticks: 0,
                nav_last_pos_mm: (sx, sz),
                nav_stuck_ticks: 0,
                nav_detour_ticks: 0,
                nav_detour_sign: if ri.is_multiple_of(2) { 1 } else { -1 },
                nav_whisker_yaw_u16: 0,
                nav_whisker_ticks: 0,
                commute_best_dist_mm: i32::MAX,
                commute_stuck_ticks: 0,
            };
            let initial_dest = if bp.takeout {
                if ri % 2 == 0 {
                    TownVenue::DawnBiscuitStall
                } else {
                    TownVenue::ZhouqiaoNightMarket
                }
            } else {
                bp.work
            };
            if seller {
                agents.yaw_u16[agent_idx] = jianghu_world::qinghe::FACE_STREET;
                res.wp_idx = 1;
            } else {
                plan_route(&mut res, sx, sz, initial_dest);
            }
            residents.push(res);
        }

        let households = HOUSEHOLD_NAMES
            .iter()
            .enumerate()
            .map(|(i, &name_zh)| SongHousehold {
                id: i as u8,
                name_zh,
                home_venue: match i {
                    0 | 8 => TownVenue::WinehouseInn2F,
                    3 => TownVenue::HousingWest,
                    1 => TownVenue::HousingEast,
                    6 => TownVenue::HomeWestQuarter,
                    2 | 7 => TownVenue::HomeEastAlley,
                    9 => TownVenue::HousingSwNorth,
                    4 => TownVenue::HousingSwSouth,
                    _ => TownVenue::HousingSeTheater,
                },
                home_building_id: None,
                shared_savings_wen: 600,
                rent_paid_count: 0,
            })
            .collect();

        let max_agent_idx = residents.iter().map(|r| r.agent_idx).max().unwrap_or(0);
        let mut agent_to_resident = vec![u8::MAX; max_agent_idx + 1];
        for (ri, r) in residents.iter().enumerate() {
            agent_to_resident[r.agent_idx] = ri as u8;
            agents.set_agent_activity(r.agent_idx, r.goal, r.carried_prop);
        }

        Self {
            residents,
            regional_citizens: build_initial_regional_citizens(),
            agent_to_resident,
            households,
            weather: AmbientWeather::ClearMild,
            weather_override: None,
            yamen_tax_treasury_wen: 1_200,
            total_meals_bought_live: 0,
            total_takeouts_delivered_live: 0,
            total_chashou_greetings_live: 0,
            total_clinic_treatments_live: 0,
            total_household_suppers_live: 0,
            total_kin_sick_cares_live: 0,
            total_granary_relief_events: 0,
            total_granary_relief_wen: 0,
            cold_weather_iced_dish_violations: 0,
            total_rumors_spread: 0,
            total_copper_spent_on_food: 0,
            total_toiletry_visits_live: 0,
            total_street_relief_violations: 0,
            total_baths_taken_live: 0,
            total_theater_visits_live: 0,
            total_cloaks_bought_live: 0,
            total_worship_visits_live: 0,
            total_inn_nights_live: 0,
            total_rent_payments_live: 0,
            last_rent_day_settled: 0,
            social_adj: [0u8; LIVING_RESIDENT_COUNT * LIVING_RESIDENT_COUNT],
            latest_gossip_zh: TOWN_GOSSIP_POOL[0],
            last_planned_shichen: 0,
            active_takeout_leg: 0,
            nav_whisker_steers: 0,
            nav_rvo_yields: 0,
            nav_congestion_replans: 0,
            nav_los_shortcuts: 0,
        }
    }

    /// Wave-7 (`L2`) + Wave-20 (`W20-4` / `#1222`): Binds Qinghe households and residents onto
    /// all 8 walkable cutaway dwellings (`B00 2F`, `B39`, `B40`, `B47`, `B48`, `B49`, `B51`, `B50`),
    /// with seamless fallback onto `B39`/`B40` whenever `B47..B51` are not yet present in `scene`.
    pub fn bind_home_buildings_from_scene(&mut self, scene: &SettlementScene) {
        let find_bldg = |needle: &str| {
            scene
                .buildings
                .iter()
                .find(|b| !b.is_background_shell && b.name_zh.contains(needle))
                .map(|b| b.id)
        };
        let b_home_w = find_bldg("安居坊民居甲");
        let b_home_e = find_bldg("安居坊民居乙");
        let b_home_bing = find_bldg("安居坊民居丙").or(b_home_w);
        let b_home_ding = find_bldg("安居坊民居丁").or(b_home_e);
        let b_sw_n = find_bldg("南岸合院民居").or(b_home_w);
        let b_sw_s = find_bldg("南岸麦田居").or(b_home_w);
        let b_se_th = find_bldg("戏坊南居").or(b_home_e);
        let b_inn = find_bldg("清河酒楼");
        let resolve = |v: TownVenue| match v {
            TownVenue::HousingWest => b_home_w,
            TownVenue::HousingEast => b_home_e,
            TownVenue::HomeWestQuarter => b_home_bing,
            TownVenue::HomeEastAlley | TownVenue::ConfectionAlley => b_home_ding,
            TownVenue::HousingSwNorth => b_sw_n,
            TownVenue::HousingSwSouth => b_sw_s,
            TownVenue::HousingSeTheater => b_se_th,
            TownVenue::WinehouseInn2F => b_inn,
            _ => b_home_e,
        };
        for hh in &mut self.households {
            hh.home_building_id = resolve(hh.home_venue);
        }
        for r in &mut self.residents {
            r.home_building_id = resolve(r.home_venue);
        }
    }

    /// Wave-7 (`L8`) + Wave-20 (`W20-4`): Re-syncs Tick-0 `AgentStore` 3D poses (`elevation_mm`,
    /// `floor_level`, `active_building`) for all bound residents and routes ALL `28/28` non-confectioner
    /// `TownVenue`s via doorway-valid `NpcNavSystem` 3D weighted A*!
    pub fn sync_initial_3d_poses_and_routes(
        &mut self,
        agents: &mut AgentStore,
        scene: &SettlementScene,
        npc_nav: &mut NpcNavSystem,
    ) {
        for r in &mut self.residents {
            let ai = r.agent_idx;
            if ai >= agents.tier0_count {
                continue;
            }
            agents.sync_agent_3d_pose(ai, scene);
            if r.is_confectioner() {
                continue;
            }
            let ax = agents.rel_x_mm[ai];
            let az = agents.rel_z_mm[ai];
            let afloor = agents.floor_level[ai];
            let dest = r.target_venue;
            let slot_idx = r.resident_id;
            let (dx, dz) = VenueSlotRing::slot_pos_mm_with_scene(dest, slot_idx, Some(scene));
            let dfloor = dest.floor_level();
            if (npc_nav.is_inside_building(ax, az)
                || afloor > 0
                || (ax - dx).abs() + (az - dz).abs() >= 1_200)
                && let Some(mut path) =
                    npc_nav.plan_path_3d_with_scene(ax, az, afloor, dx, dz, dfloor, Some(scene))
            {
                append_slot_waypoint(&mut path, dx, dz, dfloor);
                skip_rear_street_node(&mut path, ax, az, afloor);
                r.nav_path = path;
                sync_active_nav3d_waypoint(r, (dx, dz));
                r.nav_last_pos_mm = (ax, az);
                r.nav_stuck_ticks = 0;
                r.nav_detour_ticks = 0;
                r.commute_best_dist_mm = i32::MAX;
                r.commute_stuck_ticks = 0;
            }
        }
        // Wave-8 (`ODY-S3` + `PARITY-1`): Ensure every non-Lin'an outer citizen spawns strictly
        // dry & clear via the unified `step_character_body` kernel.
        for c in &mut self.regional_citizens {
            if c.region == WorldRegionId::LinanWestLake {
                c.is_indoors = false;
                continue;
            }
            let mut body = CharacterBody {
                x_mm: c.x_mm,
                z_mm: c.z_mm,
                elevation_mm: c.y_mm,
                yaw_u16: c.yaw_u16,
                radius_mm: 360,
                ..Default::default()
            };
            let intent = CharacterMoveIntent {
                allow_smooth_door: true,
                enforce_water_guard: true,
                enforce_building_exclusion: true,
                position_pre_integrated: true,
                outer_region: Some(c.region),
                update_locomotion_gait: false,
                ..Default::default()
            };
            let _ = step_character_body(&mut body, intent, scene, (c.x_mm, c.z_mm));
            c.x_mm = body.x_mm;
            c.z_mm = body.z_mm;
            c.y_mm = body.elevation_mm;
            c.is_indoors = body.is_indoors;
        }
    }

    /// Wave-7 (`L2`): Live-wires conserved weekly household rent (every 7th Song day), deducting
    /// rent from `SongHousehold::shared_savings_wen` into `YamenGranary` (or `yamen_tax_treasury_wen`)
    /// and incrementing `SongHousehold::rent_paid_count` with bit-exact copper conservation!
    pub fn settle_weekly_rent(
        &mut self,
        day: u16,
        mut supply_chain: Option<&mut SupplyChainState>,
    ) {
        if day == 0 || !day.is_multiple_of(7) || self.last_rent_day_settled == day {
            return;
        }
        self.last_rent_day_settled = day;
        const WEEKLY_RENT_WEN: u32 = 40;
        for hh in &mut self.households {
            let due = WEEKLY_RENT_WEN.min(hh.shared_savings_wen);
            if due == 0 {
                continue;
            }
            let paid = if let Some(sc) = supply_chain.as_deref_mut() {
                sc.pantries.pay_weekly_rent(
                    usize::from(hh.id),
                    &mut hh.shared_savings_wen,
                    &mut sc.treasuries,
                    due,
                )
            } else {
                hh.shared_savings_wen -= due;
                self.yamen_tax_treasury_wen = self.yamen_tax_treasury_wen.saturating_add(due);
                true
            };
            if paid {
                hh.rent_paid_count = hh.rent_paid_count.saturating_add(1);
                self.total_rent_payments_live = self.total_rent_payments_live.saturating_add(1);
            }
        }
    }

    /// Looks up the bound `LivingResident` (if any) for a Tier-0 `agent_idx` in O(1).
    #[inline(always)]
    pub fn resident_for_agent(&self, agent_idx: usize) -> Option<&LivingResident> {
        let slot = *self.agent_to_resident.get(agent_idx)?;
        if slot == u8::MAX {
            None
        } else {
            self.residents.get(slot as usize)
        }
    }

    /// Steps every bound living resident's circadian planner, physiological needs, road-graph
    /// locomotion, real culinary purchases, takeout box deliveries, and `叉手礼` neighbor chats!
    pub fn step_tick(
        &mut self,
        tick: u64,
        day: u16,
        shichen_idx: u8,
        agents: &mut AgentStore,
        gastronomy: &mut GastronomyState,
        rng: &mut RngService,
    ) {
        self.step_with_world(
            tick,
            day,
            shichen_idx,
            agents,
            gastronomy,
            rng,
            &Party::default(),
            false,
            None,
            None,
            None,
        );
    }

    /// Wave-11 (`P2.1` / `RC-6.2`): Returns `true` when `agent_idx` is a bound living resident
    /// actively reclined on a real `PropKind::InnBed` mattress (`y_mm >= 500`), so post-step
    /// physics preserves mattress elevation & never pushes sleepers back onto dining floorboards.
    #[inline]
    pub fn resident_is_sleeping_on_bed(&self, agent_idx: usize) -> bool {
        let Some(r) = self.resident_for_agent(agent_idx) else {
            return false;
        };
        r.wp_idx >= r.wp_len
            && matches!(
                r.goal,
                LiveActivityGoal::SleepingIndoors | LiveActivityGoal::InnLodging
            )
            && r.target_venue.is_indoor_dwelling()
    }

    /// Wave-7 (`M115`): Full coupled living-world step wiring `SupplyChainState` (7 conserved
    /// treasuries, BoM production, `SanitationCycleLedger`, `BathhouseResourceLedger`,
    /// `HouseholdPantryLedger`), 3D door-to-door `NpcNavSystem`, and 13-thinker desiring steering!
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn step_with_world(
        &mut self,
        tick: u64,
        day: u16,
        shichen_idx: u8,
        agents: &mut AgentStore,
        gastronomy: &mut GastronomyState,
        rng: &mut RngService,
        party: &Party,
        shop_customer: bool,
        supply_chain: Option<&mut SupplyChainState>,
        npc_nav: Option<&mut NpcNavSystem>,
        scene: Option<&SettlementScene>,
    ) {
        self.step_with_world_and_fx(
            tick,
            day,
            shichen_idx,
            WorldRegionId::QingheTown,
            agents,
            gastronomy,
            rng,
            party,
            shop_customer,
            supply_chain,
            npc_nav,
            scene,
            None,
        );
    }

    /// Wave-10 (`M118`) / Wave-11 (`RC-5`): Coupled living-world step emitting deterministic
    /// `SkuInteractionFxEvent`s strictly for actors in `active_region` (preventing off-region outer
    /// citizens from flooding the ring buffer) while driving congestion-weighted A*, swept-LOS
    /// smoothing, right-hand portal lanes, 5-ray whiskers, and real `InnBed` sleep snapping.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn step_with_world_and_fx(
        &mut self,
        tick: u64,
        day: u16,
        shichen_idx: u8,
        active_region: WorldRegionId,
        agents: &mut AgentStore,
        gastronomy: &mut GastronomyState,
        rng: &mut RngService,
        party: &Party,
        shop_customer: bool,
        mut supply_chain: Option<&mut SupplyChainState>,
        mut npc_nav: Option<&mut NpcNavSystem>,
        scene: Option<&SettlementScene>,
        mut sku_fx: Option<&mut SkuInteractionFxRing>,
    ) {
        let prev_weather = self.weather;
        if let Some(ov) = self.weather_override {
            self.weather = ov;
        }
        let shichen_changed = self.last_planned_shichen != shichen_idx;
        if shichen_changed {
            self.last_planned_shichen = shichen_idx;
            if self.weather_override.is_none() {
                // Realistic diurnal Northern Song ambient weather curve (mild dawn -> warm midday -> crisp dusk)
                self.weather = match (day as usize + shichen_idx as usize) % 6 {
                    2 | 3 if matches!(shichen_idx, 3..=5) => AmbientWeather::SummerHeat,
                    4 if shichen_idx == 5 => AmbientWeather::LightRain,
                    5 if shichen_idx >= 6 => AmbientWeather::CrispColdWind,
                    _ => AmbientWeather::ClearMild,
                };
            }
            if day > 0 && day.is_multiple_of(7) && self.last_rent_day_settled != day {
                self.settle_weekly_rent(day, supply_chain.as_deref_mut());
            }
        }
        let weather_shifted_to_rain =
            self.weather == AmbientWeather::LightRain && prev_weather != AmbientWeather::LightRain;

        // First collect positions, household illness flags & active kin-care flags (O(40), zero alloc).
        let mut pos_cache = [(0i32, 0i32); LIVING_RESIDENT_COUNT];
        let mut hh_has_ill = [false; SONG_HOUSEHOLD_COUNT];
        let mut hh_care_active = [false; SONG_HOUSEHOLD_COUNT];
        for (ri, r) in self.residents.iter().enumerate() {
            if r.agent_idx < agents.tier0_count {
                pos_cache[ri] = (agents.rel_x_mm[r.agent_idx], agents.rel_z_mm[r.agent_idx]);
            }
            let hhi = r.household_id as usize;
            if hhi < hh_has_ill.len() {
                if r.health_bps < 7_000 {
                    hh_has_ill[hhi] = true;
                }
                if r.goal == LiveActivityGoal::KinSickCare {
                    hh_care_active[hhi] = true;
                }
            }
        }

        for ri in 0..self.residents.len() {
            let agent_idx = self.residents[ri].agent_idx;
            if agent_idx >= agents.tier0_count {
                continue;
            }
            if agents.ai_state[agent_idx] == AI_DEAD || agents.ai_state[agent_idx] == AI_FLEE {
                // Release any held latrine stall cleanly if resident flees or falls.
                if let Some(stall) = self.residents[ri].reserved_latrine_stall.take()
                    && let Some(sc) = supply_chain.as_deref_mut()
                {
                    sc.sanitation.complete_latrine_use(stall, &mut sc.venues);
                }
                continue;
            }

            let ax = agents.rel_x_mm[agent_idx];
            let az = agents.rel_z_mm[agent_idx];
            let afloor = agents.floor_level[agent_idx];

            // 1. Continuous gentle 11-axis homeostatic need drift every 15 ticks (4×/sec, `L1` + `PARITY-2`)
            if (tick + ri as u64).is_multiple_of(15) {
                let r = &mut self.residents[ri];
                let sleeping = matches!(
                    r.goal,
                    LiveActivityGoal::SleepingIndoors | LiveActivityGoal::InnLodging
                );
                let heavy_labor = matches!(
                    r.goal,
                    LiveActivityGoal::WorkingCraft
                        | LiveActivityGoal::CookingWok
                        | LiveActivityGoal::DeliveringTakeout
                        | LiveActivityGoal::HaulingLogistics
                        | LiveActivityGoal::NightsoilSanitation
                        | LiveActivityGoal::PeddlingWares
                );
                let indoor = agents.agent_is_indoors(agent_idx);
                let mut needs = r.to_character_needs();
                step_character_needs(
                    &mut needs,
                    self.weather,
                    sleeping,
                    heavy_labor,
                    indoor,
                    tick,
                );
                // Preserve dining hydration bladder fill & active leisure/patrol goal adjustments.
                if !sleeping {
                    if matches!(
                        r.goal,
                        LiveActivityGoal::TeaContestSocial
                            | LiveActivityGoal::MiddayDining
                            | LiveActivityGoal::DawnBreakfast
                            | LiveActivityGoal::NightMarketDining
                            | LiveActivityGoal::SummerCoolDrink
                            | LiveActivityGoal::WinterHearthWarm
                    ) {
                        needs.bladder_bps = needs.bladder_bps.saturating_add(2).min(10_000);
                    }
                    if matches!(
                        r.goal,
                        LiveActivityGoal::WatchingTheater
                            | LiveActivityGoal::PerformingStage
                            | LiveActivityGoal::TeaContestSocial
                            | LiveActivityGoal::NightMarketDining
                            | LiveActivityGoal::TempleWorship
                            | LiveActivityGoal::PlayingGoChess
                            | LiveActivityGoal::CalligraphyPainting
                            | LiveActivityGoal::PlayingMusic
                            | LiveActivityGoal::BrowsingNightMarket
                            | LiveActivityGoal::SummerCoolDrink
                            | LiveActivityGoal::WinterHearthWarm
                    ) {
                        needs.leisure_bps = needs.leisure_bps.saturating_sub(32);
                    } else if r.goal == LiveActivityGoal::StreetPatrol {
                        needs.leisure_bps = needs.leisure_bps.saturating_add(5).min(10_000);
                    }
                }
                r.apply_character_needs(&needs);
                // Household mutual support: if a resident's pocket copper drops below 60文 — OR if
                // household savings exceed healthy buffer (`640文`) while member holds `< 420文` —
                // draw a conserved kinship dividend (`Δcopper == 0`)!
                if let Some(hh) = self.households.get_mut(r.household_id as usize) {
                    if r.copper_wen < 60 {
                        let stipend = 80u32.min(hh.shared_savings_wen);
                        hh.shared_savings_wen -= stipend;
                        r.copper_wen = r.copper_wen.saturating_add(stipend);
                    } else if r.copper_wen < 420 && hh.shared_savings_wen > 640 {
                        let dividend = 90u32.min(hh.shared_savings_wen.saturating_sub(560));
                        hh.shared_savings_wen -= dividend;
                        r.copper_wen = r.copper_wen.saturating_add(dividend);
                    }
                }
            }

            // A fixed working side and a staff entrance supersede the open
            // venue's radial slots. Keep the same needs, till, meals and wage.
            if self.residents[ri].is_confectioner() {
                let old = self.residents[ri].goal;
                let prepare = self.residents[ri].tend_counter(agents, shichen_idx, shop_customer);
                let r = &mut self.residents[ri];
                let did = crate::sim::confection::PASTRY;
                if prepare && gastronomy.dish_stock[usize::from(did)] < 6 {
                    let vessel = SONG_MENU[usize::from(did)].ideal_vessel;
                    let skill = 1 + (r.craft_skill_bps / 1250) as u8;
                    if let Some(batch) =
                        gastronomy.cook_dish_pipeline(did, vessel, r.name_zh, skill, day, rng)
                    {
                        r.latest_diary_zh = format!("理货 · 补制{}两枚", batch.spec().name_zh);
                    }
                }
                match r.goal {
                    LiveActivityGoal::WorkingCraft if r.dwell_ticks == 0 => {
                        let meal = r.hunger_bps >= 6_000 || r.thirst_bps >= 7_200;
                        if meal {
                            r.goal = LiveActivityGoal::MiddayDining;
                        }
                        self.on_arrive_venue_inner(
                            ri,
                            tick,
                            day,
                            (
                                ax,
                                agents.elevation_mm[agent_idx],
                                az,
                                agents.yaw_u16[agent_idx],
                                afloor,
                            ),
                            gastronomy,
                            rng,
                            supply_chain.as_deref_mut(),
                            sku_fx.as_deref_mut(),
                        );
                        let r = &mut self.residents[ri];
                        r.goal = LiveActivityGoal::WorkingCraft;
                        if meal {
                            r.dwell_ticks = 1_080;
                        }
                    }
                    LiveActivityGoal::SleepingIndoors if old != r.goal => {
                        r.goal = LiveActivityGoal::HouseholdSupper;
                        self.on_arrive_venue_inner(
                            ri,
                            tick,
                            day,
                            (
                                ax,
                                agents.elevation_mm[agent_idx],
                                az,
                                agents.yaw_u16[agent_idx],
                                afloor,
                            ),
                            gastronomy,
                            rng,
                            supply_chain.as_deref_mut(),
                            sku_fx.as_deref_mut(),
                        );
                        let r = &mut self.residents[ri];
                        r.bladder_bps = 450;
                        r.goal = LiveActivityGoal::SleepingIndoors;
                    }
                    _ => {}
                }
                let g = self.residents[ri].goal;
                let p = self.residents[ri].carried_prop;
                agents.set_agent_activity(agent_idx, g, p);
                continue;
            }

            // Release any reserved latrine stall cleanly once toiletry relief finishes (`PARITY-3`)!
            if self.residents[ri].goal == LiveActivityGoal::ToiletryRelief
                && self.residents[ri].wp_idx >= self.residents[ri].wp_len
                && self.residents[ri].dwell_ticks == 1
                && let Some(stall) = self.residents[ri].reserved_latrine_stall.take()
            {
                let r = &mut self.residents[ri];
                let mut needs = r.to_character_needs();
                let used_paper = if let Some(sc) = supply_chain.as_deref_mut() {
                    let before = sc.sanitation.paper_assisted_uses_total;
                    complete_reserved_latrine_stall(stall, &mut needs, sc);
                    sc.sanitation.paper_assisted_uses_total > before
                } else {
                    needs.bladder_bps = 350;
                    needs.needs_handwash = true;
                    false
                };
                r.apply_character_needs(&needs);
                r.toiletry_visits = r.toiletry_visits.saturating_add(1);
                self.total_toiletry_visits_live = self.total_toiletry_visits_live.saturating_add(1);
                if let Some(ring) = sku_fx.as_deref_mut() {
                    let comm = if used_paper {
                        SupplyCommodity::BambooPaper
                    } else {
                        SupplyCommodity::CleanWater
                    };
                    let fake_out = crate::character_kernel::CivicActionOutcome {
                        action: CivicActionKind::UseLatrine,
                        status: crate::character_kernel::CivicActionStatus::Succeeded,
                        copper_paid_wen: 0,
                        copper_earned_wen: 0,
                        tax_remitted_wen: 0,
                        dish_served: None,
                        stall_used: Some(stall),
                        commodity_used: Some(comm),
                        used_herbs: false,
                        used_bamboo_paper: used_paper,
                        crafted_recipe: None,
                        summary_zh: "",
                    };
                    let (sku_id, commodity, dish_id, profile) = resolve_civic_sku_fx(
                        CivicActionKind::UseLatrine,
                        Some(&fake_out),
                        Some(comm),
                        None,
                    );
                    ring.push(SkuInteractionFxEvent {
                        seq: 0,
                        tick: tick as u32,
                        actor_kind: SkuFxActorKind::QingheResident(r.resident_id),
                        actor_agent_idx: Some(agent_idx),
                        region: WorldRegionId::QingheTown,
                        x_mm: ax,
                        y_mm: agents.elevation_mm[agent_idx],
                        z_mm: az,
                        yaw_u16: agents.yaw_u16[agent_idx],
                        floor_level: afloor,
                        action: CivicActionKind::UseLatrine,
                        ontology_sku_id: sku_id,
                        commodity,
                        dish_id,
                        profile,
                    });
                }
            }

            // 2. Re-evaluate circadian / real-world need-driven goal cleanly:
            //    - Never interrupt an active commute mid-street for routine shichen changes (prevents
            //      mid-street ping-pong reversals & lets citizens finish arriving at venues!).
            //    - Immediate overrides only for bedtime (`9..=11`), rain onset, acute illness/kin care,
            //      or `常平仓` destitution welfare!
            let hh_idx = self.residents[ri].household_id as usize;
            let hh_ill = hh_has_ill.get(hh_idx).copied().unwrap_or(false)
                && !hh_care_active.get(hh_idx).copied().unwrap_or(true);
            if self.residents[ri].wp_idx >= self.residents[ri].wp_len
                && !self.residents[ri].nav_path.is_complete()
            {
                self.residents[ri].nav_path.idx = self.residents[ri].nav_path.len;
            }
            let is_commuting = self.residents[ri].wp_idx < self.residents[ri].wp_len;
            if is_commuting {
                let r = &mut self.residents[ri];
                let (wx, wz) = if let Some(wp) = r.nav_path.current() {
                    (wp.x_mm, wp.z_mm)
                } else {
                    r.waypoints[usize::from(r.wp_idx)]
                };
                let cur_dist = (ax - wx).abs() + (az - wz).abs();
                if cur_dist + 240 < r.commute_best_dist_mm {
                    r.commute_best_dist_mm = cur_dist;
                    r.commute_stuck_ticks = 0;
                } else {
                    r.commute_stuck_ticks = r.commute_stuck_ticks.saturating_add(1);
                }
            } else {
                self.residents[ri].commute_best_dist_mm = i32::MAX;
                self.residents[ri].commute_stuck_ticks = 0;
            }
            let in_active_dwell = !is_commuting && self.residents[ri].dwell_ticks > 120;
            let sleeping_now = matches!(
                self.residents[ri].goal,
                LiveActivityGoal::SleepingIndoors | LiveActivityGoal::InnLodging
            );
            let urgent_bedtime = shichen_changed
                && matches!(shichen_idx, 9..=11)
                && !self.residents[ri].is_nocturnal
                && !sleeping_now;
            // Wave-20 (`W20-4`): Release afternoon work dwells cleanly at `酉时` (`shichen 6`)
            // so households gather together for `阖家晚膳` instead of working straight past supper!
            let urgent_supper = shichen_changed
                && shichen_idx == 6
                && !is_commuting
                && !sleeping_now
                && !self.residents[ri].is_culinary_guild
                && !self.residents[ri].is_nocturnal
                && !self.residents[ri].is_takeout_runner
                && !matches!(
                    self.residents[ri].goal,
                    LiveActivityGoal::ToiletryRelief
                        | LiveActivityGoal::BathingWashing
                        | LiveActivityGoal::ClinicTreatment
                        | LiveActivityGoal::KinSickCare
                        | LiveActivityGoal::GranaryRelief
                );
            // Wave-8 (`ODY-S2`): Clean circadian wakeup so sleepers never stay trapped past dawn!
            let urgent_dawn_wakeup = shichen_changed
                && sleeping_now
                && ((self.residents[ri].is_nocturnal && !matches!(shichen_idx, 1..=4))
                    || (!self.residents[ri].is_nocturnal && !matches!(shichen_idx, 9..=11)));
            if urgent_dawn_wakeup && self.residents[ri].fatigue_bps >= 8_400 {
                self.residents[ri].fatigue_bps = 6_800;
            }
            // Wave-8 (`ODY-S2`) / Wave-9 nav fix: Stuck-commute watchdog aligned to `npc_nav.rs` (240 ticks)
            // so stalled commutes break cleanly before any 360-tick offscreen progress limit.
            let stuck_commute_watchdog =
                is_commuting && self.residents[ri].commute_stuck_ticks >= 240;
            let urgent_welfare = self.residents[ri].copper_wen < 30
                && self.residents[ri].hunger_bps >= 7_200
                && self.residents[ri].goal != LiveActivityGoal::GranaryRelief;
            // Wave-8 (`ODY-S2`) / Wave-10: Healthy awake residents with acute bladder urgency step
            // away from routine dwells (`>= 8_800`) or divert routine commutes (`>= 9_300`) cleanly
            // without interrupting illness/kin-care/welfare emergencies!
            let urgent_toiletry = !sleeping_now
                && self.residents[ri].health_bps >= 7_400
                && !matches!(
                    self.residents[ri].goal,
                    LiveActivityGoal::ToiletryRelief
                        | LiveActivityGoal::ClinicTreatment
                        | LiveActivityGoal::KinSickCare
                        | LiveActivityGoal::GranaryRelief
                )
                && ((!is_commuting && self.residents[ri].bladder_bps >= 8_800)
                    || (is_commuting && self.residents[ri].bladder_bps >= 9_300));
            let urgent_kin_care = hh_ill
                && self.residents[ri].health_bps >= 8_000
                && !self.residents[ri].is_culinary_guild
                && !self.residents[ri].is_nocturnal
                && !self.residents[ri].is_takeout_runner
                && !matches!(
                    self.residents[ri].goal,
                    LiveActivityGoal::KinSickCare
                        | LiveActivityGoal::WorkingCraft
                        | LiveActivityGoal::CookingWok
                        | LiveActivityGoal::WhiskingTea
                        | LiveActivityGoal::ToiletryRelief
                        | LiveActivityGoal::BathingWashing
                        | LiveActivityGoal::ClinicTreatment
                        | LiveActivityGoal::GranaryRelief
                )
                && !sleeping_now;
            let need_replan = (shichen_changed
                && !self.residents[ri].is_takeout_runner
                && !is_commuting
                && !in_active_dwell)
                || urgent_bedtime
                || urgent_supper
                || urgent_dawn_wakeup
                || stuck_commute_watchdog
                || (weather_shifted_to_rain
                    && !self.residents[ri].is_culinary_guild
                    && !self.residents[ri].is_takeout_runner
                    && !sleeping_now)
                || urgent_welfare
                || urgent_toiletry
                || urgent_kin_care
                || {
                    let r = &self.residents[ri];
                    r.wp_idx >= r.wp_len && r.dwell_ticks == 0
                };

            if need_replan {
                let was_sleeping_anchor = if self.resident_is_sleeping_on_bed(agent_idx) {
                    VenueSlotRing::sleep_bed_anchor(
                        self.residents[ri].target_venue,
                        self.residents[ri].resident_id,
                        scene,
                    )
                } else {
                    None
                };
                if stuck_commute_watchdog {
                    let (vx, vz, vfloor) = if sleeping_now
                        && let Some(anchor) = VenueSlotRing::sleep_bed_anchor(
                            self.residents[ri].target_venue,
                            self.residents[ri].resident_id,
                            scene,
                        ) {
                        (anchor.bedside_x_mm, anchor.bedside_z_mm, anchor.floor_level)
                    } else {
                        let (sx, sz) = VenueSlotRing::slot_pos_mm_with_scene(
                            self.residents[ri].target_venue,
                            self.residents[ri].resident_id,
                            scene,
                        );
                        (sx, sz, self.residents[ri].target_venue.floor_level())
                    };
                    let near_target =
                        afloor == vfloor && (ax - vx).abs() + (az - vz).abs() <= 4_200;
                    // Wave-10 (`M118`): Record stalled directed nav edge into `NpcNavSystem` so
                    // weighted A* replans cleanly around jammed corridors or bottlenecks!
                    if !near_target && let Some(nav) = npc_nav.as_deref_mut() {
                        let r_ref = &self.residents[ri];
                        if let Some(cur_wp) = r_ref.nav_path.current()
                            && r_ref.nav_path.idx > 0
                            && let Some(prev_wp) = r_ref
                                .nav_path
                                .waypoints
                                .get(usize::from(r_ref.nav_path.idx - 1))
                        {
                            nav.mark_edge_blocked(prev_wp.node_id, cur_wp.node_id, 360);
                        }
                        nav.congestion_replans_total =
                            nav.congestion_replans_total.saturating_add(1);
                        self.nav_congestion_replans = self.nav_congestion_replans.saturating_add(1);
                    }
                    let r = &mut self.residents[ri];
                    r.wp_idx = r.wp_len;
                    r.nav_path = NpcPath3d::default();
                    r.dwell_ticks = 0;
                    r.commute_stuck_ticks = 0;
                    r.commute_best_dist_mm = i32::MAX;
                    if near_target {
                        self.on_arrive_venue_inner(
                            ri,
                            tick,
                            day,
                            (
                                ax,
                                agents.elevation_mm[agent_idx],
                                az,
                                agents.yaw_u16[agent_idx],
                                afloor,
                            ),
                            gastronomy,
                            rng,
                            supply_chain.as_deref_mut(),
                            sku_fx.as_deref_mut(),
                        );
                        snap_resident_onto_sleep_bed(&self.residents[ri], agents, scene);
                        let g = self.residents[ri].goal;
                        let p = self.residents[ri].carried_prop;
                        agents.set_agent_activity(agent_idx, g, p);
                        continue;
                    }
                }
                // Safety: release any stale latrine stall if replanned before dwell ended.
                if let Some(stall) = self.residents[ri].reserved_latrine_stall.take()
                    && let Some(sc) = supply_chain.as_deref_mut()
                {
                    sc.sanitation.complete_latrine_use(stall, &mut sc.venues);
                }
                let (plan_ax, plan_az, plan_floor) = if let Some(anchor) = was_sleeping_anchor {
                    (anchor.bedside_x_mm, anchor.bedside_z_mm, anchor.floor_level)
                } else {
                    (ax, az, afloor)
                };
                let los_before = npc_nav.as_deref().map_or(0, |n| n.los_shortcuts_total);
                self.assign_next_real_world_goal_inner(
                    ri,
                    (plan_ax, plan_az, plan_floor),
                    shichen_idx,
                    day,
                    hh_ill,
                    gastronomy,
                    rng,
                    supply_chain.as_deref(),
                    npc_nav.as_deref_mut(),
                    scene,
                );
                // Wave-11 (`P2.1`) + Wave-20 (`#1217`): Step waking residents smoothly off the
                // elevated mattress onto their walkable bedside apron AND perform a light home
                // `盥洗间` morning wash/rinse (preventing the 05:00 town-well stampede!).
                if let Some(anchor) = was_sleeping_anchor
                    && !matches!(
                        self.residents[ri].goal,
                        LiveActivityGoal::SleepingIndoors | LiveActivityGoal::InnLodging
                    )
                {
                    agents.rel_x_mm[agent_idx] = anchor.bedside_x_mm;
                    agents.rel_z_mm[agent_idx] = anchor.bedside_z_mm;
                    agents.elevation_mm[agent_idx] = anchor.floor_y_mm;
                    agents.floor_level[agent_idx] = anchor.floor_level;
                    let r_wake = &mut self.residents[ri];
                    r_wake.hygiene_bps = r_wake.hygiene_bps.saturating_add(900).min(10_000);
                    r_wake.thirst_bps = r_wake.thirst_bps.saturating_sub(1_600);
                    r_wake.needs_handwash = false;
                }
                if self.residents[ri].goal == LiveActivityGoal::KinSickCare
                    && hh_idx < hh_care_active.len()
                {
                    hh_care_active[hh_idx] = true;
                }
                if let Some(nav) = npc_nav.as_deref() {
                    self.nav_los_shortcuts = self
                        .nav_los_shortcuts
                        .saturating_add(nav.los_shortcuts_total.saturating_sub(los_before));
                }
            }

            // 3. Smooth 3D `SettlementNavGraph` OR road-graph waypoint steering with arrival
            //    deceleration & capped angular turn rate (`MOT-02`, zero 1-tick yaw snaps)!
            let res_len = self.residents.len();
            let r = &mut self.residents[ri];
            let using_nav3d = !r.nav_path.is_empty() && !r.nav_path.is_complete();
            if using_nav3d {
                let wp = r.nav_path.waypoints[usize::from(r.nav_path.idx)];
                r.waypoints[0] = (wp.x_mm, wp.z_mm);
                r.wp_len = 1;
                r.wp_idx = 0;
                let gx = wp.x_mm - ax;
                let gz = wp.z_mm - az;
                let dist_manh = gx.abs() + gz.abs();
                let intermediate = r.nav_path.idx + 1 < r.nav_path.len;
                let threshold = if wp.is_stair {
                    240
                } else if wp.is_doorway {
                    820
                } else if intermediate {
                    1_180
                } else {
                    950
                };
                // Strict storey parity on every waypoint (including `StairLanding`) so NPCs complete
                // the `StairDef` ramp transition before advancing onto upper/lower floor room nodes!
                let floor_ok = afloor == wp.floor_level;
                let close_furniture_arrival = r.commute_stuck_ticks >= 120
                    && !wp.is_stair
                    && !wp.is_doorway
                    && dist_manh <= 2_600
                    && floor_ok;
                if (dist_manh < threshold && floor_ok) || close_furniture_arrival {
                    r.nav_path.advance();
                    r.nav_stuck_ticks = 0;
                    r.nav_detour_ticks = 0;
                    r.nav_whisker_ticks = 0;
                    r.commute_stuck_ticks = 0;
                    r.commute_best_dist_mm = i32::MAX;
                    if r.nav_path.is_complete() {
                        r.waypoints[0] = (wp.x_mm, wp.z_mm);
                        r.wp_idx = r.wp_len;
                        agents.vel_x_mm[agent_idx] = (agents.vel_x_mm[agent_idx] * 60) / 100;
                        agents.vel_z_mm[agent_idx] = (agents.vel_z_mm[agent_idx] * 60) / 100;
                        agents.anim_state[agent_idx] = ANIM_IDLE;
                        self.on_arrive_venue_inner(
                            ri,
                            tick,
                            day,
                            (
                                ax,
                                agents.elevation_mm[agent_idx],
                                az,
                                agents.yaw_u16[agent_idx],
                                afloor,
                            ),
                            gastronomy,
                            rng,
                            supply_chain.as_deref_mut(),
                            sku_fx.as_deref_mut(),
                        );
                    } else if let Some(next_wp) = r.nav_path.current() {
                        r.waypoints[0] = (next_wp.x_mm, next_wp.z_mm);
                        r.wp_len = 1;
                        r.wp_idx = 0;
                    }
                } else {
                    if !wp.is_stair {
                        if r.nav_detour_ticks == 0 {
                            r.nav_stuck_ticks = r.nav_stuck_ticks.saturating_add(1);
                            if r.nav_stuck_ticks >= 16 {
                                let net_moved = (ax - r.nav_last_pos_mm.0).abs()
                                    + (az - r.nav_last_pos_mm.1).abs();
                                r.nav_last_pos_mm = (ax, az);
                                r.nav_stuck_ticks = 0;
                                if net_moved < 240 {
                                    r.nav_detour_ticks = 48;
                                    // On the first stall only, prefer sidestepping toward the
                                    // waypoint's lateral axis; every retry strictly flips sides
                                    // so a resident never grinds twice into a blocked corner.
                                    if r.commute_stuck_ticks <= 24
                                        && gx.abs() >= 180
                                        && gz.abs() > gx.abs()
                                    {
                                        r.nav_detour_sign =
                                            if (gz < 0 && gx > 0) || (gz > 0 && gx < 0) {
                                                1
                                            } else {
                                                -1
                                            };
                                    } else {
                                        r.nav_detour_sign = -r.nav_detour_sign;
                                    }
                                }
                            }
                        } else {
                            // Allow 24 ticks (> 12-tick 90° turn at 1_400/tick + ~630 mm stride)
                            // before checking detour progress: open slides continue smoothly for
                            // all 48 ticks without oscillating, while dead-end corners flip fast!
                            r.nav_stuck_ticks = r.nav_stuck_ticks.saturating_add(1);
                            if r.nav_stuck_ticks >= 24 {
                                let net_moved = (ax - r.nav_last_pos_mm.0).abs()
                                    + (az - r.nav_last_pos_mm.1).abs();
                                r.nav_last_pos_mm = (ax, az);
                                r.nav_stuck_ticks = 0;
                                if net_moved < 240 {
                                    r.nav_detour_sign = -r.nav_detour_sign;
                                    r.nav_detour_ticks = 48;
                                }
                            } else if r.nav_detour_ticks == 1 {
                                r.nav_last_pos_mm = (ax, az);
                                r.nav_stuck_ticks = 0;
                            }
                        }
                    } else {
                        r.nav_stuck_ticks = 0;
                        r.nav_last_pos_mm = (ax, az);
                    }
                    let mut target_yaw = atan2_u16(gz, gx);
                    let detouring = !wp.is_stair && r.nav_detour_ticks > 0;
                    let mut whisker_hit = false;
                    if detouring {
                        r.nav_whisker_ticks = 0;
                        r.nav_detour_ticks -= 1;
                        let offset = if r.nav_detour_sign >= 0 {
                            16_384u16 // +90 deg wall-parallel slide
                        } else {
                            49_152u16 // -90 deg wall-parallel slide
                        };
                        target_yaw = target_yaw.wrapping_add(offset);
                    } else if !wp.is_stair
                        && !wp.is_doorway
                        && !wp.is_bridge
                        && !(afloor == 0 && (10_200..=21_200).contains(&az))
                        && dist_manh > 1_400
                    {
                        if r.nav_whisker_ticks > 0 {
                            r.nav_whisker_ticks -= 1;
                            target_yaw = r.nav_whisker_yaw_u16;
                        } else if (tick + ri as u64).is_multiple_of(6)
                            && let Some(sc) = scene
                            && let Some(steered) = NpcNavSystem::probe_five_ray_whiskers(
                                sc,
                                ax,
                                az,
                                afloor,
                                agents.active_building[agent_idx].map(|b| b as u8),
                                target_yaw,
                                r.nav_detour_sign >= 0,
                            )
                        {
                            r.nav_whisker_yaw_u16 = steered;
                            r.nav_whisker_ticks = 10;
                            target_yaw = steered;
                            whisker_hit = true;
                        }
                    } else {
                        r.nav_whisker_ticks = 0;
                    }
                    let turn_cap = if detouring {
                        1_400
                    } else if wp.is_stair || wp.is_doorway {
                        1_080
                    } else {
                        920
                    };
                    let new_yaw = turn_towards_u16(agents.yaw_u16[agent_idx], target_yaw, turn_cap);
                    agents.yaw_u16[agent_idx] = new_yaw;
                    let base_speed = if r.goal == LiveActivityGoal::ToiletryRelief {
                        4_100
                    } else if r.is_takeout_runner
                        || matches!(
                            r.goal,
                            LiveActivityGoal::StreetPatrol
                                | LiveActivityGoal::KinSickCare
                                | LiveActivityGoal::GranaryRelief
                                | LiveActivityGoal::SleepingIndoors
                                | LiveActivityGoal::InnLodging
                        )
                    {
                        3_550
                    } else {
                        3_400
                    };
                    let speed = if intermediate {
                        base_speed
                    } else {
                        let slow_factor = dist_manh.clamp(920, 2_400);
                        (base_speed * slow_factor) / 2_400
                    };
                    let heading = if wp.is_stair { target_yaw } else { new_yaw };
                    let des_vx = (cos_bps(heading) * speed) / 10_000;
                    let mut des_vz = (sin_bps(heading) * speed) / 10_000;
                    // Wave-20 (`W20-4`): Keep non-bridge floor-0 steps strictly clear of the
                    // Bian Canal embankment (`z in 10_950..=20_450`) unless aligned on a real bridge!
                    if afloor == 0
                        && !wp.is_bridge
                        && let Some(sc) = scene
                    {
                        let next_x = ax + des_vx / 60;
                        let next_z = az + des_vz / 60;
                        if (10_950..=20_450).contains(&next_z) {
                            let on_bridge = sc
                                .bridges
                                .iter()
                                .any(|br| next_x >= br.min_x + 240 && next_x <= br.max_x - 240);
                            if !on_bridge
                                && ((az >= 15_500 && des_vz < 0) || (az < 15_500 && des_vz > 0))
                            {
                                des_vz = 0;
                            }
                        }
                    }
                    agents.vel_x_mm[agent_idx] =
                        (agents.vel_x_mm[agent_idx] * 58 + des_vx * 42) / 100;
                    let mut next_vz = (agents.vel_z_mm[agent_idx] * 58 + des_vz * 42) / 100;
                    if afloor == 0
                        && !wp.is_bridge
                        && let Some(sc) = scene
                    {
                        let step_x = ax + agents.vel_x_mm[agent_idx] / 60;
                        let step_z = az + next_vz / 60;
                        if (10_950..=20_450).contains(&step_z) {
                            let on_bridge = sc
                                .bridges
                                .iter()
                                .any(|br| step_x >= br.min_x + 240 && step_x <= br.max_x - 240);
                            if !on_bridge {
                                if az >= 15_500 && next_vz < 0 {
                                    next_vz = 240;
                                } else if az < 15_500 && next_vz > 0 {
                                    next_vz = -240;
                                }
                            }
                        }
                    }
                    agents.vel_z_mm[agent_idx] = next_vz;
                    agents.anim_state[agent_idx] = ANIM_WALK;
                    if whisker_hit {
                        self.nav_whisker_steers = self.nav_whisker_steers.saturating_add(1);
                        if let Some(nav) = npc_nav.as_deref_mut() {
                            nav.whisker_steers_total = nav.whisker_steers_total.saturating_add(1);
                        }
                    }
                }
            } else if (r.wp_idx as usize) < (r.wp_len as usize) {
                let (tx, tz) = r.waypoints[r.wp_idx as usize];
                let gx = tx - ax;
                let gz = tz - az;
                let dist_manh = gx.abs() + gz.abs();
                let intermediate = r.wp_idx + 1 < r.wp_len;
                let threshold = if intermediate && jianghu_world::qinghe::on_market(tx, tz) {
                    180
                } else {
                    950
                };
                let passing = intermediate
                    && entering_hongqiao(
                        (ax, az),
                        (tx, tz),
                        r.waypoints[usize::from(r.wp_idx) + 1],
                    );
                if dist_manh < threshold || passing {
                    r.wp_idx += 1;
                    r.commute_best_dist_mm = i32::MAX;
                    r.commute_stuck_ticks = 0;
                    if r.wp_idx >= r.wp_len {
                        // Arrived at venue! Execute concrete real-world mechanism & set dwell time.
                        agents.vel_x_mm[agent_idx] = (agents.vel_x_mm[agent_idx] * 60) / 100;
                        agents.vel_z_mm[agent_idx] = (agents.vel_z_mm[agent_idx] * 60) / 100;
                        agents.anim_state[agent_idx] = ANIM_IDLE;
                        self.on_arrive_venue_inner(
                            ri,
                            tick,
                            day,
                            (
                                ax,
                                agents.elevation_mm[agent_idx],
                                az,
                                agents.yaw_u16[agent_idx],
                                afloor,
                            ),
                            gastronomy,
                            rng,
                            supply_chain.as_deref_mut(),
                            sku_fx.as_deref_mut(),
                        );
                    }
                } else {
                    let target_yaw = atan2_u16(gz, gx);
                    // Smooth human turn rate (<= 360 deg/s peaceful cap — `MOT-02`, zero 1-tick snaps!)
                    let in_arcade = jianghu_world::qinghe::on_market(ax, az);
                    let new_yaw = turn_towards_u16(
                        agents.yaw_u16[agent_idx],
                        target_yaw,
                        if in_arcade { 1_080 } else { 700 },
                    );
                    agents.yaw_u16[agent_idx] = new_yaw;

                    // Natural arrival deceleration inside 2.4 m radius for graceful stop!
                    let base_speed = if r.is_takeout_runner
                        || matches!(
                            r.goal,
                            LiveActivityGoal::StreetPatrol
                                | LiveActivityGoal::KinSickCare
                                | LiveActivityGoal::GranaryRelief
                                | LiveActivityGoal::ToiletryRelief
                                | LiveActivityGoal::SleepingIndoors
                                | LiveActivityGoal::InnLodging
                        ) {
                        2_450
                    } else {
                        2_280
                    };
                    let slow_factor = dist_manh.clamp(850, 2_400);
                    let speed = (base_speed * slow_factor) / 2_400;
                    // Move along current smoothed facing so character walks smoothly into turns!
                    // Turn feet before building speed. A wide running arc around a
                    // ninety-degree waypoint would miss the alley by a metre.
                    let heading = if in_arcade { target_yaw } else { new_yaw };
                    let des_vx = (cos_bps(heading) * speed) / 10_000;
                    let des_vz = (sin_bps(heading) * speed) / 10_000;
                    agents.vel_x_mm[agent_idx] =
                        (agents.vel_x_mm[agent_idx] * 80 + des_vx * 20) / 100;
                    agents.vel_z_mm[agent_idx] =
                        (agents.vel_z_mm[agent_idx] * 80 + des_vz * 20) / 100;
                    agents.anim_state[agent_idx] = ANIM_WALK;
                }
            } else {
                // Dwelling peacefully at destination (eating, whisking tea, cooking, bathing, theater, chatting)
                r.dwell_ticks = r.dwell_ticks.saturating_sub(1);
                agents.vel_x_mm[agent_idx] = (agents.vel_x_mm[agent_idx] * 76) / 100;
                agents.vel_z_mm[agent_idx] = (agents.vel_z_mm[agent_idx] * 76) / 100;
                agents.anim_state[agent_idx] = ANIM_IDLE;
                agents.anim_phase[agent_idx] = agents.anim_phase[agent_idx].wrapping_add(260);
                // Active craft/kitchen/hearth/stage workers naturally shift facing smoothly
                if matches!(
                    r.goal,
                    LiveActivityGoal::CookingWok
                        | LiveActivityGoal::WhiskingTea
                        | LiveActivityGoal::WorkingCraft
                        | LiveActivityGoal::PerformingStage
                        | LiveActivityGoal::WatchingTheater
                        | LiveActivityGoal::PlayingMusic
                        | LiveActivityGoal::StreetPatrol
                        | LiveActivityGoal::CalligraphyPainting
                        | LiveActivityGoal::PlayingGoChess
                        | LiveActivityGoal::PeddlingWares
                ) && ((tick + ri as u64 * 19) % 180) < 6
                {
                    let step_shift =
                        if (((tick + ri as u64 * 19) / 180) + ri as u64).is_multiple_of(2) {
                            700u16
                        } else {
                            64_836u16 // -700 mod 65_536
                        };
                    agents.yaw_u16[agent_idx] = agents.yaw_u16[agent_idx].wrapping_add(step_shift);
                }

                // M67 Personal-space micro-separation for non-household neighbors standing < 860 mm apart
                if !matches!(
                    r.goal,
                    LiveActivityGoal::SleepingIndoors
                        | LiveActivityGoal::InnLodging
                        | LiveActivityGoal::ToiletryRelief
                ) {
                    let my_hh = r.household_id;
                    let mut push_x = 0i32;
                    let mut push_z = 0i32;
                    for (oj, &(ox, oz)) in pos_cache.iter().enumerate() {
                        if oj == ri || oj >= res_len {
                            continue;
                        }
                        if self.residents[oj].household_id == my_hh {
                            continue;
                        }
                        let dx = ax - ox;
                        let dz = az - oz;
                        let d2 = i64::from(dx) * i64::from(dx) + i64::from(dz) * i64::from(dz);
                        if d2 < 860 * 860 {
                            let (nx, nz) = if d2 < 25 {
                                let dir = if ri < oj { -1 } else { 1 };
                                (dir * 260, ((ri as i32 % 3) - 1) * 180)
                            } else {
                                (dx.clamp(-320, 320), dz.clamp(-320, 320))
                            };
                            push_x += nx;
                            push_z += nz;
                        }
                    }
                    if push_x != 0 || push_z != 0 {
                        // Never nudge a dwelling citizen into the canal band (`z in 10_800..20_600`)!
                        let next_z = az + (push_z / 30);
                        agents.vel_x_mm[agent_idx] += push_x.clamp(-420, 420);
                        if !(10_800..=20_600).contains(&next_z) {
                            agents.vel_z_mm[agent_idx] += push_z.clamp(-420, 420);
                        }
                    }
                }

                // N3: Sustained paired face-to-face `叉手礼` conversation windows (`90..=180` ticks)
                if self.residents[ri].converse_ticks > 0 {
                    self.residents[ri].converse_ticks -= 1;
                    if let Some(pid) = self.residents[ri].converse_partner {
                        let oj = usize::from(pid);
                        if oj < res_len
                            && !matches!(
                                self.residents[oj].goal,
                                LiveActivityGoal::SleepingIndoors
                                    | LiveActivityGoal::InnLodging
                                    | LiveActivityGoal::ToiletryRelief
                            )
                        {
                            let (ox, oz) = pos_cache[oj];
                            let pdx = ox - ax;
                            let pdz = oz - az;
                            let pd2 =
                                i64::from(pdx) * i64::from(pdx) + i64::from(pdz) * i64::from(pdz);
                            if pd2 > 400 * 400 && pd2 < 4_800 * 4_800 {
                                let face_yaw = atan2_u16(pdz, pdx);
                                agents.yaw_u16[agent_idx] =
                                    turn_towards_u16(agents.yaw_u16[agent_idx], face_yaw, 820);
                            }
                        }
                    }
                    if self.residents[ri].converse_ticks == 0 {
                        self.residents[ri].converse_partner = None;
                    }
                }

                // Opportunistic smooth neighbor face-to-face `叉手礼` social interaction with
                // Dunbar kinship & guild clustering + reciprocal partner reply!
                let r_goal = self.residents[ri].goal;
                let r_dwell = self.residents[ri].dwell_ticks;
                let r_chats = self.residents[ri].chats_done;
                let r_hh = self.residents[ri].household_id;
                let r_work = self.residents[ri].work_venue;
                if !matches!(
                    r_goal,
                    LiveActivityGoal::CookingWok
                        | LiveActivityGoal::SleepingIndoors
                        | LiveActivityGoal::InnLodging
                        | LiveActivityGoal::ToiletryRelief
                        | LiveActivityGoal::BathingWashing
                ) && (tick + ri as u64).is_multiple_of(30)
                {
                    // Prioritize household kin & same-guild peers (Dunbar inner rings!) before strangers
                    let mut best_partner: Option<(usize, i32, i32, u8)> = None;
                    for (oj, &(ox, oz)) in pos_cache.iter().enumerate() {
                        if oj == ri || oj >= res_len {
                            continue;
                        }
                        if self.residents[oj].is_confectioner()
                            || matches!(
                                self.residents[oj].goal,
                                LiveActivityGoal::SleepingIndoors
                                    | LiveActivityGoal::InnLodging
                                    | LiveActivityGoal::ToiletryRelief
                                    | LiveActivityGoal::BathingWashing
                            )
                        {
                            continue;
                        }
                        let dx = ox - ax;
                        let dz = oz - az;
                        let d2 = i64::from(dx) * i64::from(dx) + i64::from(dz) * i64::from(dz);
                        let same_hh = self.residents[oj].household_id == r_hh;
                        let same_guild = self.residents[oj].work_venue == r_work;
                        let max_r = if same_hh {
                            4_200i64
                        } else if same_guild {
                            3_400i64
                        } else {
                            2_500i64
                        };
                        if d2 > 550 * 550 && d2 < max_r * max_r {
                            let prio = if same_hh {
                                3u8
                            } else if same_guild {
                                2u8
                            } else {
                                1u8
                            };
                            if best_partner.is_none_or(|b| prio > b.3) {
                                best_partner = Some((oj, dx, dz, prio));
                            }
                        }
                    }
                    if let Some((oj, dx, dz, prio)) = best_partner {
                        let face_yaw = atan2_u16(dz, dx);
                        agents.yaw_u16[agent_idx] =
                            turn_towards_u16(agents.yaw_u16[agent_idx], face_yaw, 950);
                        // Arm a paired 90..=180 tick face-to-face conversation window if both are free & dwelling
                        if self.residents[ri].converse_ticks == 0
                            && self.residents[oj].converse_ticks == 0
                            && self.residents[oj].wp_idx >= self.residents[oj].wp_len
                        {
                            let win = 90 + ((ri as u16 * 37 + oj as u16 * 53 + (tick as u16)) % 91);
                            self.residents[ri].converse_partner = Some(oj as u8);
                            self.residents[ri].converse_ticks = win;
                            self.residents[oj].converse_partner = Some(ri as u8);
                            self.residents[oj].converse_ticks = win;
                        }
                        if r_dwell > 20 && r_chats < 999 {
                            let gossip = TOWN_GOSSIP_POOL
                                [(ri + oj + (tick as usize / 60)) % TOWN_GOSSIP_POOL.len()];
                            let weight_bump = if prio >= 3 { 2u8 } else { 1u8 };
                            {
                                let r = &mut self.residents[ri];
                                r.social_bps = r.social_bps.saturating_add(140).min(10_000);
                                r.stress_bps = r.stress_bps.saturating_sub(90);
                                r.chats_done = r.chats_done.saturating_add(1);
                                r.rumors_heard = r.rumors_heard.saturating_add(1);
                                r.latest_diary_zh = if prio >= 3 {
                                    format!("家亲寒暄：{}", gossip)
                                } else {
                                    format!("叉手寒暄：{}", gossip)
                                };
                            }
                            let idx_ab = ri * LIVING_RESIDENT_COUNT + oj;
                            self.social_adj[idx_ab] =
                                self.social_adj[idx_ab].saturating_add(weight_bump);
                            // Authentic Northern Song `叉手还礼` reciprocal greeting from partner!
                            if prio >= 2 || (tick + oj as u64).is_multiple_of(2) {
                                let idx_ba = oj * LIVING_RESIDENT_COUNT + ri;
                                self.social_adj[idx_ba] =
                                    self.social_adj[idx_ba].saturating_add(weight_bump);
                                let o = &mut self.residents[oj];
                                o.social_bps = o.social_bps.saturating_add(90).min(10_000);
                                o.chats_done = o.chats_done.saturating_add(1);
                            }
                            self.latest_gossip_zh = gossip;
                            self.total_rumors_spread += 1;
                            self.total_chashou_greetings_live += 1;
                        }
                    }
                }
            }

            // Wave-11 (`P2.1` / `RC-6.2`): Snap every dwelling `SleepingIndoors` / `InnLodging`
            // resident onto their real `PropKind::InnBed` mattress (`y_mm >= 570`, aligned yaw)
            // so zero residents ever lie on dining floorboards or clip bedroom partitions!
            snap_resident_onto_sleep_bed(&self.residents[ri], agents, scene);

            // Sync unified goal & carried prop onto `AgentStore` for client rendering!
            let g = self.residents[ri].goal;
            let p = self.residents[ri].carried_prop;
            agents.set_agent_activity(agent_idx, g, p);
        }
        // M68 / Wave-7 (`L7`) / Wave-8 (`ODY-S3` + `PARITY-1..2`) / Wave-10 (`M118`) / Wave-11 (`RC-5`)
        // Step all 132 culturally distinct regional citizens with outer whiskers & active-region SKU FX cues.
        let outer_whiskers = step_regional_citizens_with_fx(
            tick,
            &mut self.regional_citizens,
            shichen_idx,
            self.weather,
            active_region,
            party,
            scene,
            sku_fx,
        );
        self.nav_whisker_steers = self.nav_whisker_steers.saturating_add(outer_whiskers);
    }

    /// Post-step M102 cutaway wall/prop avoidance, ground height sync, and warhorse/hero lateral
    /// parting for outer macro-city `RegionalCitizenLive` cohorts (leaving Lin'an West Lake untouched).
    #[allow(clippy::too_many_arguments)]
    pub fn constrain_outer_citizens_with_scene(
        &mut self,
        scene: &jianghu_world::SettlementScene,
        hero_region: WorldRegionId,
        hero_x_mm: i32,
        hero_z_mm: i32,
        hero_vx_mm: i32,
        hero_vz_mm: i32,
        hero_mounted: bool,
    ) {
        let hero_spd = crate::aegis_crowd::isqrt_u64(
            (i64::from(hero_vx_mm) * i64::from(hero_vx_mm)
                + i64::from(hero_vz_mm) * i64::from(hero_vz_mm)) as u64,
        ) as i32;
        let detect_r = if hero_mounted { 8_000 } else { 3_000 };
        let safe_lat = if hero_mounted { 1_750 } else { 1_050 };

        // Wave-10 (`M118`): Zero-heap snapshot of outer 18-city citizens (strictly excluding
        // `LinanWestLake`) for deterministic same-region peer-to-peer separation & right-hand yield!
        const MAX_OUTER_PEERS: usize = 160;
        let mut peer_snap = [(WorldRegionId::QingheTown, 0i32, 0i32); MAX_OUTER_PEERS];
        let peer_len = self.regional_citizens.len().min(MAX_OUTER_PEERS);
        for (idx, c) in self.regional_citizens.iter().take(peer_len).enumerate() {
            peer_snap[idx] = (c.region, c.x_mm, c.z_mm);
        }

        for (ci, c) in self.regional_citizens.iter_mut().enumerate() {
            let is_linan = c.region == WorldRegionId::LinanWestLake;
            // 1. Peer-to-peer positional separation + Y-up right-hand passing bias (water/walkable-guarded!)
            let mut sep_x = 0i32;
            let mut sep_z = 0i32;
            let mut hard_sep_x = 0i32;
            let mut hard_sep_z = 0i32;
            for (oj, &(oreg, ox, oz)) in peer_snap.iter().take(peer_len).enumerate() {
                if oj == ci || oreg != c.region {
                    continue;
                }
                let rx = c.x_mm - ox;
                let rz = c.z_mm - oz;
                let d2 = i64::from(rx) * i64::from(rx) + i64::from(rz) * i64::from(rz);
                if d2 < 680 * 680 {
                    if d2 == 0 {
                        let sign = if ci < oj { -1 } else { 1 };
                        hard_sep_x += sign * 350;
                    } else {
                        let dist = crate::aegis_crowd::isqrt_u64(d2 as u64).max(1) as i64;
                        let need = (690 - dist) / 2 + 2;
                        hard_sep_x += (i64::from(rx) * need / dist) as i32;
                        hard_sep_z += (i64::from(rz) * need / dist) as i32;
                    }
                } else if !is_linan && d2 < 780 * 780 {
                    let dist = crate::aegis_crowd::isqrt_u64(d2 as u64).max(1) as i64;
                    let push = ((780 - dist) * 26 / 780).clamp(4, 24);
                    // Radial separation + gentle Y-up right-hand tangent `(+rz, -rx) * 0.35`
                    sep_x +=
                        ((i64::from(rx) * push + (i64::from(rz) * push * 35) / 100) / dist) as i32;
                    sep_z +=
                        ((i64::from(rz) * push - (i64::from(rx) * push * 35) / 100) / dist) as i32;
                }
            }
            let total_dx = if hard_sep_x != 0 || hard_sep_z != 0 {
                hard_sep_x.clamp(-360, 360)
            } else {
                sep_x.clamp(-26, 26)
            };
            let total_dz = if hard_sep_x != 0 || hard_sep_z != 0 {
                hard_sep_z.clamp(-360, 360)
            } else {
                sep_z.clamp(-26, 26)
            };
            if total_dx != 0 || total_dz != 0 {
                let cx = c.x_mm + total_dx;
                let cz = c.z_mm + total_dz;
                let safe = if is_linan {
                    jianghu_world::linan::walkable(cx, cz, jianghu_world::linan::BODY)
                } else {
                    !segment_hits_outer_water(c.x_mm, c.z_mm, cx, cz, OUTER_WATER_CLEARANCE_MM)
                };
                if safe {
                    c.x_mm = cx;
                    c.z_mm = cz;
                    self.nav_rvo_yields = self.nav_rvo_yields.saturating_add(1);
                }
            }
            if is_linan {
                // Hard Hero-vs-Lin'an-citizen capsule separation (`>= 740 mm`) strictly validated
                // against `linan::walkable` so West Lake citizens NEVER overlap Hero or enter water!
                if c.region == hero_region {
                    let rx = c.x_mm - hero_x_mm;
                    let rz = c.z_mm - hero_z_mm;
                    let d2 = i64::from(rx) * i64::from(rx) + i64::from(rz) * i64::from(rz);
                    if d2 < 740 * 740 {
                        let (nx, nz) = if d2 == 0 {
                            (c.x_mm + 760, c.z_mm)
                        } else {
                            let dist = crate::aegis_crowd::isqrt_u64(d2 as u64).max(1) as i64;
                            let need = 760 - dist;
                            (
                                c.x_mm + (i64::from(rx) * need / dist) as i32,
                                c.z_mm + (i64::from(rz) * need / dist) as i32,
                            )
                        };
                        if jianghu_world::linan::walkable(nx, nz, jianghu_world::linan::BODY) {
                            c.x_mm = nx;
                            c.z_mm = nz;
                        }
                    }
                }
                continue;
            }
            // 2. Hero / warhorse lateral parting (walking, jogging, sprinting & mounted!) + hard 740 mm separation!
            if c.region == hero_region && (hero_mounted || hero_spd >= 150) {
                let rx = c.x_mm - hero_x_mm;
                let rz = c.z_mm - hero_z_mm;
                let d2 = i64::from(rx) * i64::from(rx) + i64::from(rz) * i64::from(rz);
                if d2 > 0 && d2 <= i64::from(detect_r) * i64::from(detect_r) {
                    let (fx_bps, fz_bps) = if hero_spd >= 150 {
                        (
                            (hero_vx_mm * 10_000) / hero_spd.max(1),
                            (hero_vz_mm * 10_000) / hero_spd.max(1),
                        )
                    } else {
                        (0, 10_000)
                    };
                    let ahead = ((i64::from(rx) * i64::from(fx_bps)
                        + i64::from(rz) * i64::from(fz_bps))
                        / 10_000) as i32;
                    let px_bps = -fz_bps;
                    let pz_bps = fx_bps;
                    let lat = ((i64::from(rx) * i64::from(px_bps)
                        + i64::from(rz) * i64::from(pz_bps))
                        / 10_000) as i32;
                    if ahead >= -800 && lat.abs() < safe_lat {
                        let pref_side = if lat >= 0 { 1 } else { -1 };
                        let step = if hero_mounted { 48 } else { 32 };
                        let try_flank = |s: i32| -> Option<(i32, i32)> {
                            let nx = c.x_mm + (px_bps * s * step) / 10_000;
                            let nz = c.z_mm + (pz_bps * s * step) / 10_000;
                            if !segment_hits_outer_water(
                                c.x_mm,
                                c.z_mm,
                                nx,
                                nz,
                                OUTER_WATER_CLEARANCE_MM,
                            ) {
                                Some((nx, nz))
                            } else {
                                None
                            }
                        };
                        if let Some((nx, nz)) =
                            try_flank(pref_side).or_else(|| try_flank(-pref_side))
                        {
                            let step_yaw = atan2_u16(nz - c.z_mm, nx - c.x_mm);
                            c.yaw_u16 = turn_towards_u16(c.yaw_u16, step_yaw, 920);
                            c.x_mm = nx;
                            c.z_mm = nz;
                        }
                    }
                }
            }
            // Hard Hero-vs-RegionalCitizen solid capsule separation (`>= 740 mm`) even when Hero stands still!
            if c.region == hero_region {
                let rx = c.x_mm - hero_x_mm;
                let rz = c.z_mm - hero_z_mm;
                let d2 = i64::from(rx) * i64::from(rx) + i64::from(rz) * i64::from(rz);
                if d2 < 740 * 740 {
                    let (nx, nz) = if d2 == 0 {
                        (c.x_mm + 760, c.z_mm)
                    } else {
                        let dist = crate::aegis_crowd::isqrt_u64(d2 as u64).max(1) as i64;
                        let need = 760 - dist;
                        (
                            c.x_mm + (i64::from(rx) * need / dist) as i32,
                            c.z_mm + (i64::from(rz) * need / dist) as i32,
                        )
                    };
                    if !segment_hits_outer_water(c.x_mm, c.z_mm, nx, nz, OUTER_WATER_CLEARANCE_MM) {
                        c.x_mm = nx;
                        c.z_mm = nz;
                    }
                }
            }
            let pre_x = c.x_mm;
            let pre_z = c.z_mm;
            let mut body = CharacterBody {
                x_mm: c.x_mm,
                z_mm: c.z_mm,
                elevation_mm: c.y_mm,
                yaw_u16: c.yaw_u16,
                radius_mm: 360,
                ..Default::default()
            };
            let intent = CharacterMoveIntent {
                allow_smooth_door: true,
                enforce_water_guard: true,
                enforce_building_exclusion: true,
                position_pre_integrated: true,
                outer_region: Some(c.region),
                update_locomotion_gait: false,
                ..Default::default()
            };
            let _ = step_character_body(&mut body, intent, scene, (pre_x, pre_z));
            c.x_mm = body.x_mm;
            c.z_mm = body.z_mm;
            c.y_mm = body.elevation_mm;
            c.is_indoors = body.is_indoors;
            if (c.x_mm, c.z_mm) != (pre_x, pre_z) {
                let slide_yaw = atan2_u16(c.z_mm - pre_z, c.x_mm - pre_x);
                c.yaw_u16 = turn_towards_u16(c.yaw_u16, slide_yaw, 720);
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn assign_next_real_world_goal_inner(
        &mut self,
        ri: usize,
        (ax, az, afloor): (i32, i32, u8),
        shichen_idx: u8,
        day: u16,
        household_has_ill_kin: bool,
        gastronomy: &mut GastronomyState,
        rng: &mut RngService,
        supply_chain: Option<&SupplyChainState>,
        npc_nav: Option<&mut NpcNavSystem>,
        scene: Option<&SettlementScene>,
    ) {
        let r = &mut self.residents[ri];
        // Wave-8 (`ODY-S2`): Always clear stale dwell & commute-stuck counters on any new goal!
        r.dwell_ticks = 0;
        r.commute_stuck_ticks = 0;
        r.commute_best_dist_mm = i32::MAX;

        // 1. Takeout Runner (`食盒外卖跑堂`): Continuous real-world loop picking up warm lacquer
        //    `朱漆食盒` at `清河酒楼` and carrying them across `清河虹桥` to `栖霞书院` / `建盏茶坊` / `州桥夜市`!
        if r.is_takeout_runner {
            if matches!(shichen_idx, 9..=11) {
                r.goal = LiveActivityGoal::SleepingIndoors;
                r.carried_prop = CarriedPropKind::None;
                r.status_zh = "跑堂归宅安寝";
                plan_route_3d_with_scene(r, ax, az, afloor, r.home_venue, npc_nav, scene);
                return;
            }
            if r.needs_handwash {
                r.goal = LiveActivityGoal::FetchingWater;
                r.carried_prop = CarriedPropKind::WaterBucketYoke;
                r.status_zh = "净房井台洗手";
                let well = if matches!(
                    r.target_venue,
                    TownVenue::LatrineNorth | TownVenue::LatrineSouth
                ) {
                    r.target_venue
                } else if az > 15_500 {
                    TownVenue::LatrineSouth
                } else {
                    TownVenue::TownWell
                };
                plan_route_3d_with_scene(r, ax, az, afloor, well, npc_nav, scene);
                return;
            }
            if r.bladder_bps >= 8_800 {
                let latrine = choose_latrine_for_position(az, supply_chain);
                r.goal = LiveActivityGoal::ToiletryRelief;
                r.carried_prop = CarriedPropKind::None;
                r.status_zh = "赴净房如厕";
                plan_route_3d_with_scene(r, ax, az, afloor, latrine, npc_nav, scene);
                return;
            }
            let next_venue = if r.target_venue == TownVenue::QingheWinehouse {
                self.active_takeout_leg = (self.active_takeout_leg + 1) % 3;
                r.carried_prop = CarriedPropKind::LacquerFoodBox;
                r.status_zh = "提樊楼朱漆食盒送外卖";
                match self.active_takeout_leg {
                    0 => TownVenue::QixiaAcademy,
                    1 => TownVenue::JianzhanTeaHouse,
                    _ => TownVenue::ZhouqiaoNightMarket,
                }
            } else {
                r.carried_prop = CarriedPropKind::LacquerFoodBox;
                r.status_zh = "回清河酒楼取热菜食盒";
                TownVenue::QingheWinehouse
            };
            r.goal = LiveActivityGoal::DeliveringTakeout;
            plan_route_3d_with_scene(r, ax, az, afloor, next_venue, npc_nav, scene);
            return;
        }

        // 2. Night Watchman nocturnal reversal: patrols 酉–寅时 with lantern & gong, sleeps indoors 辰–未时!
        if r.is_nocturnal {
            if matches!(shichen_idx, 1..=4) {
                r.goal = LiveActivityGoal::SleepingIndoors;
                r.carried_prop = CarriedPropKind::None;
                r.status_zh = "更夫昼寝养神";
                plan_route_3d_with_scene(r, ax, az, afloor, r.home_venue, npc_nav, scene);
            } else if r.needs_handwash {
                r.goal = LiveActivityGoal::FetchingWater;
                r.carried_prop = CarriedPropKind::WaterBucketYoke;
                r.status_zh = "更夫井台净手";
                let well = if matches!(
                    r.target_venue,
                    TownVenue::LatrineNorth | TownVenue::LatrineSouth
                ) {
                    r.target_venue
                } else if az > 15_500 {
                    TownVenue::LatrineSouth
                } else {
                    TownVenue::TownWell
                };
                plan_route_3d_with_scene(r, ax, az, afloor, well, npc_nav, scene);
            } else if r.bladder_bps >= 7_600 {
                let latrine = choose_latrine_for_position(az, supply_chain);
                r.goal = LiveActivityGoal::ToiletryRelief;
                r.carried_prop = CarriedPropKind::None;
                r.status_zh = "更夫赴净房如厕";
                plan_route_3d_with_scene(r, ax, az, afloor, latrine, npc_nav, scene);
            } else {
                r.goal = LiveActivityGoal::StreetPatrol;
                r.carried_prop = CarriedPropKind::WatchmanLanternGong;
                r.status_zh = "提灯敲梆巡清河街";
                let next = match r.target_venue {
                    TownVenue::HongqiaoBridgeN => TownVenue::HongqiaoBridgeS,
                    TownVenue::HongqiaoBridgeS => TownVenue::ZhouqiaoNightMarket,
                    TownVenue::ZhouqiaoNightMarket => TownVenue::QingheWinehouse,
                    _ => TownVenue::HongqiaoBridgeN,
                };
                plan_route_3d_with_scene(r, ax, az, afloor, next, npc_nav, scene);
            }
            return;
        }

        // 3. Complete L1–L6 homeostatic overrides + Song public welfare (`常平仓/居养院`) + kin
        //    sick-care + weather sheltering + sanitation/bathhouse + 13-thinker leisure & craft!
        let weather = self.weather;
        let is_early_rural = matches!(
            r.work_venue,
            TownVenue::WestGrainField | TownVenue::SouthFisheryPier
        );
        let bath_ready = supply_chain.map_or(r.copper_wen >= 12, |sc| {
            r.copper_wen >= sc.bathhouse.bath_fee_wen
                && sc.bathhouse.charcoal_units >= 1
                && sc.bathhouse.water_units >= 2
                && sc.bathhouse.soapberry_units >= 1
        });
        let pantry_has_supper = supply_chain.is_none_or(|sc| {
            let slot = &sc.pantries.slots[(r.household_id as usize) % sc.pantries.slots.len()];
            slot.grain_units > 0 && slot.fuel_units > 0
        });

        let (goal, dest, status, prop) = if matches!(shichen_idx, 9..=11)
            || (shichen_idx == 8 && (is_early_rural || ri.is_multiple_of(2)))
            || r.fatigue_bps >= 8_400
        {
            if r.home_venue == TownVenue::WinehouseInn2F {
                (
                    LiveActivityGoal::InnLodging,
                    TownVenue::WinehouseInn2F,
                    "登楼赴客栈卧房投宿",
                    CarriedPropKind::None,
                )
            } else {
                (
                    LiveActivityGoal::SleepingIndoors,
                    r.home_venue,
                    "归安居坊民居安寝",
                    CarriedPropKind::None,
                )
            }
        } else if r.copper_wen < 30 && r.hunger_bps >= 7_200 {
            // M67 Song Public Welfare Floor (`常平仓 / 居养院`): destitute hungry citizen walks to
            // Six Doors / Granary relief station for conserved emergency grain ration!
            (
                LiveActivityGoal::GranaryRelief,
                TownVenue::SixDoorsPost,
                "赴常平仓领济困平价粮",
                CarriedPropKind::MarketBasket,
            )
        } else if r.health_bps < 7_400 {
            // Genuine real-world illness/fatigue triage -> detour to `回春堂药坊`!
            (
                LiveActivityGoal::ClinicTreatment,
                TownVenue::ApothecaryHall,
                "赴回春堂问诊抓药",
                CarriedPropKind::HerbSatchel,
            )
        } else if household_has_ill_kin && r.health_bps >= 8_000 && !r.is_culinary_guild {
            // M67 Anthropological Kinship Care: healthy kin member fetches medicine for ill relative!
            (
                LiveActivityGoal::KinSickCare,
                TownVenue::ApothecaryHall,
                "替家中病亲赴回春堂抓药",
                CarriedPropKind::HerbSatchel,
            )
        } else if weather == AmbientWeather::LightRain && !r.is_culinary_guild {
            // Weather-reactive rain sheltering under winehouse / teahouse / theater eaves!
            let shelter = match ri % 3 {
                0 => TownVenue::QingheWinehouse,
                1 => TownVenue::JianzhanTeaHouse,
                _ => r.home_venue,
            };
            (
                LiveActivityGoal::RainSheltering,
                shelter,
                "微雨入檐下避雨",
                CarriedPropKind::None,
            )
        } else if r.needs_handwash {
            // Strict post-latrine hygiene follow-up (`L3`): wash hands right at the latrine well!
            let well = if matches!(
                r.target_venue,
                TownVenue::LatrineNorth | TownVenue::LatrineSouth
            ) {
                r.target_venue
            } else if az > 15_500 {
                TownVenue::LatrineSouth
            } else {
                TownVenue::TownWell
            };
            (
                LiveActivityGoal::FetchingWater,
                well,
                "如厕毕于井台净手",
                CarriedPropKind::WaterBucketYoke,
            )
        } else if r.bladder_bps >= 8_000 {
            // Strict privacy-screened public latrine relief (`L3`, zero street relief; same-bank parity!)
            let latrine = choose_latrine_for_position(az, supply_chain);
            (
                LiveActivityGoal::ToiletryRelief,
                latrine,
                "赴净房隐私隔间如厕",
                CarriedPropKind::None,
            )
        } else if shichen_idx == 6 && !r.is_culinary_guild {
            // M67 / L2 Household Evening Commensality (`酉时 · 阖家晚膳`): strictly pantry-backed!
            if pantry_has_supper {
                (
                    LiveActivityGoal::HouseholdSupper,
                    r.home_venue,
                    "酉时归宅阖家晚膳",
                    CarriedPropKind::MarketBasket,
                )
            } else {
                (
                    LiveActivityGoal::MarketShopping,
                    TownVenue::DawnBiscuitStall,
                    "家厨缺粮先赴市集采买",
                    CarriedPropKind::MarketBasket,
                )
            }
        } else if (!r.is_culinary_guild && r.hygiene_bps < 3_800 && !matches!(shichen_idx, 8))
            || (r.is_culinary_guild
                && ((r.hygiene_bps < 3_800 && shichen_idx == 7) || r.hygiene_bps < 3_200))
        {
            // Real Song public bathhouse (`清泉混堂`) or free well-washing (`L3`/`ODY-S4`)!
            if bath_ready {
                (
                    LiveActivityGoal::BathingWashing,
                    TownVenue::PublicBathhouse,
                    "赴清泉混堂热水沐浴",
                    CarriedPropKind::None,
                )
            } else {
                (
                    LiveActivityGoal::FetchingWater,
                    TownVenue::TownWell,
                    "赴井台汲水浣洗",
                    CarriedPropKind::WaterBucketYoke,
                )
            }
        } else if shichen_idx == 0
            && (!r.is_culinary_guild || ri.is_multiple_of(3))
            && !(r.hunger_bps < 4_800 && r.leisure_bps >= 5_800)
        {
            // Wave-20 (`#1217`): Residents waking up at home eat home-cooked `灶房` porridge from
            // their stocked household pantry (`0 m` morning commute!), while others visit `晓市炊饼摊`/`清河酒楼`!
            let (hx, hz) =
                VenueSlotRing::slot_pos_mm_with_scene(r.home_venue, r.resident_id, scene);
            let at_home_now =
                r.target_venue == r.home_venue || (ax - hx).abs() + (az - hz).abs() < 14_000;
            if at_home_now && !r.is_culinary_guild && pantry_has_supper && !ri.is_multiple_of(2) {
                (
                    LiveActivityGoal::DawnBreakfast,
                    r.home_venue,
                    "家宅灶房热粥早膳",
                    CarriedPropKind::None,
                )
            } else {
                let food_venue = if (ri / 2).is_multiple_of(2) {
                    TownVenue::DawnBiscuitStall
                } else {
                    TownVenue::QingheWinehouse
                };
                (
                    LiveActivityGoal::DawnBreakfast,
                    food_venue,
                    "晓市用早膳",
                    CarriedPropKind::None,
                )
            }
        } else if r.hunger_bps
            >= if matches!(shichen_idx, 1 | 2 | 4 | 5) && !r.is_culinary_guild {
                7_800
            } else {
                7_200
            }
        {
            let food_venue = if shichen_idx <= 1 {
                TownVenue::DawnBiscuitStall
            } else if shichen_idx >= 7 {
                TownVenue::ZhouqiaoNightMarket
            } else {
                TownVenue::QingheWinehouse
            };
            let g = if shichen_idx <= 1 {
                LiveActivityGoal::DawnBreakfast
            } else if shichen_idx >= 7 {
                LiveActivityGoal::NightMarketDining
            } else {
                LiveActivityGoal::MiddayDining
            };
            (g, food_venue, "赴食肆用膳", CarriedPropKind::None)
        } else if r.thirst_bps >= 8_200
            || (shichen_idx == 2 && r.work_venue == TownVenue::JianzhanTeaHouse)
        {
            if r.work_venue == TownVenue::JianzhanTeaHouse {
                (
                    LiveActivityGoal::WhiskingTea,
                    TownVenue::JianzhanTeaHouse,
                    "建盏茶坊品七汤点茶",
                    CarriedPropKind::TeaTray,
                )
            } else if r.copper_wen < 24
                || (matches!(shichen_idx, 1 | 2 | 4 | 5) && ri.is_multiple_of(2))
            {
                let well = if az >= 15_500 {
                    TownVenue::LatrineSouth
                } else {
                    TownVenue::TownWell
                };
                (
                    LiveActivityGoal::FetchingWater,
                    well,
                    "井台饮清泉解渴",
                    CarriedPropKind::WaterBucketYoke,
                )
            } else {
                (
                    LiveActivityGoal::TeaContestSocial,
                    TownVenue::JianzhanTeaHouse,
                    "建盏茶坊品七汤点茶",
                    CarriedPropKind::TeaTray,
                )
            }
        } else if shichen_idx == 3 && !ri.is_multiple_of(4) {
            if r.is_culinary_guild && r.work_venue == TownVenue::QingheWinehouse {
                (
                    LiveActivityGoal::CookingWok,
                    TownVenue::QingheWinehouse,
                    "午市猛火烹珍馐",
                    CarriedPropKind::None,
                )
            } else if r.work_venue == TownVenue::JianzhanTeaHouse {
                (
                    LiveActivityGoal::WhiskingTea,
                    TownVenue::JianzhanTeaHouse,
                    "午市点茶迎客",
                    CarriedPropKind::TeaTray,
                )
            } else {
                (
                    LiveActivityGoal::MiddayDining,
                    if ri.is_multiple_of(3) {
                        TownVenue::DawnBiscuitStall
                    } else {
                        TownVenue::QingheWinehouse
                    },
                    "酒楼雅聚午膳",
                    CarriedPropKind::None,
                )
            }
        } else if shichen_idx >= 7 {
            // Evening `清河瓦舍 · 勾栏戏台` & `州桥夜市` steered by 13-thinker `desiring_chosen` (`L6`),
            // tapering calmly toward home/neighbors in `shichen 8` so citizens aren't 120 m away at bedtime!
            if r.work_venue == TownVenue::WaziTheater {
                if ri == 35 {
                    (
                        LiveActivityGoal::PlayingMusic,
                        TownVenue::WaziTheater,
                        "清河瓦舍登台抚琵琶奏乐",
                        CarriedPropKind::PipaGuqinCase,
                    )
                } else {
                    (
                        LiveActivityGoal::PerformingStage,
                        TownVenue::WaziTheater,
                        "登清河瓦舍勾栏戏台演艺",
                        CarriedPropKind::None,
                    )
                }
            } else if shichen_idx == 8 {
                let south_now = az >= 15_500;
                match ri % 4 {
                    1 if (south_now || self.total_theater_visits_live == 0)
                        && r.copper_wen >= 14 =>
                    {
                        (
                            LiveActivityGoal::WatchingTheater,
                            TownVenue::WaziTheater,
                            "赴勾栏瓦舍购票听戏",
                            CarriedPropKind::ScholarFoldingFan,
                        )
                    }
                    1 => (
                        LiveActivityGoal::TeaContestSocial,
                        TownVenue::JianzhanTeaHouse,
                        "建盏茶坊晚茶雅集",
                        CarriedPropKind::TeaTray,
                    ),
                    3 if south_now => (
                        LiveActivityGoal::CalligraphyPainting,
                        TownVenue::QixiaAcademy,
                        "栖霞书院夜灯挥毫",
                        CarriedPropKind::CalligraphyScrollTube,
                    ),
                    3 => (
                        LiveActivityGoal::NightMarketDining,
                        TownVenue::ZhouqiaoNightMarket,
                        "州桥夜市晚间尝鲜",
                        CarriedPropKind::MarketBasket,
                    ),
                    _ => (
                        LiveActivityGoal::BrowsingNightMarket,
                        TownVenue::ZhouqiaoNightMarket,
                        "州桥夜市游逛赏灯市",
                        CarriedPropKind::PorcelainVaseCrate,
                    ),
                }
            } else {
                let south_now = az >= 15_500;
                let rec = crate::desiring_living::CompactSongResident::recommend_discretionary_goal_contextual(
                    crate::desiring_living::SongDesiringDecision {
                        chosen: r.desiring_chosen,
                        driver: crate::desiring_living::PsychicDriverKind::SpinozaHegelConatus,
                        winning_score_bps: 0,
                        vetoed_count: 0,
                        conjunctive_joy_bps: 0,
                        commonsense_valid: true,
                    },
                    r.leisure_bps,
                    r.hygiene_bps,
                    r.apparel_wear_bps,
                    r.has_winter_cloak,
                    r.has_summer_gauze,
                    weather,
                    shichen_idx,
                    r.resident_id,
                );
                match rec {
                    LiveActivityGoal::WatchingTheater
                        if r.copper_wen >= 14
                            && (south_now
                                || self.total_theater_visits_live == 0
                                || ri % 4 == 1) =>
                    {
                        (
                            LiveActivityGoal::WatchingTheater,
                            TownVenue::WaziTheater,
                            "赴勾栏瓦舍购票听戏",
                            CarriedPropKind::None,
                        )
                    }
                    LiveActivityGoal::WatchingTheater => (
                        LiveActivityGoal::TeaContestSocial,
                        TownVenue::JianzhanTeaHouse,
                        "建盏茶坊晚间斗茶雅集",
                        CarriedPropKind::TeaTray,
                    ),
                    LiveActivityGoal::ApparelPurchase
                        if r.copper_wen >= crate::character_kernel::CIVIC_WORK_TUNIC_WEN =>
                    {
                        (
                            LiveActivityGoal::ApparelPurchase,
                            TownVenue::TextileWorkshop,
                            if weather == AmbientWeather::SummerHeat {
                                "赴锦绣布庄置办蝉翼暑纱衣"
                            } else {
                                "赴锦绣布庄置办新衣寒氅"
                            },
                            CarriedPropKind::ClothBoltRoll,
                        )
                    }
                    LiveActivityGoal::BathingWashing if bath_ready && r.hygiene_bps < 4_800 => (
                        LiveActivityGoal::BathingWashing,
                        TownVenue::PublicBathhouse,
                        "晚间赴清泉混堂解乏沐浴",
                        CarriedPropKind::None,
                    ),
                    LiveActivityGoal::TempleWorship => (
                        LiveActivityGoal::TempleWorship,
                        TownVenue::ShrineTemple,
                        "赴西竹古刹焚香静心",
                        CarriedPropKind::IncenseBrazierTray,
                    ),
                    LiveActivityGoal::PlayingGoChess => (
                        LiveActivityGoal::PlayingGoChess,
                        TownVenue::JianzhanTeaHouse,
                        "茶坊雅座手谈对弈",
                        CarriedPropKind::ScholarFoldingFan,
                    ),
                    LiveActivityGoal::CalligraphyPainting
                        if south_now || r.work_venue == TownVenue::QixiaAcademy =>
                    {
                        (
                            LiveActivityGoal::CalligraphyPainting,
                            TownVenue::QixiaAcademy,
                            "栖霞书院挥毫丹青",
                            CarriedPropKind::CalligraphyScrollTube,
                        )
                    }
                    LiveActivityGoal::PlayingMusic if south_now => (
                        LiveActivityGoal::PlayingMusic,
                        TownVenue::WaziTheater,
                        "瓦舍丝竹雅集奏乐",
                        CarriedPropKind::PipaGuqinCase,
                    ),
                    LiveActivityGoal::BrowsingNightMarket => (
                        LiveActivityGoal::BrowsingNightMarket,
                        TownVenue::ZhouqiaoNightMarket,
                        "州桥夜市游逛赏百货",
                        CarriedPropKind::PorcelainVaseCrate,
                    ),
                    LiveActivityGoal::SummerCoolDrink => (
                        LiveActivityGoal::SummerCoolDrink,
                        TownVenue::JianzhanTeaHouse,
                        "夏夜品冰饮摇扇消暑",
                        CarriedPropKind::ScholarFoldingFan,
                    ),
                    LiveActivityGoal::WinterHearthWarm => (
                        LiveActivityGoal::WinterHearthWarm,
                        TownVenue::QingheWinehouse,
                        "寒夜围炉温茗御风",
                        CarriedPropKind::TeaTray,
                    ),
                    _ => {
                        let (g, dest, prop) = match ri % 5 {
                            0 => (
                                LiveActivityGoal::TeaContestSocial,
                                TownVenue::JianzhanTeaHouse,
                                CarriedPropKind::TeaTray,
                            ),
                            1 if r.copper_wen >= 14 => (
                                LiveActivityGoal::WatchingTheater,
                                TownVenue::WaziTheater,
                                CarriedPropKind::ScholarFoldingFan,
                            ),
                            2 if south_now => (
                                LiveActivityGoal::CalligraphyPainting,
                                TownVenue::QixiaAcademy,
                                CarriedPropKind::CalligraphyScrollTube,
                            ),
                            3 => (
                                LiveActivityGoal::BrowsingNightMarket,
                                TownVenue::ZhouqiaoNightMarket,
                                CarriedPropKind::PorcelainVaseCrate,
                            ),
                            _ => (
                                LiveActivityGoal::NightMarketDining,
                                TownVenue::ZhouqiaoNightMarket,
                                CarriedPropKind::MarketBasket,
                            ),
                        };
                        (g, dest, g.label_zh(), prop)
                    }
                }
            }
        } else {
            // Prime daytime industry / workshop / culinary craft (`辰巳未申`) + 13-thinker discretionary & hobby slots!
            // Wave-20 (`W20-4`): Keep production/craft specialists committed to their workshop shifts
            // during prime open hours (`shichen 1, 2, 4, 5`) unless urgent need or genuine high boredom,
            // raising daytime staffing >= 55% and cutting commute churn <= 28%!
            let is_production_worker = matches!(
                r.work_venue,
                TownVenue::WestGrainField
                    | TownVenue::WatermillGranary
                    | TownVenue::SouthFisheryPier
                    | TownVenue::IronSmithy
                    | TownVenue::ApothecaryHall
                    | TownVenue::TextileWorkshop
                    | TownVenue::PublicBathhouse
                    | TownVenue::LatrineNorth
                    | TownVenue::ShrineTemple
                    | TownVenue::CanalWharf
                    | TownVenue::BeishanBrewery
                    | TownVenue::WinehouseInn2F
            );
            let prime_shift = matches!(shichen_idx, 1 | 2 | 4 | 5);
            let phase_mix = (ri + shichen_idx as usize) % 12;
            let g = if r.work_venue == TownVenue::QingheWinehouse && r.is_culinary_guild {
                LiveActivityGoal::CookingWok
            } else if r.work_venue == TownVenue::JianzhanTeaHouse && r.is_culinary_guild {
                LiveActivityGoal::WhiskingTea
            } else if r.work_venue == TownVenue::SixDoorsPost {
                if prime_shift {
                    LiveActivityGoal::WorkingCraft
                } else {
                    LiveActivityGoal::StreetPatrol
                }
            } else if ri == 38 {
                LiveActivityGoal::PeddlingWares
            } else if ri == 35 {
                LiveActivityGoal::PlayingMusic
            } else if ri == 34 && shichen_idx <= 1 {
                LiveActivityGoal::MonasticSutra
            } else if r.work_venue == TownVenue::WaziTheater {
                LiveActivityGoal::PerformingStage
            } else if (weather == AmbientWeather::CrispColdWind
                && !r.has_winter_cloak
                && r.copper_wen >= crate::character_kernel::CIVIC_WINTER_CLOAK_WEN)
                || (weather == AmbientWeather::SummerHeat
                    && !r.has_summer_gauze
                    && r.copper_wen >= crate::character_kernel::CIVIC_SUMMER_GAUZE_WEN)
            {
                LiveActivityGoal::ApparelPurchase
            } else if !r.is_culinary_guild
                && !is_production_worker
                && weather == AmbientWeather::SummerHeat
                && (r.thirst_bps >= 5_600 || ri % 4 == 1)
            {
                LiveActivityGoal::SummerCoolDrink
            } else if !r.is_culinary_guild
                && !is_production_worker
                && weather == AmbientWeather::CrispColdWind
                && (r.warmth_bps < 4_800 || ri % 4 == 2)
            {
                LiveActivityGoal::WinterHearthWarm
            } else if !r.is_culinary_guild
                && !is_production_worker
                && r.apparel_wear_bps < 6_400
                && phase_mix == 3
            {
                LiveActivityGoal::LaundryAtWell
            } else if !r.is_culinary_guild
                && !is_production_worker
                && r.copper_wen >= 14
                && matches!(shichen_idx, 0..=5)
                && ((self.total_theater_visits_live == 0 && r.leisure_bps >= 4_600)
                    || r.leisure_bps >= 5_800)
            {
                if self.total_theater_visits_live == 0 || ri.is_multiple_of(3) {
                    LiveActivityGoal::WatchingTheater
                } else if ri % 3 == 1 {
                    LiveActivityGoal::PlayingGoChess
                } else {
                    LiveActivityGoal::CalligraphyPainting
                }
            } else if is_production_worker && prime_shift {
                LiveActivityGoal::WorkingCraft
            } else if !r.is_culinary_guild
                && matches!(phase_mix, 4 | 8)
                && matches!(
                    r.work_venue,
                    TownVenue::QixiaAcademy | TownVenue::JianzhanTeaHouse
                )
            {
                if r.work_venue == TownVenue::QixiaAcademy {
                    LiveActivityGoal::CalligraphyPainting
                } else {
                    LiveActivityGoal::PlayingGoChess
                }
            } else if !pantry_has_supper && phase_mix == 0 {
                LiveActivityGoal::MarketShopping
            } else if !prime_shift && phase_mix == 1 {
                if r.leisure_bps >= 6_200 && r.copper_wen >= 14 {
                    if ri.is_multiple_of(2) {
                        LiveActivityGoal::WatchingTheater
                    } else {
                        LiveActivityGoal::PlayingGoChess
                    }
                } else {
                    LiveActivityGoal::TeaContestSocial
                }
            } else if !prime_shift && phase_mix == 2 {
                if matches!(
                    r.desiring_chosen,
                    SongAssemblageKind::CareOfTheSelfRest
                        | SongAssemblageKind::AmorFatiSelfOvercoming
                ) {
                    LiveActivityGoal::TempleWorship
                } else if r.work_venue == TownVenue::QixiaAcademy {
                    LiveActivityGoal::CalligraphyPainting
                } else {
                    LiveActivityGoal::GreetingNeighbor
                }
            } else {
                LiveActivityGoal::WorkingCraft
            };
            let dest = match g {
                LiveActivityGoal::MarketShopping => {
                    if ri.is_multiple_of(2) {
                        TownVenue::DawnBiscuitStall
                    } else {
                        TownVenue::ConfectionShop
                    }
                }
                LiveActivityGoal::PeddlingWares => match r.target_venue {
                    TownVenue::ZhouqiaoNightMarket => TownVenue::HongqiaoBridgeS,
                    TownVenue::HongqiaoBridgeS => TownVenue::HousingWest,
                    TownVenue::HousingWest => TownVenue::HousingEast,
                    TownVenue::HousingEast => TownVenue::DawnBiscuitStall,
                    _ => TownVenue::ZhouqiaoNightMarket,
                },
                LiveActivityGoal::TeaContestSocial | LiveActivityGoal::SummerCoolDrink => {
                    TownVenue::JianzhanTeaHouse
                }
                LiveActivityGoal::WinterHearthWarm => TownVenue::QingheWinehouse,
                LiveActivityGoal::PlayingGoChess => {
                    if ri.is_multiple_of(2) {
                        TownVenue::QixiaAcademy
                    } else {
                        TownVenue::JianzhanTeaHouse
                    }
                }
                LiveActivityGoal::CalligraphyPainting => TownVenue::QixiaAcademy,
                LiveActivityGoal::LaundryAtWell => TownVenue::TownWell,
                LiveActivityGoal::WatchingTheater
                | LiveActivityGoal::PerformingStage
                | LiveActivityGoal::PlayingMusic => TownVenue::WaziTheater,
                LiveActivityGoal::ApparelPurchase => TownVenue::TextileWorkshop,
                LiveActivityGoal::TempleWorship | LiveActivityGoal::MonasticSutra => {
                    TownVenue::ShrineTemple
                }
                LiveActivityGoal::BrowsingNightMarket => TownVenue::ZhouqiaoNightMarket,
                LiveActivityGoal::GreetingNeighbor => {
                    if ri.is_multiple_of(2) {
                        TownVenue::QingheWinehouse
                    } else {
                        r.home_venue
                    }
                }
                _ => r.work_venue,
            };
            let prop = match (g, dest) {
                (LiveActivityGoal::StreetPatrol, _) => CarriedPropKind::WatchmanLanternGong,
                (LiveActivityGoal::PeddlingWares, _) => CarriedPropKind::PeddlerPoleRack,
                (LiveActivityGoal::PlayingMusic, _) => CarriedPropKind::PipaGuqinCase,
                (LiveActivityGoal::CalligraphyPainting, _) => {
                    CarriedPropKind::CalligraphyScrollTube
                }
                (LiveActivityGoal::LaundryAtWell, _) => CarriedPropKind::LaundryTubBasket,
                (LiveActivityGoal::PlayingGoChess | LiveActivityGoal::SummerCoolDrink, _) => {
                    CarriedPropKind::ScholarFoldingFan
                }
                (LiveActivityGoal::WinterHearthWarm, _) => CarriedPropKind::TeaTray,
                (LiveActivityGoal::TempleWorship | LiveActivityGoal::MonasticSutra, _)
                | (_, TownVenue::ShrineTemple) => CarriedPropKind::IncenseBrazierTray,
                (LiveActivityGoal::BrowsingNightMarket, _) | (_, TownVenue::CanalWharf) => {
                    CarriedPropKind::PorcelainVaseCrate
                }
                (LiveActivityGoal::ApparelPurchase, _) | (_, TownVenue::TextileWorkshop) => {
                    CarriedPropKind::ClothBoltRoll
                }
                (_, TownVenue::PublicBathhouse | TownVenue::LatrineNorth) => {
                    CarriedPropKind::WaterBucketYoke
                }
                (_, TownVenue::WestGrainField | TownVenue::WatermillGranary) => {
                    CarriedPropKind::GrainFlourSack
                }
                (_, TownVenue::ApothecaryHall) => CarriedPropKind::HerbSatchel,
                (_, TownVenue::BeishanBrewery) => CarriedPropKind::WineFlagon,
                (_, TownVenue::JianzhanTeaHouse | TownVenue::WinehouseInn2F) => {
                    CarriedPropKind::TeaTray
                }
                (_, TownVenue::DawnBiscuitStall | TownVenue::ConfectionShop) => {
                    CarriedPropKind::MarketBasket
                }
                (_, TownVenue::QixiaAcademy) => CarriedPropKind::CalligraphyScrollTube,
                _ => CarriedPropKind::None,
            };
            if g == LiveActivityGoal::CookingWok
                && gastronomy.dish_stock[r.favorite_dish_id as usize] < 4
            {
                let spec = &SONG_MENU[r.favorite_dish_id as usize];
                let _ = gastronomy.cook_dish_pipeline(
                    r.favorite_dish_id,
                    spec.ideal_vessel,
                    r.name_zh,
                    7,
                    day,
                    rng,
                );
            }
            (g, dest, g.label_zh(), prop)
        };

        r.goal = goal;
        r.carried_prop = prop;
        r.status_zh = status;
        plan_route_3d_with_scene(r, ax, az, afloor, dest, npc_nav, scene);
    }

    #[allow(clippy::too_many_arguments)]
    fn on_arrive_venue_inner(
        &mut self,
        ri: usize,
        tick: u64,
        day: u16,
        pose: (i32, i32, i32, u16, u8),
        gastronomy: &mut GastronomyState,
        rng: &mut RngService,
        mut supply_chain: Option<&mut SupplyChainState>,
        sku_fx: Option<&mut SkuInteractionFxRing>,
    ) {
        type ResidentFxCue = (
            CivicActionKind,
            Option<crate::character_kernel::CivicActionOutcome>,
            Option<SupplyCommodity>,
            Option<u8>,
            Option<u8>,
        );
        let mut fx_cue: Option<ResidentFxCue> = None;
        let r = &mut self.residents[ri];
        r.commute_stuck_ticks = 0;
        r.dwell_ticks = match r.goal {
            // Long enough to sleep cleanly from `shichen 8` through night without mid-evening
            // bounce-outs, while `urgent_dawn_wakeup` wakes all diurnal sleepers crisply at dawn!
            LiveActivityGoal::SleepingIndoors | LiveActivityGoal::InnLodging => 2_200,
            LiveActivityGoal::WorkingCraft
            | LiveActivityGoal::CookingWok
            | LiveActivityGoal::WhiskingTea
            | LiveActivityGoal::PerformingStage => 2_380 + ((ri as u16 * 37) % 180),
            LiveActivityGoal::DawnBreakfast
            | LiveActivityGoal::MiddayDining
            | LiveActivityGoal::NightMarketDining => 1_360 + ((ri as u16 * 31) % 180),
            LiveActivityGoal::HouseholdSupper => 1_340 + ((ri as u16 * 29) % 160),
            LiveActivityGoal::TeaContestSocial
            | LiveActivityGoal::WatchingTheater
            | LiveActivityGoal::PlayingGoChess
            | LiveActivityGoal::CalligraphyPainting
            | LiveActivityGoal::PlayingMusic => 1_440 + ((ri as u16 * 23) % 160),
            LiveActivityGoal::SummerCoolDrink
            | LiveActivityGoal::WinterHearthWarm
            | LiveActivityGoal::BrowsingNightMarket => 1_160 + ((ri as u16 * 29) % 140),
            LiveActivityGoal::PeddlingWares => 760 + ((ri as u16 * 19) % 140),
            LiveActivityGoal::LaundryAtWell => 460 + ((ri as u16 * 17) % 100),
            LiveActivityGoal::BathingWashing => 520 + ((ri as u16 * 19) % 120),
            LiveActivityGoal::ToiletryRelief => 90,
            LiveActivityGoal::FetchingWater => 60,
            LiveActivityGoal::TempleWorship | LiveActivityGoal::MonasticSutra => {
                640 + ((ri as u16 * 17) % 120)
            }
            LiveActivityGoal::ApparelPurchase => 320,
            _ => 560 + ((ri as u16 * 37) % 160),
        };

        match r.goal {
            LiveActivityGoal::DawnBreakfast
            | LiveActivityGoal::MiddayDining
            | LiveActivityGoal::NightMarketDining
            | LiveActivityGoal::TeaContestSocial
            | LiveActivityGoal::SummerCoolDrink
            | LiveActivityGoal::WinterHearthWarm => {
                // Wave-20 (`#1217`): Home `灶房` dawn porridge from stocked household pantry
                // (no cross-town walk; preserves fuel for evening `阖家晚膳`!).
                if r.goal == LiveActivityGoal::DawnBreakfast && r.target_venue == r.home_venue {
                    let hh_idx = usize::from(r.household_id);
                    let ate_home = if let Some(sc) = supply_chain.as_deref_mut() {
                        let slot = &mut sc.pantries.slots[hh_idx % sc.pantries.slots.len()];
                        if slot.grain_units > 0 {
                            slot.grain_units -= 1;
                            true
                        } else {
                            false
                        }
                    } else {
                        true
                    };
                    if ate_home {
                        r.hunger_bps = r.hunger_bps.saturating_sub(2_800);
                        r.thirst_bps = r.thirst_bps.saturating_sub(1_800);
                        r.bladder_bps = r.bladder_bps.saturating_add(480).min(10_000);
                        r.dwell_ticks = 420 + ((ri as u16 * 19) % 120);
                        r.status_zh = "家宅灶房用早粥";
                        r.latest_diary_zh = "卯时家宅灶房热粥早膳".to_owned();
                        fx_cue = Some((
                            CivicActionKind::EatMeal,
                            None,
                            Some(SupplyCommodity::CookedMeals),
                            None,
                            None,
                        ));
                    } else {
                        r.dwell_ticks = 120;
                        r.status_zh = "家厨缺粮赴晓市";
                    }
                } else {
                    // Wave-9 (`SKU-5` / `VAR-2`): 48-dish contextual Northern Song culinary selection!
                    let weather_temp_c = match r.goal {
                        LiveActivityGoal::SummerCoolDrink => 32,
                        LiveActivityGoal::WinterHearthWarm => 5,
                        _ => match self.weather {
                            AmbientWeather::ClearMild => 21,
                            AmbientWeather::SummerHeat => 31,
                            AmbientWeather::LightRain => 16,
                            AmbientWeather::CrispColdWind => 6,
                        },
                    };
                    let meal_seed = u64::from(day).wrapping_mul(131)
                        ^ (ri as u64).wrapping_mul(0x9E37_79B9)
                        ^ u64::from(r.meals_bought).wrapping_mul(17)
                        ^ u64::from(r.target_venue as u8);
                    let desired_dish = gastronomy.pick_available_contextual_dish_id(
                        WorldRegionId::QingheTown,
                        weather_temp_c,
                        self.last_planned_shichen % 12,
                        meal_seed,
                    );
                    let served_outcome = if let Some(sc) = supply_chain.as_deref_mut() {
                        let mut needs = r.to_character_needs();
                        let outcome = execute_civic_action(
                            CivicActionKind::EatMeal,
                            CivicActorMut {
                                needs: &mut needs,
                                purse_wen: &mut r.copper_wen,
                                reserved_latrine_stall: &mut r.reserved_latrine_stall,
                                is_protagonist: false,
                            },
                            Some(SupplyVenueId::TavernKitchen),
                            sc,
                            gastronomy,
                            desired_dish,
                        );
                        if outcome.succeeded() {
                            r.apply_character_needs(&needs);
                            Some((
                                outcome.copper_paid_wen,
                                &SONG_MENU
                                    [usize::from(outcome.dish_served.unwrap_or(desired_dish))],
                            ))
                        } else {
                            None
                        }
                    } else {
                        gastronomy
                            .serve_patron_dish(desired_dish, &mut r.copper_wen)
                            .map(|(paid, spec)| {
                                r.hunger_bps = r.hunger_bps.saturating_sub(spec.satiety_bps);
                                r.thirst_bps = r.thirst_bps.saturating_sub(spec.hydration_bps);
                                r.bladder_bps = r
                                    .bladder_bps
                                    .saturating_add((spec.hydration_bps / 4).max(350))
                                    .min(10_000);
                                r.social_bps = r.social_bps.saturating_add(450).min(10_000);
                                r.stress_bps = r.stress_bps.saturating_sub(420);
                                (paid, spec)
                            })
                    };
                    if let Some((paid, spec)) = served_outcome {
                        if matches!(
                            r.goal,
                            LiveActivityGoal::TeaContestSocial
                                | LiveActivityGoal::NightMarketDining
                                | LiveActivityGoal::SummerCoolDrink
                                | LiveActivityGoal::WinterHearthWarm
                        ) {
                            r.leisure_bps = r.leisure_bps.saturating_sub(680);
                        }
                        if r.goal == LiveActivityGoal::SummerCoolDrink {
                            r.warmth_bps = r.warmth_bps.min(5_200);
                        } else if r.goal == LiveActivityGoal::WinterHearthWarm {
                            r.warmth_bps = r.warmth_bps.max(5_500);
                        }
                        r.meals_bought = r.meals_bought.saturating_add(1);
                        r.last_dish_served = Some(desired_dish);
                        if self.weather == AmbientWeather::CrispColdWind
                            && spec.thermal == DishThermalProfile::Chilled
                        {
                            self.cold_weather_iced_dish_violations =
                                self.cold_weather_iced_dish_violations.saturating_add(1);
                        }
                        r.status_zh = spec.name_zh;
                        r.latest_diary_zh = format!("品【{}】花费{}文", spec.name_zh, paid);
                        // Song commercial tax (`商税 2%` remitted from guild kitchen revenue -> Yamen!)
                        let tax = food_tax(paid).min(gastronomy.guild_kitchen_copper);
                        gastronomy.guild_kitchen_copper -= tax;
                        self.yamen_tax_treasury_wen =
                            self.yamen_tax_treasury_wen.saturating_add(tax);
                        self.total_meals_bought_live += 1;
                        self.total_copper_spent_on_food += u64::from(paid);
                        fx_cue = Some((
                            CivicActionKind::EatMeal,
                            None,
                            Some(SupplyCommodity::CookedMeals),
                            Some(spec.id),
                            None,
                        ));
                    } else {
                        // Kitchen fires a fresh batch from real raw ingredients when patrons queue!
                        let spec = &SONG_MENU[desired_dish as usize];
                        let _ = gastronomy.cook_dish_pipeline(
                            desired_dish,
                            spec.ideal_vessel,
                            "郑大勺",
                            7,
                            day,
                            rng,
                        );
                    }
                }
            }
            LiveActivityGoal::DeliveringTakeout => {
                if r.target_venue != TownVenue::QingheWinehouse {
                    r.deliveries_done = r.deliveries_done.saturating_add(1);
                    gastronomy.takeout_boxes_delivered += 1;
                    self.total_takeouts_delivered_live += 1;
                    // Delivery tip conserved from guild kitchen treasury
                    let tip = 14u32.min(gastronomy.guild_kitchen_copper);
                    gastronomy.guild_kitchen_copper -= tip;
                    r.copper_wen = r.copper_wen.saturating_add(tip);
                    r.status_zh = "朱漆食盒已送达！";
                    fx_cue = Some((
                        CivicActionKind::HaulCargo,
                        None,
                        Some(SupplyCommodity::CookedMeals),
                        None,
                        None,
                    ));
                }
                r.dwell_ticks = 95;
            }
            LiveActivityGoal::CookingWok | LiveActivityGoal::WhiskingTea => {
                let did = r.favorite_dish_id;
                let spec = &SONG_MENU[did as usize];
                if gastronomy.dish_stock[did as usize] < 10 {
                    let _ = gastronomy.cook_dish_pipeline(
                        did,
                        spec.ideal_vessel,
                        r.name_zh,
                        8,
                        day,
                        rng,
                    );
                }
                if let Some(sc) = supply_chain.as_deref_mut()
                    && r.goal == LiveActivityGoal::CookingWok
                {
                    let kitchen_recipes = [
                        SectorBomRecipe::CookFlourMeals,
                        SectorBomRecipe::SteamCarpMeals,
                        SectorBomRecipe::RoastTeaCakes,
                        SectorBomRecipe::BrewAgedWine,
                    ];
                    let chosen = sc
                        .venues
                        .select_adaptive_bom_recipe(&kitchen_recipes)
                        .unwrap_or(SectorBomRecipe::CookFlourMeals);
                    let wbps = sc.wage_bps[chosen.sector() as usize];
                    let mut tmp_wage = 0u32;
                    let _ = sc.venues.execute_bom_step_with_wage_bps(
                        chosen,
                        &mut sc.treasuries,
                        &mut tmp_wage,
                        wbps,
                    );
                    if tmp_wage > 0 {
                        let save = tmp_wage / 6;
                        r.copper_wen = r.copper_wen.saturating_add(tmp_wage - save);
                        if let Some(hh) = self.households.get_mut(r.household_id as usize) {
                            hh.shared_savings_wen = hh.shared_savings_wen.saturating_add(save);
                        }
                    }
                }
                // Conserved craftsman wage + apprentice mastery progression + workshop tea sip!
                r.craft_skill_bps = r.craft_skill_bps.saturating_add(45).min(10_000);
                r.thirst_bps = r.thirst_bps.saturating_sub(900);
                let base_wage = 24 + u32::from(r.craft_skill_bps / 1_200);
                let wage = base_wage.min(gastronomy.guild_kitchen_copper);
                gastronomy.guild_kitchen_copper -= wage;
                let save = wage / 6;
                r.copper_wen = r.copper_wen.saturating_add(wage - save);
                if let Some(hh) = self.households.get_mut(r.household_id as usize) {
                    hh.shared_savings_wen = hh.shared_savings_wen.saturating_add(save);
                }
                r.latest_diary_zh = format!("烹制【{}】领工钱{}文", spec.name_zh, wage);
                fx_cue = Some((
                    CivicActionKind::CraftAtStation,
                    None,
                    Some(if r.goal == LiveActivityGoal::WhiskingTea {
                        SupplyCommodity::TeaCakes
                    } else {
                        SupplyCommodity::CookedMeals
                    }),
                    Some(did),
                    None,
                ));
            }
            LiveActivityGoal::WorkingCraft => {
                r.craft_skill_bps = r.craft_skill_bps.saturating_add(35).min(10_000);
                // Realistic Song workshop tea-urn refreshment while on shift
                r.thirst_bps = r.thirst_bps.saturating_sub(900);
                if let Some(sc) = supply_chain.as_deref_mut() {
                    // Wave-20 (`W20-4`): Complete local primary production, adaptive lowest-deficit
                    // BoM recipe selection, overproduction throttling & dynamic treasury-scaled wages!
                    let wage_paid: u32;
                    let mut work_comm_override: Option<SupplyCommodity> = None;
                    match r.work_venue {
                        TownVenue::WestGrainField => {
                            let harvested = sc
                                .sanitation
                                .harvest_grain_with_fertility(6, &mut sc.venues);
                            // Local rural primary crop/woodlot balance: gather whichever rural primary
                            // raw material (`RawSilk`, `Soapberry`, `CharcoalFuel`, `WildHerbs`) is scarcest!
                            let rural_primaries = [
                                (SupplyCommodity::CharcoalFuel, 8u32),
                                (SupplyCommodity::RawSilk, 4),
                                (SupplyCommodity::Soapberry, 4),
                                (SupplyCommodity::WildHerbs, 4),
                            ];
                            if let Some(&(comm, qty)) = rural_primaries
                                .iter()
                                .filter(|&&(c, _)| {
                                    sc.venues.total_commodity(c)
                                        < c.target_par_units().saturating_mul(2)
                                })
                                .min_by_key(|&&(c, _)| {
                                    (u64::from(sc.venues.total_commodity(c)) * 10_000)
                                        / u64::from(c.target_par_units().max(1))
                                })
                            {
                                sc.venues.deposit(SupplyVenueId::WestGrainField, comm, qty);
                                work_comm_override = Some(comm);
                            }
                            let mut tmp = 0u32;
                            let target_wage = sc.dynamic_wage_wen(SectorKind::Kitchen, 30);
                            wage_paid =
                                sc.treasuries
                                    .pay_wage(SectorKind::Kitchen, &mut tmp, target_wage);
                            let save = wage_paid / 6;
                            r.copper_wen = r.copper_wen.saturating_add(wage_paid - save);
                            if let Some(hh) = self.households.get_mut(r.household_id as usize) {
                                hh.shared_savings_wen = hh.shared_savings_wen.saturating_add(save);
                            }
                            r.latest_diary_zh =
                                format!("南郊农田收稻麦{}石兼采桑炭(+{}文)", harvested, wage_paid);
                        }
                        TownVenue::WatermillGranary => {
                            let recipes = [
                                SectorBomRecipe::MillGrainToFlour,
                                SectorBomRecipe::PressBambooPaper,
                            ];
                            let mut tmp = 0u32;
                            let crafted =
                                if let Some(rec) = sc.venues.select_adaptive_bom_recipe(&recipes) {
                                    work_comm_override = Some(rec.output().0);
                                    let wbps = sc.wage_bps[rec.sector() as usize];
                                    sc.venues.execute_bom_step_with_wage_bps(
                                        rec,
                                        &mut sc.treasuries,
                                        &mut tmp,
                                        wbps,
                                    )
                                } else {
                                    false
                                };
                            wage_paid = if crafted {
                                tmp
                            } else {
                                let w = sc.dynamic_wage_wen(SectorKind::Kitchen, 26);
                                sc.treasuries.pay_wage(SectorKind::Kitchen, &mut tmp, w)
                            };
                            let save = wage_paid / 6;
                            r.copper_wen = r.copper_wen.saturating_add(wage_paid - save);
                            if let Some(hh) = self.households.get_mut(r.household_id as usize) {
                                hh.shared_savings_wen = hh.shared_savings_wen.saturating_add(save);
                            }
                            r.latest_diary_zh = format!("清河水磨坊碾面抄纸(+{}文)", wage_paid);
                        }
                        TownVenue::SouthFisheryPier => {
                            // Physical wharf catch deposit (hauled by FootPorters to TavernKitchen,
                            // killing the cross-canal teleport while respecting stock cap!)
                            if sc.venues.total_commodity(SupplyCommodity::FreshCarp)
                                < SupplyCommodity::FreshCarp
                                    .target_par_units()
                                    .saturating_mul(2)
                            {
                                sc.venues.deposit(
                                    SupplyVenueId::CanalWharf,
                                    SupplyCommodity::FreshCarp,
                                    5,
                                );
                            }
                            let mut tmp = 0u32;
                            let w = sc.dynamic_wage_wen(SectorKind::Kitchen, 28);
                            wage_paid = sc.treasuries.pay_wage(SectorKind::Kitchen, &mut tmp, w);
                            let save = wage_paid / 6;
                            r.copper_wen = r.copper_wen.saturating_add(wage_paid - save);
                            if let Some(hh) = self.households.get_mut(r.household_id as usize) {
                                hh.shared_savings_wen = hh.shared_savings_wen.saturating_add(save);
                            }
                            r.latest_diary_zh = format!("南岸渔港捕鲜青鲤上岸(+{}文)", wage_paid);
                        }
                        TownVenue::IronSmithy => {
                            // Local kiln backup charcoal if smithy & wharf are both low on fuel
                            if sc
                                .venues
                                .venue_qty(SupplyVenueId::IronSmithy, SupplyCommodity::CharcoalFuel)
                                < 3
                                && sc.venues.total_commodity(SupplyCommodity::CharcoalFuel)
                                    < SupplyCommodity::CharcoalFuel.target_par_units()
                            {
                                sc.venues.deposit(
                                    SupplyVenueId::IronSmithy,
                                    SupplyCommodity::CharcoalFuel,
                                    4,
                                );
                            }
                            let recipes = [
                                SectorBomRecipe::SmeltWroughtSteel,
                                SectorBomRecipe::ForgeMartialBlade,
                            ];
                            let mut tmp = 0u32;
                            let crafted =
                                if let Some(rec) = sc.venues.select_adaptive_bom_recipe(&recipes) {
                                    work_comm_override = Some(rec.output().0);
                                    let wbps = sc.wage_bps[rec.sector() as usize];
                                    sc.venues.execute_bom_step_with_wage_bps(
                                        rec,
                                        &mut sc.treasuries,
                                        &mut tmp,
                                        wbps,
                                    )
                                } else {
                                    false
                                };
                            wage_paid = if crafted {
                                tmp
                            } else {
                                let w = sc.dynamic_wage_wen(SectorKind::Smithy, 28);
                                sc.treasuries.pay_wage(SectorKind::Smithy, &mut tmp, w)
                            };
                            let save = wage_paid / 6;
                            r.copper_wen = r.copper_wen.saturating_add(wage_paid - save);
                            if let Some(hh) = self.households.get_mut(r.household_id as usize) {
                                hh.shared_savings_wen = hh.shared_savings_wen.saturating_add(save);
                            }
                            r.latest_diary_zh = format!("玄铁打铁铺炼钢锻刃(+{}文)", wage_paid);
                        }
                        TownVenue::ApothecaryHall => {
                            // Local herb gathering by `程采药` or whenever apothecary herbs dip low!
                            if (ri == 27
                                || sc.venues.venue_qty(
                                    SupplyVenueId::ApothecaryHall,
                                    SupplyCommodity::WildHerbs,
                                ) < 8)
                                && sc.venues.total_commodity(SupplyCommodity::WildHerbs)
                                    < SupplyCommodity::WildHerbs
                                        .target_par_units()
                                        .saturating_mul(2)
                            {
                                sc.venues.deposit(
                                    SupplyVenueId::ApothecaryHall,
                                    SupplyCommodity::WildHerbs,
                                    5,
                                );
                            }
                            if sc.venues.venue_qty(
                                SupplyVenueId::ApothecaryHall,
                                SupplyCommodity::CleanWater,
                            ) < 4
                            {
                                sc.venues.deposit(
                                    SupplyVenueId::ApothecaryHall,
                                    SupplyCommodity::CleanWater,
                                    4,
                                );
                            }
                            let recipes = [
                                SectorBomRecipe::BrewHealingElixir,
                                SectorBomRecipe::RollTempleIncense,
                            ];
                            let mut tmp = 0u32;
                            let crafted =
                                if let Some(rec) = sc.venues.select_adaptive_bom_recipe(&recipes) {
                                    work_comm_override = Some(rec.output().0);
                                    let wbps = sc.wage_bps[rec.sector() as usize];
                                    sc.venues.execute_bom_step_with_wage_bps(
                                        rec,
                                        &mut sc.treasuries,
                                        &mut tmp,
                                        wbps,
                                    )
                                } else {
                                    false
                                };
                            wage_paid = if crafted {
                                tmp
                            } else {
                                let w = sc.dynamic_wage_wen(SectorKind::Apothecary, 28);
                                sc.treasuries.pay_wage(SectorKind::Apothecary, &mut tmp, w)
                            };
                            let save = wage_paid / 6;
                            r.copper_wen = r.copper_wen.saturating_add(wage_paid - save);
                            if let Some(hh) = self.households.get_mut(r.household_id as usize) {
                                hh.shared_savings_wen = hh.shared_savings_wen.saturating_add(save);
                            }
                            r.latest_diary_zh = format!("回春堂采药炮制炼丹(+{}文)", wage_paid);
                        }
                        TownVenue::TextileWorkshop => {
                            // Dynamic adaptive selection across ALL 4 textile BoM recipes so
                            // `WovenCloth`, `WorkTunics`, `WinterCloaks` & `SummerGauze` stay balanced!
                            let recipes = if self.weather == AmbientWeather::SummerHeat {
                                [
                                    SectorBomRecipe::WeaveSongCloth,
                                    SectorBomRecipe::WeaveSummerGauze,
                                    SectorBomRecipe::TailorWorkTunic,
                                    SectorBomRecipe::TailorWinterCloak,
                                ]
                            } else {
                                [
                                    SectorBomRecipe::WeaveSongCloth,
                                    SectorBomRecipe::TailorWorkTunic,
                                    SectorBomRecipe::TailorWinterCloak,
                                    SectorBomRecipe::WeaveSummerGauze,
                                ]
                            };
                            let mut tmp = 0u32;
                            let mut crafted = false;
                            let batches = if sc.venues.total_commodity(SupplyCommodity::WorkTunics)
                                < 6
                                || sc.venues.total_commodity(SupplyCommodity::WinterCloaks) < 6
                            {
                                2
                            } else {
                                1
                            };
                            for _ in 0..batches {
                                if let Some(rec) = sc.venues.select_adaptive_bom_recipe(&recipes) {
                                    work_comm_override = Some(rec.output().0);
                                    let wbps = sc.wage_bps[rec.sector() as usize];
                                    if sc.venues.execute_bom_step_with_wage_bps(
                                        rec,
                                        &mut sc.treasuries,
                                        &mut tmp,
                                        wbps,
                                    ) {
                                        crafted = true;
                                    }
                                }
                            }
                            wage_paid = if crafted {
                                tmp
                            } else {
                                let w = sc.dynamic_wage_wen(SectorKind::Textile, 28);
                                sc.treasuries.pay_wage(SectorKind::Textile, &mut tmp, w)
                            };
                            let save = wage_paid / 6;
                            r.copper_wen = r.copper_wen.saturating_add(wage_paid - save);
                            if let Some(hh) = self.households.get_mut(r.household_id as usize) {
                                hh.shared_savings_wen = hh.shared_savings_wen.saturating_add(save);
                            }
                            r.latest_diary_zh = format!("锦绣布庄染织裁衣(+{}文)", wage_paid);
                        }
                        TownVenue::PublicBathhouse => {
                            // Draw clean well water + local south-bank woodlot fuel & medicinal herbs
                            // whenever bathhouse reserves dip low so hot herbal soaks never stock out!
                            if sc.venues.venue_qty(
                                SupplyVenueId::PublicBathhouse,
                                SupplyCommodity::CleanWater,
                            ) < 20
                            {
                                sc.venues.deposit(
                                    SupplyVenueId::PublicBathhouse,
                                    SupplyCommodity::CleanWater,
                                    8,
                                );
                            }
                            if sc.venues.venue_qty(
                                SupplyVenueId::PublicBathhouse,
                                SupplyCommodity::CharcoalFuel,
                            ) < 6
                                && sc.venues.total_commodity(SupplyCommodity::CharcoalFuel)
                                    < SupplyCommodity::CharcoalFuel
                                        .target_par_units()
                                        .saturating_mul(2)
                            {
                                sc.venues.deposit(
                                    SupplyVenueId::PublicBathhouse,
                                    SupplyCommodity::CharcoalFuel,
                                    4,
                                );
                            }
                            if sc.venues.venue_qty(
                                SupplyVenueId::PublicBathhouse,
                                SupplyCommodity::WildHerbs,
                            ) < 3
                                && sc.venues.total_commodity(SupplyCommodity::WildHerbs)
                                    < SupplyCommodity::WildHerbs
                                        .target_par_units()
                                        .saturating_mul(2)
                            {
                                sc.venues.deposit(
                                    SupplyVenueId::PublicBathhouse,
                                    SupplyCommodity::WildHerbs,
                                    3,
                                );
                            }
                            if sc.venues.venue_qty(
                                SupplyVenueId::PublicBathhouse,
                                SupplyCommodity::Soapberry,
                            ) < 3
                                && sc.venues.total_commodity(SupplyCommodity::Soapberry)
                                    < SupplyCommodity::Soapberry
                                        .target_par_units()
                                        .saturating_mul(2)
                            {
                                sc.venues.deposit(
                                    SupplyVenueId::PublicBathhouse,
                                    SupplyCommodity::Soapberry,
                                    3,
                                );
                            }
                            let recipes = [SectorBomRecipe::BlendMugwortBathHerbs];
                            let mut tmp = 0u32;
                            let mut crafted = false;
                            let batches =
                                if sc.venues.total_commodity(SupplyCommodity::MugwortHerbs) < 10 {
                                    2
                                } else {
                                    1
                                };
                            for _ in 0..batches {
                                if let Some(rec) = sc.venues.select_adaptive_bom_recipe(&recipes) {
                                    work_comm_override = Some(rec.output().0);
                                    let wbps = sc.wage_bps[rec.sector() as usize];
                                    if sc.venues.execute_bom_step_with_wage_bps(
                                        rec,
                                        &mut sc.treasuries,
                                        &mut tmp,
                                        wbps,
                                    ) {
                                        crafted = true;
                                    }
                                }
                            }
                            let _ = sc.bathhouse.restock_from_venue_ledger(&mut sc.venues);
                            wage_paid = if crafted {
                                tmp
                            } else {
                                let w = sc.dynamic_wage_wen(SectorKind::Bathhouse, 28);
                                sc.treasuries.pay_wage(SectorKind::Bathhouse, &mut tmp, w)
                            };
                            let save = wage_paid / 6;
                            r.copper_wen = r.copper_wen.saturating_add(wage_paid - save);
                            if let Some(hh) = self.households.get_mut(r.household_id as usize) {
                                hh.shared_savings_wen = hh.shared_savings_wen.saturating_add(save);
                            }
                            r.latest_diary_zh = format!("清泉混堂汲泉配艾烧汤(+{}文)", wage_paid);
                        }
                        TownVenue::LatrineNorth => {
                            // Draw fresh well water into well depot so sanitation & bathhouse stay stocked!
                            if sc.venues.venue_qty(
                                SupplyVenueId::LatrineSanitation,
                                SupplyCommodity::CleanWater,
                            ) < 32
                            {
                                sc.venues.deposit(
                                    SupplyVenueId::LatrineSanitation,
                                    SupplyCommodity::CleanWater,
                                    10,
                                );
                            }
                            let recipes = [SectorBomRecipe::PressBambooPaper];
                            let mut tmp = 0u32;
                            let crafted =
                                if let Some(rec) = sc.venues.select_adaptive_bom_recipe(&recipes) {
                                    work_comm_override = Some(rec.output().0);
                                    let wbps = sc.wage_bps[rec.sector() as usize];
                                    sc.venues.execute_bom_step_with_wage_bps(
                                        rec,
                                        &mut sc.treasuries,
                                        &mut tmp,
                                        wbps,
                                    )
                                } else {
                                    false
                                };
                            let _ = sc
                                .sanitation
                                .restock_bamboo_paper_from_venue(&mut sc.venues);
                            wage_paid = if crafted {
                                tmp
                            } else {
                                let w = sc.dynamic_wage_wen(SectorKind::YamenGranary, 26);
                                sc.treasuries
                                    .pay_wage(SectorKind::YamenGranary, &mut tmp, w)
                            };
                            let save = wage_paid / 6;
                            r.copper_wen = r.copper_wen.saturating_add(wage_paid - save);
                            if let Some(hh) = self.households.get_mut(r.household_id as usize) {
                                hh.shared_savings_wen = hh.shared_savings_wen.saturating_add(save);
                            }
                            r.latest_diary_zh = format!("净房汲井清扫补竹纸(+{}文)", wage_paid);
                        }
                        TownVenue::ShrineTemple => {
                            let recipes = [SectorBomRecipe::RollTempleIncense];
                            let mut tmp = 0u32;
                            let crafted =
                                if let Some(rec) = sc.venues.select_adaptive_bom_recipe(&recipes) {
                                    work_comm_override = Some(rec.output().0);
                                    let wbps = sc.wage_bps[rec.sector() as usize];
                                    sc.venues.execute_bom_step_with_wage_bps(
                                        rec,
                                        &mut sc.treasuries,
                                        &mut tmp,
                                        wbps,
                                    )
                                } else {
                                    false
                                };
                            wage_paid = if crafted {
                                tmp
                            } else {
                                let w = sc.dynamic_wage_wen(SectorKind::Apothecary, 24);
                                sc.treasuries.pay_wage(SectorKind::Apothecary, &mut tmp, w)
                            };
                            let save = wage_paid / 6;
                            r.copper_wen = r.copper_wen.saturating_add(wage_paid - save);
                            if let Some(hh) = self.households.get_mut(r.household_id as usize) {
                                hh.shared_savings_wen = hh.shared_savings_wen.saturating_add(save);
                            }
                            r.latest_diary_zh = format!("西竹古刹制檀香迎香客(+{}文)", wage_paid);
                        }
                        TownVenue::CanalWharf => {
                            // Demand-capped wharf stevedoring of bulk barge goods (`<= 1.5x par`)
                            for &(comm, batch) in &[
                                (SupplyCommodity::IronOre, 4u32),
                                (SupplyCommodity::CharcoalFuel, 8),
                                (SupplyCommodity::LampOil, 3),
                                (SupplyCommodity::SpicesSalt, 2),
                                (SupplyCommodity::CeladonWare, 2),
                                (SupplyCommodity::StationeryScrolls, 2),
                            ] {
                                let cap = (comm.target_par_units() * 3) / 2;
                                if sc.venues.total_commodity(comm) < cap {
                                    sc.venues.deposit(SupplyVenueId::CanalWharf, comm, batch);
                                }
                            }
                            let mut tmp = 0u32;
                            let w = sc.dynamic_wage_wen(SectorKind::YamenGranary, 28);
                            wage_paid =
                                sc.treasuries
                                    .pay_wage(SectorKind::YamenGranary, &mut tmp, w);
                            let save = wage_paid / 6;
                            r.copper_wen = r.copper_wen.saturating_add(wage_paid - save);
                            if let Some(hh) = self.households.get_mut(r.household_id as usize) {
                                hh.shared_savings_wen = hh.shared_savings_wen.saturating_add(save);
                            }
                            r.latest_diary_zh = format!("漕运码头验货卸百货(+{}文)", wage_paid);
                        }
                        TownVenue::WinehouseInn2F => {
                            let mut tmp = 0u32;
                            let w = sc.dynamic_wage_wen(SectorKind::Kitchen, 28);
                            wage_paid = sc.treasuries.pay_wage(SectorKind::Kitchen, &mut tmp, w);
                            let save = wage_paid / 6;
                            r.copper_wen = r.copper_wen.saturating_add(wage_paid - save);
                            if let Some(hh) = self.households.get_mut(r.household_id as usize) {
                                hh.shared_savings_wen = hh.shared_savings_wen.saturating_add(save);
                            }
                            r.latest_diary_zh = format!("酒楼二楼整理客栈卧房(+{}文)", wage_paid);
                        }
                        _ => {
                            let mut tmp = 0u32;
                            let w = sc.dynamic_wage_wen(SectorKind::YamenGranary, 26);
                            wage_paid =
                                sc.treasuries
                                    .pay_wage(SectorKind::YamenGranary, &mut tmp, w);
                            let save = wage_paid / 6;
                            r.copper_wen = r.copper_wen.saturating_add(wage_paid - save);
                            if let Some(hh) = self.households.get_mut(r.household_id as usize) {
                                hh.shared_savings_wen = hh.shared_savings_wen.saturating_add(save);
                            }
                            r.latest_diary_zh =
                                format!("{}作坊营生(+{}文)", r.work_venue.name_zh(), wage_paid);
                        }
                    }
                    let _ = wage_paid;
                    let work_comm = work_comm_override.unwrap_or_else(|| match r.work_venue {
                        TownVenue::WestGrainField | TownVenue::WatermillGranary => {
                            SupplyCommodity::MilledFlour
                        }
                        TownVenue::SouthFisheryPier => SupplyCommodity::FreshCarp,
                        TownVenue::IronSmithy => SupplyCommodity::ForgedBlades,
                        TownVenue::ApothecaryHall => SupplyCommodity::HealingElixirs,
                        TownVenue::TextileWorkshop => {
                            if self.weather == AmbientWeather::SummerHeat {
                                SupplyCommodity::SummerGauze
                            } else {
                                SupplyCommodity::WovenCloth
                            }
                        }
                        TownVenue::PublicBathhouse => SupplyCommodity::MugwortHerbs,
                        TownVenue::LatrineNorth => SupplyCommodity::BambooPaper,
                        TownVenue::ShrineTemple => SupplyCommodity::TempleIncense,
                        TownVenue::CanalWharf => SupplyCommodity::CeladonWare,
                        TownVenue::WinehouseInn2F => SupplyCommodity::LampOil,
                        _ => SupplyCommodity::WovenCloth,
                    });
                    fx_cue = Some((
                        CivicActionKind::CraftAtStation,
                        None,
                        Some(work_comm),
                        None,
                        None,
                    ));
                } else {
                    let wage = 22u32.min(gastronomy.guild_kitchen_copper);
                    gastronomy.guild_kitchen_copper -= wage;
                    let save = wage / 4;
                    r.copper_wen = r.copper_wen.saturating_add(wage - save);
                    if let Some(hh) = self.households.get_mut(r.household_id as usize) {
                        hh.shared_savings_wen = hh.shared_savings_wen.saturating_add(save);
                    }
                    r.latest_diary_zh = format!("{}作坊营生(+{}文)", r.work_venue.name_zh(), wage);
                }
            }
            LiveActivityGoal::PerformingStage => {
                // Performer wage strictly from `SectorKind::Theater` treasury (`L6`) + adaptive lute craft!
                r.craft_skill_bps = r.craft_skill_bps.saturating_add(30).min(10_000);
                r.leisure_bps = r.leisure_bps.saturating_sub(1_200);
                r.thirst_bps = r.thirst_bps.saturating_sub(700);
                let wage = if let Some(sc) = supply_chain.as_deref_mut() {
                    let mut tmp = 0u32;
                    let crafted = sc
                        .venues
                        .select_adaptive_bom_recipe(&[SectorBomRecipe::CraftMusicalLute])
                        .is_some_and(|rec| {
                            let wbps = sc.wage_bps[rec.sector() as usize];
                            sc.venues.execute_bom_step_with_wage_bps(
                                rec,
                                &mut sc.treasuries,
                                &mut tmp,
                                wbps,
                            )
                        });
                    if crafted {
                        r.copper_wen = r.copper_wen.saturating_add(tmp);
                        tmp
                    } else {
                        let w = sc.dynamic_wage_wen(SectorKind::Theater, 28);
                        sc.treasuries
                            .pay_wage(SectorKind::Theater, &mut r.copper_wen, w)
                    }
                } else {
                    let w = 22u32.min(gastronomy.guild_kitchen_copper);
                    gastronomy.guild_kitchen_copper -= w;
                    r.copper_wen = r.copper_wen.saturating_add(w);
                    w
                };
                r.status_zh = "清河瓦舍登台说书演戏";
                r.latest_diary_zh = format!("勾栏瓦舍登台演艺(+{}文)", wage);
                fx_cue = Some((
                    CivicActionKind::WatchPerformance,
                    None,
                    Some(SupplyCommodity::MusicalLutes),
                    None,
                    None,
                ));
            }
            LiveActivityGoal::WatchingTheater => {
                // Unified `PARITY-3` theater ticket -> 2% tax -> `YamenGranary`, net -> `Theater` (`L6`)!
                const TICKET_WEN: u32 = crate::character_kernel::CIVIC_THEATER_TICKET_WEN;
                let bought = if let Some(sc) = supply_chain.as_deref_mut() {
                    let mut needs = r.to_character_needs();
                    let outcome = execute_civic_action(
                        CivicActionKind::WatchPerformance,
                        CivicActorMut {
                            needs: &mut needs,
                            purse_wen: &mut r.copper_wen,
                            reserved_latrine_stall: &mut r.reserved_latrine_stall,
                            is_protagonist: false,
                        },
                        Some(SupplyVenueId::WaziTheater),
                        sc,
                        gastronomy,
                        0,
                    );
                    if outcome.succeeded() {
                        r.apply_character_needs(&needs);
                        true
                    } else {
                        false
                    }
                } else if r.copper_wen >= TICKET_WEN {
                    r.copper_wen -= TICKET_WEN;
                    gastronomy.guild_kitchen_copper =
                        gastronomy.guild_kitchen_copper.saturating_add(TICKET_WEN);
                    r.leisure_bps = r.leisure_bps.saturating_sub(4_400);
                    r.stress_bps = r.stress_bps.saturating_sub(950);
                    r.social_bps = r.social_bps.saturating_add(520).min(10_000);
                    true
                } else {
                    false
                };
                if bought {
                    r.theater_visits = r.theater_visits.saturating_add(1);
                    self.total_theater_visits_live =
                        self.total_theater_visits_live.saturating_add(1);
                    r.status_zh = "勾栏瓦舍听戏喝彩";
                    r.latest_diary_zh = format!("清河瓦舍购票听戏(-{}文·怡情)", TICKET_WEN);
                    fx_cue = Some((
                        CivicActionKind::WatchPerformance,
                        None,
                        Some(SupplyCommodity::MusicalLutes),
                        None,
                        None,
                    ));
                } else {
                    r.status_zh = "瓦舍门外驻足听曲";
                }
            }
            LiveActivityGoal::ToiletryRelief => {
                // Strict privacy-screened stall reservation (`L3` + `PARITY-3`, zero street relief!)
                let base_stall = if r.target_venue == TownVenue::LatrineSouth {
                    3u8
                } else {
                    0u8
                };
                if let Some(sc) = supply_chain.as_deref_mut() {
                    if let Some(s) =
                        reserve_latrine_stall(&mut sc.sanitation, base_stall, 3, ri as u8)
                    {
                        r.reserved_latrine_stall = Some(s);
                        r.dwell_ticks = 110;
                        r.status_zh = "净房隔间如厕";
                        r.latest_diary_zh = "赴净房隔间如厕·注重洁净".to_owned();
                    } else {
                        // All 3 stalls occupied: wait politely outside `影壁` screen!
                        r.dwell_ticks = 45;
                        r.status_zh = "净房影壁外候位";
                    }
                } else {
                    r.bladder_bps = 350;
                    r.toiletry_visits = r.toiletry_visits.saturating_add(1);
                    r.needs_handwash = true;
                    self.total_toiletry_visits_live =
                        self.total_toiletry_visits_live.saturating_add(1);
                    r.status_zh = "净房如厕毕";
                    r.latest_diary_zh = "净房如厕毕准备净手".to_owned();
                }
            }
            LiveActivityGoal::FetchingWater => {
                // Handwash follow-up OR free well-washing routed through `PARITY-3` `WashAtWell`!
                let was_handwash = r.needs_handwash;
                if let Some(sc) = supply_chain.as_deref_mut() {
                    let mut needs = r.to_character_needs();
                    let _ = execute_civic_action(
                        CivicActionKind::WashAtWell,
                        CivicActorMut {
                            needs: &mut needs,
                            purse_wen: &mut r.copper_wen,
                            reserved_latrine_stall: &mut r.reserved_latrine_stall,
                            is_protagonist: false,
                        },
                        None,
                        sc,
                        gastronomy,
                        0,
                    );
                    r.apply_character_needs(&needs);
                } else if was_handwash {
                    r.needs_handwash = false;
                    r.hygiene_bps = r.hygiene_bps.saturating_add(550).min(10_000);
                } else {
                    r.hygiene_bps = r.hygiene_bps.saturating_add(2_400).min(10_000);
                    r.thirst_bps = r.thirst_bps.saturating_sub(1_200);
                }
                if was_handwash {
                    r.status_zh = "井台净手清润";
                    r.latest_diary_zh = "如厕毕井台清水净手".to_owned();
                } else {
                    r.baths_taken = r.baths_taken.saturating_add(1);
                    self.total_baths_taken_live = self.total_baths_taken_live.saturating_add(1);
                    r.status_zh = "井台汲水浣洗";
                    r.latest_diary_zh = "井台汲取清泉浣洗".to_owned();
                }
                fx_cue = Some((
                    CivicActionKind::WashAtWell,
                    None,
                    Some(SupplyCommodity::CleanWater),
                    None,
                    None,
                ));
            }
            LiveActivityGoal::BathingWashing => {
                // Public Song Bathhouse (`清泉混堂`): unified `PARITY-3` `BatheInTub` transaction!
                let mut bath_outcome = None;
                let served = if let Some(sc) = supply_chain.as_deref_mut() {
                    let mut needs = r.to_character_needs();
                    let outcome = execute_civic_action(
                        CivicActionKind::BatheInTub,
                        CivicActorMut {
                            needs: &mut needs,
                            purse_wen: &mut r.copper_wen,
                            reserved_latrine_stall: &mut r.reserved_latrine_stall,
                            is_protagonist: false,
                        },
                        Some(SupplyVenueId::PublicBathhouse),
                        sc,
                        gastronomy,
                        0,
                    );
                    if outcome.succeeded() {
                        r.apply_character_needs(&needs);
                        bath_outcome = Some(outcome);
                        true
                    } else {
                        false
                    }
                } else if r.copper_wen >= 12 {
                    r.copper_wen -= 12;
                    gastronomy.guild_kitchen_copper =
                        gastronomy.guild_kitchen_copper.saturating_add(12);
                    r.hygiene_bps = r.hygiene_bps.saturating_add(4_400).min(10_000);
                    r.warmth_bps = 5_600;
                    r.stress_bps = r.stress_bps.saturating_sub(950);
                    r.fatigue_bps = r.fatigue_bps.saturating_sub(650);
                    r.needs_handwash = false;
                    true
                } else {
                    false
                };
                if served {
                    r.baths_taken = r.baths_taken.saturating_add(1);
                    self.total_baths_taken_live = self.total_baths_taken_live.saturating_add(1);
                    r.status_zh = "清泉混堂热水沐浴";
                    r.latest_diary_zh = "清泉混堂热水沐浴·神清气爽".to_owned();
                    fx_cue = Some((
                        CivicActionKind::BatheInTub,
                        bath_outcome,
                        bath_outcome.and_then(|o| o.commodity_used),
                        None,
                        None,
                    ));
                } else {
                    // Strict stockout/purse refusal: zero ex-nihilo hot bath!
                    r.status_zh = "混堂炭尽暂候补柴";
                }
            }
            LiveActivityGoal::ApparelPurchase => {
                // Unified `PARITY-3` + `SKU-5` seasonal `BuyApparel` (`SummerGauze` / `WinterCloaks` / `WorkTunics`)!
                let apparel_mode: u8 =
                    if self.weather == AmbientWeather::SummerHeat && !r.has_summer_gauze {
                        1
                    } else if self.weather == AmbientWeather::CrispColdWind && !r.has_winter_cloak {
                        0
                    } else if r.apparel_wear_bps < 5_400 {
                        2
                    } else {
                        0
                    };
                let (fee_wen, label_zh) = match apparel_mode {
                    1 => (
                        crate::character_kernel::CIVIC_SUMMER_GAUZE_WEN,
                        "锦绣布庄置办蝉翼暑纱衣",
                    ),
                    2 => (
                        crate::character_kernel::CIVIC_WORK_TUNIC_WEN,
                        "锦绣布庄置办青布工衣",
                    ),
                    _ => (
                        crate::character_kernel::CIVIC_WINTER_CLOAK_WEN,
                        "锦绣布庄置办宋锦寒氅",
                    ),
                };
                let bought = if let Some(sc) = supply_chain.as_deref_mut() {
                    let mut needs = r.to_character_needs();
                    let outcome = execute_civic_action(
                        CivicActionKind::BuyApparel,
                        CivicActorMut {
                            needs: &mut needs,
                            purse_wen: &mut r.copper_wen,
                            reserved_latrine_stall: &mut r.reserved_latrine_stall,
                            is_protagonist: false,
                        },
                        Some(SupplyVenueId::TextileWorkshop),
                        sc,
                        gastronomy,
                        apparel_mode,
                    );
                    if outcome.succeeded() {
                        r.apply_character_needs(&needs);
                        true
                    } else {
                        false
                    }
                } else if r.copper_wen >= fee_wen {
                    r.copper_wen -= fee_wen;
                    gastronomy.guild_kitchen_copper =
                        gastronomy.guild_kitchen_copper.saturating_add(fee_wen);
                    if apparel_mode == 1 {
                        r.has_summer_gauze = true;
                        r.warmth_bps = r.warmth_bps.min(5_200);
                    } else if apparel_mode == 0 {
                        r.has_winter_cloak = true;
                        r.warmth_bps = r.warmth_bps.max(5_400);
                    }
                    r.apparel_wear_bps = 9_600;
                    true
                } else {
                    false
                };
                if bought {
                    r.cloaks_bought = r.cloaks_bought.saturating_add(1);
                    self.total_cloaks_bought_live = self.total_cloaks_bought_live.saturating_add(1);
                    r.status_zh = label_zh;
                    r.latest_diary_zh = format!("{label_zh}(-{fee_wen}文)");
                    let apparel_comm = match apparel_mode {
                        1 => SupplyCommodity::SummerGauze,
                        2 => SupplyCommodity::WorkTunics,
                        _ => SupplyCommodity::WinterCloaks,
                    };
                    fx_cue = Some((
                        CivicActionKind::BuyApparel,
                        None,
                        Some(apparel_comm),
                        None,
                        None,
                    ));
                } else {
                    r.status_zh = "布庄询价未购";
                }
            }
            LiveActivityGoal::TempleWorship => {
                // Wave-9 (`SKU-5`): Route shrine worship through conserved `OfferIncense` (`TempleIncense`)!
                let offered = if let Some(sc) = supply_chain.as_deref_mut() {
                    let mut needs = r.to_character_needs();
                    let outcome = execute_civic_action(
                        CivicActionKind::OfferIncense,
                        CivicActorMut {
                            needs: &mut needs,
                            purse_wen: &mut r.copper_wen,
                            reserved_latrine_stall: &mut r.reserved_latrine_stall,
                            is_protagonist: false,
                        },
                        Some(SupplyVenueId::ApothecaryHall),
                        sc,
                        gastronomy,
                        0,
                    );
                    if outcome.succeeded() {
                        r.apply_character_needs(&needs);
                        true
                    } else {
                        r.stress_bps = r.stress_bps.saturating_sub(750);
                        r.leisure_bps = r.leisure_bps.saturating_sub(1_600);
                        false
                    }
                } else {
                    r.stress_bps = r.stress_bps.saturating_sub(1_100);
                    r.leisure_bps = r.leisure_bps.saturating_sub(2_400);
                    r.social_bps = r.social_bps.saturating_add(320).min(10_000);
                    false
                };
                r.worship_visits = r.worship_visits.saturating_add(1);
                self.total_worship_visits_live = self.total_worship_visits_live.saturating_add(1);
                r.status_zh = if offered {
                    "西竹古刹焚檀香祈福"
                } else {
                    "西竹古刹清心静礼"
                };
                r.latest_diary_zh = if offered {
                    "西竹古刹焚线香礼敬·心境澄明".to_owned()
                } else {
                    "西竹古刹默礼静心".to_owned()
                };
                if offered {
                    fx_cue = Some((
                        CivicActionKind::OfferIncense,
                        None,
                        Some(SupplyCommodity::TempleIncense),
                        None,
                        None,
                    ));
                }
            }
            LiveActivityGoal::MarketShopping => {
                // Buy real flour/charcoal OR household essentials (`LampOil`/`TempleIncense`) into pantry (`L2`/`SKU-5`)!
                if let Some(sc) = supply_chain.as_deref_mut() {
                    let hh_idx = usize::from(r.household_id);
                    let bought_food = sc.pantries.buy_pantry_provisions(
                        hh_idx,
                        &mut r.copper_wen,
                        &mut sc.venues,
                        &mut sc.treasuries,
                    );
                    if bought_food {
                        r.status_zh = "采买粮面薪炭入家厨";
                        r.latest_diary_zh = "市集采买麦面松炭补足家厨".to_owned();
                        fx_cue = Some((
                            CivicActionKind::TradeAtCounter,
                            None,
                            Some(SupplyCommodity::MilledFlour),
                            None,
                            None,
                        ));
                    } else if sc.pantries.buy_household_essentials(
                        hh_idx,
                        &mut r.copper_wen,
                        &mut sc.venues,
                        &mut sc.treasuries,
                    ) {
                        r.status_zh = "采买灯油线香入宅";
                        r.latest_diary_zh = "市集采买灯油线香日用百货".to_owned();
                        fx_cue = Some((
                            CivicActionKind::BuyHouseholdSku,
                            None,
                            Some(SupplyCommodity::LampOil),
                            None,
                            None,
                        ));
                    }
                }
            }
            LiveActivityGoal::StreetPatrol => {
                // Yamen commercial tax pays civic watchman/constable stipends (closed fiscal loop,
                // falling back cleanly to conserved `YamenGranary` treasury if `yamen_tax_treasury_wen` is low!)
                let mut stipend = 18u32.min(self.yamen_tax_treasury_wen);
                self.yamen_tax_treasury_wen -= stipend;
                if stipend < 18
                    && let Some(sc) = supply_chain.as_deref_mut()
                {
                    let mut extra = 0u32;
                    let paid =
                        sc.treasuries
                            .pay_wage(SectorKind::YamenGranary, &mut extra, 18 - stipend);
                    stipend = stipend.saturating_add(paid);
                }
                r.copper_wen = r.copper_wen.saturating_add(stipend);
                r.latest_diary_zh = format!("打更巡街领衙署俸禄{}文", stipend);
            }
            LiveActivityGoal::ClinicTreatment => {
                let mut fee = crate::character_kernel::CIVIC_CLINIC_FEE_WEN.min(r.copper_wen);
                if let Some(sc) = supply_chain.as_deref_mut() {
                    let mut needs = r.to_character_needs();
                    let outcome = execute_civic_action(
                        CivicActionKind::ClinicTreatment,
                        CivicActorMut {
                            needs: &mut needs,
                            purse_wen: &mut r.copper_wen,
                            reserved_latrine_stall: &mut r.reserved_latrine_stall,
                            is_protagonist: false,
                        },
                        Some(SupplyVenueId::ApothecaryHall),
                        sc,
                        gastronomy,
                        0,
                    );
                    if outcome.succeeded() {
                        r.apply_character_needs(&needs);
                        fee = outcome.copper_paid_wen;
                    } else {
                        let _ = sc.treasuries.collect_revenue(
                            &mut r.copper_wen,
                            SectorKind::Apothecary,
                            fee,
                            200,
                        );
                        r.health_bps = r.health_bps.saturating_add(2_600).min(10_000);
                        r.stress_bps = r.stress_bps.saturating_sub(1_200);
                    }
                } else {
                    r.copper_wen -= fee;
                    gastronomy.guild_kitchen_copper =
                        gastronomy.guild_kitchen_copper.saturating_add(fee);
                    r.health_bps = r.health_bps.saturating_add(2_600).min(10_000);
                    r.stress_bps = r.stress_bps.saturating_sub(1_200);
                }
                r.clinic_visits = r.clinic_visits.saturating_add(1);
                self.total_clinic_treatments_live += 1;
                r.status_zh = "服汤药回春安康";
                r.latest_diary_zh = format!("回春堂诊脉抓药(-{}文·康健)", fee);
                fx_cue = Some((
                    CivicActionKind::ClinicTreatment,
                    None,
                    Some(SupplyCommodity::HealingElixirs),
                    None,
                    None,
                ));
            }
            LiveActivityGoal::SleepingIndoors => {
                // Unified `PARITY-3` `SleepOnBed` (NO magic hygiene recovery during sleep!)
                if let Some(sc) = supply_chain.as_deref_mut() {
                    let mut needs = r.to_character_needs();
                    let _ = execute_civic_action(
                        CivicActionKind::SleepOnBed,
                        CivicActorMut {
                            needs: &mut needs,
                            purse_wen: &mut r.copper_wen,
                            reserved_latrine_stall: &mut r.reserved_latrine_stall,
                            is_protagonist: false,
                        },
                        Some(SupplyVenueId::HouseholdQuarter),
                        sc,
                        gastronomy,
                        0,
                    );
                    r.apply_character_needs(&needs);
                } else {
                    r.fatigue_bps = r.fatigue_bps.saturating_sub(2_600);
                    r.stress_bps = r.stress_bps.saturating_sub(800);
                }
                r.latest_diary_zh = "归安居坊民居安寝·养足精神".to_owned();
                fx_cue = Some((
                    CivicActionKind::SleepOnBed,
                    None,
                    Some(SupplyCommodity::LampOil),
                    None,
                    None,
                ));
            }
            LiveActivityGoal::InnLodging => {
                // Unified `PARITY-3` 2F `清河酒楼 · 客栈卧房` lodging (`L2`, conserved fee -> Kitchen/Yamen, NO magic hygiene!)
                if let Some(sc) = supply_chain.as_deref_mut() {
                    let mut needs = r.to_character_needs();
                    let outcome = execute_civic_action(
                        CivicActionKind::SleepOnBed,
                        CivicActorMut {
                            needs: &mut needs,
                            purse_wen: &mut r.copper_wen,
                            reserved_latrine_stall: &mut r.reserved_latrine_stall,
                            is_protagonist: false,
                        },
                        Some(SupplyVenueId::TavernKitchen),
                        sc,
                        gastronomy,
                        0,
                    );
                    if outcome.succeeded() {
                        r.apply_character_needs(&needs);
                    } else {
                        let fee = crate::character_kernel::CIVIC_INN_BED_FEE_WEN.min(r.copper_wen);
                        let _ = sc.treasuries.collect_revenue(
                            &mut r.copper_wen,
                            SectorKind::Kitchen,
                            fee,
                            200,
                        );
                        r.fatigue_bps = r.fatigue_bps.saturating_sub(2_600);
                        r.stress_bps = r.stress_bps.saturating_sub(800);
                    }
                } else {
                    let fee = crate::character_kernel::CIVIC_INN_BED_FEE_WEN.min(r.copper_wen);
                    r.copper_wen -= fee;
                    gastronomy.guild_kitchen_copper =
                        gastronomy.guild_kitchen_copper.saturating_add(fee);
                    r.fatigue_bps = r.fatigue_bps.saturating_sub(2_600);
                    r.stress_bps = r.stress_bps.saturating_sub(800);
                }
                r.inn_nights = r.inn_nights.saturating_add(1);
                self.total_inn_nights_live = self.total_inn_nights_live.saturating_add(1);
                r.status_zh = "清河酒楼二楼客栈安歇";
                r.latest_diary_zh = "清河酒楼二楼客栈投宿安寝".to_owned();
                fx_cue = Some((
                    CivicActionKind::SleepOnBed,
                    None,
                    Some(SupplyCommodity::LampOil),
                    None,
                    None,
                ));
            }
            LiveActivityGoal::HouseholdSupper => {
                // M67 / L2 Household evening commensality: strictly consumes real pantry grain+fuel
                // when coupled to `SupplyChainState` (zero ex-nihilo meals!)
                let hh_id = r.household_id;
                let ate = if let Some(sc) = supply_chain.as_deref_mut() {
                    if sc.pantries.consume_household_supper(usize::from(hh_id)) {
                        true
                    } else if sc.pantries.buy_pantry_provisions(
                        usize::from(hh_id),
                        &mut r.copper_wen,
                        &mut sc.venues,
                        &mut sc.treasuries,
                    ) {
                        sc.pantries.consume_household_supper(usize::from(hh_id))
                    } else {
                        false
                    }
                } else {
                    true
                };
                if ate {
                    r.hunger_bps = r.hunger_bps.saturating_sub(3_200);
                    r.thirst_bps = r.thirst_bps.saturating_sub(2_400);
                    r.bladder_bps = r.bladder_bps.saturating_add(650).min(10_000);
                    r.social_bps = r.social_bps.saturating_add(650).min(10_000);
                    r.stress_bps = r.stress_bps.saturating_sub(520);
                    r.household_suppers = r.household_suppers.saturating_add(1);
                    r.status_zh = "酉时阖家共进晚膳";
                    r.latest_diary_zh = "酉时与家亲围炉共膳·天伦叙话".to_owned();
                    self.total_household_suppers_live += 1;
                    // Record reciprocal household dining bond in the Dunbar social adjacency matrix
                    let res_len = self.residents.len();
                    for oj in 0..res_len {
                        if oj != ri && self.residents[oj].household_id == hh_id {
                            let ab = ri * LIVING_RESIDENT_COUNT + oj;
                            let ba = oj * LIVING_RESIDENT_COUNT + ri;
                            self.social_adj[ab] = self.social_adj[ab].saturating_add(2);
                            self.social_adj[ba] = self.social_adj[ba].saturating_add(2);
                        }
                    }
                } else {
                    r.status_zh = "家厨暂罄待采买";
                }
            }
            LiveActivityGoal::KinSickCare => {
                // M67 Kin sick-care medicine dispatch: fetch conserved elixir & nurse ill kin!
                let hh_id = r.household_id;
                let fee = 16u32.min(r.copper_wen);
                if let Some(sc) = supply_chain.as_deref_mut() {
                    if !sc.dispense_clinic_elixir(&mut r.copper_wen, fee) {
                        let _ = sc.treasuries.collect_revenue(
                            &mut r.copper_wen,
                            SectorKind::Apothecary,
                            fee,
                            200,
                        );
                    }
                } else {
                    r.copper_wen -= fee;
                    gastronomy.guild_kitchen_copper =
                        gastronomy.guild_kitchen_copper.saturating_add(fee);
                }
                r.kin_cares_done = r.kin_cares_done.saturating_add(1);
                r.social_bps = r.social_bps.saturating_add(500).min(10_000);
                r.status_zh = "归家奉汤药照料病亲";
                r.latest_diary_zh = format!("赴回春堂代病亲抓药(-{}文)", fee);
                self.total_kin_sick_cares_live += 1;
                let res_len = self.residents.len();
                for oj in 0..res_len {
                    if oj != ri
                        && self.residents[oj].household_id == hh_id
                        && self.residents[oj].health_bps < 7_600
                    {
                        self.residents[oj].health_bps = self.residents[oj]
                            .health_bps
                            .saturating_add(1_800)
                            .min(10_000);
                        self.residents[oj].stress_bps =
                            self.residents[oj].stress_bps.saturating_sub(900);
                        let ab = ri * LIVING_RESIDENT_COUNT + oj;
                        let ba = oj * LIVING_RESIDENT_COUNT + ri;
                        self.social_adj[ab] = self.social_adj[ab].saturating_add(3);
                        self.social_adj[ba] = self.social_adj[ba].saturating_add(3);
                    }
                }
            }
            LiveActivityGoal::GranaryRelief => {
                // M67 Northern Song `常平仓 / 居养院` public welfare relief (strictly conserved
                // transfer + real grain draw from `WatermillGranary` when coupled!)
                if let Some(sc) = supply_chain {
                    let _ = sc.issue_granary_relief(2);
                }
                let grant = 36u32.min(self.yamen_tax_treasury_wen);
                self.yamen_tax_treasury_wen -= grant;
                r.copper_wen = r.copper_wen.saturating_add(grant);
                r.hunger_bps = r.hunger_bps.saturating_sub(4_600);
                r.thirst_bps = r.thirst_bps.saturating_sub(2_400);
                r.stress_bps = r.stress_bps.saturating_sub(800);
                r.relief_received = r.relief_received.saturating_add(1);
                r.status_zh = "常平仓领平价义粮";
                r.latest_diary_zh = format!("常平仓·居养院济困赈粮(+{}文)", grant);
                self.total_granary_relief_events += 1;
                self.total_granary_relief_wen += u64::from(grant);
            }
            LiveActivityGoal::PlayingGoChess => {
                r.leisure_bps = r.leisure_bps.saturating_sub(2_600);
                r.stress_bps = r.stress_bps.saturating_sub(850);
                r.social_bps = r.social_bps.saturating_add(420).min(10_000);
                r.status_zh = "手谈对弈·纹枰论道";
                r.latest_diary_zh = "与同好纹枰手谈一局·神思清朗".to_owned();
                fx_cue = Some((
                    CivicActionKind::BuyHouseholdSku,
                    None,
                    None,
                    None,
                    Some(jianghu_core::ontology::SKU_YANGZHOU_LACQUER_BOX),
                ));
            }
            LiveActivityGoal::CalligraphyPainting => {
                r.leisure_bps = r.leisure_bps.saturating_sub(2_200);
                r.stress_bps = r.stress_bps.saturating_sub(900);
                r.craft_skill_bps = r.craft_skill_bps.saturating_add(25).min(10_000);
                r.status_zh = "挥毫丹青·落墨成趣";
                r.latest_diary_zh = "栖霞书院挥毫作画·雅兴盎然".to_owned();
                fx_cue = Some((
                    CivicActionKind::BuyHouseholdSku,
                    None,
                    Some(SupplyCommodity::StationeryScrolls),
                    None,
                    None,
                ));
            }
            LiveActivityGoal::LaundryAtWell => {
                r.apparel_wear_bps = r.apparel_wear_bps.saturating_add(2_400).min(9_800);
                r.hygiene_bps = r.hygiene_bps.saturating_add(1_400).min(10_000);
                r.status_zh = "井台浣衣·清泉洁裳";
                r.latest_diary_zh = "清河井台汲水浣洗衣衫".to_owned();
                fx_cue = Some((
                    CivicActionKind::WashAtWell,
                    None,
                    Some(SupplyCommodity::CleanWater),
                    None,
                    None,
                ));
            }
            LiveActivityGoal::PlayingMusic => {
                r.leisure_bps = r.leisure_bps.saturating_sub(3_200);
                r.stress_bps = r.stress_bps.saturating_sub(950);
                r.social_bps = r.social_bps.saturating_add(400).min(10_000);
                if ri == 35 {
                    let wage = if let Some(sc) = supply_chain.as_deref_mut() {
                        let mut tmp = 0u32;
                        let crafted = sc
                            .venues
                            .select_adaptive_bom_recipe(&[SectorBomRecipe::CraftMusicalLute])
                            .is_some_and(|rec| {
                                let wbps = sc.wage_bps[rec.sector() as usize];
                                sc.venues.execute_bom_step_with_wage_bps(
                                    rec,
                                    &mut sc.treasuries,
                                    &mut tmp,
                                    wbps,
                                )
                            });
                        if crafted {
                            r.copper_wen = r.copper_wen.saturating_add(tmp);
                            tmp
                        } else {
                            let w = sc.dynamic_wage_wen(SectorKind::Theater, 22);
                            sc.treasuries
                                .pay_wage(SectorKind::Theater, &mut r.copper_wen, w)
                        }
                    } else {
                        let w = 16u32.min(gastronomy.guild_kitchen_copper);
                        gastronomy.guild_kitchen_copper -= w;
                        r.copper_wen = r.copper_wen.saturating_add(w);
                        w
                    };
                    r.craft_skill_bps = r.craft_skill_bps.saturating_add(35).min(10_000);
                    r.status_zh = "瓦舍抚琵琶奏宋词雅乐";
                    r.latest_diary_zh = format!("瓦舍琵琶弹唱领赏钱(+{}文)", wage);
                } else {
                    r.status_zh = "瓦舍丝竹合奏雅集";
                    r.latest_diary_zh = "清河瓦舍抚琴品乐·陶冶性情".to_owned();
                }
                fx_cue = Some((
                    CivicActionKind::BuyHouseholdSku,
                    None,
                    Some(SupplyCommodity::MusicalLutes),
                    None,
                    None,
                ));
            }
            LiveActivityGoal::PeddlingWares => {
                let earnings = if let Some(sc) = supply_chain.as_deref_mut() {
                    sc.treasuries
                        .pay_wage(SectorKind::Textile, &mut r.copper_wen, 16)
                } else {
                    let w = 14u32.min(gastronomy.guild_kitchen_copper);
                    gastronomy.guild_kitchen_copper -= w;
                    r.copper_wen = r.copper_wen.saturating_add(w);
                    w
                };
                r.social_bps = r.social_bps.saturating_add(280).min(10_000);
                r.status_zh = "摇鼓货郎走街售百货";
                r.latest_diary_zh = format!(
                    "摇拨浪鼓沿{}售杂货(+{}文)",
                    r.target_venue.name_zh(),
                    earnings
                );
                fx_cue = Some((
                    CivicActionKind::TradeAtCounter,
                    None,
                    Some(SupplyCommodity::SpicesSalt),
                    None,
                    None,
                ));
            }
            LiveActivityGoal::BrowsingNightMarket => {
                const SKU_POOL: [SupplyCommodity; 4] = [
                    SupplyCommodity::LampOil,
                    SupplyCommodity::CeladonWare,
                    SupplyCommodity::StationeryScrolls,
                    SupplyCommodity::TempleIncense,
                ];
                let pick = SKU_POOL[(ri + usize::from(day)) % SKU_POOL.len()];
                if let Some(sc) = supply_chain {
                    let mut needs = r.to_character_needs();
                    let outcome = execute_civic_action(
                        CivicActionKind::BuyHouseholdSku,
                        CivicActorMut {
                            needs: &mut needs,
                            purse_wen: &mut r.copper_wen,
                            reserved_latrine_stall: &mut r.reserved_latrine_stall,
                            is_protagonist: false,
                        },
                        Some(SupplyVenueId::MarketStalls),
                        sc,
                        gastronomy,
                        pick as u8,
                    );
                    if outcome.succeeded() {
                        r.apply_character_needs(&needs);
                        r.status_zh = "州桥夜市购得百货佳品";
                        r.latest_diary_zh = format!(
                            "州桥夜市购【{}】(-{}文)",
                            pick.name_zh(),
                            outcome.copper_paid_wen
                        );
                        fx_cue = Some((
                            CivicActionKind::BuyHouseholdSku,
                            Some(outcome),
                            Some(pick),
                            None,
                            None,
                        ));
                    } else {
                        r.leisure_bps = r.leisure_bps.saturating_sub(2_000);
                        r.stress_bps = r.stress_bps.saturating_sub(500);
                        r.status_zh = "州桥夜市游逛赏灯市";
                    }
                } else {
                    r.leisure_bps = r.leisure_bps.saturating_sub(2_400);
                    r.stress_bps = r.stress_bps.saturating_sub(700);
                    r.status_zh = "州桥夜市游逛赏灯市";
                }
            }
            LiveActivityGoal::MonasticSutra => {
                r.stress_bps = r.stress_bps.saturating_sub(1_000);
                r.leisure_bps = r.leisure_bps.saturating_sub(1_600);
                r.status_zh = "西竹古刹诵经晨课";
                r.latest_diary_zh = "西竹古刹敲磬诵经·清心禅定".to_owned();
                fx_cue = Some((
                    CivicActionKind::OfferIncense,
                    None,
                    Some(SupplyCommodity::TempleIncense),
                    None,
                    None,
                ));
            }
            _ => {}
        }

        if let Some((action, outcome, comm_hint, dish_hint, direct_sku)) = fx_cue
            && let Some(ring) = sku_fx
        {
            let r_snap = &self.residents[ri];
            let (sku_id, commodity, dish_id, profile) = if let Some(ds) = direct_sku {
                let (sid, prof) = resolve_finished_sku_fx(ds);
                (sid, comm_hint, dish_hint, prof)
            } else {
                resolve_civic_sku_fx(action, outcome.as_ref(), comm_hint, dish_hint)
            };
            ring.push(SkuInteractionFxEvent {
                seq: 0,
                tick: tick as u32,
                actor_kind: SkuFxActorKind::QingheResident(r_snap.resident_id),
                actor_agent_idx: Some(r_snap.agent_idx),
                region: WorldRegionId::QingheTown,
                x_mm: pose.0,
                y_mm: pose.1,
                z_mm: pose.2,
                yaw_u16: pose.3,
                floor_level: pose.4,
                action,
                ontology_sku_id: sku_id,
                commodity,
                dish_id,
                profile,
            });
        }
    }

    pub fn write_hash(&self, h: &mut StateHasher) {
        h.u64(self.total_meals_bought_live);
        h.u64(self.total_takeouts_delivered_live);
        h.u64(self.total_chashou_greetings_live);
        h.u64(self.total_copper_spent_on_food);
        h.u64(self.total_toiletry_visits_live);
        h.u64(self.total_baths_taken_live);
        h.u64(self.total_theater_visits_live);
        h.u64(self.total_cloaks_bought_live);
        h.u64(self.total_rent_payments_live);
        h.u64(self.nav_whisker_steers);
        h.u64(self.nav_rvo_yields);
        h.u64(self.nav_congestion_replans);
        h.u64(self.nav_los_shortcuts);
        for r in &self.residents {
            h.u32(u32::from(r.hunger_bps));
            h.u32(u32::from(r.bladder_bps));
            h.u32(u32::from(r.hygiene_bps));
            h.u32(r.copper_wen);
            h.u8(r.goal as u8);
            h.u8(r.carried_prop as u8);
            h.u8(u8::from(r.has_summer_gauze));
        }
        for rc in &self.regional_citizens {
            h.i32(rc.x_mm);
            h.i32(rc.z_mm);
            h.u8(rc.goal as u8);
            h.u8(rc.carried_prop as u8);
            h.u8(u8::from(rc.is_indoors));
            h.u8(u8::from(rc.has_summer_gauze));
            h.u8(u8::from(rc.has_winter_cloak));
            if rc.region == WorldRegionId::LinanWestLake {
                h.u8(rc.id);
                h.i32(rc.y_mm);
                h.u32(u32::from(rc.yaw_u16));
                h.u8(rc.venue_idx);
                h.u32(u32::from(rc.dwell_ticks));
                h.u8(rc.lake_corner.unwrap_or(u8::MAX));
                h.u32(rc.lake_wait);
            }
        }
    }
}

fn build_initial_regional_citizens() -> Vec<RegionalCitizenLive> {
    let roster: [(WorldRegionId, &str, &str); 132] = [
        // Bianjing Imperial Avenue (`汴京御街`)
        (WorldRegionId::BianjingMetro, "蔡太学", "国子监博士"),
        (WorldRegionId::BianjingMetro, "白樊堂", "樊楼迎宾掌柜"),
        (WorldRegionId::BianjingMetro, "沈缎商", "御街彩帛客"),
        (WorldRegionId::BianjingMetro, "高瓦子", "瓦舍说书人"),
        (WorldRegionId::BianjingMetro, "包巡使", "开封府巡官"),
        (WorldRegionId::BianjingMetro, "柳画师", "翰林画院生"),
        // Suzhou Peach Terrace (`姑苏桃花坞`)
        (WorldRegionId::SuzhouPeachTerrace, "沈绣娘", "苏绣织锦师"),
        (WorldRegionId::SuzhouPeachTerrace, "唐才子", "桃花坞墨客"),
        (WorldRegionId::SuzhouPeachTerrace, "陆茗翁", "沧浪碧螺茶师"),
        (WorldRegionId::SuzhouPeachTerrace, "周画舫", "平江摇橹船家"),
        (WorldRegionId::SuzhouPeachTerrace, "林果农", "吴中蜜桃园丁"),
        (WorldRegionId::SuzhouPeachTerrace, "苏琵琶", "醉仙楼评弹女"),
        // Quanzhou Maritime Port (`泉州刺桐港`)
        (WorldRegionId::QuanzhouPort, "蒲市舶", "福建市舶司判官"),
        (WorldRegionId::QuanzhouPort, "阿里番商", "波斯乳香海商"),
        (WorldRegionId::QuanzhouPort, "陈舵头", "大宋福船船长"),
        (WorldRegionId::QuanzhouPort, "林挑夫", "刺桐码头装卸工"),
        (WorldRegionId::QuanzhouPort, "郑船匠", "福船水密隔舱匠"),
        (WorldRegionId::QuanzhouPort, "吴茶嫂", "海风茶肆女掌柜"),
        // Songshan Shaolin Monastery (`嵩山少林`)
        (WorldRegionId::SongshanShaolin, "玄慧禅师", "藏经阁首座"),
        (WorldRegionId::SongshanShaolin, "澄观武僧", "梅花桩教头"),
        (WorldRegionId::SongshanShaolin, "净明知客", "大雄宝殿知客僧"),
        (WorldRegionId::SongshanShaolin, "慧清火工", "斋堂素膳行者"),
        (WorldRegionId::SongshanShaolin, "法远药僧", "少林药局采药僧"),
        (WorldRegionId::SongshanShaolin, "悟真钟头", "晨钟暮鼓司钟僧"),
        // M69 Wave 1 — R14 Lin'an West Lake (`临安西湖 · 苏堤烟柳`)
        (WorldRegionId::LinanWestLake, "苏东坡门生", "西湖诗社词客"),
        (WorldRegionId::LinanWestLake, "宋五嫂", "西湖醋鱼名厨"),
        (WorldRegionId::LinanWestLake, "钱茶姑", "狮峰龙井炒茶娘"),
        (WorldRegionId::LinanWestLake, "顾画舫", "三潭月夜画舫师"),
        (WorldRegionId::LinanWestLake, "净慈慧僧", "南屏晚钟司钟僧"),
        (WorldRegionId::LinanWestLake, "林丝绸", "临安湖丝织造商"),
        // M69 Wave 1 — R15 Chengdu Brocade (`成都锦官 · 益州交子务`)
        (WorldRegionId::ChengduBrocade, "薛交子判", "益州交子务监官"),
        (WorldRegionId::ChengduBrocade, "薛涛女史", "望江竹笺制纸师"),
        (WorldRegionId::ChengduBrocade, "陈锦匠", "濯锦江蜀锦织师"),
        (WorldRegionId::ChengduBrocade, "张茶博士", "长嘴铜壶盖碗师"),
        (WorldRegionId::ChengduBrocade, "李椒商", "川西花椒茶马客"),
        (WorldRegionId::ChengduBrocade, "王竹编", "望江翠竹器匠"),
        // M69 Wave 1 — R16 Dunhuang Mogao (`河西敦煌 · 鸣沙石窟`)
        (WorldRegionId::DunhuangMogao, "康粟特", "河西粟特驼队首领"),
        (WorldRegionId::DunhuangMogao, "释画僧", "莫高壁画青金画师"),
        (WorldRegionId::DunhuangMogao, "安胡姬", "鸣沙驿馆胡乐舞姬"),
        (WorldRegionId::DunhuangMogao, "曹归义", "沙州归义军斥候"),
        (WorldRegionId::DunhuangMogao, "马驼户", "月牙泉养驼马夫"),
        (WorldRegionId::DunhuangMogao, "石玉商", "于阗和田玉行商"),
        // M70 Wave 2 — R17 Luoyang Longmen (`洛阳龙门 · 伊水石窟`)
        (
            WorldRegionId::LuoyangLongmen,
            "欧阳花谱",
            "洛阳牡丹品鉴名士",
        ),
        (
            WorldRegionId::LuoyangLongmen,
            "姚黄园丁",
            "御苑姚黄魏紫花匠",
        ),
        (
            WorldRegionId::LuoyangLongmen,
            "智严石匠",
            "奉先寺石窟修缮师",
        ),
        (
            WorldRegionId::LuoyangLongmen,
            "妙音礼僧",
            "龙门卢舍那司香僧",
        ),
        (
            WorldRegionId::LuoyangLongmen,
            "邵康节徒",
            "洛阳安乐窝讲学士",
        ),
        (WorldRegionId::LuoyangLongmen, "周鲤厨", "伊水黄河鲤鱼掌勺"),
        // M70 Wave 2 — R18 Yangzhou 24-Bridge (`扬州二十四桥 · 漕运盐坊`)
        (WorldRegionId::YangzhouCanal, "乔闸官", "真州复闸漕运监官"),
        (WorldRegionId::YangzhouCanal, "汪盐总", "两淮盐运司大盐商"),
        (WorldRegionId::YangzhouCanal, "杜箫客", "二十四桥吹箫词人"),
        (WorldRegionId::YangzhouCanal, "李漕头", "大运河万石粮船老大"),
        (WorldRegionId::YangzhouCanal, "谢玉匠", "扬州琢玉雕漆大师"),
        (WorldRegionId::YangzhouCanal, "何早茶", "淮扬烫干丝早茶掌柜"),
        // M70 Wave 2 — R19 Yanyun Frontier Pass (`燕云雄关 · 居庸烽燧`)
        (WorldRegionId::YanyunPass, "杨镇关", "居庸雄关禁军都头"),
        (WorldRegionId::YanyunPass, "张烽候", "燕云狼烟烽燧哨长"),
        (WorldRegionId::YanyunPass, "呼延马商", "北境茶马互市相马师"),
        (WorldRegionId::YanyunPass, "铁甲匠", "燕云步人甲锻造师"),
        (WorldRegionId::YanyunPass, "韩斥候", "古北口轻骑夜不收"),
        (WorldRegionId::YanyunPass, "赵驿卒", "河北边防急递铺驿卒"),
        // M71 Wave 3 Capstone — R20 Guangzhou Fanfang (`广州番坊 · 南海波斯市`)
        (
            WorldRegionId::GuangzhouFanfang,
            "蒲蕃长",
            "广州蕃坊蕃长判司",
        ),
        (
            WorldRegionId::GuangzhouFanfang,
            "萨曼香料商",
            "大食波斯乳香龙涎商",
        ),
        (
            WorldRegionId::GuangzhouFanfang,
            "陈市舶官",
            "广南市舶司抽解监官",
        ),
        (
            WorldRegionId::GuangzhouFanfang,
            "阿卜舵师",
            "南海三角帆蕃舶舵师",
        ),
        (
            WorldRegionId::GuangzhouFanfang,
            "梁荔枝娘",
            "岭南冰盏鲜荔茶娘",
        ),
        (
            WorldRegionId::GuangzhouFanfang,
            "黄珠商",
            "合浦南珠玳瑁行商",
        ),
        // M71 Wave 3 Capstone — R21 Mount Tai (`东岳泰山 · 十八盘南天门`)
        (
            WorldRegionId::TaishanAscent,
            "张碧霞道",
            "泰山碧霞元君祠道长",
        ),
        (
            WorldRegionId::TaishanAscent,
            "李封禅史",
            "大宋封禅御碑拓墨师",
        ),
        (
            WorldRegionId::TaishanAscent,
            "王挑山工",
            "十八盘铁肩担山行者",
        ),
        (
            WorldRegionId::TaishanAscent,
            "周朝山客",
            "齐鲁登岳祈福进香客",
        ),
        (
            WorldRegionId::TaishanAscent,
            "孙松茶翁",
            "南天门云海烹茶老翁",
        ),
        (WorldRegionId::TaishanAscent, "刘石刻匠", "东岳摩崖题刻石匠"),
        // M91 Wave 4 Frontier — R22 Mount Heng & Yuelu Academy (`南岳衡山 · 岳麓书院`, `荆湖南路`)
        (WorldRegionId::HengshanYuelu, "周山长", "岳麓书院理学山长"),
        (WorldRegionId::HengshanYuelu, "朱讲席", "赫曦台经义讲学先生"),
        (
            WorldRegionId::HengshanYuelu,
            "湘枫茶童",
            "爱晚亭君山银针茶童",
        ),
        (
            WorldRegionId::HengshanYuelu,
            "萧碑拓师",
            "御赐岳麓石牌坊拓墨师",
        ),
        (WorldRegionId::HengshanYuelu, "祝香客", "南岳祝融峰朝圣香客"),
        (WorldRegionId::HengshanYuelu, "贺书生", "湖湘游学举子"),
        // M91 Wave 4 Frontier — R23 Jianmen Pass (`剑门雄关 · 蜀道天梯`, `利州路`)
        (WorldRegionId::JianmenPass, "姜守备", "剑门雄关宋军把总"),
        (WorldRegionId::JianmenPass, "雷烽卒", "金牛栈道狼烟烽火兵"),
        (WorldRegionId::JianmenPass, "蜀骡夫", "利州蜀锦茶马帮头"),
        (WorldRegionId::JianmenPass, "铁栈匠", "悬崖栈道修桥木石匠"),
        (WorldRegionId::JianmenPass, "胡盐商", "川陕官盐行脚商客"),
        (WorldRegionId::JianmenPass, "樊哨官", "剑阁险关夜巡校尉"),
        // M91 Wave 4 Frontier — R24 Baidi Citadel & Three Gorges (`白帝孤城 · 瞿塘夔门`, `夔州路`)
        (
            WorldRegionId::BaidiThreeGorges,
            "陆夔州",
            "白帝城题诗观澜文士",
        ),
        (
            WorldRegionId::BaidiThreeGorges,
            "王锁江",
            "夔门锁江铁柱司闸官",
        ),
        (
            WorldRegionId::BaidiThreeGorges,
            "陈纤夫",
            "瞿塘峡川江木船老纤夫",
        ),
        (
            WorldRegionId::BaidiThreeGorges,
            "杜舵公",
            "三峡急流掌舵老船工",
        ),
        (
            WorldRegionId::BaidiThreeGorges,
            "蜀药客",
            "川江顺流巴蜀药材商",
        ),
        (
            WorldRegionId::BaidiThreeGorges,
            "唐庙祝",
            "白帝庙托孤堂司香祝",
        ),
        // M94 Wave 5A City — R25 Jingdezhen Imperial Kilns (`景德镇御窑 · 青白瓷坊`, `江南东路`)
        (
            WorldRegionId::JingdezhenKiln,
            "陶窑正",
            "景德镇御窑厂督陶官",
        ),
        (
            WorldRegionId::JingdezhenKiln,
            "青釉师",
            "影青瓷拉坯施釉巧匠",
        ),
        (
            WorldRegionId::JingdezhenKiln,
            "火把头",
            "龙窑观火控温老窑工",
        ),
        (
            WorldRegionId::JingdezhenKiln,
            "饶瓷商",
            "昌江万箱瓷船大行商",
        ),
        (
            WorldRegionId::JingdezhenKiln,
            "画花女",
            "青花缠枝莲彩绘女工",
        ),
        (
            WorldRegionId::JingdezhenKiln,
            "运匣夫",
            "御贡瓷匣装船搬运工",
        ),
        // M94 Wave 5A City — R26 Wuchang Yellow Crane Tower (`武昌黄鹤楼 · 江汉诗渡`, `荆湖北路`)
        (
            WorldRegionId::WuchangYellowCrane,
            "崔诗客",
            "黄鹤楼凭栏题诗名士",
        ),
        (
            WorldRegionId::WuchangYellowCrane,
            "楚钟官",
            "江汉鸣钟亭报时司钟",
        ),
        (
            WorldRegionId::WuchangYellowCrane,
            "鄂粮商",
            "九省通衢江汉官粮客",
        ),
        (
            WorldRegionId::WuchangYellowCrane,
            "汉舵工",
            "武昌鹦鹉洲大江摆渡",
        ),
        (
            WorldRegionId::WuchangYellowCrane,
            "江楼女",
            "黄鹤楼碧螺春奉茶女",
        ),
        (
            WorldRegionId::WuchangYellowCrane,
            "荆捕快",
            "江夏渡口水陆巡检吏",
        ),
        // M94 Wave 5A City — R27 Lushan White Deer Academy (`庐山白鹿洞 · 书院溪桥`, `江南西路`)
        (
            WorldRegionId::LushanWhiteDeer,
            "朱洞主",
            "白鹿洞书院讲学山长",
        ),
        (
            WorldRegionId::LushanWhiteDeer,
            "赣举子",
            "贯道溪畔诵经江西举子",
        ),
        (
            WorldRegionId::LushanWhiteDeer,
            "云雾翁",
            "庐山云雾高山茶焙师",
        ),
        (
            WorldRegionId::LushanWhiteDeer,
            "五老药",
            "五老峰采灵芝老药农",
        ),
        (
            WorldRegionId::LushanWhiteDeer,
            "刻板匠",
            "书院经史雕版印书匠",
        ),
        (
            WorldRegionId::LushanWhiteDeer,
            "溪石工",
            "白鹿石牌坊修葺石雕匠",
        ),
        // M96 Wave 5B Final Graduation — R28 Bianhe Grand Canal Lock (`汴河运河大闸`, `京东西路`)
        (
            WorldRegionId::BianheCanalLock,
            "宋闸官",
            "汴河复闸提水司闸官",
        ),
        (
            WorldRegionId::BianheCanalLock,
            "漕运督",
            "京东西路发运司催粮吏",
        ),
        (
            WorldRegionId::BianheCanalLock,
            "绞盘匠",
            "双闸木绞车修缮巧匠",
        ),
        (
            WorldRegionId::BianheCanalLock,
            "淮舟子",
            "汴河广济渠漕船老大",
        ),
        (
            WorldRegionId::BianheCanalLock,
            "闸茶婆",
            "汴河闸口煮姜茶阿婆",
        ),
        (
            WorldRegionId::BianheCanalLock,
            "河巡丁",
            "汴堤夜巡护堤防汛丁",
        ),
        // M96 Wave 5B Final Graduation — R29 Cangzhou Imperial Salt Granary (`沧州御河盐仓`, `河北东路`)
        (
            WorldRegionId::CangzhouSaltGranary,
            "沧盐使",
            "长芦官盐盐政司督运使",
        ),
        (
            WorldRegionId::CangzhouSaltGranary,
            "晒盐户",
            "渤海盐场海风晒盐灶户",
        ),
        (
            WorldRegionId::CangzhouSaltGranary,
            "铁狮铁",
            "沧州铁狮坊铸铁老匠",
        ),
        (
            WorldRegionId::CangzhouSaltGranary,
            "御河舵",
            "御河盐槽官船领航舵手",
        ),
        (
            WorldRegionId::CangzhouSaltGranary,
            "盐引商",
            "河北东路盐引通商大贾",
        ),
        (
            WorldRegionId::CangzhouSaltGranary,
            "巡盐勇",
            "沧州官仓缉私巡盐兵",
        ),
        // M96 Wave 5B Final Graduation — R30 Luzhou Tea-Horse Post (`庐州茶马驿城`, `淮南西路`)
        (
            WorldRegionId::LuzhouTeaPost,
            "庐驿丞",
            "淮南西路茶马官驿驿丞",
        ),
        (WorldRegionId::LuzhouTeaPost, "六安茶", "六安瓜片焙茶老茶师"),
        (WorldRegionId::LuzhouTeaPost, "徽茶贾", "江淮砖茶贩运大茶商"),
        (WorldRegionId::LuzhouTeaPost, "递铺卒", "八百里加急金牌信使"),
        (
            WorldRegionId::LuzhouTeaPost,
            "马料夫",
            "庐州驿站照料战马槽夫",
        ),
        (WorldRegionId::LuzhouTeaPost, "茶肆娘", "茶马驿牌坊茗阁掌柜"),
        // M96 Wave 5B Final Graduation — R31 Zigong Bamboo Salt Well (`自贡卓筒盐井`, `梓州路`)
        (
            WorldRegionId::ZigongSaltWell,
            "井盐伯",
            "卓筒盐井深钻天车匠师",
        ),
        (
            WorldRegionId::ZigongSaltWell,
            "汲卤汉",
            "竹筒提卤天车拉索工",
        ),
        (
            WorldRegionId::ZigongSaltWell,
            "釜溪灶",
            "釜溪煎卤熬制雪花盐匠",
        ),
        (
            WorldRegionId::ZigongSaltWell,
            "蜀盐商",
            "梓州路巴蜀井盐票号客",
        ),
        (
            WorldRegionId::ZigongSaltWell,
            "竹编婆",
            "蜀南楠竹盐篓编织巧妇",
        ),
        (
            WorldRegionId::ZigongSaltWell,
            "山茶客",
            "自贡竹涧茶寮听书行客",
        ),
    ];
    let mut out = Vec::with_capacity(roster.len());
    for (idx, &(region, name_zh, role_zh)) in roster.iter().enumerate() {
        let venues = RegionRegistry::venues_for_region(region);
        let vi = match region {
            // Keep Luoyang & Yangzhou citizens strictly on their respective stone river/canal bank
            // (even IDs = West/South bank, odd IDs = East/North bank) so nobody ever wades through water!
            WorldRegionId::LuoyangLongmen | WorldRegionId::YangzhouCanal => {
                if idx.is_multiple_of(2) {
                    if (idx / 2).is_multiple_of(2) { 0 } else { 3 }
                } else if (idx / 2).is_multiple_of(2) {
                    1
                } else {
                    2
                }
            }
            _ => idx % venues.len().max(1),
        };
        let (x_mm, z_mm, y_mm) = venues
            .get(vi)
            .map(|v| {
                let (sx, sz) = v.slot_pos_mm(idx as u8);
                (sx, sz, v.y_mm)
            })
            .unwrap_or((0, 0, 0));
        let goal = match region {
            WorldRegionId::SongshanShaolin => LiveActivityGoal::MonasticSutra,
            WorldRegionId::QuanzhouPort => {
                if idx.is_multiple_of(2) {
                    LiveActivityGoal::DocksideStevedore
                } else {
                    LiveActivityGoal::ForeignMerchantTrade
                }
            }
            WorldRegionId::SuzhouPeachTerrace | WorldRegionId::LinanWestLake => {
                LiveActivityGoal::TeaContestSocial
            }
            WorldRegionId::ChengduBrocade => LiveActivityGoal::WorkingCraft,
            WorldRegionId::DunhuangMogao => {
                if idx.is_multiple_of(3) {
                    LiveActivityGoal::MonasticSutra
                } else {
                    LiveActivityGoal::ForeignMerchantTrade
                }
            }
            WorldRegionId::LuoyangLongmen => {
                if idx.is_multiple_of(2) {
                    LiveActivityGoal::MonasticSutra
                } else {
                    LiveActivityGoal::TeaContestSocial
                }
            }
            WorldRegionId::YangzhouCanal => {
                if idx.is_multiple_of(2) {
                    LiveActivityGoal::DocksideStevedore
                } else {
                    LiveActivityGoal::WorkingCraft
                }
            }
            WorldRegionId::YanyunPass => {
                if idx.is_multiple_of(2) {
                    LiveActivityGoal::StreetPatrol
                } else {
                    LiveActivityGoal::ForeignMerchantTrade
                }
            }
            WorldRegionId::GuangzhouFanfang => {
                if idx.is_multiple_of(2) {
                    LiveActivityGoal::ForeignMerchantTrade
                } else {
                    LiveActivityGoal::DocksideStevedore
                }
            }
            WorldRegionId::TaishanAscent | WorldRegionId::HengshanYuelu => {
                if idx.is_multiple_of(2) {
                    LiveActivityGoal::MonasticSutra
                } else {
                    LiveActivityGoal::TeaContestSocial
                }
            }
            WorldRegionId::JianmenPass => {
                if idx.is_multiple_of(2) {
                    LiveActivityGoal::StreetPatrol
                } else {
                    LiveActivityGoal::WorkingCraft
                }
            }
            WorldRegionId::BaidiThreeGorges => {
                if idx.is_multiple_of(2) {
                    LiveActivityGoal::DocksideStevedore
                } else {
                    LiveActivityGoal::TeaContestSocial
                }
            }
            WorldRegionId::JingdezhenKiln => {
                if idx.is_multiple_of(2) {
                    LiveActivityGoal::WorkingCraft
                } else {
                    LiveActivityGoal::DocksideStevedore
                }
            }
            WorldRegionId::WuchangYellowCrane => {
                if idx.is_multiple_of(2) {
                    LiveActivityGoal::TeaContestSocial
                } else {
                    LiveActivityGoal::DocksideStevedore
                }
            }
            WorldRegionId::LushanWhiteDeer => {
                if idx.is_multiple_of(2) {
                    LiveActivityGoal::MonasticSutra
                } else {
                    LiveActivityGoal::TeaContestSocial
                }
            }
            WorldRegionId::BianheCanalLock | WorldRegionId::CangzhouSaltGranary => {
                if idx.is_multiple_of(2) {
                    LiveActivityGoal::DocksideStevedore
                } else {
                    LiveActivityGoal::WorkingCraft
                }
            }
            WorldRegionId::LuzhouTeaPost => {
                if idx.is_multiple_of(2) {
                    LiveActivityGoal::TeaContestSocial
                } else {
                    LiveActivityGoal::ForeignMerchantTrade
                }
            }
            WorldRegionId::ZigongSaltWell => {
                if idx.is_multiple_of(2) {
                    LiveActivityGoal::WorkingCraft
                } else {
                    LiveActivityGoal::TeaContestSocial
                }
            }
            _ => LiveActivityGoal::WorkingCraft,
        };
        out.push(RegionalCitizenLive {
            id: idx as u8,
            region,
            name_zh,
            role_zh,
            x_mm,
            z_mm,
            y_mm,
            is_indoors: false,
            yaw_u16: ((idx as u32 * 9_157) & 0xFFFF) as u16,
            venue_idx: vi as u8,
            goal,
            dwell_ticks: 180 + (idx as u16 * 31) % 240,
            gait_phase_u16: ((idx as u32 * 13_723) & 0xFFFF) as u16,
            speed_mm_s: 0,
            hunger_bps: 2_600 + ((idx as u16 * 251) % 2_400),
            fatigue_bps: 1_400 + ((idx as u16 * 193) % 1_800),
            bladder_bps: 2_200 + ((idx as u16 * 313) % 2_800),
            hygiene_bps: 6_800 + ((idx as u16 * 179) % 2_200),
            leisure_bps: 2_800 + ((idx as u16 * 227) % 2_600),
            copper_wen: 420 + (idx as u32 * 29) % 520,
            has_summer_gauze: false,
            has_winter_cloak: idx % 3 == 0,
            carried_prop: match region {
                WorldRegionId::JingdezhenKiln => CarriedPropKind::PorcelainVaseCrate,
                WorldRegionId::SongshanShaolin
                | WorldRegionId::TaishanAscent
                | WorldRegionId::LushanWhiteDeer => CarriedPropKind::IncenseBrazierTray,
                WorldRegionId::SuzhouPeachTerrace | WorldRegionId::DunhuangMogao
                    if idx % 3 == 0 =>
                {
                    CarriedPropKind::PipaGuqinCase
                }
                WorldRegionId::ChengduBrocade | WorldRegionId::LuoyangLongmen if idx % 3 == 1 => {
                    CarriedPropKind::CalligraphyScrollTube
                }
                WorldRegionId::BianjingMetro if idx % 3 == 2 => CarriedPropKind::PeddlerPoleRack,
                _ => CarriedPropKind::None,
            },
            active_annex_kind: None,
            annex_target_xz: None,
            lake_corner: None,
            lake_wait: 0,
            outer_blocked_ticks: 0,
        });
    }
    out
}

const LAKE_RESIDENT_GAP_MM: i32 = linan::BODY * 2 + 20;

#[derive(Clone, Copy)]
struct LakePeer {
    id: u8,
    idx: usize,
    from: (i32, i32),
    to: (i32, i32),
    /// Unit heading in basis points (`10_000 = 1.0`) when actively walking a lake leg and free of
    /// player/party blocking; `(0, 0)` when dwelling, turning, or already halted.
    dir_bps: (i32, i32),
}

/// Follow a single authored corner. Turn in place rather than steering an
/// expanding arc through a curb. A rejected sample holds the last legal pose.
fn advance_lake(
    c: &mut RegionalCitizenLive,
    step: u8,
    party: &Party,
    self_peer_idx: usize,
    peers: &[LakePeer],
) {
    let Some((tx, tz)) = linan::waypoint(c.venue_idx, c.id, step) else {
        return;
    };
    let dx = tx - c.x_mm;
    let dz = tz - c.z_mm;
    let dist = (i64::from(dx) * i64::from(dx) + i64::from(dz) * i64::from(dz)).isqrt();
    if dist > 0 {
        let yaw = atan2_u16(dz, dx);
        c.yaw_u16 = turn_towards_u16(c.yaw_u16, yaw, 1_000);
        if (yaw.wrapping_sub(c.yaw_u16) as i16).unsigned_abs() > 1_850 {
            return;
        }
    }
    let (x, z) = if dist <= 28 {
        (tx, tz)
    } else {
        (
            c.x_mm + (i64::from(dx) * 28 / dist) as i32,
            c.z_mm + (i64::from(dz) * 28 / dist) as i32,
        )
    };
    let from = (c.x_mm, c.z_mm);
    let next = (x, z);
    if !party.allows(from, next) || linan::constrain_step(from, next, linan::BODY) != next {
        return;
    }
    // Enforce exact swept-segment clearance against all sibling West Lake residents, plus
    // antisymmetric right-of-way yield before entering a closer perpendicular walker's 900 mm lane.
    let my_dir = if dist > 0 {
        (
            ((i64::from(dx) * 10_000) / dist) as i32,
            ((i64::from(dz) * 10_000) / dist) as i32,
        )
    } else {
        (0, 0)
    };
    for (pi, peer) in peers.iter().enumerate() {
        if pi == self_peer_idx {
            continue;
        }
        if !jianghu_world::people_clear(from, next, peer.from, peer.to, LAKE_RESIDENT_GAP_MM)
            || !jianghu_world::people_clear(from, next, peer.to, peer.to, LAKE_RESIDENT_GAP_MM)
        {
            return;
        }
        if my_dir != (0, 0) && peer.dir_bps != (0, 0) {
            let p_ahead = (
                peer.to.0 + (peer.dir_bps.0 * 900) / 10_000,
                peer.to.1 + (peer.dir_bps.1 * 900) / 10_000,
            );
            if jianghu_world::people_clear(from, from, peer.to, p_ahead, LAKE_RESIDENT_GAP_MM)
                && !jianghu_world::people_clear(next, next, peer.to, p_ahead, LAKE_RESIDENT_GAP_MM)
            {
                let my_to_peer = (i64::from(peer.to.0 - from.0) * i64::from(my_dir.0)
                    + i64::from(peer.to.1 - from.1) * i64::from(my_dir.1))
                    / 10_000;
                let peer_to_me = (i64::from(from.0 - peer.to.0) * i64::from(peer.dir_bps.0)
                    + i64::from(from.1 - peer.to.1) * i64::from(peer.dir_bps.1))
                    / 10_000;
                if peer_to_me > 0
                    && (peer_to_me < my_to_peer || (peer_to_me == my_to_peer && peer.id < c.id))
                {
                    return;
                }
            }
        }
    }
    let Some(deck) = linan::support(x, z) else {
        return;
    };
    (c.x_mm, c.z_mm, c.y_mm) = (x, z, deck.y_mm);
    if (x, z) == (tx, tz) {
        c.lake_corner = linan::waypoint(c.venue_idx, c.id, step + 1).map(|_| step + 1);
    }
}

#[cfg_attr(not(test), allow(dead_code))]
fn step_regional_citizens(
    tick: u64,
    citizens: &mut [RegionalCitizenLive],
    shichen: u8,
    weather: AmbientWeather,
    party: &Party,
    scene: Option<&SettlementScene>,
) {
    let _ = step_regional_citizens_with_fx(
        tick,
        citizens,
        shichen,
        weather,
        WorldRegionId::QingheTown,
        party,
        scene,
        None,
    );
}

#[allow(clippy::too_many_arguments)]
fn step_regional_citizens_with_fx(
    tick: u64,
    citizens: &mut [RegionalCitizenLive],
    shichen: u8,
    weather: AmbientWeather,
    active_region: WorldRegionId,
    party: &Party,
    scene: Option<&SettlementScene>,
    mut sku_fx: Option<&mut SkuInteractionFxRing>,
) -> u64 {
    let mut whisker_steers_count = 0u64;
    // One traveller per directed leg. The opposite lane remains usable.
    // Existing claims last through this tick. Oldest wait wins, then lowest
    // stable citizen id. Never prioritize the order of the render entities.
    let mut occupied = [false; 4];
    let mut queue = [None; 4];
    let mut lake_peers = [LakePeer {
        id: 0,
        idx: 0,
        from: (0, 0),
        to: (0, 0),
        dir_bps: (0, 0),
    }; 8];
    let mut lake_len = 0usize;

    for (idx, c) in citizens.iter_mut().enumerate() {
        if c.region != WorldRegionId::LinanWestLake {
            continue;
        }
        if c.lake_corner.is_some() {
            occupied[usize::from(c.venue_idx)] = true;
        } else if c.dwell_ticks == 0 {
            c.lake_wait = c.lake_wait.saturating_add(1);
            let next = usize::from((c.venue_idx + 1) % 4);
            queue[next] = queue[next].max(Some((c.lake_wait, std::cmp::Reverse(c.id))));
        }
        if lake_len < lake_peers.len() {
            let p = (c.x_mm, c.z_mm);
            let mut dir_bps = (0, 0);
            if let Some(corner) = c.lake_corner
                && let Some((tx, tz)) = linan::waypoint(c.venue_idx, c.id, corner)
            {
                let dx = tx - p.0;
                let dz = tz - p.1;
                let dist = (i64::from(dx) * i64::from(dx) + i64::from(dz) * i64::from(dz)).isqrt();
                if dist > 0 {
                    let yaw = atan2_u16(dz, dx);
                    let next_yaw = turn_towards_u16(c.yaw_u16, yaw, 1_000);
                    if (yaw.wrapping_sub(next_yaw) as i16).unsigned_abs() <= 1_850 {
                        let cand = if dist <= 28 {
                            (tx, tz)
                        } else {
                            (
                                p.0 + (i64::from(dx) * 28 / dist) as i32,
                                p.1 + (i64::from(dz) * 28 / dist) as i32,
                            )
                        };
                        if party.allows(p, cand)
                            && linan::constrain_step(p, cand, linan::BODY) == cand
                        {
                            dir_bps = (
                                ((i64::from(dx) * 10_000) / dist) as i32,
                                ((i64::from(dz) * 10_000) / dist) as i32,
                            );
                        }
                    }
                }
            }
            lake_peers[lake_len] = LakePeer {
                id: c.id,
                idx,
                from: p,
                to: p,
                dir_bps,
            };
            lake_len += 1;
        }
    }

    // Step active West Lake walkers in strictly ascending `id` order so resident-vs-resident swept
    // clearance is 100% independent of `citizens` slice ordering.
    lake_peers[..lake_len].sort_by_key(|p| p.id);
    for k in 0..lake_len {
        let slice_idx = lake_peers[k].idx;
        let Some(corner) = citizens[slice_idx].lake_corner else {
            continue;
        };
        let prev = (citizens[slice_idx].x_mm, citizens[slice_idx].z_mm);
        advance_lake(
            &mut citizens[slice_idx],
            corner,
            party,
            k,
            &lake_peers[..lake_len],
        );
        let cur = (citizens[slice_idx].x_mm, citizens[slice_idx].z_mm);
        lake_peers[k].to = cur;
        if cur == prev {
            lake_peers[k].dir_bps = (0, 0);
        }
        let ds = crate::aegis_crowd::isqrt_u64(
            (i64::from(cur.0 - prev.0).pow(2) + i64::from(cur.1 - prev.1).pow(2)) as u64,
        ) as i32;
        citizens[slice_idx].speed_mm_s = ds * 60;
        citizens[slice_idx].gait_phase_u16 = citizens[slice_idx]
            .gait_phase_u16
            .wrapping_add(((ds * 46).min(2_400)) as u16);
    }

    for c in citizens.iter_mut() {
        // Wave-7 (`L7`) / Wave-8 (`ODY-S3` + `PARITY-2`): Shared `step_character_needs` homeostatic
        // drift gated strictly on `tick` (eliminating `30x` walking runaway).
        if (tick + u64::from(c.id)).is_multiple_of(30) {
            let sleeping = matches!(
                c.goal,
                LiveActivityGoal::SleepingIndoors | LiveActivityGoal::InnLodging
            );
            let heavy_labor = matches!(
                c.goal,
                LiveActivityGoal::WorkingCraft
                    | LiveActivityGoal::DocksideStevedore
                    | LiveActivityGoal::HaulingLogistics
            );
            let mut needs = c.to_character_needs();
            // Wave-20 (`W20-4`): Single homeostatic drift step per 30 ticks (eliminating legacy
            // `4×` outer-citizen starvation/exhaustion runaway while keeping all 3 annexes active!).
            step_character_needs(
                &mut needs,
                weather,
                sleeping,
                heavy_labor,
                c.is_indoors,
                tick,
            );
            if !sleeping {
                needs.bladder_bps = needs.bladder_bps.saturating_add(12).min(10_000);
                needs.hygiene_bps = needs.hygiene_bps.saturating_sub(6);
            }
            c.apply_character_needs(&needs);
        }
        if c.region == WorldRegionId::LinanWestLake
            && (c.lake_corner.is_some()
                || lake_peers[..lake_len]
                    .iter()
                    .any(|p| p.id == c.id && p.to != p.from))
        {
            continue;
        }
        let venues = RegionRegistry::venues_for_region(c.region);
        if venues.is_empty() {
            continue;
        }
        let target_v = venues[(c.venue_idx as usize) % venues.len()];
        let (tx, tz) = if c.region != WorldRegionId::LinanWestLake
            && let Some(axz) = c.annex_target_xz
        {
            axz
        } else {
            target_v.slot_pos_mm(c.id)
        };
        let dx = tx - c.x_mm;
        let dz = tz - c.z_mm;
        let dist = dx.abs() + dz.abs();
        if dist > 600 {
            let prev = (c.x_mm, c.z_mm);
            let mut yaw = atan2_u16(dz, dx);
            // Wave-10 (`M118`): Predictive 5-ray forward whiskers (`0°, ±28°, ±56°`, ~900 mm) for
            // outer 18-city citizens (strictly leaving `LinanWestLake` untouched!) so they steer
            // smoothly around building corners & waterways BEFORE hitting solid walls!
            if let Some(sc) = scene
                && c.region != WorldRegionId::LinanWestLake
                && dist > 1_100
                && (tick + u64::from(c.id)).is_multiple_of(12)
            {
                const OUTER_WHISKERS: [u16; 4] = [5_097, 60_439, 10_194, 55_342];
                let probe_clear = |test_yaw: u16| -> bool {
                    let fx = prev.0 + (cos_bps(test_yaw) * 900) / 10_000;
                    let fz = prev.1 + (sin_bps(test_yaw) * 900) / 10_000;
                    if segment_hits_outer_water(prev.0, prev.1, fx, fz, OUTER_WATER_CLEARANCE_MM) {
                        return false;
                    }
                    let mut pb = CharacterBody {
                        x_mm: fx,
                        z_mm: fz,
                        elevation_mm: c.y_mm,
                        radius_mm: 360,
                        ..Default::default()
                    };
                    let pi = CharacterMoveIntent {
                        allow_smooth_door: true,
                        enforce_water_guard: true,
                        enforce_building_exclusion: true,
                        position_pre_integrated: true,
                        outer_region: Some(c.region),
                        update_locomotion_gait: false,
                        ..Default::default()
                    };
                    let po = step_character_body(&mut pb, pi, sc, prev);
                    !po.wall_blocked && !po.water_blocked
                };
                if !probe_clear(yaw) {
                    for &off in &OUTER_WHISKERS {
                        let cand_yaw = yaw.wrapping_add(off);
                        if probe_clear(cand_yaw) {
                            yaw = cand_yaw;
                            whisker_steers_count = whisker_steers_count.saturating_add(1);
                            break;
                        }
                    }
                }
            }
            c.yaw_u16 = turn_towards_u16(c.yaw_u16, yaw, 680);
            // Smooth arrival deceleration inside 2.2 m radius so outer citizens come to a natural stop
            let dist_euc = crate::aegis_crowd::isqrt_u64(
                (i64::from(dx) * i64::from(dx) + i64::from(dz) * i64::from(dz)) as u64,
            ) as i32;
            let step_mm = ((28 * dist_euc.clamp(420, 2_200)) / 2_200).max(8);
            let cand_x = c.x_mm + (cos_bps(c.yaw_u16) * step_mm) / 10_000;
            let cand_z = c.z_mm + (sin_bps(c.yaw_u16) * step_mm) / 10_000;
            if let Some(sc) = scene
                && c.region != WorldRegionId::LinanWestLake
            {
                let mut body = CharacterBody {
                    x_mm: cand_x,
                    z_mm: cand_z,
                    elevation_mm: c.y_mm,
                    vx_mm: (cand_x - prev.0) * 60,
                    vz_mm: (cand_z - prev.1) * 60,
                    yaw_u16: c.yaw_u16,
                    floor_level: 0,
                    active_building: None,
                    is_indoors: c.is_indoors,
                    anim_state: ANIM_WALK,
                    anim_phase: c.gait_phase_u16,
                    radius_mm: 360,
                };
                let intent = CharacterMoveIntent {
                    desire_vx_mm: body.vx_mm,
                    desire_vz_mm: body.vz_mm,
                    target_yaw_u16: None,
                    turn_cap_u16: 0,
                    allow_smooth_door: true,
                    enforce_water_guard: true,
                    enforce_building_exclusion: true,
                    position_pre_integrated: true,
                    outer_region: Some(c.region),
                    stride_phase_per_mm: 46,
                    stride_phase_max_inc: 2_400,
                    update_locomotion_gait: true,
                    run_speed_threshold_mm_s: 2_800,
                };
                let outcome = step_character_body(&mut body, intent, sc, prev);
                if !outcome.wall_blocked && !outcome.water_blocked {
                    c.x_mm = body.x_mm;
                    c.z_mm = body.z_mm;
                    c.y_mm = body.elevation_mm;
                    c.is_indoors = body.is_indoors;
                    c.speed_mm_s = outcome.eff_speed_mm_s;
                    c.gait_phase_u16 = body.anim_phase;
                    c.outer_blocked_ticks = 0;
                } else {
                    // Tangential obstacle/water avoidance probe (`±30°, ±60°, ±90°, ±120°`)
                    const DETOURS: [u16; 8] = [
                        5_461, 60_075, 10_922, 54_614, 16_384, 49_152, 21_845, 43_691,
                    ];
                    let mut steered = false;
                    let flip = usize::from(c.id & 1);
                    for k in 0..4usize {
                        let a = DETOURS[k * 2 + flip];
                        let b = DETOURS[k * 2 + (1 - flip)];
                        for off in [a, b] {
                            let syaw = yaw.wrapping_add(off);
                            let sx = prev.0 + (cos_bps(syaw) * step_mm) / 10_000;
                            let sz = prev.1 + (sin_bps(syaw) * step_mm) / 10_000;
                            let mut probe = CharacterBody {
                                x_mm: sx,
                                z_mm: sz,
                                elevation_mm: c.y_mm,
                                vx_mm: (sx - prev.0) * 60,
                                vz_mm: (sz - prev.1) * 60,
                                yaw_u16: c.yaw_u16,
                                floor_level: 0,
                                active_building: None,
                                is_indoors: c.is_indoors,
                                anim_state: ANIM_WALK,
                                anim_phase: c.gait_phase_u16,
                                radius_mm: 360,
                            };
                            let p_out = step_character_body(&mut probe, intent, sc, prev);
                            if !p_out.wall_blocked && !p_out.water_blocked {
                                c.yaw_u16 = turn_towards_u16(c.yaw_u16, syaw, 960);
                                c.x_mm = probe.x_mm;
                                c.z_mm = probe.z_mm;
                                c.y_mm = probe.elevation_mm;
                                c.is_indoors = probe.is_indoors;
                                c.speed_mm_s = p_out.eff_speed_mm_s;
                                c.gait_phase_u16 = probe.anim_phase;
                                steered = true;
                                break;
                            }
                        }
                        if steered {
                            break;
                        }
                    }
                    c.outer_blocked_ticks = c.outer_blocked_ticks.saturating_add(1);
                    if !steered {
                        c.speed_mm_s = 0;
                    }
                    if !steered || c.outer_blocked_ticks >= 90 {
                        // Target sits behind solid structure/water -> settle or rotate to dry venue
                        c.outer_blocked_ticks = 0;
                        c.annex_target_xz = None;
                        c.dwell_ticks = 45;
                        for off in 1..=venues.len() {
                            let cand_v = ((c.venue_idx as usize + off) % venues.len()) as u8;
                            let (vx, vz) = venues[usize::from(cand_v)].slot_pos_mm(c.id);
                            if !segment_hits_outer_water(
                                c.x_mm,
                                c.z_mm,
                                vx,
                                vz,
                                OUTER_WATER_CLEARANCE_MM,
                            ) {
                                c.venue_idx = cand_v;
                                break;
                            }
                        }
                    }
                }
            } else {
                c.x_mm = cand_x;
                c.z_mm = cand_z;
                let ds = crate::aegis_crowd::isqrt_u64(
                    (i64::from(c.x_mm - prev.0).pow(2) + i64::from(c.z_mm - prev.1).pow(2)) as u64,
                ) as i32;
                c.speed_mm_s = ds * 60;
                c.gait_phase_u16 = c.gait_phase_u16.wrapping_add(((ds * 46).min(2_400)) as u16);
            }
        } else if c.dwell_ticks > 0 {
            c.speed_mm_s = 0;
            c.dwell_ticks -= 1;
        } else {
            // Settle finished compact need when a dwell completes (`L7`/`ODY-S3`)!
            match c.goal {
                LiveActivityGoal::ToiletryRelief => {
                    c.bladder_bps = 400;
                    c.hygiene_bps = c.hygiene_bps.saturating_add(450).min(10_000);
                }
                LiveActivityGoal::BathingWashing | LiveActivityGoal::LaundryAtWell => {
                    c.hygiene_bps = c.hygiene_bps.saturating_add(4_200).min(10_000);
                }
                LiveActivityGoal::WatchingTheater
                | LiveActivityGoal::TeaContestSocial
                | LiveActivityGoal::PlayingGoChess
                | LiveActivityGoal::CalligraphyPainting
                | LiveActivityGoal::PlayingMusic
                | LiveActivityGoal::BrowsingNightMarket => {
                    c.leisure_bps = c.leisure_bps.saturating_sub(3_600);
                }
                LiveActivityGoal::MarketShopping | LiveActivityGoal::PeddlingWares => {
                    c.hunger_bps = c.hunger_bps.saturating_sub(2_400);
                }
                LiveActivityGoal::MiddayDining
                | LiveActivityGoal::DawnBreakfast
                | LiveActivityGoal::NightMarketDining
                | LiveActivityGoal::VegetarianRefectory
                | LiveActivityGoal::HouseholdSupper
                | LiveActivityGoal::SummerCoolDrink
                | LiveActivityGoal::WinterHearthWarm => {
                    c.hunger_bps = c.hunger_bps.saturating_sub(3_800);
                    c.bladder_bps = c.bladder_bps.saturating_add(750).min(10_000);
                    if matches!(
                        c.goal,
                        LiveActivityGoal::SummerCoolDrink | LiveActivityGoal::WinterHearthWarm
                    ) {
                        c.leisure_bps = c.leisure_bps.saturating_sub(1_800);
                    }
                }
                LiveActivityGoal::SleepingIndoors => {
                    c.fatigue_bps = c.fatigue_bps.saturating_sub(3_200);
                }
                _ => {}
            }
            // Wave-10 (`M118`) / Wave-11 (`RC-5`): Emit unified per-SKU FX event ONLY when this
            // outer citizen resides in `active_region` so off-region citizens never flood/evict
            // local resident or protagonist cues from `sku_fx_ring`!
            if c.region == active_region
                && let Some(ring) = sku_fx.as_deref_mut()
            {
                let (action, comm_hint, dish_hint): (
                    CivicActionKind,
                    Option<SupplyCommodity>,
                    Option<u8>,
                ) = match c.goal {
                    LiveActivityGoal::ToiletryRelief => (
                        CivicActionKind::UseLatrine,
                        Some(SupplyCommodity::BambooPaper),
                        None,
                    ),
                    LiveActivityGoal::BathingWashing => (
                        CivicActionKind::BatheInTub,
                        Some(SupplyCommodity::MugwortHerbs),
                        None,
                    ),
                    LiveActivityGoal::LaundryAtWell | LiveActivityGoal::FetchingWater => (
                        CivicActionKind::WashAtWell,
                        Some(SupplyCommodity::CleanWater),
                        None,
                    ),
                    LiveActivityGoal::WatchingTheater | LiveActivityGoal::PlayingMusic => (
                        CivicActionKind::WatchPerformance,
                        Some(SupplyCommodity::MusicalLutes),
                        None,
                    ),
                    LiveActivityGoal::CalligraphyPainting => (
                        CivicActionKind::BuyHouseholdSku,
                        Some(SupplyCommodity::StationeryScrolls),
                        None,
                    ),
                    LiveActivityGoal::TeaContestSocial
                    | LiveActivityGoal::SummerCoolDrink
                    | LiveActivityGoal::WinterHearthWarm
                    | LiveActivityGoal::MiddayDining
                    | LiveActivityGoal::DawnBreakfast
                    | LiveActivityGoal::NightMarketDining
                    | LiveActivityGoal::VegetarianRefectory
                    | LiveActivityGoal::HouseholdSupper => {
                        let temp_c = match c.goal {
                            LiveActivityGoal::SummerCoolDrink => 32,
                            LiveActivityGoal::WinterHearthWarm => 5,
                            _ => match weather {
                                AmbientWeather::SummerHeat => 31,
                                AmbientWeather::CrispColdWind => 6,
                                _ => 21,
                            },
                        };
                        let did = crate::gastronomy::pick_contextual_dish_id(
                            c.region,
                            temp_c,
                            shichen % 12,
                            tick ^ u64::from(c.id),
                        );
                        (
                            CivicActionKind::EatMeal,
                            Some(SupplyCommodity::CookedMeals),
                            Some(did),
                        )
                    }
                    LiveActivityGoal::TempleWorship | LiveActivityGoal::MonasticSutra => (
                        CivicActionKind::OfferIncense,
                        Some(SupplyCommodity::TempleIncense),
                        None,
                    ),
                    LiveActivityGoal::MarketShopping
                    | LiveActivityGoal::PeddlingWares
                    | LiveActivityGoal::BrowsingNightMarket
                    | LiveActivityGoal::ForeignMerchantTrade => (
                        CivicActionKind::BuyHouseholdSku,
                        Some(SupplyCommodity::CeladonWare),
                        None,
                    ),
                    LiveActivityGoal::SleepingIndoors | LiveActivityGoal::InnLodging => (
                        CivicActionKind::SleepOnBed,
                        Some(SupplyCommodity::LampOil),
                        None,
                    ),
                    _ => (
                        CivicActionKind::CraftAtStation,
                        Some(SupplyCommodity::WovenCloth),
                        None,
                    ),
                };
                let (sku_id, commodity, dish_id, profile) =
                    resolve_civic_sku_fx(action, None, comm_hint, dish_hint);
                ring.push(SkuInteractionFxEvent {
                    seq: 0,
                    tick: tick as u32,
                    actor_kind: SkuFxActorKind::OuterCitizen(u16::from(c.id)),
                    actor_agent_idx: None,
                    region: c.region,
                    x_mm: c.x_mm,
                    y_mm: c.y_mm,
                    z_mm: c.z_mm,
                    yaw_u16: c.yaw_u16,
                    floor_level: 0,
                    action,
                    ontology_sku_id: sku_id,
                    commodity,
                    dish_id,
                    profile,
                });
            }
            if c.region != WorldRegionId::LinanWestLake {
                if weather == AmbientWeather::SummerHeat {
                    c.has_summer_gauze = true;
                } else if weather == AmbientWeather::CrispColdWind {
                    c.has_winter_cloak = true;
                }
            }
            c.active_annex_kind = None;
            c.annex_target_xz = None;
            c.carried_prop = CarriedPropKind::None;
            c.outer_blocked_ticks = 0;

            // Culturally authentic regional routine transitions (obeying M67 monastic/maritime precepts
            // AND avoiding cross-water straight legs across ALL 18 outer cities!).
            let next_venue = match c.region {
                WorldRegionId::LuoyangLongmen | WorldRegionId::YangzhouCanal => {
                    if c.id.is_multiple_of(2) {
                        if c.venue_idx == 0 { 3 } else { 0 }
                    } else if c.venue_idx == 1 {
                        2
                    } else {
                        1
                    }
                }
                WorldRegionId::LinanWestLake => ((c.venue_idx as usize + 1) % venues.len()) as u8,
                _ => {
                    let mut chosen = ((c.venue_idx as usize + 1) % venues.len()) as u8;
                    for off in 1..=venues.len() {
                        let cand = ((c.venue_idx as usize + off) % venues.len()) as u8;
                        let (vx, vz) = venues[usize::from(cand)].slot_pos_mm(c.id);
                        if !segment_hits_outer_water(
                            c.x_mm,
                            c.z_mm,
                            vx,
                            vz,
                            OUTER_WATER_CLEARANCE_MM,
                        ) {
                            chosen = cand;
                            break;
                        }
                    }
                    chosen
                }
            };
            if c.region == WorldRegionId::LinanWestLake {
                let target = usize::from(next_venue);
                if occupied[target] || queue[target] != Some((c.lake_wait, std::cmp::Reverse(c.id)))
                {
                    continue;
                }
                c.lake_wait = 0;
                c.lake_corner = Some(0);
            }
            c.venue_idx = next_venue;
            c.dwell_ticks = 320 + (u16::from(c.id) * 43) % 240;

            let is_monastic = matches!(
                c.region,
                WorldRegionId::SongshanShaolin
                    | WorldRegionId::TaishanAscent
                    | WorldRegionId::LushanWhiteDeer
            );
            let need_goal = if c.region != WorldRegionId::LinanWestLake {
                if c.bladder_bps >= 6_200 {
                    Some((
                        LiveActivityGoal::ToiletryRelief,
                        MacroAnnexKind::SanitationWellPavilion,
                    ))
                } else if c.hygiene_bps < 5_800 {
                    Some((
                        LiveActivityGoal::BathingWashing,
                        MacroAnnexKind::SanitationWellPavilion,
                    ))
                } else if matches!(shichen, 9..=11) || c.fatigue_bps >= 7_600 {
                    Some((
                        LiveActivityGoal::SleepingIndoors,
                        MacroAnnexKind::LeisureTeaStage,
                    ))
                } else if c.leisure_bps >= 5_800 && !(is_monastic && shichen >= 7) {
                    Some((
                        LiveActivityGoal::WatchingTheater,
                        MacroAnnexKind::LeisureTeaStage,
                    ))
                } else if c.hunger_bps >= 5_800
                    || (matches!(shichen, 1 | 4 | 6) && c.id.is_multiple_of(3))
                {
                    Some((
                        LiveActivityGoal::MarketShopping,
                        MacroAnnexKind::SupplyGranaryDepot,
                    ))
                } else {
                    None
                }
            } else {
                None
            };

            if let Some((ngoal, akind)) = need_goal {
                c.goal = ngoal;
                c.active_annex_kind = Some(akind as u8);
                if akind == MacroAnnexKind::SupplyGranaryDepot {
                    c.carried_prop = CarriedPropKind::GrainFlourSack;
                }
                // Route directly to W7-1's real `MacroCivicAnnex` when present and water-safe!
                if let Some(sc) = scene
                    && let Some(annex) = sc
                        .macro_civic_annexes
                        .iter()
                        .find(|a| a.region == c.region && a.kind == akind)
                {
                    let mut abody = CharacterBody {
                        x_mm: annex.entry_x_mm,
                        z_mm: annex.entry_z_mm,
                        elevation_mm: annex.base_elev_mm,
                        radius_mm: 360,
                        ..Default::default()
                    };
                    let aintent = CharacterMoveIntent {
                        allow_smooth_door: true,
                        enforce_water_guard: true,
                        enforce_building_exclusion: true,
                        position_pre_integrated: true,
                        outer_region: Some(c.region),
                        update_locomotion_gait: false,
                        ..Default::default()
                    };
                    let _ = step_character_body(
                        &mut abody,
                        aintent,
                        sc,
                        (annex.entry_x_mm, annex.entry_z_mm),
                    );
                    if !segment_hits_outer_water(
                        c.x_mm,
                        c.z_mm,
                        abody.x_mm,
                        abody.z_mm,
                        OUTER_WATER_CLEARANCE_MM,
                    ) {
                        c.annex_target_xz = Some((abody.x_mm, abody.z_mm));
                    }
                }
            } else {
                // Wave-9 (`VAR-2`/`VAR-3`): Seasonal weather swaps + all 8 new cultural hobbies & 7 props
                // across the 21 non-West-Lake outer macro-cities (keeping West Lake routing untouched!).
                let seasonal_override = if c.region != WorldRegionId::LinanWestLake {
                    if weather == AmbientWeather::SummerHeat
                        && matches!(shichen, 2..=5)
                        && c.id.is_multiple_of(3)
                    {
                        Some(LiveActivityGoal::SummerCoolDrink)
                    } else if weather == AmbientWeather::CrispColdWind
                        && matches!(shichen, 2..=6)
                        && c.id.is_multiple_of(3)
                    {
                        Some(LiveActivityGoal::WinterHearthWarm)
                    } else if c.hygiene_bps < 5_800 && matches!(shichen, 1..=5) && c.id % 4 == 2 {
                        Some(LiveActivityGoal::LaundryAtWell)
                    } else {
                        None
                    }
                } else {
                    None
                };
                c.goal = seasonal_override.unwrap_or(match c.region {
                    WorldRegionId::SongshanShaolin => match shichen {
                        8..=10 => LiveActivityGoal::SleepingIndoors,
                        11 | 0 | 5 => LiveActivityGoal::MonasticSutra,
                        3 => LiveActivityGoal::VegetarianRefectory,
                        _ => LiveActivityGoal::WorkingCraft,
                    },
                    WorldRegionId::QuanzhouPort => match shichen {
                        9..=11 => LiveActivityGoal::SleepingIndoors,
                        1 | 2 | 4 => LiveActivityGoal::DocksideStevedore,
                        5 | 7 => LiveActivityGoal::ForeignMerchantTrade,
                        6 => LiveActivityGoal::BrowsingNightMarket,
                        3 => LiveActivityGoal::MiddayDining,
                        _ => LiveActivityGoal::TeaContestSocial,
                    },
                    WorldRegionId::SuzhouPeachTerrace => match shichen {
                        9..=11 => LiveActivityGoal::SleepingIndoors,
                        1 | 5 => LiveActivityGoal::PlayingMusic,
                        2 => LiveActivityGoal::CalligraphyPainting,
                        6 => LiveActivityGoal::PlayingGoChess,
                        7 | 8 => LiveActivityGoal::BrowsingNightMarket,
                        _ => LiveActivityGoal::WorkingCraft,
                    },
                    WorldRegionId::LinanWestLake => match shichen {
                        9..=11 => LiveActivityGoal::SleepingIndoors,
                        1 | 2 | 5 | 6 => LiveActivityGoal::TeaContestSocial,
                        7 | 8 => LiveActivityGoal::NightMarketDining,
                        _ => LiveActivityGoal::WorkingCraft,
                    },
                    WorldRegionId::ChengduBrocade => match shichen {
                        9..=11 => LiveActivityGoal::SleepingIndoors,
                        1 | 4 => LiveActivityGoal::WorkingCraft,
                        2 => LiveActivityGoal::CalligraphyPainting,
                        3 => LiveActivityGoal::PeddlingWares,
                        5 => LiveActivityGoal::PlayingGoChess,
                        6 | 7 => LiveActivityGoal::HouseholdSupper,
                        _ => LiveActivityGoal::MiddayDining,
                    },
                    WorldRegionId::DunhuangMogao => match shichen {
                        9..=10 => LiveActivityGoal::SleepingIndoors,
                        11 | 0 => LiveActivityGoal::MonasticSutra,
                        1 | 4 => LiveActivityGoal::ForeignMerchantTrade,
                        2 => LiveActivityGoal::CalligraphyPainting,
                        5 => LiveActivityGoal::PlayingMusic,
                        6 | 7 => LiveActivityGoal::BrowsingNightMarket,
                        _ => LiveActivityGoal::WorkingCraft,
                    },
                    WorldRegionId::LuoyangLongmen => match shichen {
                        9..=11 => LiveActivityGoal::SleepingIndoors,
                        0 | 1 => LiveActivityGoal::MonasticSutra,
                        2 => LiveActivityGoal::CalligraphyPainting,
                        4 | 5 => LiveActivityGoal::PlayingGoChess,
                        3 => LiveActivityGoal::MiddayDining,
                        6 | 7 => LiveActivityGoal::HouseholdSupper,
                        _ => LiveActivityGoal::WorkingCraft,
                    },
                    WorldRegionId::YangzhouCanal => match shichen {
                        9..=11 => LiveActivityGoal::SleepingIndoors,
                        0 => LiveActivityGoal::DawnBreakfast,
                        1 | 2 | 4 => LiveActivityGoal::DocksideStevedore,
                        5 => LiveActivityGoal::PlayingMusic,
                        7 | 8 => LiveActivityGoal::BrowsingNightMarket,
                        _ => LiveActivityGoal::PeddlingWares,
                    },
                    WorldRegionId::YanyunPass => match shichen {
                        10 => LiveActivityGoal::SleepingIndoors,
                        11 | 0 | 4 | 5 | 8 | 9 => LiveActivityGoal::StreetPatrol,
                        1 | 2 => LiveActivityGoal::ForeignMerchantTrade,
                        3 => LiveActivityGoal::MiddayDining,
                        _ => LiveActivityGoal::WorkingCraft,
                    },
                    WorldRegionId::GuangzhouFanfang => match shichen {
                        9..=10 => LiveActivityGoal::SleepingIndoors,
                        11 | 0 => LiveActivityGoal::DocksideStevedore,
                        1 | 2 | 4 => LiveActivityGoal::ForeignMerchantTrade,
                        5 => LiveActivityGoal::PeddlingWares,
                        6 | 7 => LiveActivityGoal::BrowsingNightMarket,
                        _ => LiveActivityGoal::TeaContestSocial,
                    },
                    WorldRegionId::TaishanAscent | WorldRegionId::HengshanYuelu => match shichen {
                        8..=10 => LiveActivityGoal::SleepingIndoors,
                        11 | 0 | 1 => LiveActivityGoal::MonasticSutra,
                        2 | 4 => LiveActivityGoal::CalligraphyPainting,
                        5 => LiveActivityGoal::PlayingGoChess,
                        3 => LiveActivityGoal::VegetarianRefectory,
                        _ => LiveActivityGoal::WorkingCraft,
                    },
                    WorldRegionId::JianmenPass => match shichen {
                        9..=10 => LiveActivityGoal::SleepingIndoors,
                        11 | 0 | 6 | 7 => LiveActivityGoal::StreetPatrol,
                        1 | 2 | 4 => LiveActivityGoal::WorkingCraft,
                        _ => LiveActivityGoal::MiddayDining,
                    },
                    WorldRegionId::BaidiThreeGorges | WorldRegionId::WuchangYellowCrane => {
                        match shichen {
                            9..=10 => LiveActivityGoal::SleepingIndoors,
                            11 | 0 | 1 | 4 => LiveActivityGoal::DocksideStevedore,
                            2 | 5 => LiveActivityGoal::PlayingMusic,
                            6 => LiveActivityGoal::PlayingGoChess,
                            _ => LiveActivityGoal::WorkingCraft,
                        }
                    }
                    WorldRegionId::JingdezhenKiln => match shichen {
                        9..=10 => LiveActivityGoal::SleepingIndoors,
                        11 | 0 | 1 | 2 | 4 => LiveActivityGoal::WorkingCraft,
                        5 | 6 => LiveActivityGoal::DocksideStevedore,
                        _ => LiveActivityGoal::TeaContestSocial,
                    },
                    WorldRegionId::LushanWhiteDeer => match shichen {
                        8..=10 => LiveActivityGoal::SleepingIndoors,
                        11 | 0 | 1 => LiveActivityGoal::MonasticSutra,
                        2 | 4 => LiveActivityGoal::CalligraphyPainting,
                        5 => LiveActivityGoal::PlayingGoChess,
                        _ => LiveActivityGoal::WorkingCraft,
                    },
                    WorldRegionId::BianheCanalLock | WorldRegionId::CangzhouSaltGranary => {
                        match shichen {
                            9..=10 => LiveActivityGoal::SleepingIndoors,
                            11 | 0 | 1 | 4 => LiveActivityGoal::DocksideStevedore,
                            5 | 6 => LiveActivityGoal::WorkingCraft,
                            _ => LiveActivityGoal::PeddlingWares,
                        }
                    }
                    WorldRegionId::LuzhouTeaPost => match shichen {
                        9..=10 => LiveActivityGoal::SleepingIndoors,
                        11 | 0 | 2 | 4 => LiveActivityGoal::ForeignMerchantTrade,
                        1 | 5 => LiveActivityGoal::TeaContestSocial,
                        6 => LiveActivityGoal::PeddlingWares,
                        _ => LiveActivityGoal::WorkingCraft,
                    },
                    WorldRegionId::ZigongSaltWell => match shichen {
                        9..=10 => LiveActivityGoal::SleepingIndoors,
                        11 | 0 | 1 | 2 | 4 => LiveActivityGoal::WorkingCraft,
                        5 | 6 => LiveActivityGoal::TeaContestSocial,
                        _ => LiveActivityGoal::MiddayDining,
                    },
                    _ => match shichen {
                        10..=11 => LiveActivityGoal::SleepingIndoors,
                        7..=9 => LiveActivityGoal::BrowsingNightMarket,
                        2 => LiveActivityGoal::PlayingGoChess,
                        5 => LiveActivityGoal::PeddlingWares,
                        3 => LiveActivityGoal::MiddayDining,
                        _ => LiveActivityGoal::WorkingCraft,
                    },
                });
                c.carried_prop = match c.goal {
                    LiveActivityGoal::PeddlingWares => CarriedPropKind::PeddlerPoleRack,
                    LiveActivityGoal::PlayingMusic => CarriedPropKind::PipaGuqinCase,
                    LiveActivityGoal::CalligraphyPainting => CarriedPropKind::CalligraphyScrollTube,
                    LiveActivityGoal::LaundryAtWell => CarriedPropKind::LaundryTubBasket,
                    LiveActivityGoal::PlayingGoChess | LiveActivityGoal::SummerCoolDrink => {
                        CarriedPropKind::ScholarFoldingFan
                    }
                    LiveActivityGoal::WinterHearthWarm => CarriedPropKind::TeaTray,
                    LiveActivityGoal::MonasticSutra | LiveActivityGoal::TempleWorship => {
                        CarriedPropKind::IncenseBrazierTray
                    }
                    LiveActivityGoal::BrowsingNightMarket => CarriedPropKind::PorcelainVaseCrate,
                    LiveActivityGoal::WorkingCraft | LiveActivityGoal::DocksideStevedore
                        if c.region == WorldRegionId::JingdezhenKiln =>
                    {
                        CarriedPropKind::PorcelainVaseCrate
                    }
                    LiveActivityGoal::DocksideStevedore => CarriedPropKind::GrainFlourSack,
                    LiveActivityGoal::StreetPatrol => CarriedPropKind::WatchmanLanternGong,
                    _ => CarriedPropKind::None,
                };
            }
        }
    }
    whisker_steers_count
}

const NORTH_TURN: i32 = 8_215;
const LANE_PITCH: i32 = 750;

// The turn and the arch are successive gates. A traveller lined up with
// the next lane can start down it, even if the previous traveller is
// still within one stride of the corner. Keep the tighter alignment at
// the turn so approaching the arch never skips a neighbouring lane.
fn entering_hongqiao(at: (i32, i32), aim: (i32, i32), next: (i32, i32)) -> bool {
    use jianghu_world::qinghe::layout::ARCH_FEET;
    let (_, north) = TownVenue::HongqiaoBridgeN.pos_mm();
    let [left, right] = ARCH_FEET;
    let half_width = if aim.1 == NORTH_TURN && next.1 == north {
        LANE_PITCH / 3
    } else if aim.1 == north {
        600
    } else {
        return false;
    };
    aim.0 == next.0
        && (at.1 - aim.1).abs() <= 520
        && (at.0 - aim.0).abs() <= half_width
        && at.0 >= left.centre.0 + left.half.0 + 500
        && at.0 <= right.centre.0 - right.half.0 - 500
}

fn append_slot_waypoint(path: &mut NpcPath3d, dx: i32, dz: i32, dfloor: u8) {
    let last_y = path
        .waypoints
        .get(usize::from(path.len.saturating_sub(1)))
        .map_or(0, |w| w.y_mm);
    let slot_wp = crate::npc_nav::NpcWaypoint3d {
        x_mm: dx,
        z_mm: dz,
        y_mm: last_y,
        floor_level: dfloor,
        building_id: None,
        node_id: u16::MAX,
        is_doorway: false,
        is_stair: false,
        is_bridge: false,
    };
    if usize::from(path.len) < crate::npc_nav::MAX_NPC_WAYPOINTS {
        path.waypoints[usize::from(path.len)] = slot_wp;
        path.len += 1;
    } else if !path.waypoints[crate::npc_nav::MAX_NPC_WAYPOINTS - 1].is_doorway
        && !path.waypoints[crate::npc_nav::MAX_NPC_WAYPOINTS - 1].is_stair
    {
        path.waypoints[crate::npc_nav::MAX_NPC_WAYPOINTS - 1] = slot_wp;
    }
}

fn skip_rear_street_node(path: &mut NpcPath3d, ax: i32, az: i32, afloor: u8) {
    if path.len >= 2 {
        let w0 = path.waypoints[0];
        let w1 = path.waypoints[1];
        if !w0.is_doorway
            && !w0.is_stair
            && w0.node_id != u16::MAX
            && w0.building_id.is_none()
            && w0.floor_level == afloor
            && w1.floor_level == afloor
        {
            let v0x = i64::from(w0.x_mm - ax);
            let v0z = i64::from(w0.z_mm - az);
            let v1x = i64::from(w1.x_mm - w0.x_mm);
            let v1z = i64::from(w1.z_mm - w0.z_mm);
            // Only skip a rear street junction when the actor is already aligned within ~550 mm of
            // the `w0 -> w1` corridor centerline so off-axis starts never cut diagonally across
            // roadside bamboo groves or walls!
            let cross = (v0x * v1z - v0z * v1x).abs();
            let seg_l1 = v1x.abs() + v1z.abs();
            if v0x * v1x + v0z * v1z < 0 && cross <= 550 * seg_l1 {
                path.idx = 1;
            }
        }
    }
}

/// Mirrors the active 3D A* `nav_path` waypoint into `r.waypoints[0]` so external progress
/// monitors always track the real next waypoint (bridge / doorway / corner) instead of
/// straight-line distance across the Bian Canal or exterior walls.
#[inline]
fn sync_active_nav3d_waypoint(r: &mut LivingResident, fallback_mm: (i32, i32)) {
    if let Some(wp) = r.nav_path.current() {
        r.waypoints[0] = (wp.x_mm, wp.z_mm);
    } else {
        r.waypoints[0] = fallback_mm;
    }
    r.wp_len = 1;
    r.wp_idx = 0;
}

/// Selects the public latrine on the resident's current side of the Bian Canal (`az >= 15_500`
/// south bank -> `LatrineSouth`, else north bank -> `LatrineNorth`), falling back to the
/// opposite bank ONLY when all 3 privacy stalls on the resident's own bank are occupied and
/// the opposite bank has a free stall.
#[inline]
fn choose_latrine_for_position(az: i32, supply_chain: Option<&SupplyChainState>) -> TownVenue {
    const NORTH_STALLS_MASK: u16 = 0b0000_0111; // stalls 0..=2
    const SOUTH_STALLS_MASK: u16 = 0b0011_1000; // stalls 3..=5
    let south_bank = az >= 15_500;
    let preferred = if south_bank {
        TownVenue::LatrineSouth
    } else {
        TownVenue::LatrineNorth
    };
    if let Some(sc) = supply_chain {
        let mask = sc.sanitation.occupied_stalls_mask;
        let (pref_mask, alt_mask, alt_venue) = if south_bank {
            (
                SOUTH_STALLS_MASK,
                NORTH_STALLS_MASK,
                TownVenue::LatrineNorth,
            )
        } else {
            (
                NORTH_STALLS_MASK,
                SOUTH_STALLS_MASK,
                TownVenue::LatrineSouth,
            )
        };
        if (mask & pref_mask) == pref_mask && (mask & alt_mask) != alt_mask {
            return alt_venue;
        }
        // Wave-20 (`W20-4`): Occupancy & pit-overflow balancing — when North pit nears full
        // (`>= 16/24`) and South latrine still has free stalls, divert overflow traffic South!
        if !south_bank
            && sc.sanitation.latrine_waste_units >= 16
            && (mask & SOUTH_STALLS_MASK) != SOUTH_STALLS_MASK
        {
            return TownVenue::LatrineSouth;
        }
    }
    preferred
}

/// Plans a character-grade 3D door-to-door route via `NpcNavSystem` (`SettlementNavGraph` A*,
/// up to 16 waypoints across doorways, bridges & 2F stairs!) whenever entering OR exiting any
/// cutaway building or multi-storey floor, falling back cleanly to `plan_route` in standalone tests.
#[cfg_attr(not(test), allow(dead_code))]
fn plan_route_3d(
    r: &mut LivingResident,
    ax: i32,
    az: i32,
    afloor: u8,
    dest: TownVenue,
    npc_nav: Option<&mut NpcNavSystem>,
) {
    plan_route_3d_with_scene(r, ax, az, afloor, dest, npc_nav, None);
}

/// Wave-11 (`P2.1` / `RC-6.2`): Snaps a dwelling `SleepingIndoors` / `InnLodging` resident onto
/// their real `PropKind::InnBed` mattress (`y_mm >= 570` on 1F, `4_022` on 2F) with aligned yaw.
fn snap_resident_onto_sleep_bed(
    r: &LivingResident,
    agents: &mut AgentStore,
    scene: Option<&SettlementScene>,
) {
    if r.wp_idx < r.wp_len
        || !matches!(
            r.goal,
            LiveActivityGoal::SleepingIndoors | LiveActivityGoal::InnLodging
        )
    {
        return;
    }
    let Some(anchor) = VenueSlotRing::sleep_bed_anchor(r.target_venue, r.resident_id, scene) else {
        return;
    };
    let ai = r.agent_idx;
    if ai >= agents.tier0_count {
        return;
    }
    agents.rel_x_mm[ai] = anchor.bed_x_mm;
    agents.rel_z_mm[ai] = anchor.bed_z_mm;
    agents.elevation_mm[ai] = anchor.mattress_y_mm;
    agents.floor_level[ai] = anchor.floor_level;
    agents.yaw_u16[ai] = anchor.bed_yaw_u16;
    agents.vel_x_mm[ai] = 0;
    agents.vel_z_mm[ai] = 0;
    agents.anim_state[ai] = ANIM_IDLE;
    agents.is_indoors[ai] = true;
    if let Some(bid) = anchor.bed_building_id {
        agents.active_building[ai] = Some(bid);
    } else if let Some(sc) = scene {
        agents.active_building[ai] = sc
            .buildings
            .iter()
            .find(|b| b.contains_cutaway(anchor.bed_x_mm, anchor.bed_z_mm))
            .map(|b| u16::from(b.id));
    } else if r.target_venue != TownVenue::WinehouseInn2F
        && let Some(bid) = r.home_building_id
    {
        agents.active_building[ai] = Some(u16::from(bid));
    }
}

fn plan_route_3d_with_scene(
    r: &mut LivingResident,
    ax: i32,
    az: i32,
    afloor: u8,
    dest: TownVenue,
    npc_nav: Option<&mut NpcNavSystem>,
    scene: Option<&SettlementScene>,
) {
    // Wave-20 (`W20-4`): Universal `28/28` `TownVenue` 3D weighted A* routing — removed the
    // legacy 11-venue whitelist so EVERY non-confectioner commute uses `SettlementNavGraph` A*!
    let is_sleep_goal = matches!(
        r.goal,
        LiveActivityGoal::SleepingIndoors | LiveActivityGoal::InnLodging
    );
    if let Some(nav) = npc_nav {
        let slot_idx = r
            .resident_id
            .wrapping_add((r.meals_bought.wrapping_add(r.chats_done) & 0x07) as u8);
        let (dx, dz, dfloor) = if is_sleep_goal
            && let Some(anchor) = VenueSlotRing::sleep_bed_anchor(dest, r.resident_id, scene)
        {
            (anchor.bedside_x_mm, anchor.bedside_z_mm, anchor.floor_level)
        } else {
            let (sx, sz) = VenueSlotRing::slot_pos_mm_with_scene(dest, slot_idx, scene);
            (sx, sz, dest.floor_level())
        };
        let same_venue = r.target_venue == dest && afloor == dfloor;
        let has_bldg = |needle: &str| {
            scene.is_some_and(|sc| {
                sc.buildings
                    .iter()
                    .any(|b| !b.is_background_shell && b.name_zh.contains(needle))
            })
        };
        let has_bing = has_bldg("安居坊民居丙");
        let has_ding = has_bldg("安居坊民居丁");
        let has_sw_n = has_bldg("南岸合院民居");
        let has_sw_s = has_bldg("南岸麦田居");
        let has_se_th = has_bldg("戏坊南居");
        let in_home_bedroom = is_sleep_goal
            && afloor == dfloor
            && match dest {
                TownVenue::HousingWest => {
                    (-8_000..=-2_500).contains(&ax) && (-34_500..=-25_000).contains(&az)
                }
                TownVenue::HousingEast => {
                    (19_600..=25_600).contains(&ax) && (-34_500..=-25_000).contains(&az)
                }
                TownVenue::HomeWestQuarter if has_bing => {
                    (37_000..=43_000).contains(&ax) && (-36_500..=-25_000).contains(&az)
                }
                TownVenue::HomeWestQuarter => {
                    (-8_000..=-2_500).contains(&ax) && (-34_500..=-25_000).contains(&az)
                }
                TownVenue::HomeEastAlley if has_ding => {
                    (53_600..=60_400).contains(&ax) && (-36_500..=-25_000).contains(&az)
                }
                TownVenue::HomeEastAlley => {
                    (19_600..=25_600).contains(&ax) && (-34_500..=-25_000).contains(&az)
                }
                TownVenue::HousingSwNorth if has_sw_n => {
                    (-44_500..=-38_000).contains(&ax) && (24_400..=35_400).contains(&az)
                }
                TownVenue::HousingSwNorth => {
                    (-8_000..=-2_500).contains(&ax) && (-34_500..=-25_000).contains(&az)
                }
                TownVenue::HousingSwSouth if has_sw_s => {
                    (-44_500..=-38_000).contains(&ax) && (38_400..=47_900).contains(&az)
                }
                TownVenue::HousingSwSouth => {
                    (-8_000..=-2_500).contains(&ax) && (-34_500..=-25_000).contains(&az)
                }
                TownVenue::HousingSeTheater if has_se_th => {
                    (45_000..=51_600).contains(&ax) && (47_800..=58_200).contains(&az)
                }
                TownVenue::HousingSeTheater => {
                    (19_600..=25_600).contains(&ax) && (-34_500..=-25_000).contains(&az)
                }
                TownVenue::WinehouseInn2F => afloor == 1,
                _ => false,
            };
        let in_home_parlor = is_sleep_goal
            && afloor == 0
            && dfloor == 0
            && !has_bing
            && match dest {
                TownVenue::HousingWest
                | TownVenue::HomeWestQuarter
                | TownVenue::HousingSwNorth
                | TownVenue::HousingSwSouth => {
                    (-14_500..=-8_000).contains(&ax) && (-34_500..=-25_000).contains(&az)
                }
                TownVenue::HousingEast | TownVenue::HomeEastAlley | TownVenue::HousingSeTheater => {
                    (12_600..=19_600).contains(&ax) && (-34_500..=-25_000).contains(&az)
                }
                _ => false,
            };
        r.target_venue = dest;
        if same_venue
            && (in_home_bedroom || (!is_sleep_goal && (ax - dx).abs() + (az - dz).abs() < 4_200))
        {
            r.nav_path = NpcPath3d::default();
            r.waypoints[0] = (ax, az);
            r.wp_len = 1;
            r.wp_idx = 0;
            r.nav_stuck_ticks = 0;
            r.nav_detour_ticks = 0;
            return;
        }
        // Direct 2-hop indoor doorway 3D path from `堂屋` dining parlor straight into `卧房` bedside!
        if in_home_parlor {
            let door_x = if matches!(
                dest,
                TownVenue::HousingWest
                    | TownVenue::HomeWestQuarter
                    | TownVenue::HousingSwNorth
                    | TownVenue::HousingSwSouth
            ) {
                -8_000
            } else {
                19_600
            };
            let mut path = NpcPath3d::default();
            path.waypoints[0] = crate::npc_nav::NpcWaypoint3d {
                node_id: u16::MAX,
                x_mm: door_x,
                y_mm: 52,
                z_mm: -29_700,
                floor_level: 0,
                building_id: r.home_building_id.map(u16::from),
                is_stair: false,
                is_doorway: true,
                is_bridge: false,
            };
            path.waypoints[1] = crate::npc_nav::NpcWaypoint3d {
                node_id: u16::MAX,
                x_mm: dx,
                y_mm: 52,
                z_mm: dz,
                floor_level: 0,
                building_id: r.home_building_id.map(u16::from),
                is_stair: false,
                is_doorway: false,
                is_bridge: false,
            };
            path.len = 2;
            path.idx = 0;
            r.nav_path = path;
            sync_active_nav3d_waypoint(r, (dx, dz));
            r.nav_last_pos_mm = (ax, az);
            r.nav_stuck_ticks = 0;
            r.nav_detour_ticks = 0;
            return;
        }
        if let Some(mut path) = nav.plan_path_3d_with_scene(ax, az, afloor, dx, dz, dfloor, scene) {
            // Append the exact non-overlapping slot so residents don't stack on a shared room/street node!
            append_slot_waypoint(&mut path, dx, dz, dfloor);
            skip_rear_street_node(&mut path, ax, az, afloor);
            r.nav_path = path;
            sync_active_nav3d_waypoint(r, (dx, dz));
            r.nav_last_pos_mm = (ax, az);
            r.nav_stuck_ticks = 0;
            r.nav_detour_ticks = 0;
            return;
        }
    }
    r.nav_path = NpcPath3d::default();
    r.nav_stuck_ticks = 0;
    r.nav_detour_ticks = 0;
    plan_route(r, ax, az, dest);
}

/// Builds a clean multi-hop road/bridge path between `(ax, az)` and `dest`, always routing across
/// `清河虹桥` whenever crossing between North and South canal banks!
fn plan_route(r: &mut LivingResident, ax: i32, az: i32, dest: TownVenue) {
    let same_venue = r.target_venue == dest;
    r.target_venue = dest;
    // M67 VenueSlotRing dispersal: assign each resident a clean non-overlapping personal-space
    // slot around `dest` (or exact real `InnBed` bedside for sleeping goals!).
    let is_sleep_goal = matches!(
        r.goal,
        LiveActivityGoal::SleepingIndoors | LiveActivityGoal::InnLodging
    );
    let slot_idx = r
        .resident_id
        .wrapping_add((r.meals_bought.wrapping_add(r.chats_done) & 0x07) as u8);
    let (dx, dz) = if is_sleep_goal
        && let Some(anchor) = VenueSlotRing::sleep_bed_anchor(dest, r.resident_id, None)
    {
        (anchor.bedside_x_mm, anchor.bedside_z_mm)
    } else {
        VenueSlotRing::slot_pos_mm(dest, slot_idx)
    };
    let stay_dist = if is_sleep_goal { 1_500 } else { 4_800 };
    // If already stationed at `dest` (e.g., continuing a multi-shichen workshop shift or sleeping),
    // stay smoothly at the current station instead of pacing needlessly across the courtyard!
    if same_venue && (ax - dx).abs() + (az - dz).abs() < stay_dist {
        r.waypoints[0] = (dx, dz);
        r.wp_len = 1;
        r.wp_idx = 0;
        return;
    }

    let (bn_x, bn_z) = TownVenue::HongqiaoBridgeN.pos_mm();
    let (bs_x, bs_z) = TownVenue::HongqiaoBridgeS.pos_mm();
    let lane_off = (i32::from(r.resident_id % 3) - 1) * LANE_PITCH;
    let on_bridge_band = (11_200..=20_200).contains(&az);
    let start_south = az > 15_500;
    let dest_south = dest.is_south_of_canal();
    r.wp_idx = 0;

    if on_bridge_band {
        // M67 Root-Cause Canal-Safety Fix: if replanned while mid-bridge over the canal,
        // ALWAYS exit cleanly along the Hongqiao Bridge axis before turning east/west!
        if dest_south {
            r.waypoints[0] = (bs_x + lane_off, bs_z);
            r.waypoints[1] = (dx, dz);
            r.wp_len = 2;
        } else {
            r.waypoints[0] = (bn_x + lane_off, bn_z);
            r.waypoints[1] = (bn_x + lane_off, NORTH_TURN);
            r.waypoints[2] = (dx, dz);
            r.wp_len = 3;
        }
    } else if start_south != dest_south {
        // Must cross Hongqiao Rainbow Bridge cleanly via north/south bridge mouths!
        if !start_south {
            // First reach the open cross street, then turn through the
            // actual opening between the two feet of the lantern arch.
            r.waypoints = [
                (bn_x + lane_off, NORTH_TURN),
                (bn_x + lane_off, bn_z),
                (bs_x + lane_off, bs_z),
                (dx, dz),
            ];
            r.wp_len = 4;
        } else {
            r.waypoints = [
                (bs_x + lane_off, bs_z),
                (bn_x + lane_off, bn_z),
                (bn_x + lane_off, NORTH_TURN),
                (dx, dz),
            ];
            r.wp_len = 4;
        }
    } else if az >= 5_700 && dz < -11_000 {
        // Destinations behind the houses require a side lane; the direct
        // diagonal from a breakfast pitch would run through the awning.
        // Wave-11 nav fix: When departing from the Hongqiao north apron or canal-side
        // row (`az > 8_850`), clear north to `NORTH_TURN` first so a diagonal never snags
        // on the Hongqiao west arch foot, brazier, or canal parasols!
        let gate = jianghu_world::qinghe::cross_street(dx);
        if az > 8_850
            && (jianghu_world::qinghe::on_market(ax, az)
                || (az > 9_600 && (ax - bn_x).abs() < 2_300))
        {
            r.waypoints = [(ax, NORTH_TURN), (gate, 8_185), (gate, -13_510), (dx, dz)];
        } else {
            r.waypoints = [(gate, 8_185), (gate, 2_010), (gate, -13_510), (dx, dz)];
        }
        r.wp_len = 4;
    } else if az < -11_000 && dz >= 5_700 {
        let gate = jianghu_world::qinghe::cross_street(ax);
        r.waypoints = [(gate, -13_510), (gate, 2_010), (gate, 8_185), (dx, dz)];
        r.wp_len = 4;
    } else if (ax - dx).abs() > 1_800
        && !dest_south
        && jianghu_world::qinghe::on_market(ax, az)
        && ((az > 8_850 && dz > 8_850 && jianghu_world::qinghe::on_market(dx, dz))
            || (az > 9_600 && (ax - bn_x).abs() < 2_300))
    {
        // Clear the bridge first. A diagonal across the west foot or
        // between the brazier and parasols can end on a rounded corner.
        let exit_x = if jianghu_world::qinghe::on_market(dx, dz) {
            dx
        } else {
            (ax + dx) / 2
        };
        r.waypoints = [(ax, NORTH_TURN), (exit_x, NORTH_TURN), (dx, dz), (dx, dz)];
        r.wp_len = 3;
    } else if (ax - dx).abs() + (az - dz).abs() > 14_000 && !start_south && az > -5_000 {
        // Long north-bank walk gently curves onto Main Street (`z = 7.6 m`) so citizens walk along the street!
        let mid_x = (ax + dx) / 2;
        r.waypoints[0] = (mid_x, 7_600 + (i32::from(r.resident_id % 3) - 1) * 600);
        r.waypoints[1] = (dx, dz);
        r.wp_len = 2;
    } else {
        r.waypoints[0] = (dx, dz);
        r.wp_len = 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use jianghu_world::{SettlementScene, SongRegionAtlas};

    #[test]
    fn qinghe_walkers_can_share_the_mouth_but_never_skip_the_turn() {
        let lane = (-5150, 10600);
        let next = (-5150, 20800);
        for p in [(-5437, 10559), (-4735, 10398), (-4959, 10967)] {
            assert!(entering_hongqiao(p, lane, next));
            assert!(entering_hongqiao(p, lane, (-5150, 8215)));
        }
        for p in [(-6260, 10600), (-5150, 9650), (-4400, 10600)] {
            assert!(!entering_hongqiao(p, lane, next));
        }
        assert!(!entering_hongqiao((-5450, 10600), lane, (9200, 10600)));
        assert!(!entering_hongqiao((-5450, 8215), (-5150, 8215), lane));
        assert!(entering_hongqiao((-5334, 8560), (-5150, NORTH_TURN), lane));
        assert!(!entering_hongqiao(
            (-5334, 8560),
            (-5150, NORTH_TURN),
            (-5150, 20800)
        ));
    }

    // The loop can be entered at any point in a resident's shift. Take
    // independent launches across more than two circuits including both
    // sides of the marked aisle. No other agents are moved out of the way.
    #[test]
    fn linan_join_at_different_shifts_and_get_back_through_the_crossing() {
        use crate::{
            companion_squad::CompanionSquadState,
            festivals::{SongFestivalState, WestPier},
        };
        use lake_walkers::Walkers;
        let mut normal: Vec<_> = build_initial_regional_citizens()
            .into_iter()
            .filter(|r| r.region == WorldRegionId::LinanWestLake)
            .collect();
        let group =
            CompanionSquadState::new(linan::X, linan::Z + 12000, WorldRegionId::LinanWestLake);
        let mut runs = 0;
        let mut longest = 0;
        let mut closest = i64::MAX;
        for t in 0..26_000u64 {
            step_regional_citizens(
                t,
                &mut normal,
                5,
                AmbientWeather::ClearMild,
                &Party::default(),
                None,
            );
            if t % 401 != 0 {
                continue;
            }
            for (dx, z) in [
                (-740, linan::RETURN_Z),
                (740, linan::Z + 12000),
                (0, linan::Z + 8850),
            ] {
                let mut lake = normal.clone();
                let mut p = (linan::PIER_X + dx, z);
                let mut st = SongFestivalState::new();
                st.west_pier = WestPier::Approach;
                if lake.iter().any(|c| {
                    i64::from(c.x_mm - p.0).pow(2) + i64::from(c.z_mm - p.1).pow(2) < 765 * 765
                }) {
                    continue;
                }
                for tick in 1..=1800 {
                    let m = st
                        .advance_west_pier(p.0, p.1, &Walkers::residents(&lake))
                        .unwrap();
                    p = (m.position.0, m.position.2);
                    if let WestPier::Sailing {
                        return_requested, ..
                    } = &mut st.west_pier
                    {
                        *return_requested = true;
                    }
                    let people = Party::snapshot(p, &group, st.west_pier.walking());
                    step_regional_citizens(
                        tick as u64,
                        &mut lake,
                        5,
                        AmbientWeather::ClearMild,
                        &people,
                        None,
                    );
                    for c in &lake {
                        let gap = i64::from(c.x_mm - p.0).pow(2) + i64::from(c.z_mm - p.1).pow(2);
                        assert!(
                            gap >= 765 * 765,
                            "{t} {tick} {p:?} {:?}",
                            (c.id, c.x_mm, c.z_mm)
                        );
                        closest = closest.min(gap);
                    }
                    if !st.west_pier.engaged() {
                        longest = longest.max(tick);
                        break;
                    }
                }
                assert_eq!(
                    st.boat_ride.rides_completed, 1,
                    "{t} {dx} {z} {p:?} {:?}",
                    st.west_pier
                );
                assert_eq!(p, (linan::PIER_X, linan::RETURN_Z));
                runs += 1;
            }
        }
        assert!(runs >= 180);
        eprintln!(
            "West pier shifts {runs} longest {longest} ticks closest {} mm",
            closest.isqrt()
        );
    }

    #[test]
    fn linan_two_circuits_and_reversed_roster_keep_every_resident_supported() {
        let mut lake: Vec<_> = build_initial_regional_citizens()
            .into_iter()
            .filter(|r| r.region == WorldRegionId::LinanWestLake)
            .collect();
        assert_eq!(lake.len(), 6);
        let mut seen = [[0u8; 4]; 6];
        let mut closest = (i64::MAX, 0, 0, 0);
        let mut two_way = 0;
        let mut checkpoint = None;
        let mut first_trip = [None; 6];
        for t in 1..=26_000u64 {
            let before: [_; 6] =
                std::array::from_fn(|i| (lake[i].x_mm, lake[i].z_mm, lake[i].lake_corner));
            step_regional_citizens(
                t,
                &mut lake,
                5,
                AmbientWeather::ClearMild,
                &Party::default(),
                None,
            );
            if t == 875 {
                let mut reversed = lake.clone();
                reversed.reverse();
                checkpoint = Some(reversed);
            } else if let Some(saved) = checkpoint.as_mut() {
                step_regional_citizens(
                    t,
                    saved,
                    5,
                    AmbientWeather::ClearMild,
                    &Party::default(),
                    None,
                );
                for (a, b) in saved.iter().rev().zip(&lake) {
                    assert_eq!(
                        (
                            a.x_mm,
                            a.y_mm,
                            a.z_mm,
                            a.yaw_u16,
                            a.venue_idx,
                            a.lake_corner,
                            a.dwell_ticks,
                            a.lake_wait
                        ),
                        (
                            b.x_mm,
                            b.y_mm,
                            b.z_mm,
                            b.yaw_u16,
                            b.venue_idx,
                            b.lake_corner,
                            b.dwell_ticks,
                            b.lake_wait
                        )
                    );
                }
            }
            let mut lanes = [false; 2];
            for (i, r) in lake.iter().enumerate() {
                let (x, z) = (r.x_mm, r.z_mm);
                let deck = linan::support(x, z).expect("resident over open water");
                assert_eq!(r.y_mm, deck.y_mm);
                assert!(linan::walkable(x, z, linan::BODY));
                let dx = x - before[i].0;
                let dz = z - before[i].1;
                assert!(dx * dx + dz * dz <= 29 * 29);
                if deck.surface == linan::Surface::Crossing {
                    assert_eq!((x - linan::X).abs(), linan::LANE);
                    let returning = x > linan::X;
                    lanes[usize::from(returning)] = true;
                    assert!(if returning { dz >= 0 } else { dz <= 0 });
                    if first_trip[i].is_none() {
                        first_trip[i] = Some(t);
                    }
                }
                if r.lake_corner.is_none() {
                    assert_eq!((x, z), linan::station(r.venue_idx, r.id));
                    if before[i].2.is_some() {
                        seen[i][usize::from(r.venue_idx)] += 1;
                    }
                }
                for b in &lake[..i] {
                    let d = i64::from(x - b.x_mm).pow(2) + i64::from(z - b.z_mm).pow(2);
                    closest = closest.min((d, t, r.id, b.id));
                }
            }
            if lanes == [true, true] {
                two_way += 1;
            }
        }
        println!(
            "Linan arrivals {seen:?}, two-way {two_way} ticks, nearest {closest:?}, first bridge ticks {first_trip:?}"
        );
        assert!(seen.iter().flatten().all(|&n| n >= 2));
        assert!(two_way > 0);
        assert!(closest.0 >= i64::from(2 * linan::BODY).pow(2));
    }

    #[test]
    fn linan_busy_approach_waits_on_a_valid_station() {
        let mut lake: Vec<_> = build_initial_regional_citizens()
            .into_iter()
            .filter(|r| r.region == WorldRegionId::LinanWestLake && r.venue_idx == 0)
            .collect();
        assert_eq!(lake.len(), 2);
        for r in &mut lake {
            r.dwell_ticks = 0;
        }
        let start = (lake[1].x_mm, lake[1].z_mm);
        for tick in 0..120u64 {
            step_regional_citizens(
                tick,
                &mut lake,
                5,
                AmbientWeather::ClearMild,
                &Party::default(),
                None,
            );
        }
        assert!(lake[0].lake_corner.is_some());
        assert!(lake[1].lake_corner.is_none());
        assert_eq!(start, (lake[1].x_mm, lake[1].z_mm));
        assert!(linan::walkable(start.0, start.1, linan::BODY));
        for tick in 120..2_020u64 {
            step_regional_citizens(
                tick,
                &mut lake,
                5,
                AmbientWeather::ClearMild,
                &Party::default(),
                None,
            );
        }
        assert_ne!(start, (lake[1].x_mm, lake[1].z_mm));
    }

    #[test]
    fn living_residents_walk_across_bridge_buy_dishes_deliver_takeout_and_conserve_copper() {
        let mut rng = RngService::new(0x3939_1082);
        let content = jianghu_core::ContentRegistry::load_or_empty(std::path::Path::new("."));
        let atlas = SongRegionAtlas::generate(0x3939_1082, 1_200, &content);
        let scene = SettlementScene::build_qinghe(&mut rng);
        let mut agents = AgentStore::generate(1_200, 180, &atlas, &scene, &mut rng);
        let mut gastro = GastronomyState::new();
        let mut life = LivingWorldRoutineState::bind_to_tier0_agents(&mut agents);
        assert_eq!(life.residents.len(), LIVING_RESIDENT_COUNT);

        let copper_before: u64 = life
            .residents
            .iter()
            .map(|r| u64::from(r.copper_wen))
            .sum::<u64>()
            + life
                .households
                .iter()
                .map(|h| u64::from(h.shared_savings_wen))
                .sum::<u64>()
            + u64::from(life.yamen_tax_treasury_wen)
            + u64::from(gastro.guild_kitchen_copper);

        // Simulate 1,800 ticks (30 simulated seconds across multiple shichen transitions)
        for tick in 0..1_800u64 {
            let shichen = ((tick / 300) % 8) as u8;
            if tick.is_multiple_of(300) {
                gastro.step_shichen_supply_chain(shichen, 1, &mut rng);
            }
            life.step_tick(tick, 1, shichen, &mut agents, &mut gastro, &mut rng);
            // Integrate positions just like SimWorld
            for r in &life.residents {
                let i = r.agent_idx;
                agents.rel_x_mm[i] += agents.vel_x_mm[i] / 60;
                agents.rel_z_mm[i] += agents.vel_z_mm[i] / 60;
            }
        }

        let copper_after: u64 = life
            .residents
            .iter()
            .map(|r| u64::from(r.copper_wen))
            .sum::<u64>()
            + life
                .households
                .iter()
                .map(|h| u64::from(h.shared_savings_wen))
                .sum::<u64>()
            + u64::from(life.yamen_tax_treasury_wen)
            + u64::from(gastro.guild_kitchen_copper);
        assert_eq!(
            copper_before, copper_after,
            "Copper currency must be bit-exact conserved!"
        );
        assert!(
            life.total_meals_bought_live > 0,
            "Live citizens must buy and eat real Song dishes"
        );
        assert!(
            life.total_takeouts_delivered_live > 0,
            "Takeout runners must physically carry and deliver lacquer food-boxes across Hongqiao"
        );
    }

    #[test]
    fn linan_perpendicular_residents_serialize_cleanly_without_clipping_or_deadlock() {
        // 1. Reproduce the exact #327 perpendicular crossing at `(1_843_240, 2_210_650)`:
        //    res[24] (eastbound at z=2_210_650) and res[27] (northbound at x=1_843_240) released
        //    simultaneously must stay >= 730 mm swept-clear, serialize cleanly, and match in reverse order.
        let make_pair = || {
            let mut pair: Vec<_> = build_initial_regional_citizens()
                .into_iter()
                .filter(|r| r.region == WorldRegionId::LinanWestLake && matches!(r.id, 24 | 27))
                .collect();
            assert_eq!(pair.len(), 2);
            // Configure res[24] eastbound toward arch causeway & res[27] northbound onto pier approach
            let (r24, r27) = if pair[0].id == 24 {
                let (a, b) = pair.split_at_mut(1);
                (&mut a[0], &mut b[0])
            } else {
                let (a, b) = pair.split_at_mut(1);
                (&mut b[0], &mut a[0])
            };
            // Pick authored perpendicular legs crossing at `(pier + 900, SOUTH_GATE_Z)` = `(1_836_900, 2_210_650)`:
            // r24 walks due East on `(1, 1)` along `z = 2_210_650`, r27 walks due North on `(3, 2)` along `x = 1_836_900`.
            r24.venue_idx = 1;
            r24.lake_corner = Some(1);
            r24.x_mm = 1_836_000;
            r24.z_mm = 2_210_650;
            r24.yaw_u16 = 0; // due East (+X)

            r27.venue_idx = 3;
            r27.lake_corner = Some(2);
            r27.x_mm = 1_836_900;
            r27.z_mm = 2_211_198;
            r27.yaw_u16 = 49_152; // due North (-Z)
            pair
        };

        let mut fwd = make_pair();
        let mut rev = make_pair();
        rev.reverse();

        let mut min_swept_d2 = i128::MAX;
        for tick in 0..160u64 {
            let p0 = (fwd[0].x_mm, fwd[0].z_mm);
            let p1 = (fwd[1].x_mm, fwd[1].z_mm);
            step_regional_citizens(
                tick,
                &mut fwd,
                5,
                AmbientWeather::ClearMild,
                &Party::default(),
                None,
            );
            step_regional_citizens(
                tick,
                &mut rev,
                5,
                AmbientWeather::ClearMild,
                &Party::default(),
                None,
            );

            // Verify slice-order invariance
            for (a, b) in rev.iter().rev().zip(&fwd) {
                assert_eq!(
                    (a.x_mm, a.z_mm, a.yaw_u16, a.lake_corner),
                    (b.x_mm, b.z_mm, b.yaw_u16, b.lake_corner),
                    "tick {tick}: lake resident clearance must be slice-order invariant"
                );
            }

            let q0 = (fwd[0].x_mm, fwd[0].z_mm);
            let q1 = (fwd[1].x_mm, fwd[1].z_mm);
            let (x, z) = (i128::from(p0.0 - p1.0), i128::from(p0.1 - p1.1));
            let (vx, vz) = (i128::from(q0.0 - q1.0) - x, i128::from(q0.1 - q1.1) - z);
            let den = (vx * vx + vz * vz).max(1);
            let t = (-(x * vx + z * vz)).clamp(0, den);
            let gap = (x * den + vx * t).pow(2) + (z * den + vz * t).pow(2);
            let d2 = gap / (den * den);
            min_swept_d2 = min_swept_d2.min(d2);
            assert!(
                d2 >= 730 * 730,
                "tick {tick}: perpendicular residents clipped ({p0:?}->{q0:?} vs {p1:?}->{q1:?}, min={} mm)",
                d2.isqrt()
            );
        }
        assert!(
            fwd[0].x_mm > 1_838_500 && fwd[1].z_mm < 2_209_200,
            "both perpendicular residents must cross cleanly without deadlocking (ended at {:?}, {:?})",
            (fwd[0].x_mm, fwd[0].z_mm),
            (fwd[1].x_mm, fwd[1].z_mm)
        );
        assert!(min_swept_d2 >= 730 * 730);

        // 2. Full 1,280-frame West Lake live-input review check verifying exact 10-actor swept
        //    clearance (`>= 730 mm` resident/companion, `>= 765 mm` player) across all 2,560 ticks!
        let content = jianghu_core::ContentRegistry::default();
        let mut world = crate::sim::SimWorld::new(42, 1_200, 96, &content);
        world.step(crate::sim::PlayerIntent {
            travel_region: Some(WorldRegionId::LinanWestLake as u8),
            ..Default::default()
        });
        let snapshot = |w: &crate::sim::SimWorld| -> [(i32, i32); 10] {
            let mut pts = [(0, 0); 10];
            pts[0] = (w.player.x_mm, w.player.z_mm);
            for (dst, m) in pts[1..4].iter_mut().zip(&w.companion_squad.members) {
                *dst = (m.x_mm, m.z_mm);
            }
            let mut n = 0usize;
            for r in w
                .life_sim
                .regional_citizens
                .iter()
                .filter(|r| r.region == WorldRegionId::LinanWestLake)
            {
                pts[4 + n] = (r.x_mm, r.z_mm);
                n += 1;
            }
            assert_eq!(n, 6);
            pts
        };
        let mut prior = snapshot(&world);
        let mut party_crossed = [false; 3];
        for f in 0..1_620u32 {
            let p = &world.player;
            let mut intent = crate::sim::PlayerIntent::default();
            if f == 0 {
                intent.set_weather = Some(0);
            }
            if f < 70 {
                intent.move_x = -1_000;
            }
            if f == 86 || f == 500 {
                intent.interact_pressed = true;
            }
            if (869..965).contains(&f) && p.x_mm < linan::X - 40 {
                let dx = linan::X - p.x_mm;
                let vx = p.vel_x_mm.max(0);
                let brake_mm = ((i64::from(vx) * i64::from(vx)) / 30_000) as i32;
                if brake_mm + 40 < dx {
                    intent.move_x = (dx / 2).clamp(150, 1_000) as i16;
                }
            }
            if f >= 975 && p.z_mm > linan::Z - 16_650 {
                intent.move_z = -441;
            }
            world.set_solar_clock(1, 0.46);
            for sub in 0..2 {
                world.step(if sub == 0 { intent } else { intent.held_only() });
                let now = snapshot(&world);
                for (i, &pi) in now.iter().enumerate() {
                    let r_i: i64 = if i == 0 { 400 } else { 365 };
                    for (j, &pj) in now.iter().enumerate().skip(i + 1) {
                        let (x, z) = (
                            i128::from(prior[i].0 - prior[j].0),
                            i128::from(prior[i].1 - prior[j].1),
                        );
                        let (vx, vz) = (i128::from(pi.0 - pj.0) - x, i128::from(pi.1 - pj.1) - z);
                        let den = (vx * vx + vz * vz).max(1);
                        let t = (-(x * vx + z * vz)).clamp(0, den);
                        let gap = (x * den + vx * t).pow(2) + (z * den + vz * t).pow(2);
                        let d2 = (gap / (den * den)) as i64;
                        assert!(
                            d2 >= (r_i + 365) * (r_i + 365),
                            "frame {f} tick {} pair {i}/{j} {:?}->{pi:?} vs {:?}->{pj:?}, min={} mm",
                            world.tick,
                            prior[i],
                            prior[j],
                            d2.isqrt()
                        );
                    }
                }
                prior = now;
                for (i, m) in world.companion_squad.members.iter().enumerate() {
                    if linan::ARCH.contains(m.x_mm, m.z_mm) {
                        party_crossed[i] = true;
                    }
                }
            }
        }
        assert_eq!(party_crossed, [true; 3]);
    }

    #[test]
    fn w7_full_shichen_living_day_exercises_sleep_sanitation_bathhouse_pantry_rent_and_conserves_copper()
     {
        use crate::npc_nav::{LiveCarrierAgent, NpcNavSystem};
        use crate::supply_chain::{CarrierKind, SectorKind, SupplyChainState, SupplyVenueId};
        use jianghu_core::{ContentRegistry, RngService};
        use jianghu_world::{SettlementScene, SongRegionAtlas};

        let mut rng = RngService::new(7_301);
        let content = ContentRegistry::default();
        let atlas = SongRegionAtlas::generate(7_301, 512, &content);
        let scene = SettlementScene::build_qinghe(&mut rng);
        let mut agents = AgentStore::generate(512, 96, &atlas, &scene, &mut rng);
        let mut gastro = GastronomyState::new();
        gastro.supply_chain_coupled = true;
        let mut sc = SupplyChainState::new();
        let mut nav = NpcNavSystem::from_scene(&scene);
        let mut life = LivingWorldRoutineState::bind_to_tier0_agents(&mut agents);
        life.bind_home_buildings_from_scene(&scene);

        // Verify indoor dwelling bindings on all 8 households + 2F InnLodging resident
        assert!(life.households.iter().all(|h| h.home_building_id.is_some()));
        assert!(
            life.residents
                .iter()
                .any(|r| r.home_venue == TownVenue::WinehouseInn2F && r.home_building_id.is_some())
        );

        let mut carriers = Vec::new();
        for i in 0..agents.tier0_count {
            if agents.faction[i] == jianghu_core::Faction::Merchant as u8
                && life.resident_for_agent(i).is_none()
                && agents.active_building[i].is_none()
                && agents.rel_x_mm[i].abs() <= 60_000
                && agents.rel_z_mm[i].abs() <= 60_000
                && (agents.rel_z_mm[i] >= 5_000 || agents.rel_z_mm[i] <= -16_000)
                && carriers.len() < 4
            {
                let kind = if carriers.len() >= 2 {
                    CarrierKind::SanitationCarrier
                } else {
                    CarrierKind::FootPorter
                };
                carriers.push(LiveCarrierAgent::new(
                    i,
                    7_000 + carriers.len() as u32,
                    kind,
                ));
            }
        }
        assert!(carriers.len() >= 2, "must bind live outdoor carriers");

        let total_copper = |l: &LivingWorldRoutineState,
                            g: &GastronomyState,
                            s: &SupplyChainState,
                            cs: &[LiveCarrierAgent]|
         -> u64 {
            l.residents
                .iter()
                .map(|r| u64::from(r.copper_wen))
                .sum::<u64>()
                + l.households
                    .iter()
                    .map(|h| u64::from(h.shared_savings_wen))
                    .sum::<u64>()
                + u64::from(l.yamen_tax_treasury_wen)
                + u64::from(g.guild_kitchen_copper)
                + s.treasuries.total_copper()
                + cs.iter().map(|c| u64::from(c.purse_wen)).sum::<u64>()
        };

        let initial_copper = total_copper(&life, &gastro, &sc, &carriers);
        let mut prev_hygiene = [0u16; LIVING_RESIDENT_COUNT];
        for (ri, r) in life.residents.iter().enumerate() {
            prev_hygiene[ri] = r.hygiene_bps;
        }
        let mut sleep_magic_hygiene_violations = 0u32;

        // Run a full 12-shichen Northern Song day (28,800 ticks)
        const TICKS_PER_SHICHEN: u64 = 2_400;
        for tick in 0..(TICKS_PER_SHICHEN * 12) {
            let shichen = ((tick / TICKS_PER_SHICHEN) % 12) as u8;
            if tick.is_multiple_of(TICKS_PER_SHICHEN) {
                gastro.step_shichen_supply_chain(shichen, 1, &mut rng);
                let _ = sc.supply_coupled_gastronomy(&mut gastro);
            }
            if tick.is_multiple_of(120) {
                let _ = sc.jobs.auto_generate_replenishment_orders(
                    tick,
                    &sc.venues,
                    &sc.sanitation,
                    &sc.bathhouse,
                );
            }
            for c in &mut carriers {
                let (vx, vz) = nav.step_single_carrier(c, &mut agents, &mut sc, &scene);
                let ci = c.agent_idx;
                agents.rel_x_mm[ci] += vx / 60;
                agents.rel_z_mm[ci] += vz / 60;
                agents.sync_agent_3d_pose(ci, &scene);
            }
            life.step_with_world(
                tick,
                1,
                shichen,
                &mut agents,
                &mut gastro,
                &mut rng,
                &Default::default(),
                false,
                Some(&mut sc),
                Some(&mut nav),
                Some(&scene),
            );
            for (ri, r) in life.residents.iter().enumerate() {
                let ai = r.agent_idx;
                agents.rel_x_mm[ai] += agents.vel_x_mm[ai] / 60;
                agents.rel_z_mm[ai] += agents.vel_z_mm[ai] / 60;
                agents.sync_agent_3d_pose(ai, &scene);
                if r.goal == LiveActivityGoal::SleepingIndoors && r.hygiene_bps > prev_hygiene[ri] {
                    sleep_magic_hygiene_violations += 1;
                }
                prev_hygiene[ri] = r.hygiene_bps;
            }
        }

        // 1. Zero magic hygiene recovery during sleep (`L1`)
        assert_eq!(sleep_magic_hygiene_violations, 0);
        // 2. Toiletry, zero street relief, sanitation ledger & nightsoil farm fertility (`L3`)
        assert_eq!(life.total_street_relief_violations, 0);
        assert!(life.total_toiletry_visits_live > 0);
        assert!(sc.sanitation.total_latrine_uses > 0);
        let base_harvest = sc
            .sanitation
            .harvest_grain_with_fertility(10, &mut sc.venues);
        sc.sanitation.on_compost_delivered_to_farm(6);
        let boosted_harvest = sc
            .sanitation
            .harvest_grain_with_fertility(10, &mut sc.venues);
        assert!(
            boosted_harvest > base_harvest,
            "delivered nightsoil must strictly boost WestGrainField yield ({boosted_harvest} > {base_harvest})"
        );
        // 3. Real bathhouse visits + BoM craft production + physical carrier haulage (`L3/L4/L5`)
        assert!(life.total_baths_taken_live > 0);
        assert!(sc.venues.bom_crafts_completed > 0);
        assert!(sc.jobs.total_orders_delivered > 0);
        assert!(life.total_theater_visits_live + life.total_worship_visits_live > 0);
        // 4. Pantry blocks ex-nihilo HouseholdSupper (`L2`)
        sc.pantries.slots[0].grain_units = 0;
        sc.pantries.slots[0].fuel_units = 0;
        assert!(
            !sc.pantries.consume_household_supper(0),
            "empty household pantry must refuse ex-nihilo supper"
        );
        // 5. Weekly rent settlement on Day 7 increments `rent_paid_count` & conserves copper bit-exact (`L2`)
        let yamen_before_rent = sc.treasuries.balance(SectorKind::YamenGranary);
        life.settle_weekly_rent(7, Some(&mut sc));
        assert!(life.total_rent_payments_live >= 8);
        assert!(life.households.iter().all(|h| h.rent_paid_count == 1));
        assert!(sc.treasuries.balance(SectorKind::YamenGranary) > yamen_before_rent);
        assert_eq!(
            total_copper(&life, &gastro, &sc, &carriers),
            initial_copper,
            "multi-sector copper across all 7 treasuries, 32 residents, 8 households, kitchen, yamen & carriers must conserve bit-exact"
        );
        assert!(
            sc.venues.venue_qty(
                SupplyVenueId::WestGrainField,
                crate::supply_chain::SupplyCommodity::RawGrain
            ) > 0
        );
    }

    #[test]
    fn w7_outer_132_regional_citizens_drive_compact_needs_to_macro_civic_annexes_without_regressing_west_lake()
     {
        use jianghu_core::{ContentRegistry, RngService};
        use jianghu_world::{MacroAnnexKind, SettlementScene, SongRegionAtlas};

        let mut rng = RngService::new(7_302);
        let content = ContentRegistry::default();
        let atlas = SongRegionAtlas::generate(7_302, 256, &content);
        let scene = SettlementScene::build_qinghe(&mut rng);
        let mut agents = AgentStore::generate(256, 48, &atlas, &scene, &mut rng);
        let mut gastro = GastronomyState::new();
        let mut life = LivingWorldRoutineState::bind_to_tier0_agents(&mut agents);

        // Seed concrete physiological urges across non-West-Lake outer citizens
        for (idx, c) in life.regional_citizens.iter_mut().enumerate() {
            if c.region == WorldRegionId::LinanWestLake {
                continue;
            }
            c.dwell_ticks = 0;
            match idx % 3 {
                0 => c.bladder_bps = 8_600,
                1 => c.hygiene_bps = 3_200,
                _ => c.leisure_bps = 8_800,
            }
        }

        let mut saw_sanitation_annex = 0usize;
        let mut saw_leisure_annex = 0usize;
        for tick in 0..900u64 {
            life.step_with_world(
                tick,
                1,
                3,
                &mut agents,
                &mut gastro,
                &mut rng,
                &Default::default(),
                false,
                None,
                None,
                Some(&scene),
            );
            for c in &life.regional_citizens {
                if c.region == WorldRegionId::LinanWestLake {
                    assert!(
                        c.active_annex_kind.is_none(),
                        "West Lake citizens keep exact swept-clearance causeway routing"
                    );
                } else if c.active_annex_kind == Some(MacroAnnexKind::SanitationWellPavilion as u8)
                {
                    saw_sanitation_annex += 1;
                } else if c.active_annex_kind == Some(MacroAnnexKind::LeisureTeaStage as u8) {
                    saw_leisure_annex += 1;
                }
            }
        }
        assert!(
            saw_sanitation_annex > 0,
            "outer citizens with urgent bladder/hygiene must route to W7-1 SanitationWellPavilion annexes"
        );
        assert!(
            saw_leisure_annex > 0,
            "outer citizens with high leisure urge must route to W7-1 LeisureTeaStage annexes"
        );
    }

    #[test]
    fn w7_indoor_residents_exit_cutaway_buildings_through_doorways_with_collision() {
        use crate::npc_nav::NpcNavSystem;
        use jianghu_core::{ContentRegistry, RngService};
        use jianghu_world::{SettlementScene, SongRegionAtlas};

        let mut rng = RngService::new(7_303);
        let content = ContentRegistry::default();
        let atlas = SongRegionAtlas::generate(7_303, 256, &content);
        let scene = SettlementScene::build_qinghe(&mut rng);
        let mut agents = AgentStore::generate(256, 64, &atlas, &scene, &mut rng);
        let mut gastro = GastronomyState::new();
        let mut nav = NpcNavSystem::from_scene(&scene);
        let mut life = LivingWorldRoutineState::bind_to_tier0_agents(&mut agents);
        life.bind_home_buildings_from_scene(&scene);
        life.sync_initial_3d_poses_and_routes(&mut agents, &scene, &mut nav);

        // Place 3 non-confectioner residents directly inside 3 W1 cutaway buildings and assign
        // legacy outdoor venues whose straight-line direction goes through solid exterior walls!
        let cases = [
            (2usize, TownVenue::HousingWest, TownVenue::DawnBiscuitStall),
            (
                3usize,
                TownVenue::PublicBathhouse,
                TownVenue::ZhouqiaoNightMarket,
            ),
            (4usize, TownVenue::WaziTheater, TownVenue::QingheWinehouse),
        ];
        for &(ri, start_v, dest_v) in &cases {
            let ai = life.residents[ri].agent_idx;
            let (sx, sz) = VenueSlotRing::slot_pos_mm(start_v, ri as u8);
            agents.rel_x_mm[ai] = sx;
            agents.rel_z_mm[ai] = sz;
            agents.vel_x_mm[ai] = 0;
            agents.vel_z_mm[ai] = 0;
            agents.sync_agent_3d_pose(ai, &scene);
            assert!(
                nav.is_inside_building(sx, sz),
                "resident {ri} must start strictly inside {:?} at ({sx},{sz})",
                start_v
            );
            life.residents[ri].goal = LiveActivityGoal::MiddayDining;
            life.residents[ri].dwell_ticks = 0;
            life.residents[ri].fatigue_bps = 1_500;
            life.residents[ri].bladder_bps = 1_000;
            life.residents[ri].hygiene_bps = 8_500;
            plan_route_3d(&mut life.residents[ri], sx, sz, 0, dest_v, Some(&mut nav));
            assert!(
                !life.residents[ri].nav_path.is_empty()
                    && life.residents[ri].nav_path.crosses_doorway,
                "indoor resident leaving {:?} for outdoor {:?} must plan a doorway-crossing 3D path",
                start_v,
                dest_v
            );
        }

        let mut exited_building = [false; 3];
        let mut arrived_outdoor = [false; 3];
        for tick in 0..4_800u64 {
            life.step_with_world(
                tick,
                1,
                3,
                &mut agents,
                &mut gastro,
                &mut rng,
                &Default::default(),
                false,
                None,
                Some(&mut nav),
                Some(&scene),
            );
            for (ci, &(ri, _, dest_v)) in cases.iter().enumerate() {
                let ai = life.residents[ri].agent_idx;
                let mut x = agents.rel_x_mm[ai] + agents.vel_x_mm[ai] / 60;
                let mut z = agents.rel_z_mm[ai] + agents.vel_z_mm[ai] / 60;
                let mut elev = agents.elevation_mm[ai];
                let mut floor = agents.floor_level[ai];
                let mut bldg = agents.active_building[ai];
                let _ = nav.step_npc_character_physics(
                    &scene, &mut x, &mut z, &mut elev, &mut floor, &mut bldg, 320, true,
                );
                agents.rel_x_mm[ai] = x;
                agents.rel_z_mm[ai] = z;
                agents.elevation_mm[ai] = elev;
                agents.floor_level[ai] = floor;
                agents.active_building[ai] = bldg;
                if bldg.is_none() {
                    exited_building[ci] = true;
                }
                let (dx, dz) = dest_v.pos_mm();
                if exited_building[ci]
                    && (x - dx).abs() + (z - dz).abs() < 6_500
                    && life.residents[ri].wp_idx >= life.residents[ri].wp_len
                {
                    arrived_outdoor[ci] = true;
                }
            }
            if arrived_outdoor.iter().all(|&ok| ok) {
                break;
            }
        }
        for (ci, &(ri, start_v, dest_v)) in cases.iter().enumerate() {
            let ai = life.residents[ri].agent_idx;
            assert!(
                exited_building[ci],
                "resident {ri} starting in {:?} must exit doorway cleanly without wall-pinning (pos=({},{}), bldg={:?})",
                start_v, agents.rel_x_mm[ai], agents.rel_z_mm[ai], agents.active_building[ai]
            );
            assert!(
                arrived_outdoor[ci],
                "resident {ri} exiting {:?} must reach outdoor {:?} with real collision enabled (pos=({},{}), goal={:?}, target={:?}, wp={}/{}, cur_wp={:?})",
                start_v,
                dest_v,
                agents.rel_x_mm[ai],
                agents.rel_z_mm[ai],
                life.residents[ri].goal,
                life.residents[ri].target_venue,
                life.residents[ri].nav_path.idx,
                life.residents[ri].nav_path.len,
                life.residents[ri].nav_path.current()
            );
        }
    }

    #[test]
    fn w7b_same_bank_latrine_choice_and_nav3d_active_waypoint_sync() {
        use crate::npc_nav::NpcNavSystem;
        use jianghu_core::{ContentRegistry, RngService};
        use jianghu_world::{SettlementScene, SongRegionAtlas};

        let mut sc = SupplyChainState::new();
        // 1. Same-bank canal parity (`az < 15_500` -> North, `az >= 15_500` -> South)
        assert_eq!(
            choose_latrine_for_position(9_520, Some(&sc)),
            TownVenue::LatrineNorth
        );
        assert_eq!(
            choose_latrine_for_position(15_500, Some(&sc)),
            TownVenue::LatrineSouth
        );
        assert_eq!(
            choose_latrine_for_position(32_000, Some(&sc)),
            TownVenue::LatrineSouth
        );
        assert_eq!(
            choose_latrine_for_position(6_000, None),
            TownVenue::LatrineNorth
        );

        // 2. Opposite-bank fallback ONLY when all 3 stalls on own bank are occupied
        assert!(sc.sanitation.try_reserve_stall(0));
        assert!(sc.sanitation.try_reserve_stall(1));
        assert_eq!(
            choose_latrine_for_position(9_520, Some(&sc)),
            TownVenue::LatrineNorth,
            "1 free north stall must keep north-bank resident on north bank"
        );
        assert!(sc.sanitation.try_reserve_stall(2));
        assert_eq!(
            choose_latrine_for_position(9_520, Some(&sc)),
            TownVenue::LatrineSouth,
            "all 3 north stalls full must fall back to free south latrine"
        );
        // Reserve all 3 south stalls too -> both banks full, stay on own bank
        assert!(sc.sanitation.try_reserve_stall(3));
        assert!(sc.sanitation.try_reserve_stall(4));
        assert!(sc.sanitation.try_reserve_stall(5));
        assert_eq!(
            choose_latrine_for_position(9_520, Some(&sc)),
            TownVenue::LatrineNorth
        );
        // Free a north stall -> south-bank resident with all 3 south stalls full falls back north
        sc.sanitation.complete_latrine_use(0, &mut sc.venues);
        assert_eq!(
            choose_latrine_for_position(30_000, Some(&sc)),
            TownVenue::LatrineNorth
        );

        // 3. `r.waypoints[0]` mirrors active `nav_path` waypoint across init, planning & live steps
        let mut rng = RngService::new(7_304);
        let content = ContentRegistry::default();
        let atlas = SongRegionAtlas::generate(7_304, 256, &content);
        let scene = SettlementScene::build_qinghe(&mut rng);
        let mut agents = AgentStore::generate(256, 64, &atlas, &scene, &mut rng);
        let mut gastro = GastronomyState::new();
        let mut nav = NpcNavSystem::from_scene(&scene);
        let mut life = LivingWorldRoutineState::bind_to_tier0_agents(&mut agents);
        life.bind_home_buildings_from_scene(&scene);
        life.sync_initial_3d_poses_and_routes(&mut agents, &scene, &mut nav);

        for r in &life.residents {
            if let Some(wp) = r.nav_path.current() {
                assert_eq!(
                    r.waypoints[0],
                    (wp.x_mm, wp.z_mm),
                    "init_nav3d_from_scene must mirror active nav_path waypoint into waypoints[0]"
                );
                assert_eq!(r.wp_len, 1);
                assert_eq!(r.wp_idx, 0);
            }
        }

        // Plan a cross-canal 3D route from east north-bank street (`40_000, 9_520`) to `LatrineSouth`
        let ri = 2usize;
        let ai = life.residents[ri].agent_idx;
        agents.rel_x_mm[ai] = 40_000;
        agents.rel_z_mm[ai] = 9_520;
        agents.sync_agent_3d_pose(ai, &scene);
        life.residents[ri].goal = LiveActivityGoal::ToiletryRelief;
        life.residents[ri].dwell_ticks = 0;
        life.residents[ri].fatigue_bps = 1_500;
        plan_route_3d(
            &mut life.residents[ri],
            40_000,
            9_520,
            0,
            TownVenue::LatrineSouth,
            Some(&mut nav),
        );
        assert!(
            life.residents[ri].nav_path.len >= 3,
            "cross-canal route must produce multi-hop 3D nav_path"
        );
        let first_wp = life.residents[ri].nav_path.current().expect("first wp");
        let last_wp =
            life.residents[ri].nav_path.waypoints[usize::from(life.residents[ri].nav_path.len - 1)];
        assert_ne!(
            (first_wp.x_mm, first_wp.z_mm),
            (last_wp.x_mm, last_wp.z_mm),
            "first cross-canal waypoint must precede the far-bank final destination"
        );
        assert_eq!(
            life.residents[ri].waypoints[0],
            (first_wp.x_mm, first_wp.z_mm),
            "plan_route_3d must sync waypoints[0] to active nav_path waypoint, not final destination"
        );

        let mut advanced_synced = false;
        for tick in 0..900u64 {
            let prev_idx = life.residents[ri].nav_path.idx;
            life.step_with_world(
                tick,
                1,
                2,
                &mut agents,
                &mut gastro,
                &mut rng,
                &Default::default(),
                false,
                None,
                Some(&mut nav),
                Some(&scene),
            );
            let mut x = agents.rel_x_mm[ai] + agents.vel_x_mm[ai] / 60;
            let mut z = agents.rel_z_mm[ai] + agents.vel_z_mm[ai] / 60;
            let mut elev = agents.elevation_mm[ai];
            let mut floor = agents.floor_level[ai];
            let mut bldg = agents.active_building[ai];
            let _ = nav.step_npc_character_physics(
                &scene, &mut x, &mut z, &mut elev, &mut floor, &mut bldg, 320, true,
            );
            agents.rel_x_mm[ai] = x;
            agents.rel_z_mm[ai] = z;
            agents.elevation_mm[ai] = elev;
            agents.floor_level[ai] = floor;
            agents.active_building[ai] = bldg;
            if let Some(cur_wp) = life.residents[ri].nav_path.current() {
                assert_eq!(
                    life.residents[ri].waypoints[0],
                    (cur_wp.x_mm, cur_wp.z_mm),
                    "tick {tick}: waypoints[0] must mirror current nav_path waypoint on every step"
                );
                if life.residents[ri].nav_path.idx > prev_idx {
                    advanced_synced = true;
                    break;
                }
            }
        }
        assert!(
            advanced_synced,
            "resident must advance onto subsequent synced 3D nav_path waypoint"
        );
    }

    #[test]
    fn w8_outer_18_city_citizens_zero_water_or_wall_clips_and_visit_supply_granary_depots() {
        use crate::npc_nav::NpcNavSystem;
        use jianghu_core::{ContentRegistry, RngService};
        use jianghu_world::{SettlementScene, SongRegionAtlas};

        let mut rng = RngService::new(8_101);
        let content = ContentRegistry::default();
        let atlas = SongRegionAtlas::generate(8_101, 256, &content);
        let scene = SettlementScene::build_qinghe(&mut rng);
        let mut agents = AgentStore::generate(256, 64, &atlas, &scene, &mut rng);
        let mut gastro = GastronomyState::new();
        let mut nav = NpcNavSystem::from_scene(&scene);
        let mut life = LivingWorldRoutineState::bind_to_tier0_agents(&mut agents);
        life.bind_home_buildings_from_scene(&scene);
        life.sync_initial_3d_poses_and_routes(&mut agents, &scene, &mut nav);

        // 1. ODY-S1: Both formerly blocked VenueSlotRing slots have zero collision push!
        for (label, venue, slot) in [
            ("LatrineSouth slot=1", TownVenue::LatrineSouth, 1u8),
            ("WaziTheater slot=0", TownVenue::WaziTheater, 0u8),
        ] {
            let (sx, sz) = VenueSlotRing::slot_pos_mm(venue, slot);
            let mut tx = sx;
            let mut tz = sz;
            let bldg = scene.building_containing(sx, sz).map(|b| b.id);
            let _ = scene.resolve_circle_collision_at_floor(&mut tx, &mut tz, 320, true, 0, bldg);
            assert_eq!(
                (tx, tz),
                (sx, sz),
                "{label} ({sx},{sz}) must sit strictly clear of solid props (pushed to ({tx},{tz}))"
            );
        }

        // 2. ODY-S3: Step all 132 outer citizens across 3,600 ticks (full 12-shichen cycle)
        let mut water_hits = 0usize;
        let mut building_hits = 0usize;
        let mut annex_prop_hits = 0usize;
        let mut saw_annex_kind = [false; 3];
        for tick in 0..3_600u64 {
            let shichen = ((tick / 300) % 12) as u8;
            life.step_with_world(
                tick,
                1,
                shichen,
                &mut agents,
                &mut gastro,
                &mut rng,
                &Default::default(),
                false,
                None,
                Some(&mut nav),
                Some(&scene),
            );
            life.constrain_outer_citizens_with_scene(
                &scene,
                WorldRegionId::QingheTown,
                0,
                0,
                0,
                0,
                false,
            );
            for c in &life.regional_citizens {
                if c.region == WorldRegionId::LinanWestLake {
                    continue;
                }
                if let Some(ak) = c.active_annex_kind
                    && (ak as usize) < saw_annex_kind.len()
                {
                    saw_annex_kind[ak as usize] = true;
                }
                if crate::character_kernel::point_in_outer_water(c.x_mm, c.z_mm, 0) {
                    water_hits += 1;
                }
                if scene.buildings.iter().any(|b| {
                    c.x_mm > b.min_x && c.x_mm < b.max_x && c.z_mm > b.min_z && c.z_mm < b.max_z
                }) {
                    building_hits += 1;
                }
                for a in &scene.macro_civic_annexes {
                    if a.region != c.region {
                        continue;
                    }
                    for p in &a.props {
                        if matches!(
                            p.kind,
                            jianghu_world::PropKind::HangingLantern
                                | jianghu_world::PropKind::DoorLeaf
                        ) {
                            continue;
                        }
                        let (hw, hd) = jianghu_world::interior_prop_half_extents_mm(p.kind);
                        if c.x_mm > p.x_mm - hw
                            && c.x_mm < p.x_mm + hw
                            && c.z_mm > p.z_mm - hd
                            && c.z_mm < p.z_mm + hd
                        {
                            annex_prop_hits += 1;
                        }
                    }
                }
            }
        }
        assert_eq!(
            water_hits, 0,
            "outer citizens must never walk into macro water planes"
        );
        assert_eq!(
            building_hits, 0,
            "outer citizens must never clip into core building footprints"
        );
        assert_eq!(
            annex_prop_hits, 0,
            "outer citizens must never clip into solid MacroCivicAnnex props"
        );
        assert!(
            saw_annex_kind[MacroAnnexKind::SanitationWellPavilion as usize],
            "outer citizens must visit SanitationWellPavilion annexes"
        );
        assert!(
            saw_annex_kind[MacroAnnexKind::SupplyGranaryDepot as usize],
            "outer citizens must actively visit SupplyGranaryDepot annexes"
        );
        assert!(
            saw_annex_kind[MacroAnnexKind::LeisureTeaStage as usize],
            "outer citizens must visit LeisureTeaStage annexes"
        );
    }

    #[test]
    fn w11_plan_route_clears_hongqiao_north_apron_before_turning_to_cross_street() {
        use jianghu_core::{ContentRegistry, RngService};
        use jianghu_world::{SettlementScene, SongRegionAtlas};

        let mut rng = RngService::new(42);
        let content = ContentRegistry::default();
        let atlas = SongRegionAtlas::generate(42, 64, &content);
        let scene = SettlementScene::build_qinghe(&mut rng);
        let mut agents = AgentStore::generate(64, 16, &atlas, &scene, &mut rng);
        let mut life = LivingWorldRoutineState::bind_to_tier0_agents(&mut agents);
        let r = &mut life.residents[0];

        // Departing from the Hongqiao north apron / arch mouth (`(-5900, 10498)` or bridge lanes)
        // or canal-side row (`az > 8_850`) toward any behind-houses venue (`dz < -11_000`) MUST
        // clear north to `NORTH_TURN` (`8_215`) first so the diagonal never snags on `ARCH_FEET[0]`
        // or canal-side fixtures.
        for (start, dest, expected_gate) in [
            ((-5_900, 10_498), TownVenue::ShrineTemple, -13_100),
            ((-5_150, 10_600), TownVenue::HousingWest, -13_100),
            ((-4_400, 10_600), TownVenue::LatrineNorth, -13_100),
            ((12_246, 9_162), TownVenue::HousingEast, 20_485),
        ] {
            r.target_venue = TownVenue::HongqiaoBridgeN;
            plan_route(r, start.0, start.1, dest);
            assert_eq!(r.wp_len, 4);
            assert_eq!(
                r.waypoints[0],
                (start.0, NORTH_TURN),
                "start {start:?} -> {dest:?} must step north to NORTH_TURN before turning west/east"
            );
            assert_eq!(r.waypoints[1], (expected_gate, 8_185));
            assert_eq!(r.waypoints[2], (expected_gate, -13_510));
            assert!(
                scene.market_clear(start, r.waypoints[0], 500, 0),
                "leg 0 {start:?} -> {:?} must clear all market solids",
                r.waypoints[0]
            );
            assert!(
                scene.market_clear(r.waypoints[0], r.waypoints[1], 500, 0),
                "leg 1 {:?} -> {:?} must clear all market solids",
                r.waypoints[0],
                r.waypoints[1]
            );
        }

        // Departing from the north arcade (`az <= 8_850`) preserves the direct side-lane path.
        r.target_venue = TownVenue::DawnBiscuitStall;
        plan_route(r, 7_431, 6_455, TownVenue::ShrineTemple);
        assert_eq!(r.wp_len, 4);
        assert_eq!(r.waypoints[0], (-13_100, 8_185));
        assert_eq!(r.waypoints[1], (-13_100, 2_010));
        assert_eq!(r.waypoints[2], (-13_100, -13_510));
    }
}
