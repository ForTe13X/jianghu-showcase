//! M36 — Stoneshard-Inspired Open-World Travel Survival, Site Discovery & Scouting (`望气寻踪`),
//! Living Northern Song Trade Coaches (`商队镖车`), Roadside Tourists/Villagers/Peddlers/Pilgrims,
//! and Dynamic Highwayman Ambush Encounters (`官道劫镖奇遇`).
//!
//! Pure deterministic integer/basis-point simulation (zero Bevy deps, zero OS floats/RNG).

use crate::supply_chain::SupplyCommodity;
use crate::trade_supply::{RegionalSpecialtySpec, regional_specialty_for};
use jianghu_core::fixed::{atan2_u16, cos_bps, sin_bps};
use jianghu_core::hash::StateHasher;
use jianghu_core::ontology::{SKU_MUGWORT_BATH_HERBS, SKU_SUMMER_SILK_GAUZE};
use jianghu_world::WorldRegionId;

/// Wave-7 (`M115`) / Wave-9 (`M117`): Physical typed regional specialty cargo manifest carried by
/// each `SimTradeCoach`, bound 1:1 to `SupplyCommodity` and `jianghu_core::ontology` SKU IDs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CoachCargoManifest {
    pub commodity: SupplyCommodity,
    pub ontology_finished_id: u8,
    pub origin_region: WorldRegionId,
    pub dest_region: WorldRegionId,
    pub qty: u16,
    pub origin_wp_idx: usize,
    pub dest_wp_idx: usize,
    pub loaded: bool,
    pub deliveries_completed: u32,
}

/// Exact deterministic integer Euclidean distance (`floor(sqrt(dx^2 + dz^2))`) in millimeters,
/// saturating cleanly to `i32::MAX` without floating-point math or overflow.
#[inline]
fn isqrt_dist_mm(dx: i64, dz: i64) -> i32 {
    let ax = dx.unsigned_abs();
    let az = dz.unsigned_abs();
    let dist2 = ax.saturating_mul(ax).saturating_add(az.saturating_mul(az));
    u64::isqrt(dist2).min(i32::MAX as u64) as i32
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CoachState {
    Rolling,
    Resting,
    Ambushed,
    Rescued,
}

#[derive(Clone, Debug)]
pub struct SimTradeCoach {
    pub id: u8,
    pub name_zh: &'static str,
    pub cargo_zh: &'static str,
    pub route_zh: &'static str,
    pub x_mm: i32,
    pub y_mm: i32,
    pub z_mm: i32,
    pub yaw_u16: u16,
    pub wheel_phase_u16: u16,
    pub speed_mm_s: i32,
    pub state: CoachState,
    pub wp_idx: usize,
    pub pause_ticks: u16,
    pub waypoints: Vec<(i32, i32)>,
    /// Wave-7 (`M115`): Real physical village<->town cargo manifest loaded/unloaded at stops.
    pub cargo_manifest: CoachCargoManifest,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RoadRole {
    Farmer,
    SilkWeaver,
    VillageElder,
    TeaShedHost,
    TouristScholar,
    Pilgrim,
    Peddler,
    CaravanEscort,
    Courier,
    Highwayman,
}

impl RoadRole {
    pub const fn is_hostile(self) -> bool {
        matches!(self, Self::Highwayman)
    }

    pub const fn title_zh(self) -> &'static str {
        match self {
            Self::Farmer => "杏花村农夫",
            Self::SilkWeaver => "采桑织妇",
            Self::VillageElder => "杏花村老",
            Self::TeaShedHost => "茶棚东家",
            Self::TouristScholar => "踏青文士",
            Self::Pilgrim => "进香香客",
            Self::Peddler => "走乡货郎",
            Self::CaravanEscort => "威远镖师",
            Self::Courier => "官道驿卒",
            Self::Highwayman => "绿林剪径贼",
        }
    }
}

#[derive(Clone, Debug)]
pub struct SimRoadTraveler {
    pub id: u8,
    pub name_zh: &'static str,
    pub role: RoadRole,
    pub x_mm: i32,
    pub y_mm: i32,
    pub z_mm: i32,
    pub home_x_mm: i32,
    pub home_z_mm: i32,
    pub patrol_x_mm: i32,
    pub patrol_z_mm: i32,
    pub going_to_patrol: bool,
    pub yaw_u16: u16,
    pub anim_phase: u16,
    pub speed_mm_s: i32,
    pub hp: i32,
    pub max_hp: i32,
    pub alive: bool,
    pub hit_flash: u8,
    pub speech_zh: &'static str,
    pub robe_rgb: [f32; 3],
}

#[derive(Clone, Copy, Debug)]
pub struct OpenWorldPoi {
    pub id: u8,
    pub name_zh: &'static str,
    pub category_zh: &'static str,
    pub rumor_hint_zh: &'static str,
    pub x_mm: i32,
    pub z_mm: i32,
    pub discover_radius_mm: i32,
    pub is_hidden_dungeon: bool,
    pub discovered: bool,
    pub rumored: bool,
}

/// Stoneshard-inspired deterministic travel survival & scouting state.
#[derive(Clone, Debug)]
pub struct TravelSurvivalState {
    /// `0..=10_000` (`10_000` = completely full / satiated).
    pub hunger_bps: u16,
    /// `0..=10_000` (`10_000` = fully hydrated).
    pub thirst_bps: u16,
    /// `0..=10_000` (`0` = fresh & rested, `10_000` = exhausted).
    pub fatigue_bps: u16,
    /// `0..=10_000` (`7_500+` = high spirit / clarity).
    pub morale_bps: u16,
    /// `[Head, Torso, Arms, Legs]` body-part integrity in `0..=10_000`.
    pub limb_integrity_bps: [u16; 4],
    pub waterskin_charges: u8,
    pub dry_rations: u8,
    /// Active `望气寻踪` (Stoneshard-style environmental scouting pulse) countdown ticks.
    pub scout_pulse_ticks: u16,
    /// Active tea-shed rest vigor buff ticks (`茶韵清神`).
    pub tea_vigor_ticks: u16,
    pub tea_stops_taken: u16,
    pub rumors_heard: u16,
    pub scouts_performed: u16,
}

impl TravelSurvivalState {
    const STARTING_RATIONS: u8 = 4;

    // The traveller's meters are reserves (full = 10,000). Living residents'
    // similarly named fields are deficits and never come through this path.
    pub(crate) fn replenish(&mut self, food: u16, water: u16) {
        self.hunger_bps = self.hunger_bps.saturating_add(food).min(10_000);
        self.thirst_bps = self.thirst_bps.saturating_add(water).min(10_000);
    }
}

impl Default for TravelSurvivalState {
    fn default() -> Self {
        Self {
            hunger_bps: 8_600,
            thirst_bps: 8_200,
            fatigue_bps: 1_400,
            morale_bps: 8_400,
            limb_integrity_bps: [10_000; 4],
            waterskin_charges: 3,
            dry_rations: Self::STARTING_RATIONS,
            scout_pulse_ticks: 0,
            tea_vigor_ticks: 0,
            tea_stops_taken: 0,
            rumors_heard: 0,
            scouts_performed: 0,
        }
    }
}

#[derive(Clone, Debug)]
pub struct OpenRoadWorldState {
    pub survival: TravelSurvivalState,
    pub pois: Vec<OpenWorldPoi>,
    pub coaches: Vec<SimTradeCoach>,
    pub travelers: Vec<SimRoadTraveler>,
    pub ambush_resolved: bool,
    pub village_well_used: bool,
    pub tea_shed_visited: bool,
    pub active_banner_zh: Option<&'static str>,
    pub active_sub_zh: Option<&'static str>,
    pub banner_ticks: u16,
    /// MOT-05 deterministic counter of predictive roadside shoulder-yield events (`±1.8 m` step-aside).
    pub traveler_yield_events: u32,
    traveler_rest_ticks: [u16; 24],
    traveler_yield_ticks: [u8; 24],
    last_player_pos_mm: Option<(i32, i32)>,
    /// Wave-7 (`M115`): Physical cargo unload events emitted when rolling coaches reach town depots.
    pub pending_coach_deliveries: Vec<(u8, SupplyCommodity, u16)>,
}

impl Default for OpenRoadWorldState {
    fn default() -> Self {
        Self::new()
    }
}

/// One resolved stop supplies the label, price and effect of a visit.
/// The payer belongs to SimWorld and is checked before the visit begins.
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub(crate) enum RoadStop {
    TeaShed,
    VillageWell,
}

impl RoadStop {
    pub(crate) fn at(px: i32, pz: i32) -> Option<Self> {
        let range = |x: i64, z: i64| (i64::from(px) - x).pow(2) + (i64::from(pz) - z).pow(2);
        if range(12_400, 78_600) <= 9_500_i64.pow(2) {
            Some(Self::TeaShed)
        } else if range(-15_800, 62_400) <= 5_500_i64.pow(2) {
            Some(Self::VillageWell)
        } else {
            None
        }
    }

    pub(crate) const fn price(self) -> u32 {
        match self {
            Self::TeaShed => 12,
            Self::VillageWell => 0,
        }
    }
}

impl OpenRoadWorldState {
    pub fn new() -> Self {
        let pois = vec![
            OpenWorldPoi {
                id: 0,
                name_zh: "清河虹桥 · 漕运商市",
                category_zh: "城镇",
                rumor_hint_zh: "京东东路水陆咽喉，南出关厢即接青州官道",
                x_mm: -4_400,
                z_mm: 15_500,
                discover_radius_mm: 12_000,
                is_hidden_dungeon: false,
                discovered: true,
                rumored: true,
            },
            OpenWorldPoi {
                id: 1,
                name_zh: "杏花桑麻村 · 晒谷农庄",
                category_zh: "村落",
                rumor_hint_zh: "清河南郊桑蚕麦农聚落，可于古井灌水囊、问农时",
                x_mm: -15_800,
                z_mm: 62_400,
                discover_radius_mm: 13_500,
                is_hidden_dungeon: false,
                discovered: false,
                rumored: true,
            },
            OpenWorldPoi {
                id: 2,
                name_zh: "十里长亭 · 官道茶棚",
                category_zh: "驿亭",
                rumor_hint_zh: "商旅文士歇脚饮茶之所，多有江湖秘地传闻",
                x_mm: 12_400,
                z_mm: 78_600,
                discover_radius_mm: 11_500,
                is_hidden_dungeon: false,
                discovered: false,
                rumored: true,
            },
            OpenWorldPoi {
                id: 3,
                name_zh: "翠溪石桥 · 生态画廊",
                category_zh: "风物",
                rumor_hint_zh: "林溪桃枫交映，常见梅花鹿与丹顶鹤栖息，路畔多生灵药",
                x_mm: 0,
                z_mm: 95_000,
                discover_radius_mm: 11_000,
                is_hidden_dungeon: false,
                discovered: false,
                rumored: false,
            },
            OpenWorldPoi {
                id: 4,
                name_zh: "翠溪南隘 · 威远镖车遇险",
                category_zh: "奇遇",
                rumor_hint_zh: "绿林剪径贼常伏于溪桥南侧密林劫掠过往商车",
                x_mm: 1_200,
                z_mm: 104_200,
                discover_radius_mm: 10_500,
                is_hidden_dungeon: false,
                discovered: false,
                rumored: false,
            },
            OpenWorldPoi {
                id: 5,
                name_zh: "姑苏桃花坞 · 醉仙楼坊",
                category_zh: "名镇",
                rumor_hint_zh: "江南丝茶胜地，醉仙楼飞檐映水，商贾游人如织",
                x_mm: -12_000,
                z_mm: 146_000,
                discover_radius_mm: 19_000,
                is_hidden_dungeon: false,
                discovered: false,
                rumored: true,
            },
            OpenWorldPoi {
                id: 6,
                name_zh: "黑风外哨 · 绿林木寨",
                category_zh: "秘境",
                rumor_hint_zh: "清河西北山隘匪巢，暗通五折连环迷宫",
                x_mm: -34_000,
                z_mm: -31_000,
                discover_radius_mm: 12_000,
                is_hidden_dungeon: false,
                discovered: false,
                rumored: true,
            },
            OpenWorldPoi {
                id: 7,
                name_zh: "隐秘地宫 · 清河玄甲古墓",
                category_zh: "隐秘地宫",
                rumor_hint_zh: "黑风外哨北崖密林后藏玄石墓门，内镇玄甲将军",
                x_mm: -34_000,
                z_mm: -40_800,
                discover_radius_mm: 8_000,
                is_hidden_dungeon: true,
                discovered: false,
                rumored: false,
            },
            OpenWorldPoi {
                id: 8,
                name_zh: "隐秘地宫 · 姑苏寒渊水墓",
                category_zh: "隐秘地宫",
                rumor_hint_zh: "姑苏西侧桃林古柏深处隐有水下寒渊石门，须望气寻踪方现",
                x_mm: -34_500,
                z_mm: 184_500,
                discover_radius_mm: 9_000,
                is_hidden_dungeon: true,
                discovered: false,
                rumored: false,
            },
            OpenWorldPoi {
                id: 9,
                name_zh: "武当山 · 紫霄仙观",
                category_zh: "门派",
                rumor_hint_zh: "西南悬崖飞瀑之巅，真武道脉清修演武之所",
                x_mm: -108_000,
                z_mm: 56_000,
                discover_radius_mm: 16_000,
                is_hidden_dungeon: false,
                discovered: false,
                rumored: false,
            },
            OpenWorldPoi {
                id: 10,
                name_zh: "听风悬城 · 绝壁雄关",
                category_zh: "雄关",
                rumor_hint_zh: "西北绝壁多层瓮城峰堡，飞桥贯通镇岳王庭",
                x_mm: -124_000,
                z_mm: -104_000,
                discover_radius_mm: 18_000,
                is_hidden_dungeon: false,
                discovered: false,
                rumored: false,
            },
            OpenWorldPoi {
                id: 11,
                name_zh: "祁连月牙泉 · 丝路驼驿",
                category_zh: "大漠",
                rumor_hint_zh: "鸣沙雅丹与沧浪雪峰交界，商旅驼帮补水驿站",
                x_mm: 168_000,
                z_mm: -64_000,
                discover_radius_mm: 18_000,
                is_hidden_dungeon: false,
                discovered: false,
                rumored: false,
            },
        ];

        // 3 Live Moving Northern Song Trading Coaches linking rural village -> town -> post-road -> Suzhou!
        let coaches = vec![
            SimTradeCoach {
                id: 0,
                name_zh: "杏花村粮丝牛车",
                cargo_zh: "新磨麦面 · 湖丝原茧",
                route_zh: "杏花村 ↔ 清河市集",
                x_mm: -2_200,
                y_mm: 0,
                z_mm: 46_000,
                yaw_u16: 49_152, // Heading North toward Qinghe
                wheel_phase_u16: 0,
                speed_mm_s: 2_350,
                state: CoachState::Rolling,
                wp_idx: 1,
                pause_ticks: 0,
                waypoints: vec![
                    (-2_200, 62_800),
                    (-2_200, 44_200),
                    (-1_800, 24_800),
                    (-1_800, 44_200),
                    (-1_800, 62_800),
                    (-11_400, 63_000),
                ],
                cargo_manifest: CoachCargoManifest {
                    commodity: SupplyCommodity::MilledFlour,
                    ontology_finished_id: 19, // sup.wuda_steamed_bun (QingheTown specialty)
                    origin_region: WorldRegionId::QingheTown,
                    dest_region: WorldRegionId::QingheTown,
                    qty: 6,
                    origin_wp_idx: 5, // Apricot Village loading yard (-11_400, 63_000)
                    dest_wp_idx: 2,   // Qinghe South Gate market dropoff (-1_800, 24_800)
                    loaded: true,
                    deliveries_completed: 0,
                },
            },
            SimTradeCoach {
                id: 1,
                name_zh: "青州官道商旅马车",
                cargo_zh: "姑苏暑纱 · 官窑茶砖",
                route_zh: "清河镇 ↔ 十里茶棚 ↔ 姑苏坞",
                x_mm: 1_500,
                y_mm: 0,
                z_mm: 68_000,
                yaw_u16: 16_384, // Heading South along post-road
                wheel_phase_u16: 0,
                speed_mm_s: 2_850,
                state: CoachState::Rolling,
                wp_idx: 1,
                pause_ticks: 0,
                waypoints: vec![
                    (1_500, 46_000),
                    (1_500, 78_600), // Pauses briefly by Ten-Li Tea-Shed
                    (1_500, 122_000),
                    (-15_000, 125_000),
                    (-15_000, 162_000),
                    (-15_000, 125_000),
                    (1_500, 122_000),
                    (1_500, 78_600),
                ],
                cargo_manifest: CoachCargoManifest {
                    commodity: SupplyCommodity::SummerGauze,
                    ontology_finished_id: SKU_SUMMER_SILK_GAUZE, // SuzhouPeachTerrace specialty
                    origin_region: WorldRegionId::SuzhouPeachTerrace,
                    dest_region: WorldRegionId::QingheTown,
                    qty: 5,
                    origin_wp_idx: 4, // Suzhou silk wharf (-15_000, 162_000)
                    dest_wp_idx: 0,   // Qinghe South Post-Road dropoff (1_500, 46_000)
                    loaded: true,
                    deliveries_completed: 0,
                },
            },
            SimTradeCoach {
                id: 2,
                name_zh: "威远镖局银镖车",
                cargo_zh: "江南绸缎 · 艾草药材镖箱",
                route_zh: "清河 ↔ 姑苏急镖（遇袭！）",
                x_mm: 1_200,
                y_mm: 0,
                z_mm: 104_200,
                yaw_u16: 16_384,
                wheel_phase_u16: 0,
                speed_mm_s: 2_600,
                state: CoachState::Ambushed,
                wp_idx: 1,
                pause_ticks: 0,
                waypoints: vec![
                    (1_200, 104_200),
                    (1_200, 122_500),
                    (-15_000, 126_000),
                    (-15_000, 166_000),
                ],
                cargo_manifest: CoachCargoManifest {
                    commodity: SupplyCommodity::MugwortHerbs,
                    ontology_finished_id: SKU_MUGWORT_BATH_HERBS,
                    origin_region: WorldRegionId::QingheTown,
                    dest_region: WorldRegionId::SuzhouPeachTerrace,
                    qty: 6,
                    origin_wp_idx: 0,
                    dest_wp_idx: 3,
                    loaded: true,
                    deliveries_completed: 0,
                },
            },
        ];

        // 18 Living Articulated Northern Song Road Characters: Farmers, Weavers, Tea-Shed Host,
        // Tourists/Scholars, Pilgrims, Peddlers, Caravan Escorts, Couriers & 3 Roadside Highwaymen!
        let travelers = vec![
            // --- 杏花桑麻村 (Rural Farming & Sericulture Village) ---
            SimRoadTraveler {
                id: 0,
                name_zh: "杏花村 · 赵老农",
                role: RoadRole::VillageElder,
                x_mm: -17_400,
                y_mm: 0,
                z_mm: 61_600,
                home_x_mm: -17_400,
                home_z_mm: 61_600,
                patrol_x_mm: -14_200,
                patrol_z_mm: 64_000,
                going_to_patrol: true,
                yaw_u16: 0,
                anim_phase: 0,
                speed_mm_s: 1_150,
                hp: 120,
                max_hp: 120,
                alive: true,
                hit_flash: 0,
                speech_zh: "今年新麦丰收，正装车送往清河长街哩！",
                robe_rgb: [0.46, 0.39, 0.29],
            },
            SimRoadTraveler {
                id: 1,
                name_zh: "杏花村 · 沈蚕娘",
                role: RoadRole::SilkWeaver,
                x_mm: -21_600,
                y_mm: 0,
                z_mm: 65_800,
                home_x_mm: -21_600,
                home_z_mm: 65_800,
                patrol_x_mm: -18_600,
                patrol_z_mm: 67_200,
                going_to_patrol: true,
                yaw_u16: 8_192,
                anim_phase: 4_000,
                speed_mm_s: 1_200,
                hp: 100,
                max_hp: 100,
                alive: true,
                hit_flash: 0,
                speech_zh: "湖丝刚缫好，趁早交与苏绣坊织锦缎。",
                robe_rgb: [0.34, 0.54, 0.48],
            },
            SimRoadTraveler {
                id: 2,
                name_zh: "晒谷后生 · 田二",
                role: RoadRole::Farmer,
                x_mm: -13_200,
                y_mm: 0,
                z_mm: 60_800,
                home_x_mm: -13_200,
                home_z_mm: 60_800,
                patrol_x_mm: -11_400,
                patrol_z_mm: 65_200,
                going_to_patrol: true,
                yaw_u16: 16_384,
                anim_phase: 9_000,
                speed_mm_s: 1_400,
                hp: 110,
                max_hp: 110,
                alive: true,
                hit_flash: 0,
                speech_zh: "井水甘甜，行客可在此灌满水囊再赶路！",
                robe_rgb: [0.54, 0.46, 0.32],
            },
            SimRoadTraveler {
                id: 3,
                name_zh: "走乡货郎 · 周拨浪",
                role: RoadRole::Peddler,
                x_mm: -6_800,
                y_mm: 0,
                z_mm: 63_200,
                home_x_mm: -10_400,
                home_z_mm: 63_200,
                patrol_x_mm: -2_600,
                patrol_z_mm: 52_000,
                going_to_patrol: true,
                yaw_u16: 0,
                anim_phase: 15_000,
                speed_mm_s: 1_550,
                hp: 100,
                max_hp: 100,
                alive: true,
                hit_flash: 0,
                speech_zh: "针头线脑、胭脂蜜饯，清河新到南货嘞！",
                robe_rgb: [0.64, 0.38, 0.22],
            },
            // --- 十里长亭 · 官道茶棚 (Wayside Tea-Shed & Tourists/Pilgrims) ---
            SimRoadTraveler {
                id: 4,
                name_zh: "十里茶棚 · 柳大嫂",
                role: RoadRole::TeaShedHost,
                x_mm: 13_600,
                y_mm: 0,
                z_mm: 77_400,
                home_x_mm: 13_600,
                home_z_mm: 77_400,
                patrol_x_mm: 11_800,
                patrol_z_mm: 79_200,
                going_to_patrol: true,
                yaw_u16: 32_768,
                anim_phase: 2_000,
                speed_mm_s: 1_050,
                hp: 100,
                max_hp: 100,
                alive: true,
                hit_flash: 0,
                speech_zh: "客官请进茶棚歇脚！刚听镖师说姑苏桃林深处现了古墓石门……",
                robe_rgb: [0.68, 0.42, 0.34],
            },
            SimRoadTraveler {
                id: 5,
                name_zh: "踏青文士 · 陆青崖",
                role: RoadRole::TouristScholar,
                x_mm: 9_800,
                y_mm: 0,
                z_mm: 76_400,
                home_x_mm: 9_800,
                home_z_mm: 76_400,
                patrol_x_mm: 8_200,
                patrol_z_mm: 80_200,
                going_to_patrol: true,
                yaw_u16: 24_000,
                anim_phase: 6_500,
                speed_mm_s: 1_100,
                hp: 100,
                max_hp: 100,
                alive: true,
                hit_flash: 0,
                speech_zh: "「官柳垂烟接翠溪，红枫桃影醉行衣」——好一派北宋山水！",
                robe_rgb: [0.24, 0.46, 0.56],
            },
            SimRoadTraveler {
                id: 6,
                name_zh: "游学才女 · 温若兰",
                role: RoadRole::TouristScholar,
                x_mm: 8_800,
                y_mm: 0,
                z_mm: 79_800,
                home_x_mm: 8_800,
                home_z_mm: 79_800,
                patrol_x_mm: 6_800,
                patrol_z_mm: 81_200,
                going_to_patrol: true,
                yaw_u16: 28_000,
                anim_phase: 11_000,
                speed_mm_s: 1_050,
                hp: 100,
                max_hp: 100,
                alive: true,
                hit_flash: 0,
                speech_zh: "翠溪石桥畔常有野生丹顶鹤与梅花鹿，真乃画卷仙境。",
                robe_rgb: [0.76, 0.52, 0.56],
            },
            SimRoadTraveler {
                id: 7,
                name_zh: "进香香客 · 郑善信",
                role: RoadRole::Pilgrim,
                x_mm: -2_600,
                y_mm: 0,
                z_mm: 71_000,
                home_x_mm: -2_600,
                home_z_mm: 56_000,
                patrol_x_mm: -2_600,
                patrol_z_mm: 89_000,
                going_to_patrol: true,
                yaw_u16: 16_384,
                anim_phase: 18_000,
                speed_mm_s: 1_350,
                hp: 100,
                max_hp: 100,
                alive: true,
                hit_flash: 0,
                speech_zh: "赴姑苏古刹还愿，官道修得平坦宽阔！",
                robe_rgb: [0.42, 0.40, 0.36],
            },
            SimRoadTraveler {
                id: 8,
                name_zh: "官道驿卒 · 急脚递",
                role: RoadRole::Courier,
                x_mm: 2_600,
                y_mm: 0,
                z_mm: 84_000,
                home_x_mm: 2_600,
                home_z_mm: 46_000,
                patrol_x_mm: 2_600,
                patrol_z_mm: 118_000,
                going_to_patrol: true,
                yaw_u16: 16_384,
                anim_phase: 22_000,
                speed_mm_s: 2_450,
                hp: 130,
                max_hp: 130,
                alive: true,
                hit_flash: 0,
                speech_zh: "京东东路驿报急递，前方溪桥南有匪徒拦镖！",
                robe_rgb: [0.64, 0.22, 0.18],
            },
            // --- 翠溪石桥生态踏青游客 (Scenic Creek Tourists) ---
            SimRoadTraveler {
                id: 9,
                name_zh: "写生画师 · 范溪山",
                role: RoadRole::TouristScholar,
                x_mm: -6_400,
                y_mm: 0,
                z_mm: 91_200,
                home_x_mm: -6_400,
                home_z_mm: 91_200,
                patrol_x_mm: -8_800,
                patrol_z_mm: 92_000,
                going_to_patrol: true,
                yaw_u16: 14_000,
                anim_phase: 3_500,
                speed_mm_s: 900,
                hp: 100,
                max_hp: 100,
                alive: true,
                hit_flash: 0,
                speech_zh: "正在临摹翠溪石桥与青绿林泉，此景堪入《溪山行旅图》！",
                robe_rgb: [0.30, 0.44, 0.38],
            },
            SimRoadTraveler {
                id: 10,
                name_zh: "采药山客 · 葛悬壶",
                role: RoadRole::Pilgrim,
                x_mm: 7_200,
                y_mm: 0,
                z_mm: 91_600,
                home_x_mm: 7_200,
                home_z_mm: 91_600,
                patrol_x_mm: 9_600,
                patrol_z_mm: 90_000,
                going_to_patrol: true,
                yaw_u16: 22_000,
                anim_phase: 13_000,
                speed_mm_s: 1_100,
                hp: 100,
                max_hp: 100,
                alive: true,
                hit_flash: 0,
                speech_zh: "溪畔阴润处多生紫云灵芝与翠竹笋，行旅煮汤最解乏。",
                robe_rgb: [0.38, 0.48, 0.30],
            },
            // --- 官道劫镖奇遇：镖师 + 3 名绿林剪径贼 (Roadside Ambush Encounter at z ≈ 104 m) ---
            SimRoadTraveler {
                id: 11,
                name_zh: "威远镖头 · 雷震山",
                role: RoadRole::CaravanEscort,
                x_mm: -1_400,
                y_mm: 0,
                z_mm: 103_400,
                home_x_mm: -1_400,
                home_z_mm: 103_400,
                patrol_x_mm: -1_800,
                patrol_z_mm: 105_000,
                going_to_patrol: true,
                yaw_u16: 4_000,
                anim_phase: 0,
                speed_mm_s: 1_200,
                hp: 260,
                max_hp: 260,
                alive: true,
                hit_flash: 0,
                speech_zh: "少侠救命！黑风余孽拦了威远镖车，快助我杀退匪众！",
                robe_rgb: [0.24, 0.34, 0.56],
            },
            SimRoadTraveler {
                id: 12,
                name_zh: "剪径头目 · 过山风",
                role: RoadRole::Highwayman,
                x_mm: -2_200,
                y_mm: 0,
                z_mm: 106_200,
                home_x_mm: -2_200,
                home_z_mm: 106_200,
                patrol_x_mm: -600,
                patrol_z_mm: 104_800,
                going_to_patrol: true,
                yaw_u16: 49_152,
                anim_phase: 1_000,
                speed_mm_s: 2_250,
                hp: 175,
                max_hp: 175,
                alive: true,
                hit_flash: 0,
                speech_zh: "此山是我开，留下江南丝绸与盘缠！",
                robe_rgb: [0.22, 0.16, 0.16],
            },
            SimRoadTraveler {
                id: 13,
                name_zh: "绿林剪径贼 · 甲",
                role: RoadRole::Highwayman,
                x_mm: 2_800,
                y_mm: 0,
                z_mm: 106_400,
                home_x_mm: 2_800,
                home_z_mm: 106_400,
                patrol_x_mm: 1_600,
                patrol_z_mm: 105_200,
                going_to_patrol: true,
                yaw_u16: 44_000,
                anim_phase: 7_000,
                speed_mm_s: 2_100,
                hp: 135,
                max_hp: 135,
                alive: true,
                hit_flash: 0,
                speech_zh: "快把银箱搬走，别让官兵追上！",
                robe_rgb: [0.28, 0.18, 0.16],
            },
            SimRoadTraveler {
                id: 14,
                name_zh: "绿林剪径贼 · 乙",
                role: RoadRole::Highwayman,
                x_mm: 0,
                y_mm: 0,
                z_mm: 108_200,
                home_x_mm: 0,
                home_z_mm: 108_200,
                patrol_x_mm: 400,
                patrol_z_mm: 106_400,
                going_to_patrol: true,
                yaw_u16: 49_152,
                anim_phase: 14_000,
                speed_mm_s: 2_100,
                hp: 135,
                max_hp: 135,
                alive: true,
                hit_flash: 0,
                speech_zh: "哪来的多管闲事侠客？看刀！",
                robe_rgb: [0.25, 0.17, 0.18],
            },
            // --- 姑苏桃花坞入口游人与商旅 (Suzhou Arrival Pedestrians & Tourists) ---
            SimRoadTraveler {
                id: 15,
                name_zh: "姑苏游人 · 沈玉楼",
                role: RoadRole::TouristScholar,
                x_mm: -13_200,
                y_mm: 0,
                z_mm: 136_000,
                home_x_mm: -13_200,
                home_z_mm: 136_000,
                patrol_x_mm: -13_200,
                patrol_z_mm: 152_000,
                going_to_patrol: true,
                yaw_u16: 16_384,
                anim_phase: 5_000,
                speed_mm_s: 1_250,
                hp: 100,
                max_hp: 100,
                alive: true,
                hit_flash: 0,
                speech_zh: "醉仙楼前彩灯高悬，今夜桃花酿必是一绝！",
                robe_rgb: [0.32, 0.52, 0.68],
            },
            SimRoadTraveler {
                id: 16,
                name_zh: "姑苏绣商 · 顾掌柜",
                role: RoadRole::Peddler,
                x_mm: -16_400,
                y_mm: 0,
                z_mm: 148_000,
                home_x_mm: -16_400,
                home_z_mm: 148_000,
                patrol_x_mm: -16_400,
                patrol_z_mm: 132_000,
                going_to_patrol: true,
                yaw_u16: 49_152,
                anim_phase: 19_000,
                speed_mm_s: 1_300,
                hp: 100,
                max_hp: 100,
                alive: true,
                hit_flash: 0,
                speech_zh: "青州官道商车刚到，苏绣锦缎销往开封清河供不应求。",
                robe_rgb: [0.58, 0.28, 0.36],
            },
            SimRoadTraveler {
                id: 17,
                name_zh: "桃林隐僧 · 慧明",
                role: RoadRole::Pilgrim,
                x_mm: -26_400,
                y_mm: 0,
                z_mm: 176_800,
                home_x_mm: -26_400,
                home_z_mm: 176_800,
                patrol_x_mm: -29_200,
                patrol_z_mm: 178_400,
                going_to_patrol: true,
                yaw_u16: 32_768,
                anim_phase: 9_500,
                speed_mm_s: 950,
                hp: 120,
                max_hp: 120,
                alive: true,
                hit_flash: 0,
                speech_zh: "施主留步，前方古柏寒岩间隐有前朝水下地宫石门……",
                robe_rgb: [0.64, 0.48, 0.22],
            },
        ];

        Self {
            survival: TravelSurvivalState::default(),
            pois,
            coaches,
            travelers,
            ambush_resolved: false,
            village_well_used: false,
            tea_shed_visited: false,
            active_banner_zh: None,
            active_sub_zh: None,
            banner_ticks: 0,
            traveler_yield_events: 0,
            traveler_rest_ticks: [0; 24],
            traveler_yield_ticks: [0; 24],
            last_player_pos_mm: None,
            pending_coach_deliveries: Vec::with_capacity(16),
        }
    }

    /// Wave-7 (`M115`): Drains completed village<->town `SimTradeCoach` cargo deliveries.
    pub fn drain_coach_deliveries(&mut self) -> Vec<(u8, SupplyCommodity, u16)> {
        std::mem::take(&mut self.pending_coach_deliveries)
    }

    /// Wave-9 (`M117`, `SKU-4`): Resolves the origin region's canonical `RegionalSpecialtySpec`
    /// for a trade coach.
    pub fn coach_specialty_spec(&self, coach_id: u8) -> Option<&'static RegionalSpecialtySpec> {
        let coach = self.coaches.iter().find(|c| c.id == coach_id)?;
        regional_specialty_for(coach.cargo_manifest.origin_region)
    }

    pub fn discovered_count(&self) -> usize {
        self.pois.iter().filter(|p| p.discovered).count()
    }

    pub fn nearest_hostile_highwayman(
        &self,
        px: i32,
        pz: i32,
        max_dist_mm: i32,
    ) -> Option<(i32, i32, &'static str)> {
        let max_d2 = i64::from(max_dist_mm) * i64::from(max_dist_mm);
        let mut best: Option<(i64, i32, i32, &'static str)> = None;
        for tr in &self.travelers {
            if !tr.alive || !tr.role.is_hostile() {
                continue;
            }
            let dx = i64::from(tr.x_mm - px);
            let dz = i64::from(tr.z_mm - pz);
            let d2 = dx * dx + dz * dz;
            if d2 <= max_d2 && best.is_none_or(|(bd, _, _, _)| d2 < bd) {
                best = Some((d2, tr.x_mm, tr.z_mm, tr.name_zh));
            }
        }
        best.map(|(_, x, z, n)| (x, z, n))
    }

    /// Applies melee/skill AoE damage to roadside highwaymen within `radius_mm`, returning
    /// `(hits, newly_resolved_ambush)`.
    pub fn damage_highwaymen_in_radius(
        &mut self,
        cx_mm: i32,
        cz_mm: i32,
        radius_mm: i32,
        dmg: i32,
    ) -> (usize, bool) {
        let r2 = i64::from(radius_mm) * i64::from(radius_mm);
        let mut hits = 0usize;
        for tr in &mut self.travelers {
            if !tr.alive || !tr.role.is_hostile() {
                continue;
            }
            let dx = i64::from(tr.x_mm - cx_mm);
            let dz = i64::from(tr.z_mm - cz_mm);
            if dx * dx + dz * dz <= r2 {
                tr.hp -= dmg;
                tr.hit_flash = 10;
                hits += 1;
                if tr.hp <= 0 {
                    tr.hp = 0;
                    tr.alive = false;
                }
            }
        }
        let mut resolved_now = false;
        if hits > 0 && !self.ambush_resolved {
            let any_alive = self
                .travelers
                .iter()
                .any(|t| t.alive && t.role.is_hostile());
            if !any_alive {
                self.mark_coach_rescued();
                resolved_now = true;
                self.survival.morale_bps =
                    self.survival.morale_bps.saturating_add(1_600).min(10_000);
                self.survival.rumors_heard += 1;
                self.set_banner(
                    "【驿路奇遇 · 威远镖车解围】",
                    "击退绿林剪径贼！获赠镖银 240 文、干粮 +1，镖头告知姑苏水墓线索",
                );
            }
        }
        (hits, resolved_now)
    }

    /// Project a completed rescue onto the fixed Qinghe coach encounter.
    /// Reading this fact from a save cannot award money or trigger a hit.
    pub(crate) fn mark_coach_rescued(&mut self) {
        self.ambush_resolved = true;
        for enemy in self.travelers.iter_mut().filter(|t| t.role.is_hostile()) {
            enemy.hp = 0;
            enemy.alive = false;
        }
        if let Some(coach) = self.coaches.get_mut(2) {
            coach.state = CoachState::Rescued;
            coach.route_zh = "清河 → 姑苏（已解围续行）";
        }
        if let Some(p) = self.pois.get_mut(8) {
            p.rumored = true;
        }
    }

    pub fn trigger_scout_pulse(&mut self, px: i32, pz: i32) -> (String, usize) {
        self.survival.scout_pulse_ticks = 120;
        self.survival.scouts_performed += 1;
        let mut newly_spotted = 0usize;
        for p in &mut self.pois {
            let dx = i64::from(p.x_mm - px);
            let dz = i64::from(p.z_mm - pz);
            // Tracker sense spots hidden crypts & sites up to 34 m away!
            if dx * dx + dz * dz <= 34_000i64 * 34_000i64 && !p.rumored {
                p.rumored = true;
                newly_spotted += 1;
            }
        }
        let msg = if newly_spotted > 0 {
            self.set_banner(
                "【望气寻踪 · 识破荒野秘迹】",
                "循草木折痕与灵气波动，新标记附近隐秘遗址与古墓线索！",
            );
            format!("【望气寻踪】侦得 {newly_spotted} 处荒野隐秘线索与兽径！")
        } else {
            self.set_banner(
                "【望气寻踪 · 勘察风物】",
                "细察官道车辙、野生药草与林间鹿群足迹，心神澄明",
            );
            "【望气寻踪】官道车辙清晰，林间灵草与野生鹿鹤气息可辨。".to_owned()
        };
        (msg, newly_spotted)
    }

    /// Returns the cost delta for callers maintaining their own purse.
    pub fn try_road_interact(&mut self, px: i32, pz: i32) -> Option<(String, [f32; 3], i32)> {
        let stop = RoadStop::at(px, pz)?;
        let (message, color) = self.visit(stop);
        Some((message, color, -(stop.price() as i32)))
    }

    pub(crate) fn visit(&mut self, stop: RoadStop) -> (String, [f32; 3]) {
        match stop {
            RoadStop::TeaShed => {
                self.tea_shed_visited = true;
                self.survival.replenish(3_200, 10_000);
                self.survival.fatigue_bps = self.survival.fatigue_bps.saturating_sub(4_500);
                self.survival.morale_bps =
                    self.survival.morale_bps.saturating_add(1_800).min(10_000);
                self.survival.waterskin_charges = 4;
                self.survival.tea_vigor_ticks = 900;
                self.survival.tea_stops_taken += 1;
                self.survival.rumors_heard += 1;
                if let Some(p) = self.pois.get_mut(8) {
                    p.rumored = true;
                }
                self.set_banner(
                    "【十里茶棚歇脚 · 驿路传闻】",
                    "热茶炊饼解乏生津（解渴/精力恢复），获闻【姑苏寒渊水墓】秘闻！",
                );
                (
                    format!(
                        "【十里茶棚】饮热茶食炊饼（-{}文）· 精力心神大复，获闻姑苏古柏水下地宫传闻！",
                        stop.price()
                    ),
                    [0.92, 0.86, 0.54],
                )
            }
            RoadStop::VillageWell => {
                self.village_well_used = true;
                self.survival.thirst_bps = 10_000;
                self.survival.waterskin_charges = 4;
                self.survival.morale_bps = self.survival.morale_bps.saturating_add(600).min(10_000);
                self.set_banner(
                    "【杏花村古井 · 汲水充囊】",
                    "清冽井水润喉解渴，随身水囊已灌满（4/4）",
                );
                (
                    "【杏花桑麻村】于古井汲水充囊（4/4），与赵老农寒暄农桑收成。".to_owned(),
                    [0.52, 0.88, 0.94],
                )
            }
        }
    }

    pub fn set_banner(&mut self, title: &'static str, sub: &'static str) {
        self.active_banner_zh = Some(title);
        self.active_sub_zh = Some(sub);
        self.banner_ticks = 190;
    }

    /// Advances all trade coaches, road travelers, Stoneshard survival vitals & POI discovery at 60 Hz.
    /// Returns optional headline log message when a new site is discovered.
    pub fn step(
        &mut self,
        tick: u64,
        px: i32,
        pz: i32,
        moving: bool,
        mounted: bool,
        in_tomb: bool,
    ) -> Option<String> {
        let (pvx, pvz) = if let Some((lx, lz)) = self.last_player_pos_mm {
            (
                (px - lx).clamp(-350, 350) * 60,
                (pz - lz).clamp(-350, 350) * 60,
            )
        } else {
            (0, 0)
        };
        self.step_with_velocity(tick, px, pz, pvx, pvz, moving, mounted, in_tomb)
    }

    #[allow(clippy::too_many_arguments)]
    pub fn step_with_velocity(
        &mut self,
        tick: u64,
        px: i32,
        pz: i32,
        pvx_mm_s: i32,
        pvz_mm_s: i32,
        moving: bool,
        mounted: bool,
        in_tomb: bool,
    ) -> Option<String> {
        self.last_player_pos_mm = Some((px, pz));
        if self.banner_ticks > 0 {
            self.banner_ticks -= 1;
            if self.banner_ticks == 0 {
                self.active_banner_zh = None;
                self.active_sub_zh = None;
            }
        }
        if self.survival.scout_pulse_ticks > 0 {
            self.survival.scout_pulse_ticks -= 1;
        }
        if self.survival.tea_vigor_ticks > 0 {
            self.survival.tea_vigor_ticks -= 1;
        }

        // 1. Stoneshard-inspired survival vitals tick (gentle realistic pace during travel!)
        let vigor_div = if self.survival.tea_vigor_ticks > 0 {
            2
        } else {
            1
        };
        if tick.is_multiple_of(24) {
            let h_drain = if moving { 4 } else { 1 };
            let t_drain = if moving && !mounted {
                6
            } else if moving {
                5
            } else {
                2
            };
            self.survival.hunger_bps = self
                .survival
                .hunger_bps
                .saturating_sub(h_drain / vigor_div)
                .max(1_500);
            self.survival.thirst_bps = self
                .survival
                .thirst_bps
                .saturating_sub(t_drain / vigor_div)
                .max(1_500);
            if moving {
                let f_gain = if mounted { 3 } else { 5 } / vigor_div;
                self.survival.fatigue_bps = (self.survival.fatigue_bps + f_gain).min(8_800);
            } else {
                self.survival.fatigue_bps = self.survival.fatigue_bps.saturating_sub(4);
            }
        }

        // 2. Step all 3 animated Northern Song Trading Coaches along their post-road / village loops
        for coach in &mut self.coaches {
            if coach.state == CoachState::Ambushed || coach.waypoints.len() < 2 {
                continue;
            }
            if coach.pause_ticks > 0 {
                coach.pause_ticks -= 1;
                coach.state = CoachState::Resting;
                continue;
            }
            coach.state = CoachState::Rolling;
            let (tx, tz) = coach.waypoints[coach.wp_idx % coach.waypoints.len()];
            let dx = tx - coach.x_mm;
            let dz = tz - coach.z_mm;
            let dist = isqrt_dist_mm(
                i64::from(tx) - i64::from(coach.x_mm),
                i64::from(tz) - i64::from(coach.z_mm),
            );
            let step_mm = (coach.speed_mm_s / 60).max(16);
            if dist <= step_mm + 120 {
                coach.x_mm = tx;
                coach.z_mm = tz;
                let reached_wp = coach.wp_idx % coach.waypoints.len();
                if reached_wp == coach.cargo_manifest.origin_wp_idx {
                    coach.cargo_manifest.loaded = true;
                } else if reached_wp == coach.cargo_manifest.dest_wp_idx
                    && coach.cargo_manifest.loaded
                {
                    coach.cargo_manifest.loaded = false;
                    coach.cargo_manifest.deliveries_completed =
                        coach.cargo_manifest.deliveries_completed.saturating_add(1);
                    if self.pending_coach_deliveries.len() < 32 {
                        self.pending_coach_deliveries.push((
                            coach.id,
                            coach.cargo_manifest.commodity,
                            coach.cargo_manifest.qty,
                        ));
                    }
                }
                // Brief realistic stop at Ten-Li Tea-Shed or Apricot Village loading yard
                if (coach.id == 1 && tz == 78_600) || (coach.id == 0 && tx == -11_400) {
                    coach.pause_ticks = 90;
                }
                coach.wp_idx = (coach.wp_idx + 1) % coach.waypoints.len();
            } else {
                let target_yaw = atan2_u16(dz, dx);
                coach.yaw_u16 = crate::life_sim::turn_towards_u16(coach.yaw_u16, target_yaw, 720);
                coach.x_mm += (cos_bps(coach.yaw_u16) * step_mm) / 10_000;
                coach.z_mm += (sin_bps(coach.yaw_u16) * step_mm) / 10_000;
                coach.wheel_phase_u16 = coach.wheel_phase_u16.wrapping_add(1_380);
            }
        }

        // Snapshot rolling coaches + player warhorse for predictive `8.0 m` roadside shoulder-yielding (`MOT-05`).
        let mut threats = [(0i32, 0i32, 0i32, 0i32, false); 5];
        let mut threat_len = 0usize;
        if !in_tomb && mounted {
            threats[threat_len] = (px, pz, pvx_mm_s, pvz_mm_s, true);
            threat_len += 1;
        }
        for coach in &self.coaches {
            if coach.state == CoachState::Rolling && threat_len < threats.len() {
                let cvx = (cos_bps(coach.yaw_u16) * coach.speed_mm_s) / 10_000;
                let cvz = (sin_bps(coach.yaw_u16) * coach.speed_mm_s) / 10_000;
                threats[threat_len] = (coach.x_mm, coach.z_mm, cvx, cvz, false);
                threat_len += 1;
            }
        }

        // 3. Step all 18 articulated Northern Song Road Travelers & Roadside Highwaymen
        for (ti, tr) in self.travelers.iter_mut().enumerate() {
            if !tr.alive {
                continue;
            }
            if tr.hit_flash > 0 {
                tr.hit_flash -= 1;
            }
            let slot = ti.min(self.traveler_rest_ticks.len() - 1);
            let prev_x = tr.x_mm;
            let prev_z = tr.z_mm;

            // Predictive `8.0 m` lateral shoulder-yielding (`±1.8 m` step-aside) for peaceful travelers
            let mut yielded_this_tick = false;
            if !tr.role.is_hostile() {
                let mut best_threat: Option<(i32, i32, i32, i32, i32)> = None;
                for &(vx_pos, vz_pos, vvx, vvz, _is_horse) in &threats[..threat_len] {
                    let rx = tr.x_mm - vx_pos;
                    let rz = tr.z_mm - vz_pos;
                    let d = isqrt_dist_mm(i64::from(rx), i64::from(rz));
                    if d > 8_000 {
                        continue;
                    }
                    let v_spd = isqrt_dist_mm(i64::from(vvx), i64::from(vvz));
                    let (fwd_x_bps, fwd_z_bps) = if v_spd >= 450 {
                        ((vvx * 10_000) / v_spd, (vvz * 10_000) / v_spd)
                    } else {
                        (0, 10_000)
                    };
                    let ahead_mm = ((i64::from(rx) * i64::from(fwd_x_bps)
                        + i64::from(rz) * i64::from(fwd_z_bps))
                        / 10_000) as i32;
                    let perp_x_bps = -fwd_z_bps;
                    let perp_z_bps = fwd_x_bps;
                    let lat_mm = ((i64::from(rx) * i64::from(perp_x_bps)
                        + i64::from(rz) * i64::from(perp_z_bps))
                        / 10_000) as i32;
                    if ahead_mm >= -1_400
                        && lat_mm.abs() < 2_050
                        && best_threat.is_none_or(|b| d < b.0)
                    {
                        best_threat = Some((d, perp_x_bps, perp_z_bps, lat_mm, vx_pos));
                    }
                }
                if let Some((_d, perp_x_bps, perp_z_bps, lat_mm, threat_x)) = best_threat {
                    yielded_this_tick = true;
                    if self.traveler_yield_ticks[slot] == 0 {
                        self.traveler_yield_events = self.traveler_yield_events.saturating_add(1);
                    }
                    self.traveler_yield_ticks[slot] = 24;
                    let side = if lat_mm > 60 {
                        1
                    } else if lat_mm < -60 {
                        -1
                    } else if (tr.id & 1) == 0 {
                        1
                    } else {
                        -1
                    };
                    let sx_bps = perp_x_bps * side;
                    let sz_bps = perp_z_bps * side;
                    if lat_mm.abs() < 1_850 {
                        let yield_step = 68;
                        let mut nx = tr.x_mm + (sx_bps * yield_step) / 10_000;
                        let nz = tr.z_mm + (sz_bps * yield_step) / 10_000;
                        // Stay safely within `翠溪石桥` balustrade width when yielding on the stone bridge!
                        if (89_500..=100_700).contains(&nz) {
                            nx = nx.clamp(-3_500, 3_500);
                        }
                        let step_yaw = atan2_u16(nz - tr.z_mm, nx - tr.x_mm);
                        tr.yaw_u16 = crate::life_sim::turn_towards_u16(tr.yaw_u16, step_yaw, 1_060);
                        tr.x_mm = nx;
                        tr.z_mm = nz;
                    } else {
                        let watch_yaw = atan2_u16(0, threat_x - tr.x_mm);
                        tr.yaw_u16 = crate::life_sim::turn_towards_u16(tr.yaw_u16, watch_yaw, 920);
                    }
                }
            }
            if !yielded_this_tick && self.traveler_yield_ticks[slot] > 0 {
                self.traveler_yield_ticks[slot] -= 1;
            }

            if !yielded_this_tick {
                if !tr.role.is_hostile() && self.traveler_rest_ticks[slot] > 0 {
                    self.traveler_rest_ticks[slot] -= 1;
                    continue;
                }
                let (tx, tz) = if tr.role.is_hostile() {
                    // Highwaymen close in on hero when player enters the forest ambush pass (`10 m` aggro)!
                    let d_hero_sq = i64::from(px - tr.x_mm) * i64::from(px - tr.x_mm)
                        + i64::from(pz - tr.z_mm) * i64::from(pz - tr.z_mm);
                    if !in_tomb
                        && d_hero_sq <= 11_000i64 * 11_000i64
                        && d_hero_sq > 1_900i64 * 1_900i64
                    {
                        (px, pz)
                    } else if tr.going_to_patrol {
                        (tr.patrol_x_mm, tr.patrol_z_mm)
                    } else {
                        (tr.home_x_mm, tr.home_z_mm)
                    }
                } else if tr.going_to_patrol {
                    (tr.patrol_x_mm, tr.patrol_z_mm)
                } else {
                    (tr.home_x_mm, tr.home_z_mm)
                };

                let dx = tx - tr.x_mm;
                let dz = tz - tr.z_mm;
                let dist = isqrt_dist_mm(
                    i64::from(tx) - i64::from(tr.x_mm),
                    i64::from(tz) - i64::from(tr.z_mm),
                );
                let step_mm = (tr.speed_mm_s / 60).max(12);
                if dist <= step_mm + 160 {
                    tr.going_to_patrol = !tr.going_to_patrol;
                    if !tr.role.is_hostile() {
                        // Calm rest dwell at Ten-Li Tea Shed (`12.4, 78.6 m`) or Apricot Village Well (`-15.8, 62.4 m`)
                        let near_stop = RoadStop::at(tr.x_mm, tr.z_mm).is_some();
                        self.traveler_rest_ticks[slot] = if near_stop {
                            120 + u16::from(tr.id % 5) * 15
                        } else {
                            36
                        };
                    }
                } else {
                    let want_yaw = atan2_u16(dz, dx);
                    let max_turn = if tr.role.is_hostile() { 1_560 } else { 980 };
                    tr.yaw_u16 = crate::life_sim::turn_towards_u16(tr.yaw_u16, want_yaw, max_turn);
                    let eff_step = if dist < 1_200 && !tr.role.is_hostile() {
                        ((step_mm * dist.max(360)) / 1_200).max(8)
                    } else {
                        step_mm
                    };
                    tr.x_mm += (cos_bps(tr.yaw_u16) * eff_step) / 10_000;
                    tr.z_mm += (sin_bps(tr.yaw_u16) * eff_step) / 10_000;
                }
            }

            let actual_ds = isqrt_dist_mm(
                i64::from(tr.x_mm) - i64::from(prev_x),
                i64::from(tr.z_mm) - i64::from(prev_z),
            );
            if actual_ds > 0 {
                tr.anim_phase = tr
                    .anim_phase
                    .wrapping_add(((actual_ds * 38).min(2_800)) as u16);
            }
        }

        // 4. Stoneshard Proximity Open-World Site Discovery (`【发现新地点】`)
        if !in_tomb {
            let mut discovered_info: Option<(&'static str, &'static str, &'static str)> = None;
            for p in &mut self.pois {
                if p.discovered {
                    continue;
                }
                let r = i64::from(p.discover_radius_mm);
                let dx = i64::from(px - p.x_mm);
                let dz = i64::from(pz - p.z_mm);
                if dx * dx + dz * dz <= r * r {
                    p.discovered = true;
                    p.rumored = true;
                    discovered_info = Some((p.name_zh, p.category_zh, p.rumor_hint_zh));
                    break;
                }
            }
            if let Some((name, cat, hint)) = discovered_info {
                self.survival.morale_bps = self.survival.morale_bps.saturating_add(750).min(10_000);
                self.set_banner(name, hint);
                return Some(format!("【发现新地点 · {cat}】{name} — {hint}"));
            }
        }
        None
    }

    /// T3: Synchronizes deterministic ground/bridge elevations (`y_mm`) for every open-road
    /// trade coach and traveler from `SettlementScene::ground_height_mm` (crossing `翠溪石桥` flush at `290 mm`).
    pub fn sync_ground_elevations(&mut self, scene: &jianghu_world::SettlementScene) {
        for c in &mut self.coaches {
            c.y_mm = scene.ground_height_mm(c.x_mm, c.z_mm);
        }
        for t in &mut self.travelers {
            t.y_mm = scene.ground_height_mm(t.x_mm, t.z_mm);
        }
    }

    pub fn hash_into(&self, h: &mut StateHasher) {
        h.u32(u32::from(self.survival.hunger_bps));
        h.u32(u32::from(self.survival.thirst_bps));
        h.u32(u32::from(self.survival.fatigue_bps));
        h.u32(u32::from(self.survival.morale_bps));
        h.u32(self.discovered_count() as u32);
        for c in &self.coaches {
            h.i32(c.x_mm);
            h.i32(c.z_mm);
            h.u32(c.state as u32);
        }
        for t in &self.travelers {
            h.i32(t.x_mm);
            h.i32(t.z_mm);
            h.i32(t.hp);
        }
        // The receipt survives a load separately from its visual projection.
        // Keep the same digest for roads with no change to these defaults.
        if self.ambush_resolved
            || self.survival.dry_rations != TravelSurvivalState::STARTING_RATIONS
        {
            h.bytes(b"road-rescue-v1")
                .u8(u8::from(self.ambush_resolved))
                .u8(self.survival.dry_rations);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn m36_open_road_stoneshard_survival_coaches_discovery_and_ambush_are_deterministic() {
        let mut a = OpenRoadWorldState::new();
        let mut b = OpenRoadWorldState::new();
        for tick in 1..=240 {
            let _ = a.step(tick, -15_500, 62_200, true, false, false);
            let _ = b.step(tick, -15_500, 62_200, true, false, false);
        }
        assert!(
            a.pois[1].discovered,
            "Approaching 杏花桑麻村 must discover village POI"
        );
        // Visit Ten-Li Tea-Shed & drink hot tea -> restores thirst, morale, learns hidden crypt rumor
        let tea = a.try_road_interact(12_000, 78_500);
        let _ = b.try_road_interact(12_000, 78_500);
        assert!(tea.is_some());
        assert_eq!(a.survival.thirst_bps, 10_000);
        assert!(a.pois[8].rumored, "Tea-shed rumor must mark 姑苏寒渊水墓");

        // Rescue ambushed Caravan Coach 2
        let (hits, resolved) = a.damage_highwaymen_in_radius(0, 106_500, 6_000, 300);
        let _ = b.damage_highwaymen_in_radius(0, 106_500, 6_000, 300);
        assert_eq!(hits, 3);
        assert!(resolved);
        assert_eq!(a.coaches[2].state, CoachState::Rescued);

        // Bit-exact deterministic hash check
        let mut ha = jianghu_core::hash::StateHash::builder();
        let mut hb = jianghu_core::hash::StateHash::builder();
        a.hash_into(&mut ha);
        b.hash_into(&mut hb);
        assert_eq!(ha.finish(), hb.finish());
    }

    #[test]
    fn open_road_isqrt_dist_mm_handles_negative_and_extreme_deltas() {
        assert_eq!(isqrt_dist_mm(0, 0), 0);
        assert_eq!(isqrt_dist_mm(-5_000, -12_000), 13_000);
        assert_eq!(isqrt_dist_mm(i64::MIN, i64::MAX), i32::MAX);
    }

    #[test]
    fn t3_open_road_coaches_and_couriers_ride_flush_at_290mm_across_creek_bridge() {
        let mut rng = jianghu_core::RngService::new(42);
        let scene = jianghu_world::SettlementScene::build_qinghe(&mut rng);
        let mut road = OpenRoadWorldState::new();
        let mut coach1_hit_bridge = false;
        let mut courier_hit_bridge = false;
        for tick in 1..=1_400 {
            let _ = road.step(tick, 0, 0, false, false, false);
            road.sync_ground_elevations(&scene);
            if road.coaches[1].z_mm >= 91_700 && road.coaches[1].z_mm <= 98_500 {
                assert_eq!(
                    road.coaches[1].y_mm,
                    jianghu_world::settlement::CREEK_BRIDGE_DECK_Y_MM
                );
                coach1_hit_bridge = true;
            }
            if road.travelers[8].z_mm >= 91_700 && road.travelers[8].z_mm <= 98_500 {
                assert_eq!(
                    road.travelers[8].y_mm,
                    jianghu_world::settlement::CREEK_BRIDGE_DECK_Y_MM
                );
                courier_hit_bridge = true;
            }
        }
        assert!(
            coach1_hit_bridge,
            "Trade Coach #1 must cross 翠溪石桥 at 290 mm"
        );
        assert!(
            courier_hit_bridge,
            "Courier #8 must cross 翠溪石桥 at 290 mm"
        );
    }

    #[test]
    fn w9_trade_coaches_carry_valid_typed_regional_specialty_skus() {
        use jianghu_core::ontology::{FINISHED_SUPPLY_COUNT, finished_supply_by_id};

        let mut road = OpenRoadWorldState::new();
        assert_eq!(road.coaches.len(), 3);
        for c in &road.coaches {
            let m = c.cargo_manifest;
            assert!(usize::from(m.ontology_finished_id) < FINISHED_SUPPLY_COUNT);
            assert!(finished_supply_by_id(m.ontology_finished_id).is_some());
            assert!(road.coach_specialty_spec(c.id).is_some());
        }
        assert_eq!(
            road.coaches[1].cargo_manifest.commodity,
            SupplyCommodity::SummerGauze
        );
        assert_eq!(
            road.coaches[2].cargo_manifest.commodity,
            SupplyCommodity::MugwortHerbs
        );

        // Drive coaches until real typed cargo delivery fires and verify exact conservation in SupplyChainState!
        let mut sc = crate::supply_chain::SupplyChainState::new();
        let mut delivered_count = 0usize;
        for t in 1..=1_400u64 {
            let _ = road.step_with_velocity(t, 0, 0, 0, 0, false, false, false);
            for (_cid, comm, qty) in road.drain_coach_deliveries() {
                let before = sc.venues.total_commodity(comm);
                sc.ingest_coach_delivery(comm, qty);
                assert_eq!(sc.venues.total_commodity(comm), before + u32::from(qty));
                delivered_count += 1;
            }
        }
        assert!(delivered_count >= 1);
    }
}
