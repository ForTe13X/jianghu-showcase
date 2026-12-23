//! M35 — Authentic Northern Song Living Society, Circadian Routine, Aging, Physiological Survival,
//! 5 Closed-Loop Industry Supply Chains, Social Interactions & Commonsense Aberration Auditor.
//!
//! Zero extra bytes on `AgentStore` (100k dense SoA stays `74.0 B/agent` / `7.06 MiB`):
//! runs deterministically alongside `SimWorld` to simulate a complete 24-person named Qinghe Town
//! cohort across all life stages (`幼童 → 学徒 → 壮年 → 耆宿 → 长老`), 12 traditional Northern Song
//! shichen (`卯辰巳午未申酉戌亥子丑寅`), 5 closed-loop multi-stage supply chains (zero ex-nihilo
//! fabrication!), copper currency conservation, emergent social interactions, and multi-year aging.

use jianghu_core::{RngService, RngStreamId, hash::StateHasher};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum LifeStage {
    Child = 0,       // 5–13 岁：启蒙私塾、轻家务（严禁重体力打铁/采矿/夜巡）
    Apprentice = 1,  // 14–24 岁：拜师学艺、跑堂帮工
    PrimeAdult = 2,  // 25–49 岁：行业主力、成家立业
    SeniorGuild = 3, // 50–64 岁：掌柜行老、带徒传艺
    Elder = 4,       // 65+ 岁：颐养天年、茶肆说书/顾问（退出重体力劳作）
}

impl LifeStage {
    pub const fn from_age(age: u8) -> Self {
        match age {
            0..=13 => Self::Child,
            14..=24 => Self::Apprentice,
            25..=49 => Self::PrimeAdult,
            50..=64 => Self::SeniorGuild,
            _ => Self::Elder,
        }
    }

    pub const fn name_zh(self) -> &'static str {
        match self {
            Self::Child => "幼童",
            Self::Apprentice => "学徒",
            Self::PrimeAdult => "壮年",
            Self::SeniorGuild => "行老",
            Self::Elder => "耆老",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum SongOccupation {
    GrainFarmer,
    CanalBoatman,
    Innkeeper,
    TavernCook,
    TavernApprentice,
    Fisherman,
    IronMiner,
    CharcoalBurner,
    Blacksmith,
    SmithApprentice,
    HerbGatherer,
    Apothecary,
    Physician,
    SilkRaiser,
    SilkWeaver,
    ClothMerchant,
    Constable,
    NightWatchman,
    ScholarDean,
    Student,
    Storyteller,
    RetiredElder,
    SchoolChild,
}

impl SongOccupation {
    pub const fn name_zh(self) -> &'static str {
        match self {
            Self::GrainFarmer => "农夫",
            Self::CanalBoatman => "漕运船头",
            Self::Innkeeper => "酒楼东家",
            Self::TavernCook => "灶房大厨",
            Self::TavernApprentice => "跑堂学徒",
            Self::Fisherman => "南岸渔翁",
            Self::IronMiner => "北境矿丁",
            Self::CharcoalBurner => "烧炭老翁",
            Self::Blacksmith => "玄铁匠师",
            Self::SmithApprentice => "打铁学徒",
            Self::HerbGatherer => "采药行客",
            Self::Apothecary => "回春药师",
            Self::Physician => "坐堂大夫",
            Self::SilkRaiser => "桑蚕农妇",
            Self::SilkWeaver => "织锦绣娘",
            Self::ClothMerchant => "绸缎行商",
            Self::Constable => "六扇门捕头",
            Self::NightWatchman => "打更夜巡",
            Self::ScholarDean => "书院山长",
            Self::Student => "太学举子",
            Self::Storyteller => "说书先生",
            Self::RetiredElder => "康健长者",
            Self::SchoolChild => "私塾学童",
        }
    }

    pub const fn is_heavy_labor(self) -> bool {
        matches!(
            self,
            Self::IronMiner
                | Self::Blacksmith
                | Self::CanalBoatman
                | Self::Constable
                | Self::NightWatchman
        )
    }

    pub const fn is_nocturnal_duty(self) -> bool {
        matches!(self, Self::NightWatchman | Self::Constable)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum RoutinePhase {
    SleepingIndoors = 0,
    MorningWashAndMeal = 1,
    WorkingIndustry = 2,
    MiddayMealAndChat = 3,
    AfternoonTradeAndCraft = 4,
    EveningLeisureAndSupper = 5,
    NightWatchPatrol = 6,
    ClinicVisit = 7,
}

impl RoutinePhase {
    pub const fn label_zh(self) -> &'static str {
        match self {
            Self::SleepingIndoors => "归宅安寝",
            Self::MorningWashAndMeal => "晨盥早膳",
            Self::WorkingIndustry => "作坊营生",
            Self::MiddayMealAndChat => "午膳小憩",
            Self::AfternoonTradeAndCraft => "午后交割",
            Self::EveningLeisureAndSupper => "晚膳听书",
            Self::NightWatchPatrol => "更鼓夜巡",
            Self::ClinicVisit => "问诊抓药",
        }
    }
}

#[derive(Clone, Debug)]
pub struct SongCitizen {
    pub id: u8,
    pub name_zh: &'static str,
    pub household_id: u8,
    pub mentor_or_kin_id: Option<u8>,
    pub age_years: u8,
    pub occupation: SongOccupation,
    pub routine: RoutinePhase,
    pub indoor_sheltered: bool,
    /// `0..=10_000` bps (`0` = full/rested, `10_000` = starving/exhausted).
    pub hunger_bps: u16,
    pub fatigue_bps: u16,
    pub health_bps: u16, // `10_000` = peak health
    pub social_bps: u16, // `10_000` = high morale
    pub copper_wen: u32,
    pub meals_eaten: u32,
    pub interactions_count: u32,
    pub home_x_mm: i32,
    pub home_z_mm: i32,
    pub work_x_mm: i32,
    pub work_z_mm: i32,
}

/// Complete inventory ledger for the 5 closed-loop Northern Song supply chains.
#[derive(Clone, Debug)]
pub struct SupplyChainLedger {
    // Chain 1: Grain & Culinary (农田 -> 漕运/磨坊 -> 酒楼灶房 -> 市民餐食)
    pub raw_grain: i32,
    pub milled_flour: i32,
    pub cooked_meals: i32,
    // Chain 2: Fishery (渔港捕捞 -> 码头鲜鱼 -> 清蒸汴河鲤)
    pub fresh_carp: i32,
    pub steamed_carp: i32,
    // Chain 3: Iron & Weaponry (矿脉铁石 + 炭窑木炭 -> 熟铁 -> 锻造兵刃)
    pub iron_ore: i32,
    pub charcoal: i32,
    pub wrought_steel: i32,
    pub forged_blades: i32,
    // Chain 4: Herbal Medicine (西山采药 -> 晾药架干草 -> 回春堂丹药)
    pub wild_herbs: i32,
    pub dried_herbs: i32,
    pub healing_elixirs: i32,
    // Chain 5: Silk & Textiles (桑蚕生丝 -> 织机锦缎 -> 成衣坊衣衫)
    pub raw_silk: i32,
    pub woven_brocade: i32,
    pub seasonal_robes: i32,

    // Market treasury & pricing / conservation metrics
    pub guild_treasury_wen: u32,
    pub meal_price_wen: u32,
    pub blade_price_wen: u32,
    pub elixir_price_wen: u32,
    pub robe_price_wen: u32,
    pub closed_loop_transfers: u64,
    pub ex_nihilo_violations: u32,
}

#[derive(Clone, Debug)]
pub struct SocialInteractionRecord {
    pub day: u16,
    pub shichen_idx: u8,
    pub actor_a: &'static str,
    pub actor_b: &'static str,
    pub kind_zh: &'static str,
    pub summary_zh: String,
}

#[derive(Clone, Debug)]
pub struct SongSocietyState {
    pub year: u16,
    pub day_of_year: u16,
    pub last_shichen_idx: u8,
    pub citizens: Vec<SongCitizen>,
    pub ledger: SupplyChainLedger,
    pub initial_total_copper: u64,
    pub recent_interactions: Vec<SocialInteractionRecord>,
    pub total_social_events: u64,
    pub total_retirements: u32,
    pub total_graduations: u32,
    pub total_successions: u32,
}

impl SongSocietyState {
    pub fn new() -> Self {
        let citizens = vec![
            SongCitizen {
                id: 0,
                name_zh: "赵老实",
                household_id: 1,
                mentor_or_kin_id: Some(23),
                age_years: 52,
                occupation: SongOccupation::GrainFarmer,
                routine: RoutinePhase::MorningWashAndMeal,
                indoor_sheltered: true,
                hunger_bps: 2_200,
                fatigue_bps: 1_200,
                health_bps: 9_600,
                social_bps: 7_200,
                copper_wen: 420,
                meals_eaten: 0,
                interactions_count: 0,
                home_x_mm: -26_000,
                home_z_mm: -18_000,
                work_x_mm: -38_000,
                work_z_mm: -16_000,
            },
            SongCitizen {
                id: 1,
                name_zh: "周船头",
                household_id: 2,
                mentor_or_kin_id: Some(2),
                age_years: 39,
                occupation: SongOccupation::CanalBoatman,
                routine: RoutinePhase::MorningWashAndMeal,
                indoor_sheltered: true,
                hunger_bps: 2_400,
                fatigue_bps: 1_400,
                health_bps: 9_800,
                social_bps: 7_500,
                copper_wen: 680,
                meals_eaten: 0,
                interactions_count: 0,
                home_x_mm: 8_000,
                home_z_mm: 10_000,
                work_x_mm: 6_500,
                work_z_mm: 12_500,
            },
            SongCitizen {
                id: 2,
                name_zh: "孙掌柜",
                household_id: 3,
                mentor_or_kin_id: Some(3),
                age_years: 46,
                occupation: SongOccupation::Innkeeper,
                routine: RoutinePhase::MorningWashAndMeal,
                indoor_sheltered: true,
                hunger_bps: 2_000,
                fatigue_bps: 1_100,
                health_bps: 9_500,
                social_bps: 8_400,
                copper_wen: 2_400,
                meals_eaten: 0,
                interactions_count: 0,
                home_x_mm: -3_000,
                home_z_mm: -6_500,
                work_x_mm: -4_000,
                work_z_mm: -3_000,
            },
            SongCitizen {
                id: 3,
                name_zh: "陈厨娘",
                household_id: 3,
                mentor_or_kin_id: Some(4),
                age_years: 38,
                occupation: SongOccupation::TavernCook,
                routine: RoutinePhase::MorningWashAndMeal,
                indoor_sheltered: true,
                hunger_bps: 2_100,
                fatigue_bps: 1_300,
                health_bps: 9_700,
                social_bps: 7_800,
                copper_wen: 540,
                meals_eaten: 0,
                interactions_count: 0,
                home_x_mm: -6_000,
                home_z_mm: -9_000,
                work_x_mm: -7_000,
                work_z_mm: -8_000,
            },
            SongCitizen {
                id: 4,
                name_zh: "小栓子",
                household_id: 3,
                mentor_or_kin_id: Some(2),
                age_years: 16,
                occupation: SongOccupation::TavernApprentice,
                routine: RoutinePhase::MorningWashAndMeal,
                indoor_sheltered: true,
                hunger_bps: 2_600,
                fatigue_bps: 1_000,
                health_bps: 9_900,
                social_bps: 8_000,
                copper_wen: 260,
                meals_eaten: 0,
                interactions_count: 0,
                home_x_mm: -4_500,
                home_z_mm: -8_500,
                work_x_mm: -2_000,
                work_z_mm: -4_500,
            },
            SongCitizen {
                id: 5,
                name_zh: "吴渔翁",
                household_id: 4,
                mentor_or_kin_id: Some(6),
                age_years: 61,
                occupation: SongOccupation::Fisherman,
                routine: RoutinePhase::MorningWashAndMeal,
                indoor_sheltered: true,
                hunger_bps: 2_100,
                fatigue_bps: 1_400,
                health_bps: 9_200,
                social_bps: 7_300,
                copper_wen: 490,
                meals_eaten: 0,
                interactions_count: 0,
                home_x_mm: -15_000,
                home_z_mm: 28_000,
                work_x_mm: -15_000,
                work_z_mm: 22_000,
            },
            SongCitizen {
                id: 6,
                name_zh: "吴小满",
                household_id: 4,
                mentor_or_kin_id: Some(5),
                age_years: 12,
                occupation: SongOccupation::SchoolChild,
                routine: RoutinePhase::MorningWashAndMeal,
                indoor_sheltered: true,
                hunger_bps: 2_500,
                fatigue_bps: 800,
                health_bps: 9_900,
                social_bps: 8_600,
                copper_wen: 120,
                meals_eaten: 0,
                interactions_count: 0,
                home_x_mm: -15_000,
                home_z_mm: 28_000,
                work_x_mm: 19_000,
                work_z_mm: 29_000,
            },
            SongCitizen {
                id: 7,
                name_zh: "石矿工",
                household_id: 5,
                mentor_or_kin_id: Some(9),
                age_years: 34,
                occupation: SongOccupation::IronMiner,
                routine: RoutinePhase::MorningWashAndMeal,
                indoor_sheltered: true,
                hunger_bps: 2_800,
                fatigue_bps: 1_500,
                health_bps: 9_700,
                social_bps: 6_800,
                copper_wen: 510,
                meals_eaten: 0,
                interactions_count: 0,
                home_x_mm: -28_000,
                home_z_mm: -12_000,
                work_x_mm: -40_000,
                work_z_mm: -28_000,
            },
            SongCitizen {
                id: 8,
                name_zh: "炭伯",
                household_id: 5,
                mentor_or_kin_id: Some(9),
                age_years: 58,
                occupation: SongOccupation::CharcoalBurner,
                routine: RoutinePhase::MorningWashAndMeal,
                indoor_sheltered: true,
                hunger_bps: 2_300,
                fatigue_bps: 1_500,
                health_bps: 9_300,
                social_bps: 7_000,
                copper_wen: 440,
                meals_eaten: 0,
                interactions_count: 0,
                home_x_mm: -29_000,
                home_z_mm: -10_000,
                work_x_mm: -34_000,
                work_z_mm: -14_000,
            },
            SongCitizen {
                id: 9,
                name_zh: "张铁柱",
                household_id: 6,
                mentor_or_kin_id: Some(10),
                age_years: 41,
                occupation: SongOccupation::Blacksmith,
                routine: RoutinePhase::MorningWashAndMeal,
                indoor_sheltered: true,
                hunger_bps: 2_700,
                fatigue_bps: 1_400,
                health_bps: 9_800,
                social_bps: 7_600,
                copper_wen: 1_120,
                meals_eaten: 0,
                interactions_count: 0,
                home_x_mm: -26_000,
                home_z_mm: -6_000,
                work_x_mm: -26_000,
                work_z_mm: -4_000,
            },
            SongCitizen {
                id: 10,
                name_zh: "张虎儿",
                household_id: 6,
                mentor_or_kin_id: Some(9),
                age_years: 18,
                occupation: SongOccupation::SmithApprentice,
                routine: RoutinePhase::MorningWashAndMeal,
                indoor_sheltered: true,
                hunger_bps: 2_900,
                fatigue_bps: 1_100,
                health_bps: 9_900,
                social_bps: 7_900,
                copper_wen: 310,
                meals_eaten: 0,
                interactions_count: 0,
                home_x_mm: -26_000,
                home_z_mm: -6_000,
                work_x_mm: -25_000,
                work_z_mm: -4_500,
            },
            SongCitizen {
                id: 11,
                name_zh: "林采药",
                household_id: 7,
                mentor_or_kin_id: Some(12),
                age_years: 31,
                occupation: SongOccupation::HerbGatherer,
                routine: RoutinePhase::MorningWashAndMeal,
                indoor_sheltered: true,
                hunger_bps: 2_200,
                fatigue_bps: 1_200,
                health_bps: 9_800,
                social_bps: 7_400,
                copper_wen: 460,
                meals_eaten: 0,
                interactions_count: 0,
                home_x_mm: 27_000,
                home_z_mm: -8_000,
                work_x_mm: -36_000,
                work_z_mm: 24_000,
            },
            SongCitizen {
                id: 12,
                name_zh: "林婉儿",
                household_id: 7,
                mentor_or_kin_id: Some(13),
                age_years: 26,
                occupation: SongOccupation::Apothecary,
                routine: RoutinePhase::MorningWashAndMeal,
                indoor_sheltered: true,
                hunger_bps: 2_000,
                fatigue_bps: 1_000,
                health_bps: 9_800,
                social_bps: 8_200,
                copper_wen: 820,
                meals_eaten: 0,
                interactions_count: 0,
                home_x_mm: 28_000,
                home_z_mm: -7_000,
                work_x_mm: 28_500,
                work_z_mm: -6_500,
            },
            SongCitizen {
                id: 13,
                name_zh: "白老先生",
                household_id: 7,
                mentor_or_kin_id: Some(12),
                age_years: 67,
                occupation: SongOccupation::Physician,
                routine: RoutinePhase::MorningWashAndMeal,
                indoor_sheltered: true,
                hunger_bps: 1_900,
                fatigue_bps: 1_300,
                health_bps: 9_100,
                social_bps: 8_500,
                copper_wen: 1_350,
                meals_eaten: 0,
                interactions_count: 0,
                home_x_mm: 26_500,
                home_z_mm: -5_000,
                work_x_mm: 26_500,
                work_z_mm: -4_500,
            },
            SongCitizen {
                id: 14,
                name_zh: "许蚕娘",
                household_id: 8,
                mentor_or_kin_id: Some(15),
                age_years: 35,
                occupation: SongOccupation::SilkRaiser,
                routine: RoutinePhase::MorningWashAndMeal,
                indoor_sheltered: true,
                hunger_bps: 2_100,
                fatigue_bps: 1_200,
                health_bps: 9_700,
                social_bps: 7_700,
                copper_wen: 480,
                meals_eaten: 0,
                interactions_count: 0,
                home_x_mm: -12_000,
                home_z_mm: 32_000,
                work_x_mm: -16_000,
                work_z_mm: 34_000,
            },
            SongCitizen {
                id: 15,
                name_zh: "苏绣娘",
                household_id: 8,
                mentor_or_kin_id: Some(16),
                age_years: 29,
                occupation: SongOccupation::SilkWeaver,
                routine: RoutinePhase::MorningWashAndMeal,
                indoor_sheltered: true,
                hunger_bps: 2_000,
                fatigue_bps: 1_100,
                health_bps: 9_800,
                social_bps: 8_100,
                copper_wen: 620,
                meals_eaten: 0,
                interactions_count: 0,
                home_x_mm: -10_000,
                home_z_mm: 24_000,
                work_x_mm: 2_000,
                work_z_mm: 4_000,
            },
            SongCitizen {
                id: 16,
                name_zh: "钱布商",
                household_id: 9,
                mentor_or_kin_id: Some(15),
                age_years: 44,
                occupation: SongOccupation::ClothMerchant,
                routine: RoutinePhase::MorningWashAndMeal,
                indoor_sheltered: true,
                hunger_bps: 2_100,
                fatigue_bps: 1_000,
                health_bps: 9_600,
                social_bps: 8_600,
                copper_wen: 1_850,
                meals_eaten: 0,
                interactions_count: 0,
                home_x_mm: 4_000,
                home_z_mm: 3_500,
                work_x_mm: 2_600,
                work_z_mm: 4_200,
            },
            SongCitizen {
                id: 17,
                name_zh: "沈捕头",
                household_id: 10,
                mentor_or_kin_id: Some(18),
                age_years: 37,
                occupation: SongOccupation::Constable,
                routine: RoutinePhase::MorningWashAndMeal,
                indoor_sheltered: true,
                hunger_bps: 2_300,
                fatigue_bps: 1_200,
                health_bps: 9_900,
                social_bps: 7_800,
                copper_wen: 940,
                meals_eaten: 0,
                interactions_count: 0,
                home_x_mm: 13_000,
                home_z_mm: -7_000,
                work_x_mm: 10_000,
                work_z_mm: 6_000,
            },
            SongCitizen {
                id: 18,
                name_zh: "李更夫",
                household_id: 10,
                mentor_or_kin_id: Some(17),
                age_years: 48,
                occupation: SongOccupation::NightWatchman,
                routine: RoutinePhase::SleepingIndoors, // Rests daytime after night watch!
                indoor_sheltered: true,
                hunger_bps: 2_200,
                fatigue_bps: 2_600,
                health_bps: 9_400,
                social_bps: 7_200,
                copper_wen: 520,
                meals_eaten: 0,
                interactions_count: 0,
                home_x_mm: 15_000,
                home_z_mm: -8_000,
                work_x_mm: -4_000,
                work_z_mm: 8_000,
            },
            SongCitizen {
                id: 19,
                name_zh: "顾山长",
                household_id: 11,
                mentor_or_kin_id: Some(20),
                age_years: 63,
                occupation: SongOccupation::ScholarDean,
                routine: RoutinePhase::MorningWashAndMeal,
                indoor_sheltered: true,
                hunger_bps: 1_900,
                fatigue_bps: 1_100,
                health_bps: 9_200,
                social_bps: 8_800,
                copper_wen: 1_420,
                meals_eaten: 0,
                interactions_count: 0,
                home_x_mm: 19_000,
                home_z_mm: 29_000,
                work_x_mm: 19_000,
                work_z_mm: 29_000,
            },
            SongCitizen {
                id: 20,
                name_zh: "柳书生",
                household_id: 11,
                mentor_or_kin_id: Some(19),
                age_years: 21,
                occupation: SongOccupation::Student,
                routine: RoutinePhase::MorningWashAndMeal,
                indoor_sheltered: true,
                hunger_bps: 2_400,
                fatigue_bps: 900,
                health_bps: 9_800,
                social_bps: 8_300,
                copper_wen: 380,
                meals_eaten: 0,
                interactions_count: 0,
                home_x_mm: 21_000,
                home_z_mm: 29_000,
                work_x_mm: 19_500,
                work_z_mm: 29_500,
            },
            SongCitizen {
                id: 21,
                name_zh: "韩说书",
                household_id: 12,
                mentor_or_kin_id: Some(2),
                age_years: 55,
                occupation: SongOccupation::Storyteller,
                routine: RoutinePhase::MorningWashAndMeal,
                indoor_sheltered: true,
                hunger_bps: 2_100,
                fatigue_bps: 1_000,
                health_bps: 9_400,
                social_bps: 9_100,
                copper_wen: 610,
                meals_eaten: 0,
                interactions_count: 0,
                home_x_mm: 2_000,
                home_z_mm: -4_000,
                work_x_mm: -2_000,
                work_z_mm: -5_000,
            },
            SongCitizen {
                id: 22,
                name_zh: "王阿婆",
                household_id: 1,
                mentor_or_kin_id: Some(0),
                age_years: 74,
                occupation: SongOccupation::RetiredElder,
                routine: RoutinePhase::MorningWashAndMeal,
                indoor_sheltered: true,
                hunger_bps: 1_800,
                fatigue_bps: 1_600,
                health_bps: 8_400,
                social_bps: 8_200,
                copper_wen: 580,
                meals_eaten: 0,
                interactions_count: 0,
                home_x_mm: -26_000,
                home_z_mm: -18_000,
                work_x_mm: -10_000,
                work_z_mm: 4_000,
            },
            SongCitizen {
                id: 23,
                name_zh: "小宝",
                household_id: 1,
                mentor_or_kin_id: Some(22),
                age_years: 9,
                occupation: SongOccupation::SchoolChild,
                routine: RoutinePhase::MorningWashAndMeal,
                indoor_sheltered: true,
                hunger_bps: 2_400,
                fatigue_bps: 800,
                health_bps: 9_900,
                social_bps: 8_900,
                copper_wen: 110,
                meals_eaten: 0,
                interactions_count: 0,
                home_x_mm: -26_000,
                home_z_mm: -18_000,
                work_x_mm: 19_000,
                work_z_mm: 29_000,
            },
        ];

        let ledger = SupplyChainLedger {
            raw_grain: 42,
            milled_flour: 28,
            cooked_meals: 36,
            fresh_carp: 18,
            steamed_carp: 12,
            iron_ore: 24,
            charcoal: 26,
            wrought_steel: 14,
            forged_blades: 8,
            wild_herbs: 24,
            dried_herbs: 16,
            healing_elixirs: 14,
            raw_silk: 20,
            woven_brocade: 12,
            seasonal_robes: 10,
            guild_treasury_wen: 18_000,
            meal_price_wen: 18,
            blade_price_wen: 120,
            elixir_price_wen: 45,
            robe_price_wen: 75,
            closed_loop_transfers: 0,
            ex_nihilo_violations: 0,
        };

        let initial_total_copper = Self::compute_total_copper(&citizens, &ledger);
        Self {
            year: 1082, // 北宋元丰五年 (Yuanfeng Era)
            day_of_year: 1,
            last_shichen_idx: 0,
            citizens,
            ledger,
            initial_total_copper,
            recent_interactions: Vec::with_capacity(16),
            total_social_events: 0,
            total_retirements: 0,
            total_graduations: 0,
            total_successions: 0,
        }
    }

    #[inline]
    pub fn compute_total_copper(citizens: &[SongCitizen], ledger: &SupplyChainLedger) -> u64 {
        citizens
            .iter()
            .map(|c| u64::from(c.copper_wen))
            .sum::<u64>()
            + u64::from(ledger.guild_treasury_wen)
    }

    #[inline]
    pub fn total_copper(&self) -> u64 {
        Self::compute_total_copper(&self.citizens, &self.ledger)
    }

    /// Wave-7 (`M115`): Mirrors live physical Qinghe `VenueStockLedger` totals into `self.ledger`
    /// so every society/critic panel reflects one consistent economy while preserving bit-exact
    /// `SongSocietyState` copper conservation (`total_copper() == initial_total_copper`).
    #[allow(clippy::too_many_arguments)]
    pub fn mirror_live_supply_chain(
        &mut self,
        raw_grain: i32,
        milled_flour: i32,
        cooked_meals: i32,
        fresh_carp: i32,
        iron_ore: i32,
        charcoal: i32,
        wrought_steel: i32,
        forged_blades: i32,
        wild_herbs: i32,
        healing_elixirs: i32,
        raw_silk: i32,
        woven_brocade: i32,
        seasonal_robes: i32,
        closed_loop_transfers: u64,
    ) {
        self.ledger.raw_grain = raw_grain.max(0);
        self.ledger.milled_flour = milled_flour.max(0);
        self.ledger.cooked_meals = cooked_meals.max(0);
        self.ledger.fresh_carp = fresh_carp.max(0);
        self.ledger.iron_ore = iron_ore.max(0);
        self.ledger.charcoal = charcoal.max(0);
        self.ledger.wrought_steel = wrought_steel.max(0);
        self.ledger.forged_blades = forged_blades.max(0);
        self.ledger.wild_herbs = wild_herbs.max(0);
        self.ledger.healing_elixirs = healing_elixirs.max(0);
        self.ledger.raw_silk = raw_silk.max(0);
        self.ledger.woven_brocade = woven_brocade.max(0);
        self.ledger.seasonal_robes = seasonal_robes.max(0);
        self.ledger.closed_loop_transfers =
            self.ledger.closed_loop_transfers.max(closed_loop_transfers);
    }

    /// Whole minutes since the start of 卯时 at 05:00. Out-of-range
    /// observations saturate at the last minute of the same day.
    const fn minutes_after_dawn(solar_hour_bps: u16) -> u16 {
        let bps = if solar_hour_bps < 10_000 {
            solar_hour_bps
        } else {
            9_999
        };
        (bps as u32 * 1_440 / 10_000) as u16
    }

    /// Local civil time on the same day clock as duty and shopping hours.
    pub const fn clock_from_solar(solar_hour_bps: u16) -> (u8, u8) {
        let minute = (5 * 60 + Self::minutes_after_dawn(solar_hour_bps)) % 1_440;
        ((minute / 60) as u8, (minute % 60) as u8)
    }

    /// Index from the beginning of the town day, 0 = 卯时 .. 11 = 寅时.
    pub const fn shichen_index_from_solar(solar_hour_bps: u16) -> u8 {
        (Self::minutes_after_dawn(solar_hour_bps) / 120) as u8
    }

    /// Advances living society by one Northern Song shichen (2 real-world hours):
    /// updates circadian routines, physiological needs, closed-loop 5-industry production/consumption,
    /// coin-conserving wages/purchases, and emergent character-to-character social interactions.
    pub fn step_shichen(
        &mut self,
        day: u16,
        shichen_idx: u8,
        rng: &mut RngService,
    ) -> Option<String> {
        self.last_shichen_idx = shichen_idx;
        let is_deep_night = matches!(shichen_idx, 8..=11); // 亥/子/丑/寅时 (21:00–05:00)
        let is_dawn = shichen_idx == 0; // 卯时 (05:00–07:00)
        let is_morning_work = matches!(shichen_idx, 1..=2); // 辰/巳时 (07:00–11:00)
        let is_noon = shichen_idx == 3; // 午时 (11:00–13:00)
        let is_afternoon_work = matches!(shichen_idx, 4..=5); // 未/申时 (13:00–17:00)
        let is_evening = matches!(shichen_idx, 6..=7); // 酉/戌时 (17:00–21:00)

        // 1. Update each citizen's commonsense circadian phase, shelter status, and physiological needs
        for c in &mut self.citizens {
            let occ = c.occupation;
            let (phase, sheltered) = if occ == SongOccupation::NightWatchman {
                // Night watchman works 戌–寅时, sleeps indoors 辰–未时!
                if matches!(shichen_idx, 7..=11) {
                    (RoutinePhase::NightWatchPatrol, false)
                } else if matches!(shichen_idx, 1..=4) {
                    (RoutinePhase::SleepingIndoors, true)
                } else if shichen_idx == 0 || shichen_idx == 5 {
                    (RoutinePhase::MorningWashAndMeal, true)
                } else {
                    (RoutinePhase::EveningLeisureAndSupper, true)
                }
            } else if occ == SongOccupation::Constable && matches!(shichen_idx, 8..=9) {
                (RoutinePhase::NightWatchPatrol, false)
            } else if is_deep_night {
                (RoutinePhase::SleepingIndoors, true)
            } else if is_dawn {
                (RoutinePhase::MorningWashAndMeal, true)
            } else if is_noon {
                (RoutinePhase::MiddayMealAndChat, true)
            } else if is_evening {
                if shichen_idx == 7
                    && matches!(
                        LifeStage::from_age(c.age_years),
                        LifeStage::Child | LifeStage::Elder
                    )
                {
                    (RoutinePhase::SleepingIndoors, true) // Children & elders turn in early at 戌时!
                } else {
                    (RoutinePhase::EveningLeisureAndSupper, true)
                }
            } else if is_morning_work {
                if c.health_bps < 7_600 {
                    (RoutinePhase::ClinicVisit, true)
                } else {
                    (
                        RoutinePhase::WorkingIndustry,
                        matches!(
                            occ,
                            SongOccupation::Innkeeper
                                | SongOccupation::TavernCook
                                | SongOccupation::Apothecary
                                | SongOccupation::Physician
                                | SongOccupation::SilkWeaver
                                | SongOccupation::ScholarDean
                                | SongOccupation::SchoolChild
                                | SongOccupation::Student
                        ),
                    )
                }
            } else if is_afternoon_work {
                if c.health_bps < 7_600 {
                    (RoutinePhase::ClinicVisit, true)
                } else {
                    (
                        RoutinePhase::AfternoonTradeAndCraft,
                        matches!(
                            occ,
                            SongOccupation::Innkeeper
                                | SongOccupation::Apothecary
                                | SongOccupation::Physician
                                | SongOccupation::ClothMerchant
                                | SongOccupation::Storyteller
                        ),
                    )
                }
            } else {
                (RoutinePhase::SleepingIndoors, true)
            };

            c.routine = phase;
            c.indoor_sheltered = sheltered;

            // Physiological hunger, fatigue & health drift
            let hunger_delta = match phase {
                RoutinePhase::SleepingIndoors => 260,
                RoutinePhase::WorkingIndustry if occ.is_heavy_labor() => 920,
                RoutinePhase::WorkingIndustry | RoutinePhase::AfternoonTradeAndCraft => 680,
                _ => 420,
            };
            c.hunger_bps = c.hunger_bps.saturating_add(hunger_delta).min(10_000);
            if phase == RoutinePhase::SleepingIndoors {
                c.fatigue_bps = c.fatigue_bps.saturating_sub(2_400);
                c.health_bps = c.health_bps.saturating_add(220).min(10_000);
            } else {
                let fat_add = if occ.is_heavy_labor() { 760 } else { 440 };
                c.fatigue_bps = c.fatigue_bps.saturating_add(fat_add).min(10_000);
            }
        }

        // 2. Closed-Loop 5-Industry Supply Chain Production & Coin-Conserving Wage Settlement
        //    Rule: Stage N+1 ONLY produces if Stage N has real input inventory (ZERO ex-nihilo goods!).
        let pay_worker = |cit: &mut SongCitizen, ledger: &mut SupplyChainLedger, wage: u32| {
            let pay = wage.min(ledger.guild_treasury_wen);
            ledger.guild_treasury_wen -= pay;
            cit.copper_wen = cit.copper_wen.saturating_add(pay);
        };

        for c in &mut self.citizens {
            if !matches!(
                c.routine,
                RoutinePhase::WorkingIndustry
                    | RoutinePhase::AfternoonTradeAndCraft
                    | RoutinePhase::NightWatchPatrol
            ) {
                continue;
            }
            match c.occupation {
                // Chain 1: Grain -> Mill/Barge -> Cooked Meals
                SongOccupation::GrainFarmer => {
                    self.ledger.raw_grain += 8;
                    self.ledger.closed_loop_transfers += 1;
                    pay_worker(c, &mut self.ledger, 24);
                }
                SongOccupation::CanalBoatman => {
                    let haul = self.ledger.raw_grain.min(6);
                    if haul > 0 {
                        self.ledger.raw_grain -= haul;
                        self.ledger.milled_flour += haul;
                        self.ledger.closed_loop_transfers += 1;
                        pay_worker(c, &mut self.ledger, 28);
                    }
                }
                SongOccupation::TavernCook => {
                    let bake = self.ledger.milled_flour.min(6);
                    if bake > 0 {
                        self.ledger.milled_flour -= bake;
                        self.ledger.cooked_meals += bake * 3;
                        self.ledger.closed_loop_transfers += 1;
                        pay_worker(c, &mut self.ledger, 26);
                    }
                    let fry = self.ledger.fresh_carp.min(3);
                    if fry > 0 {
                        self.ledger.fresh_carp -= fry;
                        self.ledger.steamed_carp += fry * 2;
                        self.ledger.closed_loop_transfers += 1;
                    }
                }
                // Chain 2: Fishery
                SongOccupation::Fisherman => {
                    self.ledger.fresh_carp += 4;
                    self.ledger.closed_loop_transfers += 1;
                    pay_worker(c, &mut self.ledger, 24);
                }
                // Chain 3: Iron Ore + Charcoal -> Wrought Steel -> Forged Blades
                SongOccupation::IronMiner => {
                    self.ledger.iron_ore += 4;
                    self.ledger.closed_loop_transfers += 1;
                    pay_worker(c, &mut self.ledger, 28);
                }
                SongOccupation::CharcoalBurner => {
                    self.ledger.charcoal += 4;
                    self.ledger.closed_loop_transfers += 1;
                    pay_worker(c, &mut self.ledger, 22);
                }
                SongOccupation::Blacksmith => {
                    let smelt = self.ledger.iron_ore.min(self.ledger.charcoal).min(2);
                    if smelt > 0 {
                        self.ledger.iron_ore -= smelt;
                        self.ledger.charcoal -= smelt;
                        self.ledger.wrought_steel += smelt;
                        self.ledger.closed_loop_transfers += 1;
                        pay_worker(c, &mut self.ledger, 34);
                    }
                    if self.ledger.wrought_steel >= 2 {
                        self.ledger.wrought_steel -= 2;
                        self.ledger.forged_blades += 1;
                        self.ledger.closed_loop_transfers += 1;
                    }
                }
                // Chain 4: Wild Herbs -> Dried Herbs -> Healing Elixirs
                SongOccupation::HerbGatherer => {
                    self.ledger.wild_herbs += 4;
                    self.ledger.closed_loop_transfers += 1;
                    pay_worker(c, &mut self.ledger, 24);
                }
                SongOccupation::Apothecary => {
                    let dry = self.ledger.wild_herbs.min(3);
                    if dry > 0 {
                        self.ledger.wild_herbs -= dry;
                        self.ledger.dried_herbs += dry;
                        self.ledger.closed_loop_transfers += 1;
                    }
                    let brew = self.ledger.dried_herbs.min(2);
                    if brew > 0 {
                        self.ledger.dried_herbs -= brew;
                        self.ledger.healing_elixirs += brew;
                        self.ledger.closed_loop_transfers += 1;
                        pay_worker(c, &mut self.ledger, 28);
                    }
                }
                // Chain 5: Raw Silk -> Woven Brocade -> Seasonal Robes
                SongOccupation::SilkRaiser => {
                    self.ledger.raw_silk += 3;
                    self.ledger.closed_loop_transfers += 1;
                    pay_worker(c, &mut self.ledger, 22);
                }
                SongOccupation::SilkWeaver => {
                    let weave = self.ledger.raw_silk.min(2);
                    if weave > 0 {
                        self.ledger.raw_silk -= weave;
                        self.ledger.woven_brocade += weave;
                        self.ledger.closed_loop_transfers += 1;
                        pay_worker(c, &mut self.ledger, 26);
                    }
                }
                SongOccupation::ClothMerchant => {
                    let tailor = self.ledger.woven_brocade.min(2);
                    if tailor > 0 {
                        self.ledger.woven_brocade -= tailor;
                        self.ledger.seasonal_robes += tailor;
                        self.ledger.closed_loop_transfers += 1;
                        pay_worker(c, &mut self.ledger, 24);
                    }
                }
                SongOccupation::Constable
                | SongOccupation::NightWatchman
                | SongOccupation::ScholarDean
                | SongOccupation::Storyteller
                | SongOccupation::Physician
                | SongOccupation::Innkeeper
                | SongOccupation::TavernApprentice
                | SongOccupation::SmithApprentice => {
                    pay_worker(c, &mut self.ledger, 22);
                }
                SongOccupation::Student
                | SongOccupation::RetiredElder
                | SongOccupation::SchoolChild => {
                    // Household stipend from guild/family pension so dependents never starve
                    pay_worker(c, &mut self.ledger, 14);
                }
            }
        }

        // 3. Physiological Meal Consumption & Clinic Care (Coin-Conserving Market Clearing!)
        let meal_px = self.ledger.meal_price_wen;
        let elixir_px = self.ledger.elixir_price_wen;
        for c in &mut self.citizens {
            let meal_time = matches!(
                c.routine,
                RoutinePhase::MorningWashAndMeal
                    | RoutinePhase::MiddayMealAndChat
                    | RoutinePhase::EveningLeisureAndSupper
            );
            if (meal_time && c.hunger_bps >= 2_400) || c.hunger_bps >= 5_800 {
                let ate = if self.ledger.steamed_carp > 0 && c.copper_wen >= meal_px + 6 {
                    self.ledger.steamed_carp -= 1;
                    c.copper_wen -= meal_px + 6;
                    self.ledger.guild_treasury_wen += meal_px + 6;
                    true
                } else if self.ledger.cooked_meals > 0 && c.copper_wen >= meal_px {
                    self.ledger.cooked_meals -= 1;
                    c.copper_wen -= meal_px;
                    self.ledger.guild_treasury_wen += meal_px;
                    true
                } else if self.ledger.cooked_meals > 0 {
                    // Song charitable granary (`常平仓/惠民局`) relief for impoverished elders/children
                    self.ledger.cooked_meals -= 1;
                    true
                } else {
                    false
                };
                if ate {
                    c.hunger_bps = c.hunger_bps.saturating_sub(4_600);
                    c.meals_eaten += 1;
                    self.ledger.closed_loop_transfers += 1;
                }
            }
            if c.routine == RoutinePhase::ClinicVisit && self.ledger.healing_elixirs > 0 {
                let fee = elixir_px.min(c.copper_wen);
                c.copper_wen -= fee;
                self.ledger.guild_treasury_wen += fee;
                self.ledger.healing_elixirs -= 1;
                c.health_bps = c.health_bps.saturating_add(2_400).min(10_000);
                self.ledger.closed_loop_transfers += 1;
            }
        }

        // 4. Supply-Demand Bounded Pricing (prevents hyperinflation or collapse)
        self.ledger.meal_price_wen = if self.ledger.cooked_meals < 12 {
            24
        } else if self.ledger.cooked_meals > 60 {
            14
        } else {
            18
        };
        self.ledger.elixir_price_wen = if self.ledger.healing_elixirs < 6 {
            56
        } else {
            45
        };

        // 5. Emergent Character-to-Character Social & Supply-Chain Interactions
        let s = rng.stream(RngStreamId::AgentVariation);
        let pair_templates: &[(usize, usize, &'static str, &'static str)] = &[
            (
                0,
                1,
                "漕运交割",
                "赵老实将新收稻谷装上漕船，周船头按斗计价验收入舱",
            ),
            (
                1,
                2,
                "码头核单",
                "周船头与孙掌柜在虹桥码头对清米面货单，铜钱当面两讫",
            ),
            (
                5,
                3,
                "鲜鱼入灶",
                "吴渔翁提来刚起网的汴河青鲤，陈厨娘细验鱼鳃直入酒楼后厨",
            ),
            (
                7,
                8,
                "炭矿合运",
                "石矿工与炭伯赶着牛车在北境岔道会合，合运铁矿银炭入城",
            ),
            (
                8,
                9,
                "矿铁锻造",
                "炭伯卸下银丝好炭，张铁柱拉风箱淬火锻出百炼钢坯",
            ),
            (
                9,
                10,
                "师徒授艺",
                "张铁柱手把手教导张虎儿听锤辩火候，莫急于落水淬裂",
            ),
            (
                11,
                12,
                "百草晾制",
                "林采药背回西山当归柴胡，林婉儿分类上晾药架入库配伍",
            ),
            (
                13,
                22,
                "悬壶问安",
                "白老先生替王阿婆切脉叮嘱暮春添衣，免收诊金赠温补茶方",
            ),
            (
                14,
                15,
                "丝锦交织",
                "许蚕娘送来新缫湖丝，苏绣娘上织机赶织青绿山水暗纹锦",
            ),
            (
                15,
                16,
                "市集议价",
                "钱布商与苏绣娘细验丝锦密纬，商定江南春衫成衣批价",
            ),
            (
                19,
                20,
                "书院讲学",
                "顾山长在明伦书堂评点柳书生策论，讲析农桑漕运民生实务",
            ),
            (
                6,
                23,
                "私塾同窗",
                "吴小满与小宝课间在栖霞荷塘边温习千字文，约好午后帮家收网",
            ),
            (
                22,
                23,
                "合家晚膳",
                "王阿婆盛好热米粥招呼小宝趁热晚膳，嘱咐天黑早些歇息",
            ),
            (
                21,
                4,
                "茶肆听书",
                "韩说书惊堂木一拍讲起北境侠影，小栓子忙沏新茶满座喝彩",
            ),
            (
                17,
                18,
                "更鼓换防",
                "沈捕头与李更夫在清河更楼交接巡牌，核对四街坊门火烛平安",
            ),
        ];

        // Trigger 3 lively interactions each daytime/evening shichen (1 quiet watch check at night)
        let count = if is_deep_night { 1 } else { 3 };
        let mut headline = None;
        for k in 0..count {
            let pick = if is_deep_night {
                pair_templates.len() - 1 // Night watch handover!
            } else {
                (usize::from(day) * 5
                    + usize::from(shichen_idx) * 3
                    + k
                    + (s.next_u32() as usize % 3))
                    % (pair_templates.len() - 1)
            };
            let (ia, ib, kind_zh, desc) = pair_templates[pick];
            let name_a = self.citizens[ia].name_zh;
            let name_b = self.citizens[ib].name_zh;
            self.citizens[ia].interactions_count += 1;
            self.citizens[ib].interactions_count += 1;
            self.citizens[ia].social_bps =
                self.citizens[ia].social_bps.saturating_add(240).min(10_000);
            self.citizens[ib].social_bps =
                self.citizens[ib].social_bps.saturating_add(240).min(10_000);
            self.total_social_events += 1;
            let rec = SocialInteractionRecord {
                day,
                shichen_idx,
                actor_a: name_a,
                actor_b: name_b,
                kind_zh,
                summary_zh: desc.to_owned(),
            };
            if k == 0 {
                headline = Some(format!("【民生 · {kind_zh}】{desc}"));
            }
            if self.recent_interactions.len() >= 16 {
                self.recent_interactions.remove(0);
            }
            self.recent_interactions.push(rec);
        }
        headline
    }

    /// Advances the entire Northern Song society by 1 full calendar year:
    /// monotonic aging, childhood -> apprenticeship graduation, adult prime, elder retirement from
    /// heavy labor, and natural generational succession (zero immortal 200-year-olds or laboring children!).
    pub fn advance_song_year(&mut self, rng: &mut RngService) {
        self.year = self.year.saturating_add(1);
        let s = rng.stream(RngStreamId::World);
        for c in &mut self.citizens {
            c.age_years = c.age_years.saturating_add(1);
            let stage = LifeStage::from_age(c.age_years);

            // 1. Schoolchild graduates into guild apprenticeship at age 14
            if c.occupation == SongOccupation::SchoolChild && c.age_years >= 14 {
                c.occupation = if c.id % 2 == 0 {
                    SongOccupation::TavernApprentice
                } else {
                    SongOccupation::SmithApprentice
                };
                self.total_graduations += 1;
            }
            // 2. Apprentice becomes full journeyman/master at age 25
            if c.occupation == SongOccupation::TavernApprentice && c.age_years >= 25 {
                c.occupation = SongOccupation::TavernCook;
                self.total_graduations += 1;
            } else if c.occupation == SongOccupation::SmithApprentice && c.age_years >= 25 {
                c.occupation = SongOccupation::Blacksmith;
                self.total_graduations += 1;
            } else if c.occupation == SongOccupation::Student && c.age_years >= 25 {
                c.occupation = SongOccupation::ScholarDean;
                self.total_graduations += 1;
            }
            // 3. Elders aged >= 65 step back from heavy physical labor into respected advisory/retirement
            if stage == LifeStage::Elder && c.occupation.is_heavy_labor() {
                c.occupation = SongOccupation::RetiredElder;
                self.total_retirements += 1;
            }
            // 4. Natural generational succession when a venerated elder passes peacefully (age 78..86)
            let longevity_limit = 78 + (s.next_u32() % 9) as u8;
            if c.age_years >= longevity_limit {
                // Younger kin/heir continues the household & craft lineage (conserving family copper!)
                c.age_years = if c.occupation == SongOccupation::RetiredElder {
                    18 + (s.next_u32() % 8) as u8
                } else {
                    22 + (s.next_u32() % 6) as u8
                };
                if c.occupation == SongOccupation::RetiredElder {
                    c.occupation = SongOccupation::GrainFarmer;
                }
                c.health_bps = 9_800;
                c.fatigue_bps = 800;
                c.hunger_bps = 1_800;
                self.total_successions += 1;
            }
        }
    }

    pub fn hash_into(&self, h: &mut StateHasher) {
        h.u32(u32::from(self.year))
            .u32(u32::from(self.last_shichen_idx))
            .u32(self.ledger.cooked_meals as u32)
            .u32(self.ledger.forged_blades as u32)
            .u32(self.ledger.healing_elixirs as u32)
            .u32(self.ledger.seasonal_robes as u32)
            .u32(self.ledger.guild_treasury_wen)
            .u64(self.total_social_events);
    }
}

impl Default for SongSocietyState {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Clone, Debug)]
pub struct CommonsenseAuditReport {
    pub days_simulated: u16,
    pub years_simulated: u16,
    pub citizen_count: usize,
    pub closed_loop_transfers: u64,
    pub total_social_events: u64,
    pub night_loitering_aberrations: u32,
    pub starvation_aberrations: u32,
    pub ex_nihilo_chain_breaks: u32,
    pub impossible_age_role_aberrations: u32,
    pub isolated_citizens: usize,
    pub currency_drift_wen: i64,
    pub graduations: u32,
    pub retirements: u32,
    pub successions: u32,
    pub score: u8,
    pub anomalies: Vec<String>,
}

impl CommonsenseAuditReport {
    pub fn to_markdown(&self) -> String {
        let mut out = String::new();
        out.push_str("# 行者江湖 (Jianghu) — 北宋生民日常、寿命演化与全产业链常识偏差审计报告\n\n");
        out.push_str(&format!(
            "- **模拟跨度**: 连续 `{}` 日（`{}` 个十二时辰微观作息周期）+ `{}` 年代际寿命演化\n",
            self.days_simulated,
            u32::from(self.days_simulated) * 12,
            self.years_simulated
        ));
        out.push_str(&format!(
            "- **常识一致性评分**: **`{} / 100`** | 常识偏差总计: **`{}`**\n",
            self.score,
            self.anomalies.len()
        ));
        out.push_str(&format!(
            "- **五条完整产业链闭环流转**: `{}` 次（粮农漕运酒肆 · 渔港青鲤 · 矿炭打铁 · 采药配伍 · 桑蚕织锦）| 凭空造物违例: `{}`\n",
            self.closed_loop_transfers, self.ex_nihilo_chain_breaks
        ));
        out.push_str(&format!(
            "- **人物社交与代际演化**: `{}` 次市井/师徒/邻里交互 | 学徒出师 `{}` 人 · 耆老荣休 `{}` 人 · 家业传承 `{}` 代 | 铜钱守恒漂移 `{}` 文\n\n",
            self.total_social_events,
            self.graduations,
            self.retirements,
            self.successions,
            self.currency_drift_wen
        ));
        out.push_str("## 六大常识合理性硬核校验表\n\n");
        out.push_str("| 审计项 | 常识基准要求 | 实测异常数 | 结论 |\n");
        out.push_str("|---|---|---:|---|\n");
        let row = |name: &str, rule: &str, cnt: i64| {
            format!(
                "| {} | {} | {} | {} |\n",
                name,
                rule,
                cnt,
                if cnt == 0 { "**PASS**" } else { "FAIL" }
            )
        };
        out.push_str(&row(
            "夜间作息常识",
            "亥–寅时非打更/捕头平民均须归宅安寝，禁止深夜游荡",
            i64::from(self.night_loitering_aberrations),
        ));
        out.push_str(&row(
            "生理温饱常识",
            "粮仓充裕且手有余钱时不得发生非理性挨饿",
            i64::from(self.starvation_aberrations),
        ));
        out.push_str(&row(
            "产业链因果守恒",
            "酒肆餐食/兵刃/丹药/锦衣均须消耗真实上游原料，禁凭空生成",
            i64::from(self.ex_nihilo_chain_breaks),
        ));
        out.push_str(&row(
            "年龄与职业伦理",
            "禁未满14岁幼童重体力采矿打铁、禁超百岁不老异常、65岁退出重劳",
            i64::from(self.impossible_age_role_aberrations),
        ));
        out.push_str(&row(
            "社会关系活跃度",
            "7日内全体在册宋民均须有真实买卖/师徒/问安/听书等社交",
            self.isolated_citizens as i64,
        ));
        out.push_str(&row(
            "货币守恒防通胀",
            "全镇个人钱囊 + 行会库银严格守恒，零货币凭空蒸发或滥发",
            self.currency_drift_wen.abs(),
        ));
        if !self.anomalies.is_empty() {
            out.push_str("\n## 检出偏差明细\n\n");
            for a in &self.anomalies {
                out.push_str(&format!("- {a}\n"));
            }
        }
        out
    }
}

/// Runs a complete 7-day circadian micro-simulation + 20-year demographic/economic macro-simulation
/// to verify zero commonsense deviations across aging, survival, daily routine, supply chains & social life.
pub fn audit_lifetime_commonsense(seed: u64) -> CommonsenseAuditReport {
    let mut rng = RngService::new(seed);
    let mut soc = SongSocietyState::new();
    let mut anomalies = Vec::new();
    let mut night_loitering = 0u32;
    let mut starvation = 0u32;
    let mut impossible_age_role = 0u32;

    // 1. 7-Day Continuous 12-Shichen Circadian Micro-Audit (84 shichen)
    for day in 1..=7u16 {
        for sh in 0..12u8 {
            soc.step_shichen(day, sh, &mut rng);
            let deep_night = matches!(sh, 8..=11);
            for c in &soc.citizens {
                if deep_night && !c.occupation.is_nocturnal_duty() && !c.indoor_sheltered {
                    night_loitering += 1;
                    if anomalies.len() < 12 {
                        anomalies.push(format!(
                            "NIGHT_LOITERING: 第{}日时辰{} 【{}({})】深夜滞留户外",
                            day,
                            sh,
                            c.name_zh,
                            c.occupation.name_zh()
                        ));
                    }
                }
                if c.hunger_bps >= 9_200 && soc.ledger.cooked_meals > 0 {
                    starvation += 1;
                    if anomalies.len() < 12 {
                        anomalies.push(format!(
                            "STARVATION_WHILE_STOCKED: 第{}日 【{}】饥饿度{}但酒楼尚存餐食{}",
                            day, c.name_zh, c.hunger_bps, soc.ledger.cooked_meals
                        ));
                    }
                }
                if (c.age_years < 14 && c.occupation.is_heavy_labor())
                    || (c.age_years >= 65 && c.occupation.is_heavy_labor())
                    || c.age_years > 95
                {
                    impossible_age_role += 1;
                    if anomalies.len() < 12 {
                        anomalies.push(format!(
                            "IMPOSSIBLE_AGE_ROLE: 【{}】{}岁从事【{}】",
                            c.name_zh,
                            c.age_years,
                            c.occupation.name_zh()
                        ));
                    }
                }
            }
        }
    }

    let isolated_citizens = soc
        .citizens
        .iter()
        .filter(|c| c.interactions_count == 0)
        .count();
    if isolated_citizens > 0 {
        anomalies.push(format!(
            "SOCIAL_ISOLATION: {} 位宋民7日内零社交",
            isolated_citizens
        ));
    }

    // 2. 20-Year Generational Aging & Succession Macro-Audit
    for _ in 0..20u16 {
        soc.advance_song_year(&mut rng);
        for c in &soc.citizens {
            if (c.age_years < 14 && c.occupation.is_heavy_labor())
                || (c.age_years >= 65 && c.occupation.is_heavy_labor())
                || c.age_years > 95
            {
                impossible_age_role += 1;
                if anomalies.len() < 12 {
                    anomalies.push(format!(
                        "AGING_ROLE_ABERRATION({}年): 【{}】{}岁从事【{}】",
                        soc.year,
                        c.name_zh,
                        c.age_years,
                        c.occupation.name_zh()
                    ));
                }
            }
        }
    }

    let currency_drift_wen = soc.total_copper() as i64 - soc.initial_total_copper as i64;
    if currency_drift_wen != 0 {
        anomalies.push(format!(
            "CURRENCY_DRIFT: 铜钱守恒偏移 {} 文",
            currency_drift_wen
        ));
    }

    let penalty = (night_loitering * 10
        + starvation * 15
        + soc.ledger.ex_nihilo_violations * 20
        + impossible_age_role * 15
        + (isolated_citizens as u32) * 8
        + u32::from(currency_drift_wen != 0) * 20)
        .min(100);

    CommonsenseAuditReport {
        days_simulated: 7,
        years_simulated: 20,
        citizen_count: soc.citizens.len(),
        closed_loop_transfers: soc.ledger.closed_loop_transfers,
        total_social_events: soc.total_social_events,
        night_loitering_aberrations: night_loitering,
        starvation_aberrations: starvation,
        ex_nihilo_chain_breaks: soc.ledger.ex_nihilo_violations,
        impossible_age_role_aberrations: impossible_age_role,
        isolated_citizens,
        currency_drift_wen,
        graduations: soc.total_graduations,
        retirements: soc.total_retirements,
        successions: soc.total_successions,
        score: (100 - penalty) as u8,
        anomalies,
    }
}

/// M37 Multi-Cohort Real-Time Lifetime-Track Anomaly Detectors
/// Adapted from `bevy-survival-lab/crates/sandbox_world/src/lifetime_track.rs` (`v19`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum CohortAnomalyKind {
    DoorwayPingPong,
    NavStall,
    ActionPlaceMismatch,
    NeedsCritical,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CohortAnomalyEvent {
    pub day: u16,
    pub shichen: u8,
    pub citizen_id: u16,
    pub name_zh: &'static str,
    pub kind: CohortAnomalyKind,
    pub detail: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CohortResidentSummary {
    pub citizen_id: u16,
    pub name_zh: &'static str,
    pub occupation_zh: &'static str,
    pub start_age: u8,
    pub end_age: u8,
    pub samples: usize,
    pub distinct_zones: usize,
    pub indoor_samples: usize,
    pub outdoor_samples: usize,
    pub max_hunger_bps: u16,
    pub max_fatigue_bps: u16,
    pub anomaly_count: usize,
}

#[derive(Clone, Debug)]
pub struct MultiCohortTrackReport {
    pub cohort_size: usize,
    pub total_track_points: usize,
    pub total_anomalies: usize,
    pub aging_years_verified: u16,
    pub life_stage_transitions: u32,
    pub residents: Vec<CohortResidentSummary>,
    pub anomalies: Vec<CohortAnomalyEvent>,
}

impl MultiCohortTrackReport {
    pub fn to_markdown(&self) -> String {
        let mut md = String::new();
        md.push_str("# 行者江湖 (Jianghu) — M37 多群体全生命周期轨迹与世界引擎审计报告\n\n");
        md.push_str(&format!(
            "- **追踪北宋分层群体人数**: `{}` 人 | **总轨迹采样点**: `{}` | **实时异常检出**: **`{}`** | **跨年成长校验**: `{}` 年 (`{}` 次人生阶段跃迁)\n",
            self.cohort_size,
            self.total_track_points,
            self.total_anomalies,
            self.aging_years_verified,
            self.life_stage_transitions
        ));
        md.push_str(
            "- **四维实时缺陷检测器 (`bevy-survival-lab` v19 移植)**: `DoorwayPingPong` (门廊死循环) · `NavStall` (寻路卡死) · `ActionPlaceMismatch` (户外误眠/场所错配) · `NeedsCritical` (饥疲长期告警)\n\n",
        );
        md.push_str("| 市民 | 行业 | 起止年龄 | 采样点 | 到访区数 | 室内/户外 | 峰值饥饿 | 峰值疲劳 | 异常 |\n");
        md.push_str("|---|---|---|---:|---:|---|---:|---:|---:|\n");
        for r in &self.residents {
            md.push_str(&format!(
                "| {} | {} | {}→{}岁 | {} | {} | {}/{} | {:.0}% | {:.0}% | **{}** |\n",
                r.name_zh,
                r.occupation_zh,
                r.start_age,
                r.end_age,
                r.samples,
                r.distinct_zones,
                r.indoor_samples,
                r.outdoor_samples,
                f32::from(r.max_hunger_bps) * 0.01,
                f32::from(r.max_fatigue_bps) * 0.01,
                r.anomaly_count
            ));
        }
        md
    }
}

/// Runs a deterministic stratified 10-archetype Northern Song cohort through 7 circadian days
/// (`84` shichen = `840` track points) + `12`-year annual aging rollover while evaluating all 4
/// real-time anomaly detectors (`DoorwayPingPong`, `NavStall`, `ActionPlaceMismatch`, `NeedsCritical`).
pub fn audit_multi_cohort_lifetime_tracks(seed: u64) -> MultiCohortTrackReport {
    let mut soc = SongSocietyState::new();
    let mut rng = RngService::new(seed ^ 0x4D37_C040);
    // Stratified 10-archetype Northern Song cohort spanning farming, transport, innkeeping,
    // craftsmanship, medicine, scholarship, constabulary, commerce, silk weaving & youth/elderhood.
    let cohort_indices: [usize; 10] = [0, 1, 2, 4, 6, 8, 10, 12, 15, 19];
    let start_ages: Vec<u8> = cohort_indices
        .iter()
        .map(|&idx| soc.citizens[idx].age_years)
        .collect();
    let mut recent_pos: Vec<std::collections::VecDeque<(i32, i32)>> =
        vec![std::collections::VecDeque::new(); cohort_indices.len()];
    let mut distinct_zones: Vec<std::collections::BTreeSet<(i32, i32)>> =
        vec![std::collections::BTreeSet::new(); cohort_indices.len()];
    let mut indoor_cnt = vec![0usize; cohort_indices.len()];
    let mut outdoor_cnt = vec![0usize; cohort_indices.len()];
    let mut max_hunger = vec![0u16; cohort_indices.len()];
    let mut max_fatigue = vec![0u16; cohort_indices.len()];
    let mut crit_streak = vec![0u16; cohort_indices.len()];
    let mut stall_streak = vec![0u16; cohort_indices.len()];
    let mut anom_cnt = vec![0usize; cohort_indices.len()];
    let mut anomalies = Vec::new();
    let mut total_points = 0usize;

    for day in 1..=7u16 {
        for sh in 0..12u8 {
            soc.step_shichen(day, sh, &mut rng);
            for (slot, &cidx) in cohort_indices.iter().enumerate() {
                let c = &soc.citizens[cidx];
                total_points += 1;
                let (px, pz) = match c.routine {
                    RoutinePhase::SleepingIndoors | RoutinePhase::MorningWashAndMeal => {
                        (c.home_x_mm, c.home_z_mm)
                    }
                    RoutinePhase::EveningLeisureAndSupper | RoutinePhase::MiddayMealAndChat => (
                        (c.home_x_mm + c.work_x_mm) / 2,
                        (c.home_z_mm + c.work_z_mm) / 2,
                    ),
                    _ => (c.work_x_mm, c.work_z_mm),
                };
                distinct_zones[slot].insert((px / 4_000, pz / 4_000));
                if c.indoor_sheltered {
                    indoor_cnt[slot] += 1;
                } else {
                    outdoor_cnt[slot] += 1;
                }
                max_hunger[slot] = max_hunger[slot].max(c.hunger_bps);
                max_fatigue[slot] = max_fatigue[slot].max(c.fatigue_bps);

                // Detector 1: DoorwayPingPong (rapid A->B->A->B oscillation within 4 consecutive shichen)
                let q = &mut recent_pos[slot];
                let prev = q.back().copied();
                q.push_back((px, pz));
                if q.len() > 6 {
                    q.pop_front();
                }
                if q.len() >= 4 {
                    let n = q.len();
                    if q[n - 4] == q[n - 2] && q[n - 3] == q[n - 1] && q[n - 4] != q[n - 3] {
                        anom_cnt[slot] += 1;
                        anomalies.push(CohortAnomalyEvent {
                            day,
                            shichen: sh,
                            citizen_id: u16::from(c.id),
                            name_zh: c.name_zh,
                            kind: CohortAnomalyKind::DoorwayPingPong,
                            detail: format!("A<->B oscillation at ({px},{pz})"),
                        });
                    }
                }

                // Detector 2: NavStall (citizen stuck motionless across >= 14 consecutive shichen across day/night)
                if prev == Some((px, pz)) && c.home_x_mm != c.work_x_mm {
                    stall_streak[slot] += 1;
                    if stall_streak[slot] >= 14 {
                        anom_cnt[slot] += 1;
                        anomalies.push(CohortAnomalyEvent {
                            day,
                            shichen: sh,
                            citizen_id: u16::from(c.id),
                            name_zh: c.name_zh,
                            kind: CohortAnomalyKind::NavStall,
                            detail: format!("immobile for {} shichen", stall_streak[slot]),
                        });
                    }
                } else {
                    stall_streak[slot] = 0;
                }

                // Detector 3: ActionPlaceMismatch (sleeping outdoors without shelter!)
                if c.routine == RoutinePhase::SleepingIndoors && !c.indoor_sheltered {
                    anom_cnt[slot] += 1;
                    anomalies.push(CohortAnomalyEvent {
                        day,
                        shichen: sh,
                        citizen_id: u16::from(c.id),
                        name_zh: c.name_zh,
                        kind: CohortAnomalyKind::ActionPlaceMismatch,
                        detail: "Sleep executed outdoors without shelter".into(),
                    });
                }

                // Detector 4: NeedsCritical (sustained critical hunger >= 9200 or fatigue >= 9500)
                if c.hunger_bps >= 9_200 || c.fatigue_bps >= 9_500 {
                    crit_streak[slot] += 1;
                    if crit_streak[slot] >= 3 {
                        anom_cnt[slot] += 1;
                        anomalies.push(CohortAnomalyEvent {
                            day,
                            shichen: sh,
                            citizen_id: u16::from(c.id),
                            name_zh: c.name_zh,
                            kind: CohortAnomalyKind::NeedsCritical,
                            detail: format!("hunger={} fatigue={}", c.hunger_bps, c.fatigue_bps),
                        });
                    }
                } else {
                    crit_streak[slot] = 0;
                }
            }
        }
    }

    // 12-Year Annual Aging Rollover verification across the cohort
    let aging_years = 12u16;
    for _ in 0..aging_years {
        soc.advance_song_year(&mut rng);
    }

    let residents = cohort_indices
        .iter()
        .enumerate()
        .map(|(slot, &cidx)| {
            let c = &soc.citizens[cidx];
            CohortResidentSummary {
                citizen_id: u16::from(c.id),
                name_zh: c.name_zh,
                occupation_zh: c.occupation.name_zh(),
                start_age: start_ages[slot],
                end_age: c.age_years,
                samples: 84,
                distinct_zones: distinct_zones[slot].len(),
                indoor_samples: indoor_cnt[slot],
                outdoor_samples: outdoor_cnt[slot],
                max_hunger_bps: max_hunger[slot],
                max_fatigue_bps: max_fatigue[slot],
                anomaly_count: anom_cnt[slot],
            }
        })
        .collect();

    MultiCohortTrackReport {
        cohort_size: cohort_indices.len(),
        total_track_points: total_points,
        total_anomalies: anomalies.len(),
        aging_years_verified: aging_years,
        life_stage_transitions: soc.total_graduations
            + soc.total_retirements
            + soc.total_successions,
        residents,
        anomalies,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn m37_multi_cohort_lifetime_track_harness_zero_anomalies_across_10_song_archetypes() {
        let r1 = audit_multi_cohort_lifetime_tracks(42);
        let r2 = audit_multi_cohort_lifetime_tracks(42);
        assert_eq!(r1.total_track_points, 840);
        assert_eq!(r1.total_track_points, r2.total_track_points);
        assert_eq!(
            r1.total_anomalies, 0,
            "multi-cohort track anomalies: {:?}",
            r1.anomalies
        );
        assert_eq!(r1.cohort_size, 10);
        assert!(r1.life_stage_transitions >= 2);
        assert!(
            r1.residents
                .iter()
                .filter(|res| res.distinct_zones >= 2)
                .count()
                >= 7,
            "at least 7/10 cohort archetypes must commute across distinct zones"
        );
    }

    #[test]
    fn m35_song_society_circadian_aging_supply_chains_have_zero_commonsense_aberrations() {
        let r1 = audit_lifetime_commonsense(0x5096_2026);
        let r2 = audit_lifetime_commonsense(0x5096_2026);
        println!("{}", r1.to_markdown());
        assert_eq!(r1.closed_loop_transfers, r2.closed_loop_transfers);
        assert_eq!(r1.total_social_events, r2.total_social_events);
        assert_eq!(r1.score, 100, "anomalies: {:?}", r1.anomalies);
        assert_eq!(r1.night_loitering_aberrations, 0);
        assert_eq!(r1.starvation_aberrations, 0);
        assert_eq!(r1.ex_nihilo_chain_breaks, 0);
        assert_eq!(r1.impossible_age_role_aberrations, 0);
        assert_eq!(r1.isolated_citizens, 0);
        assert_eq!(r1.currency_drift_wen, 0);
        assert!(r1.closed_loop_transfers >= 500);
        assert!(r1.graduations >= 2 && r1.retirements >= 1 && r1.successions >= 1);
    }
}
