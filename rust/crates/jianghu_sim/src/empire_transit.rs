//! M72 — Deterministic 21-Region Northern Song Imperial Caravan, Grand Canal Grain Barge &
//! Coastal Maritime Fleet Logistics Engine (`大宋万里水陆漕运商旅网`).
//!
//! Models 12 living Imperial Song logistics convoys across all 3 historical transport modes:
//! - **Grand Canal Grain & Salt Barges (`大运河官漕`)**: Yangzhou, Lin'an, Suzhou, Bianjing, Qinghe
//! - **Silk-Road Camels & Tribute Ox-Carts (`陆路丝绸茶马官驿`)**: Dunhuang, Luoyang, Chengdu, Yanyun Pass, Mount Tai
//! - **Maritime Silk-Road Fleet (`南海市舶海运`)**: Guangzhou Fanfang ↔ Quanzhou Citong Port
//!
//! Strict engineering invariants:
//! - 100% deterministic integer/basis-point math (`i32` mm, `u16` yaw/phase, zero floats in state updates).
//! - Coupled to `WeatherRegime` wind/rain speeds & authentic Northern Song 10% (`抽分一成`) customs tariff conservation.
//! - Zero Bevy/SceneTree coupling; drives both 3D dynamic macro-region visuals AND live World Map pips.

use jianghu_core::fixed::atan2_u16;
use jianghu_core::hash::{StateHash, StateHasher};
use jianghu_core::ontology::{
    SKU_DUNHUANG_LAPIS_PIGMENT, SKU_JINGDE_CELADON_CUP, SKU_LAMP_OIL, SKU_LUAN_BRICK_TEA,
    SKU_LUOYANG_PEONY_INCENSE, SKU_MARITIME_FRANKINCENSE, SKU_ZIGONG_WELL_SALT,
};
use jianghu_core::{RngService, RngStreamId};
use jianghu_world::{WorldRegionId, linan};

use crate::supply_chain::SupplyCommodity;
use crate::trade_supply::{MacroCommodity, RegionalSpecialtySpec, regional_specialty_for};
use crate::weather::WeatherRegime;

/// Wave-7 (`M115`) / Wave-9 (`M117`): Physical inter-regional typed SKU cargo manifest carried by
/// each `ImperialConvoy`, linked 1:1 to `SupplyCommodity` and `jianghu_core::ontology` SKU IDs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ConvoyCargoManifest {
    pub macro_commodity: MacroCommodity,
    pub supply_commodity: SupplyCommodity,
    pub ontology_finished_id: u8,
    pub qty: u16,
    pub is_export_outbound: bool,
}

/// Completed convoy docking delivery emitted for `EmpireTradeSupplyState` / `SupplyChainState`.
pub type PendingConvoyDelivery = (
    u8,
    WorldRegionId,
    MacroCommodity,
    SupplyCommodity,
    u16,
    bool,
);

pub const EMPIRE_CONVOY_COUNT: usize = 12;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum TransitMode {
    GrandCanalBarge = 0,
    SilkRoadCaravan = 1,
    OverlandCart = 2,
    MaritimeFleet = 3,
}

impl TransitMode {
    pub const fn label_zh(self) -> &'static str {
        match self {
            Self::GrandCanalBarge => "大运河漕运",
            Self::SilkRoadCaravan => "丝路驼队",
            Self::OverlandCart => "官驿辎重",
            Self::MaritimeFleet => "市舶海运",
        }
    }

    pub const fn is_waterborne(self) -> bool {
        matches!(self, Self::GrandCanalBarge | Self::MaritimeFleet)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum TransitVisualKind {
    GrainBarge = 0,
    CamelCaravan = 1,
    ImperialOxCart = 2,
    ArabDhow = 3,
    SongFuchuan = 4,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum ConvoyStatus {
    EnRoute = 0,
    Docking = 1,
    WeatherHold = 2,
}

#[derive(Clone, Debug)]
pub struct ImperialConvoy {
    pub id: u8,
    pub name_zh: &'static str,
    pub cargo_zh: &'static str,
    pub route_zh: &'static str,
    pub mode: TransitMode,
    pub visual: TransitVisualKind,
    pub origin_region: WorldRegionId,
    pub dest_region: WorldRegionId,
    /// Region where this convoy's 3D showcase/docking lane renders when streamed resident.
    pub anchor_region: WorldRegionId,
    /// Live continent-scale coordinates in mm for the `《千里江山》` Empire World Map.
    pub macro_x_mm: i32,
    pub macro_z_mm: i32,
    /// `0..=10_000` progress along the macro leg (`going_outbound = true`: origin->dest, else dest->origin).
    pub macro_progress_bps: u16,
    pub macro_outbound: bool,
    /// Unobstructed local region approach/canal/post-road lane endpoints `(start, end)` in world mm.
    pub lane_start_mm: (i32, i32),
    pub lane_end_mm: (i32, i32),
    pub lane_y_mm: i32,
    /// Live local 3D world pose in mm (`local_x_mm`, `lane_y_mm`, `local_z_mm`).
    pub local_x_mm: i32,
    pub local_z_mm: i32,
    pub local_yaw_u16: u16,
    pub local_progress_bps: u16,
    pub local_forward: bool,
    pub base_speed_mm_s: i32,
    pub motion_phase_u16: u16,
    pub cargo_value_wen: u32,
    pub status: ConvoyStatus,
    pub deliveries_completed: u32,
    pub pause_ticks: u16,
    /// Wave-7 (`M115`): Physical cargo manifest unloaded upon completing each macro corridor leg.
    pub cargo_manifest: ConvoyCargoManifest,
}

#[derive(Clone, Debug, Default)]
pub struct ConvoyInteractOutcome {
    pub copper_delta: i32,
    pub ambush_repelled: bool,
    pub boarded_dest: Option<WorldRegionId>,
    pub log: Option<(String, [f32; 3])>,
}

#[derive(Clone, Debug)]
pub struct ConvoyAmbushRaider {
    pub id: u8,
    pub name_zh: &'static str,
    pub x_mm: i32,
    pub y_mm: i32,
    pub z_mm: i32,
    pub yaw_u16: u16,
    pub hp: i32,
    pub max_hp: i32,
    pub alive: bool,
    pub hit_flash: u8,
    pub attack_cd: u16,
    pub anim_phase: u16,
}

#[derive(Clone, Debug)]
pub struct ActiveConvoyAmbush {
    pub convoy_id: u8,
    pub region: WorldRegionId,
    pub cargo_name_zh: &'static str,
    pub bounty_wen: u32,
    pub gross_trade_wen: u32,
    pub tariff_wen: u32,
    pub raiders: Vec<ConvoyAmbushRaider>,
}

#[derive(Clone, Debug)]
pub struct EmpireTransitNetwork {
    pub convoys: Vec<ImperialConvoy>,
    pub total_deliveries: u32,
    pub total_gross_trade_wen: u64,
    pub total_tariffs_collected_wen: u64,
    pub active_weather_holds: u8,
    /// M73 Interactive Convoy Escort (`押镖护漕`), Arbitrage Trading & Boarding Passage telemetry.
    pub escorts_completed: u32,
    pub escort_ambushes_repelled: u32,
    pub escort_rewards_wen: u64,
    pub arbitrage_trades_completed: u32,
    pub arbitrage_profit_wen: u64,
    pub convoy_passages_taken: u32,
    /// M74 Live Playable Convoy Escort Ambush Combat (`押镖实战 · 绿林劫镖伏击`).
    pub active_ambush: Option<ActiveConvoyAmbush>,
    pub live_ambushes_cleared: u32,
    /// Wave-7 (`M115`): Queue of real macro-leg cargo unload events ready for trade/supply-chain ingest.
    pub pending_cargo_deliveries: Vec<PendingConvoyDelivery>,
}

impl Default for EmpireTransitNetwork {
    fn default() -> Self {
        Self::new()
    }
}

/// Deterministic continent-scale center `(x_mm, z_mm)` for each of the 21 Song regions.
fn region_macro_anchor_mm(reg: WorldRegionId) -> (i32, i32) {
    match reg {
        WorldRegionId::LinanWestLake => (1_850_000, 2_200_000),
        WorldRegionId::ChengduBrocade => (-3_200_000, 1_650_000),
        WorldRegionId::DunhuangMogao => (-4_800_000, -2_100_000),
        WorldRegionId::LuoyangLongmen => (-1_450_000, -1_600_000),
        WorldRegionId::YangzhouCanal => (2_100_000, 650_000),
        WorldRegionId::YanyunPass => (-650_000, -3_900_000),
        WorldRegionId::GuangzhouFanfang => (1_600_000, 4_600_000),
        WorldRegionId::TaishanAscent => (3_400_000, -1_500_000),
        WorldRegionId::HengshanYuelu => (-400_000, 3_500_000),
        WorldRegionId::JianmenPass => (-3_600_000, -200_000),
        WorldRegionId::BaidiThreeGorges => (-1_850_000, 2_650_000),
        WorldRegionId::JingdezhenKiln => (3_600_000, 2_400_000),
        WorldRegionId::WuchangYellowCrane => (-400_000, 1_750_000),
        WorldRegionId::LushanWhiteDeer => (3_400_000, 4_200_000),
        WorldRegionId::BianheCanalLock => (1_450_000, -1_600_000),
        WorldRegionId::CangzhouSaltGranary => (1_550_000, -3_750_000),
        WorldRegionId::LuzhouTeaPost => (4_100_000, 500_000),
        WorldRegionId::ZigongSaltWell => (-3_400_000, 3_600_000),
        WorldRegionId::BianjingMetro => (112_000, 82_000),
        WorldRegionId::SuzhouPeachTerrace => (-12_000, 146_000),
        WorldRegionId::QuanzhouPort => (96_000, 232_000),
        WorldRegionId::HuashanPrecipice => (-210_000, -220_000),
        WorldRegionId::QilianWilds => (-186_000, -124_000),
        _ => (0, 0),
    }
}

#[allow(clippy::too_many_arguments)]
fn build_convoy(
    id: u8,
    name_zh: &'static str,
    cargo_zh: &'static str,
    route_zh: &'static str,
    mode: TransitMode,
    visual: TransitVisualKind,
    origin_region: WorldRegionId,
    dest_region: WorldRegionId,
    anchor_region: WorldRegionId,
    lane_start_mm: (i32, i32),
    lane_end_mm: (i32, i32),
    lane_y_mm: i32,
    base_speed_mm_s: i32,
    cargo_value_wen: u32,
    init_macro_bps: u16,
    init_local_bps: u16,
) -> ImperialConvoy {
    let (ox, oz) = region_macro_anchor_mm(origin_region);
    let (dx, dz) = region_macro_anchor_mm(dest_region);
    let mp = i64::from(init_macro_bps.min(10_000));
    let macro_x_mm = (i64::from(ox) + ((i64::from(dx) - i64::from(ox)) * mp) / 10_000) as i32;
    let macro_z_mm = (i64::from(oz) + ((i64::from(dz) - i64::from(oz)) * mp) / 10_000) as i32;

    let lp = i64::from(init_local_bps.min(10_000));
    let local_x_mm = (i64::from(lane_start_mm.0)
        + ((i64::from(lane_end_mm.0) - i64::from(lane_start_mm.0)) * lp) / 10_000)
        as i32;
    let local_z_mm = (i64::from(lane_start_mm.1)
        + ((i64::from(lane_end_mm.1) - i64::from(lane_start_mm.1)) * lp) / 10_000)
        as i32;
    let ldx = lane_end_mm.0 - lane_start_mm.0;
    let ldz = lane_end_mm.1 - lane_start_mm.1;
    let local_yaw_u16 = atan2_u16(ldz, ldx);

    let cargo_manifest = match id {
        0 => ConvoyCargoManifest {
            macro_commodity: MacroCommodity::HuaiSaltGrain,
            supply_commodity: SupplyCommodity::RawGrain,
            ontology_finished_id: 19, // sup.wuda_steamed_bun (Grand Canal grain)
            qty: 12,
            is_export_outbound: false,
        },
        1 => ConvoyCargoManifest {
            macro_commodity: MacroCommodity::HuaiSaltGrain,
            supply_commodity: SupplyCommodity::SpicesSalt,
            ontology_finished_id: SKU_ZIGONG_WELL_SALT,
            qty: 10,
            is_export_outbound: false,
        },
        2 => ConvoyCargoManifest {
            macro_commodity: MacroCommodity::SuzhouSongJin,
            supply_commodity: SupplyCommodity::TeaCakes,
            ontology_finished_id: 29, // sup.dragon_cake_tea (Lin'an West Lake tribute tea)
            qty: 8,
            is_export_outbound: false,
        },
        3 => ConvoyCargoManifest {
            macro_commodity: MacroCommodity::ImperialPorcelain,
            supply_commodity: SupplyCommodity::CeladonWare,
            ontology_finished_id: SKU_JINGDE_CELADON_CUP,
            qty: 6,
            is_export_outbound: false,
        },
        4 => ConvoyCargoManifest {
            macro_commodity: MacroCommodity::KhotanJade,
            supply_commodity: SupplyCommodity::StationeryScrolls,
            ontology_finished_id: SKU_DUNHUANG_LAPIS_PIGMENT,
            qty: 6,
            is_export_outbound: false,
        },
        5 => ConvoyCargoManifest {
            macro_commodity: MacroCommodity::SilkRoadSpices,
            supply_commodity: SupplyCommodity::TempleIncense,
            ontology_finished_id: SKU_MARITIME_FRANKINCENSE,
            qty: 6,
            is_export_outbound: false,
        },
        6 => ConvoyCargoManifest {
            macro_commodity: MacroCommodity::FujianTeaCakes,
            supply_commodity: SupplyCommodity::TeaCakes,
            ontology_finished_id: SKU_LUAN_BRICK_TEA,
            qty: 8,
            is_export_outbound: true,
        },
        7 => ConvoyCargoManifest {
            macro_commodity: MacroCommodity::RefinedSteel,
            supply_commodity: SupplyCommodity::IronOre,
            ontology_finished_id: 42, // sup.qingshuang_sword (Yanyun frontier steel)
            qty: 8,
            is_export_outbound: false,
        },
        8 => ConvoyCargoManifest {
            macro_commodity: MacroCommodity::SilkRoadSpices,
            supply_commodity: SupplyCommodity::TempleIncense,
            ontology_finished_id: SKU_LUOYANG_PEONY_INCENSE,
            qty: 10,
            is_export_outbound: false,
        },
        9 => ConvoyCargoManifest {
            macro_commodity: MacroCommodity::WinterIceTimber,
            supply_commodity: SupplyCommodity::LampOil,
            ontology_finished_id: SKU_LAMP_OIL,
            qty: 8,
            is_export_outbound: false,
        },
        10 => ConvoyCargoManifest {
            macro_commodity: MacroCommodity::SilkRoadSpices,
            supply_commodity: SupplyCommodity::SpicesSalt,
            ontology_finished_id: SKU_MARITIME_FRANKINCENSE,
            qty: 8,
            is_export_outbound: false,
        },
        _ => ConvoyCargoManifest {
            macro_commodity: MacroCommodity::ImperialPorcelain,
            supply_commodity: SupplyCommodity::CeladonWare,
            ontology_finished_id: SKU_JINGDE_CELADON_CUP,
            qty: 8,
            is_export_outbound: true,
        },
    };

    ImperialConvoy {
        id,
        name_zh,
        cargo_zh,
        route_zh,
        mode,
        visual,
        origin_region,
        dest_region,
        anchor_region,
        macro_x_mm,
        macro_z_mm,
        macro_progress_bps: init_macro_bps.min(10_000),
        macro_outbound: true,
        lane_start_mm,
        lane_end_mm,
        lane_y_mm,
        local_x_mm,
        local_z_mm,
        local_yaw_u16,
        local_progress_bps: init_local_bps.min(10_000),
        local_forward: true,
        base_speed_mm_s,
        motion_phase_u16: u16::from(id).wrapping_mul(5_400),
        cargo_value_wen,
        status: ConvoyStatus::EnRoute,
        deliveries_completed: 0,
        pause_ticks: 0,
        cargo_manifest,
    }
}

impl EmpireTransitNetwork {
    pub fn new() -> Self {
        let convoys = vec![
            // --- 4 Grand Canal Grain & Tribute Barges (`大运河官漕`) ---
            build_convoy(
                0,
                "扬州官漕甲号",
                "太湖粳米 · 320石",
                "汴京 ⇄ 扬州二十四桥",
                TransitMode::GrandCanalBarge,
                TransitVisualKind::GrainBarge,
                WorldRegionId::BianjingMetro,
                WorldRegionId::YangzhouCanal,
                WorldRegionId::YangzhouCanal,
                (2_097_200, 683_000),
                (2_097_200, 663_500),
                1_150,
                1_850,
                1_200,
                3_200,
                2_800,
            ),
            build_convoy(
                1,
                "两淮盐纲乙号",
                "两淮官盐 · 240引",
                "扬州真州复闸 ⇄ 清河",
                TransitMode::GrandCanalBarge,
                TransitVisualKind::GrainBarge,
                WorldRegionId::YangzhouCanal,
                WorldRegionId::QingheTown,
                WorldRegionId::YangzhouCanal,
                (2_102_800, 616_500),
                (2_102_800, 629_500),
                1_150,
                1_650,
                1_100,
                5_800,
                3_600,
            ),
            build_convoy(
                2,
                "临安贡丝画舫船",
                "湖州生丝龙井 · 180匹",
                "扬州 ⇄ 临安西湖",
                TransitMode::GrandCanalBarge,
                TransitVisualKind::GrainBarge,
                WorldRegionId::YangzhouCanal,
                WorldRegionId::LinanWestLake,
                WorldRegionId::LinanWestLake,
                (linan::FREIGHT_WEST, linan::FREIGHT_NORTH),
                (linan::FREIGHT_WEST, linan::FREIGHT_SOUTH),
                linan::WATER_Y,
                1_950,
                1_450,
                4_600,
                3_200,
            ),
            build_convoy(
                3,
                "越窑青瓷官船",
                "秘色青瓷 · 200匣",
                "临安西湖 ⇄ 姑苏桃花坞",
                TransitMode::GrandCanalBarge,
                TransitVisualKind::GrainBarge,
                WorldRegionId::LinanWestLake,
                WorldRegionId::SuzhouPeachTerrace,
                WorldRegionId::LinanWestLake,
                (linan::FREIGHT_EAST, linan::FREIGHT_SOUTH),
                (linan::FREIGHT_EAST, linan::FREIGHT_NORTH),
                linan::WATER_Y,
                1_750,
                1_300,
                7_100,
                4_200,
            ),
            // --- 3 Silk-Road & Tea-Horse Bactrian Camel Caravans (`丝路驼队`) ---
            build_convoy(
                4,
                "河西丝路·敦煌驼队甲",
                "蜀锦漆器 ⇄ 和田玉",
                "洛阳龙门 ⇄ 敦煌莫高窟",
                TransitMode::SilkRoadCaravan,
                TransitVisualKind::CamelCaravan,
                WorldRegionId::LuoyangLongmen,
                WorldRegionId::DunhuangMogao,
                WorldRegionId::DunhuangMogao,
                (-4_820_000, -2_086_000),
                (-4_790_000, -2_086_000),
                6_400,
                1_520,
                1_800,
                2_400,
                3_400,
            ),
            build_convoy(
                5,
                "西域驼帮·月牙泉商队",
                "波斯乳香琉璃 · 120驼",
                "敦煌莫高窟 ⇄ 祁连雪山",
                TransitMode::SilkRoadCaravan,
                TransitVisualKind::CamelCaravan,
                WorldRegionId::DunhuangMogao,
                WorldRegionId::QilianWilds,
                WorldRegionId::DunhuangMogao,
                (-4_792_000, -2_080_500),
                (-4_818_000, -2_080_500),
                6_400,
                1_420,
                1_650,
                6_300,
                4_800,
            ),
            build_convoy(
                6,
                "巴蜀茶马·锦官驼队",
                "蜀锦雅安砖茶 · 160驮",
                "成都锦官城 ⇄ 华山驿道",
                TransitMode::SilkRoadCaravan,
                TransitVisualKind::CamelCaravan,
                WorldRegionId::ChengduBrocade,
                WorldRegionId::HuashanPrecipice,
                WorldRegionId::ChengduBrocade,
                (-3_218_000, 1_664_500),
                (-3_182_000, 1_664_500),
                3_200,
                1_480,
                1_500,
                4_100,
                3_800,
            ),
            // --- 3 Northern Song Covered Tribute Ox-Carts (`官驿辎重`) ---
            build_convoy(
                7,
                "燕云军饷·居庸官驿车",
                "边关军粮铁甲 · 80车",
                "清河镇 ⇄ 燕云居庸雄关",
                TransitMode::OverlandCart,
                TransitVisualKind::ImperialOxCart,
                WorldRegionId::QingheTown,
                WorldRegionId::YanyunPass,
                WorldRegionId::YanyunPass,
                (-650_000, -3_878_000),
                (-650_000, -3_906_000),
                9_800,
                1_450,
                1_350,
                5_100,
                3_200,
            ),
            build_convoy(
                8,
                "西京官驿·洛阳花纲车",
                "洛阳牡丹典籍 · 40箱",
                "汴京 ⇄ 洛阳龙门伊水",
                TransitMode::OverlandCart,
                TransitVisualKind::ImperialOxCart,
                WorldRegionId::BianjingMetro,
                WorldRegionId::LuoyangLongmen,
                WorldRegionId::LuoyangLongmen,
                (-1_466_000, -1_577_500),
                (-1_434_000, -1_577_500),
                2_800,
                1_500,
                1_150,
                1_900,
                4_000,
            ),
            build_convoy(
                9,
                "东岳封禅·泰山香火车",
                "御赐封禅祭器沉香 · 60匣",
                "清河镇 ⇄ 东岳泰山十八盘",
                TransitMode::OverlandCart,
                TransitVisualKind::ImperialOxCart,
                WorldRegionId::QingheTown,
                WorldRegionId::TaishanAscent,
                WorldRegionId::TaishanAscent,
                (3_382_000, -1_477_500),
                (3_418_000, -1_477_500),
                18_500,
                1_380,
                1_400,
                6_900,
                3_500,
            ),
            // --- 2 Maritime Silk-Road Ocean Vessels (`南海市舶海运`) ---
            build_convoy(
                10,
                "南海市舶·大食蕃舶号",
                "乳香胡椒象牙 ⇄ 龙泉青瓷",
                "广州番坊 ⇄ 泉州刺桐港",
                TransitMode::MaritimeFleet,
                TransitVisualKind::ArabDhow,
                WorldRegionId::GuangzhouFanfang,
                WorldRegionId::QuanzhouPort,
                WorldRegionId::GuangzhouFanfang,
                (1_568_000, 4_627_500),
                (1_632_000, 4_627_500),
                720,
                2_150,
                2_200,
                3_700,
                3_000,
            ),
            build_convoy(
                11,
                "刺桐海丝·大宋福船号",
                "建窑茶盏铁锅 · 500担",
                "泉州刺桐港 ⇄ 广州番坊",
                TransitMode::MaritimeFleet,
                TransitVisualKind::SongFuchuan,
                WorldRegionId::QuanzhouPort,
                WorldRegionId::GuangzhouFanfang,
                WorldRegionId::GuangzhouFanfang,
                (1_628_000, 4_634_500),
                (1_572_000, 4_634_500),
                720,
                2_050,
                2_000,
                8_200,
                4_100,
            ),
        ];

        Self {
            convoys,
            total_deliveries: 0,
            total_gross_trade_wen: 0,
            total_tariffs_collected_wen: 0,
            active_weather_holds: 0,
            escorts_completed: 0,
            escort_ambushes_repelled: 0,
            escort_rewards_wen: 0,
            arbitrage_trades_completed: 0,
            arbitrage_profit_wen: 0,
            convoy_passages_taken: 0,
            active_ambush: None,
            live_ambushes_cleared: 0,
            pending_cargo_deliveries: Vec::with_capacity(16),
        }
    }

    /// Advances all 12 imperial convoys deterministically by 1 simulation tick (60 Hz).
    /// Coupled to `WeatherRegime` (monsoon tailwinds boost ships, squalls briefly hold harbor departures,
    /// rain slightly slows overland carts) with exact 10% Song customs tariff conservation (`抽分一成`).
    pub fn step_tick(&mut self, weather: WeatherRegime) {
        let mut holds = 0u8;
        let wind_bps = weather.maritime_tailwind_bps() as i32;
        let land_mul_bps = match weather {
            WeatherRegime::ClearSunlit | WeatherRegime::GoldenAfterglow => 10_000,
            WeatherRegime::MountainMist => 9_400,
            WeatherRegime::JiangnanRain | WeatherRegime::AlpineSnow => 8_600,
            WeatherRegime::MonsoonSquall => 7_800,
        };

        for c in &mut self.convoys {
            if c.pause_ticks > 0 {
                c.pause_ticks -= 1;
                c.status = ConvoyStatus::Docking;
                c.motion_phase_u16 = c.motion_phase_u16.wrapping_add(360);
                continue;
            }
            if c.mode == TransitMode::MaritimeFleet
                && weather == WeatherRegime::MonsoonSquall
                && c.local_progress_bps < 400
            {
                c.status = ConvoyStatus::WeatherHold;
                holds = holds.saturating_add(1);
                c.motion_phase_u16 = c.motion_phase_u16.wrapping_add(520);
                continue;
            }
            c.status = ConvoyStatus::EnRoute;

            let speed_mul = if c.mode.is_waterborne() {
                wind_bps.clamp(8_000, 13_500)
            } else {
                land_mul_bps
            };
            let eff_speed_mm_s =
                ((i64::from(c.base_speed_mm_s) * i64::from(speed_mul)) / 10_000) as i32;
            c.motion_phase_u16 = c
                .motion_phase_u16
                .wrapping_add(((eff_speed_mm_s.max(400) as u32) / 3) as u16);

            // 1. Advance macro-continent transit (`0..=10_000`, completing a delivery every ~18s at 60 Hz)
            let macro_step = (((eff_speed_mm_s.max(500) as u32) * 10) / 2_000).max(4) as u16;
            let next_macro = u32::from(c.macro_progress_bps) + u32::from(macro_step);
            if next_macro >= 10_000 {
                let arrived_region = if c.macro_outbound {
                    c.dest_region
                } else {
                    c.origin_region
                };
                let is_export = c.cargo_manifest.is_export_outbound && c.macro_outbound;
                if self.pending_cargo_deliveries.len() < 64 {
                    self.pending_cargo_deliveries.push((
                        c.id,
                        arrived_region,
                        c.cargo_manifest.macro_commodity,
                        c.cargo_manifest.supply_commodity,
                        c.cargo_manifest.qty,
                        is_export,
                    ));
                }
                c.macro_progress_bps = 0;
                c.macro_outbound = !c.macro_outbound;
                c.deliveries_completed = c.deliveries_completed.saturating_add(1);
                self.total_deliveries = self.total_deliveries.saturating_add(1);
                let gross = u64::from(c.cargo_value_wen);
                let tariff = gross / 10; // Exact Northern Song `抽分一成` (10% customs/canal tariff)
                self.total_gross_trade_wen = self.total_gross_trade_wen.saturating_add(gross);
                self.total_tariffs_collected_wen =
                    self.total_tariffs_collected_wen.saturating_add(tariff);
                c.pause_ticks = 30;
            } else {
                c.macro_progress_bps = next_macro as u16;
            }

            let (ox, oz) = region_macro_anchor_mm(c.origin_region);
            let (dx, dz) = region_macro_anchor_mm(c.dest_region);
            let (ax, az, bx, bz) = if c.macro_outbound {
                (ox, oz, dx, dz)
            } else {
                (dx, dz, ox, oz)
            };
            let mp = i64::from(c.macro_progress_bps);
            c.macro_x_mm = (i64::from(ax) + ((i64::from(bx) - i64::from(ax)) * mp) / 10_000) as i32;
            c.macro_z_mm = (i64::from(az) + ((i64::from(bz) - i64::from(az)) * mp) / 10_000) as i32;

            // 2. Advance unobstructed local 3D canal / post-road / harbor showcase lane
            let ldx = i64::from(c.lane_end_mm.0 - c.lane_start_mm.0);
            let ldz = i64::from(c.lane_end_mm.1 - c.lane_start_mm.1);
            // Keep the local hull still until the heading has reversed.
            // Local manoeuvres must not slow interregional tariff accounting.
            if c.anchor_region == WorldRegionId::LinanWestLake && c.local_progress_bps == 0 {
                let sign = if c.local_forward { 1 } else { -1 };
                let yaw = atan2_u16(ldz as i32 * sign, ldx as i32 * sign);
                if c.local_yaw_u16 != yaw {
                    c.local_yaw_u16 = crate::life_sim::turn_towards_u16(c.local_yaw_u16, yaw, 160);
                    continue;
                }
            }
            let lane_len_mm = isqrt_u64((ldx * ldx + ldz * ldz) as u64).max(1_000) as i64;
            let step_mm = i64::from(eff_speed_mm_s) / 60;
            let local_step_bps = ((step_mm * 10_000) / lane_len_mm).max(2) as u16;
            let next_local = u32::from(c.local_progress_bps) + u32::from(local_step_bps);
            if next_local >= 10_000 {
                c.local_progress_bps = 0;
                c.local_forward = !c.local_forward;
                c.pause_ticks = 24;
            } else {
                c.local_progress_bps = next_local as u16;
            }

            let (sx, sz, ex, ez) = if c.local_forward {
                (
                    c.lane_start_mm.0,
                    c.lane_start_mm.1,
                    c.lane_end_mm.0,
                    c.lane_end_mm.1,
                )
            } else {
                (
                    c.lane_end_mm.0,
                    c.lane_end_mm.1,
                    c.lane_start_mm.0,
                    c.lane_start_mm.1,
                )
            };
            let lp = i64::from(c.local_progress_bps);
            c.local_x_mm = (i64::from(sx) + ((i64::from(ex) - i64::from(sx)) * lp) / 10_000) as i32;
            c.local_z_mm = (i64::from(sz) + ((i64::from(ez) - i64::from(sz)) * lp) / 10_000) as i32;
            if c.anchor_region != WorldRegionId::LinanWestLake || c.local_progress_bps > 0 {
                c.local_yaw_u16 = atan2_u16(ez - sz, ex - sx);
            }
        }
        self.active_weather_holds = holds;
    }

    /// Wave-7 (`M115`): Drains completed macro convoy cargo deliveries for real stock ingestion.
    pub fn drain_cargo_deliveries(&mut self) -> Vec<PendingConvoyDelivery> {
        std::mem::take(&mut self.pending_cargo_deliveries)
    }

    /// Wave-9 (`M117`, `SKU-4`): Resolves the canonical `RegionalSpecialtySpec` associated with a
    /// convoy's active regional leg (preferring `dest_region` when `origin_region` has none).
    pub fn convoy_specialty_spec(&self, convoy_id: u8) -> Option<&'static RegionalSpecialtySpec> {
        let c = self.convoys.iter().find(|c| c.id == convoy_id)?;
        regional_specialty_for(c.origin_region).or_else(|| regional_specialty_for(c.dest_region))
    }

    pub fn active_count_in_region(&self, region: WorldRegionId) -> usize {
        self.convoys
            .iter()
            .filter(|c| c.anchor_region == region)
            .count()
    }

    /// M73: Finds the closest active imperial convoy anchored in `region` within `max_dist_mm`.
    pub fn nearest_convoy_in_region(
        &self,
        region: WorldRegionId,
        x_mm: i32,
        z_mm: i32,
        max_dist_mm: i32,
    ) -> Option<u8> {
        let max_d2 = i64::from(max_dist_mm) * i64::from(max_dist_mm);
        let mut best: Option<(i64, u8)> = None;
        for c in &self.convoys {
            if c.anchor_region != region {
                continue;
            }
            let dx = i64::from(c.local_x_mm - x_mm);
            let dz = i64::from(c.local_z_mm - z_mm);
            let d2 = dx * dx + dz * dz;
            if d2 <= max_d2 && best.is_none_or(|(bd, _)| d2 < bd) {
                best = Some((d2, c.id));
            }
        }
        best.map(|(_, id)| id)
    }

    /// M73: Deterministic Convoy Escort Contract (`押镖护漕`), Cross-Region Cargo Arbitrage (`跨州行商`),
    /// or Seamless Convoy Boarding Passage (`mode == 1`).
    /// Strictly uses `RngStreamId::Encounter` & exact Northern Song 10% (`抽分一成`) integer tariff conservation.
    pub fn execute_convoy_interaction(
        &mut self,
        convoy_id: u8,
        mode: u8,
        martial_rating: u32,
        rng: &mut RngService,
    ) -> ConvoyInteractOutcome {
        let Some(c) = self.convoys.get_mut(usize::from(convoy_id)) else {
            return ConvoyInteractOutcome::default();
        };
        if mode == 1 {
            // Board convoy for direct passage to its paired Song Empire destination region!
            let dest = if c.macro_outbound {
                c.dest_region
            } else {
                c.origin_region
            };
            self.convoy_passages_taken = self.convoy_passages_taken.saturating_add(1);
            return ConvoyInteractOutcome {
                copper_delta: 0,
                ambush_repelled: false,
                boarded_dest: Some(dest),
                log: Some((
                    format!(
                        "【{} · 搭程跨州】随「{}」赴{}（货载：{}）",
                        c.mode.label_zh(),
                        c.name_zh,
                        dest.name_zh(),
                        c.cargo_zh
                    ),
                    [0.52, 0.88, 0.78],
                )),
            };
        }

        // M74 Mode 2: Launch live real-time Convoy Escort Ambush Combat right beside the convoy!
        if mode == 2 {
            let (lead_name, wing_name) = match c.mode {
                TransitMode::GrandCanalBarge | TransitMode::MaritimeFleet => {
                    ("漕帮水贼头目", "劫漕悍匪")
                }
                TransitMode::SilkRoadCaravan => ("大漠马贼首领", "西域劫商骑匪"),
                TransitMode::OverlandCart => ("黑风山劫镖寨主", "绿林剪径悍匪"),
            };
            let cx = c.local_x_mm;
            let cy = c.lane_y_mm;
            let cz = c.local_z_mm;
            let region = c.anchor_region;
            let cargo_name_zh = c.cargo_zh;
            let convoy_name = c.name_zh;
            let gross_trade_wen = (c.cargo_value_wen / 5 / 10).max(20) * 10;
            let tariff_wen = gross_trade_wen / 10;
            c.pause_ticks = c.pause_ticks.max(240);
            let jitter = (rng.stream(RngStreamId::Encounter).next_u32() % 500) as i32 - 250;
            let offsets = [
                (3_200 + jitter, -1_800, 220i32, lead_name),
                (-3_400, -1_600 + jitter, 160i32, wing_name),
                (600 + jitter, 3_200, 160i32, wing_name),
            ];
            let mut raiders = Vec::with_capacity(3);
            for (idx, &(ox, oz, hp, nm)) in offsets.iter().enumerate() {
                raiders.push(ConvoyAmbushRaider {
                    id: idx as u8,
                    name_zh: nm,
                    x_mm: cx + ox,
                    y_mm: cy,
                    z_mm: cz + oz,
                    yaw_u16: atan2_u16(-oz, -ox),
                    hp,
                    max_hp: hp,
                    alive: true,
                    hit_flash: 0,
                    attack_cd: 45 + (idx as u16) * 18,
                    anim_phase: (idx as u16) * 2_100,
                });
            }
            self.active_ambush = Some(ActiveConvoyAmbush {
                convoy_id,
                region,
                cargo_name_zh,
                bounty_wen: 420,
                gross_trade_wen,
                tariff_wen,
                raiders,
            });
            return ConvoyInteractOutcome {
                copper_delta: 0,
                ambush_repelled: false,
                boarded_dest: None,
                log: Some((
                    format!(
                        "【押镖警讯 · 劫镖伏击】三名「{}」突袭「{}」！拔剑迎战护镖！",
                        lead_name, convoy_name
                    ),
                    [0.98, 0.36, 0.24],
                )),
            };
        }

        // Mode 0: Escort defense check (`RngStreamId::Encounter`) + Live Cross-Region Arbitrage Trade!
        let encounter_roll = rng.stream(RngStreamId::Encounter).next_u32() % 100;
        let ambush_triggered = encounter_roll < 38;
        let ambush_repelled = ambush_triggered && martial_rating >= 80;
        let escort_bonus = if ambush_repelled { 360u32 } else { 220u32 };

        // Exact integer 10% customs/canal tariff on gross arbitrage value (multiple of 10 wen)
        let gross_trade = (c.cargo_value_wen / 5 / 10).max(20) * 10;
        let tariff = gross_trade / 10;
        let net_arbitrage = gross_trade.saturating_sub(tariff);
        let total_gain = escort_bonus.saturating_add(net_arbitrage);

        self.escorts_completed = self.escorts_completed.saturating_add(1);
        if ambush_repelled {
            self.escort_ambushes_repelled = self.escort_ambushes_repelled.saturating_add(1);
        }
        self.escort_rewards_wen = self
            .escort_rewards_wen
            .saturating_add(u64::from(escort_bonus));
        self.arbitrage_trades_completed = self.arbitrage_trades_completed.saturating_add(1);
        self.arbitrage_profit_wen = self
            .arbitrage_profit_wen
            .saturating_add(u64::from(net_arbitrage));
        self.total_gross_trade_wen = self
            .total_gross_trade_wen
            .saturating_add(u64::from(gross_trade));
        self.total_tariffs_collected_wen = self
            .total_tariffs_collected_wen
            .saturating_add(u64::from(tariff));
        c.deliveries_completed = c.deliveries_completed.saturating_add(1);
        self.total_deliveries = self.total_deliveries.saturating_add(1);

        let msg = if ambush_repelled {
            format!(
                "【押镖击贼 · 跨州行商】护卫「{}」击退劫匪！获赏{}文 + 互市净利{}文（抽分税{}文）",
                c.name_zh, escort_bonus, net_arbitrage, tariff
            )
        } else {
            format!(
                "【护漕行商】随「{}」清关交割（{}）· 获赏{}文 + 互市净利{}文（税{}文）",
                c.name_zh, c.cargo_zh, escort_bonus, net_arbitrage, tariff
            )
        };
        ConvoyInteractOutcome {
            copper_delta: total_gain as i32,
            ambush_repelled,
            boarded_dest: None,
            log: Some((msg, [0.96, 0.84, 0.42])),
        }
    }

    /// M74: Advances living convoy ambush raiders deterministically toward the defending hero.
    /// Returns `(attack_fired, raw_damage)` when a raider strikes within melee reach.
    pub fn step_ambush_tick(&mut self, player_x_mm: i32, player_z_mm: i32) -> (bool, i32) {
        let Some(amb) = self.active_ambush.as_mut() else {
            return (false, 0);
        };
        let mut hit_player = false;
        let mut dmg = 0i32;
        for r in &mut amb.raiders {
            if !r.alive {
                continue;
            }
            if r.hit_flash > 0 {
                r.hit_flash -= 1;
            }
            if r.attack_cd > 0 {
                r.attack_cd -= 1;
            }
            let dx = player_x_mm - r.x_mm;
            let dz = player_z_mm - r.z_mm;
            let dist =
                isqrt_u64((i64::from(dx) * i64::from(dx) + i64::from(dz) * i64::from(dz)) as u64)
                    as i32;
            r.yaw_u16 = atan2_u16(dz, dx);
            if dist > 2_450 && dist < 42_000 {
                // Smooth pursuit stride (`2.8 m/s` = `46 mm/tick`)
                let step = 46i64;
                r.x_mm += ((i64::from(dx) * step) / i64::from(dist.max(1))) as i32;
                r.z_mm += ((i64::from(dz) * step) / i64::from(dist.max(1))) as i32;
                r.anim_phase = r.anim_phase.wrapping_add(1_180);
            } else if dist <= 2_600 && r.attack_cd == 0 {
                r.attack_cd = 95;
                r.anim_phase = r.anim_phase.wrapping_add(2_400);
                hit_player = true;
                dmg += 14;
            } else {
                r.anim_phase = r.anim_phase.wrapping_add(320);
            }
        }
        (hit_player, dmg)
    }

    /// M74: Returns nearest living convoy ambush raider for R3 controller target lock-on.
    pub fn nearest_living_raider(
        &self,
        px_mm: i32,
        pz_mm: i32,
        max_range_mm: i32,
    ) -> Option<(i32, i32, &'static str)> {
        let amb = self.active_ambush.as_ref()?;
        let max_d2 = i64::from(max_range_mm) * i64::from(max_range_mm);
        let mut best: Option<(i64, i32, i32, &'static str)> = None;
        for r in &amb.raiders {
            if !r.alive {
                continue;
            }
            let dx = i64::from(r.x_mm - px_mm);
            let dz = i64::from(r.z_mm - pz_mm);
            let d2 = dx * dx + dz * dz;
            if d2 <= max_d2 && best.is_none_or(|(bd, _, _, _)| d2 < bd) {
                best = Some((d2, r.x_mm, r.z_mm, r.name_zh));
            }
        }
        best.map(|(_, x, z, n)| (x, z, n))
    }

    /// M74: Applies real-time Wuxia skill / Soul-Sacrifice offering AoE damage to active convoy raiders.
    /// Returns `(hits_count, Some((total_copper_reward, tariff_wen, cargo_zh)))` when the ambush is cleared!
    pub fn damage_ambush_raiders_in_radius(
        &mut self,
        cx_mm: i32,
        cz_mm: i32,
        radius_mm: i32,
        dmg: i32,
    ) -> (u8, Option<(u32, u32, &'static str)>) {
        let Some(amb) = self.active_ambush.as_mut() else {
            return (0, None);
        };
        let r2 = i64::from(radius_mm) * i64::from(radius_mm);
        let mut hits = 0u8;
        for r in &mut amb.raiders {
            if !r.alive {
                continue;
            }
            let dx = i64::from(r.x_mm - cx_mm);
            let dz = i64::from(r.z_mm - cz_mm);
            let d2 = dx * dx + dz * dz;
            if d2 <= r2 {
                r.hp = (r.hp - dmg).max(0);
                r.hit_flash = 10;
                hits = hits.saturating_add(1);
                // Knockback 0.55 m radially away from strike impact
                let dist = isqrt_u64(d2 as u64).max(1) as i64;
                r.x_mm += ((dx * 550) / dist) as i32;
                r.z_mm += ((dz * 550) / dist) as i32;
                if r.hp == 0 {
                    r.alive = false;
                }
            }
        }
        let all_dead = amb.raiders.iter().all(|r| !r.alive);
        if all_dead {
            let cleared = self.active_ambush.take().unwrap();
            let net_trade = cleared.gross_trade_wen.saturating_sub(cleared.tariff_wen);
            let total_reward = cleared.bounty_wen.saturating_add(net_trade);
            self.live_ambushes_cleared = self.live_ambushes_cleared.saturating_add(1);
            self.escorts_completed = self.escorts_completed.saturating_add(1);
            self.escort_ambushes_repelled = self.escort_ambushes_repelled.saturating_add(1);
            self.escort_rewards_wen = self
                .escort_rewards_wen
                .saturating_add(u64::from(cleared.bounty_wen));
            self.arbitrage_trades_completed = self.arbitrage_trades_completed.saturating_add(1);
            self.arbitrage_profit_wen = self
                .arbitrage_profit_wen
                .saturating_add(u64::from(net_trade));
            self.total_gross_trade_wen = self
                .total_gross_trade_wen
                .saturating_add(u64::from(cleared.gross_trade_wen));
            self.total_tariffs_collected_wen = self
                .total_tariffs_collected_wen
                .saturating_add(u64::from(cleared.tariff_wen));
            if let Some(c) = self.convoys.get_mut(usize::from(cleared.convoy_id)) {
                c.deliveries_completed = c.deliveries_completed.saturating_add(1);
                c.pause_ticks = 0;
            }
            self.total_deliveries = self.total_deliveries.saturating_add(1);
            return (
                hits,
                Some((total_reward, cleared.tariff_wen, cleared.cargo_name_zh)),
            );
        }
        (hits, None)
    }

    pub fn hash_into(&self, h: &mut StateHasher) {
        h.u32(self.total_deliveries)
            .u64(self.total_gross_trade_wen)
            .u64(self.total_tariffs_collected_wen)
            .u8(self.active_weather_holds)
            .u32(self.escorts_completed)
            .u32(self.escort_ambushes_repelled)
            .u64(self.escort_rewards_wen)
            .u32(self.arbitrage_trades_completed)
            .u64(self.arbitrage_profit_wen)
            .u32(self.convoy_passages_taken)
            .u32(self.live_ambushes_cleared);
        if let Some(amb) = &self.active_ambush {
            h.u8(amb.convoy_id);
            for r in &amb.raiders {
                h.u8(r.id).i32(r.x_mm).i32(r.z_mm).i32(r.hp);
            }
        }
        for c in &self.convoys {
            h.u8(c.id)
                .i32(c.macro_x_mm)
                .i32(c.macro_z_mm)
                .i32(c.local_x_mm)
                .i32(c.local_z_mm)
                .u32(u32::from(c.local_yaw_u16))
                .u32(c.deliveries_completed);
        }
    }

    pub fn state_hash(&self) -> StateHash {
        let mut h = StateHash::builder();
        self.hash_into(&mut h);
        h.finish()
    }
}

fn isqrt_u64(n: u64) -> u64 {
    if n < 2 {
        return n;
    }
    let mut x = n;
    let mut y = x.div_ceil(2);
    while y < x {
        x = y;
        y = (x + n / x) / 2;
    }
    x
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn linan_freight_turns_in_open_water_within_reach_of_the_bank() {
        let mut net = EmpireTransitNetwork::new();
        let mut turns = [0, 0];
        for _ in 0..4200 {
            let previous = [net.convoys[2].local_yaw_u16, net.convoys[3].local_yaw_u16];
            net.step_tick(WeatherRegime::ClearSunlit);
            for (i, c) in net.convoys[2..4].iter().enumerate() {
                let (x, z) = (c.local_x_mm, c.local_z_mm);
                assert_eq!(c.anchor_region, WorldRegionId::LinanWestLake);
                let yaw_step = (previous[i].wrapping_sub(c.local_yaw_u16) as i16).unsigned_abs();
                assert!(yaw_step <= 160);
                if yaw_step != 0 {
                    turns[i] += 1;
                }
                assert!(z - 8_500 > linan::WATER.north && z + 8_500 < linan::ARCH_SOUTH);
                assert!(x - 8_500 > linan::WATER.left && x + 8_500 < linan::WATER.right);
                assert!((x - linan::X).abs() > 34_500);
                for (hx, _) in linan::HOUSEBOATS {
                    assert!((x - hx).abs() > 15_000);
                }
                let shore = if i == 0 {
                    linan::WATER.left - 410
                } else {
                    linan::WATER.right + 410
                };
                assert!(linan::walkable(shore, z, 400));
                assert_eq!(
                    net.nearest_convoy_in_region(c.anchor_region, shore, z, 9500),
                    Some(c.id)
                );
            }
        }
        assert!(turns.into_iter().all(|n| n >= 410));
    }

    #[test]
    fn m72_empire_transit_12_convoys_cover_all_modes_and_conserve_tariffs_deterministically() {
        let mut a = EmpireTransitNetwork::new();
        let mut b = EmpireTransitNetwork::new();
        assert_eq!(a.convoys.len(), EMPIRE_CONVOY_COUNT);

        // Verify all 4 modes & all 8 continent macro-regions are represented as anchor lanes
        let mut modes_mask = 0u8;
        let mut macro_mask = 0u32;
        for c in &a.convoys {
            modes_mask |= 1u8 << (c.mode as u8);
            if c.anchor_region.is_continent_macro() {
                macro_mask |= 1u32 << (c.anchor_region as u8);
            }
            // All cargo values must be exact multiples of 10 so 10% tariff is exact integer conservation
            assert_eq!(c.cargo_value_wen % 10, 0);
        }
        assert_eq!(modes_mask, 0b1111, "all 4 transit modes must be populated");
        assert_eq!(
            macro_mask.count_ones(),
            8,
            "all 8 continent macro-regions (R14-R21) must host live local convoy lanes"
        );

        for tick in 0..1_600u32 {
            let wx = if tick % 600 < 450 {
                WeatherRegime::ClearSunlit
            } else {
                WeatherRegime::JiangnanRain
            };
            a.step_tick(wx);
            b.step_tick(wx);
        }
        assert_eq!(a.state_hash(), b.state_hash(), "replay must be bit-exact");
        assert!(
            a.total_deliveries >= 12,
            "expected >= 12 completed deliveries across 1600 ticks, got {}",
            a.total_deliveries
        );
        assert_eq!(
            a.total_tariffs_collected_wen * 10,
            a.total_gross_trade_wen,
            "Northern Song 10% customs/canal tariff conservation must be exact"
        );
    }

    #[test]
    fn m73_convoy_escort_arbitrage_and_boarding_are_deterministic_and_conserve_tariffs() {
        let mut net_a = EmpireTransitNetwork::new();
        let mut net_b = EmpireTransitNetwork::new();
        let mut rng_a = RngService::new(73_001);
        let mut rng_b = RngService::new(73_001);

        for cid in 0..EMPIRE_CONVOY_COUNT as u8 {
            let oa = net_a.execute_convoy_interaction(cid, 0, 140, &mut rng_a);
            let ob = net_b.execute_convoy_interaction(cid, 0, 140, &mut rng_b);
            assert_eq!(oa.copper_delta, ob.copper_delta);
            assert_eq!(oa.ambush_repelled, ob.ambush_repelled);
            assert!(oa.copper_delta > 0);
        }
        let pa = net_a.execute_convoy_interaction(0, 1, 140, &mut rng_a);
        let pb = net_b.execute_convoy_interaction(0, 1, 140, &mut rng_b);
        assert_eq!(pa.boarded_dest, pb.boarded_dest);
        assert_eq!(pa.boarded_dest, Some(WorldRegionId::YangzhouCanal));
        assert_eq!(net_a.state_hash(), net_b.state_hash());
        assert_eq!(net_a.escorts_completed, EMPIRE_CONVOY_COUNT as u32);
        assert_eq!(net_a.arbitrage_trades_completed, EMPIRE_CONVOY_COUNT as u32);
        assert_eq!(net_a.convoy_passages_taken, 1);
        assert!(net_a.escort_ambushes_repelled >= 1);
        assert_eq!(
            net_a.total_tariffs_collected_wen * 10,
            net_a.total_gross_trade_wen
        );
    }

    #[test]
    fn m74_convoy_ambush_spawns_raiders_takes_wuxia_damage_and_awards_bounty() {
        let mut net_a = EmpireTransitNetwork::new();
        let mut net_b = EmpireTransitNetwork::new();
        let mut rng_a = RngService::new(74_001);
        let mut rng_b = RngService::new(74_001);

        let _ = net_a.execute_convoy_interaction(8, 2, 160, &mut rng_a);
        let _ = net_b.execute_convoy_interaction(8, 2, 160, &mut rng_b);
        assert!(net_a.active_ambush.is_some());
        assert_eq!(net_a.active_ambush.as_ref().unwrap().raiders.len(), 3);
        assert_eq!(net_a.state_hash(), net_b.state_hash());

        let cx = net_a.convoys[8].local_x_mm;
        let cz = net_a.convoys[8].local_z_mm;
        for _ in 0..10 {
            net_a.step_ambush_tick(cx, cz);
            net_b.step_ambush_tick(cx, cz);
        }
        assert_eq!(net_a.state_hash(), net_b.state_hash());

        // Strike all 3 ambush raiders with two AoE Wuxia waves -> clears ambush & awards bounty + tariff!
        let (h1, r1) = net_a.damage_ambush_raiders_in_radius(cx, cz, 8_000, 120);
        let (h1b, r1b) = net_b.damage_ambush_raiders_in_radius(cx, cz, 8_000, 120);
        assert_eq!(h1, 3);
        assert_eq!(h1, h1b);
        assert!(r1.is_none() && r1b.is_none());

        let (h2, r2) = net_a.damage_ambush_raiders_in_radius(cx, cz, 9_500, 140);
        let (h2b, r2b) = net_b.damage_ambush_raiders_in_radius(cx, cz, 9_500, 140);
        assert_eq!(h2, 3);
        assert_eq!(h2, h2b);
        assert!(r2.is_some() && r2 == r2b);
        assert!(net_a.active_ambush.is_none());
        assert_eq!(net_a.live_ambushes_cleared, 1);
        assert_eq!(net_a.escorts_completed, 1);
        assert_eq!(
            net_a.total_tariffs_collected_wen * 10,
            net_a.total_gross_trade_wen
        );
        assert_eq!(net_a.state_hash(), net_b.state_hash());
    }

    #[test]
    fn w9_imperial_convoys_carry_typed_regional_skus_and_deliver_conserved_cargo() {
        use jianghu_core::ontology::{FINISHED_SUPPLY_COUNT, finished_supply_by_id};

        let mut net = EmpireTransitNetwork::new();
        assert_eq!(net.convoys.len(), EMPIRE_CONVOY_COUNT);
        let mut saw_wave9_sku = false;
        for c in &net.convoys {
            let m = c.cargo_manifest;
            assert!(
                usize::from(m.ontology_finished_id) < FINISHED_SUPPLY_COUNT,
                "convoy {} has invalid ontology_finished_id {}",
                c.id,
                m.ontology_finished_id
            );
            assert!(finished_supply_by_id(m.ontology_finished_id).is_some());
            assert!(
                net.convoy_specialty_spec(c.id).is_some(),
                "convoy {} must resolve a RegionalSpecialtySpec",
                c.id
            );
            if (m.supply_commodity as u8) >= 16 {
                saw_wave9_sku = true;
            }
        }
        assert!(
            saw_wave9_sku,
            "convoys must carry expanded Wave-9 SupplyCommodity SKUs"
        );

        let mut sc = crate::supply_chain::SupplyChainState::new();
        let mut trade = crate::trade_supply::EmpireTradeSupplyState::new();
        let mut ont = crate::ontology_supply::OntologySupplyState::new();
        let mut delivered_wave9 = 0usize;
        for _ in 0..1_200 {
            net.step_tick(WeatherRegime::ClearSunlit);
            for (_cid, _reg, mc, comm, qty, is_exp) in net.drain_cargo_deliveries() {
                let before = sc
                    .venues
                    .venue_qty(crate::supply_chain::SupplyVenueId::CanalWharf, comm);
                sc.ingest_convoy_delivery(mc, comm, qty, is_exp, Some(&mut trade), Some(&mut ont));
                if !is_exp {
                    assert_eq!(
                        sc.venues
                            .venue_qty(crate::supply_chain::SupplyVenueId::CanalWharf, comm),
                        before + u32::from(qty)
                    );
                    if (comm as u8) >= 16 {
                        delivered_wave9 += 1;
                    }
                }
            }
        }
        assert!(
            delivered_wave9 >= 3,
            "expected >= 3 Wave-9 typed specialty convoy deliveries, got {delivered_wave9}"
        );
        assert_eq!(ont.total_bullwhip_overshoots, 0);
    }
}
