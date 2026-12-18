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
    gastronomy::{GastronomyState, SONG_MENU},
};
use jianghu_core::{Faction, RngService, atan2_u16, cos_bps, hash::StateHasher, sin_bps};
use jianghu_world::{RegionRegistry, WorldRegionId, linan};
pub(crate) mod lake_walkers;
use lake_walkers::Party;

pub const LIVING_RESIDENT_COUNT: usize = 32;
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
}

impl TownVenue {
    /// Exact unobstructed world `(x_mm, z_mm)` anchor inside Qinghe Town.
    pub const fn pos_mm(self) -> (i32, i32) {
        match self {
            Self::HomeWestQuarter => (-24_500, 6_200),
            Self::HomeEastAlley => (24_500, 6_400),
            Self::DawnBiscuitStall => (8_200, 7_600),
            Self::QingheWinehouse => (-6_200, 5_800),
            Self::JianzhanTeaHouse => (14_600, 8_200),
            Self::ConfectionShop => (18_800, 7_400),
            Self::BeishanBrewery => (-18_200, 7_200),
            Self::ZhouqiaoNightMarket => (-4_200, 23_200),
            Self::ApothecaryHall => (-15_600, -17_800),
            Self::IronSmithy => (15_800, -17_800),
            Self::QixiaAcademy => (21_000, 29_500),
            Self::SouthFisheryPier => (31_500, 24_200),
            Self::WestGrainField => (-30_500, 7_800),
            Self::HongqiaoBridgeN => (-4_400, 10_600),
            Self::HongqiaoBridgeS => (-4_400, 20_800),
            Self::SixDoorsPost => (-2_400, -16_200),
        }
    }

    pub const fn is_south_of_canal(self) -> bool {
        matches!(
            self,
            Self::ZhouqiaoNightMarket
                | Self::QixiaAcademy
                | Self::SouthFisheryPier
                | Self::HongqiaoBridgeS
        )
    }

    pub const fn name_zh(self) -> &'static str {
        match self {
            Self::HomeWestQuarter => "西坊民宅",
            Self::HomeEastAlley => "东巷宅院",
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
            Self::WestGrainField => "西郊农田",
            Self::HongqiaoBridgeN => "清河虹桥",
            Self::HongqiaoBridgeS => "虹桥南岸",
            Self::SixDoorsPost => "六扇门巡亭",
        }
    }
}

/// Twelve standing places per venue. Businesses on the main street
/// share one survey. Elsewhere, use staggered rings on dry land.
pub struct VenueSlotRing;

impl VenueSlotRing {
    pub const SLOTS: u8 = 12;

    pub fn slot_pos_mm(venue: TownVenue, slot_idx: u8) -> (i32, i32) {
        use jianghu_world::qinghe;
        match venue {
            TownVenue::DawnBiscuitStall => return qinghe::BREAKFAST_GUESTS.at(slot_idx),
            TownVenue::JianzhanTeaHouse => return qinghe::TEA_GUESTS.at(slot_idx),
            TownVenue::QingheWinehouse => return qinghe::WINE_GUESTS.at(slot_idx),
            TownVenue::ConfectionShop => return qinghe::market_slot(slot_idx),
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
            if sz > 10_800 {
                sz = 10_800 - (i32::from(idx % 4) * 420);
            }
        } else if sz < 20_600 {
            sz = 20_600 + (i32::from(idx % 4) * 420);
        }
        (sx, sz)
    }
}

/// Real-world carried 3D prop held visually by a live citizen during their routine.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum CarriedPropKind {
    #[default]
    None = 0,
    LacquerFoodBox = 1, // 朱漆食盒 (takeout delivery runner!)
    MarketBasket = 2,   // 竹编菜篮
    TeaTray = 3,        // 建盏茶盘
    WineFlagon = 4,     // 泥封酒坛
    HerbSatchel = 5,    // 采药竹篓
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
}

impl LiveActivityGoal {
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

/// Real household unit pooling family savings & mutual support (bit-exact copper conservation!).
#[derive(Clone, Debug)]
pub struct SongHousehold {
    pub id: u8,
    pub name_zh: &'static str,
    pub shared_savings_wen: u32,
    pub rent_paid_count: u16,
}

pub const HOUSEHOLD_NAMES: [&str; 8] = [
    "郑氏厨家",
    "陆氏茶室",
    "苏氏糖坊",
    "武氏食铺",
    "赵氏农户",
    "苏氏书香",
    "欧冶匠户",
    "林氏绣坊",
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
    /// 8-Axis Real-World Homeostatic Physiology & Psychology (`0..=10_000` bps).
    pub hunger_bps: u16, // higher = hungrier
    pub thirst_bps: u16,  // higher = thirstier
    pub fatigue_bps: u16, // higher = more tired (sleep debt)
    pub social_bps: u16,  // higher = stronger belonging
    pub health_bps: u16,  // lower < 7_400 triggers real `回春堂` clinic visit!
    pub warmth_bps: u16,  // 5_000 = ideal comfort; weather shifts cold/hot
    pub hygiene_bps: u16, // restored by morning wash / inn rest
    pub stress_bps: u16,  // eased by tea, dining, music & sleep
    /// Household kinship link (`0..8`), artisan skill mastery (`4_000..=10_000`), and personal diary.
    pub household_id: u8,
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
    pub dwell_ticks: u16,
    pub meals_bought: u16,
    pub deliveries_done: u16,
    pub chats_done: u16,
    pub household_suppers: u16,
    pub kin_cares_done: u16,
    pub relief_received: u16,
    pub last_dish_served: Option<u8>,
    pub status_zh: &'static str,
    pub latest_diary_zh: String,
}

/// M68 Multi-Region Culturally Authentic Living Resident (Bianjing, Suzhou, Quanzhou, Shaolin & future R14–R21).
#[derive(Clone, Debug)]
pub struct RegionalCitizenLive {
    pub id: u8,
    pub region: WorldRegionId,
    pub name_zh: &'static str,
    pub role_zh: &'static str,
    pub x_mm: i32,
    pub z_mm: i32,
    pub y_mm: i32,
    pub yaw_u16: u16,
    pub venue_idx: u8,
    pub goal: LiveActivityGoal,
    pub dwell_ticks: u16,
    /// Next corner on the directed lake route. None means actually at the venue.
    lake_corner: Option<u8>,
    lake_wait: u32,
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
    /// M67 directed social interaction counts `[a * 32 + b]` for empirical Dunbar & reciprocity audits.
    pub social_adj: [u8; LIVING_RESIDENT_COUNT * LIVING_RESIDENT_COUNT],
    pub latest_gossip_zh: &'static str,
    pub last_planned_shichen: u8,
    pub active_takeout_leg: u8,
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
    ResidentBlueprint {
        name_zh: "郑大勺",
        role_zh: "樊楼厨头",
        home: TownVenue::HomeWestQuarter,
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
        home: TownVenue::HomeEastAlley,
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
        home: TownVenue::HomeEastAlley,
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
        home: TownVenue::HomeWestQuarter,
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
        home: TownVenue::HomeWestQuarter,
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
        home: TownVenue::HomeWestQuarter,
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
        home: TownVenue::HomeEastAlley,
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
        home: TownVenue::HomeWestQuarter,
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
        home: TownVenue::HomeWestQuarter,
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
        home: TownVenue::HomeEastAlley,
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
        home: TownVenue::HomeEastAlley,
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
        home: TownVenue::HomeEastAlley,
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
        home: TownVenue::HomeEastAlley,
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
        home: TownVenue::SixDoorsPost,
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
        home: TownVenue::HomeWestQuarter,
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
        home: TownVenue::HomeEastAlley,
        work: TownVenue::QixiaAcademy,
        nocturnal: false,
        culinary: false,
        takeout: false,
        fav_dish: 19,
        start_copper: 520,
    },
    ResidentBlueprint {
        name_zh: "柳说书",
        role_zh: "茶坊说书人",
        home: TownVenue::HomeEastAlley,
        work: TownVenue::JianzhanTeaHouse,
        nocturnal: false,
        culinary: false,
        takeout: false,
        fav_dish: 28,
        start_copper: 610,
    },
    ResidentBlueprint {
        name_zh: "吴船头",
        role_zh: "漕运船主",
        home: TownVenue::HomeWestQuarter,
        work: TownVenue::SouthFisheryPier,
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
        work: TownVenue::ConfectionShop,
        nocturnal: false,
        culinary: false,
        takeout: false,
        fav_dish: 21,
        start_copper: 560,
    },
    ResidentBlueprint {
        name_zh: "钱大娘",
        role_zh: "市井主妇",
        home: TownVenue::HomeWestQuarter,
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
        home: TownVenue::HomeWestQuarter,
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
        home: TownVenue::HomeEastAlley,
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
        home: TownVenue::HomeEastAlley,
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
        home: TownVenue::HomeEastAlley,
        work: TownVenue::QingheWinehouse,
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
        home: TownVenue::HomeEastAlley,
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
        home: TownVenue::HomeWestQuarter,
        work: TownVenue::ZhouqiaoNightMarket,
        nocturnal: false,
        culinary: false,
        takeout: false,
        fav_dish: 15,
        start_copper: 890,
    },
];

/// Smooth shortest-arc integer yaw step (`u16` full circle = `65_536`) eliminating 1-frame 180° snaps!
#[inline]
pub fn turn_towards_u16(current: u16, target: u16, max_step: u16) -> u16 {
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
            social_adj: [0u8; LIVING_RESIDENT_COUNT * LIVING_RESIDENT_COUNT],
            latest_gossip_zh: TOWN_GOSSIP_POOL[0],
            last_planned_shichen: 255,
            active_takeout_leg: 0,
        }
    }

    /// Binds all 32 named Northern Song living citizens onto real peaceful Tier-0 agents in `agents`.
    pub fn bind_to_tier0_agents(agents: &mut AgentStore) -> Self {
        let mut peaceful_indices = Vec::with_capacity(LIVING_RESIDENT_COUNT);
        for i in 0..agents.tier0_count {
            let fac = Faction::from_u8(agents.faction[i]);
            if matches!(
                fac,
                Faction::Civilian | Faction::Merchant | Faction::Scholar
            ) && !agents.cold.get(&(i as u32)).is_some_and(|c| c.is_boss)
            {
                peaceful_indices.push(i);
                if peaceful_indices.len() >= LIVING_RESIDENT_COUNT {
                    break;
                }
            }
        }

        let mut occupied = [0u8; TownVenue::SixDoorsPost as usize + 1];
        let mut residents = Vec::with_capacity(peaceful_indices.len());
        for (ri, &agent_idx) in peaceful_indices.iter().enumerate() {
            let bp = &RESIDENT_BLUEPRINTS[ri];
            let seller = ri == usize::from(CONFECTIONER);
            // Place each bound resident cleanly around their dawn venue with gentle spacing so
            // opening streets feel authentically bustling and zero residents overlap!
            let start_venue = if bp.culinary || seller {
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
                hygiene_bps: 8_600,
                stress_bps: 1_800 + ((ri as u16 * 131) % 1_200),
                household_id: (ri % 8) as u8,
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
                } else {
                    LiveActivityGoal::DawnBreakfast
                },
                carried_prop: if bp.takeout {
                    CarriedPropKind::LacquerFoodBox
                } else if bp.work == TownVenue::JianzhanTeaHouse {
                    CarriedPropKind::TeaTray
                } else if bp.work == TownVenue::BeishanBrewery {
                    CarriedPropKind::WineFlagon
                } else if bp.work == TownVenue::ApothecaryHall {
                    CarriedPropKind::HerbSatchel
                } else if ri % 5 == 0 {
                    CarriedPropKind::MarketBasket
                } else {
                    CarriedPropKind::None
                },
                target_venue: start_venue,
                waypoints: [(sx, sz); 4],
                wp_len: 1,
                wp_idx: 0,
                dwell_ticks: 40 + (ri as u16 * 17) % 120,
                meals_bought: 0,
                deliveries_done: 0,
                chats_done: 0,
                household_suppers: 0,
                kin_cares_done: 0,
                relief_received: 0,
                last_dish_served: None,
                status_zh: if seller {
                    "分酥 · 包茶果"
                } else if bp.takeout {
                    "提朱漆食盒赴书院"
                } else if bp.culinary {
                    "开炉备鲜·烹宋味"
                } else {
                    "晓市候购武大炊饼"
                },
                latest_diary_zh: format!("卯时·{}晨起整装赴{}", bp.name_zh, bp.work.name_zh()),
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
                shared_savings_wen: 600,
                rent_paid_count: 0,
            })
            .collect();

        let max_agent_idx = residents.iter().map(|r| r.agent_idx).max().unwrap_or(0);
        let mut agent_to_resident = vec![u8::MAX; max_agent_idx + 1];
        for (ri, r) in residents.iter().enumerate() {
            agent_to_resident[r.agent_idx] = ri as u8;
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
            social_adj: [0u8; LIVING_RESIDENT_COUNT * LIVING_RESIDENT_COUNT],
            latest_gossip_zh: TOWN_GOSSIP_POOL[0],
            last_planned_shichen: 0,
            active_takeout_leg: 0,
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
        self.step_with_visitors(
            tick,
            day,
            shichen_idx,
            agents,
            gastronomy,
            rng,
            &Party::default(),
            false,
        );
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn step_with_visitors(
        &mut self,
        tick: u64,
        day: u16,
        shichen_idx: u8,
        agents: &mut AgentStore,
        gastronomy: &mut GastronomyState,
        rng: &mut RngService,
        party: &Party,
        shop_customer: bool,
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
        }
        let weather_shifted_to_rain =
            self.weather == AmbientWeather::LightRain && prev_weather != AmbientWeather::LightRain;

        // First collect positions & household illness flags (O(32), zero alloc).
        let mut pos_cache = [(0i32, 0i32); LIVING_RESIDENT_COUNT];
        let mut hh_has_ill = [false; 8];
        for (ri, r) in self.residents.iter().enumerate() {
            if r.agent_idx < agents.tier0_count {
                pos_cache[ri] = (agents.rel_x_mm[r.agent_idx], agents.rel_z_mm[r.agent_idx]);
            }
            if r.health_bps < 7_200 && (r.household_id as usize) < hh_has_ill.len() {
                hh_has_ill[r.household_id as usize] = true;
            }
        }

        for ri in 0..self.residents.len() {
            let agent_idx = self.residents[ri].agent_idx;
            if agent_idx >= agents.tier0_count {
                continue;
            }
            if agents.ai_state[agent_idx] == AI_DEAD || agents.ai_state[agent_idx] == AI_FLEE {
                continue;
            }

            let ax = agents.rel_x_mm[agent_idx];
            let az = agents.rel_z_mm[agent_idx];

            // 1. Continuous gentle homeostatic need drift every 15 ticks (4×/sec)
            if (tick + ri as u64).is_multiple_of(15) {
                let r = &mut self.residents[ri];
                let h_rate = match r.goal {
                    LiveActivityGoal::SleepingIndoors => 1,
                    LiveActivityGoal::WorkingCraft
                    | LiveActivityGoal::CookingWok
                    | LiveActivityGoal::DeliveringTakeout => 4,
                    _ => 2,
                };
                r.hunger_bps = r.hunger_bps.saturating_add(h_rate).min(10_000);
                r.thirst_bps = r
                    .thirst_bps
                    .saturating_add(
                        h_rate
                            + if self.weather == AmbientWeather::SummerHeat {
                                6
                            } else {
                                2
                            },
                    )
                    .min(10_000);
                if r.goal == LiveActivityGoal::SleepingIndoors {
                    r.fatigue_bps = r.fatigue_bps.saturating_sub(24);
                    r.stress_bps = r.stress_bps.saturating_sub(18);
                    r.hygiene_bps = r.hygiene_bps.saturating_add(16).min(10_000);
                    r.health_bps = r.health_bps.saturating_add(12).min(10_000);
                } else {
                    r.fatigue_bps = r.fatigue_bps.saturating_add(4).min(10_000);
                    r.hygiene_bps = r.hygiene_bps.saturating_sub(2);
                    if self.weather == AmbientWeather::CrispColdWind {
                        r.warmth_bps = r.warmth_bps.saturating_sub(8);
                    } else if self.weather == AmbientWeather::SummerHeat {
                        r.warmth_bps = r.warmth_bps.saturating_add(8).min(9_500);
                    } else {
                        r.warmth_bps = ((u32::from(r.warmth_bps) * 7 + 5_200) / 8) as u16;
                    }
                    if r.fatigue_bps > 7_600 || r.hunger_bps > 8_200 {
                        r.health_bps = r.health_bps.saturating_sub(14).max(4_500);
                        r.stress_bps = r.stress_bps.saturating_add(10).min(10_000);
                    }
                }
                // Household mutual support: if a resident's pocket copper drops below 60文, draw
                // a conserved household stipend from their kinship savings!
                if r.copper_wen < 60
                    && let Some(hh) = self.households.get_mut(r.household_id as usize)
                {
                    let stipend = 80u32.min(hh.shared_savings_wen);
                    hh.shared_savings_wen -= stipend;
                    r.copper_wen = r.copper_wen.saturating_add(stipend);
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
                        self.on_arrive_venue(ri, day, gastronomy, rng);
                        let r = &mut self.residents[ri];
                        r.goal = LiveActivityGoal::WorkingCraft;
                        if meal {
                            r.dwell_ticks = 1_080;
                        }
                    }
                    LiveActivityGoal::SleepingIndoors if old != r.goal => {
                        r.goal = LiveActivityGoal::HouseholdSupper;
                        self.on_arrive_venue(ri, day, gastronomy, rng);
                        self.residents[ri].goal = LiveActivityGoal::SleepingIndoors;
                    }
                    _ => {}
                }
                continue;
            }

            // 2. Re-evaluate circadian / real-world need-driven goal cleanly:
            //    - Never interrupt an active commute mid-street for routine shichen changes (prevents
            //      mid-street ping-pong reversals & lets citizens finish arriving at venues!).
            //    - Immediate overrides only for bedtime (`9..=11`), rain onset, acute illness/kin care,
            //      or `常平仓` destitution welfare!
            let hh_ill = hh_has_ill
                .get(self.residents[ri].household_id as usize)
                .copied()
                .unwrap_or(false);
            let is_commuting = self.residents[ri].wp_idx < self.residents[ri].wp_len;
            let in_active_dwell = self.residents[ri].dwell_ticks > 120;
            let urgent_bedtime = shichen_changed
                && matches!(shichen_idx, 9..=11)
                && !self.residents[ri].is_nocturnal
                && self.residents[ri].goal != LiveActivityGoal::SleepingIndoors;
            let urgent_welfare = self.residents[ri].copper_wen < 30
                && self.residents[ri].hunger_bps >= 7_200
                && self.residents[ri].goal != LiveActivityGoal::GranaryRelief;
            let urgent_kin_care = hh_ill
                && self.residents[ri].health_bps >= 8_000
                && !self.residents[ri].is_culinary_guild
                && !self.residents[ri].is_nocturnal
                && !self.residents[ri].is_takeout_runner
                && self.residents[ri].goal != LiveActivityGoal::KinSickCare
                && self.residents[ri].goal != LiveActivityGoal::SleepingIndoors;
            let need_replan = (shichen_changed
                && !self.residents[ri].is_takeout_runner
                && !is_commuting
                && !in_active_dwell)
                || urgent_bedtime
                || (weather_shifted_to_rain
                    && !self.residents[ri].is_culinary_guild
                    && !self.residents[ri].is_takeout_runner
                    && self.residents[ri].goal != LiveActivityGoal::SleepingIndoors)
                || urgent_welfare
                || urgent_kin_care
                || {
                    let r = &self.residents[ri];
                    r.wp_idx >= r.wp_len && r.dwell_ticks == 0
                };

            if need_replan {
                self.assign_next_real_world_goal(
                    ri,
                    (ax, az),
                    shichen_idx,
                    day,
                    hh_ill,
                    gastronomy,
                    rng,
                );
            }

            // 3. Smooth road-graph waypoint steering with arrival deceleration & capped angular turn rate!
            let res_len = self.residents.len();
            let r = &mut self.residents[ri];
            if (r.wp_idx as usize) < (r.wp_len as usize) {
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
                    if r.wp_idx >= r.wp_len {
                        // Arrived at venue! Execute concrete real-world mechanism & set dwell time.
                        agents.vel_x_mm[agent_idx] = (agents.vel_x_mm[agent_idx] * 60) / 100;
                        agents.vel_z_mm[agent_idx] = (agents.vel_z_mm[agent_idx] * 60) / 100;
                        agents.anim_state[agent_idx] = ANIM_IDLE;
                        self.on_arrive_venue(ri, day, gastronomy, rng);
                    }
                } else {
                    let target_yaw = atan2_u16(gz, gx);
                    // Smooth human turn rate (~230 deg/s max — eliminates puppet instant 180-deg snaps!)
                    let in_arcade = jianghu_world::qinghe::on_market(ax, az);
                    let new_yaw = turn_towards_u16(
                        agents.yaw_u16[agent_idx],
                        target_yaw,
                        if in_arcade { 1320 } else { 700 },
                    );
                    agents.yaw_u16[agent_idx] = new_yaw;

                    // Natural arrival deceleration inside 2.4 m radius for graceful stop!
                    let base_speed = if r.is_takeout_runner {
                        2_150
                    } else if matches!(
                        r.goal,
                        LiveActivityGoal::StreetPatrol
                            | LiveActivityGoal::KinSickCare
                            | LiveActivityGoal::GranaryRelief
                    ) {
                        1_950
                    } else {
                        1_760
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
                    agents.anim_phase[agent_idx] =
                        agents.anim_phase[agent_idx].wrapping_add(((speed * 52) / 100) as u16);
                }
            } else {
                // Dwelling peacefully at destination (eating, whisking tea, cooking, chatting, shopping)
                r.dwell_ticks = r.dwell_ticks.saturating_sub(1);
                agents.vel_x_mm[agent_idx] = (agents.vel_x_mm[agent_idx] * 76) / 100;
                agents.vel_z_mm[agent_idx] = (agents.vel_z_mm[agent_idx] * 76) / 100;
                agents.anim_state[agent_idx] = ANIM_IDLE;
                agents.anim_phase[agent_idx] = agents.anim_phase[agent_idx].wrapping_add(260);
                // Active craft/kitchen/hearth workers naturally shift facing between stove, counter & patrons
                // (eliminates frozen mannequin stiffness during multi-shichen shifts!).
                if matches!(
                    r.goal,
                    LiveActivityGoal::CookingWok
                        | LiveActivityGoal::WhiskingTea
                        | LiveActivityGoal::WorkingCraft
                ) && (tick + ri as u64 * 19).is_multiple_of(180)
                {
                    let shift = if ((tick / 180) + ri as u64).is_multiple_of(2) {
                        4_200u16
                    } else {
                        61_336u16
                    };
                    agents.yaw_u16[agent_idx] = agents.yaw_u16[agent_idx].wrapping_add(shift);
                }

                // M67 Personal-space micro-separation for non-household neighbors standing < 860 mm apart
                if r.goal != LiveActivityGoal::SleepingIndoors {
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
                        // Never nudge a dwelling citizen into the canal band (`z in 11_400..20_000`)!
                        let next_z = az + (push_z / 30);
                        agents.vel_x_mm[agent_idx] += push_x.clamp(-420, 420);
                        if !(11_400..=20_000).contains(&next_z) {
                            agents.vel_z_mm[agent_idx] += push_z.clamp(-420, 420);
                        }
                    }
                }

                // Opportunistic smooth neighbor face-to-face `叉手礼` social interaction with
                // Dunbar kinship & guild clustering + reciprocal partner reply!
                let r_goal = self.residents[ri].goal;
                let r_dwell = self.residents[ri].dwell_ticks;
                let r_chats = self.residents[ri].chats_done;
                let r_hh = self.residents[ri].household_id;
                let r_work = self.residents[ri].work_venue;
                if r_goal != LiveActivityGoal::CookingWok
                    && r_goal != LiveActivityGoal::SleepingIndoors
                    && (tick + ri as u64).is_multiple_of(30)
                {
                    // Prioritize household kin & same-guild peers (Dunbar inner rings!) before strangers
                    let mut best_partner: Option<(usize, i32, i32, u8)> = None;
                    for (oj, &(ox, oz)) in pos_cache.iter().enumerate() {
                        if oj == ri || oj >= res_len {
                            continue;
                        }
                        if self.residents[oj].is_confectioner()
                            || self.residents[oj].goal == LiveActivityGoal::SleepingIndoors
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
        }
        // M68 Step culturally distinct regional citizen cohorts (Bianjing, Suzhou, Quanzhou, Shaolin)
        step_regional_citizens(&mut self.regional_citizens, shichen_idx, party);
    }

    #[allow(clippy::too_many_arguments)]
    fn assign_next_real_world_goal(
        &mut self,
        ri: usize,
        (ax, az): (i32, i32),
        shichen_idx: u8,
        day: u16,
        household_has_ill_kin: bool,
        gastronomy: &mut GastronomyState,
        rng: &mut RngService,
    ) {
        let r = &mut self.residents[ri];

        // 1. Takeout Runner (`食盒外卖跑堂`): Continuous real-world loop picking up warm lacquer
        //    `朱漆食盒` at `清河酒楼` and carrying them across `清河虹桥` to `栖霞书院` / `建盏茶坊` / `州桥夜市`!
        if r.is_takeout_runner {
            if matches!(shichen_idx, 9..=11) {
                r.goal = LiveActivityGoal::SleepingIndoors;
                r.carried_prop = CarriedPropKind::None;
                r.status_zh = "跑堂归宅安寝";
                plan_route(r, ax, az, r.home_venue);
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
            plan_route(r, ax, az, next_venue);
            return;
        }

        // 2. Night Watchman nocturnal reversal: patrols 酉–寅时, sleeps indoors 辰–未时!
        if r.is_nocturnal {
            if matches!(shichen_idx, 1..=4) {
                r.goal = LiveActivityGoal::SleepingIndoors;
                r.status_zh = "更夫昼寝养神";
                plan_route(r, ax, az, r.home_venue);
            } else {
                r.goal = LiveActivityGoal::StreetPatrol;
                r.status_zh = "敲梆打更巡清河街";
                let next = match r.target_venue {
                    TownVenue::HongqiaoBridgeN => TownVenue::ZhouqiaoNightMarket,
                    TownVenue::ZhouqiaoNightMarket => TownVenue::QingheWinehouse,
                    _ => TownVenue::HongqiaoBridgeN,
                };
                plan_route(r, ax, az, next);
            }
            return;
        }

        // 3. Homeostatic overrides + Song public welfare (`常平仓/居养院`) + kin sick-care +
        //    weather sheltering + staggered 12-shichen Northern Song circadian rhythm!
        let weather = self.weather;
        let is_early_rural = matches!(
            r.work_venue,
            TownVenue::WestGrainField | TownVenue::SouthFisheryPier
        );
        let (goal, dest, status, prop) = if matches!(shichen_idx, 9..=11)
            || (shichen_idx == 8 && is_early_rural)
            || r.fatigue_bps >= 8_400
        {
            (
                LiveActivityGoal::SleepingIndoors,
                r.home_venue,
                "归宅安寝",
                CarriedPropKind::None,
            )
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
            // Weather-reactive rain sheltering under winehouse / teahouse eaves!
            let shelter = match ri % 3 {
                0 => TownVenue::QingheWinehouse,
                1 => TownVenue::JianzhanTeaHouse,
                _ => r.home_venue,
            };
            (
                LiveActivityGoal::RainSheltering,
                shelter,
                "微雨入茶肆檐下避雨",
                CarriedPropKind::None,
            )
        } else if shichen_idx == 6 && !r.is_culinary_guild {
            // M67 Household Evening Commensality (`酉时 · 阖家晚膳`): families gather for supper!
            (
                LiveActivityGoal::HouseholdSupper,
                r.home_venue,
                "酉时归宅阖家晚膳",
                CarriedPropKind::MarketBasket,
            )
        } else if shichen_idx == 0 && (!r.is_culinary_guild || ri.is_multiple_of(3)) {
            // Staggered dawn breakfast (`卯时 · 晓市早膳`) while cooks fire the stoves!
            let food_venue = if ri.is_multiple_of(2) {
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
        } else if r.hunger_bps >= 6_800 {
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
        } else if r.thirst_bps >= 6_600
            || (shichen_idx == 2
                && (ri.is_multiple_of(3) || r.work_venue == TownVenue::JianzhanTeaHouse))
        {
            // Staggered Tea-whisking competition (`巳时 · 建盏斗茶雅会`) while crafts continue!
            let g = if r.work_venue == TownVenue::JianzhanTeaHouse {
                LiveActivityGoal::WhiskingTea
            } else {
                LiveActivityGoal::TeaContestSocial
            };
            (
                g,
                TownVenue::JianzhanTeaHouse,
                "建盏茶坊品七汤点茶",
                CarriedPropKind::TeaTray,
            )
        } else if shichen_idx == 3 && !ri.is_multiple_of(4) {
            // Midday banquet dining (`午时`) staggered with active kitchen/craft/patrol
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
            // Lantern-lit `州桥夜市` evening promenade (`戌亥时`) for urban leisure & night-market trade!
            let (g, dest) = match ri % 4 {
                0 => (
                    LiveActivityGoal::NightMarketDining,
                    TownVenue::ConfectionShop,
                ),
                1 => (
                    LiveActivityGoal::TeaContestSocial,
                    TownVenue::JianzhanTeaHouse,
                ),
                2 => (LiveActivityGoal::HouseholdSupper, r.home_venue),
                _ => (
                    LiveActivityGoal::NightMarketDining,
                    TownVenue::ZhouqiaoNightMarket,
                ),
            };
            (
                g,
                dest,
                "游州桥夜市尝冰饮小食",
                CarriedPropKind::MarketBasket,
            )
        } else {
            // Prime daytime industry / workshop / culinary craft (`辰巳未申`) — authentic staggered
            // Song street bustle (`WorkingCraft`, `CookingWok`, `WhiskingTea`, `StreetPatrol`,
            // `MarketShopping`, `TeaContestSocial`, `MiddayDining`, `GreetingNeighbor`)!
            let phase_mix = (ri + shichen_idx as usize) % 9;
            let g = if r.work_venue == TownVenue::QingheWinehouse && r.is_culinary_guild {
                LiveActivityGoal::CookingWok
            } else if r.work_venue == TownVenue::JianzhanTeaHouse && r.is_culinary_guild {
                LiveActivityGoal::WhiskingTea
            } else if r.work_venue == TownVenue::SixDoorsPost {
                LiveActivityGoal::StreetPatrol
            } else if phase_mix == 0 {
                LiveActivityGoal::MarketShopping
            } else if phase_mix == 1 {
                LiveActivityGoal::TeaContestSocial
            } else if phase_mix == 2 {
                LiveActivityGoal::GreetingNeighbor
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
                LiveActivityGoal::TeaContestSocial => TownVenue::JianzhanTeaHouse,
                LiveActivityGoal::GreetingNeighbor => {
                    if ri.is_multiple_of(2) {
                        TownVenue::QingheWinehouse
                    } else {
                        r.home_venue
                    }
                }
                _ => r.work_venue,
            };
            let prop = match dest {
                TownVenue::ApothecaryHall => CarriedPropKind::HerbSatchel,
                TownVenue::BeishanBrewery => CarriedPropKind::WineFlagon,
                TownVenue::JianzhanTeaHouse => CarriedPropKind::TeaTray,
                TownVenue::DawnBiscuitStall | TownVenue::ConfectionShop => {
                    CarriedPropKind::MarketBasket
                }
                _ => CarriedPropKind::None,
            };
            // Guild cooks proactively cook batches if stock is low when starting a work shift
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
        plan_route(r, ax, az, dest);
    }

    fn on_arrive_venue(
        &mut self,
        ri: usize,
        day: u16,
        gastronomy: &mut GastronomyState,
        rng: &mut RngService,
    ) {
        let r = &mut self.residents[ri];
        r.dwell_ticks = match r.goal {
            LiveActivityGoal::SleepingIndoors => 1_800,
            LiveActivityGoal::WorkingCraft
            | LiveActivityGoal::CookingWok
            | LiveActivityGoal::WhiskingTea => 1_320 + ((ri as u16 * 37) % 240),
            LiveActivityGoal::DawnBreakfast
            | LiveActivityGoal::MiddayDining
            | LiveActivityGoal::NightMarketDining => 760 + ((ri as u16 * 31) % 180),
            LiveActivityGoal::HouseholdSupper => 840 + ((ri as u16 * 29) % 160),
            LiveActivityGoal::TeaContestSocial => 620 + ((ri as u16 * 23) % 160),
            _ => 420 + ((ri as u16 * 37) % 160),
        };

        match r.goal {
            LiveActivityGoal::DawnBreakfast
            | LiveActivityGoal::MiddayDining
            | LiveActivityGoal::NightMarketDining
            | LiveActivityGoal::TeaContestSocial => {
                // Weather- & venue-reactive Northern Song culinary selection!
                let desired_dish = if self.weather == AmbientWeather::SummerHeat {
                    if ri.is_multiple_of(2) { 33 } else { 35 } // 冰雪冷元子 / 梅子雪泡汤
                } else if self.weather == AmbientWeather::CrispColdWind {
                    if ri.is_multiple_of(2) { 8 } else { 5 } // 羊肉汤饼 / 拨霞供·铜锅涮肉
                } else {
                    match r.target_venue {
                        TownVenue::DawnBiscuitStall => {
                            if ri.is_multiple_of(2) { 10 } else { 8 } // 武大炊饼 / 羊肉汤饼
                        }
                        TownVenue::JianzhanTeaHouse => {
                            if ri.is_multiple_of(2) { 31 } else { 32 } // 建盏七汤点茶 / 紫苏熟水
                        }
                        TownVenue::ConfectionShop => {
                            if ri.is_multiple_of(2) { 20 } else { 21 } // 荷花酥 / 桂花酥酪
                        }
                        TownVenue::ZhouqiaoNightMarket => match ri % 3 {
                            0 => 33, // 冰雪冷元子
                            1 => 14, // 灌浆馒头
                            _ => 15, // 旋煎羊白肠
                        },
                        _ => r.favorite_dish_id,
                    }
                };
                if let Some((paid, spec)) =
                    gastronomy.serve_patron_dish(desired_dish, &mut r.copper_wen)
                {
                    r.hunger_bps = r.hunger_bps.saturating_sub(spec.satiety_bps);
                    r.thirst_bps = r.thirst_bps.saturating_sub(spec.hydration_bps);
                    r.social_bps = r.social_bps.saturating_add(450).min(10_000);
                    r.stress_bps = r.stress_bps.saturating_sub(420);
                    r.meals_bought = r.meals_bought.saturating_add(1);
                    r.last_dish_served = Some(desired_dish);
                    if self.weather == AmbientWeather::CrispColdWind
                        && matches!(desired_dish, 33 | 35)
                    {
                        self.cold_weather_iced_dish_violations =
                            self.cold_weather_iced_dish_violations.saturating_add(1);
                    }
                    r.status_zh = spec.name_zh;
                    r.latest_diary_zh = format!("品【{}】花费{}文", spec.name_zh, paid);
                    // Song commercial tax (`商税 2%` remitted from guild kitchen revenue -> Yamen!)
                    let tax = food_tax(paid).min(gastronomy.guild_kitchen_copper);
                    gastronomy.guild_kitchen_copper -= tax;
                    self.yamen_tax_treasury_wen = self.yamen_tax_treasury_wen.saturating_add(tax);
                    self.total_meals_bought_live += 1;
                    self.total_copper_spent_on_food += u64::from(paid);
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
                // Conserved craftsman wage + apprentice mastery progression + household savings deposit!
                r.craft_skill_bps = r.craft_skill_bps.saturating_add(45).min(10_000);
                let base_wage = 16 + u32::from(r.craft_skill_bps / 1_500);
                let wage = base_wage.min(gastronomy.guild_kitchen_copper);
                gastronomy.guild_kitchen_copper -= wage;
                let save = wage / 4;
                r.copper_wen = r.copper_wen.saturating_add(wage - save);
                if let Some(hh) = self.households.get_mut(r.household_id as usize) {
                    hh.shared_savings_wen = hh.shared_savings_wen.saturating_add(save);
                }
                r.latest_diary_zh = format!("烹制【{}】领工钱{}文", spec.name_zh, wage);
            }
            LiveActivityGoal::WorkingCraft => {
                r.craft_skill_bps = r.craft_skill_bps.saturating_add(35).min(10_000);
                let wage = 16u32.min(gastronomy.guild_kitchen_copper);
                gastronomy.guild_kitchen_copper -= wage;
                let save = wage / 4;
                r.copper_wen = r.copper_wen.saturating_add(wage - save);
                if let Some(hh) = self.households.get_mut(r.household_id as usize) {
                    hh.shared_savings_wen = hh.shared_savings_wen.saturating_add(save);
                }
                r.latest_diary_zh = format!("{}作坊营生(+{}文)", r.work_venue.name_zh(), wage);
            }
            LiveActivityGoal::StreetPatrol => {
                // Yamen commercial tax pays civic watchman/constable stipends (closed fiscal loop!)
                let stipend = 18u32.min(self.yamen_tax_treasury_wen);
                self.yamen_tax_treasury_wen -= stipend;
                r.copper_wen = r.copper_wen.saturating_add(stipend);
                r.latest_diary_zh = format!("打更巡街领衙署俸禄{}文", stipend);
            }
            LiveActivityGoal::ClinicTreatment => {
                let fee = 24u32.min(r.copper_wen);
                r.copper_wen -= fee;
                gastronomy.guild_kitchen_copper =
                    gastronomy.guild_kitchen_copper.saturating_add(fee);
                r.health_bps = r.health_bps.saturating_add(2_600).min(10_000);
                r.stress_bps = r.stress_bps.saturating_sub(1_200);
                r.clinic_visits = r.clinic_visits.saturating_add(1);
                self.total_clinic_treatments_live += 1;
                r.status_zh = "服汤药回春安康";
                r.latest_diary_zh = format!("回春堂诊脉抓药(-{}文·康健)", fee);
            }
            LiveActivityGoal::SleepingIndoors => {
                r.fatigue_bps = r.fatigue_bps.saturating_sub(2_400);
                r.hygiene_bps = r.hygiene_bps.saturating_add(1_800).min(10_000);
                r.latest_diary_zh = "归宅安寝·养足精神".to_owned();
            }
            LiveActivityGoal::HouseholdSupper => {
                // M67 Household evening commensality: shared home supper + mutual kin bonds!
                let hh_id = r.household_id;
                r.hunger_bps = r.hunger_bps.saturating_sub(2_800);
                r.thirst_bps = r.thirst_bps.saturating_sub(1_600);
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
            }
            LiveActivityGoal::KinSickCare => {
                // M67 Kin sick-care medicine dispatch: fetch conserved herbs & nurse ill kin!
                let hh_id = r.household_id;
                let fee = 16u32.min(r.copper_wen);
                r.copper_wen -= fee;
                gastronomy.guild_kitchen_copper =
                    gastronomy.guild_kitchen_copper.saturating_add(fee);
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
                // transfer from `yamen_tax_treasury_wen` -> citizen pocket + emergency porridge!).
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
            _ => {}
        }
    }

    pub fn write_hash(&self, h: &mut StateHasher) {
        h.u64(self.total_meals_bought_live);
        h.u64(self.total_takeouts_delivered_live);
        h.u64(self.total_chashou_greetings_live);
        h.u64(self.total_copper_spent_on_food);
        for r in &self.residents {
            h.u32(u32::from(r.hunger_bps));
            h.u32(r.copper_wen);
            h.u8(r.goal as u8);
        }
        for rc in &self.regional_citizens {
            h.i32(rc.x_mm);
            h.i32(rc.z_mm);
            h.u8(rc.goal as u8);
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
            yaw_u16: ((idx as u32 * 9_157) & 0xFFFF) as u16,
            venue_idx: vi as u8,
            goal,
            dwell_ticks: 180 + (idx as u16 * 31) % 240,
            lake_corner: None,
            lake_wait: 0,
        });
    }
    out
}

/// Follow a single authored corner. Turn in place rather than steering an
/// expanding arc through a curb. A rejected sample holds the last legal pose.
fn advance_lake(c: &mut RegionalCitizenLive, step: u8, party: &Party) {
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
    if !party.allows(from, (x, z)) || linan::constrain_step(from, (x, z), linan::BODY) != (x, z) {
        return;
    }
    let Some(deck) = linan::support(x, z) else {
        return;
    };
    (c.x_mm, c.z_mm, c.y_mm) = (x, z, deck.y_mm);
    if (x, z) == (tx, tz) {
        c.lake_corner = linan::waypoint(c.venue_idx, c.id, step + 1).map(|_| step + 1);
    }
}

fn step_regional_citizens(citizens: &mut [RegionalCitizenLive], shichen: u8, party: &Party) {
    // One traveller per directed leg. The opposite lane remains usable.
    // Existing claims last through this tick. Oldest wait wins, then lowest
    // stable citizen id. Never prioritize the order of the render entities.
    let mut occupied = [false; 4];
    let mut queue = [None; 4];
    for c in citizens
        .iter_mut()
        .filter(|c| c.region == WorldRegionId::LinanWestLake)
    {
        if c.lake_corner.is_some() {
            occupied[usize::from(c.venue_idx)] = true;
        } else if c.dwell_ticks == 0 {
            c.lake_wait = c.lake_wait.saturating_add(1);
            let next = usize::from((c.venue_idx + 1) % 4);
            queue[next] = queue[next].max(Some((c.lake_wait, std::cmp::Reverse(c.id))));
        }
    }
    for c in citizens.iter_mut() {
        if let Some(corner) = c.lake_corner {
            advance_lake(c, corner, party);
            continue;
        }
        let venues = RegionRegistry::venues_for_region(c.region);
        if venues.is_empty() {
            continue;
        }
        let target_v = venues[(c.venue_idx as usize) % venues.len()];
        let (tx, tz) = target_v.slot_pos_mm(c.id);
        let dx = tx - c.x_mm;
        let dz = tz - c.z_mm;
        let dist = dx.abs() + dz.abs();
        if dist > 600 {
            let yaw = atan2_u16(dz, dx);
            c.yaw_u16 = turn_towards_u16(c.yaw_u16, yaw, 680);
            c.x_mm += (cos_bps(c.yaw_u16) * 28) / 10_000;
            c.z_mm += (sin_bps(c.yaw_u16) * 28) / 10_000;
        } else if c.dwell_ticks > 0 {
            c.dwell_ticks -= 1;
        } else {
            // Culturally authentic regional routine transitions (obeying M67 monastic/maritime precepts!)
            // Keep Luoyang & Yangzhou cohorts on their own stone bank so no citizen crosses open river/canal water.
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
                _ => ((c.venue_idx as usize + 1) % venues.len()) as u8,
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
            c.goal = match c.region {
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
                    3 => LiveActivityGoal::MiddayDining,
                    _ => LiveActivityGoal::TeaContestSocial,
                },
                WorldRegionId::SuzhouPeachTerrace | WorldRegionId::LinanWestLake => match shichen {
                    9..=11 => LiveActivityGoal::SleepingIndoors,
                    1 | 2 | 5 | 6 => LiveActivityGoal::TeaContestSocial,
                    7 | 8 => LiveActivityGoal::NightMarketDining,
                    _ => LiveActivityGoal::WorkingCraft,
                },
                WorldRegionId::ChengduBrocade => match shichen {
                    9..=11 => LiveActivityGoal::SleepingIndoors,
                    1 | 2 | 4 => LiveActivityGoal::WorkingCraft,
                    3 | 5 => LiveActivityGoal::TeaContestSocial,
                    6 | 7 => LiveActivityGoal::HouseholdSupper,
                    _ => LiveActivityGoal::MiddayDining,
                },
                WorldRegionId::DunhuangMogao => match shichen {
                    9..=10 => LiveActivityGoal::SleepingIndoors,
                    11 | 0 => LiveActivityGoal::MonasticSutra,
                    1 | 2 | 4 | 5 => LiveActivityGoal::ForeignMerchantTrade,
                    6 | 7 => LiveActivityGoal::NightMarketDining,
                    _ => LiveActivityGoal::WorkingCraft,
                },
                WorldRegionId::LuoyangLongmen => match shichen {
                    9..=11 => LiveActivityGoal::SleepingIndoors,
                    0 | 1 => LiveActivityGoal::MonasticSutra,
                    2 | 4 | 5 => LiveActivityGoal::TeaContestSocial,
                    3 => LiveActivityGoal::MiddayDining,
                    6 | 7 => LiveActivityGoal::HouseholdSupper,
                    _ => LiveActivityGoal::WorkingCraft,
                },
                WorldRegionId::YangzhouCanal => match shichen {
                    9..=11 => LiveActivityGoal::SleepingIndoors,
                    0 => LiveActivityGoal::DawnBreakfast,
                    1 | 2 | 4 | 5 => LiveActivityGoal::DocksideStevedore,
                    7 | 8 => LiveActivityGoal::NightMarketDining,
                    _ => LiveActivityGoal::WorkingCraft,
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
                    1 | 2 | 4 | 5 => LiveActivityGoal::ForeignMerchantTrade,
                    6 | 7 => LiveActivityGoal::NightMarketDining,
                    _ => LiveActivityGoal::TeaContestSocial,
                },
                WorldRegionId::TaishanAscent | WorldRegionId::HengshanYuelu => match shichen {
                    8..=10 => LiveActivityGoal::SleepingIndoors,
                    11 | 0 | 1 => LiveActivityGoal::MonasticSutra,
                    2 | 4 | 5 => LiveActivityGoal::TeaContestSocial,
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
                        2 | 5 | 6 => LiveActivityGoal::TeaContestSocial,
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
                    2 | 4 | 5 => LiveActivityGoal::TeaContestSocial,
                    _ => LiveActivityGoal::WorkingCraft,
                },
                WorldRegionId::BianheCanalLock | WorldRegionId::CangzhouSaltGranary => {
                    match shichen {
                        9..=10 => LiveActivityGoal::SleepingIndoors,
                        11 | 0 | 1 | 4 => LiveActivityGoal::DocksideStevedore,
                        5 | 6 => LiveActivityGoal::WorkingCraft,
                        _ => LiveActivityGoal::TeaContestSocial,
                    }
                }
                WorldRegionId::LuzhouTeaPost => match shichen {
                    9..=10 => LiveActivityGoal::SleepingIndoors,
                    11 | 0 | 2 | 4 => LiveActivityGoal::ForeignMerchantTrade,
                    1 | 5 | 6 => LiveActivityGoal::TeaContestSocial,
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
                    7..=9 => LiveActivityGoal::NightMarketDining,
                    2 | 5 => LiveActivityGoal::TeaContestSocial,
                    3 => LiveActivityGoal::MiddayDining,
                    _ => LiveActivityGoal::WorkingCraft,
                },
            };
        }
    }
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

/// Builds a clean multi-hop road/bridge path between `(ax, az)` and `dest`, always routing across
/// `清河虹桥` whenever crossing between North and South canal banks!
fn plan_route(r: &mut LivingResident, ax: i32, az: i32, dest: TownVenue) {
    let same_venue = r.target_venue == dest;
    r.target_venue = dest;
    // M67 VenueSlotRing dispersal: assign each resident a clean non-overlapping personal-space
    // slot around `dest` (staying strictly clear of the Qinghe canal water band!).
    let slot_idx = r
        .resident_id
        .wrapping_add((r.meals_bought.wrapping_add(r.chats_done) & 0x07) as u8);
    let (dx, dz) = VenueSlotRing::slot_pos_mm(dest, slot_idx);
    // If already stationed at `dest` (e.g., continuing a multi-shichen workshop shift or sleeping),
    // stay smoothly at the current station instead of pacing needlessly across the courtyard!
    if same_venue && (ax - dx).abs() + (az - dz).abs() < 4_800 {
        r.waypoints[0] = (ax, az);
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
        let gate = jianghu_world::qinghe::cross_street(dx);
        r.waypoints = [(gate, 8_185), (gate, 2_010), (gate, -13_510), (dx, dz)];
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
        for t in 0..26_000 {
            step_regional_citizens(&mut normal, 5, &Party::default());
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
                    step_regional_citizens(&mut lake, 5, &people);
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
        for t in 1..=26_000 {
            let before: [_; 6] =
                std::array::from_fn(|i| (lake[i].x_mm, lake[i].z_mm, lake[i].lake_corner));
            step_regional_citizens(&mut lake, 5, &Party::default());
            if t == 875 {
                let mut reversed = lake.clone();
                reversed.reverse();
                checkpoint = Some(reversed);
            } else if let Some(saved) = checkpoint.as_mut() {
                step_regional_citizens(saved, 5, &Party::default());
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
        for _ in 0..120 {
            step_regional_citizens(&mut lake, 5, &Party::default());
        }
        assert!(lake[0].lake_corner.is_some());
        assert!(lake[1].lake_corner.is_none());
        assert_eq!(start, (lake[1].x_mm, lake[1].z_mm));
        assert!(linan::walkable(start.0, start.1, linan::BODY));
        for _ in 0..1_900 {
            step_regional_citizens(&mut lake, 5, &Party::default());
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
}
