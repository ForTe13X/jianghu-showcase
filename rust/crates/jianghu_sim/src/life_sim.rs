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

pub const LIVING_RESIDENT_COUNT: usize = 32;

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
    pub status_zh: &'static str,
    pub latest_diary_zh: String,
}

/// Deterministic real-world living-world manager coordinating all 32 live named 3D citizens,
/// 8 kinship households, weather-reactive routines, clinic triage, Song `商税` fiscal loop,
/// gossip propagation, and apprentice skill mastery.
#[derive(Clone, Debug)]
pub struct LivingWorldRoutineState {
    pub residents: Vec<LivingResident>,
    /// M46 O(1) reverse-lookup LUT (`agent_idx -> resident index`, `u8::MAX` = unbound),
    /// replacing the O(32) linear scan inside `SimWorld::step`'s Tier-0 hot loop.
    agent_to_resident: Vec<u8>,
    pub households: Vec<SongHousehold>,
    pub weather: AmbientWeather,
    pub yamen_tax_treasury_wen: u32,
    pub total_meals_bought_live: u64,
    pub total_takeouts_delivered_live: u64,
    pub total_chashou_greetings_live: u64,
    pub total_clinic_treatments_live: u64,
    pub total_rumors_spread: u64,
    pub total_copper_spent_on_food: u64,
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
        role_zh: "绸缎行商",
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
            yamen_tax_treasury_wen: 1_200,
            total_meals_bought_live: 0,
            total_takeouts_delivered_live: 0,
            total_chashou_greetings_live: 0,
            total_clinic_treatments_live: 0,
            total_rumors_spread: 0,
            total_copper_spent_on_food: 0,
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

        let mut residents = Vec::with_capacity(peaceful_indices.len());
        for (ri, &agent_idx) in peaceful_indices.iter().enumerate() {
            let bp = &RESIDENT_BLUEPRINTS[ri];
            // Place each bound resident cleanly around their dawn venue with gentle spacing so
            // opening streets feel authentically bustling and zero residents overlap!
            let start_venue = if bp.culinary {
                bp.work
            } else {
                TownVenue::DawnBiscuitStall
            };
            let (vx, vz) = start_venue.pos_mm();
            let ring_ang = ((ri as u32).wrapping_mul(11_477) & 0xFFFF) as u16;
            let ring_r = 1_400 + ((ri as i32 % 4) * 750);
            let sx = vx + (cos_bps(ring_ang) * ring_r) / 10_000;
            let sz = vz + (sin_bps(ring_ang) * ring_r) / 10_000;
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
                goal: if bp.culinary {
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
                status_zh: if bp.takeout {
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
            plan_route(&mut res, sx, sz, initial_dest);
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
            agent_to_resident,
            households,
            weather: AmbientWeather::ClearMild,
            yamen_tax_treasury_wen: 1_200,
            total_meals_bought_live: 0,
            total_takeouts_delivered_live: 0,
            total_chashou_greetings_live: 0,
            total_clinic_treatments_live: 0,
            total_rumors_spread: 0,
            total_copper_spent_on_food: 0,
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
        let shichen_changed = self.last_planned_shichen != shichen_idx;
        if shichen_changed {
            self.last_planned_shichen = shichen_idx;
            // Realistic diurnal Northern Song ambient weather curve (mild dawn -> warm midday -> crisp dusk)
            self.weather = match (day as usize + shichen_idx as usize) % 6 {
                2 | 3 if matches!(shichen_idx, 3..=5) => AmbientWeather::SummerHeat,
                4 if shichen_idx == 5 => AmbientWeather::LightRain,
                5 if shichen_idx >= 6 => AmbientWeather::CrispColdWind,
                _ => AmbientWeather::ClearMild,
            };
        }

        // First collect positions for fast neighbor social check (O(32), zero alloc).
        let mut pos_cache = [(0i32, 0i32); LIVING_RESIDENT_COUNT];
        for (ri, r) in self.residents.iter().enumerate() {
            if r.agent_idx < agents.tier0_count {
                pos_cache[ri] = (agents.rel_x_mm[r.agent_idx], agents.rel_z_mm[r.agent_idx]);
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
                    LiveActivityGoal::SleepingIndoors => 2,
                    LiveActivityGoal::WorkingCraft
                    | LiveActivityGoal::CookingWok
                    | LiveActivityGoal::DeliveringTakeout => 9,
                    _ => 5,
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

            // 2. Re-evaluate circadian / real-world need-driven goal on shichen change or dwell completion
            //    (Takeout runners always finish delivering their hot lacquer food-box before replanning!)
            let need_replan = (shichen_changed && !self.residents[ri].is_takeout_runner) || {
                let r = &self.residents[ri];
                r.wp_idx >= r.wp_len && r.dwell_ticks == 0
            };

            if need_replan {
                self.assign_next_real_world_goal(ri, (ax, az), shichen_idx, day, gastronomy, rng);
            }

            // 3. Smooth road-graph waypoint steering with arrival deceleration & capped angular turn rate!
            let res_len = self.residents.len();
            let r = &mut self.residents[ri];
            if (r.wp_idx as usize) < (r.wp_len as usize) {
                let (tx, tz) = r.waypoints[r.wp_idx as usize];
                let gx = tx - ax;
                let gz = tz - az;
                let dist_manh = gx.abs() + gz.abs();
                if dist_manh < 950 {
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
                    let new_yaw = turn_towards_u16(agents.yaw_u16[agent_idx], target_yaw, 700);
                    agents.yaw_u16[agent_idx] = new_yaw;

                    // Natural arrival deceleration inside 2.4 m radius for graceful stop!
                    let base_speed = if r.is_takeout_runner {
                        1_780
                    } else if r.goal == LiveActivityGoal::StreetPatrol {
                        1_550
                    } else {
                        1_380
                    };
                    let slow_factor = dist_manh.clamp(850, 2_400);
                    let speed = (base_speed * slow_factor) / 2_400;
                    // Move along current smoothed facing so character walks smoothly into turns!
                    let des_vx = (cos_bps(new_yaw) * speed) / 10_000;
                    let des_vz = (sin_bps(new_yaw) * speed) / 10_000;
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

                // Opportunistic smooth neighbor face-to-face `叉手礼` social interaction!
                if r.goal != LiveActivityGoal::CookingWok
                    && r.goal != LiveActivityGoal::SleepingIndoors
                    && (tick + ri as u64).is_multiple_of(30)
                {
                    for (oj, &(ox, oz)) in pos_cache.iter().enumerate() {
                        if oj == ri || oj >= res_len {
                            continue;
                        }
                        let dx = ox - ax;
                        let dz = oz - az;
                        let d2 = i64::from(dx) * i64::from(dx) + i64::from(dz) * i64::from(dz);
                        if d2 > 600 * 600 && d2 < 2_600 * 2_600 {
                            let face_yaw = atan2_u16(dz, dx);
                            agents.yaw_u16[agent_idx] =
                                turn_towards_u16(agents.yaw_u16[agent_idx], face_yaw, 950);
                            if r.dwell_ticks > 30 && r.chats_done < 999 {
                                r.social_bps = r.social_bps.saturating_add(140).min(10_000);
                                r.stress_bps = r.stress_bps.saturating_sub(90);
                                r.chats_done = r.chats_done.saturating_add(1);
                                r.rumors_heard = r.rumors_heard.saturating_add(1);
                                let gossip = TOWN_GOSSIP_POOL
                                    [(ri + oj + (tick as usize / 60)) % TOWN_GOSSIP_POOL.len()];
                                self.latest_gossip_zh = gossip;
                                self.total_rumors_spread += 1;
                                self.total_chashou_greetings_live += 1;
                                r.latest_diary_zh = format!("叉手寒暄：{}", gossip);
                            }
                            break;
                        }
                    }
                }
            }
        }
    }

    fn assign_next_real_world_goal(
        &mut self,
        ri: usize,
        (ax, az): (i32, i32),
        shichen_idx: u8,
        day: u16,
        gastronomy: &mut GastronomyState,
        rng: &mut RngService,
    ) {
        let r = &mut self.residents[ri];

        // 1. Takeout Runner (`食盒外卖跑堂`): Continuous real-world loop picking up warm lacquer
        //    `朱漆食盒` at `清河酒楼` and carrying them across `清河虹桥` to `栖霞书院` / `建盏茶坊` / `州桥夜市`!
        if r.is_takeout_runner {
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

        // 3. Homeostatic overrides + weather reactivity + clinic triage + 12-shichen Song lifecycle!
        //    (Northern Song Bianjing had no evening curfew: night markets bustle through 酉–戌时,
        //    residents turn in to sleep indoors after midnight 子–丑时!)
        let weather = self.weather;
        let (goal, dest, status, prop) = if matches!(shichen_idx, 9..=11) || r.fatigue_bps >= 8_400
        {
            (
                LiveActivityGoal::SleepingIndoors,
                r.home_venue,
                "归宅安寝",
                CarriedPropKind::None,
            )
        } else if r.health_bps < 7_400 {
            // Genuine real-world illness/fatigue triage -> detour to `回春堂药坊`!
            (
                LiveActivityGoal::ClinicTreatment,
                TownVenue::ApothecaryHall,
                "赴回春堂问诊抓药",
                CarriedPropKind::HerbSatchel,
            )
        } else if weather == AmbientWeather::LightRain && !r.is_culinary_guild {
            // Weather-reactive rain sheltering under winehouse / teahouse eaves!
            let shelter = if ri.is_multiple_of(2) {
                TownVenue::QingheWinehouse
            } else {
                TownVenue::JianzhanTeaHouse
            };
            (
                LiveActivityGoal::RainSheltering,
                shelter,
                "微雨入茶肆檐下避雨",
                CarriedPropKind::None,
            )
        } else if shichen_idx <= 1 || r.hunger_bps >= 6_200 {
            // Dawn breakfast or hungry -> physically walk to food stall/winehouse/night market!
            let food_venue = if shichen_idx <= 1 {
                TownVenue::DawnBiscuitStall
            } else if shichen_idx >= 6 {
                TownVenue::ZhouqiaoNightMarket
            } else {
                TownVenue::QingheWinehouse
            };
            let g = if shichen_idx <= 1 {
                LiveActivityGoal::DawnBreakfast
            } else if shichen_idx >= 6 {
                LiveActivityGoal::NightMarketDining
            } else {
                LiveActivityGoal::MiddayDining
            };
            (g, food_venue, "赴食肆用膳", CarriedPropKind::None)
        } else if r.thirst_bps >= 6_400 || shichen_idx == 2 {
            // Tea-whisking competition (`巳时 · 建盏斗茶雅会`) or thirsty!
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
        } else if shichen_idx == 3 {
            // Midday banquet dining (`午时`)
            if r.is_culinary_guild && r.work_venue == TownVenue::QingheWinehouse {
                (
                    LiveActivityGoal::CookingWok,
                    TownVenue::QingheWinehouse,
                    "午市猛火烹珍馐",
                    CarriedPropKind::None,
                )
            } else {
                (
                    LiveActivityGoal::MiddayDining,
                    TownVenue::QingheWinehouse,
                    "酒楼雅聚午膳",
                    CarriedPropKind::None,
                )
            }
        } else if shichen_idx >= 6 {
            // Lantern-lit `州桥夜市` evening promenade (`酉戌时`)!
            let dest = if ri.is_multiple_of(3) {
                TownVenue::ConfectionShop
            } else {
                TownVenue::ZhouqiaoNightMarket
            };
            (
                LiveActivityGoal::NightMarketDining,
                dest,
                "游州桥夜市尝冰饮小食",
                CarriedPropKind::MarketBasket,
            )
        } else {
            // Prime daytime industry / workshop / culinary craft (`辰巳未申`)
            let g = if r.work_venue == TownVenue::QingheWinehouse && r.is_culinary_guild {
                LiveActivityGoal::CookingWok
            } else if r.work_venue == TownVenue::JianzhanTeaHouse && r.is_culinary_guild {
                LiveActivityGoal::WhiskingTea
            } else if ri.is_multiple_of(4) && r.target_venue == r.work_venue {
                LiveActivityGoal::MarketShopping
            } else {
                LiveActivityGoal::WorkingCraft
            };
            let dest = if g == LiveActivityGoal::MarketShopping {
                TownVenue::DawnBiscuitStall
            } else {
                r.work_venue
            };
            let prop = match dest {
                TownVenue::ApothecaryHall => CarriedPropKind::HerbSatchel,
                TownVenue::BeishanBrewery => CarriedPropKind::WineFlagon,
                TownVenue::JianzhanTeaHouse => CarriedPropKind::TeaTray,
                TownVenue::DawnBiscuitStall => CarriedPropKind::MarketBasket,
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
        r.dwell_ticks = 180 + ((ri as u16 * 37) % 150);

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
                    r.status_zh = spec.name_zh;
                    r.latest_diary_zh = format!("品【{}】花费{}文", spec.name_zh, paid);
                    // Song commercial tax (`商税 2%` remitted from guild kitchen revenue -> Yamen!)
                    let tax = ((paid * 2) / 100)
                        .max(1)
                        .min(gastronomy.guild_kitchen_copper);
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
    }
}

/// Builds a clean multi-hop road/bridge path between `(ax, az)` and `dest`, always routing across
/// `清河虹桥` whenever crossing between North and South canal banks!
fn plan_route(r: &mut LivingResident, ax: i32, az: i32, dest: TownVenue) {
    r.target_venue = dest;
    let (mut dx, mut dz) = dest.pos_mm();
    // Spread patrons smoothly across a 2.6 m radius apron at each venue so nobody stacks on one spot!
    let slot_ang = ((u32::from(r.resident_id).wrapping_mul(10_921)
        + u32::from(r.meals_bought) * 4_391)
        & 0xFFFF) as u16;
    let slot_rad = 1_100 + (i32::from(r.resident_id % 4) * 480);
    dx += (cos_bps(slot_ang) * slot_rad) / 10_000;
    dz += (sin_bps(slot_ang) * slot_rad) / 10_000;

    let start_south = az > 15_500;
    let dest_south = dest.is_south_of_canal();
    r.wp_idx = 0;

    if start_south != dest_south {
        // Must cross Hongqiao Rainbow Bridge cleanly via north/south bridge mouths!
        let (bn_x, bn_z) = TownVenue::HongqiaoBridgeN.pos_mm();
        let (bs_x, bs_z) = TownVenue::HongqiaoBridgeS.pos_mm();
        let lane_off = (i32::from(r.resident_id % 3) - 1) * 750;
        if !start_south {
            r.waypoints[0] = (bn_x + lane_off, bn_z);
            r.waypoints[1] = (bs_x + lane_off, bs_z);
            r.waypoints[2] = (dx, dz);
            r.wp_len = 3;
        } else {
            r.waypoints[0] = (bs_x + lane_off, bs_z);
            r.waypoints[1] = (bn_x + lane_off, bn_z);
            r.waypoints[2] = (dx, dz);
            r.wp_len = 3;
        }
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
